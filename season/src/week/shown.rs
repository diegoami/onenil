//! [designed: T169] Stub for the human's shown match (the quick path). Owner: T174. Until that task lands this
//! returns `Unported("0AB9:E1F2")`; the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E1F2";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}
