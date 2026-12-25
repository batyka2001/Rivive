use rivive::map::Map;
use std::{fs, path::Path};

#[test]
fn original_maps() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ddnet/data/maps");
    if !dir.is_dir() {
        return;
    }
    let mut count = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|s| s != "map") {
            continue;
        }
        let data = fs::read(&path).unwrap();
        let map = Map::read(&data).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(map.tiles.len(), map.width * map.height);
        assert!(Map::read(&data[..data.len() / 2]).is_err());
        count += 1;
    }
    assert!(count > 0);
    println!("Loaded {count} original maps");
}

#[test]
fn packed_v4_and_plain_v3() {
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;
    for version in [3u32, 4] {
        let tiles = if version == 3 {
            vec![1, 0, 0, 0, 1, 0, 0, 0, 3, 0, 0, 0]
        } else {
            vec![1, 0, 1, 0, 3, 0, 0, 0]
        };
        let block = if version == 4 {
            let mut deflater = ZlibEncoder::new(Vec::new(), Compression::default());
            deflater.write_all(&tiles).unwrap();
            deflater.finish().unwrap()
        } else {
            tiles.clone()
        };
        let mut layer = [0u32; 18];
        layer[1] = 2;
        layer[3] = version;
        layer[4] = 3;
        layer[5] = 1;
        layer[6] = 1;
        let mut file = b"DATA".to_vec();
        let size = 36 + 12 + 8 + if version == 4 { 4 } else { 0 } + 80 + block.len() as u32;
        let mut words = vec![
            version,
            size - 16,
            size - 16 - block.len() as u32,
            1,
            1,
            1,
            80,
            block.len() as u32,
            5,
            0,
            1,
            0,
            0,
        ];
        if version == 4 {
            words.push(tiles.len() as u32);
        }
        words.extend([5 << 16, 72]);
        words.extend(layer);
        file.extend(words.into_iter().flat_map(u32::to_le_bytes));
        file.extend(block);
        let map = Map::read(&file).unwrap();
        assert_eq!(map.tiles, [1, 1, 3]);
        for len in 0..file.len() {
            assert!(Map::read(&file[..len]).is_err());
        }
    }
}

#[test]
fn editor_roundtrip_preserves_auxiliary_layers() -> anyhow::Result<()> {
    use rivive::map::Document;
    let mut doc = Document::new(32, 12)?;
    assert_eq!(doc.map().tile(2, 8), 192);
    assert_eq!(doc.map().tile(5, 8), 33);
    assert_eq!(doc.map().tile(28, 8), 34);
    assert!(doc.set(384, [2, 0]).is_err());
    doc.set(0, [3, 8])?;
    assert_eq!(Document::open(doc.encode()?)?.cell(0), Some([3, 8]));
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ddnet/data/maps");
    if !dir.is_dir() {
        return Ok(());
    }
    let mut count = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|s| s != "map") {
            continue;
        }
        let mut doc = Document::open(fs::read(&path)?)?;
        let i = doc.map().tiles.len() / 2;
        doc.set(i, [9, 8])?;
        let encoded = doc.encode()?;
        let after = Document::open(encoded)?;
        assert_eq!(doc.map().tiles, after.map().tiles);
        assert_eq!(doc.map().flags, after.map().flags);
        assert_eq!(doc.map().front, after.map().front);
        assert_eq!(doc.map().switch, after.map().switch);
        assert_eq!(doc.map().tune, after.map().tune);
        assert_eq!(doc.map().tele, after.map().tele);
        assert_eq!(doc.map().speedup, after.map().speedup);
        count += 1;
    }
    println!("Edited {count} original maps in memory, auxiliary layers intact");
    Ok(())
}

#[test]
fn edit_all_ddrace_layers_on_new_and_original_maps() -> anyhow::Result<()> {
    use rivive::map::{Document, PhysicsLayer::*};
    let mut cases = vec![Document::new(32, 16)?];
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ddnet/data/maps");
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|s| s == "map") {
                cases.push(Document::open(fs::read(path)?)?);
            }
        }
    }
    let count = cases.len();
    for mut doc in cases {
        let at = doc.map().tiles.len() / 2;
        for (layer, cell) in [
            (Tele, [27, 12, 0, 0, 0, 0]),
            (Speedup, [29, 9, 21, 0, 14, 1]),
            (Front, [9, 8, 0, 0, 0, 0]),
            (Tune, [68, 17, 0, 0, 0, 0]),
            (Switch, [22, 15, 3, 7, 0, 0]),
        ] {
            doc.set_layer_cell(layer, at, cell)?;
            assert_eq!(doc.layer_cell(layer, at), Some(cell));
        }
        let bytes = doc.encode()?;
        let mut after = Document::open(bytes.clone())?;
        let m = after.map();
        assert_eq!(m.tiles, doc.map().tiles);
        assert_eq!(m.flags, doc.map().flags);
        assert_eq!(m.tele[at], [12, 27]);
        assert_eq!(m.tune[at], [17, 68]);
        assert_eq!(m.speedup[at], [9, 21, 29, 0, 14, 1]);
        assert_eq!(m.switch[at], [15, 22, 3, 7]);
        assert_eq!(m.front[at], [9, 8, 0, 0]);
        for layer in [Tele, Front, Tune, Speedup, Switch] {
            after.set_layer_cell(layer, at, [0; 6])?;
        }
        let clear = Document::open(after.encode()?)?;
        for layer in [Tele, Front, Tune, Speedup, Switch] {
            assert_eq!(clear.layer_cell(layer, at), Some([0; 6]));
        }
        assert_eq!(doc.encode()?, bytes);
    }
    println!("DDRace layer edits, save, reopen and erase on {count} maps");
    Ok(())
}

#[test]
fn art_resources_envelopes_sounds_and_zone_tuning_roundtrip() -> anyhow::Result<()> {
    use rivive::{
        EnvPoint, EnvTangents, ImageData, LayerPlacement, Quad, SoundData, SoundShape, SoundSource,
        map::{Datafile, Document, PhysicsLayer},
    };

    let mut doc = Document::new(32, 16)?;
    // Physics edit alongside art/sound/zone edits.
    doc.set_layer_cell(PhysicsLayer::Tune, 4 * 32 + 6, [68, 2, 0, 0, 0, 0])?;

    // Images: external + embedded 2x2 RGBA.
    let ext_img = doc.add_external_image("grass_main", 1024, 1024)?;
    let rgba = vec![
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128,
    ];
    let emb_img = doc.add_embedded_image("custom_tex", 2, 2, rgba.clone())?;

    // Envelope with keyframes inserted out-of-order + Bezier tangents.
    let env_idx = doc.add_envelope("ColorPulse", 4, true)?;
    let tangents = EnvTangents {
        in_x: [-100, -100, -100, -100],
        in_y: [0, 0, 0, 0],
        out_x: [100, 100, 100, 100],
        out_y: [256, 128, 64, 0],
    };
    doc.add_env_point(
        env_idx,
        EnvPoint {
            time: 1000,
            curve: 1,
            values: [512, 768, 1024, 1024],
            tangents: None,
        },
    )?;
    doc.add_env_point(
        env_idx,
        EnvPoint {
            time: 0,
            curve: 5,
            values: [1024, 1024, 1024, 1024],
            tangents: Some(tangents),
        },
    )?;

    // Decorative tile layer (background) + painted tiles + style.
    let tl = doc.add_tile_layer("BgTiles", 32, 16, LayerPlacement::Background)?;
    doc.set_tile_layer_tile(tl, 3, 4, [17, 1])?;
    doc.set_tile_layer_tile(tl, 10, 8, [42, 8])?;
    doc.set_tile_layer_style(
        tl,
        [200, 220, 240, 250],
        ext_img as i32,
        env_idx as i32,
        50,
        true,
    )?;

    // Quad layer (foreground) + quad referencing embedded image & envelope.
    let ql = doc.add_quad_layer("FgQuads", emb_img as i32, LayerPlacement::Foreground)?;
    let mut quad = Quad::rect(64., 96., 128., 64.);
    quad.colors[0] = [255, 128, 64, 255];
    quad.pos_env = env_idx as i32;
    quad.pos_env_offset = 25;
    quad.color_env = env_idx as i32;
    quad.color_env_offset = 75;
    doc.add_quad(ql, quad)?;

    // Sound tracks: external + embedded bytes.
    let ext_snd = doc.add_external_sound("Wind 1")?;
    let fake_opus = b"OggS-test-opus-payload".to_vec();
    let emb_snd = doc.add_embedded_sound("chime", fake_opus.clone())?;
    assert_eq!(ext_snd, 0);
    assert_eq!(emb_snd, 1);

    // Sound layer + circular and rectangular sound sources.
    let sl = doc.add_sound_layer("Ambience", emb_snd as i32, LayerPlacement::Background)?;
    let mut circle = SoundSource::circle_px(160., 224., 640);
    circle.delay = 3;
    circle.falloff = 128;
    circle.vol_env = env_idx as i32;
    circle.vol_env_offset = 10;
    let rect = SoundSource {
        x: 320 * 1024,
        y: 128 * 1024,
        repeat: false,
        pan: false,
        delay: 1,
        falloff: 64,
        pos_env: env_idx as i32,
        pos_env_offset: 20,
        vol_env: -1,
        vol_env_offset: 0,
        shape: SoundShape::rect_px(400., 200.),
    };
    doc.add_sound_source(sl, circle)?;
    doc.add_sound_source(sl, rect)?;

    // Zone tuning (zone 0 + zone 2).
    doc.set_zone_tuning(0, "gravity", 0.35)?;
    doc.set_zone_tuning(2, "gravity", -1.25)?;
    doc.set_zone_tuning(2, "hook_length", 600.)?;

    // Encode and reopen via Document::open, Map::read, Datafile::parse & sound_sources.
    let out = doc.encode()?;
    let reopened = Document::open(out.clone())?;
    let map = Map::read(&out)?;
    assert_eq!(map.tune[4 * 32 + 6], [2, 68]);

    assert_eq!(reopened.images().len(), 2);
    assert_eq!(reopened.images()[0].name, "grass_main");
    assert_eq!(reopened.images()[0].data, ImageData::External);
    assert_eq!(reopened.images()[1].name, "custom_tex");
    assert_eq!(reopened.images()[1].width, 2);
    assert_eq!(reopened.images()[1].height, 2);
    assert_eq!(reopened.images()[1].data, ImageData::Embedded(rgba));

    assert_eq!(reopened.envelopes().len(), 1);
    let env = &reopened.envelopes()[0];
    assert_eq!(env.name, "ColorPulse");
    assert_eq!(env.channels, 4);
    assert!(env.synced);
    assert_eq!(env.points.len(), 2);
    assert_eq!(env.points[0].time, 0);
    assert_eq!(env.points[0].curve, 5);
    assert_eq!(env.points[0].tangents, Some(tangents));
    assert_eq!(env.points[1].time, 1000);
    assert_eq!(env.points[1].values, [512, 768, 1024, 1024]);

    assert_eq!(reopened.tile_layers().len(), 1);
    let r_tl = &reopened.tile_layers()[0];
    assert_eq!(r_tl.name, "BgTiles");
    assert_eq!(r_tl.color, [200, 220, 240, 250]);
    assert_eq!(r_tl.image, 0);
    assert_eq!(r_tl.color_env, 0);
    assert_eq!(r_tl.color_env_offset, 50);
    assert!(r_tl.detail);
    assert_eq!(r_tl.placement, LayerPlacement::Background);
    assert_eq!(reopened.tile_layer_tile(0, 3, 4), Some([17, 1]));
    assert_eq!(reopened.tile_layer_tile(0, 10, 8), Some([42, 8]));

    assert_eq!(reopened.quad_layers().len(), 1);
    let r_ql = &reopened.quad_layers()[0];
    assert_eq!(r_ql.name, "FgQuads");
    assert_eq!(r_ql.image, 1);
    assert_eq!(r_ql.placement, LayerPlacement::Foreground);
    assert_eq!(r_ql.quads, vec![quad]);

    assert_eq!(reopened.sound_tracks().len(), 2);
    assert_eq!(reopened.sound_tracks()[0].name, "Wind 1");
    assert_eq!(reopened.sound_tracks()[0].data, SoundData::External);
    assert_eq!(reopened.sound_tracks()[1].name, "chime");
    assert_eq!(
        reopened.sound_tracks()[1].data,
        SoundData::Embedded(fake_opus)
    );

    assert_eq!(reopened.sound_layers().len(), 1);
    let r_sl = &reopened.sound_layers()[0];
    assert_eq!(r_sl.name, "Ambience");
    assert_eq!(r_sl.sound_track, 1);
    assert_eq!(r_sl.sources, vec![circle, rect]);

    assert_eq!(
        reopened.zone_tuning_lines(),
        vec![
            "tune gravity 0.35",
            "tune_zone 2 gravity -1.25",
            "tune_zone 2 hook_length 600",
        ]
    );

    // Verify Datafile::parse() + Datafile::sound_sources() directly.
    let df = Datafile::parse(&out)?;
    let sound_layer_raw = df
        .items()
        .find_map(|item| {
            let (kind, raw) = item.ok()?;
            let layer_type = i32::from_le_bytes(raw.get(4..8)?.try_into().ok()?);
            (kind == 5 && layer_type == 10).then_some(raw)
        })
        .expect("v10 sound layer present");
    let raw_sources = df.sound_sources(sound_layer_raw)?;
    assert_eq!(raw_sources.len(), 2);
    assert_eq!(
        raw_sources[0],
        [
            160 * 1024,
            224 * 1024,
            1,
            1,
            3,
            128,
            -1,
            0,
            0,
            10,
            1,
            640,
            0
        ]
    );
    assert_eq!(
        raw_sources[1],
        [
            320 * 1024,
            128 * 1024,
            0,
            0,
            1,
            64,
            0,
            20,
            -1,
            0,
            0,
            400 * 1024,
            200 * 1024
        ]
    );

    // Deterministic re-encode.
    assert_eq!(reopened.encode()?, out);

    // playtest() strips zone settings while preserving art, resources, envelopes, and sounds.
    let playtest_bytes = doc.playtest()?;
    let playtest_doc = Document::open(playtest_bytes)?;
    assert!(playtest_doc.zone_tuning_lines().is_empty());
    assert_eq!(playtest_doc.images().len(), 2);
    assert_eq!(playtest_doc.envelopes().len(), 1);
    assert_eq!(playtest_doc.tile_layers().len(), 1);
    assert_eq!(playtest_doc.quad_layers().len(), 1);
    assert_eq!(playtest_doc.sound_tracks().len(), 2);
    assert_eq!(playtest_doc.sound_layers().len(), 1);
    Ok(())
}
