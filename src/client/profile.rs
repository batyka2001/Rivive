use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeeColors {
    pub enabled: bool,
    pub body: i32,
    pub feet: i32,
}
impl Default for TeeColors {
    fn default() -> Self {
        Self {
            enabled: false,
            body: 65408,
            feet: 65408,
        }
    }
}
impl TeeColors {
    pub fn packed(self) -> Option<[i32; 2]> {
        self.enabled.then_some([self.body, self.feet])
    }
}
impl Config {
    pub(super) fn validate_profile(&self) -> Result<()> {
        ensure!(
            self.skin.len() < 24
                && !self.skin.is_empty()
                && !self.skin.chars().any(char::is_control),
            "invalid skin"
        );
        ensure!(
            self.clan.len() < 12 && !self.clan.chars().any(char::is_control),
            "invalid clan"
        );
        ensure!((-1..=999).contains(&self.country), "invalid country");
        ensure!(
            !self.name.trim().is_empty()
                && self.name.len() < 16
                && !self.name.chars().any(char::is_control),
            "name must be 1–15 UTF-8 bytes"
        );
        ensure!(
            [self.colors.body, self.colors.feet]
                .iter()
                .all(|n| (0..=0xffffff).contains(n)),
            "invalid color"
        );
        if let Some(parts) = &self.skin7 {
            parts.validate()?;
        }
        Ok(())
    }
    pub(super) fn profile_message(&self, kind: i32) -> Message {
        let mut m = Message::game(kind);
        if !self.sixup || kind == 20 {
            m = m.string(&self.name).string(&self.clan).int(self.country);
        }
        if self.sixup {
            return self
                .skin7
                .clone()
                .unwrap_or_else(|| crate::Skin7::from_legacy(&self.skin, self.colors))
                .write(m);
        }
        m.string(&self.skin)
            .int(self.colors.enabled.into())
            .int(self.colors.body)
            .int(self.colors.feet)
    }
    pub(super) fn use_dummy(&mut self) {
        self.name = if self.dummy_name.trim().is_empty() {
            dummy_name(&self.name)
        } else {
            self.dummy_name.clone()
        };
        if let Some(clan) = &self.dummy_clan {
            self.clan = clan.clone();
        }
        if let Some(country) = self.dummy_country {
            self.country = country;
        }
        self.skin = self.dummy_skin.clone();
        self.skin7.clone_from(&self.dummy_skin7);
        self.colors = self.dummy_colors;
    }
}
impl Client {
    /// Update the player fields only. Network address, password and map
    /// settings remain properties of the current connection.
    pub fn update_profile(&mut self, source: &Config) -> Result<()> {
        let mut next = source.clone();
        if self.is_dummy {
            next.use_dummy();
        }
        next.validate_profile()?;
        let old = &mut self.config;
        if (
            old.name.as_str(),
            old.clan.as_str(),
            old.country,
            old.skin.as_str(),
            old.skin7.as_ref(),
            old.colors,
        ) != (
            next.name.as_str(),
            next.clan.as_str(),
            next.country,
            next.skin.as_str(),
            next.skin7.as_ref(),
            next.colors,
        ) {
            old.name = next.name;
            old.clan = next.clan;
            old.country = next.country;
            old.skin = next.skin;
            old.skin7 = next.skin7;
            old.colors = next.colors;
            self.pending_profile = Some(Instant::now() + Duration::from_millis(300));
        }
        old.dummy_name = next.dummy_name;
        old.dummy_clan = next.dummy_clan;
        old.dummy_country = next.dummy_country;
        old.dummy_skin = next.dummy_skin;
        old.dummy_skin7 = next.dummy_skin7;
        old.dummy_colors = next.dummy_colors;
        Ok(())
    }
    pub(super) fn flush_profile(&mut self, now: Instant) -> Result<()> {
        if self.pending_profile.is_some_and(|at| at <= now)
            && self
                .snapshot()
                .is_some_and(|s| s.tick >= self.profile_unlock)
        {
            self.net.send(self.config.profile_message(21), true)?;
            self.pending_profile = None;
        }
        Ok(())
    }
}
