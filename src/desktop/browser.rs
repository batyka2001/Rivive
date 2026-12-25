mod communities;
mod favorites;
mod filters;
mod icons;
mod latency;
mod ordering;
mod pages;
mod ranks;
use anyhow::{Context, Result, bail, ensure};
use communities::{Groups, Tag};
use favorites::Favorites;
pub(super) use filters::{Filters, NAMES};
use ordering::Location;
pub use ordering::Sort;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    net::SocketAddr,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

use rivive::server_info::{LanServer, Player};
#[derive(Clone, Copy, Debug, Default)]
pub enum Ping {
    #[default]
    Unknown,
    Pending,
    Timeout,
    Measured(u128),
    Estimated(u16),
}
fn local(server: LanServer) -> Entry {
    let LanServer {
        address,
        info,
        ping,
    } = server;
    Entry {
        sixup: false,
        addresses: vec![address],
        direct: false,
        group: Default::default(),
        clients: info.roster,
        address,
        name: info.name,
        version: info.version,
        score: Score::parse("", &info.game_type),
        map: info.map,
        mode_color: ordering::mode_color(&info.game_type),
        mode: info.game_type,
        location: Location::Unknown,
        country: "LAN".into(),
        players: info.clients as usize,
        capacity: info.max_clients as usize,
        locked: info.password,
        playing: (info.players as usize, info.max_players as usize),
        login: false,
        connecting: [0; 2],
        search: String::new(),
        ping: Ping::Measured(ping.as_millis()),
    }
    .indexed()
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Score {
    Points,
    Time,
    Legacy,
}
impl Score {
    fn parse(kind: &str, mode: &str) -> Self {
        if kind.starts_with("time") {
            return Self::Time;
        }
        let mode = mode.to_ascii_lowercase();
        if !kind.starts_with("points") && (mode.contains("race") || mode.contains("fastcap")) {
            Self::Legacy
        } else {
            Self::Points
        }
    }
    fn format(self, value: i32) -> String {
        let seconds = match self {
            Self::Points => return value.to_string(),
            Self::Legacy if !matches!(value.unsigned_abs(), 0 | 9999) => value.unsigned_abs(),
            Self::Time if value >= 0 => value as u32,
            _ => return "—".into(),
        };
        format!(
            "{:02}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}
pub struct Entry {
    score: Score,
    pub version: String,
    pub sixup: bool,
    pub ping: Ping,
    pub clients: Vec<Player>,
    pub address: SocketAddr,
    pub addresses: Vec<SocketAddr>,
    direct: bool,
    pub group: std::sync::Arc<Tag>,
    pub name: String,
    pub map: String,
    pub mode: String,
    pub mode_color: super::Color,
    location: Location,
    pub country: String,
    pub players: usize,
    pub capacity: usize,
    pub locked: bool,
    pub login: bool,
    playing: (usize, usize),
    connecting: [usize; 2],
    search: String,
}
impl Entry {
    pub fn timed(&self) -> bool {
        self.score != Score::Points
    }
    pub fn score_label(&self, score: i32) -> String {
        self.score.format(score)
    }
    pub fn endpoint(&self) -> String {
        if self.sixup {
            format!("tw-0.7+udp://{}", self.address)
        } else {
            self.address.to_string()
        }
    }
    fn indexed(mut self) -> Self {
        let timed = self.timed();
        self.clients.sort_by(|a, b| {
            b.playing
                .cmp(&a.playing)
                .then_with(|| (timed && a.score < 0).cmp(&(timed && b.score < 0)))
                .then_with(|| {
                    if self.score == Score::Time {
                        a.score.cmp(&b.score)
                    } else {
                        b.score.cmp(&a.score)
                    }
                })
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        self.search = format!(
            "{} {} {} {} {}",
            self.name, self.map, self.mode, self.country, self.address
        )
        .to_lowercase();
        for p in &self.clients {
            if filters::connecting(p) {
                self.connecting[0] += 1;
                self.connecting[1] += usize::from(p.playing);
                continue;
            }
            self.search.push(' ');
            self.search.push_str(&p.name.to_lowercase());
            self.search.push(' ');
            self.search.push_str(&p.clan.to_lowercase());
        }
        self
    }
}
fn clean(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(128)
        .collect()
}
fn parse(bytes: &[u8]) -> Result<Vec<Entry>> {
    let doc: Value = serde_json::from_slice(bytes)?;
    let servers = doc["servers"]
        .as_array()
        .context("invalid master response")?;
    let mut entries = Vec::new();
    for server in servers.iter().take(20000) {
        let addresses_for = |prefix: &str| {
            server["addresses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|value| {
                    value
                        .as_str()?
                        .strip_prefix(prefix)?
                        .parse::<SocketAddr>()
                        .ok()
                })
                .filter(|peer| {
                    peer.port() != 0 && !peer.ip().is_unspecified() && !peer.ip().is_multicast()
                })
                .take(16)
                .collect::<Vec<_>>()
        };
        let mut addresses = addresses_for("tw-0.6+udp://");
        let sixup = addresses.is_empty();
        if sixup {
            addresses = addresses_for("tw-0.7+udp://");
        }
        let Some(&address) = addresses.first() else {
            continue;
        };
        let info = &server["info"];
        let name = clean(&info["name"]);
        if name.is_empty() {
            continue;
        }
        let map = clean(&info["map"]["name"]);
        let mode = clean(&info["game_type"]);
        let country = clean(&server["location"])
            .split(':')
            .next_back()
            .unwrap_or("")
            .to_uppercase();
        let players = info["clients"].as_array().map_or(0, Vec::len);
        let capacity = info["max_clients"].as_u64().unwrap_or(0) as usize;
        let locked = info["passworded"].as_bool().unwrap_or(false);
        let clients: Vec<_> = info["clients"]
            .as_array()
            .into_iter()
            .flatten()
            .take(128)
            .map(|p| Player {
                name: clean(&p["name"]),
                clan: clean(&p["clan"]),
                country: p["country"]
                    .as_i64()
                    .and_then(|n| i32::try_from(n).ok())
                    .unwrap_or(-1),
                playing: p["is_player"].as_bool().unwrap_or(true),
                score: p["score"]
                    .as_i64()
                    .and_then(|v| i32::try_from(v).ok())
                    .unwrap_or_default(),
            })
            .collect();
        entries.push(
            Entry {
                version: clean(&info["version"]),
                score: Score::parse(
                    info["client_score_kind"].as_str().unwrap_or_default(),
                    &mode,
                ),
                sixup,
                ping: Ping::Unknown,
                login: info["requires_login"].as_bool().unwrap_or(false),
                playing: (
                    clients.iter().filter(|p| p.playing).count(),
                    info["max_players"]
                        .as_u64()
                        .map_or(capacity, |n| n as usize),
                ),
                connecting: [0; 2],
                clients,
                address,
                addresses,
                direct: false,
                group: Default::default(),
                name,
                map,
                mode_color: ordering::mode_color(&mode),
                mode,
                location: Location::parse(server["location"].as_str().unwrap_or("")),
                country,
                players,
                capacity,
                locked,
                search: String::new(),
            }
            .indexed(),
        );
    }
    ensure!(!entries.is_empty(), "no compatible servers");
    // Stable browser sorts use the original master order to break ties.
    Ok(entries)
}
#[cfg(test)]
fn fetch() -> Result<Vec<Entry>> {
    fetch_from(0).map(|(list, _)| list)
}
fn master_url(index: u8) -> String {
    format!("https://master{index}.ddnet.org/ddnet/15/servers.json")
}
fn fetch_from(preferred: u8) -> Result<(Vec<Entry>, u8)> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .timeout_connect(Duration::from_secs(3))
        .build();
    let mut error = String::new();
    let mut order = [1, 2, 3, 4];
    if let Some(i) = order.iter().position(|&n| n == preferred) {
        order[..=i].rotate_right(1);
    }
    for n in order {
        let url = master_url(n);
        let request = || -> Result<_> {
            let response = agent.get(&url).call()?;
            let mut data = Vec::new();
            response
                .into_reader()
                .take(16 * 1024 * 1024)
                .read_to_end(&mut data)?;
            parse(&data)
        };
        match request() {
            Ok(list) => return Ok((list, n)),
            Err(e) => error = e.to_string(),
        }
    }
    bail!("Server list unavailable: {error}")
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Available,
    Playing,
    Friends,
}
impl Filter {
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Available,
            Self::Available => Self::Playing,
            Self::Playing => Self::Friends,
            Self::Friends => Self::All,
        }
    }
}
type ServerList = Receiver<Result<(Vec<Entry>, u8)>>;
#[derive(Default)]
pub struct Browser {
    pub pages: pages::Pages,
    probe_token: Option<std::sync::Arc<()>>,
    pub contact: rivive::UdpBinding,
    pub favorites: Favorites,
    probes: Option<Receiver<Option<(bool, LanServer)>>>,
    pub groups: Groups,
    pub ranks: ranks::Ranks,
    pub friends: rivive::Contacts,
    pub favorites_only: bool,
    pub category: Filter,
    pub sort: Sort,
    pub order: u8,
    location: Location,
    pub details: Option<usize>,
    pub entries: Vec<Entry>,
    pub filtered: Vec<usize>,
    pub filter: String,
    pub filters: Filters,
    pub filter_field: Option<usize>,
    pub selected: usize,
    pub first: usize,
    pub scrolling: bool,
    pub motion: pages::Scroll,
    pub status: String,
    pending: Option<ServerList>,
    pub lan: bool,
    latency: latency::Cache,
    measuring: Option<Receiver<(SocketAddr, Ping)>>,
}
impl Browser {
    pub fn reset_filters(&mut self) {
        self.filters = Filters::default();
        self.groups.reset();
        self.cancel_probes();
        self.favorites_only = false;
        self.category = Filter::All;
        self.filter.clear();
        self.search();
    }
    pub fn measure(&mut self) {
        let Some(&id) = self.filtered.get(self.selected) else {
            return;
        };
        if self.measuring.is_some() {
            return;
        }
        let address = self.entries[id].address;
        let seven = self.entries[id].sixup;
        self.entries[id].ping = Ping::Pending;
        let (tx, rx) = mpsc::channel();
        self.measuring = Some(rx);
        let contact = self.contact.clone();
        std::thread::spawn(move || {
            let ping = contact
                .query_server(address, seven)
                .map_or(Ping::Timeout, |(_, t)| Ping::Measured(t.as_millis()));
            let _ = tx.send((address, ping));
        });
    }
    pub fn refresh(&mut self) {
        if self.pending.is_some() {
            return;
        }
        if !self.ready_to_fetch() {
            self.pages.retry = self.entries.is_empty();
            return;
        }
        self.pages.retry = false;
        if !self.lan {
            self.groups.refresh();
            self.ranks.retry();
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.cancel_probes();
        self.status = "Loading servers…".into();
        let lan = self.lan;
        let preferred = self.pages.master;
        let contact = self.contact.clone();
        std::thread::spawn(move || {
            let _ = tx.send(if lan {
                contact
                    .discover_lan()
                    .map(|list| (list.into_iter().map(local).collect(), 0))
            } else {
                fetch_from(preferred)
            });
        });
    }
    pub(super) fn search_preserving_selection(&mut self) {
        let selected = self.filtered.get(self.selected).copied();
        self.restore_selected(selected);
    }
    fn restore_selected(&mut self, selected: Option<usize>) {
        let details = self.details;
        let first = self.first;
        self.search();
        if let Some(i) = self.filtered.iter().position(|&id| Some(id) == selected) {
            self.selected = i;
            self.first = first.min(i);
            self.select(0, 12);
            self.motion.advance(self.first, 0, 0.);
            self.details = details;
        }
    }
    pub fn poll(&mut self) {
        if self.pages.retry {
            self.refresh();
        }
        self.poll_favorites();
        if self.groups.poll() && !self.lan {
            self.groups.assign(&mut self.entries);
            self.search_preserving_selection();
        }
        if let Some((addr, ping)) = self.measuring.as_ref().and_then(|r| r.try_recv().ok()) {
            self.measuring = None;
            self.record_ping(addr, ping);
        }
        if let Some(result) = self.pending.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.pending = None;
            match result {
                Ok((list, master)) => {
                    if master != 0 {
                        self.pages.master = master;
                    }
                    let old = self
                        .filtered
                        .get(self.selected)
                        .map(|&id| self.entries[id].address);
                    self.entries = list;
                    if !self.lan {
                        self.groups.assign(&mut self.entries);
                    }
                    self.restore_ping();
                    self.status.clear();
                    let selected = old.and_then(|addr| {
                        self.entries
                            .iter()
                            .position(|e| e.addresses.contains(&addr))
                    });
                    self.restore_selected(selected);
                }
                Err(e) => self.status = e.to_string(),
            }
            self.probe_favorites();
        }
    }
    pub fn search(&mut self) {
        self.motion = Default::default();
        self.pages.contacts.dirty = true;
        self.estimate_latency();
        let query = self.filter.to_lowercase();
        let groups_enabled = !self.lan && self.groups.ready();
        if groups_enabled {
            self.groups.recount(&self.entries);
        }
        {
            let group_filter = self.groups.predicate();
            let accept = self.filters.predicate(&self.friends);
            self.filtered = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    if self.favorites_only {
                        s.addresses.iter().any(|a| self.favorites.contains(a))
                    } else {
                        !s.direct
                    }
                })
                .filter(|(_, s)| !groups_enabled || group_filter(&s.group))
                .filter(|(_, s)| accept(s))
                .filter(|(_, s)| {
                    self.lan
                        || !self.filters.br_filter_unfinished_map
                        || !self.ranks.finished(&s.group.id, &s.map)
                })
                .filter(|(_, s)| match self.category {
                    Filter::All => true,
                    Filter::Available => {
                        let (n, cap) = self.filters.slots(s);
                        !s.locked && !s.login && n < cap
                    }
                    Filter::Playing => {
                        s.playing.0
                            > if self.filters.br_filter_connecting_players {
                                s.connecting[1]
                            } else {
                                0
                            }
                    }
                    Filter::Friends => s
                        .clients
                        .iter()
                        .any(|p| self.friends.contains(&p.name, &p.clan)),
                })
                .filter(|(_, s)| {
                    query.split_whitespace().all(|w| {
                        s.search.contains(w)
                            || s.group.search.contains(w)
                            || (!self.filters.br_filter_connecting_players
                                && s.connecting[0] > 0
                                && "(connecting)".contains(w))
                    })
                })
                .map(|(i, _)| i)
                .collect();
        }
        self.sort_filtered();
        self.selected = 0;
        self.first = 0;
        self.details = None;
    }
    pub fn favorite(&mut self, id: usize) {
        self.cancel_probes();
        self.favorites
            .toggle(&self.entries[id].addresses, self.entries[id].sixup);
        if self.sort == Sort::Favorites && !self.favorites_only {
            self.search_preserving_selection();
        }
        if self.favorites_only {
            let previous = self.selected;
            self.search();
            self.selected = previous.min(self.filtered.len().saturating_sub(1));
        }
    }
    pub fn toggle_friend(&mut self, name: &str, clan: &str) {
        self.pages.contacts.dirty = true;
        if !self.friends.remove(name, clan) {
            let _ = self.friends.add(name, clan);
        }
    }
    pub(super) fn scroll_to(&mut self, fraction: f32, rows: usize) {
        let row = self.selected.saturating_sub(self.first);
        self.first = (fraction.clamp(0., 1.) * self.filtered.len().saturating_sub(rows) as f32)
            .round() as usize;
        self.selected = (self.first + row).min(self.filtered.len().saturating_sub(1));
    }
    pub fn select(&mut self, delta: isize, rows: usize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.filtered.len().saturating_sub(1));
        self.first = self
            .first
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(rows));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_scores_precede_unfinished_players_and_spectators() -> Result<()> {
        let list=parse(br#"{"servers":[{"addresses":["tw-0.6+udp://127.0.0.1:8303"],"info":{"name":"Room","client_score_kind":"time","clients":[{"name":"D","score":0,"is_player":false},{"name":"C","score":-9999},{"name":"B","score":123},{"name":"A","score":61}]}}]}"#)?;
        assert_eq!(
            list[0]
                .clients
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["A", "B", "C", "D"]
        );
        assert_eq!(list[0].score_label(61), "00:01:01");
        assert_eq!(list[0].score_label(-1), "—");
        assert_eq!(Score::parse("", "DDRace").format(-3601), "01:00:01");
        assert_eq!(Score::parse("points", "DDRace").format(-2), "-2");
        Ok(())
    }
    #[test]
    fn scrollbar_keeps_the_selected_row_visible() {
        let mut b = Browser {
            filtered: (0..100).collect(),
            selected: 8,
            ..Default::default()
        };
        for (ratio, first) in [(0.5, 44), (1.2, 88), (-0.2, 0)] {
            b.scroll_to(ratio, 12);
            assert_eq!((b.first, b.selected), (first, first + 8));
        }
        b.filtered.clear();
        b.scroll_to(0.5, 12);
        assert_eq!((b.first, b.selected), (0, 0));
    }
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn selected_server_latency() -> Result<()> {
        use std::time::Instant;
        let (_server, address) = crate::test_server::start()?;
        let (info, ping) = rivive::server_info::query(address)?;
        let mut b = Browser {
            entries: vec![local(LanServer {
                info,
                address,
                ping,
            })],
            lan: true,
            ..Default::default()
        };
        b.search();
        assert_eq!(b.entries[0].map, "Tutorial");
        b.measure();
        assert!(matches!(b.entries[0].ping, Ping::Pending));
        let start = Instant::now();
        while b.measuring.is_some() {
            b.poll();
            ensure!(start.elapsed() < Duration::from_secs(3), "ping failed");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(matches!(b.entries[0].ping, Ping::Measured(_)));
        Ok(())
    }
    #[test]
    fn filter_by_mode_map_and_country() {
        let entries=parse(br#"{"servers":[{"addresses":["tw-0.7+udp://127.0.0.1:8303"],"info":{"name":"other"}},{"addresses":["tw-0.6+udp://127.0.0.1:8303"],"location":"eu:de","info":{"name":"Race","game_type":"DDRace","map":{"name":"Tutorial"},"max_clients":64,"clients":[{}]}}]}"#).unwrap();
        let mut b = Browser {
            entries,
            filter: "DE tut ddrace".into(),
            ..Default::default()
        };
        b.search();
        assert_eq!(b.filtered, [1]);
        assert!(b.entries[0].sixup && !b.entries[1].sixup);
        assert_eq!(b.entries[1].players, 1);
        b.filter = "ctf".into();
        b.search();
        assert!(b.filtered.is_empty());
    }
    #[test]
    fn favorites_players_friends_and_sorting() {
        let entries=parse(br#"{"servers":[
        {"addresses":["tw-0.6+udp://127.0.0.1:8303"],"info":{"name":"Zulu","map":{"name":"Tutorial"},"max_clients":1,"clients":[{"name":"Runner","clan":"Cats"}]}},
        {"addresses":["tw-0.6+udp://127.0.0.2:8303"],"info":{"name":"Alpha","map":{"name":"Zoo"},"max_clients":2,"clients":[]}}]}"#).unwrap();
        let mut b = Browser {
            entries,
            sort: Sort::Name,
            ..Default::default()
        };
        b.search();
        assert_eq!(b.entries[b.filtered[0]].name, "Alpha");
        b.order = 1;
        b.search();
        let id = b.filtered[0];
        assert_eq!(b.entries[id].name, "Zulu");
        b.sort = Sort::Latency;
        b.search();
        let selected = b.filtered[0];
        let address = b.entries[id].address;
        b.record_ping(address, Ping::Measured(45));
        assert_eq!(b.filtered[0], id);
        assert_eq!(b.filtered[b.selected], selected);
        b.order = 1;
        b.search();
        assert_eq!(b.filtered[0], id);
        b.entries[id].ping = Ping::Unknown;
        b.restore_ping();
        assert!(matches!(b.entries[id].ping, Ping::Measured(45)));
        b.record_ping(address, Ping::Timeout);
        assert!(matches!(b.entries[id].ping, Ping::Timeout));
        b.filter = "run CAT".into();
        b.search();
        assert_eq!(b.filtered, [id]);
        b.filter.clear();
        b.favorite(id);
        b.favorites_only = true;
        b.search();
        assert_eq!(b.filtered, [id]);
        b.favorite(id);
        assert!(b.filtered.is_empty());
        b.favorites_only = false;
        b.toggle_friend("Runner", "");
        b.category = Filter::Friends;
        b.search();
        assert_eq!(b.filtered, [id]);
        b.category = Filter::Available;
        b.search();
        assert_eq!(b.entries[b.filtered[0]].name, "Alpha");
    }
    #[test]
    #[ignore = "uses the official DDNet master list"]
    fn live_master() {
        let list = fetch().unwrap();
        println!("{} compatible servers", list.len());
    }
}
