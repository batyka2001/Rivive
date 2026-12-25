//! DDNet UUID discovery (protocol_ex.cpp). These are names, not claims
//! that Rivive implements every operation in the upstream registry.
use super::*;

pub(super) const WHAT_IS: Uuid = uuid!("245e5097-9fe0-39d6-bf7d-9a29e1691e4c");
const IT_IS: Uuid = uuid!("6954847e-2e87-3603-b562-36da29ed1aca");
const UNKNOWN: Uuid = uuid!("416911b5-7973-33bf-8d52-7bf01e519cf0");

const NAMES: &[(Uuid, &str)] = include!("uuid_names.in");

pub(super) fn answer(bytes: &[u8]) -> Option<Message> {
    let id = Uuid::from_slice(bytes).ok()?;
    let reply = |kind: Uuid| Message::system(0).bytes(kind.as_bytes()).bytes(bytes);
    Some(match NAMES.binary_search_by_key(&id, |(key, _)| *key) {
        Ok(i) => reply(IT_IS).string(NAMES[i].1),
        Err(_) => reply(UNKNOWN),
    })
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
}
