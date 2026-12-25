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
