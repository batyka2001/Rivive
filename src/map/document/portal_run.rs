//! Two pistol transfers followed by a sprint. Use the same DATA writer as
//! the editor so the built-in course can also be opened and modified.
use super::{
    Document,
    PhysicsLayer::{Front, Switch, Tele},
    Result,
};

impl Document {
    pub const PORTAL_RUN: &'static str = "Portal Run";
    pub fn portal_run() -> Result<Self> {
        const W: usize = 64;
        let mut doc = Self::new(W, 16)?;
        for y in 0..13 {
            for x in [19, 37, 42] {
                doc.set(y * W + x, [3, 0])?;
            }
        }
        // A broad entrance catches even a fast gun projectile. Leave a
        // buffer before the wall because wall collision precedes transfer.
        for y in 9..=12 {
            let row = y * W;
            doc.set_layer_cell(Front, row + 6, [96, 0, 0, 0, 0, 0])?;
            for x in 12..=15 {
                doc.set_layer_cell(Tele, row + x, [14, 1, 0, 0, 0, 0])?;
            }
            for x in 24..=27 {
                doc.set_layer_cell(Tele, row + x, [14, 2, 0, 0, 0, 0])?;
            }
            doc.set_layer_cell(Front, row + 37, [98, 0, 0, 0, 0, 0])?;
            doc.set_layer_cell(Switch, row + 42, [99, 1, 0, 1, 0, 0])?;
        }
        for (channel, x) in [(1, 31), (2, 48)] {
            doc.set_layer_cell(Tele, 12 * W + x, [27, channel, 0, 0, 0, 0])?;
        }
        doc.refresh_exits();
        Ok(doc)
    }
}
