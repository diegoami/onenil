//! [designed: T169, ported T184] The league matchday's tail: `0AB9:9840` (F199), the random bookings, sendings-off and
//! injuries of the computer clubs, with its victim chooser `973E`, the card setter `9804` and the injury `97E6` with `1998:1394`;
//! the card pass `1998:12BE` is [`crate::week::squad_pass::cards`] (T175). The dummy results of the 96 clubs without a league
//! (`ECE5-ED62`) are the matchday walk's (T170) and call [`crate::week::squad_pass`]'s pass.
//!
//! [designed] The cup tail `0AB9:E87A` stays `Unported`: it walks the list `DS:D4FC + i` of `DS:D686` entries, runtime cells of the
//! data segment that the save does not hold (F317 item 1: `E87A` writes no byte; `1B55:73D5` and `72D6` are F206's staff raise).
use crate::week::matchday::flagged;
use crate::week::squad_pass::cards;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T184";
/// The routine the first call reaches (the cup tail; the league events are [`events`]).
pub const ROUTINE: &str = "0AB9:E87A";

const CLUB_RECORD: usize = 62;
const CALENDAR: usize = 174;
const LEVELS: usize = 5;

/// `232A:00D5(n, set)`: the element `n` is the bit `n - 1`.
const fn bit(n: u8) -> u8 {
    1 << (n - 1)
}

/// `0AB9:973E` (F199 item 2): the victim of one random event of level `level` (1 ..= 5): a club of the level's 16 list places
/// (`DS:0BEF[level]` plus `random(16)`), none when the club is a human's or its match this week is the human's (`1998:1B99`), and
/// a squad word `random(10)` of its record (the slots 1 ..= 10, 0-based). Returns the player id, or 0 for none.
fn victim(world: &mut GuestWorld, rng: &mut GameRng, level: usize) -> Result<u16, Unported> {
    let first = world
        .ds(0xBEF + level, 1)
        .ok_or(Unported("DS:0BEF (no 1-0.EXE attached, or a short one)"))?[0];
    let place = usize::from(first) + rng.draw(world.image_mut(), 16, "0AB9:9752") as usize;
    // `DS:D7D5[place]`: the club list's 1-based place
    let club = world.u8(Region::TableOrder, place.wrapping_sub(1));
    if club == 0 || usize::from(club) > 176 {
        return Ok(0);
    }
    let humans = [
        world.u8(Region::HumanClubs, 0),
        world.u8(Region::HumanClubs, 1),
    ];
    if humans.contains(&club) {
        return Ok(0);
    }
    // [confirmed: 9779-97A3] `[DS:D7CA] + 0xAE club + 3 week - 0xB0`: the calendar byte +1 of this week
    let week = usize::from(world.u8(Region::State, 0));
    let at = CALENDAR * (usize::from(club) - 1) + 3 * week.wrapping_sub(1) + 1;
    let opponent = world.region(Region::Clubs174).get(at).copied().unwrap_or(0);
    if flagged(world, club, opponent) {
        return Ok(0);
    }
    let r = rng.draw(world.image_mut(), 10, "0AB9:97B3") as usize;
    Ok(world.u16(
        Region::Clubs62,
        CLUB_RECORD * (usize::from(club) - 1) + 2 * r,
    ))
}

/// `0AB9:9804(n)`: a card bit `n` (5 booked, 6 sent off) on the victim's `p15[0xB]`, then the card pass `12BE`.
fn card(world: &mut GuestWorld, rng: &mut GameRng, level: usize, n: u8) -> Result<(), Unported> {
    let id = victim(world, rng, level)?;
    if id != 0 {
        let at = 15 * usize::from(id) + 0xB;
        let b = world.u8(Region::Players15, at) | bit(n);
        world.set_u8(Region::Players15, at, cards(b));
    }
    Ok(())
}

/// `1B55:4E0C(id)` (F210): the byte from the age and `p8[5]`, as the season end's players read it.
fn hardness(world: &GuestWorld, id: u16) -> u8 {
    let p8 = |k: usize| world.u8(Region::Players8, 8 * usize::from(id) + k);
    let (age, d5) = (i32::from(p8(1)), i32::from(p8(5)));
    if age < 0x12 {
        (d5 - 1 - 3 * (0x12 - age)).max(0) as u8
    } else {
        (d5 as u8).wrapping_sub(p8(3) & 1)
    }
}

/// `0AB9:97E6`: an injury: the victim's fitness byte `p15[8]` is 0 and his injury counter `p15[0xE]` is `random(0x14 - 4E0C)`
/// (`1998:1394`).
fn injury(world: &mut GuestWorld, rng: &mut GameRng, level: usize) -> Result<(), Unported> {
    let id = victim(world, rng, level)?;
    if id != 0 {
        let base = 15 * usize::from(id);
        world.set_u8(Region::Players15, base + 8, 0);
        let n = 0x14u16.wrapping_sub(u16::from(hardness(world, id)));
        let v = rng.draw(world.image_mut(), n, "1998:13EE") as u8;
        world.set_u8(Region::Players15, base + 0xE, v);
    }
    Ok(())
}

/// `0AB9:9840` (F199 item 2): for the levels 1 ..= 5 and j = 1 ..= 4 a booking; for j = 1 an injury; for j < 3 a sending-off.
/// So per league week: up to 20 bookings, 10 sendings-off and 5 injuries over the computer clubs.
pub fn events(world: &mut GuestWorld, rng: &mut GameRng) -> Result<(), Unported> {
    for level in 1..=LEVELS {
        for j in 1..=4 {
            card(world, rng, level, 5)?;
            if j == 1 {
                injury(world, rng, level)?;
            }
            if j < 3 {
                card(world, rng, level, 6)?;
            }
        }
    }
    Ok(())
}

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

const IDS: usize = 20 * 176;
const EVENTS_BLOB: usize = 2 + 1 + 2 + 176 + 176 * 23 + 176 + 4 * IDS;

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// [designed: T237] The differential reads the data-segment tables from the player's own `1-0.EXE` in `.cache`
/// (`ONENIL_EXE` overrides), else the research listing (`Exe::for_differential`, differentials and tests only).
fn diff_exe() -> Option<std::sync::Arc<onenil_campaign::exe::Exe>> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<std::sync::Arc<onenil_campaign::exe::Exe>>> = OnceLock::new();
    EXE.get_or_init(|| onenil_campaign::exe::Exe::for_differential().map(std::sync::Arc::new))
        .clone()
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T184.py`): `events <hex>` runs `0AB9:9840`:
/// seed (2), the week, the two human clubs, the club list (176), per club its byte `+0x3A` and its first eleven squad words (23
/// bytes), per club the opponent byte of the week's calendar entry (176), per id the age, `p8[3]`, `p8[5]` and `p15[0xB]`; the
/// answer is the seed and a 32-bit FNV-1a of the 15-byte player records afterwards.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    match words.next()? {
        "events" => {}
        // the staff ratings' op (`0AB9:E679`'s `1998:1126`, F223) shares this task's spec
        "ratings" => return crate::week::staff_ratings::diff(input),
        _ => return None,
    }
    let hex = words.next()?;
    if hex.len() != 2 * EVENTS_BLOB {
        return None;
    }
    let b: Vec<u8> = (0..EVENTS_BLOB)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect::<Option<_>>()?;
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).ok()?)
        .ok()?
        .with_exe(diff_exe()?);
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[0], b[1]]));
    w.set_u8(Region::State, 0, b[2]);
    w.set_u8(Region::HumanClubs, 0, b[3]);
    w.set_u8(Region::HumanClubs, 1, b[4]);
    let mut at = 5;
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, b[at + i]);
    }
    at += 176;
    for c in 0..176 {
        w.set_u8(Region::Clubs62, CLUB_RECORD * c + 0x3A, b[at]);
        for k in 0..11 {
            w.set_u8(Region::Clubs62, CLUB_RECORD * c + 2 * k, b[at + 1 + 2 * k]);
            w.set_u8(
                Region::Clubs62,
                CLUB_RECORD * c + 2 * k + 1,
                b[at + 2 + 2 * k],
            );
        }
        at += 23;
    }
    let week = usize::from(b[2]);
    for c in 0..176 {
        let to = CALENDAR * c + 3 * week.wrapping_sub(1) + 1;
        if let Some(slot) = w.region_mut(Region::Clubs174).get_mut(to) {
            *slot = b[at + c];
        }
    }
    at += 176;
    for id in 1..=IDS {
        let r = at + 4 * (id - 1);
        w.set_u8(Region::Players8, 8 * id + 1, b[r]);
        w.set_u8(Region::Players8, 8 * id + 3, b[r + 1]);
        w.set_u8(Region::Players8, 8 * id + 5, b[r + 2]);
        w.set_u8(Region::Players15, 15 * id + 0xB, b[r + 3]);
    }
    let mut rng = crate::guest_rng();
    events(&mut w, &mut rng).ok()?;
    Some(format!(
        "{} {}",
        w.u16(Region::Seed, 0),
        fnv(&w.region(Region::Players15)[..15 * (IDS + 1)])
    ))
}
