//! Server list sort keys and location estimates from CServerBrowser / CServerInfo.
use super::*;
use serde_json::json;
use std::cmp::{Ordering, Reverse};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sort {
    Name = 0,
    Latency,
    Map,
    Mode,
    #[default]
    Players,
    Friends,
    Favorites,
    Country,
}
impl Sort {
    const ALL: [Self; 8] = [
        Self::Name,
        Self::Latency,
        Self::Map,
        Self::Mode,
        Self::Players,
        Self::Friends,
        Self::Favorites,
        Self::Country,
    ];
    pub fn combined(self) -> bool {
        matches!(self, Self::Players | Self::Latency)
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Location {
    #[default]
    Unknown,
    Africa,
    Asia,
    China,
    Europe,
    North,
    South,
    Oceania,
}
impl Location {
    const NAMES: [(&'static str, Self); 7] = [
        ("as:cn", Self::China),
        ("af", Self::Africa),
        ("as", Self::Asia),
        ("eu", Self::Europe),
        ("na", Self::North),
        ("sa", Self::South),
        ("oc", Self::Oceania),
    ];
    pub fn parse(name: &str) -> Self {
        Self::NAMES
            .into_iter()
            .find(|(code, _)| {
                name == *code
                    || name
                        .strip_prefix(*code)
                        .is_some_and(|tail| tail.starts_with(':'))
            })
            .map_or(Self::Unknown, |v| v.1)
    }
    fn setting(name: &str) -> Result<Self> {
        if name == "auto" {
            return Ok(Self::Unknown);
        }
        Self::NAMES
            .into_iter()
            .find(|(code, _)| name == *code)
            .map(|v| v.1)
            .context("br_location auto / af / as / as:cn / eu / na / sa / oc")
    }
    fn code(self) -> &'static str {
        Self::NAMES
            .into_iter()
            .find(|(_, loc)| *loc == self)
            .map_or("auto", |v| v.0)
    }
    fn estimate(self, server: Self) -> Ping {
        if self == Self::Unknown || server == Self::Unknown {
            Ping::Unknown
        } else if self == server {
            Ping::Estimated(99)
        } else {
            Ping::Estimated(199)
        }
    }
}
impl Ping {
    fn millis(self) -> Option<u128> {
        match self {
            Self::Estimated(v) => Some(v as u128),
            Self::Measured(v) => Some(v),
            _ => None,
        }
    }
}
impl Browser {
    pub fn load_order(&mut self, v: &Value) {
        self.sort = v["br_sort"]
            .as_u64()
            .and_then(|i| Sort::ALL.get(i as usize))
            .copied()
            .unwrap_or_default();
        self.order = v["br_sort_order"].as_u64().filter(|&v| v <= 2).unwrap_or(2) as u8;
        self.location =
            Location::setting(v["br_location"].as_str().unwrap_or("auto")).unwrap_or_default();
    }
    pub fn save_order(&self, v: &mut Value) {
        v["br_sort"] = json!(self.sort as u8);
        v["br_sort_order"] = json!(self.order);
        v["br_location"] = json!(self.location.code());
    }
    pub fn order_command(&mut self, name: &str, arg: &str) -> Result<String> {
        if !arg.is_empty() {
            match name {
                "br_sort" => {
                    self.sort = *Sort::ALL
                        .get(arg.parse::<usize>()?)
                        .context("br_sort 0..7")?
                }
                "br_sort_order" => {
                    let order = arg.parse::<u8>()?;
                    ensure!(order <= 2, "br_sort_order 0..2");
                    self.order = order;
                }
                "br_location" => self.location = Location::setting(arg)?,
                _ => bail!("unknown browser setting"),
            }
            self.search_preserving_selection();
        }
        let mut v = json!({});
        self.save_order(&mut v);
        Ok(format!(
            "{name}  {}",
            v[name]
                .as_str()
                .map_or_else(|| v[name].to_string(), str::to_owned)
        ))
    }
    pub fn sort_by_header(&mut self, sort: Sort) {
        self.order = if self.sort == sort {
            (self.order + 1) % if sort.combined() { 3 } else { 2 }
        } else {
            0
        };
        self.sort = sort;
        self.search();
    }
    pub(super) fn estimate_latency(&mut self) {
        if self.lan {
            return;
        }
        let own = if self.location == Location::Unknown {
            self.groups.location()
        } else {
            self.location
        };
        for e in &mut self.entries {
            if matches!(e.ping, Ping::Unknown | Ping::Estimated(_)) {
                e.ping = own.estimate(e.location);
            }
        }
    }
    pub(super) fn sort_filtered(&mut self) {
        let entries = &self.entries;
        let players = |i: usize| self.filters.count(&entries[i]);
        let ping = |i: usize| entries[i].ping.millis().unwrap_or(999);
        // Within each 100 ms band prefer more players, with empty servers last.
        let combined = |i: usize| {
            let n = players(i);
            let ms = ping(i);
            (n == 0, ms / 100, Reverse(n), ms)
        };
        if self.order == 2 && self.sort.combined() {
            self.filtered.sort_by_key(|&i| combined(i));
            return;
        }
        let friends = if self.sort == Sort::Friends {
            entries
                .iter()
                .map(|e| {
                    e.clients
                        .iter()
                        .filter(|p| self.friends.contains(&p.name, &p.clan))
                        .count()
                })
                .collect()
        } else {
            Vec::new()
        };
        let starred = |i: usize| {
            entries[i]
                .addresses
                .iter()
                .any(|a| self.favorites.contains(a))
        };
        self.filtered.sort_by(|&i, &j| {
            let (a, b) = (&entries[i], &entries[j]);
            let order = match self.sort {
                Sort::Name => a.name.cmp(&b.name),
                Sort::Country => a.country.cmp(&b.country),
                Sort::Map => a.map.cmp(&b.map),
                Sort::Mode => a.mode.cmp(&b.mode),
                Sort::Players => players(j).cmp(&players(i)),
                Sort::Friends => friends[j]
                    .cmp(&friends[i])
                    .then_with(|| players(j).cmp(&players(i))),
                Sort::Favorites => starred(j)
                    .cmp(&starred(i))
                    .then_with(|| combined(j).cmp(&combined(i))),
                Sort::Latency => match (a.ping.millis(), b.ping.millis()) {
                    (Some(x), Some(y)) => x.cmp(&y),
                    (Some(_), _) => return Ordering::Less,
                    (_, Some(_)) => return Ordering::Greater,
                    _ => Ordering::Equal,
                },
            };
            if self.order != 0 {
                order.reverse()
            } else {
                order
            }
        });
    }
}
pub(super) fn mode_color(mode: &str) -> super::super::Color {
    use super::super::{WHITE, skin::hsl};
    let s = mode.to_ascii_lowercase();
    let has = |terms: &[&str]| terms.iter().any(|t| s.contains(t));
    let hue = if matches!(mode, "DM" | "TDM" | "CTF" | "LMS" | "LTS") {
        0.33
    } else if s.contains("catch") {
        0.17
    } else if has(&["dm", "ctf", "lms", "lts"]) {
        if mode.starts_with(['i', 'g']) {
            0.
        } else {
            0.40
        }
    } else if s.contains("s-ddracex") {
        return hsl(1., 1., 0.7);
    } else if has(&["f-ddrace", "freeze"]) {
        0.
    } else if s.contains("fng") {
        0.83
    } else if s.contains("gores") {
        0.525
    } else if s.contains("bw") {
        0.05
    } else if has(&["ddracenet", "ddnet", "0xf"]) {
        0.58
    } else if has(&["ddrace", "mkrace"]) {
        0.75
    } else if has(&["race", "fastcap"]) {
        0.46
    } else {
        return WHITE;
    };
    hsl(hue, 1., 0.75)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Browser {
        let list = [
            ("Local", "eu:de", 2),
            ("Remote", "as:cn", 9),
            ("Nearby", "eu:fr", 3),
            ("Empty", "eu:es", 0),
        ];
        let servers: Vec<_> = list
            .iter()
            .enumerate()
            .map(|(i, &(name, loc, n))| {
                json!({
                    "addresses":[format!("tw-0.6+udp://127.0.0.1:{}",8303+i)],"location":loc,
                    "info":{"name":name,"max_clients":16,"clients":vec![json!({"name":name});n]}
                })
            })
            .collect();
        let mut b = Browser {
            entries: parse(&serde_json::to_vec(&json!({"servers":servers})).unwrap()).unwrap(),
            ..Default::default()
        };
        b.load_order(&json!({"br_location":"eu"}));
        b.search();
        b
    }
    fn names(b: &Browser) -> Vec<&str> {
        b.filtered
            .iter()
            .map(|&i| b.entries[i].name.as_str())
            .collect()
    }
    #[test]
    fn combined_prefers_populated_nearby_then_sorts_by_measurements() -> Result<()> {
        let mut b = sample();
        assert_eq!(names(&b), ["Nearby", "Local", "Remote", "Empty"]);
        let i = b.filtered[2];
        let ip = b.entries[i].address;
        assert!(matches!(b.entries[i].ping, Ping::Estimated(199)));
        b.selected = 2;
        b.record_ping(ip, Ping::Measured(18));
        assert_eq!(names(&b), ["Remote", "Nearby", "Local", "Empty"]);
        assert_eq!(b.selected, 0);
        b.order_command("br_location", "as:cn")?;
        assert!(matches!(b.entries[i].ping, Ping::Measured(18)));
        assert_ne!(Location::parse("as:cn"), Location::parse("as:jp"));
        assert!(matches!(
            Location::parse("an").estimate(Location::China),
            Ping::Unknown
        ));
        Ok(())
    }
    #[test]
    fn favorites_friends_headers_and_settings() -> Result<()> {
        let mut b = sample();
        b.friends.add("Local", "")?;
        b.sort_by_header(Sort::Friends);
        assert_eq!(names(&b)[0], "Local");
        b.sort_by_header(Sort::Favorites);
        let id = b
            .filtered
            .iter()
            .find(|&&i| b.entries[i].name == "Nearby")
            .copied()
            .unwrap();
        b.favorite(id);
        assert_eq!(names(&b)[0], "Nearby");
        for order in [0, 1, 2, 0] {
            b.sort_by_header(Sort::Latency);
            assert_eq!(b.order, order);
        }
        b.order_command("br_sort", "4")?;
        b.order_command("br_sort_order", "2")?;
        for (name, v) in [
            ("br_sort", "99"),
            ("br_sort_order", "-1"),
            ("br_location", "north"),
        ] {
            assert!(b.order_command(name, v).is_err());
        }
        let mut v = json!({});
        b.save_order(&mut v);
        assert_eq!(v, json!({"br_sort":4,"br_sort_order":2,"br_location":"eu"}));
        Ok(())
    }
    #[test]
    fn mode_tints_match_original_categories() {
        assert_eq!(mode_color("fng").0, mode_color("OpenFNG").0);
        assert_ne!(mode_color("DDNet").0, mode_color("DDRace").0);
        assert_ne!(mode_color("CTF").0, mode_color("iCTF").0);
        assert_eq!(mode_color("unknown").0, [1.; 4]);
    }
}

#[cfg(test)]
#[path = "reference.rs"]
mod reference;
