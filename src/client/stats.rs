//! Teeworlds statboard counters, scoped to one map and one player slot.
use super::*;
use crate::snapshot::PLAYER_INFO;
use std::{collections::BTreeMap, io::Write};

#[derive(Default, Debug)]
pub struct PlayerStats {
    pub frags: u32,
    pub deaths: u32,
    pub suicides: u32,
    pub spree: u32,
    pub best: u32,
    pub frags_with: [u32; 6],
    pub deaths_from: [u32; 6],
    pub grabs: u32,
    pub captures: u32,
    pub active_ticks: u64,
    pub finishes: u32,
    pub best_ms: Option<i64>,
    playing: bool,
}
impl PlayerStats {
    pub fn ratio(&self) -> f64 {
        if self.deaths == 0 {
            0.
        } else {
            f64::from(self.frags) / f64::from(self.deaths)
        }
    }
    pub fn per_minute(&self) -> f64 {
        if self.active_ticks == 0 {
            0.
        } else {
            f64::from(self.frags) * 3000. / self.active_ticks as f64
        }
    }
}
#[derive(Default)]
pub(super) struct Stats {
    players: BTreeMap<i32, PlayerStats>,
    last_tick: Option<i32>,
    carriers: Option<[i32; 2]>,
    drop_ticks: [Option<i32>; 2],
    game_over: bool,
}
impl Stats {
    pub fn update(&mut self, s: &Snapshot) {
        let over = s.game_over();
        if self.game_over && !over {
            *self = Self::default();
        }
        self.game_over = over;
        let elapsed = self
            .last_tick
            .replace(s.tick)
            .map_or(0, |t| s.tick.saturating_sub(t).max(0) as u64);
        self.players
            .retain(|&id, _| s.get(PLAYER_INFO, id).is_some());
        for (id, p) in s.objects(PLAYER_INFO).filter(|(id, _)| *id < 128) {
            let stats = self.players.entry(id).or_default();
            if stats.playing {
                stats.active_ticks += elapsed;
            }
            stats.playing = p[2] >= 0;
        }
        let carriers = s.flag_carriers();
        for (i, since) in self.drop_ticks.iter_mut().enumerate() {
            if carriers.is_some_and(|ids| ids[i] == -1) {
                // Native 0.7 supplies the original drop tick even on late
                // joins and seeks. Older protocols fall back to first sight.
                if let Some(tick) = s.match7().and_then(|m| m.flag_drop_ticks[i]) {
                    *since = Some(tick);
                } else {
                    since.get_or_insert(s.tick);
                }
            } else {
                *since = None;
            }
        }
        if let (Some(old), Some(new)) = (self.carriers, carriers) {
            for i in 0..2 {
                if old[i] == -2
                    && let Some(p) = self.players.get_mut(&new[i])
                {
                    p.grabs += 1;
                }
            }
        }
        self.carriers = carriers;
    }
    fn flag_visible(&self, team: usize) -> bool {
        match self.carriers.as_ref().and_then(|ids| ids.get(team)) {
            Some(-2) => true, // at stand
            Some(-1) => {
                let tick = self.last_tick.unwrap_or(0);
                let elapsed = tick.saturating_sub(self.drop_ticks[team].unwrap_or(tick));
                let interval = if elapsed >= 25 * 50 { 10 } else { 20 };
                (tick / interval) & 1 != 0
            }
            _ => false,
        }
    }
    pub fn kill(&mut self, killer: i32, victim: i32, weapon: i32) {
        if let Some(p) = self.players.get_mut(&victim) {
            p.deaths += 1;
            p.spree = 0;
            if let Some(n) = p.deaths_from.get_mut(weapon as usize) {
                *n += 1;
            }
            if killer == victim {
                p.suicides += 1;
            }
        }
        if killer != victim
            && let Some(p) = self.players.get_mut(&killer)
        {
            p.frags += 1;
            p.spree += 1;
            p.best = p.best.max(p.spree);
            if let Some(n) = p.frags_with.get_mut(weapon as usize) {
                *n += 1;
            }
        }
    }
    pub fn team_kill(&mut self, teams: &[i32; 128], team: i32) {
        for (&id, p) in &mut self.players {
            if p.playing && teams[id as usize] == team {
                p.deaths += 1;
                p.suicides += 1;
                p.spree = 0;
            }
        }
    }
    pub fn finish(&mut self, id: i32, time: i64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.finishes += 1;
            p.best_ms = Some(p.best_ms.unwrap_or(time).min(time));
        }
    }
    pub fn capture(&mut self, s: &Snapshot, text: &str) {
        if let Some((_, tail)) = text.split_once("flag was captured by '")
            && let Some((name, _)) = tail.rsplit_once('\'')
            && let Some((_, p)) = self
                .players
                .iter_mut()
                .find(|(i, p)| p.playing && s.name(**i) == name)
        {
            p.captures += 1;
        }
    }
}

fn field(text: &str) -> String {
    let safe = text.trim_start().starts_with(['=', '+', '-', '@']);
    format!(
        "\"{}{}\"",
        if safe { "'" } else { "" },
        text.replace('"', "\"\"").replace(['\n', '\r', '\t'], " ")
    )
}
impl Client {
    pub fn flag_visible(&self, team: usize) -> bool {
        self.stats.flag_visible(team)
    }
    pub fn stats(&self, id: i32) -> Option<&PlayerStats> {
        self.stats.players.get(&id)
    }
    pub fn write_stats(&self, out: &mut impl Write) -> Result<()> {
        let s = self.snapshot().context("no snapshot")?;
        let flags = s.with_flags();
        writeln!(
            out,
            "Local-player,Team,Name,Clan,Score,Frags,Deaths,Suicides,F/D-ratio,Net,FPM,Spree,Best,Hammer-F/D,Gun-F/D,Shotgun-F/D,Grenade-F/D,Laser-F/D,Ninja-F/D,GameWithFlags,Flag-grabs,Flag-captures,Finishes,Best-ms,Active-ms"
        )?;
        for (id, info) in s.objects(PLAYER_INFO) {
            let Some(p) = self.stats(id) else { continue };
            let local = Some(id) == s.local_id()
                || s.spectator_view().is_some_and(|(player, _)| player == id);
            write!(
                out,
                "{},{},{},{},{},{},{},{},{:.2},{},{:.1},{},{}",
                u8::from(local),
                info[2],
                field(&s.name(id)),
                field(&s.clan(id)),
                info[3],
                p.frags,
                p.deaths,
                p.suicides,
                p.ratio(),
                i64::from(p.frags) - i64::from(p.deaths),
                p.per_minute(),
                p.spree,
                p.best
            )?;
            for i in 0..6 {
                write!(out, ",{}/{}", p.frags_with[i], p.deaths_from[i])?;
            }
            writeln!(
                out,
                ",{},{},{},{},{},{}",
                u8::from(flags),
                p.grabs,
                p.captures,
                p.finishes,
                p.best_ms.map_or(String::new(), |t| t.to_string()),
                p.active_ticks * 20
            )?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_pickup_drop_blink_and_return() {
        use crate::codec::Message;
        let snap = |tick, flags, red, blue| {
            let raw = [
                0, 3, 0, 6, 0, flags, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, red, blue, 10, 4, 0, 4, 1,
                0, 0,
            ]
            .into_iter()
            .fold(Message::default(), Message::int);
            Snapshot::default().delta(tick, &raw.0, None).unwrap()
        };
        let mut stats = Stats::default();
        stats.update(&snap(1, 3, -2, -3));
        assert!(stats.flag_visible(0) && !stats.flag_visible(1));
        stats.update(&snap(3, 3, 4, -2));
        assert_eq!(stats.players[&4].grabs, 1);
        assert!(!stats.flag_visible(0) && stats.flag_visible(1));
        for (tick, visible) in [
            (20, true),
            (40, false),
            (1260, true),
            (1280, false),
            (1290, true),
        ] {
            stats.update(&snap(tick, 3, -1, -2));
            assert_eq!(stats.flag_visible(0), visible, "tick {tick}");
        }
        stats.update(&snap(1292, 3, 4, -2));
        assert_eq!(stats.players[&4].grabs, 1);
        stats.update(&snap(1294, 3, -1, -2));
        assert!(!stats.flag_visible(0));
        stats.update(&snap(1296, 3, -2, -2));
        assert!(stats.flag_visible(0));
        stats.update(&snap(1300, 1, -2, -2));
        assert!(!stats.flag_visible(0));

        let mut late = snap(1290, 3, -1, -1);
        let mut game = crate::snapshot::Match7::decode(3, 0, 0, late.tick);
        game.flag_drop_ticks = [Some(20), None];
        late.match7 = Some(game);
        let mut fresh = Stats::default();
        fresh.update(&late);
        assert!(fresh.flag_visible(0));
        assert!(!fresh.flag_visible(1));
    }
    #[test]
    fn weapons_sprees_and_race_times() {
        let mut stats = Stats::default();
        for id in 0..=1 {
            stats.players.insert(
                id,
                PlayerStats {
                    playing: true,
                    ..Default::default()
                },
            );
        }
        stats.kill(0, 1, 3);
        stats.kill(0, 1, 4);
        stats.kill(0, 0, -2);
        stats.finish(0, 2223);
        stats.finish(0, 2000);
        let p = &stats.players[&0];
        assert_eq!(
            (p.frags, p.deaths, p.suicides, p.spree, p.best),
            (2, 1, 1, 0, 2)
        );
        assert_eq!(p.frags_with[3], 1);
        assert_eq!(stats.players[&1].deaths_from[4], 1);
        assert_eq!(p.best_ms, Some(2000));
        stats.team_kill(&[0; 128], 0);
        assert_eq!(stats.players[&1].deaths, 3);
        assert_eq!(field("=1+1"), "\"'=1+1\"");
        assert_eq!(field("a,\"b"), "\"a,\"\"b\"");
    }
}
