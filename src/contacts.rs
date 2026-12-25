//! Exact DDNet player and clan comparisons. Name-only matching is a view
//! over the stored pairs so changing the setting does not lose clan tags.
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Contacts {
    players: Arc<BTreeMap<String, BTreeSet<String>>>,
    count: usize,
    pub ignore_clan: bool,
}
impl Default for Contacts {
    fn default() -> Self {
        Self {
            players: Arc::default(),
            count: 0,
            ignore_clan: true,
        }
    }
}
impl Contacts {
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.players
            .iter()
            .flat_map(|(name, clans)| clans.iter().map(move |clan| (name.as_str(), clan.as_str())))
    }
    pub fn player(&self, name: &str, clan: &str) -> bool {
        !name.is_empty()
            && self
                .players
                .get(name)
                .is_some_and(|v| self.ignore_clan || v.contains(clan))
    }
    pub fn contains(&self, name: &str, clan: &str) -> bool {
        self.player(name, clan)
            || (!clan.is_empty() && self.players.get("").is_some_and(|v| v.contains(clan)))
    }
    pub fn add(&mut self, name: &str, clan: &str) -> Result<()> {
        ensure!(
            !name.trim().is_empty() || !clan.trim().is_empty(),
            "missing player or clan"
        );
        ensure!(
            name.len() <= 63
                && clan.len() <= 63
                && !name.chars().chain(clan.chars()).any(char::is_control),
            "invalid player or clan"
        );
        if self.players.get(name).is_some_and(|v| v.contains(clan)) {
            return Ok(());
        }
        ensure!(self.count < 4096, "contact limit reached");
        Arc::make_mut(&mut self.players)
            .entry(name.to_owned())
            .or_default()
            .insert(clan.to_owned());
        self.count += 1;
        Ok(())
    }
    pub fn remove(&mut self, name: &str, clan: &str) -> bool {
        let players = Arc::make_mut(&mut self.players);
        let Some(tags) = players.get_mut(name) else {
            return false;
        };
        let removed = if tags.remove(clan) {
            true
        } else {
            self.ignore_clan && !name.is_empty() && tags.pop_first().is_some()
        };
        if removed {
            self.count -= 1;
        }
        if tags.is_empty() {
            players.remove(name);
        }
        removed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_clans_and_legacy_name_only() -> Result<()> {
        let mut c = Contacts::default();
        c.add("Игрок", "A")?;
        c.add("", "B")?;
        c.add("Игрок", "A")?;
        assert_eq!(c.entries().count(), 2);
        assert!(c.player("Игрок", "C"));
        assert!(!c.player("игрок", "C"));
        assert!(c.contains("Anyone", "B"));
        assert!(!c.player("Anyone", "B"));
        c.ignore_clan = false;
        assert!(!c.player("Игрок", "C"));
        assert!(c.player("Игрок", "A"));
        assert!(!c.remove("Игрок", "C"));
        assert!(c.remove("", "B"));
        assert!(!c.contains("Anyone", "B"));
        assert!(c.add("", "").is_err());
        assert!(c.add("x\n", "").is_err());
        Ok(())
    }
}
