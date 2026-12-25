//! DDNet extended system messages, shared by live 0.6 and 0.7 connections.
use super::*;

const RECONNECT: Uuid = uuid!("5f4d5db7-3947-3711-b04e-07a1ff23c970");
const REDIRECT: Uuid = uuid!("4efe406a-7774-33f1-bfde-1806ff6d1528");
const MAP_RELOAD: Uuid = uuid!("9a9b28a3-19b0-37d9-b1f4-2cccfba05bac");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServerTransition {
    Reconnect,
    Redirect(SocketAddr),
    MapReload,
}

impl Client {
    /// The socket transition is complete. Consumers can now reset their UI.
    pub fn take_server_transition(&mut self) -> Option<ServerTransition> {
        self.transition.take()
    }

    pub(super) fn handle_transition(&mut self, data: &[u8]) -> Result<bool> {
        if data.first() != Some(&1) || data.len() < 17 || self.playback.is_some() {
            return Ok(false);
        }
        let kind = Uuid::from_slice(&data[1..17])?;
        let mut r = Reader(&data[17..]);
        let mut peer = self.peer;
        match kind {
            MAP_RELOAD if !self.is_dummy && r.0.is_empty() => {
                // MAP_CHANGE carries the actual metadata. Keep both sockets and
                // the current world alive until it arrives.
                self.reload_pending = true;
                return Ok(false);
            }
            RECONNECT if r.0.is_empty() => {}
            REDIRECT => {
                let Some(port) = r
                    .int()
                    .ok()
                    .and_then(|v| u16::try_from(v).ok())
                    .filter(|&v| v != 0 && r.0.is_empty())
                else {
                    return Ok(false);
                };
                peer.set_port(port);
                if self.is_dummy && peer != self.peer {
                    self.transition = Some(ServerTransition::Redirect(peer));
                    anyhow::bail!("Dummy cannot follow a different server port");
                }
            }
            _ => return Ok(false),
        }
        let mut config = self.config.clone();
        let same_server = peer == self.peer;
        if !same_server {
            config.password.clear();
            config.join.run_on_join.clear();
        }
        if self.recording() {
            let result = self.stop_recording();
            self.record_result(result);
        }
        // Release fixed local ports before binding the replacement socket.
        self.net.0.take();
        let mut next = Self::connect(peer, config)?;
        next.map_generation = self.map_generation;
        next.recording_error = self.recording_error.take();
        next.transition = Some(if same_server {
            next.resume.clone_from(&self.resume);
            for name in self.chat.ignored() {
                next.chat.ignore(name, true)?;
            }
            ServerTransition::Reconnect
        } else {
            next.resume.redirected = true;
            ServerTransition::Redirect(peer)
        });
        if self.is_dummy {
            next.is_dummy = true;
            next.connection_id = self.connection_id;
            next.map_key.clone_from(&self.map_key);
            next.map.clone_from(&self.map);
            next.raw_map.clone_from(&self.raw_map);
        }
        *self = next;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;

    fn command(kind: Uuid) -> Message {
        Message::system(0).bytes(kind.as_bytes())
    }

    #[test]
    fn only_valid_reliable_commands_replace_the_socket() -> Result<()> {
        for seven in [false, true] {
            let from = UdpSocket::bind("127.0.0.1:0")?;
            let to = UdpSocket::bind("127.0.0.1:0")?;
            let mut cfg = Config {
                sixup: seven,
                password: "old".into(),
                ..Default::default()
            };
            cfg.join.run_on_join = "old server command".into();
            let mut c = Client::connect(from.local_addr()?, cfg.clone())?;
            let old = c.connection_id;
            c.net.0.as_mut().unwrap().loopback_messages(
                &from,
                &[
                    (None, command(RECONNECT)),
                    (Some(1), command(REDIRECT).int(-1)),
                    (Some(2), command(REDIRECT).int(65536)),
                    (Some(3), command(REDIRECT).int(0)),
                    (Some(4), command(REDIRECT).bytes(&[128])),
                    (Some(5), command(RECONNECT).int(1)),
                ],
            )?;
            c.update(&Input::default())?;
            assert_eq!(c.connection_id, old);
            assert_eq!(c.take_server_transition(), None);
            c.net.0.as_mut().unwrap().loopback_messages(
                &from,
                &[
                    (Some(6), command(RECONNECT)),
                    (Some(7), Message::game(1).string("stale")),
                ],
            )?;
            c.update(&Input::default())?;
            assert_eq!(
                c.take_server_transition(),
                Some(ServerTransition::Reconnect)
            );
            assert_ne!(c.connection_id, old);
            assert!(c.motd.is_empty());
            assert_eq!(c.config.password, "old");
            assert_eq!(c.peer, from.local_addr()?);
            c.net.0.as_mut().unwrap().loopback_messages(
                &from,
                &[(
                    Some(1),
                    command(REDIRECT).int(to.local_addr()?.port().into()),
                )],
            )?;
            c.update(&Input::default())?;
            assert_eq!(
                c.take_server_transition(),
                Some(ServerTransition::Redirect(to.local_addr()?))
            );
            assert_eq!(c.peer, to.local_addr()?);
            assert_eq!(c.sixup.is_some(), seven);
            assert!(c.config.password.is_empty());
            c.set_join_settings(&cfg.join);
            assert!(c.config.join.run_on_join.is_empty());
            assert_eq!(c.take_server_transition(), None);
            to.set_read_timeout(Some(Duration::from_secs(1)))?;
            let (_, source) = to.recv_from(&mut [0u8; 1500])?;
            assert_eq!(Some(source.port()), c.local_port());
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires two local DDNET_SERVER instances with maps7 and FIFO"]
    fn reconnect_redirect_and_reload_on_original_servers() -> Result<()> {
        fn wait(c: &mut Client, mut d: Option<&mut Client>, epoch: u64) -> Result<()> {
            let start = Instant::now();
            loop {
                c.update(&Input::default())?;
                if let Some(other) = d.as_deref_mut() {
                    other.update_dummy(&Input::default(), c)?;
                    other.sync_dummy_map(c)?;
                }
                if c.state == State::Online
                    && c.map_generation == epoch
                    && d.as_ref()
                        .is_none_or(|d| d.state == State::Online && d.map_generation == epoch)
                {
                    return Ok(());
                }
                ensure!(
                    start.elapsed() < Duration::from_secs(12),
                    "epoch {epoch}, {:?}, {:?}",
                    c.state,
                    d.as_ref().map(|d| d.state)
                );
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        let (_first, a) = crate::test_server::start_with(&["sv_sixup 1"])?;
        let (second, b) = crate::test_server::start_with(&["sv_sixup 1", "sv_map LearnToPlay"])?;
        let port = UdpSocket::bind("127.0.0.1:0")?.local_addr()?.port();
        let mut c = Client::connect(
            a,
            Config {
                sixup: true,
                bind: crate::UdpBinding::new("127.0.0.1", port)?,
                cache: None,
                ..Default::default()
            },
        )?;
        wait(&mut c, None, 1)?;
        assert_eq!(c.local_port(), Some(port));
        assert!(c.handle_transition(&command(RECONNECT).0)?);
        wait(&mut c, None, 2)?;
        assert_eq!(
            c.take_server_transition(),
            Some(ServerTransition::Reconnect)
        );
        assert_eq!(c.local_port(), Some(port));
        assert!(c.handle_transition(&command(REDIRECT).int(b.port().into()).0)?);
        wait(&mut c, None, 3)?;
        assert_eq!(
            c.take_server_transition(),
            Some(ServerTransition::Redirect(b))
        );
        assert_eq!(c.local_port(), Some(port));
        assert_eq!(c.map_name, "LearnToPlay");
        let mut d = c.connect_dummy()?;
        wait(&mut c, Some(&mut d), 3)?;
        assert!(d.handle_transition(&command(RECONNECT).0)?);
        wait(&mut c, Some(&mut d), 3)?;
        assert_eq!(
            d.take_server_transition(),
            Some(ServerTransition::Reconnect)
        );
        assert!(Arc::ptr_eq(
            d.map.as_ref().unwrap(),
            c.map.as_ref().unwrap()
        ));
        c.map_description = "obsolete".to_owned();
        fs::write(second.1.join("test.fifo"), "reload\n")?;
        wait(&mut c, Some(&mut d), 4)?;
        assert_eq!(
            c.take_server_transition(),
            Some(ServerTransition::MapReload)
        );
        assert_eq!(d.take_server_transition(), None);
        assert!(Arc::ptr_eq(
            d.map.as_ref().unwrap(),
            c.map.as_ref().unwrap()
        ));
        assert_ne!(c.map_description, "obsolete");
        Ok(())
    }

    #[test]
    fn dummy_rejoins_own_port_only() -> Result<()> {
        for seven in [false, true] {
            let peer = UdpSocket::bind("127.0.0.1:0")?;
            let mut main = Client::connect(
                peer.local_addr()?,
                Config {
                    sixup: seven,
                    ..Default::default()
                },
            )?;
            main.state = State::Online;
            main.map_generation = 6;
            main.map = Some(Arc::new(Map::default()));
            let mut d = main.connect_dummy()?;
            for msg in [
                command(RECONNECT),
                command(REDIRECT).int(peer.local_addr()?.port().into()),
            ] {
                d.net
                    .0
                    .as_mut()
                    .unwrap()
                    .loopback_messages(&peer, &[(Some(1), msg)])?;
                d.update_dummy(&Input::default(), &main)?;
                assert_eq!(
                    d.take_server_transition(),
                    Some(ServerTransition::Reconnect)
                );
                assert!(d.is_dummy && d.connection_id == main.connection_id);
                assert_eq!(d.map_generation, 6);
                assert!(Arc::ptr_eq(
                    d.map.as_ref().unwrap(),
                    main.map.as_ref().unwrap()
                ));
            }
            let other = UdpSocket::bind("127.0.0.1:0")?;
            d.net.0.as_mut().unwrap().loopback_messages(
                &peer,
                &[(
                    Some(1),
                    command(REDIRECT).int(other.local_addr()?.port().into()),
                )],
            )?;
            assert!(d.update_dummy(&Input::default(), &main).is_err());
            assert_eq!(
                d.take_server_transition(),
                Some(ServerTransition::Redirect(other.local_addr()?))
            );
            assert_eq!(d.peer, main.peer);
        }
        Ok(())
    }
}
