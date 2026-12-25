use super::*;
use crate::desktop::binds;
use serde_json::json;

#[derive(Default)]
pub struct Scroll {
    start: f32,
    position: f32,
    goal: usize,
    elapsed: f32,
}
impl Scroll {
    pub fn advance(&mut self, goal: usize, ms: i32, dt: f32) -> f32 {
        if self.goal != goal {
            self.start = self.position;
            self.goal = goal;
            self.elapsed = 0.;
        }
        self.elapsed += dt.max(0.) * 1000.;
        let t = if ms == 0 {
            1.
        } else {
            (self.elapsed / ms as f32).min(1.)
        };
        self.position = goal as f32 + (self.start - goal as f32) * (1. - t).powi(3);
        if t >= 1. {
            self.start = self.position;
        }
        self.position
    }
}

pub struct Pages {
    clipboard: Option<arboard::Clipboard>,
    pub copied: Option<(Instant, bool, bool)>,
    pub master: u8,
    pub limit: usize,
    pub toolbox: u8,
    pub retry: bool,
    pub contacts: ContactPage,
    last_fetch: [Option<Instant>; 2],
}
impl Default for Pages {
    fn default() -> Self {
        Self {
            clipboard: None,
            copied: None,
            master: 0,
            limit: 100,
            toolbox: 0,
            retry: false,
            contacts: ContactPage::default(),
            last_fetch: [None; 2],
        }
    }
}
#[derive(Default)]
pub struct ContactPage {
    pub open: bool,
    pub dirty: bool,
    pub rows: Vec<ContactRow>,
    pub selected: usize,
    pub first: usize,
    pub input: [String; 2],
    pub field: Option<usize>,
    pub error: String,
    pub confirm: Option<(String, String)>,
}
pub struct ContactRow {
    pub name: String,
    pub clan: String,
    pub saved: (String, String),
    pub server: Option<usize>,
}

fn master_index(url: &str) -> Option<u8> {
    if url.is_empty() {
        Some(0)
    } else {
        (1..=4).find(|&n| master_url(n) == url)
    }
}
impl Browser {
    pub fn copy_selected(&mut self, map: bool) {
        let Some(&id) = self.filtered.get(self.selected) else {
            return;
        };
        let value = if map {
            self.entries[id].map.clone()
        } else {
            self.entries[id].endpoint()
        };
        // On X11 the clipboard data belongs to its owner until another app
        // claims the selection. Keep the handle alive after the shortcut.
        let slot = &mut self.pages.clipboard;
        if slot.is_none() {
            *slot = arboard::Clipboard::new().ok();
        }
        let copied = slot.as_mut().is_some_and(|c| c.set_text(value).is_ok());
        self.pages.copied = Some((Instant::now(), map, copied));
    }
    pub fn load_pages(&mut self, v: &Value) {
        self.pages.limit = v["br_max_requests"]
            .as_u64()
            .filter(|n| *n <= 1000)
            .unwrap_or(100) as usize;
        self.pages.master = v["br_cached_best_serverinfo_url"]
            .as_str()
            .and_then(master_index)
            .unwrap_or_default();
        self.pages.toolbox = v["ui_toolbox_page"]
            .as_u64()
            .filter(|n| *n < 3)
            .unwrap_or_default() as u8;
        if let Some(page) = v["ui_page"].as_u64().filter(|n| (6..=13).contains(n)) {
            self.set_page(page as usize, false);
        }
    }
    pub fn save_pages(&self, v: &mut Value) {
        v["br_max_requests"] = json!(self.pages.limit);
        v["br_cached_best_serverinfo_url"] = json!(self.cached_master());
        v["ui_page"] = json!(self.page());
        v["ui_toolbox_page"] = json!(self.pages.toolbox);
    }
    fn cached_master(&self) -> String {
        if self.pages.master == 0 {
            String::new()
        } else {
            master_url(self.pages.master)
        }
    }
    pub fn page(&self) -> usize {
        if self.lan {
            7
        } else if self.favorites_only {
            8
        } else {
            self.groups
                .active
                .as_ref()
                .and_then(|id| self.groups.favorites.iter().position(|v| v == id))
                .map_or(6, |i| 9 + i)
        }
    }
    pub fn cycle_page(&mut self, step: isize) {
        let n = 3 + self.groups.favorites.len() as isize;
        let page = 6 + (self.page() as isize - 6 + step).rem_euclid(n) as usize;
        self.set_page(page, true);
    }
    pub fn set_page(&mut self, page: usize, visible: bool) {
        let lan = page == 7;
        let changed = lan != self.lan;
        if changed {
            self.pages.retry = false;
            self.pending = None;
            self.measuring = None;
            self.entries.clear();
            self.status.clear();
            self.category = Filter::All;
            self.filter.clear();
        }
        self.cancel_probes();
        self.lan = lan;
        self.favorites_only = page == 8;
        self.groups.active = page
            .checked_sub(9)
            .and_then(|i| self.groups.favorites.get(i))
            .cloned();
        self.groups.open = false;
        self.close_tools();
        self.search();
        if visible {
            if changed || self.entries.is_empty() {
                self.refresh();
            } else {
                self.probe_favorites();
            }
        }
    }
    pub fn close_tools(&mut self) {
        self.filter_field = None;
        self.details = None;
        self.pages.contacts.open = false;
        self.pages.contacts.confirm = None;
        self.pages.contacts.field = None;
    }
    pub fn tool(&mut self, tab: u8) {
        self.close_tools();
        self.pages.toolbox = tab;
        match tab {
            0 => self.filter_field = Some(0),
            1 => self.details = (!self.filtered.is_empty()).then_some(0),
            _ => {
                self.pages.contacts.open = true;
                self.pages.contacts.dirty = true;
            }
        }
    }
    pub(super) fn ready_to_fetch(&mut self) -> bool {
        let at = &mut self.pages.last_fetch[self.lan as usize];
        if at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return false;
        }
        *at = Some(Instant::now());
        true
    }
    pub fn page_command(&mut self, name: &str, arg: &str, visible: bool) -> Result<String> {
        let value = binds::unquote(arg);
        let out = match name {
            "ui_page" => {
                if !arg.is_empty() {
                    let page = value.parse::<usize>()?;
                    ensure!((6..=13).contains(&page), "ui_page 6..13");
                    self.set_page(page, visible);
                }
                self.page().to_string()
            }
            "ui_toolbox_page" => {
                if !arg.is_empty() {
                    let tab = value.parse::<u8>()?;
                    ensure!(tab < 3, "ui_toolbox_page 0..2");
                    self.pages.toolbox = tab;
                    if visible {
                        self.groups.open = false;
                        self.tool(tab);
                    }
                }
                self.pages.toolbox.to_string()
            }
            "br_max_requests" => {
                if !arg.is_empty() {
                    let n = value.parse::<usize>()?;
                    ensure!(n <= 1000, "br_max_requests 0..1000");
                    self.pages.limit = n;
                    self.cancel_probes();
                    if visible {
                        self.probe_favorites();
                    }
                }
                self.pages.limit.to_string()
            }
            "br_cached_best_serverinfo_url" => {
                if !arg.is_empty() {
                    self.pages.master =
                        master_index(value).context("expected a built-in DDNet master URL")?;
                }
                self.cached_master()
            }
            _ => bail!("unknown browser setting"),
        };
        Ok(format!("{name}  {out}"))
    }

    // Rebuild on changes, never scan every player on every rendered frame.
    pub fn update_contacts(&mut self) {
        let page = &mut self.pages.contacts;
        if !page.dirty {
            return;
        }
        page.dirty = false;
        page.confirm = None;
        let mut saved = BTreeMap::<&str, BTreeSet<&str>>::new();
        for (name, clan) in self.friends.entries() {
            saved.entry(name).or_default().insert(clan);
        }
        let mut seen = BTreeSet::new();
        let mut rows = Vec::new();
        for (i, s) in self.entries.iter().enumerate() {
            for p in &s.clients {
                if filters::connecting(p) || p.name.is_empty() {
                    continue;
                }
                let name = p.name.as_str();
                let clan = p.clan.as_str();
                let player = saved
                    .get(name)
                    .and_then(|tags| {
                        tags.get(clan).or_else(|| {
                            if self.friends.ignore_clan {
                                tags.first()
                            } else {
                                None
                            }
                        })
                    })
                    .map(|&tag| (name, tag));
                let group = (!clan.is_empty()
                    && saved.get("").is_some_and(|tags| tags.contains(clan)))
                .then_some(("", clan));
                if let Some(pair) = player.or(group) {
                    seen.extend(player);
                    seen.extend(group);
                    rows.push(ContactRow {
                        name: p.name.clone(),
                        clan: p.clan.clone(),
                        saved: (pair.0.to_owned(), pair.1.to_owned()),
                        server: Some(i),
                    });
                }
            }
        }
        rows.sort_by(|a, b| (&a.name, &a.clan, a.server).cmp(&(&b.name, &b.clan, b.server)));
        for (name, clan) in self.friends.entries().filter(|p| !seen.contains(p)) {
            rows.push(ContactRow {
                name: name.into(),
                clan: clan.into(),
                saved: (name.into(), clan.into()),
                server: None,
            });
        }
        page.rows = rows;
        page.selected = page.selected.min(page.rows.len().saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_and_master_restore_without_refresh() -> Result<()> {
        let mut b = Browser::default();
        b.groups.favorites = vec!["ddnet".into()];
        b.load_pages(&json!({"ui_page":9,"ui_toolbox_page":2,"br_cached_best_serverinfo_url":master_url(3),"br_max_requests":0}));
        assert_eq!(
            (b.page(), b.pages.toolbox, b.pages.master, b.pages.limit),
            (9, 2, 3, 0)
        );
        assert!(b.pending.is_none());
        assert!(
            b.page_command(
                "br_cached_best_serverinfo_url",
                "https://invalid.invalid/",
                false
            )
            .is_err()
        );
        assert!(b.page_command("br_max_requests", "1001", false).is_err());
        b.page_command("ui_page", "7", false)?;
        assert!(b.lan && b.groups.active.is_none() && b.pending.is_none());
        b.page_command("ui_page", "13", false)?;
        assert_eq!(b.page(), 6);
        Ok(())
    }
    #[test]
    fn roster_includes_offline_and_clan_matches_once() -> Result<()> {
        let mut b = Browser {
            entries: parse(br#"{"servers":[{"addresses":["tw-0.6+udp://127.0.0.1:8303"],"info":{"name":"Room","clients":[{"name":"A","clan":"tag"},{"name":"B","clan":"tag"}]}}]}"#)?,
            ..Default::default()
        };
        b.friends.add("A", "old")?;
        b.friends.add("", "tag")?;
        b.friends.add("Z", "")?;
        b.filter = "hidden".into();
        b.search();
        b.update_contacts();
        assert!(b.filtered.is_empty());
        let rows = &b.pages.contacts.rows;
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].saved, ("A".into(), "old".into()));
        assert_eq!(rows[1].saved, ("".into(), "tag".into()));
        assert!(rows[2].server.is_none());
        b.friends.ignore_clan = false;
        b.search();
        b.update_contacts();
        assert_eq!(b.pages.contacts.rows.len(), 4);
        Ok(())
    }
    #[test]
    fn scrollbar_snap_does_not_rebound() {
        let mut motion = Scroll::default();
        assert!((0.0..5.).contains(&motion.advance(5, 500, 0.12)));
        assert_eq!(motion.advance(10, 0, 0.001), 10.);
        assert_eq!(motion.advance(10, 500, 0.001), 10.);
        assert_eq!(motion.advance(0, 500, 0.51), 0.);
    }
}
