//! The only player-specific directory request. It is opt-in, stays in
//! memory, and responses cannot be reused after the player name changes.
use super::*;
const MAX_RESPONSE: u64 = 4 * 1024 * 1024;

#[derive(Default)]
struct Results {
    points: Option<u32>,
    maps: BTreeMap<String, BTreeSet<String>>,
}
impl Results {
    fn parse(name: &str, bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() as u64 <= MAX_RESPONSE,
            "rank response too large"
        );
        let root: Value = serde_json::from_slice(bytes)?;
        ensure!(root["name"].as_str() == Some(name), "wrong player");
        let mut results = Self {
            points: root["points"].as_u64().and_then(|v| v.try_into().ok()),
            ..Default::default()
        };
        for group in root["communities"]
            .as_array()
            .context("no communities")?
            .iter()
            .take(256)
        {
            let Some(id) = group["id"]
                .as_str()
                .filter(|s| !s.is_empty() && s.len() < 32)
            else {
                continue;
            };
            if group["has_finishes"] != true {
                continue;
            }
            let list = group["finishes"]
                .as_array()
                .or_else(|| group["icon"]["finishes"].as_array())
                .or_else(|| {
                    if id == "ddnet" {
                        root["maps"].as_array()
                    } else {
                        None
                    }
                });
            if let Some(maps) = list {
                let names = maps
                    .iter()
                    .take(65536)
                    .filter_map(Value::as_str)
                    .filter(|s| !s.is_empty() && s.len() <= 128 && !s.chars().any(char::is_control))
                    .map(str::to_owned)
                    .collect();
                results.maps.insert(id.to_owned(), names);
            }
        }
        Ok(results)
    }
    fn fetch(name: &str) -> Result<Self> {
        ensure!(
            !name.trim().is_empty() && name.len() <= 64 && !name.chars().any(char::is_control),
            "invalid player name"
        );
        let agent = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout(Duration::from_secs(10))
            .build();
        let mut bytes = Vec::new();
        agent
            .get("https://info.ddnet.org/info")
            .query("name", name)
            .call()?
            .into_reader()
            .take(MAX_RESPONSE + 1)
            .read_to_end(&mut bytes)?;
        Self::parse(name, &bytes)
    }
}
#[derive(Default)]
pub struct Ranks {
    pub enabled: bool,
    owner: String,
    results: Results,
    pending: Option<Receiver<Result<Results>>>,
    requested: Option<Instant>,
    pub failed: bool,
}
impl Ranks {
    pub fn points(&self) -> Option<u32> {
        self.results.points
    }
    pub fn loading(&self) -> bool {
        self.pending.is_some()
    }
    pub fn finished(&self, id: &str, map: &str) -> bool {
        self.enabled && self.results.maps.get(id).is_some_and(|m| m.contains(map))
    }
    fn set_player(&mut self, name: &str) -> bool {
        if self.owner == name {
            return false;
        }
        self.owner = name.into();
        self.results = Results::default();
        self.pending = None;
        self.requested = None;
        self.failed = false;
        true
    }
    fn poll(&mut self, name: &str) -> bool {
        let changed = self.set_player(name);
        if name.trim().is_empty() {
            return changed;
        }
        if self.pending.is_none()
            && self
                .requested
                .is_none_or(|at| at.elapsed() >= Duration::from_secs(1800))
        {
            let player = name.to_owned();
            let (tx, rx) = mpsc::channel();
            self.requested = Some(Instant::now());
            self.pending = Some(rx);
            self.failed = false;
            std::thread::spawn(move || {
                let _ = tx.send(Results::fetch(&player));
            });
        }
        let Some(rx) = &self.pending else {
            return changed;
        };
        match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return changed,
            Ok(Ok(results)) => self.results = results,
            _ => self.failed = true,
        }
        self.pending = None;
        true
    }
    pub(super) fn retry(&mut self) {
        if self.pending.is_none()
            && self
                .requested
                .is_some_and(|at| at.elapsed() >= Duration::from_secs(5))
        {
            self.requested = None;
        }
    }
}
impl Browser {
    pub fn indicate_finished(&mut self, on: bool) {
        self.ranks.enabled = on;
        if !on {
            self.ranks = Default::default();
            self.filters.br_filter_unfinished_map = false;
        }
        self.search_preserving_selection();
    }
    pub fn update_ranks(&mut self, name: &str) {
        if self.ranks.enabled && !self.lan && self.ranks.poll(name) {
            self.search_preserving_selection();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn results() -> Results {
        Results::parse(
            "Tee",
            &serde_json::to_vec(&json!({
                "name":"Tee","points":42,"maps":["Tutorial","Finish"],
                "communities":[{"id":"ddnet","has_finishes":true},
                    {"id":"kog","has_finishes":false,"finishes":["Tutorial"]},
                    {"id":"custom","has_finishes":true,"finishes":["Challenge"]},
                    {"id":"legacy","has_finishes":true,"icon":{"finishes":["Old"]}}]
            }))
            .unwrap(),
        )
        .unwrap()
    }
    #[test]
    fn map_names_and_communities_are_exact() {
        let r = Ranks {
            enabled: true,
            results: results(),
            ..Default::default()
        };
        assert_eq!(r.points(), Some(42));
        assert!(r.finished("ddnet", "Tutorial") && !r.finished("ddnet", "tutorial"));
        assert!(
            !r.finished("kog", "Tutorial")
                && r.finished("custom", "Challenge")
                && r.finished("legacy", "Old")
        );
        assert!(Results::parse("Someone", br#"{"name":"Tee","communities":[]}"#).is_err());
    }
    #[test]
    fn opt_in_name_switch_and_stale_reply() {
        let mut b = Browser::default();
        b.update_ranks("Tee");
        assert!(!b.ranks.loading());
        let (tx, rx) = mpsc::channel();
        b.ranks.enabled = true;
        b.ranks.pending = Some(rx);
        b.ranks.owner = "Tee".into();
        b.ranks.results = results();
        assert!(b.ranks.set_player("Other"));
        assert!(tx.send(Ok(results())).is_err());
        assert!(!b.ranks.finished("ddnet", "Finish"));
        b.filters.br_filter_unfinished_map = true;
        b.indicate_finished(false);
        assert!(!b.filters.br_filter_unfinished_map && !b.ranks.enabled);
    }
    #[test]
    fn unfinished_only_filters_ranked_servers() {
        let mut b=Browser{entries:parse(br#"{"servers":[
            {"addresses":["tw-0.6+udp://127.0.0.1:8303"],"info":{"name":"A","map":{"name":"Tutorial"}}},
            {"addresses":["tw-0.6+udp://127.0.0.1:8304"],"info":{"name":"B","map":{"name":"Next"}}},
            {"addresses":["tw-0.6+udp://127.0.0.1:8305"],"info":{"name":"C","map":{"name":"Tutorial"}}}
        ]}"#).unwrap(),..Default::default()};
        for e in &mut b.entries[..2] {
            e.group = std::sync::Arc::new(Tag {
                id: "ddnet".into(),
                ..Default::default()
            });
        }
        b.ranks.enabled = true;
        b.ranks.results = results();
        b.filters.br_filter_unfinished_map = true;
        b.search();
        assert_eq!(b.filtered, [1, 2]);
        b.indicate_finished(false);
        assert_eq!(b.filtered, [0, 1, 2]);
    }
    #[test]
    #[ignore = "asks the public DDNet directory for an explicit synthetic player name"]
    fn live_rank_format() -> Result<()> {
        let data = Results::fetch("RiviveTest")?;
        ensure!(
            data.maps.contains_key("ddnet") && data.points.is_some(),
            "DDNet finishes unavailable"
        );
        Ok(())
    }
}
