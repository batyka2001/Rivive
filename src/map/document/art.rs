//! Decorative tile layers, quad layers, images, envelopes, sound tracks/layers,
//! and zone tuning parameters for DATA v4 map documents.
use super::*;
use crate::map_art::{
    ArtState, EnvPoint, EnvTangents, Envelope, GroupSlot, ImageData, LayerPlacement, LayerRef,
    MapArtSnapshot, MapImage, MapSound, Quad, QuadLayer, SoundData, SoundLayer, SoundShape,
    SoundSource, TileLayer,
};
use std::collections::BTreeMap;

const BEZIER_UUID: uuid::Uuid = uuid::uuid!("3ab4f84d-d9cc-3c78-b585-0d6ccdb2e25c");

fn str_to_ints<const N: usize>(s: &str) -> [i32; N] {
    let mut end = s.len().min(N * 4 - 1);
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = &s.as_bytes()[..end];
    std::array::from_fn(|i| {
        let mut buf = [0u8; 4];
        for (j, slot) in buf.iter_mut().enumerate() {
            let k = i * 4 + j;
            *slot = if k == N * 4 - 1 {
                0
            } else {
                bytes.get(k).copied().unwrap_or(0).wrapping_add(128)
            };
        }
        i32::from_be_bytes(buf)
    })
}

fn ints_to_str(words: &[i32]) -> String {
    if words.is_empty() {
        return String::new();
    }
    let total = words.len() * 4 - 1;
    let mut out = Vec::with_capacity(total);
    for b in words.iter().flat_map(|w| w.to_be_bytes()).take(total) {
        let c = b.wrapping_sub(128);
        if c == 0 {
            break;
        }
        out.push(c);
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn i32_words(data: &[u8]) -> Vec<i32> {
    data.as_chunks::<4>()
        .0
        .iter()
        .map(|b| i32::from_le_bytes(*b))
        .collect()
}

fn validate_resource_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name.len() <= 127
            && name.trim() == name
            && !matches!(name, "." | "..")
            && !name.chars().any(char::is_control)
            && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']),
        "invalid resource name"
    );
    Ok(())
}

fn validate_name(name: &str, max_bytes: usize) -> Result<()> {
    ensure!(
        !name.is_empty() && name.len() <= max_bytes && !name.chars().any(char::is_control),
        "name must be 1–{max_bytes} bytes without control characters"
    );
    Ok(())
}

fn canonical_tune_param(key: &str) -> Option<&'static str> {
    crate::physics::Tuning::default()
        .parameters()
        .find_map(|(n, _, _)| n.eq_ignore_ascii_case(key).then_some(n))
}

fn quantize_tune(value: f32) -> Result<f32> {
    let fixed = value * 100.;
    ensure!(
        fixed.is_finite() && (i32::MIN as f32..i32::MAX as f32).contains(&fixed),
        "invalid tuning value"
    );
    let q = fixed.trunc() / 100.;
    Ok(if q == 0. { 0. } else { q })
}

fn format_tune(value: f32) -> String {
    let v = if value == 0. { 0. } else { value };
    let formatted = format!("{v:.2}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-0" {
        "0".into()
    } else {
        trimmed.into()
    }
}

fn parse_tune_line(line: &str) -> Option<(u8, &'static str, f32)> {
    let mut fields = line.split_ascii_whitespace().map(|s| s.trim_matches('"'));
    let zone = match fields.next() {
        Some("tune") => 0,
        Some("tune_zone") => fields.next()?.parse::<u8>().ok()?,
        _ => return None,
    };
    let param = canonical_tune_param(fields.next()?)?;
    let val = fields.next()?.parse::<f32>().ok()?;
    let q = quantize_tune(val).ok()?;
    if fields.next().is_some() {
        return None;
    }
    Some((zone, param, q))
}

fn read_tangents(data: &[u8]) -> Option<EnvTangents> {
    let w = i32_words(data);
    if w.len() < 16 {
        return None;
    }
    Some(EnvTangents {
        in_x: [w[0], w[1], w[2], w[3]],
        in_y: [w[4], w[5], w[6], w[7]],
        out_x: [w[8], w[9], w[10], w[11]],
        out_y: [w[12], w[13], w[14], w[15]],
    })
}

fn decode_quad(raw: &[u8; 152]) -> Quad {
    let w = i32_words(raw);
    Quad {
        points: std::array::from_fn(|i| [w[i * 2], w[i * 2 + 1]]),
        pivot: [w[8], w[9]],
        colors: std::array::from_fn(|i| {
            [
                w[10 + i * 4].clamp(0, 255) as u8,
                w[11 + i * 4].clamp(0, 255) as u8,
                w[12 + i * 4].clamp(0, 255) as u8,
                w[13 + i * 4].clamp(0, 255) as u8,
            ]
        }),
        uv: std::array::from_fn(|i| [w[26 + i * 2], w[27 + i * 2]]),
        pos_env: w[34],
        pos_env_offset: w[35],
        color_env: w[36],
        color_env_offset: w[37],
    }
}

fn encode_quads(quads: &[Quad]) -> Vec<u8> {
    let mut out = Vec::with_capacity(quads.len() * 152);
    for q in quads {
        let mut w = [0i32; 38];
        for (i, &[x, y]) in q.points.iter().enumerate() {
            w[i * 2] = x;
            w[i * 2 + 1] = y;
        }
        w[8] = q.pivot[0];
        w[9] = q.pivot[1];
        for (i, color) in q.colors.iter().enumerate() {
            for (c, &channel) in color.iter().enumerate() {
                w[10 + i * 4 + c] = i32::from(channel);
            }
        }
        for (i, &[u, v]) in q.uv.iter().enumerate() {
            w[26 + i * 2] = u;
            w[27 + i * 2] = v;
        }
        w[34] = q.pos_env;
        w[35] = q.pos_env_offset;
        w[36] = q.color_env;
        w[37] = q.color_env_offset;
        out.extend(w.into_iter().flat_map(i32::to_le_bytes));
    }
    out
}

fn decode_sound_source(w: [i32; 13]) -> SoundSource {
    let shape = if w[10] == 1 {
        SoundShape::Circle { radius: w[11] }
    } else {
        SoundShape::Rectangle {
            width: w[11],
            height: w[12],
        }
    };
    SoundSource {
        x: w[0],
        y: w[1],
        repeat: w[2] != 0,
        pan: w[3] != 0,
        delay: w[4],
        falloff: w[5].clamp(0, 255) as u8,
        pos_env: w[6],
        pos_env_offset: w[7],
        vol_env: w[8],
        vol_env_offset: w[9],
        shape,
    }
}

fn encode_sound_sources(sources: &[SoundSource]) -> Vec<u8> {
    let mut out = Vec::with_capacity(sources.len() * 52);
    for s in sources {
        let (shape_type, p0, p1) = match s.shape {
            SoundShape::Circle { radius } => (1, radius, 0),
            SoundShape::Rectangle { width, height } => (0, width, height),
        };
        let words = [
            s.x,
            s.y,
            i32::from(s.repeat),
            i32::from(s.pan),
            s.delay,
            i32::from(s.falloff),
            s.pos_env,
            s.pos_env_offset,
            s.vol_env,
            s.vol_env_offset,
            shape_type,
            p0,
            p1,
        ];
        out.extend(words.into_iter().flat_map(i32::to_le_bytes));
    }
    out
}

fn physics_from_flag(flag: i32) -> Option<PhysicsLayer> {
    match flag {
        1 => Some(PhysicsLayer::Game),
        2 => Some(PhysicsLayer::Tele),
        4 => Some(PhysicsLayer::Speedup),
        8 => Some(PhysicsLayer::Front),
        16 => Some(PhysicsLayer::Switch),
        32 => Some(PhysicsLayer::Tune),
        _ => None,
    }
}

fn default_group_meta(name: &str) -> [i32; 15] {
    let encoded = str_to_ints::<3>(name);
    [
        3, 0, 0, 100, 100, 0, 0, 0, 0, 0, 0, 0, encoded[0], encoded[1], encoded[2],
    ]
}

fn adjust_ref(slot: &mut i32, removed: i32) {
    if *slot == removed {
        *slot = -1;
    } else if *slot > removed {
        *slot -= 1;
    }
}

fn validate_env_ref(envelopes: &[Envelope], env: i32) -> Result<()> {
    ensure!(
        env == -1 || (env >= 0 && (env as usize) < envelopes.len()),
        "envelope index out of range"
    );
    Ok(())
}

pub(super) fn parse_art(file: &Datafile<'_>) -> ArtState {
    let mut art = ArtState::default();
    let mut raw_groups: Vec<[i32; 15]> = Vec::new();
    let mut raw_layers: Vec<&[u8]> = Vec::new();
    let mut env_specs: Vec<(i32, i32, usize, usize, String, bool)> = Vec::new();
    let mut env_points: &[u8] = &[];
    let bezier_kind = file.extended_type(BEZIER_UUID).ok().flatten();
    let mut bezier_points: &[u8] = &[];
    let mut settings_seen = false;

    for entry in file.entries() {
        let Ok((kind, id, raw)) = entry else {
            continue;
        };
        if Some(kind) == bezier_kind {
            bezier_points = raw;
            continue;
        }
        match kind {
            1 if !settings_seen && id == 0 && raw.len() >= 24 => {
                settings_seen = true;
                let w = i32_words(raw);
                if w[5] >= 0
                    && let Ok(bytes) = file.block(w[5] as usize, 1024 * 1024)
                {
                    for line in bytes.split(|&b| b == 0).take(32768) {
                        let Ok(text) = std::str::from_utf8(line) else {
                            continue;
                        };
                        if text.is_empty() {
                            continue;
                        }
                        if let Some((zone, param, val)) = parse_tune_line(text) {
                            art.zone_tunings
                                .entry(zone)
                                .or_default()
                                .insert(param.to_owned(), val);
                        } else {
                            art.other_settings.push(text.to_owned());
                        }
                    }
                }
            }
            2 => {
                let w = i32_words(raw);
                if w.len() >= 6 && art.images.len() < 128 {
                    let name = if w[4] >= 0 {
                        file.block(w[4] as usize, 256)
                            .ok()
                            .and_then(|b| {
                                std::str::from_utf8(&b)
                                    .ok()
                                    .map(|s| s.trim_end_matches('\0').to_owned())
                            })
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let width = w[1].max(0) as u32;
                    let height = w[2].max(0) as u32;
                    let data = if w[3] != 0 {
                        ImageData::External
                    } else if width > 0 && height > 0 && w[5] >= 0 {
                        let len = width as usize * height as usize * 4;
                        match file.block(w[5] as usize, len) {
                            Ok(bytes) if bytes.len() == len => ImageData::Embedded(bytes),
                            _ => ImageData::External,
                        }
                    } else {
                        ImageData::External
                    };
                    art.images.push(MapImage {
                        name,
                        width,
                        height,
                        data,
                    });
                }
            }
            3 => {
                let w = i32_words(raw);
                if w.len() >= 4 && env_specs.len() < 4096 && w[2] >= 0 && w[3] >= 0 {
                    let name = if w.len() >= 12 {
                        ints_to_str(&w[4..12])
                    } else {
                        String::new()
                    };
                    let synced = w.get(12).is_none_or(|&v| v != 0);
                    env_specs.push((w[0], w[1], w[2] as usize, w[3] as usize, name, synced));
                }
            }
            4 => {
                let w = i32_words(raw);
                if w.len() >= 7 && raw_groups.len() < 1024 {
                    let mut meta = [0i32; 15];
                    let n = w.len().min(15);
                    meta[..n].copy_from_slice(&w[..n]);
                    raw_groups.push(meta);
                }
            }
            5 => {
                if raw_layers.len() < 4096 {
                    raw_layers.push(raw);
                }
            }
            6 => env_points = raw,
            7 => {
                let w = i32_words(raw);
                if w.len() >= 4 && art.sound_tracks.len() < 64 {
                    let name = if w[2] >= 0 {
                        file.block(w[2] as usize, 256)
                            .ok()
                            .and_then(|b| {
                                std::str::from_utf8(&b)
                                    .ok()
                                    .map(|s| s.trim_end_matches('\0').to_owned())
                            })
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let data = if w[1] != 0 {
                        SoundData::External
                    } else if w[3] >= 0 {
                        match file.block(w[3] as usize, 8 * 1024 * 1024) {
                            Ok(bytes) => SoundData::Embedded(bytes),
                            Err(_) => SoundData::External,
                        }
                    } else {
                        SoundData::External
                    };
                    art.sound_tracks.push(MapSound { name, data });
                }
            }
            _ => {}
        }
    }

    let stride = if env_specs.iter().any(|e| e.0 >= 3) {
        88
    } else {
        24
    };
    let has_ext_bezier = stride == 24 && bezier_points.len() / 64 == env_points.len() / 24;
    for (_, channels, first, num, name, synced) in env_specs {
        let mut points = Vec::new();
        if first + num <= env_points.len() / stride {
            for (i, chunk) in env_points[first * stride..(first + num) * stride]
                .chunks_exact(stride)
                .enumerate()
            {
                let w = i32_words(&chunk[..24]);
                let tangents = if stride == 88 {
                    read_tangents(&chunk[24..])
                } else if has_ext_bezier {
                    read_tangents(&bezier_points[(first + i) * 64..])
                } else {
                    None
                };
                points.push(EnvPoint {
                    time: w[0],
                    curve: w[1],
                    values: [w[2], w[3], w[4], w[5]],
                    tangents,
                });
            }
        }
        art.envelopes.push(Envelope {
            name,
            channels,
            synced,
            points,
        });
    }

    let game_layer_idx = raw_layers.iter().position(|raw| {
        let w = i32_words(raw);
        w.len() >= 7 && w[1] == 2 && w[6] == 1
    });

    for meta in raw_groups {
        let start = meta[5].max(0) as usize;
        let num = meta[6].max(0) as usize;
        let end = (start + num).min(raw_layers.len());
        let is_game = game_layer_idx.is_some_and(|gi| (start..end).contains(&gi));
        let mut layers = Vec::new();
        for (layer_idx, raw) in raw_layers.iter().enumerate().take(end).skip(start) {
            let placement = if game_layer_idx.is_some_and(|gi| layer_idx > gi) {
                LayerPlacement::Foreground
            } else {
                LayerPlacement::Background
            };
            let w = i32_words(raw);
            if w.len() >= 7
                && w[1] == 2
                && let Some(pl) = physics_from_flag(w[6])
            {
                layers.push(LayerRef::Physics(pl));
                continue;
            }
            if w.len() >= 15 && w[1] == 2 && w[6] == 0 && w[4] > 0 && w[5] > 0 {
                let width = w[4] as usize;
                let height = w[5] as usize;
                if let Some(n) = width.checked_mul(height)
                    && n <= MAX_TILES
                    && w[14] >= 0
                    && let Ok(bytes) = file.block(w[14] as usize, n * 4)
                {
                    let mut tiles = Vec::with_capacity(n);
                    for t in bytes.as_chunks::<4>().0 {
                        let count = if w[3] >= 4 { t[2] as usize + 1 } else { 1 };
                        if tiles.len() + count > n {
                            break;
                        }
                        tiles.extend(std::iter::repeat_n([t[0], t[1]], count));
                    }
                    if tiles.len() == n {
                        let id = art.next_id;
                        art.next_id += 1;
                        let name = if w.len() >= 18 {
                            ints_to_str(&w[15..18])
                        } else {
                            String::new()
                        };
                        art.tile_layers.push(TileLayer {
                            name,
                            width,
                            height,
                            tiles,
                            color: [
                                w[7].clamp(0, 255) as u8,
                                w[8].clamp(0, 255) as u8,
                                w[9].clamp(0, 255) as u8,
                                w[10].clamp(0, 255) as u8,
                            ],
                            color_env: w[11],
                            color_env_offset: w[12],
                            image: w[13],
                            detail: w[2] & 1 != 0,
                            placement,
                        });
                        art.tile_ids.push(id);
                        layers.push(LayerRef::Tile(id));
                        continue;
                    }
                }
            }
            if w.len() >= 7 && w[1] == 3 && (0..=65536).contains(&w[4]) {
                let count = w[4] as usize;
                let quads = if count == 0 {
                    Some(Vec::new())
                } else if w[5] >= 0 {
                    file.block(w[5] as usize, count * 152).ok().and_then(|raw| {
                        (raw.len() == count * 152)
                            .then(|| raw.as_chunks::<152>().0.iter().map(decode_quad).collect())
                    })
                } else {
                    None
                };
                if let Some(quads) = quads {
                    let id = art.next_id;
                    art.next_id += 1;
                    let name = if w.len() >= 10 {
                        ints_to_str(&w[7..10])
                    } else {
                        String::new()
                    };
                    art.quad_layers.push(QuadLayer {
                        name,
                        quads,
                        image: w[6],
                        detail: w[2] & 1 != 0,
                        placement,
                    });
                    art.quad_ids.push(id);
                    layers.push(LayerRef::Quad(id));
                    continue;
                }
            }
            if w.len() >= 7
                && matches!(w[1], 9 | 10)
                && let Ok(raw_sources) = file.sound_sources(raw)
            {
                let id = art.next_id;
                art.next_id += 1;
                let name = if w.len() >= 10 {
                    ints_to_str(&w[7..10])
                } else {
                    String::new()
                };
                art.sound_layers.push(SoundLayer {
                    name,
                    sound_track: w[6],
                    detail: w[2] & 1 != 0,
                    sources: raw_sources.into_iter().map(decode_sound_source).collect(),
                    placement,
                });
                art.sound_ids.push(id);
                layers.push(LayerRef::Sound(id));
                continue;
            }
            layers.push(LayerRef::Raw(w));
        }
        art.groups.push(GroupSlot {
            meta,
            is_game,
            layers,
        });
    }

    if !art.groups.iter().any(|g| g.is_game) {
        art.groups.push(GroupSlot {
            meta: default_group_meta("Game"),
            is_game: true,
            layers: vec![LayerRef::Physics(PhysicsLayer::Game)],
        });
    }
    art
}

impl ArtState {
    fn encode_settings_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for line in &self.other_settings {
            out.extend_from_slice(line.as_bytes());
            out.push(0);
        }
        for (&zone, params) in &self.zone_tunings {
            for (param, &val) in params {
                let formatted = format_tune(val);
                let line = if zone == 0 {
                    format!("tune {param} {formatted}")
                } else {
                    format!("tune_zone {zone} {param} {formatted}")
                };
                out.extend_from_slice(line.as_bytes());
                out.push(0);
            }
        }
        out
    }

    fn insert_layer_ref(&mut self, placement: LayerPlacement, layer_ref: LayerRef) {
        let game_idx = self
            .groups
            .iter()
            .position(|g| g.is_game)
            .unwrap_or(self.groups.len());
        match placement {
            LayerPlacement::Background => {
                if game_idx > 0 {
                    self.groups[game_idx - 1].layers.push(layer_ref);
                } else {
                    self.groups.insert(
                        0,
                        GroupSlot {
                            meta: default_group_meta("Background"),
                            is_game: false,
                            layers: vec![layer_ref],
                        },
                    );
                }
            }
            LayerPlacement::Foreground => {
                if game_idx + 1 < self.groups.len() {
                    self.groups[game_idx + 1].layers.push(layer_ref);
                } else {
                    self.groups.push(GroupSlot {
                        meta: default_group_meta("Foreground"),
                        is_game: false,
                        layers: vec![layer_ref],
                    });
                }
            }
        }
    }

    fn remove_layer_ref(&mut self, predicate: impl Fn(&LayerRef) -> bool) {
        for group in &mut self.groups {
            group.layers.retain(|r| !predicate(r));
        }
        self.groups.retain(|g| g.is_game || !g.layers.is_empty());
    }
}

impl Document {
    fn rebuild_zone_settings(&mut self) {
        let bytes = self.art.encode_settings_bytes();
        let mut settings = ZoneSettings::default();
        if !bytes.is_empty() {
            settings.read(&bytes);
        }
        self.map.zone_settings = settings;
    }

    pub fn art_snapshot(&self) -> MapArtSnapshot {
        MapArtSnapshot {
            state: self.art.clone(),
            dirty: self.art_dirty,
        }
    }

    pub fn swap_art_snapshot(&mut self, mut snapshot: MapArtSnapshot) -> MapArtSnapshot {
        std::mem::swap(&mut self.art, &mut snapshot.state);
        std::mem::swap(&mut self.art_dirty, &mut snapshot.dirty);
        self.rebuild_zone_settings();
        snapshot
    }

    // --- Decorative tile layers ---

    pub fn tile_layers(&self) -> &[TileLayer] {
        &self.art.tile_layers
    }

    pub fn add_tile_layer(
        &mut self,
        name: &str,
        width: usize,
        height: usize,
        placement: LayerPlacement,
    ) -> Result<usize> {
        validate_name(name, 11)?;
        ensure!(
            (1..=2048).contains(&width) && (1..=2048).contains(&height),
            "tile layer size must be 1–2048 by 1–2048"
        );
        let count = width.checked_mul(height).context("tile count overflow")?;
        ensure!(count <= MAX_TILES, "tile layer too large");
        let id = self.art.next_id;
        self.art.next_id += 1;
        let idx = self.art.tile_layers.len();
        self.art.tile_layers.push(TileLayer {
            name: name.to_owned(),
            width,
            height,
            tiles: vec![[0, 0]; count],
            color: [255, 255, 255, 255],
            color_env: -1,
            color_env_offset: 0,
            image: -1,
            detail: false,
            placement,
        });
        self.art.tile_ids.push(id);
        self.art.insert_layer_ref(placement, LayerRef::Tile(id));
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn remove_tile_layer(&mut self, index: usize) -> Result<TileLayer> {
        ensure!(
            index < self.art.tile_layers.len(),
            "tile layer index out of range"
        );
        let id = self.art.tile_ids.remove(index);
        let removed = self.art.tile_layers.remove(index);
        self.art
            .remove_layer_ref(|r| matches!(r, LayerRef::Tile(x) if *x == id));
        self.art_dirty = true;
        Ok(removed)
    }

    pub fn tile_layer_tile(&self, layer: usize, x: usize, y: usize) -> Option<[u8; 2]> {
        let tl = self.art.tile_layers.get(layer)?;
        if x >= tl.width || y >= tl.height {
            return None;
        }
        tl.tiles.get(y * tl.width + x).copied()
    }

    pub fn set_tile_layer_tile(
        &mut self,
        layer: usize,
        x: usize,
        y: usize,
        tile: [u8; 2],
    ) -> Result<()> {
        let tl = self
            .art
            .tile_layers
            .get_mut(layer)
            .context("tile layer index out of range")?;
        ensure!(
            x < tl.width && y < tl.height,
            "tile coordinates out of range"
        );
        tl.tiles[y * tl.width + x] = tile;
        self.art_dirty = true;
        Ok(())
    }

    pub fn set_tile_layer_style(
        &mut self,
        layer: usize,
        color: [u8; 4],
        image: i32,
        color_env: i32,
        color_env_offset: i32,
        detail: bool,
    ) -> Result<()> {
        ensure!(
            image == -1 || (image >= 0 && (image as usize) < self.art.images.len()),
            "image index out of range"
        );
        validate_env_ref(&self.art.envelopes, color_env)?;
        let tl = self
            .art
            .tile_layers
            .get_mut(layer)
            .context("tile layer index out of range")?;
        tl.color = color;
        tl.image = image;
        tl.color_env = color_env;
        tl.color_env_offset = color_env_offset;
        tl.detail = detail;
        self.art_dirty = true;
        Ok(())
    }

    pub fn set_tile_layer_placement(
        &mut self,
        layer: usize,
        placement: LayerPlacement,
    ) -> Result<()> {
        ensure!(
            layer < self.art.tile_layers.len(),
            "tile layer index out of range"
        );
        if self.art.tile_layers[layer].placement == placement {
            return Ok(());
        }
        let id = self.art.tile_ids[layer];
        self.art.tile_layers[layer].placement = placement;
        self.art
            .remove_layer_ref(|r| matches!(r, LayerRef::Tile(x) if *x == id));
        self.art.insert_layer_ref(placement, LayerRef::Tile(id));
        self.art_dirty = true;
        Ok(())
    }

    // --- Quad layers ---

    pub fn quad_layers(&self) -> &[QuadLayer] {
        &self.art.quad_layers
    }

    pub fn add_quad_layer(
        &mut self,
        name: &str,
        image: i32,
        placement: LayerPlacement,
    ) -> Result<usize> {
        validate_name(name, 11)?;
        ensure!(
            image == -1 || (image >= 0 && (image as usize) < self.art.images.len()),
            "image index out of range"
        );
        let id = self.art.next_id;
        self.art.next_id += 1;
        let idx = self.art.quad_layers.len();
        self.art.quad_layers.push(QuadLayer {
            name: name.to_owned(),
            quads: Vec::new(),
            image,
            detail: false,
            placement,
        });
        self.art.quad_ids.push(id);
        self.art.insert_layer_ref(placement, LayerRef::Quad(id));
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn remove_quad_layer(&mut self, index: usize) -> Result<QuadLayer> {
        ensure!(
            index < self.art.quad_layers.len(),
            "quad layer index out of range"
        );
        let id = self.art.quad_ids.remove(index);
        let removed = self.art.quad_layers.remove(index);
        self.art
            .remove_layer_ref(|r| matches!(r, LayerRef::Quad(x) if *x == id));
        self.art_dirty = true;
        Ok(removed)
    }

    pub fn add_quad(&mut self, layer: usize, quad: Quad) -> Result<usize> {
        validate_env_ref(&self.art.envelopes, quad.pos_env)?;
        validate_env_ref(&self.art.envelopes, quad.color_env)?;
        let ql = self
            .art
            .quad_layers
            .get_mut(layer)
            .context("quad layer index out of range")?;
        ensure!(ql.quads.len() < 65536, "too many quads in layer");
        let idx = ql.quads.len();
        ql.quads.push(quad);
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn update_quad(&mut self, layer: usize, quad_index: usize, quad: Quad) -> Result<()> {
        validate_env_ref(&self.art.envelopes, quad.pos_env)?;
        validate_env_ref(&self.art.envelopes, quad.color_env)?;
        let ql = self
            .art
            .quad_layers
            .get_mut(layer)
            .context("quad layer index out of range")?;
        let slot = ql
            .quads
            .get_mut(quad_index)
            .context("quad index out of range")?;
        *slot = quad;
        self.art_dirty = true;
        Ok(())
    }

    pub fn remove_quad(&mut self, layer: usize, quad_index: usize) -> Result<Quad> {
        let ql = self
            .art
            .quad_layers
            .get_mut(layer)
            .context("quad layer index out of range")?;
        ensure!(quad_index < ql.quads.len(), "quad index out of range");
        let removed = ql.quads.remove(quad_index);
        self.art_dirty = true;
        Ok(removed)
    }

    pub fn set_quad_layer_style(&mut self, layer: usize, image: i32, detail: bool) -> Result<()> {
        ensure!(
            image == -1 || (image >= 0 && (image as usize) < self.art.images.len()),
            "image index out of range"
        );
        let ql = self
            .art
            .quad_layers
            .get_mut(layer)
            .context("quad layer index out of range")?;
        ql.image = image;
        ql.detail = detail;
        self.art_dirty = true;
        Ok(())
    }

    // --- Images ---

    pub fn images(&self) -> &[MapImage] {
        &self.art.images
    }

    pub fn add_external_image(&mut self, name: &str, width: u32, height: u32) -> Result<usize> {
        validate_resource_name(name)?;
        ensure!(self.art.images.len() < 128, "too many images");
        ensure!(width <= 8192 && height <= 8192, "invalid image dimensions");
        let idx = self.art.images.len();
        self.art.images.push(MapImage {
            name: name.to_owned(),
            width,
            height,
            data: ImageData::External,
        });
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn add_embedded_image(
        &mut self,
        name: &str,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> Result<usize> {
        validate_resource_name(name)?;
        ensure!(self.art.images.len() < 128, "too many images");
        ensure!(
            (1..=8192).contains(&width) && (1..=8192).contains(&height),
            "invalid image dimensions"
        );
        let expected = width as usize * height as usize * 4;
        ensure!(rgba.len() == expected, "invalid RGBA byte length");
        let idx = self.art.images.len();
        self.art.images.push(MapImage {
            name: name.to_owned(),
            width,
            height,
            data: ImageData::Embedded(rgba),
        });
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn remove_image(&mut self, index: usize) -> Result<MapImage> {
        ensure!(index < self.art.images.len(), "image index out of range");
        let removed = self.art.images.remove(index);
        let idx = index as i32;
        for tl in &mut self.art.tile_layers {
            adjust_ref(&mut tl.image, idx);
        }
        for ql in &mut self.art.quad_layers {
            adjust_ref(&mut ql.image, idx);
        }
        self.art_dirty = true;
        Ok(removed)
    }

    // --- Envelopes ---

    pub fn envelopes(&self) -> &[Envelope] {
        &self.art.envelopes
    }

    pub fn add_envelope(&mut self, name: &str, channels: i32, synced: bool) -> Result<usize> {
        validate_name(name, 31)?;
        ensure!((1..=4).contains(&channels), "envelope channels must be 1–4");
        ensure!(self.art.envelopes.len() < 4096, "too many envelopes");
        let idx = self.art.envelopes.len();
        self.art.envelopes.push(Envelope {
            name: name.to_owned(),
            channels,
            synced,
            points: Vec::new(),
        });
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn remove_envelope(&mut self, index: usize) -> Result<Envelope> {
        ensure!(
            index < self.art.envelopes.len(),
            "envelope index out of range"
        );
        let removed = self.art.envelopes.remove(index);
        let idx = index as i32;
        for tl in &mut self.art.tile_layers {
            adjust_ref(&mut tl.color_env, idx);
        }
        for ql in &mut self.art.quad_layers {
            for q in &mut ql.quads {
                adjust_ref(&mut q.pos_env, idx);
                adjust_ref(&mut q.color_env, idx);
            }
        }
        for sl in &mut self.art.sound_layers {
            for s in &mut sl.sources {
                adjust_ref(&mut s.pos_env, idx);
                adjust_ref(&mut s.vol_env, idx);
            }
        }
        self.art_dirty = true;
        Ok(removed)
    }

    pub fn add_env_point(&mut self, env: usize, point: EnvPoint) -> Result<usize> {
        ensure!(point.time >= 0, "envelope point time must be non-negative");
        ensure!((0..=5).contains(&point.curve), "curve type must be 0–5");
        let target = self
            .art
            .envelopes
            .get_mut(env)
            .context("envelope index out of range")?;
        let pos = target.points.partition_point(|p| p.time <= point.time);
        target.points.insert(pos, point);
        self.art_dirty = true;
        Ok(pos)
    }

    pub fn remove_env_point(&mut self, env: usize, point_index: usize) -> Result<EnvPoint> {
        let target = self
            .art
            .envelopes
            .get_mut(env)
            .context("envelope index out of range")?;
        ensure!(
            point_index < target.points.len(),
            "envelope point index out of range"
        );
        let removed = target.points.remove(point_index);
        self.art_dirty = true;
        Ok(removed)
    }

    // --- Sound tracks & sound layers ---

    pub fn sound_tracks(&self) -> &[MapSound] {
        &self.art.sound_tracks
    }

    pub fn add_external_sound(&mut self, name: &str) -> Result<usize> {
        validate_resource_name(name)?;
        ensure!(self.art.sound_tracks.len() < 64, "too many sound tracks");
        let idx = self.art.sound_tracks.len();
        self.art.sound_tracks.push(MapSound {
            name: name.to_owned(),
            data: SoundData::External,
        });
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn add_embedded_sound(&mut self, name: &str, opus: Vec<u8>) -> Result<usize> {
        validate_resource_name(name)?;
        ensure!(self.art.sound_tracks.len() < 64, "too many sound tracks");
        ensure!(
            !opus.is_empty() && opus.len() <= 8 * 1024 * 1024,
            "invalid embedded sound size"
        );
        let idx = self.art.sound_tracks.len();
        self.art.sound_tracks.push(MapSound {
            name: name.to_owned(),
            data: SoundData::Embedded(opus),
        });
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn remove_sound_track(&mut self, index: usize) -> Result<MapSound> {
        ensure!(
            index < self.art.sound_tracks.len(),
            "sound track index out of range"
        );
        let removed = self.art.sound_tracks.remove(index);
        let idx = index as i32;
        for sl in &mut self.art.sound_layers {
            adjust_ref(&mut sl.sound_track, idx);
        }
        self.art_dirty = true;
        Ok(removed)
    }

    pub fn sound_layers(&self) -> &[SoundLayer] {
        &self.art.sound_layers
    }

    pub fn add_sound_layer(
        &mut self,
        name: &str,
        sound_track: i32,
        placement: LayerPlacement,
    ) -> Result<usize> {
        validate_name(name, 11)?;
        ensure!(
            sound_track == -1
                || (sound_track >= 0 && (sound_track as usize) < self.art.sound_tracks.len()),
            "sound track index out of range"
        );
        let id = self.art.next_id;
        self.art.next_id += 1;
        let idx = self.art.sound_layers.len();
        self.art.sound_layers.push(SoundLayer {
            name: name.to_owned(),
            sound_track,
            detail: false,
            sources: Vec::new(),
            placement,
        });
        self.art.sound_ids.push(id);
        self.art.insert_layer_ref(placement, LayerRef::Sound(id));
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn remove_sound_layer(&mut self, index: usize) -> Result<SoundLayer> {
        ensure!(
            index < self.art.sound_layers.len(),
            "sound layer index out of range"
        );
        let id = self.art.sound_ids.remove(index);
        let removed = self.art.sound_layers.remove(index);
        self.art
            .remove_layer_ref(|r| matches!(r, LayerRef::Sound(x) if *x == id));
        self.art_dirty = true;
        Ok(removed)
    }

    fn validate_sound_source(&self, source: &SoundSource) -> Result<()> {
        validate_env_ref(&self.art.envelopes, source.pos_env)?;
        validate_env_ref(&self.art.envelopes, source.vol_env)?;
        match source.shape {
            SoundShape::Circle { radius } => ensure!(radius > 0, "sound radius must be positive"),
            SoundShape::Rectangle { width, height } => {
                ensure!(width > 0 && height > 0, "sound rectangle must be positive")
            }
        }
        Ok(())
    }

    pub fn add_sound_source(&mut self, layer: usize, source: SoundSource) -> Result<usize> {
        self.validate_sound_source(&source)?;
        let sl = self
            .art
            .sound_layers
            .get_mut(layer)
            .context("sound layer index out of range")?;
        ensure!(
            sl.sources.len() < MAX_SOUND_SOURCES,
            "too many sound sources"
        );
        let idx = sl.sources.len();
        sl.sources.push(source);
        self.art_dirty = true;
        Ok(idx)
    }

    pub fn update_sound_source(
        &mut self,
        layer: usize,
        source_index: usize,
        source: SoundSource,
    ) -> Result<()> {
        self.validate_sound_source(&source)?;
        let sl = self
            .art
            .sound_layers
            .get_mut(layer)
            .context("sound layer index out of range")?;
        let slot = sl
            .sources
            .get_mut(source_index)
            .context("sound source index out of range")?;
        *slot = source;
        self.art_dirty = true;
        Ok(())
    }

    pub fn remove_sound_source(
        &mut self,
        layer: usize,
        source_index: usize,
    ) -> Result<SoundSource> {
        let sl = self
            .art
            .sound_layers
            .get_mut(layer)
            .context("sound layer index out of range")?;
        ensure!(
            source_index < sl.sources.len(),
            "sound source index out of range"
        );
        let removed = sl.sources.remove(source_index);
        self.art_dirty = true;
        Ok(removed)
    }

    // --- Zone tuning parameters ---

    pub fn zone_tuning_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (&zone, params) in &self.art.zone_tunings {
            for (param, &val) in params {
                let formatted = format_tune(val);
                if zone == 0 {
                    lines.push(format!("tune {param} {formatted}"));
                } else {
                    lines.push(format!("tune_zone {zone} {param} {formatted}"));
                }
            }
        }
        lines
    }

    pub fn zone_tuning_value(&self, zone: u8, param: &str) -> Option<f32> {
        let canon = canonical_tune_param(param)?;
        self.art.zone_tunings.get(&zone)?.get(canon).copied()
    }

    pub fn set_zone_tuning(&mut self, zone: u8, param: &str, value: f32) -> Result<()> {
        let canon = canonical_tune_param(param).context("unknown tuning parameter")?;
        let quantized = quantize_tune(value)?;
        self.art
            .zone_tunings
            .entry(zone)
            .or_default()
            .insert(canon.to_owned(), quantized);
        self.rebuild_zone_settings();
        self.art_dirty = true;
        Ok(())
    }

    pub fn clear_zone_tuning(&mut self, zone: u8, param: Option<&str>) -> Result<()> {
        if let Some(key) = param {
            let canon = canonical_tune_param(key).context("unknown tuning parameter")?;
            if let Some(map) = self.art.zone_tunings.get_mut(&zone) {
                map.remove(canon);
                if map.is_empty() {
                    self.art.zone_tunings.remove(&zone);
                }
            }
        } else {
            self.art.zone_tunings.remove(&zone);
        }
        self.rebuild_zone_settings();
        self.art_dirty = true;
        Ok(())
    }

    // --- Lossless DATA v4 re-encoder ---

    pub(super) fn encode_with_art(&self) -> Result<Vec<u8>> {
        let old = Datafile::parse(&self.source)?;
        let old_block_count = old.offsets.len() / 4;
        let mut blocks: Vec<Vec<u8>> = Vec::new();
        let mut add_block = |data: Vec<u8>| -> i32 {
            let id = blocks.len() as i32;
            blocks.push(data);
            id
        };
        let mut items_by_kind: BTreeMap<usize, Vec<(usize, Vec<i32>)>> = BTreeMap::new();

        // kind 0: Version
        items_by_kind.entry(0).or_default().push((0, vec![1]));

        // kind 1: Map info (preserve author/version/credits/license blocks, write zone settings)
        let mut info = [1i32, -1, -1, -1, -1, -1];
        for entry in old.entries() {
            let (kind, id, raw) = entry?;
            if kind == 1 && id == 0 && raw.len() >= 20 {
                let w = i32_words(raw);
                for (slot, dest) in info.iter_mut().enumerate().skip(1).take(4) {
                    if w[slot] >= 0
                        && (w[slot] as usize) < old_block_count
                        && let Ok(bytes) = old.block(w[slot] as usize, 1024 * 1024)
                    {
                        *dest = add_block(bytes);
                    }
                }
                break;
            }
        }
        let settings_bytes = self.art.encode_settings_bytes();
        if !settings_bytes.is_empty() {
            info[5] = add_block(settings_bytes);
        }
        items_by_kind.entry(1).or_default().push((0, info.to_vec()));

        // kind 2: Images
        for (id, img) in self.art.images.iter().enumerate() {
            let mut name_bytes = img.name.as_bytes().to_vec();
            name_bytes.push(0);
            let name_block = add_block(name_bytes);
            let (external, data_block) = match &img.data {
                ImageData::External => (1, -1),
                ImageData::Embedded(rgba) => (0, add_block(rgba.clone())),
            };
            items_by_kind.entry(2).or_default().push((
                id,
                vec![
                    1,
                    img.width as i32,
                    img.height as i32,
                    external,
                    name_block,
                    data_block,
                ],
            ));
        }

        // kind 3: Envelopes & kind 6: Env points
        if !self.art.envelopes.is_empty() {
            let has_tangents = self
                .art
                .envelopes
                .iter()
                .any(|e| e.points.iter().any(|p| p.tangents.is_some()));
            let version = if has_tangents { 3 } else { 2 };
            let mut start_point = 0i32;
            let mut point_words: Vec<i32> = Vec::new();
            for (id, env) in self.art.envelopes.iter().enumerate() {
                let num_points = env.points.len() as i32;
                let name = str_to_ints::<8>(&env.name);
                let mut w = Vec::with_capacity(13);
                w.extend([version, env.channels, start_point, num_points]);
                w.extend(name);
                w.push(i32::from(env.synced));
                items_by_kind.entry(3).or_default().push((id, w));
                for p in &env.points {
                    point_words.extend([
                        p.time,
                        p.curve,
                        p.values[0],
                        p.values[1],
                        p.values[2],
                        p.values[3],
                    ]);
                    if has_tangents {
                        if let Some(t) = p.tangents {
                            point_words.extend(t.in_x);
                            point_words.extend(t.in_y);
                            point_words.extend(t.out_x);
                            point_words.extend(t.out_y);
                        } else {
                            point_words.extend([0; 16]);
                        }
                    }
                }
                start_point += num_points;
            }
            items_by_kind.entry(6).or_default().push((0, point_words));
        }

        // kind 4: Groups & kind 5: Layers
        let existing_physics: std::collections::BTreeSet<PhysicsLayer> = self
            .art
            .groups
            .iter()
            .flat_map(|g| g.layers.iter())
            .filter_map(|r| match r {
                LayerRef::Physics(pl) => Some(*pl),
                _ => None,
            })
            .collect();
        let new_physics: Vec<PhysicsLayer> = self
            .edited
            .iter()
            .copied()
            .filter(|&pl| {
                pl != PhysicsLayer::Game
                    && !existing_physics.contains(&pl)
                    && pl.read(&self.map).iter().any(|&b| b != 0)
            })
            .collect();

        let mut emitted_groups: Vec<(usize, Vec<i32>)> = Vec::new();
        let mut emitted_layers: Vec<(usize, Vec<i32>)> = Vec::new();
        let emit_physics =
            |pl: PhysicsLayer, add_block: &mut dyn FnMut(Vec<u8>) -> i32| -> Option<Vec<i32>> {
                if pl == PhysicsLayer::Game {
                    let mut raw = Vec::with_capacity(self.map.tiles.len() * 4);
                    for (&tile, &flags) in self.map.tiles.iter().zip(&self.map.flags) {
                        raw.extend([tile, flags, 0, 0]);
                    }
                    let data_block = add_block(raw);
                    let name = str_to_ints::<3>("Game");
                    Some(vec![
                        0,
                        2,
                        0,
                        3,
                        self.map.width as i32,
                        self.map.height as i32,
                        1,
                        255,
                        255,
                        255,
                        255,
                        -1,
                        0,
                        -1,
                        data_block,
                        name[0],
                        name[1],
                        name[2],
                        -1,
                        -1,
                        -1,
                        -1,
                        -1,
                    ])
                } else {
                    let raw = pl.read(&self.map);
                    if raw.is_empty() {
                        return None;
                    }
                    let blank_block = add_block(vec![0; 4 * self.map.tiles.len()]);
                    let phys_block = add_block(raw.to_vec());
                    let mut w = vec![
                        0,
                        2,
                        0,
                        3,
                        self.map.width as i32,
                        self.map.height as i32,
                        pl.flag() as i32,
                        255,
                        255,
                        255,
                        255,
                        -1,
                        0,
                        -1,
                        blank_block,
                        0x8080_8080_u32 as i32,
                        0x8080_8080_u32 as i32,
                        0x8080_8000_u32 as i32,
                        -1,
                        -1,
                        -1,
                        -1,
                        -1,
                    ];
                    w[pl.field(3)] = phys_block;
                    Some(w)
                }
            };

        for (group_id, group) in self.art.groups.iter().enumerate() {
            let start_layer = emitted_layers.len() as i32;
            for layer_ref in &group.layers {
                match layer_ref {
                    LayerRef::Physics(pl) => {
                        if let Some(words) = emit_physics(*pl, &mut add_block) {
                            let id = emitted_layers.len();
                            emitted_layers.push((id, words));
                        }
                        if *pl == PhysicsLayer::Game {
                            for &extra in &new_physics {
                                if let Some(words) = emit_physics(extra, &mut add_block) {
                                    let id = emitted_layers.len();
                                    emitted_layers.push((id, words));
                                }
                            }
                        }
                    }
                    LayerRef::Tile(tid) => {
                        if let Some(pos) = self.art.tile_ids.iter().position(|id| id == tid) {
                            let tl = &self.art.tile_layers[pos];
                            let mut raw = Vec::with_capacity(tl.tiles.len() * 4);
                            for &[idx, flags] in &tl.tiles {
                                raw.extend([idx, flags, 0, 0]);
                            }
                            let data_block = add_block(raw);
                            let name = str_to_ints::<3>(&tl.name);
                            let id = emitted_layers.len();
                            emitted_layers.push((
                                id,
                                vec![
                                    0,
                                    2,
                                    i32::from(tl.detail),
                                    3,
                                    tl.width as i32,
                                    tl.height as i32,
                                    0,
                                    i32::from(tl.color[0]),
                                    i32::from(tl.color[1]),
                                    i32::from(tl.color[2]),
                                    i32::from(tl.color[3]),
                                    tl.color_env,
                                    tl.color_env_offset,
                                    tl.image,
                                    data_block,
                                    name[0],
                                    name[1],
                                    name[2],
                                    -1,
                                    -1,
                                    -1,
                                    -1,
                                    -1,
                                ],
                            ));
                        }
                    }
                    LayerRef::Quad(qid) => {
                        if let Some(pos) = self.art.quad_ids.iter().position(|id| id == qid) {
                            let ql = &self.art.quad_layers[pos];
                            let data_block = if ql.quads.is_empty() {
                                -1
                            } else {
                                add_block(encode_quads(&ql.quads))
                            };
                            let name = str_to_ints::<3>(&ql.name);
                            let id = emitted_layers.len();
                            emitted_layers.push((
                                id,
                                vec![
                                    0,
                                    3,
                                    i32::from(ql.detail),
                                    2,
                                    ql.quads.len() as i32,
                                    data_block,
                                    ql.image,
                                    name[0],
                                    name[1],
                                    name[2],
                                ],
                            ));
                        }
                    }
                    LayerRef::Sound(sid) => {
                        if let Some(pos) = self.art.sound_ids.iter().position(|id| id == sid) {
                            let sl = &self.art.sound_layers[pos];
                            let data_block = if sl.sources.is_empty() {
                                -1
                            } else {
                                add_block(encode_sound_sources(&sl.sources))
                            };
                            let name = str_to_ints::<3>(&sl.name);
                            let id = emitted_layers.len();
                            emitted_layers.push((
                                id,
                                vec![
                                    0,
                                    10,
                                    i32::from(sl.detail),
                                    2,
                                    sl.sources.len() as i32,
                                    data_block,
                                    sl.sound_track,
                                    name[0],
                                    name[1],
                                    name[2],
                                ],
                            ));
                        }
                    }
                    LayerRef::Raw(words) => {
                        let id = emitted_layers.len();
                        emitted_layers.push((id, words.clone()));
                    }
                }
            }
            let mut meta = group.meta;
            meta[5] = start_layer;
            meta[6] = emitted_layers.len() as i32 - start_layer;
            emitted_groups.push((group_id, meta.to_vec()));
        }
        items_by_kind.insert(4, emitted_groups);
        items_by_kind.insert(5, emitted_layers);

        // kind 7: Sound tracks
        for (id, track) in self.art.sound_tracks.iter().enumerate() {
            let mut name_bytes = track.name.as_bytes().to_vec();
            name_bytes.push(0);
            let name_block = add_block(name_bytes);
            let (external, data_block, data_size) = match &track.data {
                SoundData::External => (1, -1, 0),
                SoundData::Embedded(opus) => (0, add_block(opus.clone()), opus.len() as i32),
            };
            items_by_kind
                .entry(7)
                .or_default()
                .push((id, vec![1, external, name_block, data_block, data_size]));
        }

        // Compress blocks and serialize DATA v4
        let mut compressed = Vec::with_capacity(blocks.len());
        let mut raw_sizes = Vec::with_capacity(blocks.len());
        let mut data_size = 0usize;
        for raw in &blocks {
            raw_sizes.push(raw.len() as i32);
            let c = compress(raw)?;
            data_size += c.len();
            compressed.push(c);
        }

        let num_item_types = items_by_kind.len();
        let num_items: usize = items_by_kind.values().map(Vec::len).sum();
        let num_blocks = compressed.len();
        ensure!(
            num_items <= 1_000_000 && num_blocks <= 1_000_000,
            "too many map entries"
        );

        let mut item_types = Vec::with_capacity(num_item_types * 3);
        let mut item_offsets = Vec::with_capacity(num_items);
        let mut objects = Vec::new();
        let mut item_start = 0i32;
        for (kind, entries) in &items_by_kind {
            item_types.extend([*kind as i32, item_start, entries.len() as i32]);
            item_start += entries.len() as i32;
            for (id, words) in entries {
                item_offsets.push(objects.len() as i32);
                let header = (((*kind as u32) << 16) | (*id as u32)).to_le_bytes();
                let byte_len = ((words.len() * 4) as u32).to_le_bytes();
                objects.extend_from_slice(&header);
                objects.extend_from_slice(&byte_len);
                objects.extend(words.iter().flat_map(|w| w.to_le_bytes()));
            }
        }

        let mut block_offsets = Vec::with_capacity(num_blocks);
        let mut off = 0i32;
        for c in &compressed {
            block_offsets.push(off);
            off += c.len() as i32;
        }

        let header_and_meta = 36
            + num_item_types * 12
            + num_items * 4
            + num_blocks * 4
            + num_blocks * 4
            + objects.len();
        let total_size = header_and_meta + data_size;
        ensure!(total_size <= MAX_FILE, "edited map too large");

        let header_words = [
            4i32,
            (total_size - 16) as i32,
            (header_and_meta - 16) as i32,
            num_item_types as i32,
            num_items as i32,
            num_blocks as i32,
            objects.len() as i32,
            data_size as i32,
        ];

        let mut out = Vec::with_capacity(total_size);
        out.extend_from_slice(b"DATA");
        out.extend(header_words.into_iter().flat_map(i32::to_le_bytes));
        out.extend(item_types.into_iter().flat_map(i32::to_le_bytes));
        out.extend(item_offsets.into_iter().flat_map(i32::to_le_bytes));
        out.extend(block_offsets.into_iter().flat_map(i32::to_le_bytes));
        out.extend(raw_sizes.into_iter().flat_map(i32::to_le_bytes));
        out.extend_from_slice(&objects);
        for c in compressed {
            out.extend_from_slice(&c);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn str_ints_roundtrip() {
        for s in ["Game", "Background", "A", "12345678901"] {
            assert_eq!(ints_to_str(&str_to_ints::<3>(s)), s);
        }
        assert_eq!(
            ints_to_str(&str_to_ints::<3>("123456789012345")),
            "12345678901"
        );
        assert_eq!(
            ints_to_str(&str_to_ints::<8>("Env Color Pulse")),
            "Env Color Pulse"
        );
    }

    #[test]
    fn resource_name_validation_rejects_unsafe_paths() {
        assert!(validate_resource_name("grass_main").is_ok());
        assert!(validate_resource_name("Wind 1").is_ok());
        for bad in [
            "", ".", "..", "../a", "a/b", "a\\b", "a:b", " leading", "a\0b",
        ] {
            assert!(validate_resource_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn snapshot_restores_art_and_zone_state() -> Result<()> {
        let mut doc = Document::new(24, 12)?;
        let before = doc.art_snapshot();
        doc.add_external_image("grass_main", 1024, 1024)?;
        doc.add_tile_layer("Decor", 24, 12, LayerPlacement::Background)?;
        doc.set_zone_tuning(2, "gravity", 0.25)?;
        assert_eq!(doc.images().len(), 1);
        assert_eq!(doc.tile_layers().len(), 1);
        assert_eq!(doc.zone_tuning_value(2, "gravity"), Some(0.25));

        let after = doc.swap_art_snapshot(before);
        assert!(doc.images().is_empty());
        assert!(doc.tile_layers().is_empty());
        assert!(doc.zone_tuning_lines().is_empty());

        let _ = doc.swap_art_snapshot(after);
        assert_eq!(doc.images().len(), 1);
        assert_eq!(doc.tile_layers().len(), 1);
        assert_eq!(doc.zone_tuning_value(2, "gravity"), Some(0.25));
        Ok(())
    }

    #[test]
    fn remove_image_and_envelope_adjusts_references() -> Result<()> {
        let mut doc = Document::new(24, 12)?;
        let i0 = doc.add_external_image("a", 512, 512)?;
        let i1 = doc.add_external_image("b", 512, 512)?;
        let e0 = doc.add_envelope("e0", 4, true)?;
        let e1 = doc.add_envelope("e1", 4, true)?;
        let tl = doc.add_tile_layer("bg", 24, 12, LayerPlacement::Background)?;
        doc.set_tile_layer_style(tl, [255; 4], i1 as i32, e1 as i32, 0, false)?;
        let ql = doc.add_quad_layer("q", i0 as i32, LayerPlacement::Foreground)?;
        let mut quad = Quad::rect(0., 0., 64., 64.);
        quad.pos_env = e0 as i32;
        quad.color_env = e1 as i32;
        doc.add_quad(ql, quad)?;

        doc.remove_image(0)?;
        assert_eq!(doc.tile_layers()[0].image, 0);
        assert_eq!(doc.quad_layers()[0].image, -1);

        doc.remove_envelope(0)?;
        assert_eq!(doc.tile_layers()[0].color_env, 0);
        assert_eq!(doc.quad_layers()[0].quads[0].pos_env, -1);
        assert_eq!(doc.quad_layers()[0].quads[0].color_env, 0);
        Ok(())
    }
}
