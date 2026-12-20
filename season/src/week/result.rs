//! [confirmed: archaeology F196 item 4, F159, F158; F268 items 9-10 (`E532`, `E4CA`); F223, F296 (`1998:1126`, T184's `staff_ratings::result`); the listing
//! `seg_0AB9_21.asm` E679-E877] `0AB9:E679`, the result of a fixture, in the listing's order:
//! 1. the score byte of the listed club (`232A:01C5`: the low nibble its goals `DS:D086`, the high nibble the opponent's `DS:D087`);
//! 2. the played mark (E6D7-E73C: `matchday::mark_played`);
//! 3. `E532(club)`: the club's best win and worst defeat (F268 items 9-10 with `E4CA`), when the gate `DS:D6DD` is not 0;
//! 4. `1998:1126(club, opponent)`: T184's `staff_ratings::result` (the staff moves and the player side), with the cells `D0C4`, `D6E4`, `D6E6`, `D075`, `D146`;
//! 5. `24BC:0203(D086, D087, 1)` swaps the two goal bytes; the opponent's mirror score byte; `E532(opponent)`;
//! 6. `[frame - 6]` := 0xFFFF for a shown match (its `E5EF` flag), else the word `D086`; `1998:1897(club, [-5], [-6])` and `1897(opponent, [-6], [-5])`
//!    (T175's `Squads::pass_club`, the gate `D6DD`): a shown match passes 255 goals each way;
//! 7. kind 0: `1B55:2301(week, club)` (T183's league result); kind 6 in a group week (`1B55:1798`): `1B55:24C3` (T189's group result).
//!
//! [designed: T174] Every cell it reads or writes is outside `tools/diff/machine_regions.json`'s differing regions.
use crate::week::matchday::{mark_played, Fixture};
use crate::week::staff_ratings::{self, MatchCells};
use crate::week::{european_groups, league_round, squad_pass};
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E679";
/// `DS:D075`: the byte that picks `10CA` over `0F06` for a flagged club.
pub const D075: usize = 0xD075;
/// `DS:D0C4` (and `D0C5`), `DS:D146` (the word table of the match's scores), `DS:D086` (the goals), `DS:D6DD` (the gate).
pub const D0C4: usize = 0xD0C4;
pub const D146: usize = 0xD146;
pub const GOALS: usize = 0xD086;
pub const GATE: usize = 0xD6DD;
const D6E4: usize = 0xD6E4;
const D6E6: usize = 0xD6E6;

fn cal(world: &GuestWorld, club: u8, week: u8, k: usize) -> u8 {
    world.u8(
        Region::Clubs174,
        174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + k,
    )
}

/// `232A:01C5`: the byte of two nibbles (low from the first byte, high from the second).
fn pack(lo: u8, hi: u8) -> u8 {
    (lo & 0xF) | (hi << 4)
}

fn set_score(world: &mut GuestWorld, club: u8, week: u8, goals: u8, against: u8) {
    world.set_u8(
        Region::Clubs58,
        58 * (usize::from(club) - 1) + usize::from(week) - 1,
        pack(goals, against),
    );
}

/// `232A:01E3`: the byte's two nibbles as a signed difference `low - high` (a byte).
fn nibble_difference(byte: u8) -> i8 {
    ((byte & 0xF).wrapping_sub(byte >> 4)) as i8
}

/// `0AB9:E532(frame, club)` (F268 items 9 and 10): the club's best win (record `-0x1A`) and worst defeat (`-0x16`) in `DS:DCC0 + 0x2E j`.
/// `a` is `D086 - D087`; `E4CA` writes `D086 + 16 D087`, the opponent and the opponent's byte `+0x3E b - 7`.
fn best_and_worst(world: &mut GuestWorld, club: u8, week: u8, d086: u8, d087: u8, gate: u8) {
    if gate == 0 {
        return;
    }
    let a = d086.wrapping_sub(d087) as i8;
    let at = 46 * usize::from(club);
    let record = |k: usize| at - k;
    let best = world.u8(Region::Clubs46, record(0x18));
    let worst = world.u8(Region::Clubs46, record(0x14));
    let target = if a > nibble_difference(best) && a > 0 {
        Some(record(0x1A))
    } else if a < nibble_difference(worst) && a < 0 {
        Some(record(0x16))
    } else {
        None
    };
    if let Some(ptr) = target {
        let b = cal(world, club, week, 1);
        world.set_u8(
            Region::Clubs46,
            ptr + 2,
            d086.wrapping_add(d087.wrapping_mul(16)),
        );
        world.set_u8(Region::Clubs46, ptr, b);
        // the record of club `b` at `D7C2 + 0x3E b - 7`: its byte +0x37 (the level)
        let level = world.u8(Region::Clubs62, (62 * usize::from(b)).wrapping_sub(7));
        world.set_u8(Region::Clubs46, ptr + 1, level);
    }
}

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at], ds[at + 1]])
}

/// The cells `1126`'s player side reads, from the data segment.
fn match_cells(ds: &[u8]) -> MatchCells {
    MatchCells {
        scores: std::array::from_fn(|k| word(ds, D146 + 2 * k) as i16),
        flags: [ds[D0C4], ds[D0C4 + 1]],
        teams: [word(ds, D6E4), word(ds, D6E6)],
        d075: ds[D075],
    }
}

/// `0AB9:E679` for one fixture. `ds` is the machine's data segment (the match's goals, the gate and the cells `1126` reads); `shown` is the flag `E5EF` left
/// in the caller's frame.
pub fn post(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    ds: &mut [u8],
    fixture: &Fixture,
    shown: bool,
) -> Result<(), Unported> {
    let (club, week) = (fixture.club, fixture.week);
    let opponent = cal(world, club, week, 1);
    let gate = ds[GATE];
    let (d086, d087) = (ds[GOALS], ds[GOALS + 1]);
    set_score(world, club, week, d086, d087);
    mark_played(world, week, club);
    best_and_worst(world, club, week, d086, d087, gate);
    staff_ratings::result(
        world,
        rng,
        &match_cells(ds),
        club,
        opponent,
        (d086, d087),
        gate,
    );
    // `24BC:0203` swaps the two goal bytes; the opponent's mirror byte
    ds.swap(GOALS, GOALS + 1);
    let (d086, d087) = (ds[GOALS], ds[GOALS + 1]);
    set_score(world, opponent, week, d086, d087);
    best_and_worst(world, opponent, week, d086, d087, gate);
    // `[frame - 6]`: 0xFFFF for a shown match, else the word `D086` (low byte the opponent's goals, high byte the listed club's)
    let [low, high] = if shown {
        [0xFF, 0xFF]
    } else {
        [ds[GOALS], ds[GOALS + 1]]
    };
    {
        let mut squads = squad_pass::Squads::new(world, rng)?;
        squads.pass_club(club, u16::from(high), u16::from(low), gate);
        squads.pass_club(opponent, u16::from(low), u16::from(high), gate);
    }
    let kind = cal(world, club, week, 0);
    if kind == 0 {
        league_round::result(world, week, club);
    } else if kind == 6 && european_groups::is_group_week(world, week) {
        european_groups::group_result(world, club, week)?;
    }
    Ok(())
}

/// The pipeline's step by itself: the result of a fixture needs the match's goals, which the hooks carry.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): none yet (its pieces carry their own: `1126` T184, `1897` T175, `2301` T183, `24C3` T189).
pub fn diff(_input: &str) -> Option<String> {
    None
}
