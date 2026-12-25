//! Each favorite can refer to several 0.6 or 0.7 endpoints. A pending console
//! group is not visible to the browser until end_favorite_group.
use super::*;
use serde_json::json;
const MAX_ADDRESSES: usize = 16;
const MAX_SAVED: usize = 512;

#[derive(Default, Clone)]
struct Favorite {
    peers: BTreeMap<SocketAddr, bool>,
    allow_ping: bool,
}
#[derive(Default)]
pub struct Favorites {
    saved: Vec<Favorite>,
    index: BTreeMap<SocketAddr, bool>,
    pending: Option<Favorite>,
}

fn address(s: &str) -> Result<SocketAddr> {
    let s = s
        .strip_prefix("tw-0.6+udp://")
        .or_else(|| s.strip_prefix("tw-0.7+udp://"))
        .unwrap_or(s);
    let a = s
        .parse::<SocketAddr>()
        .or_else(|_| s.parse().map(|ip| SocketAddr::new(ip, 8303)))
        .context("expected IP[:port]")?;
    ensure!(
        a.port() != 0
            && !a.ip().is_unspecified()
            && !a.ip().is_multicast()
            && !matches!(a.ip(),std::net::IpAddr::V4(ip) if ip.is_broadcast()),
        "invalid address"
    );
    Ok(a)
}

impl Favorites {
    pub fn contains(&self, a: &SocketAddr) -> bool {
        self.index.contains_key(a)
    }
    pub(super) fn preferred(&self, entry: &Entry) -> Option<(SocketAddr, bool)> {
        entry
            .all_addresses()
            .find_map(|a| self.index.get(a).map(|&seven| (*a, seven)))
    }
    pub(super) fn toggle_entry(&mut self, entry: &Entry) {
        if entry.starred(self) {
            for addr in entry.all_addresses() {
                self.remove(addr);
            }
        } else {
            self.toggle(&entry.addresses, entry.sixup);
        }
    }
    fn insert(&mut self, entry: Favorite) -> Result<()> {
        ensure!(
            !entry.peers.is_empty() && entry.peers.len() <= MAX_ADDRESSES,
            "expected 1 to 16 addresses"
        );
        ensure!(
            self.index.len() + entry.peers.keys().filter(|a| !self.contains(a)).count()
                <= MAX_SAVED,
            "favorite limit reached"
        );
        for old in &mut self.saved {
            old.peers.retain(|ip, _| !entry.peers.contains_key(ip));
        }
        self.saved.retain(|e| !e.peers.is_empty());
        self.index.extend(&entry.peers);
        self.saved.push(entry);
        Ok(())
    }
    fn remove(&mut self, addr: &SocketAddr) {
        if let Some(i) = self.saved.iter().position(|e| e.peers.contains_key(addr)) {
            for a in self.saved.swap_remove(i).peers.into_keys() {
                self.index.remove(&a);
            }
        }
    }
    pub fn toggle(&mut self, peers: &[SocketAddr], seven: bool) {
        if peers.iter().any(|a| self.contains(a)) {
            for a in peers {
                self.remove(a);
            }
        } else {
            let _ = self.insert(Favorite {
                peers: peers.iter().map(|&a| (a, seven)).collect(),
                allow_ping: false,
            });
        }
    }
    pub fn command(&mut self, cmd: &str, args: &[String]) -> Result<()> {
        match cmd {
            "begin_favorite_group" => {
                ensure!(args.is_empty(), "unexpected argument");
                self.pending = Some(Favorite::default());
            }
            "end_favorite_group" => {
                ensure!(args.is_empty(), "unexpected argument");
                let group = self.pending.take().context("no open favorite group")?;
                self.insert(group)?;
            }
            "add_favorite" => {
                let a = address(args.first().context("missing IP")?)?;
                let seven = args[0].starts_with("tw-0.7+udp://");
                let allow = args.get(1).is_some_and(|v| v == "allow_ping");
                ensure!(
                    args.len() == 1 || (args.len() == 2 && allow),
                    "add_favorite IP[:port] [allow_ping]"
                );
                if let Some(group) = &mut self.pending {
                    ensure!(
                        group.peers.len() < MAX_ADDRESSES || group.peers.contains_key(&a),
                        "16 addresses per favorite"
                    );
                    group.peers.insert(a, seven);
                    group.allow_ping |= allow;
                } else {
                    self.insert(Favorite {
                        peers: [(a, seven)].into(),
                        allow_ping: allow,
                    })?;
                }
            }
            "remove_favorite" => {
                ensure!(args.len() == 1, "remove_favorite IP[:port]");
                self.remove(&address(&args[0])?);
            }
            _ => bail!("unknown favorite command"),
        }
        Ok(())
    }
    pub fn load(&mut self, v: &Value) {
        *self = Self::default();
        for item in v["favorites"]
            .as_array()
            .into_iter()
            .flatten()
            .take(MAX_SAVED)
        {
            let group = if let Some(s) = item.as_str() {
                let Ok(a) = address(s) else { continue };
                Favorite {
                    peers: [(a, s.starts_with("tw-0.7+udp://"))].into(),
                    allow_ping: false,
                }
            } else {
                let Some(peers) = item["addresses"]
                    .as_array()
                    .filter(|a| a.len() <= MAX_ADDRESSES)
                else {
                    continue;
                };
                let Some(peers) = peers
                    .iter()
                    .map(|v| {
                        let s = v.as_str()?;
                        Some((address(s).ok()?, s.starts_with("tw-0.7+udp://")))
                    })
                    .collect::<Option<_>>()
                else {
                    continue;
                };
                Favorite {
                    peers,
                    allow_ping: item["allow_ping"] == true,
                }
            };
            let _ = self.insert(group);
        }
    }
    pub fn save(&self, v: &mut Value) {
        v["favorites"] = Value::Array(
            self.saved
                .iter()
                .map(|g| {
                    let addresses = g
                        .peers
                        .iter()
                        .map(|(a, &seven)| {
                            if seven {
                                format!("tw-0.7+udp://{a}")
                            } else {
                                a.to_string()
                            }
                        })
                        .collect::<Vec<_>>();
                    if !g.allow_ping && addresses.len() == 1 {
                        json!(addresses[0])
                    } else {
                        json!({"addresses":addresses,"allow_ping":g.allow_ping})
                    }
                })
                .collect(),
        );
    }
    fn missing(&self, entries: &[Entry]) -> Vec<Favorite> {
        let recorded = entries
            .iter()
            .flat_map(|e| e.all_addresses().copied())
            .collect::<BTreeSet<_>>();
        self.saved
            .iter()
            .filter(|g| g.allow_ping && g.peers.keys().all(|a| !recorded.contains(a)))
            .cloned()
            .collect()
    }
}

impl Browser {
    // Only explicitly opted-in favorites missing from the public list
    // receive a direct request, and only while opening the favorites view.
    pub fn cancel_probes(&mut self) {
        self.probes = None;
        self.probe_token = None;
    }
    pub fn probe_favorites(&mut self) {
        self.cancel_probes();
        if self.lan || !self.favorites_only || self.pending.is_some() || self.pages.limit == 0 {
            return;
        }
        let missing = self.favorites.missing(&self.entries);
        if missing.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.probes = Some(rx);
        // A fixed contact port cannot be bound by several workers at once.
        let cap = if self.contact.port() == 0 { 8 } else { 1 };
        let workers = missing.len().min(self.pages.limit).min(cap);
        let token = std::sync::Arc::new(());
        self.probe_token = Some(token.clone());
        let pending = std::sync::Arc::new(std::sync::Mutex::new(missing.into_iter()));
        for _ in 0..workers {
            let token = std::sync::Arc::downgrade(&token);
            let tx = tx.clone();
            let pending = pending.clone();
            let contact = self.contact.clone();
            std::thread::spawn(move || {
                loop {
                    let Some(group) = pending.lock().unwrap().next() else {
                        break;
                    };
                    for (&peer, &seven) in &group.peers {
                        if token.strong_count() == 0 {
                            return;
                        }
                        let found = contact.query_server(peer, seven).ok().map(|(info, ping)| {
                            (
                                seven,
                                LanServer {
                                    protocol: if seven {
                                        LanProtocol::Seven
                                    } else {
                                        LanProtocol::Six
                                    },
                                    address: peer,
                                    info,
                                    ping,
                                },
                            )
                        });
                        let done = found.is_some();
                        if tx.send(found).is_err() {
                            return;
                        }
                        if done {
                            break;
                        }
                    }
                }
            });
        }
    }
    pub(super) fn poll_favorites(&mut self) {
        let Some(rx) = &self.probes else { return };
        let mut updated = false;
        loop {
            match rx.try_recv() {
                Ok(Some((seven, server)))
                    if self
                        .favorites
                        .saved
                        .iter()
                        .any(|g| g.allow_ping && g.peers.get(&server.address) == Some(&seven)) =>
                {
                    if self
                        .entries
                        .iter()
                        .any(|e| e.all_addresses().any(|a| *a == server.address))
                    {
                        continue;
                    }
                    let mut entry = local(server);
                    entry.country.clear();
                    entry.direct = true;
                    self.groups.assign(std::slice::from_mut(&mut entry));
                    self.entries.push(entry);
                    updated = true;
                }
                Ok(_) => {}
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.probes = None;
                    break;
                }
            }
        }
        if updated {
            self.search_preserving_selection();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_defer_merge_remove_and_restore() -> Result<()> {
        let mut f = Favorites::default();
        f.load(&json!({"favorites":["127.0.0.1:8303"]}));
        let a = address("127.0.0.1")?;
        let b = address("tw-0.6+udp://[::1]:8303")?;
        let c = address("127.0.0.2:8304")?;
        assert!(f.contains(&a));
        f.command("begin_favorite_group", &[])?;
        f.command("add_favorite", &[a.to_string()])?;
        f.command("add_favorite", &[b.to_string(), "allow_ping".into()])?;
        assert!(!f.contains(&b));
        f.command("end_favorite_group", &[])?;
        assert!(f.contains(&b));
        assert_eq!(f.missing(&[]).len(), 1);
        let mut v = json!({});
        f.save(&mut v);
        let mut g = Favorites::default();
        g.load(&v);
        assert_eq!(g.missing(&[]).len(), 1);
        g.remove(&b);
        assert!(!g.contains(&a));
        f.toggle(&[c], false);
        assert!(f.contains(&c));
        f.command("add_favorite", &[b.to_string()])?;
        f.remove(&a);
        assert!(f.contains(&b) && f.contains(&c));
        assert!(f.missing(&[]).is_empty());
        Ok(())
    }
    #[test]
    fn mixed_protocol_favorite_roundtrip() -> Result<()> {
        let mut f = Favorites::default();
        let seven = "tw-0.7+udp://127.0.0.1:8303";
        f.command("begin_favorite_group", &[])?;
        f.command("add_favorite", &[seven.into()])?;
        f.command("add_favorite", &["[::1]:8304".into()])?;
        f.command("end_favorite_group", &[])?;
        let mut v = json!({});
        f.save(&mut v);
        f.load(&v);
        assert!(f.saved[0].peers[&address(seven)?]);
        assert!(!f.saved[0].peers[&address("[::1]:8304")?]);
        assert!(f.missing(&[]).is_empty());
        Ok(())
    }
    #[test]
    fn invalid_group_is_bounded_and_not_saved() -> Result<()> {
        let mut f = Favorites::default();
        assert!(f.command("end_favorite_group", &[]).is_err());
        for s in [
            "0.0.0.0:1",
            "[::]:0",
            "tw-0.8+udp://127.0.0.1:8303",
            "bad",
            "255.255.255.255:8303",
        ] {
            assert!(f.command("add_favorite", &[s.into()]).is_err(), "{s}");
        }
        f.command("begin_favorite_group", &[])?;
        for n in 1..=16 {
            f.command("add_favorite", &[format!("127.0.0.1:{n}")])?;
        }
        assert!(f.command("add_favorite", &["127.0.0.1:17".into()]).is_err());
        let mut v = json!({});
        f.save(&mut v);
        assert_eq!(v["favorites"], json!([]));
        f.command("end_favorite_group", &[])?;
        assert_eq!(f.index.len(), 16);
        Ok(())
    }
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn opted_in_private_favorite_on_original_server() -> Result<()> {
        for seven in [false, true] {
            let (_server, peer) = if seven {
                crate::test_server::start_with(&["sv_sixup 1"])?
            } else {
                crate::test_server::start()?
            };
            let endpoint = if seven {
                format!("tw-0.7+udp://{peer}")
            } else {
                peer.to_string()
            };
            let mut b = Browser {
                favorites_only: true,
                ..Default::default()
            };
            b.favorites
                .command("add_favorite", std::slice::from_ref(&endpoint))?;
            b.probe_favorites();
            assert!(b.probes.is_none());
            b.favorites
                .command("add_favorite", &[endpoint.clone(), "allow_ping".into()])?;
            b.probe_favorites();
            let start = Instant::now();
            while b.probes.is_some() {
                b.poll();
                ensure!(start.elapsed() < Duration::from_secs(4), "probe timeout");
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(b.filtered, [0]);
            assert_eq!(b.entries[0].map, "Tutorial");
            assert!(matches!(b.entries[0].ping, Ping::Measured(_)));
            b.favorites_only = false;
            b.search();
            assert!(b.filtered.is_empty());
            assert_eq!(b.entries[0].endpoint(), endpoint);
        }
        Ok(())
    }
}
