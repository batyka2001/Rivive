//! A measurement applies to every port on a host. A server with several
//! advertised addresses gets the best known latency among them.
use super::*;
use std::{net::IpAddr, path::PathBuf, thread::JoinHandle};

const LIMIT: usize = 2048;
type Sample = (IpAddr, u16);

#[derive(Default)]
pub(super) struct Cache {
    recent: Vec<Sample>,
    values: BTreeMap<IpAddr, u16>,
    disk: Option<Writer>,
}
struct Writer {
    tx: mpsc::Sender<Sample>,
    handle: JoinHandle<()>,
}

fn update(history: &mut Vec<Sample>, sample: Sample) -> Option<IpAddr> {
    history.retain(|(ip, _)| *ip != sample.0);
    history.push(sample);
    (history.len() > LIMIT).then(|| history.remove(0).0)
}

impl Cache {
    fn open(path: PathBuf) -> Self {
        let mut history = Vec::new();
        if let Ok(file) = std::fs::File::open(&path)
            && let Ok(rows) = serde_json::from_reader::<_, Vec<Sample>>(file.take(160 * 1024))
        {
            for &row in &rows[rows.len().saturating_sub(LIMIT)..] {
                if row.1 <= 999 {
                    update(&mut history, row);
                }
            }
        }
        let values = history.iter().copied().collect();
        let recent = history.clone();
        let (tx, rx) = mpsc::channel();
        let disk = std::thread::Builder::new()
            .name("ping-cache".into())
            .spawn(move || {
                while let Ok(first) = rx.recv() {
                    for sample in std::iter::once(first).chain(rx.try_iter()) {
                        update(&mut history, sample);
                    }
                    if let Ok(bytes) = serde_json::to_vec(&history) {
                        let _ = rivive::store_cache_file(&path, &bytes);
                    }
                }
            })
            .ok()
            .map(|handle| Writer { tx, handle });
        Self {
            recent,
            values,
            disk,
        }
    }
    fn record(&mut self, host: IpAddr, ms: u128) {
        let ms = ms.min(999) as u16;
        if self.values.insert(host, ms) == Some(ms) {
            return;
        }
        if let Some(old) = update(&mut self.recent, (host, ms)) {
            self.values.remove(&old);
        }
        if let Some(writer) = &self.disk {
            let _ = writer.tx.send((host, ms));
        }
    }
    fn best(&self, addresses: &[SocketAddr]) -> Option<u128> {
        addresses
            .iter()
            .filter_map(|a| self.values.get(&a.ip()))
            .min()
            .copied()
            .map(u128::from)
    }
}
impl Drop for Cache {
    fn drop(&mut self) {
        if let Some(Writer { tx, handle }) = self.disk.take() {
            drop(tx);
            let _ = handle.join();
        }
    }
}

impl Browser {
    pub fn open_ping_cache(&mut self, path: PathBuf) {
        self.latency = Cache::open(path);
    }
    pub fn record_ping(&mut self, addr: SocketAddr, ping: Ping) {
        if let Ping::Measured(ms) = ping {
            self.latency.record(addr.ip(), ms);
            for e in &mut self.entries {
                if e.addresses.iter().any(|a| a.ip() == addr.ip())
                    && let Some(best) = self.latency.best(&e.addresses)
                {
                    e.ping = Ping::Measured(best);
                }
            }
        } else {
            // A failed query affects only the requested endpoint.
            for e in self.entries.iter_mut().filter(|e| e.address == addr) {
                e.ping = ping;
            }
        }
        if self.sort == Sort::Latency
            || self.sort == Sort::Favorites
            || (self.sort == Sort::Players && self.order == 2)
        {
            self.search_preserving_selection();
        }
    }
    pub(super) fn restore_ping(&mut self) {
        for e in &mut self.entries {
            if matches!(e.ping, Ping::Unknown | Ping::Estimated(_))
                && let Some(ms) = self.latency.best(&e.addresses)
            {
                e.ping = Ping::Measured(ms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_address_minimum_and_timeout_isolation() -> Result<()> {
        let mut b=Browser {
            entries:parse(br#"{"servers":[
                {"addresses":["tw-0.6+udp://127.0.0.1:8303"],"info":{"name":"A"}},
                {"addresses":["tw-0.6+udp://127.0.0.1:8304","tw-0.6+udp://[::1]:8305"],"info":{"name":"B"}},
                {"addresses":["tw-0.6+udp://127.0.0.2:8303"],"info":{"name":"C"}}
            ]}"#)?,
            ..Default::default()
        };
        let a = "127.0.0.1:8303".parse()?;
        b.record_ping(a, Ping::Measured(31));
        assert!(matches!(b.entries[1].ping, Ping::Measured(31)));
        b.record_ping("[::1]:8307".parse()?, Ping::Measured(9));
        assert!(matches!(b.entries[1].ping, Ping::Measured(9)));
        b.record_ping(a, Ping::Measured(1205));
        assert!(matches!(b.entries[0].ping, Ping::Measured(999)));
        b.record_ping(a, Ping::Timeout);
        assert!(matches!(b.entries[0].ping, Ping::Timeout));
        assert!(matches!(b.entries[1].ping, Ping::Measured(9)));
        assert!(matches!(b.entries[2].ping, Ping::Unknown));
        Ok(())
    }
    #[test]
    fn bounded_cache_keeps_updated_hosts() {
        let mut cache = Cache::default();
        for i in 0..LIMIT {
            cache.record(IpAddr::V4((i as u32).into()), 50);
        }
        cache.record(IpAddr::V4(0.into()), 30);
        cache.record(IpAddr::V4((LIMIT as u32).into()), 40);
        assert_eq!(cache.values.len(), LIMIT);
        assert_eq!(cache.values.get(&IpAddr::V4(0.into())), Some(&30));
        assert!(!cache.values.contains_key(&IpAddr::V4(1.into())));
    }
    #[test]
    fn persist_reopen_and_recover() -> Result<()> {
        let path = std::env::temp_dir().join(format!("rivive-ping-{}.json", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"broken")?;
        let addr: SocketAddr = "[2001:db8::1]:8303".parse()?;
        {
            let mut cache = Cache::open(path.clone());
            assert_eq!(cache.best(&[addr]), None);
            cache.record(addr.ip(), 21);
            cache.record(addr.ip(), 12);
            cache.record("192.0.2.1".parse()?, 77);
        }
        let cache = Cache::open(path.clone());
        assert_eq!(cache.best(&["[2001:db8::1]:8400".parse()?]), Some(12));
        assert_eq!(cache.best(&["192.0.2.1:8303".parse()?]), Some(77));
        std::fs::remove_file(path)?;
        Ok(())
    }
}
