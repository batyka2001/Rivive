//! DDNet UUID discovery (protocol_ex.cpp). These are names, not claims
//! that Rivive implements every operation in the upstream registry.
use super::*;

pub(super) const WHAT_IS: Uuid = uuid!("245e5097-9fe0-39d6-bf7d-9a29e1691e4c");
const IT_IS: Uuid = uuid!("6954847e-2e87-3603-b562-36da29ed1aca");
const UNKNOWN: Uuid = uuid!("416911b5-7973-33bf-8d52-7bf01e519cf0");
pub(super) const CHECKSUM_REQUEST: Uuid = uuid!("60a7cef1-2ecc-3ed4-b138-00fd0c8f5994");
const CHECKSUM_RESPONSE: Uuid = uuid!("88fc61ec-5a3c-3fc3-8dfa-fd3b715db9e0");
const CHECKSUM_ERROR: Uuid = uuid!("090960d1-4000-3fd5-9670-4976ae702a6a");
const CHECKSUM_SALT: Uuid = uuid!("db877f2b-2ddb-3ba6-9f67-a6d169ec671d");

const NAMES: &[(Uuid, &str)] = include!("uuid_names.in");

pub(super) fn answer(bytes: &[u8]) -> Option<Message> {
    let id = Uuid::from_slice(bytes).ok()?;
    let reply = |kind: Uuid| Message::system(0).bytes(kind.as_bytes()).bytes(bytes);
    Some(match NAMES.binary_search_by_key(&id, |(key, _)| *key) {
        Ok(i) => reply(IT_IS).string(NAMES[i].1),
        Err(_) => reply(UNKNOWN),
    })
}

pub(super) fn checksum_reply(bytes: &[u8]) -> Option<Message> {
    checksum_reply_from(bytes, std::env::current_exe().ok().as_deref())
}

fn checksum_reply_from(bytes: &[u8], path: Option<&std::path::Path>) -> Option<Message> {
    use std::io::{Read, Seek, SeekFrom};

    let mut r = Reader(bytes);
    let req_uuid = r.take(16).ok()?;
    let err = |code: i32| {
        Message::system(0)
            .bytes(CHECKSUM_ERROR.as_bytes())
            .bytes(req_uuid)
            .int(code)
    };
    let (Ok(start), Ok(length)) = (r.int(), r.int()) else {
        return Some(err(1));
    };
    if start < 0 || length < 0 || start > i32::MAX - length {
        return Some(err(2));
    }
    let end = start + length;
    let mut hasher = Sha256::new();
    hasher.update(CHECKSUM_SALT.as_bytes());
    hasher.update(req_uuid);
    hasher.update((start as u32).to_be_bytes());
    hasher.update((end as u32).to_be_bytes());
    if end > 0 {
        let Some(path) = path else {
            return Some(err(3));
        };
        let Ok(mut file) = fs::File::open(path) else {
            return Some(err(3));
        };
        let Ok(meta) = file.metadata() else {
            return Some(err(3));
        };
        if end as u64 > meta.len() {
            return Some(err(4));
        }
        if file.seek(SeekFrom::Start(start as u64)).is_err() {
            return Some(err(5));
        }
        let mut remaining = length as u64;
        let mut buf = [0u8; 8192];
        while remaining > 0 {
            let chunk = remaining.min(buf.len() as u64) as usize;
            let Ok(n) = file.read(&mut buf[..chunk]) else {
                return Some(err(5));
            };
            if n == 0 {
                return Some(err(5));
            }
            hasher.update(&buf[..n]);
            remaining -= n as u64;
        }
    }
    let digest = hasher.finalize();
    Some(
        Message::system(0)
            .bytes(CHECKSUM_RESPONSE.as_bytes())
            .bytes(req_uuid)
            .bytes(&digest),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;

    #[test]
    fn registry_is_sorted_and_replies_include_the_requested_uuid() {
        assert!(NAMES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (id, name) in [
            (WHAT_IS, "what-is@ddnet.tw"),
            (PING, "ping@ddnet.tw"),
            (COMMAND, "commandinfo@netmsg.ddnet.org"),
            (
                crate::snapshot::DDNET_CHARACTER,
                "character@netobj.ddnet.tw",
            ),
        ] {
            assert_eq!(
                answer(id.as_bytes()).unwrap().0,
                Message::system(0)
                    .bytes(IT_IS.as_bytes())
                    .bytes(id.as_bytes())
                    .string(name)
                    .0
            );
        }
        assert_eq!(
            answer(&[0; 16]).unwrap().0,
            Message::system(0)
                .bytes(UNKNOWN.as_bytes())
                .bytes(&[0; 16])
                .0
        );
    }

    #[test]
    fn queries_use_reliable_replies_on_both_protocols() -> Result<()> {
        for sixup in [false, true] {
            let peer = UdpSocket::bind("127.0.0.1:0")?;
            let mut c = Client::connect(
                peer.local_addr()?,
                Config {
                    sixup,
                    ..Default::default()
                },
            )?;
            let ext = |id: Uuid| Message::system(0).bytes(id.as_bytes());
            c.net.0.as_mut().unwrap().loopback_messages(
                &peer,
                &[
                    (None, ext(WHAT_IS).bytes(PING.as_bytes())),
                    (Some(1), ext(WHAT_IS).bytes(&[0; 16])),
                    (Some(2), ext(WHAT_IS).bytes(&[0; 15])),
                    (Some(3), ext(WHAT_IS).bytes(&[0; 17])),
                    (Some(4), ext(IT_IS).bytes(PING.as_bytes()).string("ignored")),
                    (Some(5), ext(UNKNOWN).bytes(&[0; 16])),
                ],
            )?;
            c.update(&Input::default())?;
            assert_eq!(c.network_stats().unwrap().pending, 2);
        }
        Ok(())
    }

    #[test]
    fn checksum_hashes_salt_uuid_bounds_and_slice() -> Result<()> {
        let payload = b"rivive-checksum-test-payload-0123456789";
        let name = format!("rivive_checksum_test_{}.bin", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::write(&path, payload)?;
        let req_uuid = uuid!("11223344-5566-7788-99aa-bbccddeeff00");

        for (start, length, target) in [
            (0, 0, None),
            (0, payload.len() as i32, Some(path.as_path())),
            (7, 8, Some(path.as_path())),
            (payload.len() as i32, 0, Some(path.as_path())),
        ] {
            let req = Message::default()
                .bytes(req_uuid.as_bytes())
                .int(start)
                .int(length);
            let mut expected = Sha256::new();
            expected.update(CHECKSUM_SALT.as_bytes());
            expected.update(req_uuid.as_bytes());
            expected.update((start as u32).to_be_bytes());
            expected.update(((start + length) as u32).to_be_bytes());
            expected.update(&payload[start as usize..(start + length) as usize]);
            let digest = expected.finalize();
            let reply = checksum_reply_from(&req.0, target).unwrap();
            assert_eq!(
                reply.0,
                Message::system(0)
                    .bytes(CHECKSUM_RESPONSE.as_bytes())
                    .bytes(req_uuid.as_bytes())
                    .bytes(&digest)
                    .0
            );
        }
        let _ = fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn checksum_error_codes_and_short_requests() -> Result<()> {
        assert!(checksum_reply_from(&[0; 15], None).is_none());
        let req_uuid = uuid!("aabbccdd-eeff-0011-2233-445566778899");
        let expected_err = |code: i32| {
            Message::system(0)
                .bytes(CHECKSUM_ERROR.as_bytes())
                .bytes(req_uuid.as_bytes())
                .int(code)
                .0
        };

        for bad in [
            Message::default().bytes(req_uuid.as_bytes()),
            Message::default().bytes(req_uuid.as_bytes()).int(0),
            Message::default().bytes(req_uuid.as_bytes()).bytes(&[128]),
        ] {
            let reply = checksum_reply_from(&bad.0, None).unwrap();
            assert_eq!(reply.0, expected_err(1));
        }

        for (start, length) in [(-1, 0), (0, -1), (i32::MAX, 1), (10, i32::MAX - 9)] {
            let req = Message::default()
                .bytes(req_uuid.as_bytes())
                .int(start)
                .int(length);
            let reply = checksum_reply_from(&req.0, None).unwrap();
            assert_eq!(reply.0, expected_err(2));
        }

        let valid = Message::default().bytes(req_uuid.as_bytes()).int(0).int(4);
        assert_eq!(
            checksum_reply_from(&valid.0, None).unwrap().0,
            expected_err(3)
        );
        let missing_name = format!("rivive_checksum_missing_{}.bin", std::process::id());
        let missing = std::env::temp_dir().join(missing_name);
        let _ = fs::remove_file(&missing);
        let reply = checksum_reply_from(&valid.0, Some(&missing)).unwrap();
        assert_eq!(reply.0, expected_err(3));

        let oob_name = format!("rivive_checksum_oob_{}.bin", std::process::id());
        let path = std::env::temp_dir().join(oob_name);
        fs::write(&path, b"abcd")?;
        for (start, length) in [(0, 5), (3, 2), (5, 0)] {
            let req = Message::default()
                .bytes(req_uuid.as_bytes())
                .int(start)
                .int(length);
            let reply = checksum_reply_from(&req.0, Some(&path)).unwrap();
            assert_eq!(reply.0, expected_err(4));
        }
        let _ = fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn checksum_requests_use_reliable_replies_and_ignore_demo_playback() -> Result<()> {
        let req_uuid = uuid!("01234567-89ab-cdef-0123-456789abcdef");
        let ext = |id: Uuid| Message::system(0).bytes(id.as_bytes());
        let req = |start, length| {
            ext(CHECKSUM_REQUEST)
                .bytes(req_uuid.as_bytes())
                .int(start)
                .int(length)
        };
        for sixup in [false, true] {
            let peer = UdpSocket::bind("127.0.0.1:0")?;
            let mut c = Client::connect(
                peer.local_addr()?,
                Config {
                    sixup,
                    ..Default::default()
                },
            )?;
            c.net.0.as_mut().unwrap().loopback_messages(
                &peer,
                &[
                    (Some(1), req(0, 4)),
                    (Some(2), req(-1, 0)),
                    (Some(3), ext(CHECKSUM_REQUEST).bytes(&[0; 15])),
                ],
            )?;
            c.update(&Input::default())?;
            assert_eq!(c.network_stats().unwrap().pending, 2);
        }
        let mut demo = Client::open_demo(
            std::path::Path::new("tests/fixtures/ddnet7_81a2cb137.demo"),
            Config::default(),
        )?;
        demo.message(true, Reader(&req(0, 0).0))?;
        assert!(demo.network_stats().is_none());
        Ok(())
    }
}
