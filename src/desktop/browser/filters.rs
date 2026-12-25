//! Mirror CServerBrowser::Filter and UpdateServerFilteredPlayers. The broad
//! quick search in Rivive is applied separately, including address and region.
use super::{Entry, Player};
use anyhow::{Result, ensure};
use serde_json::{Value, json};

macro_rules! options {
    ($($toggle:ident = $default:literal,)* ; $($field:ident),*) => {
        pub const NAMES: &[&str] = &[$(stringify!($toggle),)* $(stringify!($field),)* "br_filter_country_index"];
        #[derive(Debug,Clone,PartialEq,Eq)]
        pub struct Filters {
            $(pub $toggle: bool,)*
            $(pub $field: String,)*
            pub br_filter_country_index: i32,
        }
        impl Default for Filters {
            fn default() -> Self {
                Self {
                    $($toggle: $default,)*
                    $($field: String::new(),)*
                    br_filter_country_index: -1,
                }
            }
        }
        impl Filters {
            pub fn load(&mut self, data:&Value) {
                $(if let Some(n @ 0..=1) = data[stringify!($toggle)].as_i64() {
                    self.$toggle = n == 1;
                })*
                $(if let Some(s) = data[stringify!($field)].as_str().filter(|s| valid(s)) {
                    self.$field = s.into();
                })*
                if let Some(n @ -1..=999) = data["br_filter_country_index"].as_i64() {
                    self.br_filter_country_index = n as i32;
                }
            }
            pub fn save(&self, data:&mut Value) {
                $(data[stringify!($toggle)] = json!(u8::from(self.$toggle));)*
                $(data[stringify!($field)] = json!(self.$field);)*
                data["br_filter_country_index"] = json!(self.br_filter_country_index);
            }
            pub fn command(&mut self, name:&str, arg:&str) -> Result<String> {
                let value=match name {
                    $(stringify!($toggle) => {
                        if !arg.is_empty() {
                            self.$toggle = arg.parse::<i32>()?.clamp(0,1) == 1;
                        }
                        u8::from(self.$toggle).to_string()
                    },)*
                    $(stringify!($field) => {
                        if !arg.is_empty() {
                            let s = super::super::binds::decode_argument(arg);
                            ensure!(valid(&s), "Expected text up to 127 bytes");
                            self.$field = s;
                        }
                        self.$field.clone()
                    },)*
                    "br_filter_country_index" => {
                        if !arg.is_empty() {
                            self.br_filter_country_index = arg.parse::<i32>()?.clamp(-1,999);
                        }
                        self.br_filter_country_index.to_string()
                    }
                    _ => anyhow::bail!("Unknown server filter"),
                };
                Ok(format!("{name} {value}"))
            }
        }
    };
}

options! {
    br_filter_unfinished_map = false,
    br_filter_full = false,
    br_filter_empty = false,
    br_filter_pw = false,
    br_filter_friends = false,
    br_filter_country = false,
    br_filter_spectators = false,
    br_filter_login = true,
    br_filter_connecting_players = true,
    br_filter_gametype_strict = false,
    ;
    br_filter_string, br_exclude_string, br_filter_gametype, br_filter_serveraddress
}

fn valid(s: &str) -> bool {
    s.len() <= 127 && !s.chars().any(char::is_control)
}
pub(super) fn connecting(p: &Player) -> bool {
    p.name == "(connecting)" && p.clan.is_empty()
}

enum Term {
    Exact(String),
    Part(String),
}
impl Term {
    fn parse(s: &str) -> Vec<Self> {
        s.split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                if let Some(inner) = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                    Self::Exact(inner.into())
                } else {
                    Self::Part(s.to_lowercase())
                }
            })
            .collect()
    }
    fn matches(&self, s: &str) -> bool {
        match self {
            Self::Exact(word) => s == word,
            Self::Part(word) => s.to_lowercase().contains(word),
        }
    }
}

impl Filters {
    // A client still connecting occupies a slot, even when hidden from totals.
    pub fn slots(&self, s: &Entry) -> (usize, usize) {
        if self.br_filter_spectators {
            s.playing
        } else {
            (s.players, s.capacity)
        }
    }
    pub fn count(&self, s: &Entry) -> usize {
        let n = self.slots(s).0;
        if self.br_filter_connecting_players {
            n.saturating_sub(s.connecting[usize::from(self.br_filter_spectators)])
        } else {
            n
        }
    }
    pub(super) fn predicate<'a>(
        &'a self,
        friends: &'a rivive::Contacts,
    ) -> impl Fn(&Entry) -> bool + 'a {
        let include = Term::parse(&self.br_filter_string);
        let exclude = Term::parse(&self.br_exclude_string);
        let mode = self.br_filter_gametype.to_lowercase();
        let addr = self.br_filter_serveraddress.to_ascii_lowercase();
        move |s| {
            let (occupied, max) = self.slots(s);
            if (self.br_filter_full && occupied == max)
                || (self.br_filter_empty && self.count(s) == 0)
                || (self.br_filter_pw && s.locked)
                || (self.br_filter_login && s.login)
                || (!addr.is_empty() && !s.all_addresses().any(|a| a.to_string().contains(&addr)))
                || (self.br_filter_country
                    && !s
                        .clients
                        .iter()
                        .any(|p| p.country == self.br_filter_country_index))
                || (self.br_filter_friends
                    && !s.clients.iter().any(|p| friends.contains(&p.name, &p.clan)))
            {
                return false;
            }
            if !mode.is_empty() {
                let actual = s.mode.to_lowercase();
                if self.br_filter_gametype_strict && actual != mode || !actual.contains(&mode) {
                    return false;
                }
            }
            if !self.br_filter_string.is_empty()
                && !include.iter().any(|term| {
                    term.matches(&s.name)
                        || term.matches(&s.map)
                        || s.clients.iter().any(|p| {
                            (!self.br_filter_connecting_players || !connecting(p))
                                && (term.matches(&p.name) || term.matches(&p.clan))
                        })
                })
            {
                return false;
            }
            !exclude
                .iter()
                .any(|term| term.matches(&s.name) || term.matches(&s.map) || term.matches(&s.mode))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Browser, Filter, Sort, local, parse};
    use super::*;
    use rivive::server_info::{LanServer, ServerInfo};
    fn sample() -> Browser {
        let doc = json!({"servers":[
            {"addresses":["tw-0.6+udp://127.0.0.1:8303"],"location":"eu:de","info":{
                "name":"Test Race","map":{"name":"Лёд"},"game_type":"DDRace","max_clients":4,"max_players":1,
                "clients":[{"name":"Runner","clan":"Blue","country":643,"is_player":true},
                {"name":"Watcher","is_player":false,"country":804},{"name":"(connecting)","is_player":false}]}},
            {"addresses":["tw-0.6+udp://127.0.0.1:8304"],"info":{"name":"Locked","game_type":"DM","passworded":true,
                "map":{"name":"Race"},"max_clients":1,"clients":[{"name":"(connecting)"}]}},
            {"addresses":["tw-0.6+udp://127.0.0.1:8305"],"info":{"name":"Account","max_clients":10,"requires_login":true,"clients":[]}}
        ]});
        Browser {
            entries: parse(&serde_json::to_vec(&doc).unwrap()).unwrap(),
            ..Default::default()
        }
    }

    fn names(b: &mut Browser) -> Vec<&str> {
        b.search();
        b.filtered
            .iter()
            .map(|&i| b.entries[i].name.as_str())
            .collect()
    }

    #[test]
    fn filter_counts_slots_and_login() {
        let mut b = sample();
        assert_eq!(names(&mut b), ["Test Race", "Locked"]);
        b.filters.br_filter_login = false;
        // Both have zero counted players. DDNet preserves their master order.
        assert_eq!(names(&mut b), ["Test Race", "Locked", "Account"]);
        b.filters.br_filter_empty = true;
        assert_eq!(names(&mut b), ["Test Race"]);
        b.filters.br_filter_connecting_players = false;
        b.sort = Sort::Players;
        assert_eq!(names(&mut b), ["Test Race", "Locked"]);
        b.filters.br_filter_connecting_players = true;
        b.filters.br_filter_empty = false;
        b.filters.br_filter_full = true;
        assert_eq!(names(&mut b), ["Test Race", "Account"]);
        b.filters.br_filter_spectators = true;
        assert_eq!(names(&mut b), ["Account"]);
        b.filters.br_filter_login = true;
        assert!(names(&mut b).is_empty());
        b.filters.br_filter_full = false;
        b.filters.br_filter_pw = true;
        assert_eq!(names(&mut b), ["Test Race"]);
        let s = &b.entries[b.filtered[0]];
        assert_eq!((b.filters.count(s), b.filters.slots(s)), (1, (1, 1)));
    }
    #[test]
    fn match_country_clan_mode_and_reset() {
        let mut b = sample();
        b.filters.br_filter_country = true;
        b.filters.br_filter_country_index = 276; // location DE alone does not count
        assert!(names(&mut b).is_empty());
        b.filters.br_filter_country_index = 804;
        assert_eq!(names(&mut b), ["Test Race"]);
        b.filters.br_filter_friends = true;
        assert!(names(&mut b).is_empty());
        b.toggle_friend("", "Blue");
        b.filters.br_filter_gametype = "race".into();
        assert_eq!(names(&mut b), ["Test Race"]);
        b.filters.br_filter_gametype_strict = true;
        assert!(names(&mut b).is_empty());
        b.filters.br_filter_gametype = "ddRACE".into();
        b.filters.br_filter_serveraddress = ":8304".into();
        assert!(names(&mut b).is_empty());
        b.filters.br_filter_serveraddress = ":8303".into();
        assert_eq!(names(&mut b), ["Test Race"]);
        b.category = Filter::Friends;
        b.favorites_only = true;
        b.filter = "x".into();
        b.reset_filters();
        assert_eq!(b.filtered.len(), 2);
        assert!(b.friends.contains("Runner", "Blue"));
    }
    #[test]
    fn quoted_terms_alternatives_and_exclusions() {
        let mut b = sample();
        for (s, want) in [
            (" ;missing;  лЁд ", vec!["Test Race"]),
            ("\"Race\"", vec!["Locked"]),
            ("\"race\"", vec![]),
            ("blue", vec!["Test Race"]),
            ("DDRace", vec![]),
            ("(connecting)", vec![]),
            ("ruNNer ; locked", vec!["Test Race", "Locked"]),
        ] {
            b.filters.br_filter_string = s.into();
            assert_eq!(names(&mut b), want, "{s}");
        }
        b.filters.br_exclude_string = "Runner;dm".into();
        assert_eq!(names(&mut b), ["Test Race"]);
        b.filters.br_exclude_string = "\"Лёд\";other".into();
        assert_eq!(names(&mut b), ["Locked"]);
        b.reset_filters();
        b.filter = "connect".into();
        assert!(names(&mut b).is_empty());
        b.filters.br_filter_connecting_players = false;
        assert_eq!(names(&mut b), ["Test Race", "Locked"]);
    }
    #[test]
    fn lan_counts_with_incomplete_roster() {
        let s = local(LanServer {
            protocol: rivive::server_info::LanProtocol::Six,
            address: "127.0.0.1:8303".parse().unwrap(),
            ping: Default::default(),
            info: ServerInfo {
                seven: None,
                roster: vec![],
                version: "".into(),
                name: "Race".into(),
                map: "Ice".into(),
                game_type: "DDRace".into(),
                password: false,
                players: 2,
                max_players: 8,
                clients: 4,
                max_clients: 12,
            },
        });
        let mut f = Filters::default();
        assert_eq!((f.count(&s), f.slots(&s)), (4, (4, 12)));
        f.br_filter_spectators = true;
        assert_eq!((f.count(&s), f.slots(&s)), (2, (2, 8)));
    }
    #[test]
    fn filter_commands_and_persistence() -> Result<()> {
        let mut f = Filters::default();
        for name in NAMES {
            f.command(name, "")?;
        }
        f.command("br_filter_full", "1")?;
        f.command("br_filter_country_index", "2000")?;
        assert_eq!(f.br_filter_country_index, 999);
        f.command("br_filter_country_index", "643")?;
        f.command("br_filter_string", "\"Мой сервер\"")?;
        assert!(f.command("br_filter_string", &"Н".repeat(64)).is_err());
        assert_eq!(f.br_filter_string, "Мой сервер");
        let mut value = json!({});
        f.save(&mut value);
        assert_eq!(value.as_object().unwrap().len(), NAMES.len());
        let mut restored = Filters::default();
        restored.load(&value);
        assert_eq!(restored, f);
        restored.load(&json!({"br_filter_full":-1,"br_filter_country_index":1000,"br_filter_string":"bad\nline"}));
        assert_eq!(restored, f);
        restored.command("br_filter_string", "\"\"")?;
        assert!(restored.br_filter_string.is_empty());
        Ok(())
    }
}
