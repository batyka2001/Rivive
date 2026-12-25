use anyhow::{Result, ensure};
use std::{
    env, fs,
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::Duration,
};
pub struct Server(Child, pub PathBuf);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = fs::remove_dir_all(&self.1);
    }
}
pub fn start() -> Result<(Server, SocketAddr)> {
    start_with(&[])
}
pub fn start_with(settings: &[&str]) -> Result<(Server, SocketAddr)> {
    start_map(settings, None)
}

pub fn start_map(settings: &[&str], map: Option<(&str, &[u8])>) -> Result<(Server, SocketAddr)> {
    let binary = fs::canonicalize(env::var("DDNET_SERVER")?)?;
    let addr = UdpSocket::bind("127.0.0.1:0")?.local_addr()?;
    let dir = env::temp_dir().join(format!("rivive-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir)?;
    fs::write(
        dir.join("storage.cfg"),
        "add_path $CURRENTDIR\nadd_path $DATADIR\n",
    )?;
    let level = map.map_or("Tutorial", |(name, _)| name);
    fs::write(
        dir.join("autoexec_server.cfg"),
        format!(
            "sv_register 0\nbindaddr 127.0.0.1\nsv_map {level}\nsv_sixup 0\nsv_spamprotection 0\nsv_motd Rivive-local\nsv_input_fifo test.fifo\nadd_vote Rivive-test \"say test\"\n"
        ),
    )?;
    if let Some((name, data)) = map {
        fs::create_dir(dir.join("maps"))?;
        fs::write(dir.join("maps").join(format!("{name}.map")), data)?;
    }
    let mut server = Server(
        Command::new(binary)
            .current_dir(&dir)
            .env("HOME", &dir)
            .env("XDG_DATA_HOME", &dir)
            .arg(format!("sv_port {}", addr.port()))
            .args(settings)
            .stdin(Stdio::null())
            .stdout(fs::File::create(dir.join("server.log"))?)
            .spawn()?,
        dir,
    );
    // A fixed delay races map loading when several servers start at once.
    // Writing test.fifo before Init() would create a regular file instead.
    let start = std::time::Instant::now();
    while !server.1.join("test.fifo").exists() {
        ensure!(server.0.try_wait()?.is_none(), "server startup failed");
        ensure!(
            start.elapsed() < Duration::from_secs(10),
            "server input FIFO missing"
        );
        sleep(Duration::from_millis(20));
    }
    Ok((server, addr))
}
