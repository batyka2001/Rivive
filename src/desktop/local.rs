//! Play-test an unsaved map on a private loopback DDNet-Server. Temporary
//! files, server storage and registration settings are isolated from the user.
use super::*;
use anyhow::{bail, ensure};
use std::{
    env, fs,
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
};

#[derive(Default, Clone, Copy)]
pub(super) struct Options {
    pub solo: bool,
    pub endless: bool,
    pub practice: bool,
}

pub(super) struct Local {
    dir: PathBuf,
    child: Option<Child>,
    peer: SocketAddr,
    ready: mpsc::Receiver<bool>,
}
impl Drop for Local {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}
fn executable() -> Result<PathBuf> {
    if let Some(server) = env::var_os("DDNET_SERVER") {
        return Ok(fs::canonicalize(server)?);
    }
    let exe = env::current_exe()?;
    let dir = exe.parent().context("no executable directory")?;
    let filename = format!("DDNet-Server{}", env::consts::EXE_SUFFIX);
    for path in [
        dir.join(&filename),
        dir.join("../local-server").join(&filename),
    ] {
        if path.is_file() {
            return Ok(fs::canonicalize(path)?);
        }
    }
    bail!("Set DDNET_SERVER to the DDNet-Server executable")
}
impl Local {
    pub(super) fn launch(map: &[u8], name: &str, options: Options) -> Result<Self> {
        ensure!(
            !name.is_empty()
                && name.len() <= 60
                && name
                    .chars()
                    .all(|c| c.is_alphanumeric() || " _-".contains(c)),
            "invalid local map name"
        );
        let (solo, endless) = (u8::from(options.solo), u8::from(options.endless));
        // PracticeByDefault requires testing commands at startup. This file
        // belongs only to the loopback child and is removed on disconnect.
        let practice = if options.practice {
            "sv_test_cmds 1\nsv_practice_by_default 1\n"
        } else {
            ""
        };
        let exe = executable()?;
        let peer = UdpSocket::bind("127.0.0.1:0")?.local_addr()?;
        let dir = env::temp_dir().join(format!("rivive-test-{}", uuid::Uuid::new_v4()));
        let (tx, ready) = mpsc::channel();
        fs::create_dir(&dir)?;
        let mut server = Self {
            dir,
            child: None,
            peer,
            ready,
        };
        let dir = &server.dir;
        fs::create_dir(dir.join("maps"))?;
        fs::write(dir.join("maps").join(format!("{name}.map")), map)?;
        fs::write(
            dir.join("storage.cfg"),
            "add_path $CURRENTDIR\nadd_path $DATADIR\n",
        )?;
        fs::write(
            dir.join("autoexec_server.cfg"),
            format!(
                "sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 0\nsv_ddrace_tune_reset 0\nsv_solo_server {solo}\nsv_endless_drag {endless}\n{practice}sv_map \"{name}\"\nsv_port {}\n",
                peer.port()
            ),
        )?;
        server.child = Some(
            Command::new(exe)
                .current_dir(dir)
                .env("HOME", dir)
                .env("XDG_DATA_HOME", dir)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        );
        let name = name.to_owned();
        thread::Builder::new()
            .name("wait-ddnet".into())
            .spawn(move || {
                let start = Instant::now();
                while start.elapsed() < Duration::from_secs(8) {
                    thread::sleep(Duration::from_millis(100));
                    if rivive::server_info::query(peer).is_ok_and(|(info, _)| info.map == name) {
                        let _ = tx.send(true);
                        return;
                    }
                }
                let _ = tx.send(false);
            })?;
        Ok(server)
    }
}
impl App {
    pub(super) fn test_map(&mut self) -> Result<()> {
        ensure!(
            self.client.is_none() && self.local.is_none(),
            "already connected"
        );
        let doc = &self.editor.as_ref().context("open the editor first")?.doc;
        ensure!(
            doc.map().tiles.iter().any(|v| matches!(v, 192..=194)),
            "no spawn tile"
        );
        self.local = Some(Local::launch(
            &doc.playtest()?,
            "RiviveTest",
            Options::default(),
        )?);
        Ok(())
    }
    pub(super) fn poll_local(&mut self) -> Result<()> {
        let Some(local) = &mut self.local else {
            return Ok(());
        };
        if self.client.is_some() {
            return Ok(());
        }
        ensure!(
            local.child.as_mut().unwrap().try_wait()?.is_none(),
            "local server exited"
        );
        match local.ready.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return Ok(()),
            Ok(true) => {}
            _ => bail!("local server did not start"),
        }
        let mut cfg = self.config.clone();
        cfg.sixup = false;
        cfg.password.clear();
        cfg.maps = Some(local.dir.join("maps"));
        cfg.cache = None;
        self.client = Some(Client::connect(local.peer, cfg)?);
        self.controls = Controls::default();
        self.keys.reset();
        self.notice = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires DDNET_SERVER, temporary directory and loopback UDP"]
    fn test_without_saving_and_return_to_editor() -> Result<()> {
        let mut app = App::new(vec2(1200., 760.), Config::default(), None, true);
        app.editor_command(
            "editor_new",
            &format!("Map{} 26 12", uuid::Uuid::new_v4().simple()),
        )?;
        app.test_map()?;
        let temp = app.local.as_ref().unwrap().dir.clone();
        let start = Instant::now();
        loop {
            app.poll_local()?;
            if let Some(c) = &mut app.client {
                c.update(&Input::default())?;
                if c.state() == State::Online {
                    assert_eq!(c.map_name, "RiviveTest");
                    assert_eq!(c.map.as_ref().unwrap().width, 26);
                    break;
                }
            }
            ensure!(
                start.elapsed() < Duration::from_secs(10),
                "server did not start"
            );
            thread::sleep(Duration::from_millis(5));
        }
        app.disconnect();
        assert!(app.editor.is_some() && app.local.is_none() && !temp.exists());
        Ok(())
    }
}
