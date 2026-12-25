//! Local performance sampling and on-demand game connection diagnostics.
use super::{
    ui::{INK, MINT, MUTED, text},
    *,
};
use anyhow::ensure;
use rivive::NetworkStats;
use std::collections::VecDeque;

const HISTORY: usize = 100;
const PERIOD: Duration = Duration::from_millis(100);
const SERIES: usize = 5;

#[derive(Default)]
pub(super) struct Overlay {
    pub(super) graphs: u8,
    pub(super) tuning: u8,
    network_log: Option<(rivive::NetworkLog, std::path::PathBuf, std::path::PathBuf)>,
    last: Option<(Instant, bool, NetworkStats)>,
    worst_frame: f32,
    samples: VecDeque<[f32; SERIES]>,
}
impl Overlay {
    #[cfg(test)]
    pub(super) fn network_log_paths(&self) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
        self.network_log
            .as_ref()
            .map(|(_, sent, recv)| (sent.clone(), recv.clone()))
    }
    pub fn reset(&mut self) {
        self.last = None;
        self.worst_frame = 0.;
        self.samples.clear();
    }
    fn sample(&mut self, now: Instant, dummy: bool, stats: NetworkStats, dt: f32) {
        let Some((at, was_dummy, prev)) = self.last else {
            self.last = Some((now, dummy, stats));
            return;
        };
        let elapsed = now.saturating_duration_since(at);
        if was_dummy != dummy
            || prev.sent_bytes > stats.sent_bytes
            || prev.received_bytes > stats.received_bytes
            || prev.snapshots > stats.snapshots
            || elapsed > Duration::from_secs(2)
        {
            self.reset();
            self.last = Some((now, dummy, stats));
            return;
        }
        self.worst_frame = self.worst_frame.max(dt * 1000.);
        if elapsed < PERIOD {
            return;
        }
        let rate = |diff: u64| diff as f32 / elapsed.as_secs_f32();
        if self.samples.len() == HISTORY {
            self.samples.pop_front();
        }
        self.samples.push_back([
            rate(stats.received_bytes - prev.received_bytes) / 1024.,
            rate(stats.sent_bytes - prev.sent_bytes) / 1024.,
            rate(stats.snapshots - prev.snapshots),
            stats.snapshot_age.as_secs_f32() * 1000.,
            self.worst_frame,
        ]);
        self.worst_frame = 0.;
        self.last = Some((now, dummy, stats));
    }
    fn draw(&self, c: &Canvas, stats: NetworkStats, ru: bool) {
        let tr = language(ru);
        let width = (c.size.x * 0.31).clamp(298., 382.);
        let x = c.size.x - width - 12.;
        let top = 86.;
        let step = ((c.size.y - top - 158.) / SERIES as f32).clamp(32., 64.);
        c.draw_rectangle(
            x,
            top,
            width,
            step * SERIES as f32 + 58.,
            INK.with_alpha(0.9),
        );
        let labels = [
            tr("Received", "Получено"),
            tr("Sent", "Отправлено"),
            tr("Snapshots", "Снимки"),
            tr("Snapshot age", "Возраст снимка"),
            tr("Max frame time", "Макс. время кадра"),
        ];
        let units = ["KiB/s", "KiB/s", "/s", "ms", "ms"];
        for i in 0..SERIES {
            let y = top + step * i as f32 + 7.;
            let color = [MINT, SKYBLUE, WHITE, Color::from_hex(0xffcb74), PINK][i];
            let peak = self.samples.iter().fold(0.01_f32, |v, s| v.max(s[i]));
            let current = self.samples.back().map_or(0., |s| s[i]);
            text(c, labels[i], x + 10., y + 14., 15, color);
            text(
                c,
                &format!("{current:.1} {}", units[i]),
                x + width - 104.,
                y + 14.,
                15,
                WHITE,
            );
            let area = step - 21.;
            let bottom = y + step - 2.;
            c.draw_rectangle(
                x + 10.,
                bottom - area,
                width - 20.,
                area,
                WHITE.with_alpha(0.055),
            );
            let dx = (width - 20.) / HISTORY as f32;
            for (j, s) in self.samples.iter().rev().enumerate() {
                let h = (area * s[i] / peak).max(0.8);
                c.draw_rectangle(
                    x + width - 10. - (j + 1) as f32 * dx,
                    bottom - h,
                    dx - 0.5,
                    h,
                    color.with_alpha(0.8),
                );
            }
        }
        let y = top + step * SERIES as f32;
        text(
            c,
            &format!(
                "UDP   ↓ {}    ↑ {}    ACK {}",
                stats.received_packets, stats.sent_packets, stats.pending
            ),
            x + 10.,
            y + 25.,
            14,
            WHITE,
        );
        text(
            c,
            &format!(
                "Resend {}    Req {}    Invalid {}",
                stats.retransmits, stats.requests, stats.invalid_packets
            ),
            x + 10.,
            y + 45.,
            14,
            MUTED,
        );
    }
}
fn draw_tuning(c: &Canvas, client: &Client, mode: u8) {
    let list = client
        .tuning_parameters()
        .filter(|(_, v, base)| mode == 2 || v != base)
        .collect::<Vec<_>>();
    let lines = list.len().max(1).div_ceil(2);
    let columns = if list.len() <= 12 { 1 } else { 2 };
    let rows = if columns == 1 { list.len() } else { lines };
    let width = ((c.size.x - 40.) / columns as f32).min(300.);
    let height = ((c.size.y - 145.) / rows.max(1) as f32).clamp(13., 20.);
    let size = (height - 2.).min(15.) as u16;
    c.draw_rectangle(
        12.,
        83.,
        width * columns as f32,
        rows as f32 * height + 43.,
        INK.with_alpha(0.92),
    );
    text(
        c,
        &format!(
            "Tuning   ·   zone {}   ·   {} / 47",
            client.tuning_zone().unwrap_or_default(),
            list.len()
        ),
        23.,
        107.,
        16,
        MINT,
    );
    for (i, (name, v, base)) in list.iter().enumerate() {
        let x = 23. + width * (i / rows) as f32;
        let y = 116. + height * ((i % rows) + 1) as f32;
        let color = if v != base { MINT } else { WHITE };
        text(c, name, x, y, size, color);
        text(c, &format!("{v:.2}"), x + width - 86., y, size, color);
    }
}
impl App {
    pub(super) fn sync_network_log(&mut self) {
        let Some((log, _, _)) = &self.diagnostics.network_log else {
            return;
        };
        if let Some(c) = &mut self.client {
            c.set_network_log(Some(log.clone()));
        }
        if let Some(d) = &mut self.dummy {
            d.client.set_network_log(Some(log.clone()));
        }
    }
    pub fn render_diagnostics(&mut self, c: &Canvas, now: Instant) {
        if self.diagnostics.graphs != 0
            && let Some(n) = self.active_client().network_stats()
        {
            let dummy = self.dummy.as_ref().is_some_and(|d| d.active);
            self.diagnostics.sample(now, dummy, n, self.keys.dt);
            if !self.controls.stats && !self.controls.input.scoreboard {
                self.diagnostics.draw(c, n, self.ru);
            }
        }
        if self.diagnostics.tuning != 0 && !self.controls.stats && !self.controls.input.scoreboard {
            draw_tuning(c, self.active_client(), self.diagnostics.tuning);
        }
    }
    pub fn diagnostic_command(&mut self, name: &str, arg: &str) -> Result<()> {
        match name {
            "dbg_graphs" | "dbg_tuning" => {
                let (setting, max) = if name == "dbg_graphs" {
                    (&mut self.diagnostics.graphs, 1)
                } else {
                    (&mut self.diagnostics.tuning, 2)
                };
                if !arg.is_empty() {
                    let n = arg.parse::<u8>()?;
                    ensure!(n <= max, "{name} 0..{max}");
                    *setting = n;
                }
                self.console.print(format!("{name}  {setting}"));
                if self.diagnostics.graphs == 0 {
                    self.diagnostics.reset();
                }
            }
            "dbg_lognetwork" => {
                ensure!(arg.is_empty(), "usage: dbg_lognetwork");
                if let Some((_, sent, recv)) = self.diagnostics.network_log.take() {
                    if let Some(c) = &mut self.client {
                        c.set_network_log(None);
                    }
                    if let Some(d) = &mut self.dummy {
                        d.client.set_network_log(None);
                    }
                    self.console.print(format!(
                        "dbg_lognetwork  0  ({}, {})",
                        sent.display(),
                        recv.display()
                    ));
                } else {
                    let dir = demos::directory()?.with_file_name("dumps");
                    std::fs::create_dir_all(&dir)?;
                    let stamp =
                        chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
                            .format("%Y-%m-%d_%H-%M-%S_%6f");
                    let sent = dir.join(format!("network_sent_{stamp}.txt"));
                    let recv = dir.join(format!("network_recv_{stamp}.txt"));
                    let log = rivive::NetworkLog::open(&sent, &recv)?;
                    if let Some(c) = &mut self.client {
                        c.set_network_log(Some(log.clone()));
                    }
                    if let Some(d) = &mut self.dummy {
                        d.client.set_network_log(Some(log.clone()));
                    }
                    self.console.print(format!("sent: {}", sent.display()));
                    self.console.print(format!("recv: {}", recv.display()));
                    self.diagnostics.network_log = Some((log, sent, recv));
                }
            }
            "ping" => {
                ensure!(arg.is_empty(), "usage: ping");
                self.client.as_mut().context("offline")?.ping()?;
            }
            "net_stats" => {
                ensure!(self.client.is_some(), "offline");
                let n = self.active_client().network_stats().context("offline")?;
                if let Some(t) = self.client.as_ref().and_then(Client::server_latency) {
                    self.console
                        .print(format!("Server RTT  {:.2} ms", t.as_secs_f64() * 1000.));
                }
                let port = |c: &Client| c.local_port().unwrap_or_default();
                self.console.print(format!(
                    "UDP main {}    dummy {}",
                    self.client.as_ref().map_or(0, port),
                    self.dummy.as_ref().map_or(0, |d| port(&d.client))
                ));
                self.console.print(format!(
                    "UDP RX {} bytes / {} packets    TX {} bytes / {} packets",
                    n.received_bytes, n.received_packets, n.sent_bytes, n.sent_packets
                ));
                self.console.print(format!(
                    "Retransmits {}    requests {}    pending {}    invalid {}",
                    n.retransmits, n.requests, n.pending, n.invalid_packets
                ));
                self.console.print(format!(
                    "RESEND received {}    answered {}    limit {}/s",
                    n.resend_requests_received,
                    n.resend_requests_answered,
                    self.config
                        .connection
                        .field("conn_resend_requests_per_second")
                        .unwrap()
                        .0
                ));
                self.console.print(format!(
                    "Snapshots {}    age {} ms    prediction {} ms",
                    n.snapshots,
                    n.snapshot_age.as_millis(),
                    n.prediction_ms
                ));
                if let Some(min) = n.min_time_left_ms {
                    self.console.print(format!(
                        "Input timing    late {}/{}    min {min} ms    margin {} ms",
                        n.inputs_late, n.input_samples, n.prediction_margin_ms
                    ));
                }
            }
            "tune_dump" => {
                ensure!(self.client.is_some(), "offline");
                let rows: Vec<_> = self
                    .active_client()
                    .tuning_parameters()
                    .filter(|(k, _, _)| k.contains(arg))
                    .map(|(k, v, d)| format!("{k}   {v:.2}    (default {d:.2})"))
                    .collect();
                ensure!(!rows.is_empty(), "no matching tuning parameter");
                for row in rows {
                    self.console.print(row);
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rates_and_peaks_are_scoped_to_the_active_connection() {
        let start = Instant::now();
        let mut graph = Overlay::default();
        let mut s = NetworkStats::default();
        graph.sample(start, false, s, 0.);
        graph.sample(start + PERIOD / 2, false, s, 0.050);
        s.received_bytes = 1024;
        s.sent_bytes = 512;
        s.snapshots = 3;
        graph.sample(start + PERIOD, false, s, 0.020);
        assert_eq!(graph.samples[0], [10., 5., 30., 0., 50.]);
        for i in 2..201 {
            graph.sample(start + PERIOD * i, false, s, 0.016);
        }
        assert_eq!(graph.samples.len(), HISTORY);
        graph.sample(start + PERIOD * 201, true, s, 0.);
        assert!(graph.samples.is_empty());
        graph.sample(start + PERIOD * 202, true, NetworkStats::default(), 0.);
        assert!(graph.samples.is_empty());
    }
}
