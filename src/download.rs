//! A server supplies a map digest, never the host used for an HTTP request.
//! A dropped receiver cancels a stale download at the next read.
use anyhow::{Result, ensure};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    time::{Duration, Instant},
};
use uuid::Uuid;

pub fn cache_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            } else {
                None
            }
        })
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .map(|p| p.join("rivive/maps"))
}
pub fn digest_hex(sha: &[u8; 32]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(64);
    for b in sha {
        write!(out, "{b:02x}").unwrap();
    }
    out
}
pub fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension(format!("{}.part", Uuid::new_v4()));
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let result = f.write_all(bytes).and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    Ok(result?)
}
/// HTTPS source is set locally. The UDP server only identifies the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapDownloadSettings {
    base: String,
    pub connect_ms: u32,
    pub low_speed_limit: u32,
    pub low_speed_time: u32,
}
impl Default for MapDownloadSettings {
    fn default() -> Self {
        Self {
            base: "https://maps.ddnet.org".into(),
            connect_ms: 2000,
            low_speed_limit: 4000,
            low_speed_time: 3,
        }
    }
}
impl MapDownloadSettings {
    pub fn base(&self) -> &str {
        &self.base
    }
    pub fn set_base(&mut self, raw: &str) -> Result<()> {
        ensure!(
            raw.len() < 100
                && raw.starts_with("https://")
                && !raw.contains('\\')
                && !raw.chars().any(|c| c.is_whitespace() || c.is_control()),
            "expected HTTPS map URL under 100 bytes"
        );
        let parsed = url::Url::parse(raw)?;
        ensure!(
            parsed.has_host()
                && parsed.username().is_empty()
                && parsed.password().is_none()
                && parsed.query().is_none()
                && parsed.fragment().is_none()
                && !raw[8..].starts_with('/')
                && !raw[8..].split('/').next().unwrap_or("").contains('@'),
            "expected HTTPS map URL without credentials, query or fragment"
        );
        self.base = raw.trim_end_matches('/').to_owned();
        Ok(())
    }
    fn url(&self, name: &str, sha: &[u8; 32]) -> String {
        const ESCAPE: &AsciiSet = &NON_ALPHANUMERIC
            .remove(b'-')
            .remove(b'.')
            .remove(b'_')
            .remove(b'~');
        format!(
            "{}/{}_{}.map",
            self.base,
            utf8_percent_encode(name, ESCAPE),
            digest_hex(sha)
        )
    }
}

#[derive(Default)]
struct Progress {
    bytes: AtomicUsize,
    connected: std::sync::atomic::AtomicBool,
}

/// Check from the game thread so an unresponsive socket or TLS handshake
/// cannot stop fallback to UDP. Effective throughput is sampled over a full
/// configured interval, independently of the frame rate.
struct Monitor {
    start: Instant,
    baseline: usize,
    connect: Duration,
    period: Duration,
    limit: u32,
    downloading: bool,
}
impl Monitor {
    fn new(cfg: &MapDownloadSettings, now: Instant) -> Self {
        Self {
            downloading: false,
            start: now,
            baseline: 0,
            connect: Duration::from_millis(cfg.connect_ms.into()),
            period: Duration::from_secs(cfg.low_speed_time.into()),
            limit: cfg.low_speed_limit,
        }
    }
    fn check(&mut self, now: Instant, progress: &Progress) -> Result<()> {
        let elapsed = now.saturating_duration_since(self.start);
        if !progress.connected.load(Ordering::Acquire) {
            ensure!(
                self.connect.is_zero() || elapsed < self.connect,
                "map connection timeout"
            );
            return Ok(());
        }
        if !self.downloading {
            self.downloading = true;
            self.start = now;
            return Ok(());
        }
        if self.limit > 0 && !self.period.is_zero() && elapsed >= self.period {
            let received = progress.bytes.load(Ordering::Relaxed);
            ensure!(
                (received.saturating_sub(self.baseline) as f64)
                    >= f64::from(self.limit) * elapsed.as_secs_f64(),
                "slow map download"
            );
            self.baseline = received;
            self.start = now;
        }
        Ok(())
    }
}
pub struct Fetch {
    progress: Arc<Progress>,
    monitor: Monitor,
    result: Receiver<Result<Vec<u8>>>,
}
impl Fetch {
    pub fn start(
        name: &str,
        sha: &[u8; 32],
        size: usize,
        cfg: &MapDownloadSettings,
    ) -> Result<Self> {
        Self::request(cfg.url(name, sha), size, cfg)
    }
    fn request(address: String, size: usize, cfg: &MapDownloadSettings) -> Result<Self> {
        let (tx, result) = mpsc::channel();
        let state = Arc::new(Progress::default());
        let progress = state.clone();
        let monitor = Monitor::new(cfg, Instant::now());
        let connect = monitor.connect;
        // Bound abandoned reads even if a mirror stalls after sending headers.
        let idle = if cfg.low_speed_limit > 0 && cfg.low_speed_time > 0 {
            monitor.period
        } else {
            Duration::from_secs(120)
        };
        std::thread::Builder::new()
            .name("map-download".into())
            .spawn(move || {
                let fetch = || -> Result<Vec<u8>> {
                    let agent = ureq::AgentBuilder::new()
                        .redirects(0)
                        .timeout_connect(if connect.is_zero() {
                            Duration::MAX
                        } else {
                            connect
                        })
                        .timeout_read(idle.max(connect))
                        .timeout_write(idle.max(connect))
                        .build();
                    let response = agent.get(&address).call()?;
                    ensure!(response.status() == 200, "unexpected HTTP status");
                    if let Some(header) = response.header("Content-Length") {
                        ensure!(header.parse::<usize>()? == size, "incorrect map length");
                    }
                    progress.connected.store(true, Ordering::Release);
                    let mut stream = response.into_reader().take(size as u64 + 1);
                    let mut data = Vec::new();
                    let mut buffer = [0; 32768];
                    while Arc::strong_count(&progress) > 1 {
                        let n = stream.read(&mut buffer)?;
                        if n == 0 {
                            break;
                        }
                        data.extend_from_slice(&buffer[..n]);
                        progress.bytes.store(data.len(), Ordering::Relaxed);
                    }
                    ensure!(data.len() == size, "incorrect map size");
                    Ok(data)
                };
                let _ = tx.send(fetch());
            })?;
        Ok(Self {
            progress: state,
            monitor,
            result,
        })
    }
    pub fn received(&self) -> usize {
        self.progress.bytes.load(Ordering::Relaxed)
    }
    pub fn poll(&mut self) -> Option<Result<Vec<u8>>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => self
                .monitor
                .check(Instant::now(), &self.progress)
                .err()
                .map(Err),
            Err(TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!("download stopped"))),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_mirror_only_accepts_local_https_configuration() -> Result<()> {
        let mut cfg = MapDownloadSettings::default();
        cfg.set_base("https://example.org:444/maps///")?;
        assert_eq!(cfg.base(), "https://example.org:444/maps");
        assert_eq!(
            cfg.url("name /?#", &[0; 32]),
            format!(
                "https://example.org:444/maps/name%20%2F%3F%23_{}.map",
                "00".repeat(32)
            )
        );
        let prev = cfg.clone();
        for s in [
            "http://example.org",
            "file:///tmp",
            "https://name:secret@example.org",
            "https://@example.org",
            "https:///foo",
            "https://a.b?q=a",
            "https://a.b#foo",
            "https://invalid host",
            "https://foo\\bar",
            "https://",
        ] {
            assert!(cfg.set_base(s).is_err(), "{s}");
            assert_eq!(cfg, prev);
        }
        assert!(
            cfg.set_base(&format!("https://example.com/{}", "x".repeat(80)))
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn connect_and_rate_limits_are_independent() -> Result<()> {
        let now = Instant::now();
        let state = Progress::default();
        let mut m = Monitor::new(&MapDownloadSettings::default(), now);
        m.check(now + Duration::from_millis(1999), &state)?;
        assert!(m.check(now + Duration::from_secs(2), &state).is_err());
        for (connect_ms, low_speed_limit, low_speed_time) in [(0, 0, 3), (0, 4000, 0)] {
            let cfg = MapDownloadSettings {
                connect_ms,
                low_speed_limit,
                low_speed_time,
                ..Default::default()
            };
            let mut m = Monitor::new(&cfg, now);
            state.connected.store(false, Ordering::Release);
            m.check(now + Duration::from_secs(500), &state)?;
            state.connected.store(true, Ordering::Release);
            m.check(now + Duration::from_secs(501), &state)?;
            m.check(now + Duration::from_secs(999), &state)?;
        }
        let mut m = Monitor::new(&MapDownloadSettings::default(), now);
        m.check(now, &state)?;
        state.bytes.store(12000, Ordering::Relaxed);
        m.check(now + Duration::from_secs(3), &state)?;
        state.bytes.store(23999, Ordering::Relaxed);
        m.check(now + Duration::from_millis(5999), &state)?;
        assert!(m.check(now + Duration::from_secs(6), &state).is_err());
        Ok(())
    }
    #[test]
    fn mirror_status_size_and_stalled_response() -> Result<()> {
        use std::net::TcpListener;
        for (status, body, length, ok) in [
            (200, "test", 4, true),
            (200, "test", 3, false),
            (302, "test", 4, false),
            (404, "test", 4, false),
        ] {
            let socket = TcpListener::bind("127.0.0.1:0")?;
            let address = format!("http://{}/test", socket.local_addr()?);
            let thread = std::thread::spawn(move || -> Result<()> {
                let (mut peer, _) = socket.accept()?;
                peer.set_read_timeout(Some(Duration::from_secs(3)))?;
                let mut req = Vec::new();
                let mut reader = std::io::BufReader::new(&peer);
                while !req.ends_with(b"\r\n\r\n") {
                    ensure!(std::io::BufRead::read_until(&mut reader, b'\n', &mut req)? > 0);
                }
                assert!(req.starts_with(b"GET /test "));
                write!(
                    peer,
                    "HTTP/1.1 {status} Test\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
                )?;
                Ok(())
            });
            let fetch = Fetch::request(address, 4, &Default::default())?;
            let result = fetch.result.recv_timeout(Duration::from_secs(4))?;
            thread.join().unwrap()?;
            if ok {
                assert_eq!(result?, b"test");
                assert_eq!(fetch.received(), 4);
            } else {
                assert!(result.is_err());
            }
        }
        let socket = TcpListener::bind("127.0.0.1:0")?;
        let cfg = MapDownloadSettings {
            connect_ms: 60,
            ..Default::default()
        };
        let mut fetch = Fetch::request(format!("http://{}/test", socket.local_addr()?), 4, &cfg)?;
        let start = Instant::now();
        loop {
            if let Some(result) = fetch.poll() {
                assert!(result.is_err());
                break;
            }
            ensure!(
                start.elapsed() < Duration::from_secs(2),
                "client did not fall back"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }

    #[test]
    #[ignore = "uses maps.ddnet.org and the original Tutorial map"]
    fn live_map() -> Result<()> {
        use sha2::{Digest, Sha256};
        let expected = fs::read("../ddnet/data/maps/Tutorial.map")?;
        let sha = Sha256::digest(&expected).into();
        let fetch = Fetch::start(
            "Tutorial",
            &sha,
            expected.len(),
            &MapDownloadSettings::default(),
        )?;
        let data = fetch.result.recv_timeout(Duration::from_secs(20))??;
        ensure!(data == expected, "map content mismatch");
        assert_eq!(fetch.received(), expected.len());
        Ok(())
    }
    #[test]
    fn url_and_atomic_write() {
        let url = MapDownloadSettings::default().url("A #?%", &[0xab; 32]);
        assert_eq!(
            url,
            format!(
                "https://maps.ddnet.org/A%20%23%3F%25_{}.map",
                "ab".repeat(32)
            )
        );
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let target = dir.join("a.map");
        store(&target, b"first").unwrap();
        store(&target, b"next").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"next");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }
}
