//! [designed: T169] Stub for the computer clubs' elevens. Owner: T172. Until that task lands this
//! returns `Unported("0AB9:9CAC")`; the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T172";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:9CAC";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}
