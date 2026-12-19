//! [designed: T189, 2026-12-19] The European Cup's groups (F197, F198): the group draw `06E8:120B` (week 22), the group matches' table rows `1B55:24C3`, the sort of the table order
//! `01EF:41EC` (T188's `european::sort_groups`, called here in the group weeks: `4ACD`, `1B55:1798`), the final's draw and the group payments `06E8:117C` (week 53), with the tail
//! of `06E8:1384` (the draw screen, skipped, and the human managers' prize `34B1`). Read from the listing (`seg_06E8_02.asm` 117C-14E3, `seg_1B55_04.asm` 24C3, `seg_01EF_07.asm` 4B6C-4B7E,
//! `seg_1B55_03.asm` 1798). The draws go through the game's stream (`06E8:129E`); `3B99`, `4B1C` and `34B1` are T188's (`European`).
//!
//! The planning of this task kept the final `117C` unported (A5); F198 reads it (items 4, 5) and the differential runs it from the listing, so it is ported.
use crate::week::european::{sort_groups, European};
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T189";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:117C";

/// [designed: T237, CLAUDE.md rule 17] `DS:0327[4 i + j]` (i, j = 1 ..= 4): the match number of the home club i
/// against j in a group (0 on the diagonal), and `DS:A25B[1 ..= 6]`: the week of a group match number
/// [confirmed: F197 item 3], read from the player's own `1-0.EXE`: the 16 match numbers (row by row) and the
/// six weeks.
fn group_tables(w: &GuestWorld) -> Result<(&[u8], &[u8]), Unported> {
    match (w.ds(0x032C, 16), w.ds(0xA25C, 6)) {
        (Some(m), Some(k)) => Ok((m, k)),
        _ => Err(Unported(
            "DS:0327 tables of 06E8:117C (no 1-0.EXE attached, or a short one)",
        )),
    }
}

fn dca6(w: &GuestWorld, i: usize) -> u8 {
    w.u8(Region::Dca6, i - 1)
}

/// `06E8:120B` and the tail of `06E8:1384(0x1B, 6)`: the eight winners of the second round (the calendar entries of week 20 of kind 6 that pass `1ADA(20, 22)`, in list order) are
/// shuffled into `DS:DCA6` (`random(i)` swaps for `i` = 8 ..= 2), the group matches are written (two groups of four, every ordered pair once), each club is paid 4, the human
/// managers drawn in are paid the cup's prize. Stops before changing anything unless exactly eight clubs qualify.
pub fn group_draw(eu: &mut European) -> Result<(), Unported> {
    let winners: Vec<u8> = (1..=176usize)
        .map(|i| eu.world.u8(Region::TableOrder, i - 1))
        .filter(|&c| {
            c != 0
                && eu
                    .world
                    .u8(Region::Clubs174, 174 * (usize::from(c) - 1) + 3 * 19 + 1)
                    != 0
                && eu
                    .world
                    .u8(Region::Clubs174, 174 * (usize::from(c) - 1) + 3 * 19)
                    == 6
                && eu.advances(c, 0x14, 0x16)
        })
        .collect();
    if winners.len() != 8 {
        return Err(Unported("06E8:120B"));
    }
    for i in 0..8 {
        eu.world.set_u8(Region::Dcae, i, i as u8 + 1);
        eu.world.set_u8(Region::Dca6, i, winners[i]);
    }
    for i in (2..=8u16).rev() {
        let r = eu.rng.draw(eu.world.image_mut(), i, "06E8:129E");
        let (a, b) = (
            eu.world.u8(Region::Dca6, usize::from(r) - 1),
            eu.world.u8(Region::Dca6, usize::from(i) - 1),
        );
        eu.world.set_u8(Region::Dca6, usize::from(r) - 1, b);
        eu.world.set_u8(Region::Dca6, usize::from(i) - 1, a);
    }
    let (matches, weeks) = group_tables(eu.world)?;
    let (matches, weeks) = (matches.to_vec(), weeks.to_vec());
    for i in 0..4 {
        for j in 0..4 {
            let m = matches[4 * i + j];
            if m == 0 {
                continue;
            }
            let week = *weeks
                .get(usize::from(m) - 1)
                .ok_or(Unported("DS:A25B (a match number above 6)"))?;
            let (a, b) = (dca6(eu.world, i + 1), dca6(eu.world, j + 1));
            eu.write_pair(0, 6, week, a, b);
            let (a, b) = (dca6(eu.world, i + 5), dca6(eu.world, j + 5));
            eu.write_pair(0, 6, week, a, b);
        }
    }
    for i in 1..=8 {
        let c = dca6(eu.world, i);
        eu.pay(c, 4);
    }
    managers_prize(eu, 0x1B);
    Ok(())
}

/// The tail of `06E8:1384(week, 6)`: the human managers' prize.
fn managers_prize(eu: &mut European, week: u8) {
    for m in 1..=usize::from(eu.world.u8(Region::State, 3)) {
        eu.prize(m, week, 6);
    }
}

/// `06E8:117C` and the tail of `06E8:1384(0x39, 6)`: the first of each group (`DCAE` positions 1 and 5) meet in week 57 (one match on neutral ground, status 1), the pair is noted in
/// the game record (`State +9, +10`), each group club is paid twice its points, the human managers drawn in are paid the cup's prize.
pub fn final_draw(eu: &mut European) -> Result<(), Unported> {
    let first = |w: &GuestWorld, k: usize| {
        let pos = usize::from(w.u8(Region::Dcae, k));
        if pos == 0 {
            0
        } else {
            w.u8(Region::Dca6, pos - 1)
        }
    };
    let (a, b) = (first(eu.world, 0), first(eu.world, 4));
    if a == 0 || b == 0 {
        // no group table yet: the original writes the calendar before the first club
        return Err(Unported("06E8:117C"));
    }
    eu.write_pair(1, 6, 0x39, a, b);
    eu.world.set_u8(Region::State, 9, a);
    eu.world.set_u8(Region::State, 10, b);
    for i in 1..=8usize {
        let pos = usize::from(eu.world.u8(Region::Dcae, i - 1));
        if pos == 0 {
            continue;
        }
        let club = eu.world.u8(Region::Dca6, pos - 1);
        let points = eu.world.u8(Region::Dcb6, 12 * (pos - 1) + 1);
        eu.pay(club, points.wrapping_shl(1));
    }
    managers_prize(eu, 0x39);
    Ok(())
}

/// `1B55:24C3(club, week)`: the home club's group match of the week into the table rows `[DS:DCB6]` (12 bytes: played, points, home wins, away wins, home draws, away draws, home
/// losses, away losses, goals for, goals against) of the club and its opponent, by their positions in `DS:DCA6`; a win is two points. Stops if a club is not in a group.
pub fn group_result(world: &mut GuestWorld, home: u8, week: u8) -> Result<(), Unported> {
    let at = 174 * (usize::from(home) - 1) + 3 * (usize::from(week) - 1);
    let opponent = world.u8(Region::Clubs174, at + 1);
    let s = world.u8(
        Region::Clubs58,
        58 * (usize::from(home) - 1) + usize::from(week) - 1,
    );
    let (gf, ga) = (u16::from(s & 0xF), u16::from(s >> 4));
    let position = |w: &GuestWorld, club: u8| (1..=8usize).rev().find(|&i| dca6(w, i) == club);
    let (a, b) = match (position(world, home), position(world, opponent)) {
        (Some(a), Some(b)) => ((a - 1) * 12, (b - 1) * 12),
        _ => return Err(Unported("1B55:24C3")),
    };
    let bump =
        |w: &mut GuestWorld, row: usize, k: usize, by: u8| w.add_u8(Region::Dcb6, row + k, by);
    let word = |w: &mut GuestWorld, row: usize, k: usize, by: u16| {
        let v = w.u16(Region::Dcb6, row + k).wrapping_add(by);
        w.set_u16(Region::Dcb6, row + k, v);
    };
    bump(world, a, 0, 1);
    bump(world, b, 0, 1);
    word(world, a, 8, gf);
    word(world, b, 10, gf);
    word(world, a, 10, ga);
    word(world, b, 8, ga);
    if gf > ga {
        bump(world, a, 2, 1);
        bump(world, a, 1, 2);
        bump(world, b, 7, 1);
    } else if gf == ga {
        bump(world, a, 4, 1);
        bump(world, a, 1, 1);
        bump(world, b, 5, 1);
        bump(world, b, 1, 1);
    } else {
        bump(world, a, 6, 1);
        bump(world, b, 3, 1);
        bump(world, b, 1, 2);
    }
    Ok(())
}

/// `1B55:1798(week)`: a European week of the group stage (kind 5, above week 22 and below 57: the weeks 27, 33, 39, 43, 48 and 53).
pub fn is_group_week(world: &GuestWorld, week: u8) -> bool {
    super::schedule_kind(world, week) == Some(5) && week > 0x16 && week < 0x39
}

/// The group parts of a week: the sort of the group table in the group weeks (`4ACD`), the group draw in week 22 (inside `01EF:4A8F(0x1B, 1)`) and the final's draw in week 53.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let week = world.u8(Region::State, 0);
    match week {
        22 => group_draw(&mut European::new(world, rng)?),
        w if is_group_week(world, w) => {
            // `4ACD` sorts the table at the end of the matchday (step 3); the final's draw (step 4, week 53) reads the sorted order
            sort_groups(world);
            if w == 53 {
                return final_draw(&mut European::new(world, rng)?);
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// [designed: T237] The differential reads the data-segment bytes from the player's own `1-0.EXE` in
/// `.cache` (`ONENIL_EXE` overrides); without it the differential answers nothing.
fn diff_exe() -> Option<std::sync::Arc<onenil_campaign::exe::Exe>> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<std::sync::Arc<onenil_campaign::exe::Exe>>> = OnceLock::new();
    EXE.get_or_init(|| {
        let path = std::env::var_os("ONENIL_EXE")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                // beside the crate, or (a copy of the crate under a temporary directory) from the cwd up
                let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                let cwd = std::env::current_dir().ok()?;
                [here]
                    .into_iter()
                    .chain(cwd.ancestors().map(std::path::Path::to_path_buf))
                    .map(|d| d.join(".cache/One-Nil96/1-0.EXE"))
                    .find(|p| p.exists())
            })?;
        onenil_campaign::exe::Exe::load(path)
            .ok()
            .map(std::sync::Arc::new)
    })
    .clone()
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T189.py`): `draw|final <hex>` run `06E8:1384(0x1B, 6)` and `06E8:1384(0x39, 6)` on T188's blob
/// followed by `DS:DCA6` (8), `DS:DCAE` (8) and the rows `[DS:DCB6]` (96); `result <club> <week> <hex>` runs `1B55:24C3`.
pub fn diff(input: &str) -> Option<String> {
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let (club, week) = if op == "result" {
        (words.next()?.parse().ok()?, words.next()?.parse().ok()?)
    } else {
        (0u8, 0u8)
    };
    let hex = words.next()?;
    let n = crate::week::european::DIFF_BLOB + 8 + 8 + 96;
    if hex.len() != 2 * n {
        return None;
    }
    let b: Vec<u8> = (0..n)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect::<Option<_>>()?;
    let k = crate::week::european::DIFF_BLOB;
    let mut w = crate::week::european::diff_world(&b[..k])?.with_exe(diff_exe()?);
    w.region_mut(Region::Dca6)[..8].copy_from_slice(&b[k..k + 8]);
    w.region_mut(Region::Dcae)[..8].copy_from_slice(&b[k + 8..k + 16]);
    w.region_mut(Region::Dcb6)[..96].copy_from_slice(&b[k + 16..]);
    let mut rng = crate::guest_rng();
    match op {
        "draw" => group_draw(&mut European::new(&mut w, &mut rng).ok()?).ok()?,
        "final" => final_draw(&mut European::new(&mut w, &mut rng).ok()?).ok()?,
        "result" => group_result(&mut w, club, week).ok()?,
        _ => return None,
    }
    let mut all = w.region(Region::State)[..16].to_vec();
    all.extend_from_slice(&w.region(Region::Clubs62)[..48 * 62]);
    all.extend_from_slice(&w.region(Region::Clubs174)[..48 * 174]);
    all.extend_from_slice(&w.region(Region::Dcc8)[..256]);
    all.extend_from_slice(&w.region(Region::Managers)[..188]);
    all.extend_from_slice(&w.region(Region::Dca6)[..8]);
    all.extend_from_slice(&w.region(Region::Dcae)[..8]);
    all.extend_from_slice(&w.region(Region::Dcb6)[..96]);
    let h = all.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    Some(format!("{} {}", w.u16(Region::Seed, 0), h))
}
