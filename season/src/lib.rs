//! [designed: T169] The season crate: the week of One-Nil 96 (`01EF:4D08`) as a pipeline of named
//! steps over the guest world (`onenil_campaign::guest`). Each later port task owns one stub file
//! under `week/`, `season_end/` or `transfers.rs`, so the ports never edit a shared module list.
pub mod season_end;
pub mod transfers;
pub mod week;

pub use week::advance;

/// [placeholder until T167 merges] the game RNG, `engine/src/rng.rs`.
#[derive(Debug, Default)]
pub struct GameRng;

/// [designed] The human's declared choices for a week: Watch match, team policy and the answers
/// to questions. Empty until the ports that read them land.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inputs {
    pub watch_match: bool,
    pub answers: Vec<u8>,
}

/// A routine the pipeline reaches that is not ported yet, by its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unported(pub &'static str);

/// What a week did: the new week byte and the steps that ran.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeekReport {
    pub week: u8,
    pub steps_run: Vec<u8>,
}
