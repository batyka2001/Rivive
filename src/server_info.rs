//! Single-server query, independent of the connected transport. DDNet
//! advertises extended counts using the two additional "xe" token bytes.
use crate::codec::Reader;
use anyhow::{Result, bail, ensure};
use std::{
    net::{SocketAddr, UdpSocket},
    time::{Duration, Instant},
};
use uuid::Uuid;

#[derive(Debug)]
pub struct ServerInfo {
    pub roster: Vec<Player>,
    pub version: String,
    pub name: String,
    pub map: String,
    pub game_type: String,
    pub password: bool,
    pub players: u8,
    pub max_players: u8,
    pub clients: u8,
    pub max_clients: u8,
}
fn parse(data: &[u8], token: u32) -> Result<ServerInfo> {
    parse_response(data, Some(token))
}
/// The connected DDNet server also sends an unsolicited update with token -1.
/// Such an update is never a response to a browser query.
pub(crate) fn update(data: &[u8]) -> Result<ServerInfo> {
    parse_response(data, None)
}
fn parse_response(data: &[u8], token: Option<u32>) -> Result<ServerInfo> {
    ensure!(
        data.len() >= 14 && data[..10] == [255; 10],
        "unexpected response"
    );
    let extended = match &data[10..14] {
        b"iext" => true,
        b"inf3" => false,
        _ => bail!("unexpected response type"),
    };
    let mut r = Reader(&data[14..]);
    let expected = token.map_or(-1, |t| i64::from(if extended { t } else { t & 255 }));
    ensure!(
        r.string()?.parse::<i64>()? == expected,
        "incorrect info token"
    );
    let version = r.string()?.to_owned();
    let name = r.string()?.to_owned();
    let map = r.string()?.to_owned();
    if extended {
        r.string()?;
        r.string()?;
    } // CRC and size
    let game_type = r.string()?.to_owned();
    ensure!(
        [&name, &version, &map, &game_type]
            .iter()
            .all(|v| !v.chars().any(char::is_control)),
        "invalid server data"
    );
    let password = r.string()?.parse::<u32>()? & 1 != 0;
    let players = r.string()?.parse()?;
    let max_players = r.string()?.parse()?;
    let clients = r.string()?.parse()?;
    let max_clients = r.string()?.parse()?;
    ensure!(
        players <= clients
            && players <= max_players
            && clients <= max_clients
            && max_players <= max_clients
            && max_clients <= 128,
        "invalid server counts"
    );
    let mut players_list = roster(r, extended)?;
    players_list.truncate(usize::from(clients));
    Ok(ServerInfo {
        roster: players_list,
        version,
        name,
        map,
        game_type,
        password,
        players,
        max_players,
        clients,
        max_clients,
    })
}

#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub clan: String,
    pub country: i32,
    pub score: i32,
    pub playing: bool,
}
fn roster(mut r: Reader<'_>, extended: bool) -> Result<Vec<Player>> {
    if extended {
        r.string()?;
    }
    let mut list = Vec::new();
    while !r.0.is_empty() {
        ensure!(list.len() < 128, "too many players");
        let name = r.string()?.to_string();
        let clan = r.string()?.to_string();
        let country = r.string()?.parse::<i32>()?;
        let score = r.string()?.parse::<i32>()?;
        let playing = r.string()? == "1";
        if extended {
            r.string()?;
        }
        list.push(Player {
            name,
            clan,
            country,
            score,
            playing,
        });
    }
    Ok(list)
}
fn request() -> (u32, [u8; 15]) {
    let token = Uuid::new_v4().as_u128() as u32 & 0xffffff;
    let [_, hi, mid, lo] = token.to_be_bytes();
    let mut request = *b"xe\0\0\0\0\xff\xff\xff\xffgie3\0";
    request[2] = hi;
    request[3] = mid;
    request[14] = lo;
    (token, request)
}

pub struct LanServer {
    pub address: SocketAddr,
    pub info: ServerInfo,
    pub ping: Duration,
}
#[derive(Default)]
struct Discovery {
    entries: std::collections::BTreeMap<SocketAddr, LanServer>,
    extra: std::collections::BTreeMap<(SocketAddr, u8), Vec<Player>>,
}
impl Discovery {
    fn receive(
        &mut self,
        addr: SocketAddr,
        raw: &[u8],
        token: u32,
        elapsed: Duration,
    ) -> Result<()> {
        ensure!(
            raw.len() <= 1400 && raw.len() >= 14 && raw[..10] == [255; 10],
            "invalid reply"
        );
        if &raw[10..14] == b"iex+" {
            ensure!(self.extra.len() < 2048, "too many fragments");
            let mut r = Reader(&raw[14..]);
            ensure!(r.string()?.parse::<u32>()? == token, "incorrect token");
            let index = r.string()?.parse::<u8>()?;
            ensure!((1..=64).contains(&index), "invalid fragment");
            self.extra.entry((addr, index)).or_insert(roster(r, true)?);
        } else if self.entries.len() < 512 {
            let info = parse(raw, token)?;
            self.entries.entry(addr).or_insert(LanServer {
                address: addr,
                info,
                ping: elapsed,
            });
        }
        Ok(())
    }
    fn finish(mut self) -> Vec<LanServer> {
        for ((addr, _), list) in self.extra {
            if let Some(server) = self.entries.get_mut(&addr) {
                let info = &mut server.info;
                let left = usize::from(info.clients).saturating_sub(info.roster.len());
                info.roster.extend(list.into_iter().take(left));
            }
        }
        self.entries.into_values().collect()
    }
}
/// User-initiated DDNet LAN browser. No other destinations or protocols.
pub fn discover_lan() -> Result<Vec<LanServer>> {
    crate::UdpBinding::default().discover_lan()
}
impl crate::UdpBinding {
    pub fn discover_lan(&self) -> Result<Vec<LanServer>> {
        self.request(true, lan_on)
    }
    pub fn query_server(&self, peer: SocketAddr, seven: bool) -> Result<(ServerInfo, Duration)> {
        self.request(peer.is_ipv4(), |s| {
            if seven {
                query7_on(s, peer)
            } else {
                query_on(s, peer)
            }
        })
    }
}
fn lan_on(socket: &UdpSocket) -> Result<Vec<LanServer>> {
    use std::net::Ipv4Addr;
    socket.set_broadcast(true)?;
    let (token, bytes) = request();
    let start = Instant::now();
    for port in 8303..=8310 {
        let _ = socket.send_to(&bytes, (Ipv4Addr::BROADCAST, port));
        socket.send_to(&bytes, (Ipv4Addr::LOCALHOST, port))?;
    }
    let mut results = Discovery::default();
    let mut buf = [0; 1401];
    while let Some(left) = Duration::from_millis(850).checked_sub(start.elapsed()) {
        socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        match socket.recv_from(&mut buf) {
            Ok((n, peer)) if (8303..=8310).contains(&peer.port()) => {
                let _ = results.receive(peer, &buf[..n], token, start.elapsed());
            }
            Ok(_) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                break;
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(results.finish())
}

/// 0.7 connectionless query. The reported delay covers the info exchange
/// after the server returned our address token.
pub fn query7(peer: SocketAddr) -> Result<(ServerInfo, Duration)> {
    crate::UdpBinding::default().query_server(peer, true)
}
fn query7_on(socket: &UdpSocket, peer: SocketAddr) -> Result<(ServerInfo, Duration)> {
    socket.set_broadcast(false)?;
    let local = crate::seven::token();
    let challenge = i32::from_be_bytes(crate::seven::token()) & 0xffffff;
    let mut buf = [0; 1401];
    let mut request = crate::transport::control7(local, None);
    let mut authorized = false;
    for _ in 0..3 {
        socket.send_to(&request, peer)?;
        let sent = Instant::now();
        while let Some(left) = Duration::from_millis(700).checked_sub(sent.elapsed()) {
            socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
            let n = match socket.recv_from(&mut buf) {
                Ok((n, source)) if source == peer => n,
                Ok(_) => continue,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e.into()),
            };
            if n > 1400 {
                continue;
            }
            let data = &buf[..n];
            if !authorized {
                if n < 12
                    || data[..3] != [4, 0, 0]
                    || data[3..7] != local
                    || data[7] != 5
                    || data[8..12] == [255; 4]
                {
                    continue;
                }
                request = crate::codec::Message(vec![0x21])
                    .bytes(&data[8..12])
                    .bytes(&local)
                    .bytes(b"\xff\xff\xff\xffgie3")
                    .int(challenge)
                    .0;
                authorized = true;
                break;
            }
            if n < 18
                || data[0] != 0x21
                || data[1..5] != local
                || &data[9..17] != b"\xff\xff\xff\xffinf3"
            {
                continue;
            }
            let mut r = Reader(&data[17..]);
            if r.int().ok() == Some(challenge) {
                return Ok((crate::seven::info(r)?, sent.elapsed()));
            }
        }
    }
    bail!("0.7 server query timed out")
}

pub fn query(peer: SocketAddr) -> Result<(ServerInfo, Duration)> {
    crate::UdpBinding::default().query_server(peer, false)
}
fn query_on(socket: &UdpSocket, peer: SocketAddr) -> Result<(ServerInfo, Duration)> {
    socket.set_broadcast(false)?;
    let (token, mut request) = request();
    let mut buf = [0; 1401];
    for extended in [true, false] {
        if !extended {
            request[..6].fill(255);
        }
        let start = Instant::now();
        socket.send_to(&request, peer)?;
        while let Some(left) = Duration::from_secs(1).checked_sub(start.elapsed()) {
            socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
            match socket.recv_from(&mut buf) {
                Ok((n, source)) => {
                    if source != peer {
                        continue;
                    }
                    if n <= 1400
                        && let Ok(info) = parse(&buf[..n], token)
                    {
                        return Ok((info, start.elapsed()));
                    }
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }
    bail!("server info request timed out")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reordered_lan_replies_and_duplicate_players() -> Result<()> {
        let mut results = Discovery::default();
        let addr = "127.0.0.1:8303".parse()?;
        let extra = [
            &[255; 10][..],
            b"iex+9\x001\0\0Blue\0clan\x00643\x00-9999\x000\0\0",
        ]
        .concat();
        let first=[&[255;10][..],b"iext9\x000.6\0test\0dm1\x00123\x0099\0DM\x000\x001\x0016\x002\x0016\0\0Red\0\x00-1\x0042\x001\0\0"].concat();
        assert!(results.receive(addr, &extra, 10, Duration::ZERO).is_err());
        for packet in [&extra, &extra, &first, &first] {
            results.receive(addr, packet, 9, Duration::from_millis(4))?;
        }
        let list = results.finish();
        assert_eq!(list.len(), 1);
        let players = &list[0].info.roster;
        assert_eq!(players.len(), 2);
        assert!(players[0].playing && !players[1].playing);
        assert_eq!(players[1].name, "Blue");
        assert_eq!(players[1].country, 643);
        assert_eq!(players[0].country, -1);
        assert_eq!(players[0].score, 42);
        Ok(())
    }
    #[test]
    fn header_and_token() {
        let data = [
            &[255; 10][..],
            b"inf3",
            b"9\x000.6\0test\0dm1\0DM\x001\x002\x0016\x003\x0016\0",
        ]
        .concat();
        let info = parse(&data, 0x50009).unwrap();
        assert_eq!(
            (info.players, info.max_clients, info.password),
            (2, 16, true)
        );
        assert!(parse(&data, 10).is_err());
        assert!(update(&data).is_err());
        let push = [&data[..14], b"-1", &data[15..]].concat();
        assert_eq!(update(&push).unwrap().map, "dm1");
        assert!(parse(&push, 255).is_err());
        assert!(parse(&data[..data.len() - 1], 9).is_err());
    }
}

#[cfg(test)]
mod contact_tests {
    use super::*;
    #[test]
    fn contact_socket_reuses_port_and_filters_unrelated_replies() -> Result<()> {
        let binding = crate::UdpBinding::new("127.0.0.1", 0)?;
        let source = binding.reserve()?;
        let peer = UdpSocket::bind("127.0.0.1:0")?;
        peer.set_read_timeout(Some(Duration::from_secs(3)))?;
        let address = peer.local_addr()?;
        let worker = std::thread::spawn(move || -> Result<()> {
            let unrelated = UdpSocket::bind("127.0.0.1:0")?;
            for _ in 0..2 {
                let mut bytes = [0; 64];
                let (n, from) = peer.recv_from(&mut bytes)?;
                assert_eq!(from, source);
                assert_eq!(n, 15);
                let data = |name: &str, token: u8| {
                    let mut packet = vec![255; 10];
                    packet.extend(b"inf3");
                    for field in [
                        &token.to_string(),
                        "0.6",
                        name,
                        "Tutorial",
                        "DM",
                        "0",
                        "0",
                        "16",
                        "0",
                        "16",
                    ] {
                        packet.extend(field.as_bytes());
                        packet.push(0);
                    }
                    packet
                };
                unrelated.send_to(&data("other", bytes[14]), from)?;
                peer.send_to(&data("previous", bytes[14].wrapping_add(1)), from)?;
                peer.send_to(&data("current", bytes[14]), from)?;
            }
            Ok(())
        });
        for _ in 0..2 {
            let (info, _) = binding.query_server(address, false)?;
            assert_eq!(info.name, "current");
        }
        worker.join().unwrap()?;
        Ok(())
    }
}
