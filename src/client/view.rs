//! DDNet view messages are sent only on changes, independently for each link.
use super::*;

// practice-teleport@netmsg.ddnet.org, datasrc/network.py
const PRACTICE_TELEPORT: Uuid = uuid!("21046fb3-1457-36e9-9aab-78506ed88fed");
const SHOW_DISTANCE: Uuid = uuid!("53bb28af-4252-3ac9-8fd3-6ccbc2a603e3");
const CAMERA_INFO: Uuid = uuid!("8c470228-ee11-3808-93b9-c5c87d08b51c");
const SHOW_OTHERS: Uuid = uuid!("7f264cdd-71a2-3962-bbce-0f94bbd81913");
const COUNT: Uuid = uuid!("e19b66e8-0646-351b-aa03-d4aba7b9545f");
const SPEC_INFO: Uuid = uuid!("d13307b2-9a19-37cb-8f8c-07c718521883");
const SPEC_COUNT: Uuid = uuid!("5e5ca96f-c728-30fd-bfb3-155b07692556");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewInfo {
    /// Width and height in world coordinates, not physical pixels.
    pub size: [i32; 2],
    /// Zoom in thousandths, deadzone in world units, follow factor in percent.
    pub camera: [i32; 3],
    pub show_others: u8,
    pub spectator_count: bool,
}
impl Snapshot {
    pub fn camera_info(&self) -> Option<[i32; 3]> {
        let (_, v) = self.extended(SPEC_INFO).next()?;
        let &[1, zoom, dead, follow, ..] = v else {
            return None;
        };
        ((10..=2_000_000).contains(&zoom)
            && (0..=3000).contains(&dead)
            && (0..=200).contains(&follow))
        .then_some([zoom, dead, follow])
    }
    pub fn spectator_count(&self) -> Option<u8> {
        self.spectator_count_without(None)
    }
    pub fn spectator_count_without(&self, partner: Option<&Snapshot>) -> Option<u8> {
        // DDNet 20.4 reports an aggregate even on 0.7. Vanilla 0.7
        // marks individual spectators in PlayerInfo instead.
        let count = self
            .extended(SPEC_COUNT)
            .next()
            .and_then(|(_, v)| v.first())
            .or_else(|| self.extended(SPEC_INFO).next()?.1.get(4))
            .and_then(|n| u8::try_from(*n).ok())
            .filter(|n| *n < 128);
        let Some(count) = count else {
            return self
                .match7()
                .map(|m| m.watchers(self.local_id(), partner.and_then(Self::local_id)));
        };
        // Only subtract a known follower. A free camera's position alone
        // cannot tell us whether the server included it in the total.
        let follows = partner.is_some_and(|other| {
            let Some((id, _)) = other.spectator_view() else {
                return false;
            };
            id >= 0
                && Some(id) == self.local_id()
                && other.local_id().is_some_and(|p| {
                    p != id
                        && !self
                            .extended_get(crate::snapshot::DDNET_PLAYER, p)
                            .and_then(|v| v.first())
                            .is_some_and(|flags| flags & 1 != 0)
                })
        });
        Some(count.saturating_sub(u8::from(follows)))
    }
}
impl Client {
    /// The original server checks practice permission for the sending tee.
    pub fn practice_teleport(&mut self, [x, y]: [i32; 2]) -> Result<()> {
        ensure!(
            self.state == State::Online && self.playback.is_none(),
            "Not online"
        );
        self.net.send(
            Message::game(0)
                .bytes(PRACTICE_TELEPORT.as_bytes())
                .int(x)
                .int(y),
            true,
        )
    }
    pub fn other_team(&self, id: i32) -> bool {
        let Some(s) = self.snapshot() else {
            return false;
        };
        let Some(local) = s.local_id() else {
            return false;
        };
        let following = s.spectator_view().map(|v| v.0);
        let reference = following.unwrap_or(local);
        if id < 0 || reference < 0 || id == reference {
            return false;
        }
        let (Some(a), Some(b)) = (self.race_team(id), self.race_team(reference)) else {
            return false;
        };
        if following.is_none()
            && [local, id].into_iter().any(|i| {
                s.extended_get(crate::snapshot::DDNET_CHARACTER, i)
                    .and_then(|v| v.first())
                    .is_some_and(|f| f & 1 != 0)
            })
        {
            return true;
        }
        a != b && a != 128 && b != 128
    }
    pub fn update_view(&mut self, mut view: ViewInfo) -> Result<()> {
        if self.state != State::Online || self.playback.is_some() {
            return Ok(());
        }
        let previous = self.last_view.map(|(v, _)| v);
        if self
            .snapshot()
            .is_some_and(|s| s.spectating() || s.spectator_view().is_some())
        {
            if let Some(old) = previous {
                view.camera = old.camera;
            } else {
                view.camera = [0, 0, 0];
            }
        }
        if previous == Some(view)
            || self
                .last_view
                .is_some_and(|(_, at)| at.elapsed() < Duration::from_millis(100))
        {
            return Ok(());
        }
        let [w, h] = view.size;
        let [zoom, dead, follow] = view.camera;
        ensure!(
            w > 0
                && h > 0
                && view.show_others <= 2
                && (0..=2_000_000).contains(&zoom)
                && (0..=3000).contains(&dead)
                && (0..=200).contains(&follow),
            "invalid view"
        );
        let message = |id: Uuid| Message::game(0).bytes(id.as_bytes());
        if previous.is_none_or(|old| old.size != view.size) {
            self.net.send(message(SHOW_DISTANCE).int(w).int(h), true)?;
        }
        if zoom > 0 && previous.is_none_or(|old| old.camera != view.camera) {
            self.net
                .send(message(CAMERA_INFO).int(zoom).int(dead).int(follow), true)?;
        }
        if previous.is_none_or(|old| old.show_others != view.show_others) {
            self.net
                .send(message(SHOW_OTHERS).int(i32::from(view.show_others)), true)?;
        }
        if previous.is_none_or(|old| old.spectator_count != view.spectator_count) {
            self.net
                .send(message(COUNT).int(i32::from(view.spectator_count)), true)?;
        }
        self.last_view = Some((view, Instant::now()));
        Ok(())
    }
}
