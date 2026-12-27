//! [confirmed: archaeology F329 (`0AB9:DD02`, T334), with `D983` (F454), `50EB` (F09), `076D`, `01C5` and `78B7` (F447) read in the listing]
//! One step of a match with `DS:D074` set: `0AB9:DD02`, the goals the score still needs get their minutes, and the minute's chores.
//!
//! `D0B8` := 1, `D0B0` := 0; the counters of the two sides are the bytes `D0C5` and `D0C4`; `D086` := 0; `50EB(D6E6, 0, D29)`, `50EB(D6E4, 1, 0)`; `D983` with `DS:0CFE[D0AC == 0xF]` chances.
//! For each side whose target `D085 + i` is above its counter: the target drops by the counter, and each goal of both targets draws a minute `random(DS:0D00[D0AC == 0xF])`; a goal whose minute is the clock `D0B2` is played
//! (the scorer pick, `5C6E` and `5083`, `goal`; at most one in a step).
//! Then `D086` := the counters and `D0C4` its swap, the week's score byte, a fitness point off every available player when the clock `D0AE` is a multiple of 5 (`093F` for an unavailable one),
//! `DBC6` when `D6DD` and no goal (from the engine's generated code, `generated`), the substitution pass `6B2F` (when no goal) or `045C` and `52B6` (after one), and `78B7`: with no key pending (O10), `DB68` when `D1CC`.
//! Not reproduced (screens): `26C9:0A12`, `00D6`, `1998:02DF`, and `78B7`'s text.
use crate::week::eligibility::cannot_play;
use crate::week::fulltime;
use crate::week::generated;
use crate::week::goal;
use crate::week::headless::{chances, rate_side};
use crate::week::match_play::{drive, event};
use crate::week::pause::{line_up_screen, pause_prompt};
use crate::week::substitute;
use crate::week::substitutions;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:DD02";

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

/// The scorer of the side `other` (F329): a place drawn from the table `DS:0CDF` until its player can play, then `1B55:5C6E` (the slot of the player) and `5083`.
fn scorer(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    other: usize,
    minute: u8,
) -> Result<(), Unported> {
    let club = 62 * (usize::from(ds[0xD6E4 + 2 * other]).wrapping_sub(1));
    let squad = |world: &GuestWorld, k: usize| {
        world.u16(Region::Clubs62, (club + 2 * k).wrapping_sub(2) & 0xFFFF)
    };
    for _ in 0..0x1000 {
        let n = rng.draw(world.image_mut(), 0x1E, "0AB9:DE5C");
        let who = usize::from(ds[0x0CDF + usize::from(n)]);
        let id = squad(world, who);
        if cannot_play(world, id) {
            continue;
        }
        let place = (1..=20).find(|&k| squad(world, k) == id).unwrap_or(0) as u8;
        let actor = ds[0x0D56 + other].wrapping_add(place);
        ds[0xD09F] = actor;
        return goal::goal(world, ds, rng, other as u8, actor, minute);
    }
    Err(Unported("0AB9:DE55 (no scorer)"))
}

/// `0AB9:7B7B` (F279 item 3): one tick of the clock; true when the half or the match has ended.
///
/// Nothing while `D0B8` is 0; a pause `D0B0` counts down. `D0B9` is set when `D0AE + D0B4` is 0; else `D0AE` drops (`D0B4` once `D0AE` is 0) and `D0B2` rises below 0x80. `D0B0` := `D0D28`.
/// The end is `D0AE` = the signed byte `D0AC`, or `D0B9`: the event 0x3F (`D0B9`) or 0x40 (`1E14`), `CF51` := 0. The clock's display (`00D6`) and the whistle (`1998:01E0`, `00D6`) are not reproduced.
pub fn clock(world: &GuestWorld, ds: &mut [u8]) -> bool {
    if ds[0xD0B8] == 0 {
        return false;
    }
    let pause = word(ds, 0xD0B0);
    if pause > 0 {
        set_word(ds, 0xD0B0, pause - 1);
        return false;
    }
    let (left, added) = (word(ds, 0xD0AE), word(ds, 0xD0B4));
    ds[0xD0B9] = u8::from(left.wrapping_add(added) == 0);
    if ds[0xD0B9] == 0 {
        if left > 0 {
            set_word(ds, 0xD0AE, left - 1);
        } else {
            set_word(ds, 0xD0B4, added.wrapping_sub(1));
        }
        let elapsed = word(ds, 0xD0B2);
        if elapsed < 0x80 {
            set_word(ds, 0xD0B2, elapsed + 1);
        }
    }
    let length = u16::from(ds[0x0D28]);
    set_word(ds, 0xD0B0, length);
    let half = i32::from(ds[0xD0AC] as i8);
    if i32::from(word(ds, 0xD0AE)) != half && ds[0xD0B9] == 0 {
        return false;
    }
    let code = if ds[0xD0B9] != 0 { 0x3F } else { 0x40 };
    event(world, ds, 1, 0, 0, code);
    set_word(ds, 0xCF51, 0);
    true
}

/// The rule differential's entry (`tools/diff_rules.py`; the specs are `tools/diff/T174_dd02.py` and `T174_drive.py`, which name the payloads).
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    if ![
        "step", "drive", "after", "half", "tail", "pass", "close", "on", "dbc6", "best",
    ]
    .contains(&op)
    {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    const HEAD: usize = 4;
    let cells: usize = CELLS.iter().map(|&(_, len)| len).sum();
    // `dbc6` carries further cells after the players (`tools/diff/T174_dbc6.py`)
    let extra: usize = if op == "dbc6" || op == "best" {
        generated::EXTRA.iter().map(|&(_, len)| len).sum()
    } else {
        0
    };
    if n.len() != HEAD + cells + 4 + 22 * 23 + extra {
        return None;
    }
    let (seed, week) = (n[0] as u16, n[1] as u8);
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::for_differential()?);
    let mut m = Machine::load(exe, League::new(data).ok()?, save).ok()?;
    m.set_u16(0xA51C, seed);
    m.world.set_u8(Region::State, 0, week);
    for k in 0..2 {
        m.world.set_u8(Region::HumanClubs, k, n[2 + k] as u8);
    }
    let staff = &n[HEAD + cells..HEAD + cells + 4];
    let players = &n[HEAD + cells + 4..];
    let ids: Vec<usize> = (1..=11).chain(21..=31).collect();
    for (k, &id) in ids.iter().enumerate() {
        let rec = &players[23 * k..23 * k + 23];
        for i in 0..8 {
            m.world.set_u8(Region::Players8, 8 * id + i, rec[i] as u8);
        }
        for i in 0..15 {
            m.world
                .set_u8(Region::Players15, 15 * id + i, rec[8 + i] as u8);
        }
    }
    for (club, first, entries) in [(3usize, 1u16, (5u16, 6u16)), (9, 21, (7, 8))] {
        let at = 62 * (club - 1);
        for k in 0..11u16 {
            m.world
                .set_u16(Region::Clubs62, at + 2 * usize::from(k), first + k);
        }
        // the bench, words 12 ..= 16: the club's own reserves (12 .. 16, 32 .. 36), with the rows of five of the other side's players
        let (bench, like) = if club == 3 { (12u16, 27usize) } else { (32, 7) };
        for k in 0..5u16 {
            m.world
                .set_u16(Region::Clubs62, at + 22 + 2 * usize::from(k), bench + k);
            let (to, from) = (usize::from(bench + k), like + usize::from(k));
            for i in 0..8 {
                let v = m.world.u8(Region::Players8, 8 * from + i);
                let v = if i == 0 { club as u8 } else { v };
                m.world.set_u8(Region::Players8, 8 * to + i, v);
            }
            for i in 0..15 {
                let v = m.world.u8(Region::Players15, 15 * from + i);
                m.world.set_u8(Region::Players15, 15 * to + i, v);
            }
        }
        m.world.set_u16(Region::Clubs62, at + 0x28, entries.0);
        m.world.set_u16(Region::Clubs62, at + 0x2A, entries.1);
    }
    for (e, b2) in [5usize, 6, 7, 8].into_iter().zip(staff) {
        m.world.set_u8(Region::Dcc8, 4 * e + 2, *b2 as u8);
    }
    let mut ds = m.ds_image();
    let mut at = HEAD;
    for (lo, len) in CELLS {
        for k in 0..len {
            ds[lo + k] = n[at + k] as u8;
        }
        at += len;
    }
    if op == "dbc6" || op == "best" {
        let extra = &n[n.len() - extra..];
        return generated::diff(&mut m.world, &mut ds, op == "best", extra, &ids);
    }
    let mut rng = crate::guest_rng();
    let run = match op {
        "step" => step,
        "drive" => drive,
        "half" => |w: &mut GuestWorld, d: &mut [u8], r: &mut GameRng| fulltime::half_time(w, d, r),
        "tail" => |w: &mut GuestWorld, d: &mut [u8], _: &mut GameRng| fulltime::tail(w, d),
        "pass" => |w: &mut GuestWorld, d: &mut [u8], _: &mut GameRng| substitutions::pass(w, d),
        "on" => |w: &mut GuestWorld, d: &mut [u8], _: &mut GameRng| {
            let cell = usize::from(d[0xD09F]);
            let base = usize::from(d[0x0D56]);
            let side = usize::from(cell <= base || cell > base + 11);
            substitute::come_on(w, d, side, cell, 12 + (cell % 5) as u16)
        },
        "close" => |w: &mut GuestWorld, d: &mut [u8], _: &mut GameRng| {
            let index = usize::from(d[0xD09F]);
            substitute::close(w, d, index)
        },
        _ => goal::after_goal,
    };
    match run(&mut m.world, &mut ds, &mut rng) {
        Ok(()) => {}
        Err(Unported(addr)) => return Some(format!("unported {addr}")),
    }
    let mut out = Vec::new();
    for (lo, len) in [
        (0xD086usize, 2),
        (0xD0C4, 2),
        (0xD674, 16),
        (0xD0B0, 2),
        (0xD0B8, 1),
    ] {
        out.extend_from_slice(&ds[lo..lo + len]);
    }
    out.push(m.world.u8(
        Region::Clubs58,
        58 * (usize::from(ds[0xD6E6]) - 1) + usize::from(week) - 1,
    ));
    for i in 1..=22usize {
        out.extend_from_slice(&ds[0xCCEF + 25 * i..0xCCEF + 25 * i + 2]);
    }
    for &id in &ids {
        out.push(m.world.u8(Region::Players15, 15 * id + 8));
    }
    out.extend_from_slice(&m.world.u16(Region::Seed, 0).to_le_bytes());
    for (lo, len) in SCORED {
        out.extend_from_slice(&ds[lo..lo + len]);
    }
    for &id in &ids {
        out.extend((0..15).map(|k| m.world.u8(Region::Players15, 15 * id + k)));
    }
    for club in [3usize, 9] {
        out.extend((0..62).map(|k| m.world.u8(Region::Clubs62, 62 * (club - 1) + k)));
    }
    if op == "drive" {
        for (lo, len) in DRIVEN {
            out.extend_from_slice(&ds[lo..lo + len]);
        }
    }
    if ["pass", "close", "on"].contains(&op) {
        for id in (12..=16).chain(32..=36) {
            out.extend((0..8).map(|k| m.world.u8(Region::Players8, 8 * id + k)));
            out.extend((0..15).map(|k| m.world.u8(Region::Players15, 15 * id + k)));
        }
        for (lo, len) in [
            (0xD1C0usize, 4),
            (0x0380, 2),
            (0xA530, 56),
            (0xD6DE, 2),
            (0xD6E0, 2),
            (0xCF5E, 20),
        ] {
            out.extend_from_slice(&ds[lo..lo + len]);
        }
        out.extend_from_slice(&ds[0xD076..0xD076 + 14]);
        out.extend_from_slice(&ds[0xD146..0xD146 + 80]);
        out.push(ds[0xD0BA]);
    }
    if ["half", "tail", "pass", "close", "on"].contains(&op) {
        for &id in &ids {
            out.extend((0..8).map(|k| m.world.u8(Region::Players8, 8 * id + k)));
        }
        if !["pass", "close", "on"].contains(&op) {
            out.extend([
                ds[0xCF53], ds[0xD0BE], ds[0xD0BF], ds[0xD0BA], ds[0x0D18], ds[0x0D91],
            ]);
        }
    }
    Some(out.iter().map(|b| format!("{b:02x}")).collect())
}

/// The cells a goal and `52B6` write: the actor, the goal list and counts, the scene's copies, the strategy flags and the scene records.
const SCORED: [(usize, usize); 7] = [
    (0xD09F, 1),
    (0xD128, 2),
    (0xD0E3, 0x45),
    (0xD0D6, 20),
    (0xD197, 40),
    (0xD0CC, 4),
    (0xCCEF, 25 * 23),
];

/// The further cells `drive`'s answer carries: the clock's, `D0BA`, `CF53`, the events' `D146`, `D1C0`, `0380` and first records.
const DRIVEN: [(usize, usize); 11] = [
    (0xD0AE, 2),
    (0xD0B2, 2),
    (0xD0B4, 2),
    (0xD0B9, 2),
    (0xCF51, 2),
    (0xCF53, 1),
    (0xD09F, 1),
    (0xD146, 80),
    (0xD1C0, 4),
    (0x0380, 2),
    (0xA530, 56),
];

/// The data-segment cells the differential's payload carries, in its order.
const CELLS: [(usize, usize); 26] = [
    (0xD6E4, 4),
    (0x0D56, 2),
    (0x0D29, 1),
    (0xD0AC, 1),
    (0xD0AE, 2),
    (0xD0B2, 2),
    (0xD0B4, 2),
    (0xD0C4, 2),
    (0xD6DD, 1),
    (0xD6DE, 2),
    (0xD6E0, 2),
    (0xD6E2, 1),
    (0xD1CC, 1),
    (0xD074, 2),
    (0x0D32, 2),
    (0xD146, 80),
    (0xCCEF, 25 * 23),
    (0xD09F, 2),
    (0xD0B7, 1),
    (0xD0B9, 1),
    (0xD1CA, 1),
    (0xD0CC, 4),
    (0xD1CB, 1),
    (0xD0AD, 1),
    (0xD197, 40),
    (0xD0E3, 0x45),
];

/// `0AB9:DD02`.
pub fn step(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    ds[0xD0B8] = 1;
    set_word(ds, 0xD0B0, 0);
    let counters = [ds[0xD0C5], ds[0xD0C4]];
    set_word(ds, 0xD086, 0);
    let flag = ds[0x0D29] != 0;
    rate_side(world, ds, ds[0xD6E6], 0, flag)?;
    rate_side(world, ds, ds[0xD6E4], 1, false)?;
    let late = usize::from(ds[0xD0AC] == 0xF);
    chances(world, rng, ds, u16::from(ds[0x0CFE + late]));
    // at most one goal is played in a step
    let mut counters = counters;
    let mut scored = false;
    let mut minutes = [0u8; 11 * 2 + 256];
    for i in 1..=2usize {
        if ds[0xD085 + i] <= counters[i - 1] {
            continue;
        }
        ds[0xD085 + i] -= counters[i - 1];
        for k in 1..=2usize {
            for j in 1..=usize::from(ds[0xD085 + k]) {
                let bound = u16::from(ds[0x0D00 + late]);
                minutes[11 * k + j] = rng.draw(world.image_mut(), bound, "0AB9:DDE4") as u8;
            }
        }
        for k in 1..=2usize {
            for j in 1..=usize::from(ds[0xD085 + k]) {
                let minute = minutes[11 * k + j];
                if !scored && u16::from(minute) == word(ds, 0xD0B2) && counters[k - 1] < 0xF {
                    let other = usize::from(k == 1);
                    counters[k - 1] += 1;
                    scorer(world, ds, rng, other, minute)?;
                    scored = true;
                }
            }
        }
        if scored {
            break;
        }
    }
    set_word(ds, 0xD086, u16::from_le_bytes(counters));
    ds[0xD0C4] = counters[1];
    ds[0xD0C5] = counters[0];
    // `01C5`: the week's score byte of the side `D6E6`
    let week = usize::from(world.u8(Region::State, 0));
    let at = (58 * usize::from(word(ds, 0xD6E6)) + week).wrapping_sub(59);
    let byte = (counters[1] << 4).wrapping_add(counters[0]);
    world.set_u8(Region::Clubs58, at & 0xFFFF, byte);
    for i in 1..=22usize {
        let entry = 0xCCEF + 25 * i;
        let id = word(ds, entry + 0xE);
        if cannot_play(world, id) {
            // `1998:093F`: the record's first word takes `DS:0D32`; with `D074` clear it draws too (not ported)
            let v = word(ds, 0x0D32);
            set_word(ds, entry, v);
            if ds[0xD074] == 0 {
                return Err(Unported("1998:087B"));
            }
        } else if word(ds, 0xD0AE) % 5 == 0 {
            let at = 15 * usize::from(id) + 8;
            let fitness = world.u8(Region::Players15, at);
            if fitness as i8 > 1 {
                world.set_u8(Region::Players15, at, fitness - 1);
            }
        }
    }
    if ds[0xD6DD] != 0 && !scored {
        generated::extra_event(world, ds, rng)?;
    }
    if scored {
        // `1998:045C(0, 1)` (F383: the line-up screen's own writes), then `52B6`
        line_up_screen(ds);
        goal::after_goal(world, ds, rng)?;
    } else {
        substitutions::pass_live(world, ds, rng)?;
    }
    // `78B7`, no key pending (O10)
    if ds[0xD1CC] != 0 {
        pause_prompt(ds)?;
    }
    Ok(())
}
