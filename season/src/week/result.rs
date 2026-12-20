//! [confirmed: archaeology F196 item 4, F159, F158; F268 items 9-10 (`E532`, `E4CA`); F223 (`1998:1126`)] `0AB9:E679`, the result of a
//! fixture, read from `seg_0AB9_21.asm` E679-E877 and `seg_1998_02.asm` 1126-11E9, as far as findings read it:
//! 1. the score byte of the listed club (`232A:01C5`: the low nibble its goals `DS:D086`, the high nibble the opponent's `DS:D087`);
//! 2. the played mark (E6D7-E73C: `matchday::mark_played`);
//! 3. `E532(club)`: the club's best win and worst defeat record (F268 item 10, with `E4CA`, item 9), when the gate `DS:D6DD` is not 0;
//! 4. `1998:1126(club, opponent)`: the staff moves of the result (F223 items 3-4), when the gate is not 0.
//!
//! [designed: T174] `1126` ends in the player-side update, `0F06` (or `10CA` for a flagged club with `DS:D075` = 0), which no finding reads
//! (F223 item 5): the result stops there with `Unported("1998:0F06")` / `Unported("1998:10CA")` after the moves, so everything E679 does
//! after `1126` (the opponent's mirror score byte, the squad passes `1998:1897`, the league and group tables) is not reached here; those
//! parts are ported already (T175, T183, T189) and wire in behind it when the player side is read.
use crate::week::matchday::{flagged, mark_played, Fixture};
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E679";
/// `DS:D075`: the byte that picks `10CA` over `0F06` for a flagged club.
pub const D075: usize = 0xD075;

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
        world.set_u8(
            Region::Clubs46,
            ptr + 1,
            // the record of club `b` at `D7C2 + 0x3E b - 7`: its byte +0x37 (the level)
            world.u8(Region::Clubs62, (62 * usize::from(b)).wrapping_sub(7)),
        );
    }
}

/// `1B55:265B(club)` (F204 item 2): `0xB1 - rec[0x33] + 0x10 - place`, the place the record's byte `+0x36` or, at 0, byte 5 of the first player.
fn value(world: &GuestWorld, club: u8) -> i32 {
    let at = 62 * (usize::from(club) - 1);
    let place = match world.u8(Region::Clubs62, at + 0x36) {
        0 => {
            let first = usize::from(world.u16(Region::Clubs62, at));
            world.u8(Region::Players8, 8 * first + 5)
        }
        p => p,
    };
    0xB1 - i32::from(world.u8(Region::Clubs62, at + 0x33)) + 0x10 - i32::from(place)
}

/// `1B55:4A8F(club, move)` (F186): the ratings of the club's first two staff entries become `clamp(rating + move, 1, 0xB0)`.
fn staff_move(world: &mut GuestWorld, club: u8, by: i32) {
    let at = 62 * (usize::from(club) - 1);
    for k in 0..2 {
        let entry = usize::from(world.u16(Region::Clubs62, at + 0x28 + 2 * k));
        if entry != 0 {
            let r = (i32::from(world.u8(Region::Dcc8, 4 * entry + 2)) + by).clamp(1, 0xB0);
            world.set_u8(Region::Dcc8, 4 * entry + 2, r as u8);
        }
    }
}

/// `1998:1126(club, opponent)` as far as read (F223): the two staff moves when the gate is open, then the player-side update, unread.
fn staff_moves(
    world: &mut GuestWorld,
    club: u8,
    opponent: u8,
    d086: u8,
    d087: u8,
    gate: u8,
    d075: u8,
) -> Result<(), Unported> {
    let m = i32::from(d086.abs_diff(d087));
    let trunc = |x: i32| x / 32; // `idiv` truncates toward 0, as Rust's `/`
    let mut home = trunc(value(world, opponent) - value(world, club));
    home += if d086 > d087 { m } else { -2 * m };
    let mut away = trunc(value(world, club) - value(world, opponent));
    away += if d087 > d086 { 2 * m } else { -m };
    if gate != 0 {
        staff_move(world, club, home);
        staff_move(world, opponent, away);
    }
    Err(Unported(if flagged(world, club, opponent) && d075 == 0 {
        "1998:10CA"
    } else {
        "1998:0F06"
    }))
}

/// What the match left in `DS:D086`/`D087` (the listed club's goals, the opponent's) and the gate `DS:D6DD`, `DS:D075`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Played {
    pub d086: u8,
    pub d087: u8,
    pub gate: u8,
    pub d075: u8,
}

/// `0AB9:E679` for one fixture, as far as findings read it.
pub fn post(world: &mut GuestWorld, fixture: &Fixture, played: &Played) -> Result<(), Unported> {
    let (club, week) = (fixture.club, fixture.week);
    let opponent = cal(world, club, week, 1);
    set_score(world, club, week, played.d086, played.d087);
    mark_played(world, week, club);
    best_and_worst(world, club, week, played.d086, played.d087, played.gate);
    staff_moves(
        world,
        club,
        opponent,
        played.d086,
        played.d087,
        played.gate,
        played.d075,
    )
}

/// The pipeline's step by itself: the result of a fixture needs the match's goals, which the hooks carry.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): none yet (the prefix of E679 is covered by the unit tests; its
/// differential waits for the player-side update to be read, F223 item 5).
pub fn diff(_input: &str) -> Option<String> {
    None
}
