//! [confirmed: archaeology F328 (`0AB9:1539`, T333), F374 (`1455`, T379), F370 (`1AE2`, T375), F334 (`9F6E`, `577F` is F284 item 6), F366 (`13B8`), F212/F214 (`1B55:4EBF`), the listing `seg_0AB9_14.asm` 8973-89FF
//! for `8973`] The per-team set-up loop `0AB9:1539()`, for each team `t` = 0, 1 (the club is the word `DS:D6E4 + 2 t`, its *pick* the word `DS:CF5E + 10 t`):
//! 1. a human club (`1B55:0E7A`) with `DS:0D18` non-zero: the pick is renewed when `4F89(pick)` is non-zero or `577F(t, 1)` is above 11, by `B6BD(t, 1)` (F357, `pick_menu`);
//! 2. any other case: a computer club gets `pick := 13B8(t)` (the available player of the eleven with the largest `4EBF`, the last kept on a tie); then for both `1455(t, DS:09F6[k], k)`, k = 2 ..= 5;
//! 3. for the 11 entries `DS:CCEF + 25 (DS:0D56[t] + k)`: byte `+0x12` += 2 * `4EBF(pick)`.
//!
//! [designed] The tables are read from the data segment slice (rule 17). `1AE2`'s base word when the player's byte `p15[6]` is 0x20 or more and `DS:D1CE[p8[0] == D6E6]` is 0 is a local nothing has set: it takes what `1455`'s path leaves there (F544).
use crate::week::eligibility::cannot_play;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:1539";

const SCENE: usize = 0xCCEF;
const D6E4: usize = 0xD6E4;
const D0D56: usize = 0x0D56;
const CACHE: usize = 0xCF5C;
const PICK: usize = 0xCF5E;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

fn entry(index: usize) -> usize {
    (SCENE + 25 * index) & 0xFFFF
}

fn p8(world: &GuestWorld, id: u16, k: usize) -> u8 {
    world.u8(Region::Players8, 8 * usize::from(id) + k)
}

fn p15(world: &GuestWorld, id: u16, k: usize) -> u8 {
    world.u8(Region::Players15, 15 * usize::from(id) + k)
}

/// `1B55:4EBF(id)` (F212, F214): `(p8[3] - p8[5])` remainder 8 (signed, as a word), shifted right once below the age 0x15.
pub fn leadership(world: &GuestWorld, id: u16) -> u16 {
    let diff = i32::from(p8(world, id, 3)) - i32::from(p8(world, id, 5));
    let rem = (diff % 8) as i16 as u16;
    if p8(world, id, 1) < 0x15 {
        rem >> 1
    } else {
        rem
    }
}

/// `0AB9:13B8(side)` (F366): the available player among the club's first eleven whose leadership word exceeds the kept one (`cdq`-extended, so a kept word of 0x8000 or more is negative; the new word is zero-extended).
fn best_player(world: &GuestWorld, ds: &[u8], side: usize) -> Result<u16, Unported> {
    let club = usize::from(ds[D6E4 + 2 * side]);
    if club == 0 || club > 176 {
        return Err(Unported("0AB9:13B8 (no club)"));
    }
    let (mut best, mut kept) = (0xFFFFu16, None);
    for k in 1..=11 {
        let id = world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (k - 1));
        if cannot_play(world, id) {
            continue;
        }
        let v = leadership(world, id);
        // 13B8's compare: `cdq` sign-extends the kept value, the new one is zero-extended (a remainder below 0 is a large word)
        if i32::from(best as i16) < i32::from(v) {
            best = v;
            kept = Some(id);
        }
    }
    kept.ok_or(Unported("0AB9:13B8 (no available player: a stack word)"))
}

/// `0AB9:8973(id)` (the listing): the last index 1 ..= 11 of the player's club's squad holding the id, plus `DS:0D56[club == D6E6]`; 0 when none.
fn slot_of(world: &GuestWorld, ds: &[u8], id: u16) -> u16 {
    let club = usize::from(p8(world, id, 0));
    if club == 0 || club > 176 {
        return 0;
    }
    let mut found = 0u16;
    for k in 1..=11usize {
        if world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (k - 1)) == id {
            found = k as u16;
        }
    }
    if found != 0 {
        let second = usize::from(usize::from(p8(world, id, 0)) == usize::from(word(ds, 0xD6E6)));
        found += u16::from(ds[D0D56 + second]);
    }
    found
}

/// `0AB9:9F6E(id, k)` (F334).
fn role_weight(world: &GuestWorld, ds: &[u8], id: u16, k: u16) -> u16 {
    let t1 =
        usize::from(ds[(0x957D + 22 * usize::from(p8(world, id, 7)) + usize::from(k)) & 0xFFFF]);
    let t2 = u16::from(ds[(0x96B1 + 22 * usize::from(p8(world, id, 5)) + t1) & 0xFFFF]);
    t2.wrapping_mul(u16::from(p8(world, id, 4)) + 1) >> 5
}

/// [designed: F544] The first call's unset word is the club table's segment `DS:D7C4`, which depends on where DOS loaded
/// the program: this is its value in archaeology's harness (24,776), taken where the machine holds no pointer there.
const CLUB_SEGMENT: u16 = 0x60C8;

/// `1AE2`'s `[BP-6]`: `9F6E` of the player for the number, halved when the record's `+0x16` is set.
fn weighted(world: &GuestWorld, ds: &[u8], number: u16, rec: usize) -> u16 {
    let v = role_weight(world, ds, word(ds, rec + 0xE), number);
    if ds[rec + 0x16] != 0 {
        v >> 1
    } else {
        v
    }
}

/// `0AB9:1AE2(number, entry)` (F370): the entry's player rated for the number. `unset` is the value the stack holds
/// where the routine adds to a local nothing has set (F544): the caller's to say.
fn rate(world: &GuestWorld, ds: &[u8], number: u16, rec: usize, unset: u16) -> u16 {
    let id = word(ds, rec + 0xE);
    let f6 = p15(world, id, 6) as i8;
    let mut t: i32 = if f6 < 0x20 {
        i32::from(f6) + 1
    } else {
        let which = usize::from(usize::from(p8(world, id, 0)) == usize::from(word(ds, 0xD6E6)));
        if ds[0xD1CE + which] == 0 {
            i32::from(unset) + 0x20
        } else {
            0
        }
    };
    t += if number >= 0x15 {
        0x20
    } else {
        i32::from(p15(world, id, 8) as i8)
    };
    let v = weighted(world, ds, number, rec);
    let mut t = ((((t as u16).wrapping_mul(v)) >> 8).wrapping_add(v >> 2)) as i16;
    if ds[0x09FB + usize::from(number)] != 0 {
        t = t.wrapping_add(i16::from(ds[rec + 0x12]));
    }
    if ds[rec + 7] < 12 && ds[0x0D29] != 0 {
        t = t.wrapping_add(((t as u16) >> 4) as i16);
    }
    if t < 1 {
        1
    } else {
        t as u16
    }
}

/// `0AB9:1455(side, number, role)` (F374): the cache word `DS:CF5C + 10 side + 2 role` takes the available player of the side with the highest rating.
fn best_of_role(
    world: &GuestWorld,
    ds: &mut [u8],
    side: usize,
    number: u16,
    role: usize,
) -> Result<(), Unported> {
    let cell = CACHE + 10 * side + 2 * role;
    set_word(ds, cell, 0);
    let start = usize::from(ds[0x09F6 + usize::from(role == 5)]) + 1;
    if start > 11 {
        return Ok(());
    }
    for k in start..=11 {
        let rec = entry(usize::from(ds[D0D56 + side]) + k);
        let id = word(ds, rec + 0xE);
        if cannot_play(world, id) {
            continue;
        }
        let cached = word(ds, cell);
        let take = if cached == 0 {
            true
        } else {
            let other = entry(usize::from(slot_of(world, ds, cached)));
            // [confirmed: F544] the first call reads the club table's segment, the second the first call's `v`
            let unset = match word(ds, 0xD7C4) {
                0 => CLUB_SEGMENT,
                segment => segment,
            };
            let first = rate(world, ds, number, other, unset);
            let second = rate(world, ds, number, rec, weighted(world, ds, number, other));
            second > first
        };
        if take {
            set_word(ds, cell, id);
        }
    }
    Ok(())
}

/// `0AB9:577F(side, k)` (F284 item 6): the first index 1 ..= 11 of the club's squad equal to the word `DS:CF5C + 10 side + 2 k`, else 12.
pub(crate) fn first_index(world: &GuestWorld, ds: &[u8], side: usize, k: usize) -> u16 {
    let club = usize::from(ds[D6E4 + 2 * side]);
    let target = word(ds, CACHE + 10 * side + 2 * k);
    if club == 0 || club > 176 {
        return 12;
    }
    (1..=11usize)
        .find(|i| world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (i - 1)) == target)
        .map_or(12, |i| i as u16)
}

/// [confirmed: F357 (`0AB9:B6BD`, T362), mode 1; [designed, O10] no key is pending while it runs (the team screen's one Return is `D5D6`'s), so its loop ends after one pass] `B6BD(t, 1)`: the club's pick.
/// With the byte `+0xF6` of the record `DS:D7D2` non-zero (the short form) the pick is `13B8(t)` and the answer the word `DS:CF5E + 10 t`; otherwise the menu: a pick that cannot play, or `577F(t, 1)` above 11, is
/// renewed by `13B8`; a second test renews it by `1455(t, DS:09F6[1], 1)`; the answer is the squad word of the last slot 1 ..= 11 holding the pick whose player can play, else 0.
fn pick_menu(world: &GuestWorld, ds: &mut [u8], t: usize) -> Result<u16, Unported> {
    let cell = PICK + 10 * t;
    let short = world.u8(Region::State, 0xF6) != 0;
    if short || cannot_play(world, word(ds, cell)) || first_index(world, ds, t, 1) > 0xB {
        let best = best_player(world, ds, t)?;
        set_word(ds, cell, best);
    }
    if short {
        return Ok(word(ds, cell));
    }
    if cannot_play(world, word(ds, cell)) || first_index(world, ds, t, 1) > 0xB {
        best_of_role(world, ds, t, u16::from(ds[0x09F6 + 1]), 1)?;
    }
    let club = usize::from(ds[D6E4 + 2 * t]);
    if club == 0 || club > 176 {
        return Err(Unported("0AB9:B6BD (no club)"));
    }
    let target = word(ds, cell);
    let team = |i: usize| world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (i - 1));
    let chosen = (1..=11usize)
        .rev()
        .find(|&i| team(i) == target && !cannot_play(world, team(i)))
        .map_or(0, team);
    Ok(chosen)
}

/// `0AB9:1539()`.
pub fn setup(world: &GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    for t in 0..2usize {
        let club = ds[D6E4 + 2 * t];
        let human =
            club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1);
        if human && ds[0x0D18] != 0 {
            let pick = word(ds, PICK + 10 * t);
            if cannot_play(world, pick) || first_index(world, ds, t, 1) > 0xB {
                let chosen = pick_menu(world, ds, t)?;
                set_word(ds, PICK + 10 * t, chosen);
            }
        } else {
            if !human {
                let best = best_player(world, ds, t)?;
                set_word(ds, PICK + 10 * t, best);
            }
            for k in 2..=5usize {
                let number = u16::from(ds[0x09F6 + k]);
                best_of_role(world, ds, t, number, k)?;
            }
        }
        let lead = leadership(world, word(ds, PICK + 10 * t)).wrapping_mul(2) as u8;
        for k in 1..=11usize {
            let rec = entry(usize::from(ds[D0D56 + t]) + k);
            ds[rec + 0x12] = ds[rec + 0x12].wrapping_add(lead);
        }
    }
    Ok(())
}

/// The cells and tables the differential sets (offset, length), in the payload's order; the spec `tools/diff/T174_team_setup.py` has the same list.
const DIFF_CELLS: [(usize, usize); 11] = [
    (SCENE, 25 * 23),
    (D6E4, 4),
    (D0D56, 2),
    (0x09F6, 6),
    (0x09FB, 48),
    (0xD1CE, 2),
    (0x0D18, 1),
    (0x0D29, 1),
    (PICK, 2),
    (PICK + 10, 2),
    (CACHE, 0x14),
];

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_team_setup.py`): `setup human_a human_b F6`, 31 players (8 + 15 bytes, the ids 1 ..= 31), the squads of
/// clubs 3 and 9 (11 ids each), then the cells of `DIFF_CELLS`; the answer is the scene entries, the picks and the caches as hex, or `unported` at the unread words.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "setup" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let cells: usize = DIFF_CELLS.iter().map(|c| c.1).sum();
    if n.len() != 3 + 31 * 23 + 22 + cells {
        return None;
    }
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::for_differential()?);
    let mut m = Machine::load(exe, League::new(data).ok()?, save).ok()?;
    m.world.set_u8(Region::HumanClubs, 0, n[0] as u8);
    m.world.set_u8(Region::HumanClubs, 1, n[1] as u8);
    m.world.set_u8(Region::State, 0xF6, n[2] as u8);
    for id in 1..=31usize {
        let rec = &n[3 + 23 * (id - 1)..3 + 23 * id];
        for (i, &b) in rec[..8].iter().enumerate() {
            m.world.set_u8(Region::Players8, 8 * id + i, b as u8);
        }
        for (i, &b) in rec[8..].iter().enumerate() {
            m.world.set_u8(Region::Players15, 15 * id + i, b as u8);
        }
    }
    let squads = &n[3 + 31 * 23..3 + 31 * 23 + 22];
    for (club, first) in [(3usize, 0usize), (9, 11)] {
        for k in 0..11 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * k,
                squads[first + k] as u16,
            );
        }
    }
    let mut ds = m.ds_image();
    let mut at = 3 + 31 * 23 + 22;
    for (lo, len) in DIFF_CELLS {
        for k in 0..len {
            ds[lo + k] = n[at + k] as u8;
        }
        at += len;
    }
    // the segment the differential's machine holds its club table at (`tools/diff/T174_team_setup.py`, `SEG`)
    ds[0xD7C4..0xD7C6].copy_from_slice(&0xA000u16.to_le_bytes());
    if setup(&m.world, &mut ds).is_err() {
        return Some("unported".into());
    }
    let mut line = String::new();
    for (lo, len) in [(SCENE, 25 * 23), (PICK, 2), (PICK + 10, 2), (CACHE, 0x14)] {
        for b in &ds[lo..lo + len] {
            line.push_str(&format!("{b:02x}"));
        }
        line.push(' ');
    }
    Some(line.trim_end().to_string())
}
