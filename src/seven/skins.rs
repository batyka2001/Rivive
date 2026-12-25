//! Conversion of the standard skins from DDNet game/server/teeinfo.cpp.
use super::{Message, Reader, Result, pack_text};

struct Skin {
    name: &'static str,
    parts: [&'static str; 6],
    custom: [bool; 6],
    colors: [i32; 6],
}

#[rustfmt::skip]
const SKINS: &[Skin] = &[
    Skin { name: "default", parts: ["standard", "", "", "standard", "standard", "standard"], custom: [true, false, false, true, true, false], colors: [1798004, 0, 0, 1799582, 1869630, 0] },
    Skin { name: "bluekitty", parts: ["kitty", "whisker", "", "standard", "standard", "negative"], custom: [true, true, false, true, true, true], colors: [8681144, -8229413, 0, 7885547, 8868585, 9043712] },
    Skin { name: "bluestripe", parts: ["standard", "stripes", "", "standard", "standard", "standard"], custom: [true, false, false, true, true, false], colors: [10187898, 0, 0, 750848, 1944919, 0] },
    Skin { name: "brownbear", parts: ["bear", "bear", "hair", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [1082745, -15634776, 0, 1082745, 1147174, 0] },
    Skin { name: "cammo", parts: ["standard", "cammo2", "", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [5334342, -11771603, 0, 750848, 1944919, 0] },
    Skin { name: "cammostripes", parts: ["standard", "cammostripes", "", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [5334342, -14840320, 0, 750848, 1944919, 0] },
    Skin { name: "coala", parts: ["koala", "twinbelly", "", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [184, -15397662, 0, 184, 9765959, 0] },
    Skin { name: "limekitty", parts: ["kitty", "whisker", "", "standard", "standard", "negative"], custom: [true, true, false, true, true, true], colors: [4612803, -12229920, 0, 3827951, 3827951, 8256000] },
    Skin { name: "pinky", parts: ["standard", "whisker", "", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [15911355, -801066, 0, 15043034, 15043034, 0] },
    Skin { name: "redbopp", parts: ["standard", "donny", "unibop", "standard", "standard", "standard"], custom: [true, true, true, true, true, false], colors: [16177260, -16590390, 16177260, 16177260, 7624169, 0] },
    Skin { name: "redstripe", parts: ["standard", "stripe", "", "standard", "standard", "standard"], custom: [true, false, false, true, true, false], colors: [16307835, 0, 0, 184, 9765959, 0] },
    Skin { name: "saddo", parts: ["standard", "saddo", "", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [7171455, -9685436, 0, 3640746, 5792119, 0] },
    Skin { name: "toptri", parts: ["standard", "toptri", "", "standard", "standard", "standard"], custom: [true, false, false, true, true, false], colors: [6119331, 0, 0, 3640746, 5792119, 0] },
    Skin { name: "twinbop", parts: ["standard", "duodonny", "twinbopp", "standard", "standard", "standard"], custom: [true, true, true, true, true, false], colors: [15310519, -1600806, 15310519, 15310519, 37600, 0] },
    Skin { name: "twintri", parts: ["standard", "twintri", "", "standard", "standard", "standard"], custom: [true, true, false, true, true, false], colors: [3447932, -14098717, 0, 185, 9634888, 0] },
    Skin { name: "warpaint", parts: ["standard", "warpaint", "", "standard", "standard", "standard"], custom: [true, false, false, true, true, false], colors: [1944919, 0, 0, 750337, 1944919, 0] },
    Skin { name: "greensward", parts: ["greensward", "duodonny", "", "standard", "standard", "standard"], custom: [true, true, false, false, false, false], colors: [5635840, -11141356, 65408, 65408, 65408, 65408] },
];

const SIX: f32 = 0.5;
const SEVEN: f32 = 61. / 255.;

fn convert(color: i32, from: f32, to: f32) -> i32 {
    let light = from + (color & 255) as f32 / 255. * (1. - from);
    color & 0xffff00 | (((light - to) / (1. - to)).clamp(0., 1.) * 255.).round() as i32
}

use crate::TeeColors;
use anyhow::{Context, ensure};
use serde_json::{Value, json};
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/skins7.rs"));

/// Native six-part Teeworlds appearance, in protocol order. Markings carry
/// an alpha byte, so their packed value can be negative on the wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skin7 {
    pub parts: [String; 6],
    pub custom: [bool; 6],
    pub colors: [i32; 6],
}
impl Skin7 {
    pub const NAMES: [&'static str; 6] = ["body", "marking", "decoration", "hands", "feet", "eyes"];
    pub const TEXTURES: [&'static [&'static str]; 6] = PARTS;
    pub const DEFAULTS: [&'static str; 6] =
        ["standard", "", "", "standard", "standard", "standard"];

    pub fn from_legacy(name: &str, colors: TeeColors) -> Self {
        let skin = SKINS.iter().find(|s| s.name == name).unwrap_or(&SKINS[0]);
        let mut out = Self {
            parts: skin.parts.map(str::to_owned),
            custom: skin.custom,
            colors: skin.colors,
        };
        if let Some([body, feet]) = colors.packed() {
            out.custom[..5].fill(true);
            let body = convert(body, SIX, SEVEN);
            out.colors[..5].copy_from_slice(&[
                body,
                0x22ffffff,
                body,
                body,
                convert(feet, SIX, SEVEN),
            ]);
        }
        out
    }
    pub fn presets() -> &'static [(&'static str, Self)] {
        static PRESET_DATA: OnceLock<Vec<(&str, Skin7)>> = OnceLock::new();
        PRESET_DATA.get_or_init(|| {
            PRESETS
                .iter()
                .map(|&(name, source)| {
                    let json = serde_json::from_str(source).expect("bundled skin JSON");
                    let mut skin = Self::from_json(&json).expect("bundled skin parts");
                    for (index, part) in skin.parts.iter_mut().enumerate() {
                        if !PARTS[index].contains(&part.as_str()) {
                            *part = Self::DEFAULTS[index].to_owned();
                        }
                    }
                    (name, skin)
                })
                .collect()
        })
    }
    pub fn preset(name: &str) -> Option<&'static Self> {
        Self::presets()
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, s)| s)
    }
    pub fn preset_name(&self) -> Option<&'static str> {
        Self::presets()
            .iter()
            .find(|(_, s)| {
                s.parts == self.parts
                    && s.custom == self.custom
                    && (0..6).all(|i| !s.custom[i] || s.colors[i] == self.colors[i])
            })
            .map(|&(n, _)| n)
    }
    pub fn validate(&self) -> Result<()> {
        for p in &self.parts {
            ensure!(
                p.len() <= 96 && p.chars().count() <= 24 && !p.chars().any(char::is_control),
                "invalid 0.7 part name"
            );
        }
        Ok(())
    }
    pub fn valid_part_name(name: &str) -> bool {
        name.len() <= 96
            && name.chars().count() <= 24
            && !name.starts_with('.')
            && name.trim() == name
            && !name.contains(['/', '\\'])
            && !name.chars().any(char::is_control)
    }
    pub fn from_json(v: &Value) -> Result<Self> {
        let obj = v["skin"].as_object().context("missing 0.7 skin object")?;
        let mut skin = Self {
            parts: Self::DEFAULTS.map(str::to_owned),
            custom: [false; 6],
            colors: [0xff80; 6],
        };
        skin.colors[1] |= 0xff000000u32 as i32;
        for (i, name) in Self::NAMES.iter().enumerate() {
            let Some(part) = obj.get(*name) else { continue };
            ensure!(part.is_object(), "invalid 0.7 part");
            let key = part["filename"]
                .as_str()
                .context("missing 0.7 part filename")?;
            // Keep valid external names when the part is temporarily absent.
            // Renderer resolution falls back without changing the stored profile.
            ensure!(Self::valid_part_name(key), "invalid local skin part");
            if !key.is_empty() || matches!(i, 1 | 2) {
                skin.parts[i] = key.to_owned();
            }
            skin.custom[i] = part["custom_colors"] == true || part["custom_colors"] == "true";
            for (component, shift) in [("hue", 16), ("sat", 8), ("lgt", 0), ("alp", 24)] {
                if shift == 24 && i != 1 {
                    continue;
                }
                if let Some(value) = part.get(component) {
                    let v = value
                        .as_u64()
                        .filter(|&v| v <= 255)
                        .context("color component out of range")?;
                    skin.colors[i] = (skin.colors[i] & !(255 << shift)) | ((v as i32) << shift);
                }
            }
        }
        skin.validate()?;
        Ok(skin)
    }
    pub fn json(&self) -> Value {
        let mut obj = json!({"skin":{}});
        for (i, key) in Self::NAMES.iter().enumerate() {
            let col = self.colors[i];
            let mut part = json!({"filename":self.parts[i],"custom_colors":self.custom[i],
                "hue":(col>>16)&255,"sat":(col>>8)&255,"lgt":col&255});
            if i == 1 {
                part["alp"] = json!((col >> 24) & 255);
            }
            obj["skin"][key] = part;
        }
        obj
    }
    pub(crate) fn write(&self, mut m: Message) -> Message {
        for p in &self.parts {
            m = m.string(p);
        }
        for c in self.custom {
            m = m.int(c.into());
        }
        for col in self.colors {
            m = m.int(col);
        }
        m
    }
    pub(super) fn read(r: &mut Reader<'_>) -> Result<Self> {
        let mut parts = std::array::from_fn(|_| String::new());
        let mut custom = [false; 6];
        let mut colors = [0; 6];
        for p in &mut parts {
            *p = r.string()?.to_owned();
        }
        for c in &mut custom {
            *c = r.int()? != 0;
        }
        for c in &mut colors {
            *c = r.int()?;
        }
        let skin = Self {
            parts,
            custom,
            colors,
        };
        skin.validate()?;
        Ok(skin)
    }
    pub(super) fn words(&self) -> Vec<i32> {
        let mut data = self.write(Message::default()).0;
        data.resize(data.len().next_multiple_of(4), 0);
        data.as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(i32::from_le_bytes)
            .collect()
    }
    pub(crate) fn from_words(words: &[i32]) -> Option<Self> {
        if words.len() > 161 {
            return None;
        }
        let data = words
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>();
        let mut r = Reader(&data);
        let skin = Self::read(&mut r).ok()?;
        (r.0.len() < 4 && r.0.iter().all(|&b| b == 0)).then_some(skin)
    }
    pub(super) fn legacy_fields(&self, words: &mut Vec<i32>) {
        let custom = self.custom;
        let colors = self.colors;
        let parts = self.parts.each_ref().map(String::as_str);
        let exact = SKINS.iter().find(|s| {
            s.parts == parts
                && s.custom == custom
                && (0..6).all(|i| !custom[i] || colors[i] == s.colors[i])
        });
        // Preserve table order on ties, like CTeeInfo::FromSixup.
        let skin = exact.unwrap_or_else(|| {
            SKINS
                .iter()
                .min_by_key(|s| (0..3).filter(|&i| s.parts[i] != parts[i]).count())
                .unwrap()
        });
        words.truncate(8);
        pack_text(skin.name, 6, words);
        let color = |i: usize| convert(if custom[i] { colors[i] } else { 255 }, SEVEN, SIX);
        words.extend(if exact.is_some() {
            [0; 3]
        } else {
            [1, color(0), color(4)]
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_parts_roundtrip() -> Result<()> {
        assert_eq!(Skin7::presets().len(), 41);
        for (name, skin) in Skin7::presets() {
            assert_eq!(Skin7::from_json(&skin.json())?, *skin);
            assert_eq!(Skin7::from_words(&skin.words()).as_ref(), Some(skin));
            for (i, part) in skin.parts.iter().enumerate() {
                assert!(
                    part.is_empty() || PARTS[i].contains(&part.as_str()),
                    "{name} {part}"
                );
            }
        }
        Ok(())
    }
    #[test]
    fn external_parts_survive_profile_and_recording() -> Result<()> {
        let mut skin = Skin7::preset("fox").unwrap().clone();
        skin.parts[0] = "Лиса".into();
        skin.parts[5] = "winter_eyes".into();
        assert_eq!(Skin7::from_json(&skin.json())?, skin);
        assert_eq!(Skin7::from_words(&skin.words()).as_ref(), Some(&skin));
        for name in [
            "..",
            "../outside",
            "folder/skin",
            "a\\b",
            " padded",
            "1234567890123456789012345",
        ] {
            skin.parts[0] = name.into();
            assert!(Skin7::from_json(&skin.json()).is_err());
        }
        Ok(())
    }
    #[test]
    fn standard_and_custom_skins() -> Result<()> {
        let reference = include_str!("../../tests/fixtures/ddnet_skins_81a2cb137.txt");
        let mut words = vec![0; 8];
        assert_eq!(reference.lines().count(), 2 * SKINS.len() + 256);
        for row in reference.lines() {
            let data = row.split('|').collect::<Vec<_>>();
            if data.len() == 3 {
                let light = data[0].parse()?;
                assert_eq!(convert(light, SIX, SEVEN), data[1].parse::<i32>()?, "{row}");
                assert_eq!(convert(light, SEVEN, SIX), data[2].parse::<i32>()?, "{row}");
                continue;
            }
            assert_eq!(data.len(), 24);
            let encoded = Skin7::from_legacy(
                data[0],
                TeeColors {
                    enabled: data[1] == "1",
                    body: 0x123456,
                    feet: 0x654321,
                },
            )
            .write(Message::default());
            let mut r = Reader(&encoded.0);
            for &part in &data[2..8] {
                assert_eq!(r.string()?, part, "{row}");
            }
            for &value in &data[8..20] {
                assert_eq!(r.int()?, value.parse::<i32>()?, "{row}");
            }
            assert!(r.0.is_empty());
            Skin7::read(&mut Reader(&encoded.0))?.legacy_fields(&mut words);
            assert_eq!(
                crate::snapshot::Snapshot::text(&words[8..14]),
                data[20],
                "{row}"
            );
            for (actual, value) in words[14..].iter().zip(&data[21..]) {
                assert_eq!(*actual, value.parse::<i32>()?, "{row}");
            }
        }
        Ok(())
    }
}
