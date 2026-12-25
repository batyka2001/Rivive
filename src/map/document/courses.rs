//! The practice picker and editor use identical maps without installing files.
use super::{Document, Result};
impl Document {
    pub const FROST_SPRINT: &'static str = "Frost Sprint";
    pub const COURSES: [&'static str; 2] = [Self::PORTAL_RUN, Self::FROST_SPRINT];

    pub fn course(name: &str) -> Result<Self> {
        match name {
            Self::PORTAL_RUN => Self::portal_run(),
            Self::FROST_SPRINT => Self::frost_sprint(),
            _ => anyhow::bail!("unknown practice map"),
        }
    }

    fn frost_sprint() -> Result<Self> {
        const W: usize = 56;
        let mut doc = Self::new(W, 16)?;
        // Jump over a short vertical beam, time the swinging arm, then
        // clear the entire ricochet lane between the two low walls.
        for (x, y, tile, flags) in [
            (12, 12, 206, 0),
            (12, 11, 210, 0),
            (26, 6, 209, 0),
            (26, 7, 211, 0),
            (26, 8, 217, 0),
            (35, 12, 3, 0),
            (39, 12, 225, 8),
            (43, 12, 3, 0),
        ] {
            doc.set(y * W + x, [tile, flags])?;
        }
        Ok(doc)
    }
}
