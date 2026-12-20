//! [confirmed: archaeology F196 items 1-5, F07 item 2, F09 items 1-2; the listing `seg_0AB9_22.asm` E8F3-EAB3, `seg_0AB9_20.asm` D904-DA3E,
//! `seg_1B55_08.asm` 50EB-5281, `seg_1B55_07.asm` 4A37-4A8C] `0AB9:E8F3(frame)`: a fixture played headless (the computer clubs' matches).
//! 1. `50EB` twice: the four values of each side (D674 + 4 k + 2 s: goalkeeper, defence, midfield, attack) from the club's first eleven;
//! 2. `D983(8)`: eight chances for each side, three contests each (F07 item 2), the goals `DS:D086 + s`;
//! 3. the shave (F196 item 3), the score byte (`232A:01C5`);
//! 4. when the listed club's status nibble is 1 and the match needs a decider (`D904`): `D983(3)`, the score byte again and, if still level, a
//!    coin (`24BC:0D1C(2)`) gives the calendar status nibble 8 to one side.
//!
//! [designed: T171] `D904`'s two-legged test `1B55:1A1C` (kinds other than 3, 4 and the 6/7 finals) is not read by any finding (F196 item 5): a
//! match that reaches it stops with `Unported("1B55:1A1C")`, before anything changes. The tables `DS:12BE` (the position class), `12CC` (the home
//! divisors) are read from the player's executable (T237); `4B4A` is T172's `Squad::value` (mode 0).
use crate::week::computer_team::load_squad;
use crate::week::matchday::Fixture;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T171";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E8F3";
/// The routine no finding reads.
pub const DECIDER: &str = "1B55:1A1C";

/// `DS:D674 + 4 k + 2 s`: value `k` (0 goalkeeper, 1 defence, 2 midfield, 3 attack) of side `s`.
pub const VALUES: usize = 0xD674;
/// `DS:D086 + s`: the goals of side `s`.
pub const GOALS: usize = 0xD086;

fn cal(world: &GuestWorld, club: u8, week: u8, k: usize) -> u8 {
    world.u8(
        Region::Clubs174,
        174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + k,
    )
}

fn value_at(k: usize, side: usize) -> usize {
    VALUES + 4 * k + 2 * side
}

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at], ds[at + 1]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    ds[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

/// `1B55:4A37(club)` (F09 item 2): 16 plus the first staff entry's byte +2 shifted right 5 and the second's shifted right 4.
fn bonus(world: &GuestWorld, club: u8) -> u16 {
    let at = 62 * (usize::from(club) - 1);
    let staff = |k: usize| {
        let entry = usize::from(world.u16(Region::Clubs62, at + k));
        u16::from(world.u8(Region::Dcc8, 4 * entry + 2))
    };
    16 + (staff(0x28) >> 5) + (staff(0x2A) >> 4)
}

/// `1B55:50EB(club, side, flag)` (F09 items 1-2): the side's four values from the club's eleven.
fn rate_side(
    world: &GuestWorld,
    ds: &mut [u8],
    club: u8,
    side: usize,
    flag: bool,
) -> Result<(), Unported> {
    let none = Unported("DS:12BE tables of 1B55:50EB (no 1-0.EXE attached, or a short one)");
    let squad = load_squad(world, club).map_err(|e| Unported::from(e))?;
    let bonus = bonus(world, club);
    for k in 0..4 {
        set_word(ds, value_at(k, side), 0);
    }
    for slot in 1..=11usize {
        let id = squad.slots[slot - 1];
        if id == 0 {
            continue;
        }
        let mut w = squad.value(id, 0) as u16;
        if w != 0 {
            w = w.wrapping_add(bonus);
        }
        let class = usize::from(
            world
                .ds(0x12BE + usize::from(squad.p8(id)[6]), 1)
                .ok_or(none)?[0],
        );
        let mut add = |k: usize, v: u16| {
            let at = value_at(k, side);
            let n = word(ds, at).wrapping_add(v);
            set_word(ds, at, n);
        };
        if class < 4 {
            add(class, w);
        } else {
            let half = w >> 1;
            add(class.wrapping_sub(3), half);
            add(class.wrapping_sub(2), half);
        }
    }
    if flag {
        let level = world.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x37);
        let divisor = u16::from(world.ds(0x12CC + usize::from(level == 0), 1).ok_or(none)?[0]);
        for k in 0..4 {
            let at = value_at(k, side);
            let v = word(ds, at);
            set_word(ds, at, v.wrapping_add(v.checked_div(divisor).ok_or(none)?));
        }
    }
    Ok(())
}

/// `0AB9:D983(k)` (F07 item 2): `k` chances for each side, three contests each; `DS:D086 + s` gains 1 for three won.
fn chances(world: &mut GuestWorld, rng: &mut GameRng, ds: &mut [u8], k: u16) {
    let sites = [
        ("0AB9:D9BD", "0AB9:D9CC"),
        ("0AB9:D9E4", "0AB9:D9F3"),
        ("0AB9:DA0B", "0AB9:DA1A"),
    ];
    for _ in 0..k {
        for s in 0..2usize {
            // (the opponent's value, the side's value) of the three contests: midfield/midfield, defence/attack, goalkeeper/attack
            let contests = [(2, 2), (1, 3), (0, 3)];
            let mut won = true;
            for (n, &(against, own)) in contests.iter().enumerate() {
                let a = rng.draw(
                    world.image_mut(),
                    word(ds, value_at(against, 1 - s)),
                    sites[n].0,
                );
                let b = rng.draw(world.image_mut(), word(ds, value_at(own, s)), sites[n].1);
                if b <= a {
                    won = false;
                    break;
                }
            }
            if won {
                ds[GOALS + s] = ds[GOALS + s].wrapping_add(1);
            }
        }
    }
}

fn set_score(world: &mut GuestWorld, club: u8, week: u8, ds: &[u8]) {
    let byte = (ds[GOALS] & 0xF) | (ds[GOALS + 1] << 4);
    world.set_u8(
        Region::Clubs58,
        58 * (usize::from(club) - 1) + usize::from(week) - 1,
        byte,
    );
}

/// `0AB9:D904(club, week)` (F196 item 5): does the match need a decider? `Err` for the unread two-legged test.
fn needs_decider(world: &GuestWorld, club: u8, week: u8) -> Result<bool, Unported> {
    let kind = cal(world, club, week, 0);
    if matches!(kind, 3 | 4) || (kind == 6 && week == 0x39) || (kind == 7 && week == 0x30) {
        // `1B55:17C2`: the unpacked score byte has equal nibbles
        let score = world.u8(
            Region::Clubs58,
            58 * (usize::from(club) - 1) + usize::from(week) - 1,
        );
        return Ok(score & 0xF == score >> 4);
    }
    Err(Unported(DECIDER))
}

/// `0AB9:E8F3` for one fixture, on the machine's data segment.
pub fn play(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    fixture: &Fixture,
) -> Result<(), Unported> {
    let (club, week) = (fixture.club, fixture.week);
    let (opponent, venue, status) = (
        cal(world, club, week, 1),
        cal(world, club, week, 2) & 0xF,
        cal(world, club, week, 2) >> 4,
    );
    // the decider's test is read before anything changes: the unread branch stops the match first
    if status == 1 {
        needs_decider(world, club, week)?;
    }
    rate_side(world, ds, club, 0, venue == 1)?;
    rate_side(world, ds, opponent, 1, false)?;
    chances(world, rng, ds, 8);
    let level = |c: u8| world.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x37);
    if level(club) == 0 && level(opponent) == 0 && ds[GOALS] > 1 && ds[GOALS + 1] > 1 {
        ds[GOALS] -= 1;
        ds[GOALS + 1] -= 1;
    }
    set_score(world, club, week, ds);
    if status != 1 || !needs_decider(world, club, week)? {
        return Ok(());
    }
    chances(world, rng, ds, 3);
    set_score(world, club, week, ds);
    if !needs_decider(world, club, week)? {
        return Ok(());
    }
    // `24BC:0D1C(2)` is the runtime's 0-based Random: the draw's value 2 is its 1
    let first = rng.draw(world.image_mut(), 2, "0AB9:EA63") == 2;
    let winner = if first { club } else { opponent };
    let at = 174 * (usize::from(winner) - 1) + 3 * (usize::from(week) - 1) + 2;
    let b = world.u8(Region::Clubs174, at);
    world.set_u8(Region::Clubs174, at, (b & 0xF) + 0x80);
    Ok(())
}

/// The pipeline's step by itself: a fixture is played through the machine's hooks.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the spec is `tools/diff/T171.py` (to come).
pub fn diff(_input: &str) -> Option<String> {
    None
}
