//! Relayed inputs are hints for future ticks. Never apply them to the snapshot itself.
use crate::{
    Input,
    codec::Reader,
    snapshot::{CHARACTER, Snapshot},
};
use std::collections::BTreeMap;

pub(crate) const PREINPUT: uuid::Uuid = uuid::uuid!("b5d3a686-ad59-382c-b3de-d9fedc3320ae");

#[derive(Default)]
pub(crate) struct PreInputs {
    pub(super) lights: super::entities::Lights,
    pub(super) flight: super::projectile::FlightHistory,
    pub(super) contacts: u128,
    pub(super) ninja: super::ninja::NinjaHistory,
    pending: BTreeMap<(i32, i32), Input>,
    previous: BTreeMap<i32, Input>,
    pub(super) hammer_hits: BTreeMap<i32, i32>,
    partner: Option<(i32, i32)>,
}
impl PreInputs {
    pub fn observe_lights(&mut self, s: &Snapshot, map: &super::Map) {
        self.lights.observe(s, map);
    }
    pub fn receive(&mut self, mut r: Reader<'_>, s: &Snapshot) -> anyhow::Result<bool> {
        let input = Input {
            direction: r.int()?.clamp(-1, 1),
            target: [r.int()?, r.int()?].map(|v| v.clamp(-(1 << 20), 1 << 20)),
            jump: r.int()? != 0,
            fire: r.int()?,
            hook: r.int()? != 0,
            wanted_weapon: r.int()?,
            next_weapon: r.int()?,
            prev_weapon: r.int()?,
            ..Default::default()
        };
        let owner = r.int()?;
        let tick = r.int()?;
        // server.cpp allows four seconds of lead plus one tick.
        if !(0..128).contains(&owner)
            || Some(owner) == s.local_id()
            // Both local connections already share the exact input stream.
            // Late relays can be retimed by the server and repeat a button.
            || Some(owner) == self.partner_id()
            || s.get(CHARACTER, owner).is_none()
            || tick <= s.tick
            || tick > s.tick.saturating_add(201)
        {
            return Ok(false);
        }
        self.pending.insert((tick, owner), input);
        Ok(true)
    }
    pub fn advance(&mut self, s: &Snapshot, previous: Option<&super::Prediction>) {
        self.ninja.observe(s, previous);
        self.flight.observe(s);
        // Snapshots contain the attack tick but not the reload timer.
        // Preserve a successful swing's longer delay across delta bases.
        self.hammer_hits.retain(|&id, at| {
            s.get(CHARACTER, id)
                .is_some_and(|c| c[19] == 0 && c[21] == *at)
        });
        for (id, ch) in s.objects(CHARACTER) {
            let attack = ch[21];
            if ch[19] != 0 || attack <= 0 || !(0..=4).contains(&s.tick.saturating_sub(attack)) {
                continue;
            }
            let predicted = previous
                .and_then(|p| p.weapon_for(Some(id)))
                .and_then(|w| w.hammer_hit);
            if predicted == Some(attack) {
                self.hammer_hits.insert(id, attack);
            }
        }
        // Hammer-hit events have a position but no owner. Only attribute
        // one if there is a single recent swing within hammer reach.
        for (_, hit) in s.objects(16).take(64) {
            let mut possible = s.objects(CHARACTER).filter(|(_, c)| {
                c[19] == 0
                    && c[21] > 0
                    && (0..=3).contains(&s.tick.saturating_sub(c[21]))
                    && (c[1] as f32 - hit[0] as f32).hypot(c[2] as f32 - hit[1] as f32) <= 64.
            });
            if let Some((id, ch)) = possible.next()
                && possible.next().is_none()
            {
                self.hammer_hits.insert(id, ch[21]);
            }
        }
        if self
            .partner_id()
            .is_some_and(|id| s.get(CHARACTER, id).is_none())
        {
            self.forget_partner();
        }
        self.previous
            .retain(|&id, _| s.get(CHARACTER, id).is_some());
        self.pending.retain(|&(t, id), input| {
            if s.get(CHARACTER, id).is_none() {
                return false;
            }
            if t <= s.tick {
                self.previous.insert(id, *input);
                return false;
            }
            true
        });
    }
    pub fn previous_input(&self, id: i32) -> Option<Input> {
        self.previous.get(&id).copied()
    }
    pub fn owners(&self) -> impl Iterator<Item = i32> + '_ {
        self.pending.keys().map(|&(_, id)| id)
    }
    pub(super) fn partner_id(&self) -> Option<i32> {
        self.partner.map(|(id, _)| id)
    }
    pub fn forget_partner(&mut self) -> bool {
        let Some((id, _)) = self.partner.take() else {
            return false;
        };
        self.pending.retain(|&(_, owner), _| owner != id);
        self.previous.remove(&id);
        true
    }
    pub fn reset_contacts(&mut self) {
        self.contacts = 0;
    }
    pub fn share(
        &mut self,
        snapshot: i32,
        id: i32,
        inputs: &std::collections::VecDeque<(i32, Input)>,
    ) -> bool {
        let Some(&(last, _)) = inputs.back() else {
            return false;
        };
        if self.partner == Some((id, last)) {
            return false;
        }
        if self.partner_id() != Some(id) {
            self.forget_partner();
            self.pending.retain(|&(_, owner), _| owner != id);
            self.previous.remove(&id);
        }
        self.partner = Some((id, last));
        // Copy only input from the other local connection, including the
        // counter just before our replay window. Both use server tick ids.
        for &(t, input) in inputs.iter().rev() {
            if t <= snapshot {
                self.previous.insert(id, input);
                break;
            }
            if t <= snapshot.saturating_add(201) {
                self.pending.insert((t, id), input);
            }
        }
        true
    }
    pub fn get(&self, tick: i32, id: i32) -> Option<Input> {
        self.pending.get(&(tick, id)).copied()
    }
}
