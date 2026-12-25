//! An idle socket can be reserved by net_reset. A game connection takes it
//! out of the pool, while connectionless requests share it with their workers.
use anyhow::{Context, Result, ensure};
use std::{
    net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket},
    sync::{Arc, Mutex},
};

#[derive(Default, Clone)]
pub struct UdpBinding {
    host: String,
    ips: Vec<IpAddr>,
    port: u16,
    idle: Arc<Mutex<Option<UdpSocket>>>,
}

impl UdpBinding {
    pub fn new(host: &str, port: u16) -> Result<Self> {
        ensure!(
            host.len() < 128 && !host.chars().any(|c| c.is_control() || c.is_whitespace()),
            "bindaddr <local IP or hostname>"
        );
        let ips = if host.is_empty() {
            Vec::new()
        } else {
            let name = host
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap_or(host);
            let ips = (name, 0)
                .to_socket_addrs()
                .context("cannot resolve bindaddr")?
                .map(|s| s.ip().to_canonical())
                .collect::<Vec<_>>();
            ensure!(!ips.is_empty(), "cannot resolve bindaddr");
            ips
        };
        Ok(Self {
            host: host.into(),
            ips,
            ..Self::default()
        }
        .with_port(port))
    }
    pub fn with_port(&self, port: u16) -> Self {
        Self {
            host: self.host.clone(),
            ips: self.ips.clone(),
            port: if port >= 1024 { port } else { 0 },
            idle: Default::default(),
        }
    }
    pub fn supports(&self, ip: IpAddr) -> bool {
        self.ips.is_empty() || self.ips.iter().any(|local| local.is_ipv4() == ip.is_ipv4())
    }
    pub fn host(&self) -> &str {
        &self.host
    }
    pub fn port(&self) -> u16 {
        self.port
    }
    fn open(&self, v4: bool) -> Result<UdpSocket> {
        let ip = if self.ips.is_empty() {
            if v4 {
                IpAddr::from([0; 4])
            } else {
                IpAddr::from([0; 16])
            }
        } else {
            self.ips
                .iter()
                .find(|ip| ip.is_ipv4() == v4)
                .copied()
                .context("bindaddr and destination use different IP versions")?
        };
        let bind = |p| UdpSocket::bind(SocketAddr::new(ip, p));
        let socket = if self.port == 0 {
            bind(0)
        } else {
            bind(self.port).or_else(|_| bind(0))
        };
        socket.with_context(|| format!("cannot open UDP socket on {ip}"))
    }
    fn ensure_socket(&self, slot: &mut Option<UdpSocket>, v4: bool) -> Result<()> {
        if let Some(s) = slot
            && s.local_addr()?.is_ipv4() == v4
        {
            return Ok(());
        }
        // Wildcard IPv6 sockets can also occupy the corresponding IPv4 port.
        *slot = None;
        *slot = Some(self.open(v4)?);
        Ok(())
    }
    /// Never wait for an active LAN scan on the GUI thread.
    pub fn reserve(&self) -> Result<SocketAddr> {
        let mut slot = self
            .idle
            .try_lock()
            .map_err(|_| anyhow::anyhow!("UDP query in progress"))?;
        self.ensure_socket(
            &mut slot,
            self.ips.is_empty() || self.ips.iter().any(IpAddr::is_ipv4),
        )?;
        Ok(slot.as_ref().unwrap().local_addr()?)
    }
    pub fn release_idle(&self) {
        if let Ok(mut socket) = self.idle.try_lock() {
            *socket = None;
        }
    }
    pub(crate) fn take(&self, peer: SocketAddr) -> Result<UdpSocket> {
        let mut slot = self
            .idle
            .lock()
            .map_err(|_| anyhow::anyhow!("UDP socket unavailable"))?;
        self.ensure_socket(&mut slot, peer.is_ipv4())?;
        Ok(slot.take().unwrap())
    }
    pub(crate) fn request<T>(
        &self,
        v4: bool,
        op: impl FnOnce(&UdpSocket) -> Result<T>,
    ) -> Result<T> {
        let mut slot = self
            .idle
            .lock()
            .map_err(|_| anyhow::anyhow!("UDP socket unavailable"))?;
        self.ensure_socket(&mut slot, v4)?;
        op(slot.as_ref().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferred_port_fallback_family_and_handoff() -> Result<()> {
        let binding = UdpBinding::new("127.0.0.1", 80)?;
        assert_eq!(binding.port(), 0);
        let reserved = binding.reserve()?;
        assert!(reserved.ip().is_loopback());
        let busy = binding.with_port(reserved.port());
        assert_ne!(busy.reserve()?, reserved);
        let game = binding.clone().take(reserved)?;
        assert_eq!(game.local_addr()?, reserved);
        binding.release_idle();
        assert!(UdpSocket::bind(reserved).is_err());
        drop(game);
        busy.release_idle();
        assert_eq!(busy.reserve()?, reserved);
        assert!(binding.take("[::1]:8303".parse()?).is_err());
        assert!(UdpBinding::new("127.0.0.1:8303", 0).is_err());
        if UdpSocket::bind("[::1]:0").is_ok() {
            let v6 = UdpBinding::new("[::1]", 0)?;
            assert!(v6.reserve()?.is_ipv6());
            assert!(v6.take(reserved).is_err());
        }
        Ok(())
    }
}
