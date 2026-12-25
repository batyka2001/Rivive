//! Undoable art, resource, envelope, sound, and zone-tuning editor commands.
use super::*;
use rivive::{EnvPoint, LayerPlacement, Quad, SoundSource};

fn parse_placement(value: Option<&str>) -> Result<LayerPlacement> {
    match value {
        None | Some("bg" | "background") => Ok(LayerPlacement::Background),
        Some("fg" | "foreground") => Ok(LayerPlacement::Foreground),
        Some(_) => bail!("placement must be bg or fg"),
    }
}

fn fixed_val(raw: &str) -> Result<i32> {
    let v: f32 = raw.parse()?;
    let scaled = (v * 1024.).round();
    ensure!(
        scaled.is_finite() && (i32::MIN as f32..i32::MAX as f32).contains(&scaled),
        "invalid envelope value"
    );
    Ok(scaled as i32)
}

impl Editor {
    pub(super) fn edit_art<T>(&mut self, f: impl FnOnce(&mut Document) -> Result<T>) -> Result<T> {
        self.commit();
        let before = self.doc.art_snapshot();
        let out = f(&mut self.doc)?;
        self.art_undo.push_back(before);
        self.undo_kind.push_back(true);
        self.redo.clear();
        self.art_redo.clear();
        self.redo_kind.clear();
        self.dirty = true;
        self.confirm = false;
        self.timer.changed();
        self.trim_history();
        Ok(out)
    }

    pub(super) fn art_command(&mut self, cmd: &str, arg: &str) -> Result<String> {
        match cmd {
            "editor_add_tile_layer" => {
                let mut args = arg.split_whitespace();
                let name = args
                    .next()
                    .context("editor_add_tile_layer <name> <w> <h> [bg|fg]")?;
                let w: usize = args
                    .next()
                    .context("editor_add_tile_layer <name> <w> <h> [bg|fg]")?
                    .parse()?;
                let h: usize = args
                    .next()
                    .context("editor_add_tile_layer <name> <w> <h> [bg|fg]")?
                    .parse()?;
                let placement = parse_placement(args.next())?;
                ensure!(
                    args.next().is_none(),
                    "editor_add_tile_layer <name> <w> <h> [bg|fg]"
                );
                let idx = self.edit_art(|doc| doc.add_tile_layer(name, w, h, placement))?;
                Ok(format!("tile layer #{idx} '{name}' {w}x{h}"))
            }
            "editor_set_tile" => {
                let mut args = arg.split_whitespace();
                let layer: usize = args
                    .next()
                    .context("editor_set_tile <layer> <x> <y> <index> [flags]")?
                    .parse()?;
                let x: usize = args
                    .next()
                    .context("editor_set_tile <layer> <x> <y> <index> [flags]")?
                    .parse()?;
                let y: usize = args
                    .next()
                    .context("editor_set_tile <layer> <x> <y> <index> [flags]")?
                    .parse()?;
                let index: u8 = args
                    .next()
                    .context("editor_set_tile <layer> <x> <y> <index> [flags]")?
                    .parse()?;
                let flags: u8 = match args.next() {
                    Some(v) => v.parse()?,
                    None => 0,
                };
                ensure!(
                    args.next().is_none(),
                    "editor_set_tile <layer> <x> <y> <index> [flags]"
                );
                self.edit_art(|doc| doc.set_tile_layer_tile(layer, x, y, [index, flags]))?;
                Ok(format!(
                    "tile layer #{layer} ({x}, {y}) = [{index}, {flags}]"
                ))
            }
            "editor_add_quad_layer" => {
                let mut args = arg.split_whitespace();
                let name = args
                    .next()
                    .context("editor_add_quad_layer <name> [image] [bg|fg]")?;
                let image: i32 = match args.next() {
                    Some(v) => v.parse()?,
                    None => -1,
                };
                let placement = parse_placement(args.next())?;
                ensure!(
                    args.next().is_none(),
                    "editor_add_quad_layer <name> [image] [bg|fg]"
                );
                let idx = self.edit_art(|doc| doc.add_quad_layer(name, image, placement))?;
                Ok(format!("quad layer #{idx} '{name}'"))
            }
            "editor_add_quad" => {
                let mut args = arg.split_whitespace();
                let layer: usize = args
                    .next()
                    .context("editor_add_quad <layer> <x> <y> <w> <h>")?
                    .parse()?;
                let x: f32 = args
                    .next()
                    .context("editor_add_quad <layer> <x> <y> <w> <h>")?
                    .parse()?;
                let y: f32 = args
                    .next()
                    .context("editor_add_quad <layer> <x> <y> <w> <h>")?
                    .parse()?;
                let w: f32 = args
                    .next()
                    .context("editor_add_quad <layer> <x> <y> <w> <h>")?
                    .parse()?;
                let h: f32 = args
                    .next()
                    .context("editor_add_quad <layer> <x> <y> <w> <h>")?
                    .parse()?;
                ensure!(
                    args.next().is_none(),
                    "editor_add_quad <layer> <x> <y> <w> <h>"
                );
                ensure!(
                    x.is_finite()
                        && y.is_finite()
                        && w.is_finite()
                        && h.is_finite()
                        && w > 0.
                        && h > 0.,
                    "invalid quad bounds"
                );
                let idx = self.edit_art(|doc| doc.add_quad(layer, Quad::rect(x, y, w, h)))?;
                Ok(format!("quad #{idx} on layer #{layer}"))
            }
            "editor_add_image" => {
                let mut args = arg.split_whitespace();
                let name = args.next().context("editor_add_image <name> [w] [h]")?;
                let w: u32 = match args.next() {
                    Some(v) => v.parse()?,
                    None => 1024,
                };
                let h: u32 = match args.next() {
                    Some(v) => v.parse()?,
                    None => 1024,
                };
                ensure!(args.next().is_none(), "editor_add_image <name> [w] [h]");
                let idx = self.edit_art(|doc| doc.add_external_image(name, w, h))?;
                Ok(format!("image #{idx} '{name}'"))
            }
            "editor_add_sound" => {
                let name = arg.trim().trim_matches('"');
                ensure!(!name.is_empty(), "editor_add_sound <name>");
                let idx = self.edit_art(|doc| doc.add_external_sound(name))?;
                Ok(format!("sound #{idx} '{name}'"))
            }
            "editor_add_env" => {
                let mut args = arg.split_whitespace();
                let name = args
                    .next()
                    .context("editor_add_env <name> <channels> [synced]")?;
                let channels: i32 = args
                    .next()
                    .context("editor_add_env <name> <channels> [synced]")?
                    .parse()?;
                let synced = match args.next() {
                    None | Some("1") => true,
                    Some("0") => false,
                    Some(_) => bail!("synced must be 0 or 1"),
                };
                ensure!(
                    args.next().is_none(),
                    "editor_add_env <name> <channels> [synced]"
                );
                let idx = self.edit_art(|doc| doc.add_envelope(name, channels, synced))?;
                Ok(format!("envelope #{idx} '{name}' ({channels}ch)"))
            }
            "editor_add_env_point" => {
                let mut args = arg.split_whitespace();
                let env: usize = args
                    .next()
                    .context("editor_add_env_point <env> <time_ms> <v0> <v1> <v2> <v3> [curve]")?
                    .parse()?;
                let time: i32 = args
                    .next()
                    .context("editor_add_env_point <env> <time_ms> <v0> <v1> <v2> <v3> [curve]")?
                    .parse()?;
                let values = [
                    fixed_val(args.next().context("missing v0")?)?,
                    fixed_val(args.next().context("missing v1")?)?,
                    fixed_val(args.next().context("missing v2")?)?,
                    fixed_val(args.next().context("missing v3")?)?,
                ];
                let curve: i32 = match args.next() {
                    Some(v) => v.parse()?,
                    None => 1,
                };
                ensure!(
                    args.next().is_none(),
                    "editor_add_env_point <env> <time_ms> <v0> <v1> <v2> <v3> [curve]"
                );
                let point = EnvPoint {
                    time,
                    curve,
                    values,
                    tangents: None,
                };
                let idx = self.edit_art(|doc| doc.add_env_point(env, point))?;
                Ok(format!("envelope #{env} point #{idx} at {time}ms"))
            }
            "editor_add_sound_layer" => {
                let mut args = arg.split_whitespace();
                let name = args
                    .next()
                    .context("editor_add_sound_layer <name> <track> [bg|fg]")?;
                let track: i32 = args
                    .next()
                    .context("editor_add_sound_layer <name> <track> [bg|fg]")?
                    .parse()?;
                let placement = parse_placement(args.next())?;
                ensure!(
                    args.next().is_none(),
                    "editor_add_sound_layer <name> <track> [bg|fg]"
                );
                let idx = self.edit_art(|doc| doc.add_sound_layer(name, track, placement))?;
                Ok(format!("sound layer #{idx} '{name}' track {track}"))
            }
            "editor_add_sound_source" => {
                let mut args = arg.split_whitespace();
                let layer: usize = args
                    .next()
                    .context("editor_add_sound_source <layer> <x> <y> <radius>")?
                    .parse()?;
                let x: f32 = args
                    .next()
                    .context("editor_add_sound_source <layer> <x> <y> <radius>")?
                    .parse()?;
                let y: f32 = args
                    .next()
                    .context("editor_add_sound_source <layer> <x> <y> <radius>")?
                    .parse()?;
                let radius: i32 = args
                    .next()
                    .context("editor_add_sound_source <layer> <x> <y> <radius>")?
                    .parse()?;
                ensure!(
                    args.next().is_none(),
                    "editor_add_sound_source <layer> <x> <y> <radius>"
                );
                ensure!(
                    x.is_finite() && y.is_finite() && radius > 0,
                    "invalid sound source"
                );
                let idx = self.edit_art(|doc| {
                    doc.add_sound_source(layer, SoundSource::circle_px(x, y, radius))
                })?;
                Ok(format!("sound source #{idx} on layer #{layer}"))
            }
            "editor_tune_zone" => {
                let mut args = arg.split_whitespace();
                let zone: u8 = args
                    .next()
                    .context("editor_tune_zone <zone> <param> <value>")?
                    .parse()?;
                let param = args
                    .next()
                    .context("editor_tune_zone <zone> <param> <value>")?;
                let value: f32 = args
                    .next()
                    .context("editor_tune_zone <zone> <param> <value>")?
                    .parse()?;
                ensure!(
                    args.next().is_none(),
                    "editor_tune_zone <zone> <param> <value>"
                );
                self.edit_art(|doc| doc.set_zone_tuning(zone, param, value))?;
                Ok(format!("zone {zone}: {param} = {value}"))
            }
            "editor_zone_list" => {
                ensure!(arg.is_empty(), "editor_zone_list");
                let lines = self.doc.zone_tuning_lines();
                if lines.is_empty() {
                    Ok("no zone tunings".into())
                } else {
                    Ok(lines.join("\n"))
                }
            }
            _ => bail!("unknown editor command '{cmd}'"),
        }
    }
}

impl App {
    pub(in crate::desktop) fn editor_art_command(
        &mut self,
        cmd: &str,
        arg: &str,
    ) -> Result<String> {
        ensure!(
            self.client.is_none() && self.pending.is_none() && self.local.is_none(),
            "disconnect first"
        );
        let editor = self.editor.as_mut().context("open the editor first")?;
        let msg = editor.art_command(cmd, arg)?;
        if cmd != "editor_zone_list" {
            editor.status = msg.clone();
        }
        Ok(msg)
    }
}
