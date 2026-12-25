//! Fractional 50 Hz time for local prediction. The server reports how early
//! each input arrived. Like DDNet's CSmoothTime, adjust the rate towards a
//! target computed from that input, independent of snapshot arrival jitter.
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct PredictionClock {
    anchor: Option<Instant>,
    phase: f64,
    correction: f64,
    sent: VecDeque<(i32, Instant)>,
    last_tick: Option<i32>,
    spikes: u8,
    margins: VecDeque<i32>,
}

impl PredictionClock {
    fn time(&self, now: Instant) -> f64 {
        let elapsed = self
            .anchor
            .map_or(0., |t| now.saturating_duration_since(t).as_secs_f64());
        // Limit the rate change, even after a burst of late acknowledgements.
        // Never apply more than the pending correction during a network stall.
        let rate = if self.correction > 0. { 6. } else { 2. };
        let delta = self.correction * (elapsed * rate).min(1.);
        self.phase + elapsed * 50. + delta.clamp(-elapsed * 6., elapsed * 12.)
    }
    pub fn record_stats(&self, stats: &mut crate::NetworkStats) {
        stats.input_samples = self.margins.len();
        stats.inputs_late = self.margins.iter().filter(|&&m| m < 0).count();
        stats.min_time_left_ms = self.margins.iter().copied().min();
    }
    pub fn fraction(&self, now: Instant) -> Option<f64> {
        Some((self.time(now) - f64::from(self.last_tick?) + 1.).clamp(0., 1.))
    }
    pub fn advance(&mut self, now: Instant, snapshot: i32) -> Option<i32> {
        let distance = self.time(now) - f64::from(snapshot);
        if self.anchor.is_none() || distance < -25. || distance > 55. && self.sent.is_empty() {
            *self = Self {
                anchor: Some(now),
                phase: f64::from(snapshot) + 2.,
                ..Self::default()
            };
        }
        let tick = (self.time(now).floor() as i32).saturating_add(1);
        self.record(tick, now)
    }
    // Main and dummy are updated sequentially. Sample the main clock once
    // per frame so crossing a tick boundary between sockets cannot split a pair.
    pub fn follow(&mut self, main: &Self, now: Instant, snapshot: i32) -> Option<i32> {
        let Some(tick) = main
            .last_tick
            .filter(|t| (-2..=25).contains(&t.saturating_sub(snapshot)))
        else {
            return self.advance(now, snapshot);
        };
        self.phase = main.phase;
        self.anchor = main.anchor;
        self.correction = main.correction;
        self.record(tick, now)
    }
    fn record(&mut self, tick: i32, now: Instant) -> Option<i32> {
        if self.last_tick.is_some_and(|last| last >= tick) {
            return None;
        }
        self.last_tick = Some(tick);
        if self.sent.len() >= 64 {
            self.sent.pop_front();
        }
        self.sent.push_back((tick, now));
        Some(tick)
    }
    pub fn feedback(&mut self, now: Instant, tick: i32, remaining: i32, margin: i32) {
        let Some(i) = self.sent.iter().position(|&(t, _)| t == tick) else {
            return;
        };
        let (_, sent) = self.sent[i];
        self.sent.drain(..=i);
        let rtt = now.saturating_duration_since(sent);
        if rtt > Duration::from_secs(1) || !(-1000..=1000).contains(&remaining) {
            return;
        }
        if self.margins.len() == 100 {
            self.margins.pop_front();
        }
        self.margins.push_back(remaining);
        if remaining < -50 {
            self.spikes = self.spikes.saturating_add(5).min(50);
            if self.spikes < 15 {
                return;
            }
        } else {
            self.spikes = self.spikes.saturating_sub(1);
        }
        // TimeLeft is relative to the *intended* tick boundary, not the
        // latest server snapshot. Keep one interpolation interval on LAN.
        let rtt_ms = rtt.as_secs_f64() * 1000.;
        let reserve = f64::from(margin).max(24. - rtt_ms);
        let target = f64::from(tick) - 1. + (rtt_ms + reserve - f64::from(remaining)) / 20.;
        let current = self.time(now);
        self.phase = current;
        self.anchor = Some(now);
        self.correction = (target - current).clamp(-12., 12.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_uses_primary_tick_across_frame_boundary() {
        let start = Instant::now();
        let mut main = PredictionClock::default();
        let mut other = PredictionClock::default();
        let tick = main.advance(start, 100).unwrap();
        let late = start + Duration::from_millis(21);
        assert_eq!(other.follow(&main, late, 100), Some(tick));
        assert_eq!(other.follow(&main, late, 100), None);
        assert_eq!(main.advance(late, 100), Some(tick + 1));
        assert_eq!(other.follow(&main, late, 100), Some(tick + 1));
        assert_eq!(main.fraction(late), other.fraction(late));
        assert_eq!(other.sent.len(), 2);
    }
    #[test]
    fn reordered_feedback_and_single_spike_do_not_move_clock() {
        let mut clock = PredictionClock::default();
        let start = Instant::now();
        let a = clock.advance(start, 100).unwrap();
        let b = clock
            .advance(start + Duration::from_millis(20), 100)
            .unwrap();
        let now = start + Duration::from_millis(45);
        let before = clock.time(now);
        clock.feedback(now, b, -65, 10);
        clock.feedback(now, a, 100, 10);
        assert_eq!(clock.time(now), before);
        assert_eq!(clock.time(now + Duration::from_millis(20)), before + 1.);
    }
    #[test]
    fn feedback_never_steps_back_or_skips_ticks() {
        let start = Instant::now();
        let mut clock = PredictionClock::default();
        let mut prev = 0.;
        let mut tick = None;
        let mut replies = VecDeque::new();
        for ms in 0..4000 {
            let now = start + Duration::from_millis(ms);
            if let Some((at, t)) = replies.front().copied()
                && ms >= at
            {
                clock.feedback(now, t, if ms < 1800 { -22 } else { 52 }, 10);
                replies.pop_front();
            }
            if let Some(t) = clock.advance(now, 100 + (ms / 40) as i32 * 2) {
                if let Some(last) = tick {
                    assert_eq!(t, last + 1);
                }
                tick = Some(t);
                replies.push_back((ms + 110, t));
            }
            let next = clock.time(now);
            if ms > 0 {
                assert!((0.043..0.063).contains(&(next - prev)));
            }
            prev = next;
        }
    }
}
