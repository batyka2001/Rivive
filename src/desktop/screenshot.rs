use super::*;
use anyhow::ensure;
use std::{fs, path::PathBuf, thread::JoinHandle};

#[derive(Default)]
pub(super) struct Screenshot {
    requested: Option<(PathBuf, Option<u32>)>,
    job: Option<JoinHandle<Result<PathBuf>>>,
}
impl Screenshot {
    pub fn busy(&self) -> bool {
        self.requested.is_some() || self.job.is_some()
    }
    pub fn automatic(&mut self, path: PathBuf, limit: u32) -> Result<()> {
        ensure!(!self.busy(), "screenshot busy");
        self.requested = Some((path, Some(limit)));
        Ok(())
    }
    pub fn request(&mut self, name: &str) -> Result<()> {
        ensure!(
            self.requested.is_none() && self.job.is_none(),
            "screenshot already in progress"
        );
        let dir = demos::directory()?.with_file_name("screenshots");
        let stamp = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
        let name = if name.is_empty() {
            stamp.format("%Y-%m-%d_%H-%M-%S_%3f").to_string()
        } else {
            name.strip_suffix(".png").unwrap_or(name).to_string()
        };
        ensure!(
            !name.trim().is_empty()
                && name.len() <= 128
                && !name.contains(['/', '\\'])
                && !name.chars().any(char::is_control),
            "invalid screenshot name"
        );
        let path = dir.join(format!("{name}.png"));
        ensure!(!path.try_exists()?, "screenshot already exists");
        self.requested = Some((path, None));
        Ok(())
    }
    pub fn tick(&mut self, canvas: &mut Canvas) -> Result<Option<PathBuf>> {
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self
                .job
                .take()
                .unwrap()
                .join()
                .map_err(|_| anyhow::anyhow!("PNG writer stopped"))??;
            return Ok(Some(result));
        }
        if let Some((path, retention)) = self.requested.take() {
            let (w, h) = (canvas.size.x as u32, canvas.size.y as u32);
            let capture = vulkan::Capture::new(&canvas.gpu, w, h)?;
            let mut data = Vec::with_capacity(w as usize * h as usize * 4);
            capture.render(&mut canvas.gpu, canvas.frame.get_mut(), &mut data)?;
            self.job = Some(
                std::thread::Builder::new()
                    .name("screenshot".into())
                    .spawn(move || {
                        use image::{ImageEncoder, codecs::png::PngEncoder};
                        use std::io::Write;
                        let mut bytes = Vec::new();
                        for px in data.as_chunks_mut::<4>().0 {
                            px[3] = 255;
                        }
                        PngEncoder::new(&mut bytes).write_image(
                            &data,
                            w,
                            h,
                            image::ColorType::Rgba8,
                        )?;
                        fs::create_dir_all(path.parent().context("missing screenshot directory")?)?;
                        fs::File::create_new(&path)?.write_all(&bytes)?;
                        if let Some(limit) = retention {
                            reports::rotate(&path, limit)?;
                        }
                        Ok(path)
                    })?,
            );
        }
        Ok(None)
    }
}
impl Drop for Screenshot {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            let _ = job.join();
        }
    }
}
