//! [designed: T169] The season crate: the week of One-Nil 96 (`01EF:4D08`) as a pipeline of named
//! steps over the guest world (`onenil_campaign::guest`). Each later port task owns one stub file
//! under `week/`, `season_end/` or `transfers.rs`, so the ports never edit a shared module list.
pub mod machine;
pub mod new_game;
pub mod season_end;
pub mod transfers;
pub mod week;

pub use week::advance;

/// The game RNG (T167, `engine/src/rng.rs`).
pub use onenil_engine::rng::GameRng;

/// [confirmed: F167, F175; `docs/season/T167.md`] The game RNG of a guest world: the seed is the
/// 2-byte save block `[DS:DE84]` (`Region::Seed`), drawn through `GuestWorld::image_mut()`.
pub fn guest_rng() -> GameRng {
    GameRng::at(onenil_campaign::guest::Region::Seed.offset())
}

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

/// [designed: T200] A line of the week's transfer news (`06E8:346F`): output only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferNews {
    pub player: u16,
    pub seller: u8,
    pub buyer: u8,
    /// The attribute of the player's initial and name (`1B55:724A`), as he stood when the line was drawn.
    pub colour: u8,
}

/// What a week did: the new week byte, the steps that ran and what its screens show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeekReport {
    pub week: u8,
    pub steps_run: Vec<u8>,
    /// The transfers, in the order the original draws them.
    pub news: Vec<TransferNews>,
    /// [designed: T201] The cup whose draw this week made, for its screen; no port sets it yet.
    pub cup_draw: Option<u8>,
}
