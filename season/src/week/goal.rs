//! [confirmed: archaeology F325 (`0AB9:5083`), F340 (`67D0`), F284 (`1DB7`, `1D89`, `2CB4`, `5267`, `1D3A`), F353 (`52B6`), F287 item 6 (`4F95`), F338 (`A4F2`, `A23C`, `A34D`), F279 item 6 (`A3D6`, `A464`); the scorer pick is F329's, with `1B55:5C6E` (F189)]
//! A goal of the short form: the scorer's pick, the goal routine `5083`, and `52B6` after it.
//!
//! Not reproduced (screens and sound): `232A:022E`, `1998:01E0`.
use crate::week::computer_team;
use crate::week::match_play::event;
use crate::week::shown::strategy;
use crate::week::substitutions;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:5083";

const SCENE: usize = 0xCCEF;
const D056: usize = 0x0D56;
const D6E4: usize = 0xD6E4;
const ACTOR: usize = 0xD09F;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

fn record(index: usize) -> usize {
    (SCENE + 25 * index) & 0xFFFF
}

fn player(ds: &[u8], rec: usize) -> u16 {
    word(ds, rec + 0xE)
}

/// `1E9F(rec)`: the record's slot: its number, less 11 above 11.
fn slot(ds: &[u8], rec: usize) -> u8 {
    let n = ds[rec + 7];
    if n > 11 {
        n - 11
    } else {
        n
    }
}

/// `1CBB(rec)`: 1 for the records numbered below 12.
fn side_of(ds: &[u8], rec: usize) -> usize {
    usize::from(ds[rec + 7] < 12)
}

fn club_word(world: &GuestWorld, club: u8, k: usize) -> u16 {
    world.u16(
        Region::Clubs62,
        (62 * usize::from(club) + 2 * k).wrapping_sub(64) & 0xFFFF,
    )
}

fn p8(world: &GuestWorld, id: u16, k: usize) -> u8 {
    world.u8(Region::Players8, 8 * usize::from(id) + k)
}

/// The scorer's two counters: the word `+2` and the byte `+5` of the 15-byte row.
fn count_goal(world: &mut GuestWorld, id: u16) {
    let at = 15 * usize::from(id);
    let goals = world.u16(Region::Players15, at + 2).wrapping_add(1);
    world.set_u16(Region::Players15, at + 2, goals);
    let byte = world.u8(Region::Players15, at + 5).wrapping_add(1);
    world.set_u8(Region::Players15, at + 5, byte);
}

/// `0AB9:67D0(rec, flag, delta)`: the form moves by `delta` inside 1 ..= 255; with `flag`, the scene's copy `DS:D197` takes it, at most 0x20.
pub(crate) fn move_form(world: &mut GuestWorld, ds: &mut [u8], rec: usize, flag: bool, delta: i16) {
    let at = 15 * usize::from(player(ds, rec)) + 6;
    let form = i16::from(world.u8(Region::Players15, at) as i8).wrapping_add(delta);
    let form = form.clamp(1, 255) as u8;
    world.set_u8(Region::Players15, at, form);
    if flag {
        let copy = (form as i8).min(0x20) as u8;
        let index = 0xD197 + 0x14 * side_of(ds, rec) + usize::from(slot(ds, rec));
        ds[index & 0xFFFF] = copy;
    }
}

/// `0AB9:5083(side, actor, minute)`.
pub fn goal(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    side: u8,
    actor: u8,
    minute: u8,
) -> Result<(), Unported> {
    let rec = record(usize::from(actor));
    let who = player(ds, rec);
    // the listing reads `DS:D1CA` again at each use: a form write between can reach it
    let code = if ds[0xD1CA] != 0 { 0x27 } else { 0x26 };
    // `1DB7(code)`: the actor's and the secondary's slots, for the actor's side
    let event_side = usize::from(ds[ACTOR] < 12);
    let first = u16::from(slot(ds, record(usize::from(ds[ACTOR]))));
    let second = if ds[0xD0A0] > 0 {
        u16::from(slot(ds, record(usize::from(ds[0xD0A0]))))
    } else {
        0
    };
    event(world, ds, event_side, first, second, code);
    let counted = ds[0xD6DD] != 0;
    if code == 0x26 && counted && p8(world, who, 7) != 0 {
        count_goal(world, who);
    }
    if ds[0xD1CA] != 0 {
        move_form(world, ds, rec, true, -1);
    } else {
        let v = ds[0x0D1A + usize::from(p8(world, who, 6))] as i8;
        move_form(world, ds, rec, true, i16::from(v));
    }
    let other = usize::from(side == 0);
    let keeper = world.u16(
        Region::Clubs62,
        62 * usize::from(ds[D6E4 + 2 * other]).wrapping_sub(1) & 0xFFFF,
    );
    if counted && p8(world, keeper, 7) == 0 {
        count_goal(world, keeper);
    }
    let coin = rng.draw(world.image_mut(), 2, "0AB9:5190") == 1;
    let theirs = record(usize::from(ds[D056 + other]) + 1);
    move_form(world, ds, theirs, coin, -1);
    let kept = usize::from(side);
    let listed = if ds[0xD1CA] != 0 {
        usize::from(side == 0)
    } else {
        kept
    };
    if ds[0xD128 + listed] < 0xB {
        ds[0xD128 + listed] += 1;
    }
    let at = (0xD0E3 + 0x21 * listed + 3 * usize::from(ds[0xD128 + listed])) & 0xFFFF;
    let scorer = club_word(world, ds[D6E4 + 2 * kept], usize::from(slot(ds, rec)));
    set_word(ds, at, scorer);
    ds[at + 2] = minute;
    if ds[0xD0B7] != 0 || ds[0xD1CA] != 0 {
        ds[at + 2] = ds[at + 2].wrapping_add(0x80);
    }
    // `2CB4(side)`
    if ds[0xD1CA] == 0 && ds[0xD0B9] == 0 {
        let at = 0xD0D6 + 10 * listed;
        ds[at] = ds[at].wrapping_add(1);
    }
    Ok(())
}

/// `0AB9:4F95()` (F287 item 6).
fn restart(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    let actor = ds[ACTOR];
    if actor == 1 || actor == 0xC {
        let rec = record(usize::from(actor));
        // `1F5E`: the point of `+0xA` turned to the record's direction
        let d = crate::week::scene_codes::direction(ds, rec) as u8;
        ds[rec + 8] = ds[rec + 0xA].wrapping_mul(d);
        ds[rec + 9] = ds[rec + 0xB].wrapping_mul(d);
        let base = ds[D056 + usize::from(actor < 12)];
        let n = rng.draw(world.image_mut(), 10, "0AB9:4FD8") as u8;
        ds[ACTOR] = base.wrapping_add(n).wrapping_add(1);
        substitutions::available_actor(world, ds)?;
    }
    let rec = record(usize::from(ds[ACTOR]));
    if ds[0xD074] != 0 {
        ds[rec + 8] = ds[rec];
        ds[rec + 9] = ds[rec + 1];
        return Ok(());
    }
    // the watched match: an aim for the actor
    let coin = |world: &mut GuestWorld, rng: &mut GameRng| {
        usize::from(rng.draw(world.image_mut(), 2, "0AB9:500F") == 1)
    };
    if coin(world, rng) == 1 {
        let n = rng.draw(world.image_mut(), 25, "0AB9:5019") as u8;
        let d = crate::week::scene_codes::direction(ds, rec) as u8;
        ds[rec + 9] = n.wrapping_add(10).wrapping_mul(d);
        let step = ds[0xA338 + coin(world, rng)];
        ds[rec + 8] = step.wrapping_mul(7);
    } else {
        let d = crate::week::scene_codes::direction(ds, rec) as u8;
        ds[rec + 9] = d.wrapping_mul(36);
        let n = rng.draw(world.image_mut(), 5, "0AB9:5064") as u8;
        let step = ds[0xA338 + coin(world, rng)];
        ds[rec + 8] = step.wrapping_mul(n);
    }
    Ok(())
}

/// `0AB9:A34D`, `A3D6`, `A464`: `count` draws `random(range)`, each setting or clearing one of the club's strategy flags.
fn flags(world: &mut GuestWorld, rng: &mut GameRng, club: u8, count: usize, range: u16, set: bool) {
    let at = 62 * (usize::from(club) - 1) + 0x39;
    for _ in 0..count {
        let n = rng.draw(world.image_mut(), range, "0AB9:A387");
        let byte = world.u8(Region::Clubs62, at);
        let byte = if (1..=8).contains(&n) {
            if set {
                byte | 1 << (n - 1)
            } else {
                byte & !(1 << (n - 1))
            }
        } else {
            byte
        };
        world.set_u8(Region::Clubs62, at, byte);
    }
}

/// The flag 6 of the club's strategy byte, set or cleared.
fn flag_six(world: &mut GuestWorld, club: u8, set: bool) {
    let at = 62 * (usize::from(club) - 1) + 0x39;
    let byte = world.u8(Region::Clubs62, at);
    let byte = if set { byte | 0x20 } else { byte & !0x20 };
    world.set_u8(Region::Clubs62, at, byte);
}

/// `1998:0C23(club, the flags' byte)`.
fn apply_flags(world: &mut GuestWorld, club: u8) -> Result<(), Unported> {
    let byte = world.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x39);
    computer_team::set_strategy_byte(world, club, byte).map_err(Unported::from)
}

/// `0AB9:A4F2`: each computer side answers the score.
fn answer_score(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    let diff = ds[0xD0C4].wrapping_sub(ds[0xD0C5]) as i8;
    let margin = i16::from(diff).unsigned_abs();
    for side in 0..2usize {
        let club = ds[D6E4 + 2 * side];
        if club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1) {
            continue;
        }
        let above = ds[0xD0C4 + side] > ds[0xD0C4 + usize::from(side == 0)];
        if margin < 2 {
            strategy(world, ds, rng, side)?;
        } else if margin == 2 {
            // `A34D(side, flag)`: the flags are set when the side is not above
            strategy(world, ds, rng, side)?;
            flags(world, rng, club, 3, 6, !above);
            apply_flags(world, club)?;
        } else {
            let done = if above { 0xD0CE } else { 0xD0CC } + side;
            if ds[done] == 0 {
                flags(world, rng, club, 5, 5, !above);
                flag_six(world, club, !above);
                apply_flags(world, club)?;
                ds[done] = 1;
            }
        }
    }
    Ok(())
}

/// `0AB9:52B6()`.
pub fn after_goal(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
) -> Result<(), Unported> {
    ds[0xD0B8] = 1;
    for i in 1..=22usize {
        let rec = record(i);
        let v = word(ds, rec);
        set_word(ds, rec + 8, v);
    }
    let penalty = ds[0xD1CA] != 0;
    if ds[0xD0B9] != 0 {
        return Ok(());
    }
    // `5267`
    let actor_side = usize::from(ds[ACTOR] < 12);
    for i in 1..=22usize {
        let rec = record(i);
        let joins = side_of(ds, rec) == actor_side && i != 1 && i != 0xC;
        ds[rec + 0x13] = if joins { 6 } else { 0 };
    }
    restart(world, ds, rng)?;
    answer_score(world, ds, rng)?;
    for i in 1..=22usize {
        let rec = record(i);
        if crate::week::eligibility::cannot_play(world, player(ds, rec)) {
            continue;
        }
        let same = side_of(ds, rec) == usize::from(ds[ACTOR] < 12);
        let line = if !penalty && ds[0xD1CA] == 0 {
            usize::from(same)
        } else {
            usize::from(!same)
        };
        let delta = i16::from(ds[0xA338 + line] as i8);
        move_form(world, ds, rec, false, delta);
    }
    Ok(())
}
