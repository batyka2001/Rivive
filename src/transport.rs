//! UDP connection for 0.6 (token trailer) and 0.7 (per-direction header tokens).
//! Reliability and compression are shared. The 0.7 header is never compressed.
use crate::{
    RetryReason,
    codec::{Message, Reader},
    huffman,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::VecDeque,
    io::ErrorKind,
    net::{SocketAddr, UdpSocket},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const CONTROL: u8 = 0x10;
const RESEND: u8 = 0x40;
const COMPRESSED: u8 = 0x80;
const MASK: u16 = 1023;
const CONNECT: &[u8] = b"\x10\0\0\x01TKEN\xff\xff\xff\xff";

#[derive(Debug)]
pub enum Event {
    Connected,
    ServerInfo(crate::server_info::ServerInfo),
    Message { vital: bool, data: Vec<u8> },
    Closed(String),
}

struct Packet {
    flags: u8,
    ack: u16,
    body: Vec<u8>,
    chunks: Vec<(Option<u16>, Vec<u8>)>,
}

pub(crate) fn control7(local: [u8; 4], peer: Option<[u8; 4]>) -> Vec<u8> {
    let mut body = vec![if peer.is_some() { 1 } else { 5 }];
    body.extend(local);
    body.resize(513, 0);
    encode(0, CONTROL, 0, body, peer, true)
}

fn parse(data: &[u8], token: Option<[u8; 4]>, local: Option<[u8; 4]>) -> Result<Packet> {
    ensure!((3..=1400).contains(&data.len()), "invalid packet size");
    let (flags, offset, split) = if let Some(expected) = local {
        ensure!(
            data.get(3..7) == Some(expected.as_slice()),
            "wrong 0.7 header token"
        );
        let f = data[0] & 0xfc;
        ensure!(f & !0x1c == 0, "invalid 0.7 packet flags");
        (((f & 4) << 2) | ((f & 24) << 3), 7, 6)
    } else {
        (data[0] & 0xfc, 3, 4)
    };
    let mask = (1u8 << split) - 1;
    let count = data[2];
    let ack = u16::from_be_bytes([data[0] & 3, data[1]]);
    ensure!(
        flags & !(CONTROL | RESEND | COMPRESSED) == 0,
        "unsupported flags"
    );
    let control = flags & CONTROL != 0;
    ensure!(
        !control || (count == 0 && flags & COMPRESSED == 0),
        "invalid control"
    );
    let mut body = if flags & COMPRESSED != 0 {
        huffman::decompress(&data[offset..])?
    } else {
        data[offset..].to_vec()
    };
    if local.is_none()
        && let Some(t) = token
    {
        ensure!(body.ends_with(&t), "wrong token");
        body.truncate(body.len() - 4);
    }
    let mut chunks = Vec::new();
    if control {
        ensure!(!body.is_empty(), "empty control");
    } else {
        ensure!(count > 0 || flags & RESEND != 0, "empty packet");
        let mut r = Reader(&body);
        for _ in 0..count {
            let h = r.take(2)?;
            let n = ((h[0] & 63) as usize) << split | (h[1] & mask) as usize;
            let seq = if h[0] & 64 != 0 {
                Some((u16::from(h[1] & !mask) << 2) | u16::from(r.take(1)?[0]))
            } else {
                None
            };
            chunks.push((seq, r.take(n)?.to_vec()));
        }
        ensure!(r.0.is_empty(), "trailing bytes in packet");
    }
    Ok(Packet {
        flags,
        ack,
        body,
        chunks,
    })
}

fn encode(
    ack: u16,
    mut flags: u8,
    count: u8,
    mut body: Vec<u8>,
    token: Option<[u8; 4]>,
    seven: bool,
) -> Vec<u8> {
    if !seven && let Some(t) = token {
        body.extend(t);
    }
    if flags & CONTROL == 0 {
        let compressed = huffman::compress(&body);
        if compressed.len() < body.len() {
            flags |= COMPRESSED;
            body = compressed;
        }
    }
    if seven {
        flags = ((flags & CONTROL) >> 2) | ((flags & (RESEND | COMPRESSED)) >> 3);
    }
    let mut bytes = vec![flags | ((ack >> 8) as u8), ack as u8, count];
    if seven {
        bytes.extend(token.unwrap_or([255; 4]));
    }
    bytes.extend(body);
    bytes
}

fn chunk(data: &[u8], seq: Option<u16>, resend: bool, seven: bool) -> Vec<u8> {
    let n = data.len();
    let split = if seven { 6 } else { 4 };
    let mask = (1u8 << split) - 1;
    let mut out = vec![(n >> split) as u8, n as u8 & mask];
    if let Some(s) = seq {
        out[0] |= if resend { 192 } else { 64 };
        out[1] |= ((s >> 2) as u8) & !mask;
        out.push(s as u8);
    }
    out.extend(data);
    out
}

struct Pending {
    seq: u16,
    data: Vec<u8>,
    sent: Instant,
    first: Instant,
}

#[derive(Default)]
struct Channel {
    ack: u16,
    seq: u16,
    pending: VecDeque<Pending>,
}
impl Channel {
    fn accepts_ack(&self, ack: u16) -> bool {
        usize::from(self.seq.wrapping_sub(ack) & MASK) <= self.pending.len()
    }
    fn acknowledge(&mut self, ack: u16) {
        let left = self.seq.wrapping_sub(ack) & MASK;
        if usize::from(left) < self.pending.len() {
            self.pending.drain(..self.pending.len() - usize::from(left));
        }
    }
    fn receive(&mut self, seq: u16) -> bool {
        if seq == (self.ack + 1) & MASK {
            self.ack = seq;
            true
        } else {
            false
        }
    }
}

/// DDNet network settings shared by both game connections. Browser
/// connectionless queries keep their own short independent timeouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionSettings {
    timeout: u16,
    resend_rate: u16,
}
impl Default for ConnectionSettings {
    fn default() -> Self {
        Self {
            timeout: 100,
            resend_rate: 10,
        }
    }
}
impl ConnectionSettings {
    pub const NAMES: &'static [&'static str] = &["conn_timeout", "conn_resend_requests_per_second"];
    pub fn field(self, key: &str) -> Option<(i32, i32, i32)> {
        match key {
            "conn_timeout" => Some((self.timeout.into(), 5, 1000)),
            "conn_resend_requests_per_second" => Some((self.resend_rate.into(), 0, 1000)),
            _ => None,
        }
    }
    pub fn set(&mut self, key: &str, value: i32) -> Result<()> {
        let (_, min, max) = self.field(key).context("unknown connection setting")?;
        ensure!((min..=max).contains(&value), "{key} {min}..{max}");
        if key == "conn_timeout" {
            self.timeout = value as u16;
        } else {
            self.resend_rate = value as u16;
        }
        Ok(())
    }
    fn timeout(self) -> Duration {
        Duration::from_secs(self.timeout.into())
    }
}

#[derive(Default)]
struct ResendRequests {
    last: Option<Instant>,
    queued: bool,
}
impl ResendRequests {
    // A burst gets one immediate response and one deferred response, even
    // when the server sends no more datagrams during the limiting interval.
    fn due(&mut self, now: Instant, per_second: u16) -> bool {
        if !self.queued {
            return false;
        }
        if per_second != 0
            && self.last.is_some_and(|t| {
                now.saturating_duration_since(t) < Duration::from_secs(1) / u32::from(per_second)
            })
        {
            return false;
        }
        self.last = Some(now);
        self.queued = false;
        true
    }
}

/// UDP payload bytes, after compression and before IP/UDP headers.
/// Counters include control traffic, invalid datagrams and retransmissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct NetworkStats {
    pub sent_bytes: u64,
    pub received_bytes: u64,
    pub sent_packets: u64,
    pub received_packets: u64,
    pub invalid_packets: u64,
    pub retransmits: u64,
    pub resend_requests_received: u64,
    pub resend_requests_answered: u64,
    pub requests: u64,
    pub pending: usize,
    pub snapshots: u64,
    pub snapshot_age: Duration,
    pub prediction_ms: i64,
    /// Latest 100 input timing replies on this map, per connection.
    pub input_samples: usize,
    pub inputs_late: usize,
    pub min_time_left_ms: Option<i32>,
    pub prediction_margin_ms: i32,
}

impl NetworkStats {
    fn sent(&mut self, n: usize) {
        self.sent_packets += 1;
        self.sent_bytes += n as u64;
    }
}

struct NetworkLogFiles {
    sent: std::fs::File,
    recv: std::fs::File,
    started: Instant,
}

#[derive(Clone)]
pub struct NetworkLog(Arc<Mutex<NetworkLogFiles>>);

impl NetworkLog {
    pub fn open(sent: &std::path::Path, recv: &std::path::Path) -> Result<Self> {
        let create = |path: &std::path::Path| -> Result<std::fs::File> {
            let mut options = std::fs::OpenOptions::new();
            options.create_new(true).write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            options
                .open(path)
                .with_context(|| format!("create {}", path.display()))
        };
        let sent_file = create(sent)?;
        let recv_file = match create(recv) {
            Ok(file) => file,
            Err(e) => {
                let _ = std::fs::remove_file(sent);
                return Err(e);
            }
        };
        Ok(Self(Arc::new(Mutex::new(NetworkLogFiles {
            sent: sent_file,
            recv: recv_file,
            started: Instant::now(),
        }))))
    }

    fn log(&self, sent: bool, data: &[u8]) {
        use std::{fmt::Write as _, io::Write as _};
        if let Ok(mut files) = self.0.lock() {
            let elapsed = files.started.elapsed().as_secs_f64();
            let mut line = format!("[{elapsed:.6}] {} bytes:", data.len());
            for &b in data {
                let _ = write!(line, " {b:02x}");
            }
            line.push('\n');
            let file = if sent {
                &mut files.sent
            } else {
                &mut files.recv
            };
            let _ = file.write_all(line.as_bytes());
        }
    }
}

pub struct Transport {
    pub settings: ConnectionSettings,
    resend_requests: ResendRequests,
    stats: NetworkStats,
    socket: UdpSocket,
    local_token: Option<[u8; 4]>,
    token: Option<[u8; 4]>,
    online: bool,
    last_recv: Instant,
    last_sent: Instant,
    channel: Channel,
    log: Option<NetworkLog>,
}
impl Transport {
    pub fn set_network_log(&mut self, log: Option<NetworkLog>) {
        self.log = log;
    }

    pub(crate) fn receive_age(&self) -> Duration {
        self.last_recv.elapsed()
    }

    pub fn local_port(&self) -> Option<u16> {
        self.socket.local_addr().ok().map(|addr| addr.port())
    }
    pub fn connect(peer: SocketAddr, binding: &crate::UdpBinding, seven: bool) -> Result<Self> {
        let socket = binding.take(peer)?;
        socket.connect(peer)?;
        socket.set_nonblocking(true)?;
        let mut stats = NetworkStats::default();
        let local_token = seven.then(crate::seven::token);
        stats.sent(if let Some(t) = local_token {
            socket.send(&control7(t, None))?
        } else {
            socket.send(CONNECT)?
        });
        let now = Instant::now();
        Ok(Self {
            settings: Default::default(),
            resend_requests: Default::default(),
            stats,
            socket,
            local_token,
            token: None,
            online: false,
            last_recv: now,
            last_sent: now,
            channel: Channel::default(),
            log: None,
        })
    }
    fn send_raw(&mut self, bytes: &[u8]) -> Result<()> {
        let n = self.socket.send(bytes)?;
        self.stats.sent(n);
        if let Some(log) = &self.log {
            log.log(true, &bytes[..n]);
        }
        self.last_sent = Instant::now();
        Ok(())
    }
    fn send_packet(&mut self, flags: u8, count: u8, data: Vec<u8>) -> Result<()> {
        let wire = encode(
            self.channel.ack,
            flags,
            count,
            data,
            self.token,
            self.local_token.is_some(),
        );
        self.send_raw(&wire)
    }
    pub fn send(&mut self, msg: Message, vital: bool) -> Result<()> {
        let msg = if self.local_token.is_some() {
            crate::seven::outgoing(msg)?
        } else {
            msg
        };
        self.send_wire(msg, vital)
    }

    pub fn command7(&mut self, name: &str, args: &str) -> Result<()> {
        ensure!(
            self.local_token.is_some(),
            "chat command requires a 0.7 connection"
        );
        self.send_wire(Message::game(39).string(name).string(args), true)
    }

    pub fn whisper7(&mut self, target: i32, text: &str) -> Result<()> {
        ensure!(
            self.local_token.is_some(),
            "whisper requires a 0.7 connection"
        );
        self.send_wire(Message::game(24).int(3).int(target).string(text), true)
    }

    pub fn follow_flag7(&mut self, flag: crate::snapshot::Flag) -> Result<()> {
        ensure!(
            self.local_token.is_some(),
            "flag view requires a 0.7 connection"
        );
        self.send_wire(Message::game(26).int(2 + flag.team() as i32).int(-1), true)
    }

    fn send_wire(&mut self, msg: Message, vital: bool) -> Result<()> {
        let seven = self.local_token.is_some();
        ensure!(
            self.online && msg.0.len() <= 1023,
            "invalid outgoing message"
        );
        let seq = if vital {
            ensure!(self.channel.pending.len() < 511, "reliable queue full");
            Some((self.channel.seq + 1) & MASK)
        } else {
            None
        };
        self.send_packet(0, 1, chunk(&msg.0, seq, false, seven))?;
        if let Some(seq) = seq {
            self.channel.seq = seq;
            self.channel.pending.push_back(Pending {
                seq,
                data: msg.0,
                sent: self.last_sent,
                first: self.last_sent,
            });
        }
        Ok(())
    }
    fn answer_resend(&mut self, now: Instant) -> Result<()> {
        if self.resend_requests.due(now, self.settings.resend_rate) {
            self.stats.resend_requests_answered += 1;
            self.resend(true)?;
        }
        Ok(())
    }
    fn resend(&mut self, all: bool) -> Result<()> {
        // On a timer repeat only the oldest outstanding chunk. A peer's
        // explicit RESEND asks for the complete unacknowledged window.
        let count = if all { self.channel.pending.len() } else { 1 };
        for p in self.channel.pending.iter_mut().take(count) {
            if p.first.elapsed() > self.settings.timeout() {
                self.online = false;
                return Err(anyhow::anyhow!("server stopped acknowledging messages")
                    .context(RetryReason::Timeout));
            }
            if !all && p.sent.elapsed() < Duration::from_secs(1) {
                break;
            }
            let wire = encode(
                self.channel.ack,
                0,
                1,
                chunk(&p.data, Some(p.seq), true, self.local_token.is_some()),
                self.token,
                self.local_token.is_some(),
            );
            let n = self.socket.send(&wire)?;
            self.stats.sent(n);
            if let Some(log) = &self.log {
                log.log(true, &wire[..n]);
            }
            self.stats.retransmits += 1;
            p.sent = Instant::now();
            self.last_sent = p.sent;
        }
        Ok(())
    }
    pub fn stats(&self) -> NetworkStats {
        NetworkStats {
            pending: self.channel.pending.len(),
            ..self.stats
        }
    }
    #[cfg(test)]
    pub(crate) fn loopback_messages(
        &mut self,
        peer: &UdpSocket,
        messages: &[(Option<u16>, Message)],
    ) -> Result<()> {
        assert!(peer.local_addr()?.ip().is_loopback());
        assert_eq!(peer.local_addr()?, self.socket.peer_addr()?);
        self.online = true;
        self.token = Some([20, 13, 42, 57]);
        let seven = self.local_token.is_some();
        let data = messages
            .iter()
            .flat_map(|(seq, m)| chunk(&m.0, *seq, false, seven))
            .collect();
        let packet = encode(
            0,
            0,
            messages.len() as u8,
            data,
            self.local_token.or(self.token),
            seven,
        );
        peer.send_to(&packet, self.socket.local_addr()?)?;
        Ok(())
    }

    pub fn poll(&mut self) -> Result<Vec<Event>> {
        let mut events = Vec::new();
        let mut bytes = [0; 1401];
        let mut request = false;
        for _ in 0..128 {
            let n = match self.socket.recv(&mut bytes) {
                Ok(n) => n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => return Err(e).context("UDP receive"),
            };
            if let Some(log) = &self.log {
                log.log(false, &bytes[..n]);
            }
            self.stats.received_packets += 1;
            self.stats.received_bytes += n as u64;
            // This message carries display metadata only. It must not update
            // the sequence, connection token, timeout or the reliable queue.
            if self.online
                && self.local_token.is_none()
                && n <= 1400
                && bytes[..n].starts_with(&[255; 10])
            {
                match crate::server_info::update(&bytes[..n]) {
                    Ok(info) => events.push(Event::ServerInfo(info)),
                    Err(_) => self.stats.invalid_packets += 1,
                }
                continue;
            }
            let Ok(p) = parse(&bytes[..n], self.token, self.local_token) else {
                self.stats.invalid_packets += 1;
                continue;
            };
            if !self.channel.accepts_ack(p.ack) {
                self.stats.invalid_packets += 1;
                continue;
            }
            let ctrl = (p.flags & CONTROL != 0).then(|| p.body[0]);
            if ctrl == Some(4) {
                let reason = p.body[1..].split(|&b| b == 0).next().unwrap_or_default();
                self.online = false;
                events.push(Event::Closed(String::from_utf8_lossy(reason).into_owned()));
                return Ok(events);
            }
            if !self.online {
                if let Some(local) = self.local_token {
                    if ctrl == Some(5) && self.token.is_none() && p.body.len() >= 5 {
                        let peer = p.body[1..5].try_into()?;
                        if peer != [255; 4] {
                            self.token = Some(peer);
                            self.send_raw(&control7(local, self.token))?;
                        }
                        continue;
                    }
                    if self.token.is_none() {
                        continue;
                    }
                }
                if ctrl != Some(2) {
                    continue;
                }
                if self.local_token.is_none() && p.body[1..].starts_with(b"TKEN") {
                    let Some(t) = p.body.get(5..9) else { continue };
                    self.token = Some(t.try_into()?);
                }
                self.online = true;
                if self.local_token.is_none() {
                    self.send_packet(CONTROL, 0, vec![3])?;
                }
                events.push(Event::Connected);
            } else if self.local_token.is_none() && ctrl == Some(2) {
                self.send_packet(CONTROL, 0, vec![3])?;
            }
            self.last_recv = Instant::now();
            self.channel.acknowledge(p.ack);
            if p.flags & RESEND != 0 {
                self.stats.resend_requests_received += 1;
                self.resend_requests.queued = true;
                self.answer_resend(self.last_recv)?;
            }
            for (seq, data) in p.chunks {
                if let Some(s) = seq
                    && !self.channel.receive(s)
                {
                    if (s.wrapping_sub(self.channel.ack) & MASK) < 512 && s != self.channel.ack {
                        request = true;
                    }
                    continue;
                }
                events.push(Event::Message {
                    vital: seq.is_some(),
                    data,
                });
            }
        }
        // Keep the short connection-attempt deadline independent from the
        // inactivity timeout of a negotiated game session.
        let deadline = if self.online {
            self.settings.timeout()
        } else {
            Duration::from_secs(10)
        };
        if self.last_recv.elapsed() > deadline {
            // A close packet would release the character before it can be resumed.
            self.online = false;
            bail!(RetryReason::Timeout);
        }
        if !self.online {
            if self.last_sent.elapsed() >= Duration::from_millis(500) {
                if let Some(local) = self.local_token {
                    self.send_raw(&control7(local, self.token))?;
                } else {
                    self.send_raw(CONNECT)?;
                }
            }
        } else {
            if request {
                self.send_packet(RESEND, 0, vec![])?;
                self.stats.requests += 1;
            }
            self.answer_resend(Instant::now())?;
            self.resend(false)?;
            if self.last_sent.elapsed() >= Duration::from_secs(1) {
                self.send_packet(CONTROL, 0, vec![0])?;
            }
        }
        Ok(events)
    }
}
impl Drop for Transport {
    fn drop(&mut self) {
        if self.online {
            let _ = self.send_packet(CONTROL, 0, vec![4, 0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair(seven: bool) -> Result<(UdpSocket, Transport)> {
        let peer = UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Transport::connect(peer.local_addr()?, &crate::UdpBinding::default(), seven)?;
        c.online = true;
        c.token = Some([20, 13, 42, 57]);
        Ok((peer, c))
    }

    #[test]
    fn native_chat_command_has_two_strings_and_a_reliable_sequence() -> Result<()> {
        let (peer, mut c) = pair(true)?;
        peer.set_read_timeout(Some(Duration::from_secs(1)))?;
        let mut bytes = [0u8; 1500];
        peer.recv_from(&mut bytes)?; // connection request
        c.command7("team", "17")?;
        let n = peer.recv_from(&mut bytes)?.0;
        let p = parse(&bytes[..n], None, c.token)?;
        assert_eq!(
            p.chunks,
            [(Some(1), Message::game(39).string("team").string("17").0)]
        );
        Ok(())
    }

    #[test]
    fn resend_interval_and_deferred_answer() {
        let now = Instant::now();
        let mut r = ResendRequests::default();
        assert!(!r.due(now, 10));
        r.queued = true;
        assert!(r.due(now, 10));
        for ms in [0, 30, 99] {
            r.queued = true;
            assert!(!r.due(now + Duration::from_millis(ms), 10));
        }
        let next = now + Duration::from_millis(100);
        assert!(r.due(next, 10));
        assert!(!r.due(next, 0));
        r.queued = true;
        assert!(r.due(next, 0));
        r.queued = true;
        assert!(!r.due(next, 1000));
        assert!(r.due(next + Duration::from_millis(1), 1000));
    }

    #[test]
    fn udp_burst_resends_only_unacknowledged_chunks() -> Result<()> {
        for seven in [false, true] {
            let (peer, mut c) = pair(seven)?;
            let to = c.socket.local_addr()?;
            for s in ["one", "two", "three"] {
                c.send(Message::system(17).string(s), true)?;
            }
            c.settings.set("conn_resend_requests_per_second", 1)?;
            let wire = encode(1, RESEND, 0, vec![], c.local_token.or(c.token), seven);
            for _ in 0..4 {
                peer.send_to(&wire, to)?;
            }
            c.poll()?;
            assert_eq!(c.stats.resend_requests_received, 4);
            assert_eq!(c.stats.resend_requests_answered, 1);
            assert_eq!(c.stats.retransmits, 2);
            assert_eq!(c.stats().pending, 2);
            c.resend_requests.last = Some(Instant::now() - Duration::from_secs(2));
            c.poll()?;
            assert_eq!(c.stats.resend_requests_answered, 2);
            assert_eq!(c.stats.retransmits, 4);
            c.settings.set("conn_resend_requests_per_second", 0)?;
            for _ in 0..3 {
                peer.send_to(&wire, to)?;
            }
            c.poll()?;
            assert_eq!(c.stats.resend_requests_answered, 5);
            assert_eq!(c.stats.retransmits, 10);
        }
        Ok(())
    }

    #[test]
    fn timer_resends_only_the_oldest() -> Result<()> {
        let (_peer, mut c) = pair(false)?;
        for s in ["first", "second"] {
            c.send(Message::system(17).string(s), true)?;
        }
        for p in &mut c.channel.pending {
            p.sent -= Duration::from_secs(2);
            p.first = p.sent;
        }
        let second = c.channel.pending[1].sent;
        c.poll()?;
        assert_eq!(c.stats.retransmits, 1);
        assert_eq!(c.channel.pending[1].sent, second);
        c.poll()?;
        assert_eq!(c.stats.retransmits, 1);
        c.channel.acknowledge(1);
        c.poll()?;
        assert_eq!(c.stats.retransmits, 2);
        Ok(())
    }

    #[test]
    fn stale_or_future_ack_cannot_deliver_data_close_or_refresh_timeout() -> Result<()> {
        for seven in [false, true] {
            let (peer, mut c) = pair(seven)?;
            c.channel.seq = 1022;
            for _ in 0..3 {
                c.send(Message::system(17).string("wrap"), true)?;
            }
            for ack in [1022, 1023, 0, 1] {
                assert!(c.channel.accepts_ack(ack));
            }
            c.channel.acknowledge(1023);
            let token = c.local_token.or(c.token);
            let to = c.socket.local_addr()?;
            let last = c.last_recv;
            peer.send_to(
                &encode(1022, 0, 1, chunk(&[1], None, false, seven), token, seven),
                to,
            )?;
            peer.send_to(&encode(2, CONTROL, 0, vec![4, 0], token, seven), to)?;
            assert!(c.poll()?.is_empty());
            assert_eq!(c.last_recv, last);
            assert_eq!(c.stats.invalid_packets, 2);
            assert_eq!(c.stats().pending, 2);
            assert!(c.online);
            peer.send_to(&encode(0, CONTROL, 0, vec![0], token, seven), to)?;
            c.poll()?;
            assert_eq!(c.stats().pending, 1);
        }
        Ok(())
    }

    #[test]
    fn session_timeout_and_keepalive_are_distinct_from_connect_retries() -> Result<()> {
        let (_peer, mut c) = pair(false)?;
        let start = c.stats.sent_packets;
        c.last_recv -= Duration::from_secs(11);
        c.last_sent -= Duration::from_millis(550);
        c.poll()?;
        assert_eq!(c.stats.sent_packets, start);
        c.last_sent -= Duration::from_secs(1);
        c.poll()?;
        assert_eq!(c.stats.sent_packets, start + 1);
        c.settings.set("conn_timeout", 5)?;
        assert!(matches!(
            c.poll().unwrap_err().downcast_ref::<RetryReason>(),
            Some(RetryReason::Timeout)
        ));
        assert!(!c.online);
        Ok(())
    }

    #[test]
    fn unacked_timeout_counts_from_first_send() -> Result<()> {
        let (_peer, mut c) = pair(true)?;
        c.send(Message::system(17).string("lost"), true)?;
        c.channel.pending[0].first -= Duration::from_secs(101);
        assert!(matches!(
            c.poll().unwrap_err().downcast_ref::<RetryReason>(),
            Some(RetryReason::Timeout)
        ));
        assert!(!c.online);
        Ok(())
    }

    #[test]
    fn preferred_source_port_and_fallback() -> Result<()> {
        let server = UdpSocket::bind("127.0.0.1:0")?;
        let addr = server.local_addr()?;
        let free = UdpSocket::bind("0.0.0.0:0")?.local_addr()?.port();
        let first = Transport::connect(addr, &crate::UdpBinding::default().with_port(free), false)?;
        assert_eq!(first.local_port(), Some(free));
        let second =
            Transport::connect(addr, &crate::UdpBinding::default().with_port(free), false)?;
        assert_ne!(second.local_port(), Some(free));
        assert!(
            Transport::connect(addr, &crate::UdpBinding::default().with_port(80), false)?
                .local_port()
                .unwrap()
                >= 1024
        );
        Ok(())
    }
    #[test]
    fn wire_format() {
        let t = Some([1, 2, 3, 4]);
        assert_eq!(
            encode(0, CONTROL, 0, vec![3], t, false),
            [16, 0, 0, 3, 1, 2, 3, 4]
        );
        assert_eq!(chunk(&[29], Some(1), false, false), [64, 1, 1, 29]);
        let payload = [0; 1023];
        let bytes = encode(
            511,
            0,
            2,
            [
                chunk(&payload, Some(990), true, false),
                chunk(&[7], None, false, false),
            ]
            .concat(),
            t,
            false,
        );
        assert!(bytes[0] & COMPRESSED != 0);
        let pkt = parse(&bytes, t, None).unwrap();
        assert_eq!(pkt.ack, 511);
        assert_eq!(
            pkt.chunks,
            vec![(Some(990), payload.to_vec()), (None, vec![7])]
        );
        assert!(parse(&bytes, Some([0; 4]), None).is_err());
        assert!(parse(&[0, 0, 1, 64, 0], None, None).is_err());
    }
    #[test]
    fn seven_header_and_chunk_boundaries() -> Result<()> {
        let t = [65, 2, 3, 4];
        let request = control7(t, None);
        assert_eq!(
            &request[..12],
            &[4, 0, 0, 255, 255, 255, 255, 5, 65, 2, 3, 4]
        );
        let connect = control7([7; 4], Some(t));
        assert_eq!(parse(&connect, None, Some(t))?.body[..5], [1, 7, 7, 7, 7]);
        for n in [63, 64, 255, 256, 1023, 1300] {
            let payload = vec![0; n];
            let wire = encode(
                1023,
                RESEND,
                2,
                [
                    chunk(&payload, Some(1023), true, true),
                    chunk(&[9], Some(0), false, true),
                ]
                .concat(),
                Some(t),
                true,
            );
            assert_eq!(&wire[..7], &[27, 255, 2, 65, 2, 3, 4]);
            let packet = parse(&wire, None, Some(t))?;
            assert_eq!(packet.ack, 1023);
            assert_eq!(
                packet.chunks,
                vec![(Some(1023), payload), (Some(0), vec![9])]
            );
            assert!(parse(&wire, None, Some([0; 4])).is_err());
            for cut in 0..7 {
                assert!(parse(&wire[..cut], None, Some(t)).is_err());
            }
        }
        Ok(())
    }
    #[test]
    fn duplicate_loss_and_wrap() {
        let mut c = Channel {
            ack: 1022,
            seq: 1,
            ..Default::default()
        };
        assert!(!c.receive(0));
        assert!(c.receive(1023));
        assert!(!c.receive(1023));
        assert!(c.receive(0));
        for seq in [1023, 0, 1] {
            c.pending.push_back(Pending {
                seq,
                data: vec![],
                sent: Instant::now(),
                first: Instant::now(),
            });
        }
        c.acknowledge(2);
        assert_eq!(c.pending.len(), 3);
        c.acknowledge(0);
        assert_eq!(c.pending.len(), 1);
        c.acknowledge(1);
        assert!(c.pending.is_empty());
    }

    #[test]
    fn network_log_records_sent_and_received_packets() -> Result<()> {
        let id = uuid::Uuid::new_v4();
        let sent_path = std::env::temp_dir().join(format!("rivive-netlog-sent-{id}.txt"));
        let recv_path = std::env::temp_dir().join(format!("rivive-netlog-recv-{id}.txt"));
        let log = NetworkLog::open(&sent_path, &recv_path)?;
        let (peer, mut c) = pair(false)?;
        c.set_network_log(Some(log));
        c.send(Message::system(17).string("ping"), true)?;
        let wire = encode(0, CONTROL, 0, vec![0], c.token, false);
        peer.send_to(&wire, c.socket.local_addr()?)?;
        c.poll()?;
        c.set_network_log(None);
        let sent = std::fs::read_to_string(&sent_path)?;
        let recv = std::fs::read_to_string(&recv_path)?;
        let _ = std::fs::remove_file(&sent_path);
        let _ = std::fs::remove_file(&recv_path);
        assert!(sent.contains("bytes:"));
        assert!(recv.contains("bytes:"));
        Ok(())
    }
}
