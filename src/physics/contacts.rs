//! Dynamic AntiPing. Only replay through the newly received server tick may
//! change history. A longer render prediction is always a disposable copy.
use super::*;
use crate::snapshot::{CHARACTER, DDNET_CHARACTER, History, Snapshot};
use std::collections::VecDeque;

fn bit(id: i32) -> u128 {
    1u128.checked_shl(id as u32).unwrap_or(0)
}

#[derive(Default)]
pub(super) struct Contacts {
    pub enabled: bool,
    local: u128,
    protected: u128,
    active: u128,
}

impl Contacts {
    pub fn new(s: &Snapshot, pre: &PreInputs, options: PredictionOptions) -> Self {
        if options.players() < 2 {
            return Self::default();
        }
        let local = s.local_id().map_or(0, bit) | pre.partner_id().map_or(0, bit);
        let mut protected = 0;
        if options.players() == 3 && options.cl_predict_freeze != 0 {
            for (id, ext) in s.extended(DDNET_CHARACTER) {
                if ext.get(1).is_some_and(|&end| end != 0) {
                    protected |= bit(id);
                }
            }
        }
        Self {
            enabled: true,
            local,
            protected,
            active: pre.contacts | protected,
        }
    }
    pub fn predicts(&self, id: i32) -> bool {
        (self.local | self.active) & bit(id) != 0
    }
    pub fn reset(&mut self, id: i32) {
        self.active &= !bit(id) | self.protected;
    }
    // Hooks and weapons from an unrelated player cancel prediction. Bumps
    // can extend a chain but cannot break it.
    pub fn hit(&mut self, owner: i32, target: i32, bump: bool) {
        if !self.enabled || self.local & bit(target) != 0 {
            return;
        }
        if self.predicts(owner) {
            self.active |= bit(target);
        } else if !bump {
            self.reset(target);
        }
    }
}

impl PreInputs {
    pub fn confirm_contacts(
        &mut self,
        history: &History,
        map: &Map,
        tune: &Tuning,
        teams: &[i32; 128],
        inputs: &VecDeque<(i32, Input)>,
        options: PredictionOptions,
    ) {
        let Some(s) = history.latest() else { return };
        let playing = |frame: &Snapshot| {
            frame
                .local_id()
                .is_some_and(|id| id < 128 && frame.get(CHARACTER, id).is_some())
                && !frame.spectating()
                && frame.spectator_view().is_none()
                && !frame.get(6, 0).is_some_and(|g| g[1] & 5 != 0)
        };
        let previous = history.previous().filter(|p| {
            (1..=MAX_PREDICTION_TICKS).contains(&(s.tick - p.tick))
                && p.local_id() == s.local_id()
                && playing(p)
                && playing(s)
        });
        let Some(prev) = previous else {
            self.contacts = 0;
            return;
        };
        let ninja = options.antiping()
            && options.weapons
            && s.objects(CHARACTER).any(|(_, c)| {
                c[19] == 5 && c[21] > 0 && (0..10).contains(&s.tick.saturating_sub(c[21]))
            });
        if options.players() < 2 && !ninja {
            self.contacts = 0;
            return;
        }
        // Keep the fire counter just before the replay. Do this before
        // advance() retires relayed input for these ticks.
        let first = inputs
            .partition_point(|(tick, _)| *tick <= prev.tick)
            .saturating_sub(1);
        let end = inputs.partition_point(|(tick, _)| *tick <= s.tick);
        let replay = inputs.range(first..end).copied().collect();
        let world = Prediction::new(map, tune, prev, teams, &replay, self, options);
        if ninja {
            self.ninja.confirm(s, &world);
        }
        self.contacts = world.contacts.active;
        if options.players() < 2 {
            return;
        }
        let mut next = Contacts::new(s, self, options);
        let mut visible = 0;
        let local = s.local_id().unwrap() as usize;
        let flags = |id| {
            s.extended_get(DDNET_CHARACTER, id)
                .and_then(|v| v.first())
                .copied()
                .unwrap_or(0)
        };
        let local_flags = flags(local as i32);
        for (id, c) in s.objects(CHARACTER).filter(|(id, _)| *id < 128) {
            let Some(old) = prev.get(CHARACTER, id) else {
                continue;
            };
            if teams[local] != teams[id as usize] || (local_flags | flags(id)) & SOLO != 0 {
                continue;
            }
            visible |= bit(id);
            if c[6] != old[6]
                || (c[7] ^ old[7]) & 1 != 0
                || (c[9] == ATTACHED && c[8] == -1 && (old[9] != ATTACHED || old[8] != -1))
            {
                next.reset(id);
            }
            // The server can show a hook whose input we never received.
            if c[9] == ATTACHED
                && (0..128).contains(&c[8])
                && (old[9] != ATTACHED || old[8] != c[8])
                && (options.cl_predict_freeze == 0
                    || !s
                        .extended_get(DDNET_CHARACTER, id)
                        .and_then(|v| v.get(1))
                        .is_some_and(|&end| end != 0))
            {
                next.hit(id, c[8], false);
            }
        }
        self.contacts = next.active & visible & !next.local;
    }
}
