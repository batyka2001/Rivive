//! Community logos have a directory-provided digest. Only use the official
//! icon endpoint. Neither the URL nor the on-disk filename comes from a server.
use super::super::{Canvas, Rect, Texture, Vec2, WHITE, vec2};
use super::*;
use image::{ImageDecoder, codecs::png::PngDecoder};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 512 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spec {
    id: String,
    url: String,
    digest: String,
}
impl Spec {
    pub fn parse(id: &str, icon: &Value) -> Option<Self> {
        let digest = icon["sha256"].as_str()?;
        if id.is_empty()
            || id.len() > 31
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            || digest.len() != 64
            || !digest.bytes().all(|c| c.is_ascii_hexdigit())
        {
            return None;
        }
        let url = format!("https://info.ddnet.org/icons/{id}.png");
        if icon["url"] != url {
            return None;
        }
        Some(Self {
            id: id.into(),
            url,
            digest: digest.to_ascii_lowercase(),
        })
    }
    fn decode(&self, bytes: &[u8]) -> Result<Image> {
        ensure!(
            bytes.len() as u64 <= MAX_BYTES
                && format!("{:x}", Sha256::digest(bytes)) == self.digest,
            "bad community icon"
        );
        let decoder = PngDecoder::new(Cursor::new(bytes))?;
        let (w, h) = decoder.dimensions();
        ensure!(
            (1..=512).contains(&w)
                && (1..=256).contains(&h)
                && decoder.color_type() == image::ColorType::Rgba8,
            "unsupported community image"
        );
        let mut rgba = vec![0; (w * h * 4) as usize];
        decoder.read_image(&mut rgba)?;
        let mut grey = rgba.clone();
        for px in grey.as_chunks_mut::<4>().0 {
            let mean = ((u16::from(px[0]) + u16::from(px[1]) + u16::from(px[2])) / 3) as u8;
            px[..3].fill(mean);
        }
        Ok(Image {
            w,
            h,
            rgba,
            grey,
            id: self.id.clone(),
        })
    }
    fn load(&self, agent: &ureq::Agent, cache: Option<&Path>) -> Result<Image> {
        let path = cache.map(|dir| dir.join(format!("{}.png", self.digest)));
        if let Some(file) = &path
            && let Ok(f) = fs::File::open(file)
            && f.metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES)
        {
            let mut bytes = Vec::new();
            if f.take(MAX_BYTES + 1).read_to_end(&mut bytes).is_ok()
                && let Ok(ok) = self.decode(&bytes)
            {
                return Ok(ok);
            }
        }
        let mut bytes = Vec::new();
        agent
            .get(&self.url)
            .call()?
            .into_reader()
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)?;
        let icon = self.decode(&bytes)?;
        if let Some(path) = path {
            let _ = rivive::store_cache_file(&path, &bytes);
        }
        Ok(icon)
    }
}
struct Image {
    id: String,
    w: u32,
    h: u32,
    rgba: Vec<u8>,
    grey: Vec<u8>,
}
#[derive(Default)]
pub struct Icons {
    textures: BTreeMap<String, [Texture; 2]>,
    specs: Vec<Spec>,
    pending: Option<Receiver<Image>>,
}
impl Icons {
    pub(super) fn start(&mut self, specs: &[Spec], cache: Option<PathBuf>) {
        if self.specs == specs && (self.pending.is_some() || self.textures.len() == specs.len()) {
            return;
        }
        self.specs = specs.to_vec();
        self.textures.clear();
        let (tx, rx) = mpsc::sync_channel(4);
        self.pending = Some(rx);
        for index in 0..3 {
            let tasks: Vec<_> = specs.iter().skip(index).step_by(3).cloned().collect();
            if tasks.is_empty() {
                break;
            }
            let out = tx.clone();
            let path = cache.clone();
            std::thread::spawn(move || {
                let agent = ureq::AgentBuilder::new()
                    .redirects(0)
                    .timeout(Duration::from_secs(6))
                    .build();
                for task in tasks {
                    if let Ok(icon) = task.load(&agent, path.as_deref())
                        && out.send(icon).is_err()
                    {
                        break;
                    }
                }
            });
        }
    }
    pub fn upload(&mut self, c: &Canvas) {
        let Some(rx) = &self.pending else { return };
        match rx.try_recv() {
            Ok(icon) => {
                let sheets = [&icon.rgba, &icon.grey]
                    .map(|bytes| c.gpu.texture(icon.w, icon.h, Some(bytes), false));
                self.textures.insert(icon.id, sheets);
            }
            Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
    pub fn draw(&self, c: &Canvas, id: &str, pos: Vec2, enabled: bool, width: f32) -> bool {
        let Some(pair) = self.textures.get(id) else {
            return false;
        };
        let t = &pair[usize::from(!enabled)];
        let scale = (width / t.size.x).min(0.5 * width / t.size.y);
        c.sprite(
            t,
            Rect::new(0., 0., t.size.x, t.size.y),
            pos,
            vec2(t.size.x * scale, t.size.y * scale),
            0.,
            false,
            WHITE,
        );
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageEncoder;
    #[test]
    fn digest_origin_dimensions_and_alpha() -> Result<()> {
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png).write_image(
            &[120, 60, 30, 164],
            1,
            1,
            image::ColorType::Rgba8,
        )?;
        let mut meta = serde_json::json!({"sha256":format!("{:x}",Sha256::digest(&png)),"url":"https://info.ddnet.org/icons/ddnet.png"});
        let icon = Spec::parse("ddnet", &meta).unwrap();
        assert_eq!(icon.decode(&png)?.grey, [70, 70, 70, 164]);
        png[0] ^= 1;
        assert!(icon.decode(&png).is_err());
        assert!(Spec::parse("../ddnet", &meta).is_none());
        meta["url"] = "https://example.org/a.png".into();
        assert!(Spec::parse("ddnet", &meta).is_none());
        Ok(())
    }
}
