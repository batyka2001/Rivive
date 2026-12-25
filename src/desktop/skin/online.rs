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
        if fs::remove_file(&path).is_ok() {
            let _ = fs::remove_file(path.with_extension("http"));
            size -= len;
        }
    }
    Ok(())
}
// Bind validators to the actual PNG. Interrupted writes and older caches
// without metadata simply cause one unconditional GET.
fn validators(path: &Path, bytes: &[u8]) -> Option<Value> {
    let path = path.with_extension("http");
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > 4096 {
        return None;
    }
    let v: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    (v["sha256"] == format!("{:x}", Sha256::digest(bytes))).then_some(v)
}

fn header(value: &str) -> bool {
    !value.is_empty() && value.len() <= 512 && value.bytes().all(|c| (32..127).contains(&c))
}

fn fetch(
    agent: &ureq::Agent,
    url: &Url,
    dir: Option<&Path>,
    http: bool,
    mut publish: impl FnMut(image::RgbaImage),
) -> Result<()> {
    let path = dir.map(|d| cache_path(d, url));
    let mut request = agent.get(url.as_str());
    let mut conditional = false;
    if let Some(p) = &path
        && fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES)
        && let Ok(bytes) = fs::read(p)
        && let Ok(img) = decode(&bytes)
    {
        publish(img);
        if !http {
            return Ok(());
        }
        if let Some(v) = validators(p, &bytes) {
            for (key, name) in [("etag", "If-None-Match"), ("modified", "If-Modified-Since")] {
                if let Some(value) = v[key].as_str().filter(|v| header(v)) {
                    request = request.set(name, value);
                    conditional = true;
                }
            }
        }
    }
    ensure!(http, "offline");
    let resp = request.call()?;
    if conditional && resp.status() == 304 {
        return Ok(());
    }
    ensure!(resp.status() == 200, "unexpected skin HTTP status");
    let etag = resp.header("ETag").filter(|v| header(v)).map(str::to_owned);
    let modified = resp
        .header("Last-Modified")
        .filter(|v| header(v))
        .map(str::to_owned);
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    publish(decode(&bytes)?);
    if let Some(path) = path
        && rivive::store_cache_file(&path, &bytes).is_ok()
    {
        let sidecar = path.with_extension("http");
        if etag.is_some() || modified.is_some() {
            let v = json!({
                "sha256": format!("{:x}", Sha256::digest(&bytes)),
                "etag": etag, "modified": modified,
            });
            let _ = rivive::store_cache_file(&sidecar, v.to_string().as_bytes());
        } else {
            let _ = fs::remove_file(sidecar);
        }
        if let Some(parent) = path.parent() {
            let _ = trim(parent);
        }
    }
    Ok(())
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
    result: mpsc::Receiver<Pixels>,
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
                let _ = fetch(&agent, &url, dir.as_deref(), http, |pixels| {
                    let mut custom = pixels.clone();
                    grayscale(&mut custom);
                    let _ = send.send((pixels, custom));
                });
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
            let job = &self.jobs[i];
            let (original, custom) = match job.result.try_recv() {
                Ok(p) => p,
                Err(mpsc::TryRecvError::Empty) => continue,
                Err(mpsc::TryRecvError::Disconnected) => {
                    let job = self.jobs.swap_remove(i);
                    if job.generation == self.generation && !self.ready.contains_key(&job.name) {
                        self.failed.insert(job.name, now);
                    }
                    continue;
                }
            };
            if job.generation != self.generation {
                continue;
            }
            if !self.ready.contains_key(&job.name)
                && self.ready.len() >= capacity
                && let Some(old) = self
                    .ready
                    .iter()
                    .min_by_key(|(_, (_, at))| *at)
                    .map(|(n, _)| n.clone())
            {
                self.ready.remove(&old);
            }
            self.ready.insert(
                job.name.clone(),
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
        assert!(fetch(&http, &url, Some(&dir), false, |_| unreachable!()).is_err());
        fs::write(cache_path(&dir, &url), b"broken")?;
        let mut images = Vec::new();
        fetch(&http, &url, Some(&dir), true, |img| images.push(img))?;
        assert_eq!(
            task.join().unwrap()?,
            "GET /skins/Blue%20Cat.png HTTP/1.1\r\n"
        );
        fetch(&http, &url, Some(&dir), false, |img| images.push(img))?;
        assert_eq!(images, [decode(PNG)?, decode(PNG)?]);
        let (bad, task) = origin(b"bad png")?;
        s.command("cl_skin_download_url", &bad)?;
        let url = s.url("Blue Cat")?;
        assert!(fetch(&http, &url, Some(&dir), true, |_| unreachable!()).is_err());
        task.join().unwrap()?;
        assert!(!cache_path(&dir, &url).exists());
        fs::remove_dir_all(dir)?;
        Ok(())
    }
    #[test]
    fn revalidate_same_url_and_keep_cached_pixels_on_failure() -> Result<()> {
        const NEW: &[u8] = include_bytes!("../../../assets/skins/bluekitty.png");
        let dir = std::env::temp_dir().join(format!("rv-skins-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let url = Url::parse(&format!("http://{}/cat.png", listener.local_addr()?))?;
        let path = cache_path(&dir, &url);
        fs::write(&path, PNG)?;
        let http = agent();
        for (status, body, validator, expected) in [
            ("200 OK", NEW, "ETag: \"cat\"", None),
            (
                "304 Not Modified",
                &[][..],
                "",
                Some("if-none-match: \"cat\""),
            ),
            (
                "200 OK",
                PNG,
                "Last-Modified: Tue, 10 Nov 2026 12:00:00 GMT",
                Some("if-none-match: \"cat\""),
            ),
            (
                "200 OK",
                &b"broken"[..],
                "",
                Some("if-modified-since: tue, 10 nov 2026 12:00:00 gmt"),
            ),
        ] {
            let socket = listener.try_clone()?;
            let task = thread::spawn(move || -> Result<Vec<String>> {
                let (mut stream, _) = socket.accept()?;
                stream.set_read_timeout(Some(Duration::from_secs(3)))?;
                let mut headers = vec![];
                for line in BufReader::new(&stream).lines() {
                    let line = line?;
                    if line.is_empty() {
                        break;
                    }
                    headers.push(line.to_ascii_lowercase());
                }
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n{validator}\r\n\r\n",
                    body.len()
                )?;
                stream.write_all(body)?;
                Ok(headers)
            });
            let old = decode(&fs::read(&path)?)?;
            let mut images = vec![];
            let result = fetch(&http, &url, Some(&dir), true, |img| images.push(img));
            let headers = task.join().unwrap()?;
            assert_eq!(
                headers
                    .iter()
                    .find(|h| h.starts_with("if-"))
                    .map(String::as_str),
                expected
            );
            assert_eq!(images[0], old);
            assert_eq!(result.is_err(), body == b"broken");
            if body == PNG || body == NEW {
                assert_eq!(images.len(), 2);
                assert_eq!(images[1], decode(body)?);
                assert_eq!(fs::read(&path)?, body);
            } else {
                assert_eq!(images.len(), 1);
                assert_eq!(decode(&fs::read(&path)?)?, old);
            }
        }
        assert!(validators(&path, NEW).is_none());
        drop(listener);
        let mut images = vec![];
        assert!(fetch(&http, &url, Some(&dir), true, |img| images.push(img)).is_err());
        assert_eq!(images, [decode(PNG)?]);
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
