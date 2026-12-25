//! Only a local setting chooses the origin. A name from the network is a
//! single escaped path segment, never a URL or a filesystem path.
use super::*;
use anyhow::bail;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, io::Read, path::PathBuf, sync::mpsc, thread};
use url::Url;

const VANILLA: &[&str] = &[
    "bluekitty",
    "bluestripe",
    "brownbear",
    "cammo",
    "cammostripes",
    "coala",
    "default",
    "limekitty",
    "pinky",
    "redbopp",
    "redstripe",
    "saddo",
    "toptri",
    "twinbop",
    "twintri",
    "warpaint",
    "x_ninja",
    "x_spec",
];
const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_CACHE: u64 = 128 * 1024 * 1024;
const MAX_JOBS: usize = 2;
const RESCAN: Duration = Duration::from_millis(250);
const RETRY: Duration = Duration::from_secs(90);

pub(in crate::desktop) fn valid(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() < 24
        && !matches!(name, "." | "..")
        && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !name.chars().any(char::is_control)
}
fn base(raw: &str) -> Result<Url> {
    ensure!(
        raw.len() < 100 && !raw.chars().any(char::is_whitespace),
        "invalid skin URL"
    );
    let mut url = Url::parse(raw)?;
    ensure!(
        url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
            && url.has_host()
            && (url.scheme() == "https"
                || url.scheme() == "http"
                    && matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))),
        "expected an HTTPS directory or loopback URL"
    );
    if !url.path().ends_with('/') {
        url.path_segments_mut()
            .map_err(|_| anyhow::anyhow!("invalid skin URL"))?
            .push("");
    }
    ensure!(url.as_str().len() < 100, "skin URL too long");
    Ok(url)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::desktop) struct Settings {
    pub enabled: bool,
    pub community: bool,
    pub vanilla: bool,
    pub prefix: String,
    pub max_loaded: usize,
    official: Url,
    custom: Url,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            community: false,
            vanilla: false,
            prefix: String::new(),
            max_loaded: if cfg!(target_pointer_width = "32") {
                256
            } else {
                512
            },
            official: base("https://skins.ddnet.org/skin/").unwrap(),
            custom: base("https://skins.ddnet.org/skin/community/").unwrap(),
        }
    }
}
impl Settings {
    pub fn allows(&self, name: &str) -> bool {
        !self.vanilla || VANILLA.contains(&name)
    }
    pub fn prefixed(&self, name: &str) -> Option<String> {
        if self.vanilla
            || self.prefix.is_empty()
            || self.prefix.len() + name.len() + 1 >= 24
            || !valid(name)
        {
            return None;
        }
        Some(format!("{}_{name}", self.prefix))
    }
    pub fn command(&mut self, cmd: &str, arg: &str) -> Result<String> {
        let value = match cmd {
            "cl_skin_prefix" => {
                if !arg.is_empty() {
                    let prefix = binds::unquote(arg);
                    ensure!(
                        prefix.is_empty() || prefix.len() < 12 && valid(prefix),
                        "invalid skin prefix"
                    );
                    self.prefix = prefix.to_owned();
                }
                self.prefix.clone()
            }
            "cl_skins_loaded_max" => {
                if !arg.is_empty() {
                    let limit = arg.parse()?;
                    ensure!(
                        (256..=8192).contains(&limit),
                        "cl_skins_loaded_max 256–8192"
                    );
                    self.max_loaded = limit;
                }
                self.max_loaded.to_string()
            }
            "cl_download_skins" | "cl_download_community_skins" | "cl_vanilla_skins_only" => {
                let field = match cmd {
                    "cl_download_skins" => &mut self.enabled,
                    "cl_download_community_skins" => &mut self.community,
                    _ => &mut self.vanilla,
                };
                match arg {
                    "" => {}
                    "0" => *field = false,
                    "1" => *field = true,
                    _ => bail!("{cmd} 0 / 1"),
                }
                u8::from(*field).to_string()
            }
            "cl_skin_download_url" | "cl_skin_community_download_url" => {
                let field = if cmd == "cl_skin_download_url" {
                    &mut self.official
                } else {
                    &mut self.custom
                };
                if !arg.is_empty() {
                    *field = base(binds::unquote(arg))?;
                }
                field.to_string()
            }
            _ => bail!("unknown skin setting"),
        };
        Ok(format!("{cmd}  {value}"))
    }
    pub fn load(&mut self, v: &Value) {
        self.enabled = v["cl_download_skins"].as_bool().unwrap_or(true);
        self.community = v["cl_download_community_skins"].as_bool().unwrap_or(false);
        self.vanilla = v["cl_vanilla_skins_only"].as_bool().unwrap_or(false);
        if let Some(n) = v["cl_skins_loaded_max"]
            .as_u64()
            .filter(|n| (256..=8192).contains(n))
        {
            self.max_loaded = n as usize;
        }
        for key in [
            "cl_skin_download_url",
            "cl_skin_community_download_url",
            "cl_skin_prefix",
        ] {
            if let Some(raw) = v[key].as_str() {
                let _ = self.command(key, raw);
            }
        }
    }
    pub fn save(&self, v: &mut Value) {
        v["cl_skins_loaded_max"] = json!(self.max_loaded);
        v["cl_skin_prefix"] = json!(self.prefix);
        v["cl_download_skins"] = json!(self.enabled);
        v["cl_download_community_skins"] = json!(self.community);
        v["cl_vanilla_skins_only"] = json!(self.vanilla);
        v["cl_skin_download_url"] = json!(self.official.as_str());
        v["cl_skin_community_download_url"] = json!(self.custom.as_str());
    }
    fn url(&self, name: &str) -> Result<Url> {
        ensure!(valid(name), "invalid skin name");
        let mut u = if self.community {
            self.custom.clone()
        } else {
            self.official.clone()
        };
        u.path_segments_mut()
            .unwrap()
            .pop_if_empty()
            .push(&format!("{name}.png"));
        Ok(u)
    }
}

fn cache_path(dir: &Path, url: &Url) -> PathBuf {
    dir.join(format!("{:x}.png", Sha256::digest(url.as_str().as_bytes())))
}
// Only evict files created by this cache. User skins are in a different directory.
fn trim(dir: &Path) -> Result<()> {
    let mut files = Vec::new();
    let mut size = 0;
    for file in fs::read_dir(dir)?.flatten() {
        let path = file.path();
        if path.extension().is_some_and(|s| s == "png")
            && path
                .file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            && let Ok(meta) = file.metadata()
            && meta.is_file()
        {
            size += meta.len();
            files.push((meta.modified().ok(), meta.len(), path));
        }
    }
    files.sort_unstable();
    for (_, len, path) in files {
        if size <= MAX_CACHE {
            break;
        }
        if fs::remove_file(path).is_ok() {
            size -= len;
        }
    }
    Ok(())
}
fn fetch(
    agent: &ureq::Agent,
    url: &Url,
    dir: Option<&Path>,
    http: bool,
) -> Result<image::RgbaImage> {
    let path = dir.map(|d| cache_path(d, url));
    if let Some(p) = &path
        && fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES)
        && let Ok(bytes) = fs::read(p)
        && let Ok(img) = decode(&bytes)
    {
        return Ok(img);
    }
    ensure!(http, "offline");
    let resp = agent.get(url.as_str()).call()?;
    ensure!(resp.status() == 200, "unexpected skin HTTP status");
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    let pixels = decode(&bytes)?;
    if let Some(path) = path
        && rivive::store_cache_file(&path, &bytes).is_ok()
        && let Some(parent) = path.parent()
    {
        let _ = trim(parent);
    }
    Ok(pixels)
}
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(3))
        .timeout(Duration::from_secs(8))
        .build()
}

type Pixels = (image::RgbaImage, image::RgbaImage);
struct Job {
    name: String,
    result: mpsc::Receiver<Option<Pixels>>,
    generation: u64,
}
#[derive(Default)]
pub(in crate::desktop) struct Downloads {
    pub settings: Settings,
    generation: u64,
    jobs: Vec<Job>,
    ready: HashMap<String, (Sheets, Instant)>,
    failed: HashMap<String, Instant>,
    next: Option<Instant>,
    agent: Option<ureq::Agent>,
}
impl Downloads {
    pub fn lookup(&self, name: &str) -> Option<&Sheets> {
        self.ready.get(name).map(|p| &p.0)
    }
    pub fn reset(&mut self, settings: &Settings) {
        self.generation = self.generation.wrapping_add(1);
        self.settings = settings.clone();
        self.ready.clear();
        self.failed.clear();
        self.next = None;
    }
    fn queue(&mut self, name: String, config: &Config) -> Result<()> {
        let url = self.settings.url(&name)?;
        let agent = self.agent.get_or_insert_with(agent).clone();
        let http = config.https;
        let dir = config.cache.as_ref().map(|p| p.with_file_name("skins"));
        let (send, result) = mpsc::channel();
        thread::Builder::new()
            .name("skin-download".into())
            .spawn(move || {
                let result = fetch(&agent, &url, dir.as_deref(), http)
                    .ok()
                    .map(|pixels| {
                        let mut custom = pixels.clone();
                        grayscale(&mut custom);
                        (pixels, custom)
                    });
                let _ = send.send(result);
            })?;
        self.jobs.push(Job {
            name,
            result,
            generation: self.generation,
        });
        Ok(())
    }
    fn poll(&mut self, canvas: &Canvas, now: Instant, capacity: usize) {
        for i in (0..self.jobs.len()).rev() {
            let pixels = match self.jobs[i].result.try_recv() {
                Ok(p) => p,
                Err(mpsc::TryRecvError::Empty) => continue,
                Err(_) => None,
            };
            let job = self.jobs.swap_remove(i);
            if job.generation != self.generation {
                continue;
            }
            if let Some((original, custom)) = pixels {
                if self.ready.len() >= capacity
                    && let Some(old) = self
                        .ready
                        .iter()
                        .min_by_key(|(_, (_, at))| *at)
                        .map(|(n, _)| n.clone())
                {
                    self.ready.remove(&old);
                }
                self.ready.insert(
                    job.name,
                    (
                        Sheets {
                            blood: blood_color(&original),
                            original: Sheets::texture(canvas, &original),
                            custom: Sheets::texture(canvas, &custom),
                        },
                        now,
                    ),
                );
                break;
            }
            self.failed.insert(job.name, now);
        }
    }
}

impl Renderer {
    pub fn update_skins(&mut self, app: &App, now: Instant) {
        let d = &mut self.downloads;
        if d.settings != app.skin_settings {
            d.reset(&app.skin_settings);
        }
        let capacity = d
            .settings
            .max_loaded
            .saturating_sub(self.skins.len() + self.local_skins.len())
            .max(1);
        d.poll(&self.canvas, now, capacity);
        if !d.settings.enabled
            || d.settings.vanilla
            || d.jobs.len() >= MAX_JOBS
            || d.next.is_some_and(|at| now < at)
        {
            return;
        }
        d.next = Some(now + RESCAN);
        d.failed
            .retain(|_, at| now.saturating_duration_since(*at) < RETRY);
        let mut request = |name: String| {
            if self.local_skins.contains_key(&name) || self.skins.contains_key(name.as_str()) {
                return;
            }
            if let Some((_, last)) = d.ready.get_mut(&name) {
                *last = now;
                return;
            }
            if d.jobs.len() >= MAX_JOBS
                || d.failed.contains_key(&name)
                || !valid(&name)
                || d.jobs.iter().any(|j| j.name == name)
            {
                return;
            }
            if let Err(e) = d.queue(name, &app.config) {
                eprintln!("Skin job failed: {e}");
            }
        };
        let mut request = |name: String| {
            if let Some(variant) = app.skin_settings.prefixed(&name) {
                request(variant);
            }
            request(name);
        };
        request(app.config.skin.clone());
        request(app.config.dummy_skin.clone());
        if app.client.is_some()
            && let Some(snapshot) = app.active_client().snapshot()
        {
            for (id, _) in snapshot.objects(rivive::snapshot::CLIENT_INFO).take(128) {
                if snapshot.skin7(id).is_none() {
                    request(snapshot.skin(id));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
    };
    const PNG: &[u8] = include_bytes!("../../../assets/skins/default.png");

    fn origin(bytes: &'static [u8]) -> Result<(String, thread::JoinHandle<Result<String>>)> {
        let listen = TcpListener::bind("127.0.0.1:0")?;
        let url = format!("http://{}/skins/", listen.local_addr()?);
        listen.set_nonblocking(true)?;
        let task = thread::spawn(move || {
            let start = Instant::now();
            let mut socket = loop {
                match listen.accept() {
                    Ok((socket, _)) => break socket,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(e) => return Err(e.into()),
                }
                ensure!(start.elapsed() < Duration::from_secs(8), "no skin request");
            };
            socket.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&socket);
            let mut first = String::new();
            reader.read_line(&mut first)?;
            for line in reader.lines() {
                if line?.is_empty() {
                    break;
                }
            }
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                bytes.len()
            )?;
            socket.write_all(bytes)?;
            Ok(first)
        });
        Ok((url, task))
    }
    #[test]
    fn settings_and_name_scope() -> Result<()> {
        let mut s = Settings::default();
        for bad in [
            "",
            "..",
            "../default",
            "a/b",
            "a\\b",
            "https://bad",
            "a\n",
            "123456789012345678901234",
        ] {
            assert!(s.url(bad).is_err());
        }
        let raw = s.url("100% #猫")?;
        assert_eq!(
            raw.as_str(),
            "https://skins.ddnet.org/skin/100%25%20%23%E7%8C%AB.png"
        );
        s.command("cl_download_community_skins", "1")?;
        let alt = s.url("100% #猫")?;
        assert_ne!(
            cache_path(Path::new("x"), &raw),
            cache_path(Path::new("x"), &alt)
        );
        assert!(alt.path().starts_with("/skin/community/"));
        s.command("cl_skin_community_download_url", "https://example.org/a")?;
        s.command("cl_skin_prefix", "coala")?;
        assert_eq!(s.prefixed("default").as_deref(), Some("coala_default"));
        assert!(s.prefixed("1234567890123456789").is_none());
        s.command("cl_skins_loaded_max", "300")?;
        assert!(s.command("cl_skins_loaded_max", "255").is_err());
        assert_eq!(s.max_loaded, 300);
        s.command("cl_download_skins", "0")?;
        s.command("cl_vanilla_skins_only", "1")?;
        assert!(!s.allows("unknown") && s.allows("default") && s.allows("x_ninja"));
        let mut json = json!({});
        s.save(&mut json);
        let mut restored = Settings::default();
        restored.load(&json);
        assert_eq!(s, restored);
        Ok(())
    }

    #[test]
    fn validated_png_cache_and_offline_mode() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("rv-skins-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir)?;
        let mut s = Settings::default();
        let http = agent();
        let (endpoint, task) = origin(PNG)?;
        s.command("cl_skin_download_url", &endpoint)?;
        let url = s.url("Blue Cat")?;
        assert!(fetch(&http, &url, Some(&dir), false).is_err());
        fs::write(cache_path(&dir, &url), b"broken")?;
        let img = fetch(&http, &url, Some(&dir), true)?;
        assert_eq!(
            task.join().unwrap()?,
            "GET /skins/Blue%20Cat.png HTTP/1.1\r\n"
        );
        assert_eq!(img, fetch(&http, &url, Some(&dir), false)?);
        let (bad, task) = origin(b"bad png")?;
        s.command("cl_skin_download_url", &bad)?;
        let url = s.url("Blue Cat")?;
        assert!(fetch(&http, &url, Some(&dir), true).is_err());
        task.join().unwrap()?;
        assert!(!cache_path(&dir, &url).exists());
        fs::remove_dir_all(dir)?;
        Ok(())
    }
    #[test]
    #[ignore = "requires original DDNet-Server, Vulkan and loopback"]
    fn remote_tee_from_server_snapshot() -> Result<()> {
        use crate::desktop::vulkan::Gpu;
        let (server, addr) = crate::test_server::start()?;
        let (endpoint, task) = origin(PNG)?;
        let size = vec2(1280., 800.);
        let mut app = App::new(
            size,
            Config {
                cache: Some(server.1.join("cache/maps")),
                ..Default::default()
            },
            None,
            true,
        );
        app.command(&format!("cl_skin_download_url {endpoint}"))?;
        app.command("cl_download_skins 0")?;
        let mut renderer = Renderer::new(Canvas::new(Gpu::new(None)?, size)?)?;
        app.client = Some(Client::connect(addr, app.config.clone())?);
        let mut remote = Client::connect(
            addr,
            Config {
                name: "Visiting tee".into(),
                skin: "Blue Cat".into(),
                cache: None,
                ..Default::default()
            },
        )?;
        let start = Instant::now();
        let mut seen = false;
        while start.elapsed() < Duration::from_secs(9) {
            app.client.as_mut().unwrap().update(&Input::default())?;
            remote.update(&Input::default())?;
            renderer.update_skins(&app, Instant::now());
            if !seen
                && app.active_client().snapshot().is_some_and(|s| {
                    s.objects(rivive::snapshot::CLIENT_INFO)
                        .any(|(id, _)| s.skin(id) == "Blue Cat")
                })
            {
                assert!(renderer.downloads.jobs.is_empty());
                app.command("cl_download_skins 1")?;
                seen = true;
            }
            if let Some(texture) = renderer.downloads.lookup("Blue Cat") {
                assert!(seen);
                assert_eq!(texture.original.width(), decode(PNG)?.width() as f32);
                assert_eq!(
                    task.join().unwrap()?,
                    "GET /skins/Blue%20Cat.png HTTP/1.1\r\n"
                );
                app.command("cl_vanilla_skins_only 1")?;
                renderer.update_skins(&app, Instant::now());
                assert!(renderer.downloads.lookup("Blue Cat").is_none());
                return Ok(());
            }
            thread::sleep(Duration::from_millis(3));
        }
        bail!("skin never loaded, player seen {seen}")
    }
}
