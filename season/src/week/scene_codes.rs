//! [confirmed: archaeology F287 items 7-8 (`0AB9:0207`, `02D7`, `03BB`; T292), F281 items 1-2 (`0143`, `033E`; T286), F260 items 1-2 (`1CBB`, `1CD6`, `1ECC`, `0000`), the listing `seg_0AB9_01.asm`]
//! The scene codes of the shown match: `03BB()` runs `02D7(entry i)` for the entries `DS:CCEF + 25 i`, i = 1 ..= 22, then `033E()`.
//! - `02D7(rec)`, with `idx` = the byte `+7` and `side` = `1CBB` (1 when `idx` < 12, else 0): the word `+4` := `DS:D0CA[side] * 256 + 1` for a goalkeeper (`0000`: `idx` 1 or 12), else
//!   `DS:D0C8[side] * 256 + 0207`.
//! - `0207` by the byte the far pointer `DS:D0C0` names (`mode`: that byte is in the match's heap, which this rebuild does not model, so the caller gives it): 0: the low byte of
//!   `0143(rec, word +0, word +2)`; 1: `DS:8716[role]`, the role being the byte `+6` of the player `[CCEF + 25 idx + 0xE]`'s row; 2: `DS:096E[(idx < 12) xor turned]`; 3: `DS:096C[idx < 12]`;
//!   4: `(idx - 1) mod 11 + 0x2F`; any other byte leaves the result unset (a stale stack byte, F287): `Unported`.
//! - `1ECC(rec)`: `turned` = (the word `DS:D0AE` > the signed byte `DS:D0AC`, 32-bit signed), the direction `DS:A338[(idx < 12) xor turned]` (255 or 1).
//! - `0143(rec, new, old)`: with `d` the direction, `backward` = (`d` = 255), base `DS:096A[backward]`; when the y bytes (high) differ: `ahead` = (`d` * new y > `d` * old y, signed), `backward` := (`ahead` = `backward`),
//!   base `DS:096A[backward]`; else when the x bytes (low) differ: base `DS:096B + 2`; the answer is `rec[6] + base + 6`, and **unless the two positions are equal `rec[6]` is toggled**.
//! - `033E()`: the actor slot `DS:0D56[D09F < 12] + 1`; the word `+4` of each line record `DS:CF2E + 7 i` (i = 0, 1) := `0143(slot, its word +0, its word +2) + 0x500`, then `DS:CF40` := `0143(slot, DS:CF3C, DS:CF3E) + 0x500`.
//!
//! [designed] The tables are read from the data segment slice (the machine's image, which holds the executable's initialised bytes: rule 17).
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:03BB";

const SCENE: usize = 0xCCEF;
const LINE: usize = 0xCF2E;
const ACTOR: usize = 0xD09F;
const TURN_BYTE: usize = 0xD0AC;
const TURN_WORD: usize = 0xD0AE;
const D0D56: usize = 0x0D56;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

fn entry(index: usize) -> usize {
    SCENE + 25 * index
}

/// `1CBB(rec)`: 1 for the first side (the scene index below 12).
fn side_of(index: u8) -> usize {
    usize::from(index < 12)
}

/// `1ECC(rec)`: the direction as a signed value, 1 or -1.
pub(crate) fn direction(ds: &[u8], rec: usize) -> i32 {
    let turned = i32::from(word(ds, TURN_WORD)) > i32::from(ds[TURN_BYTE] as i8);
    let side = side_of(ds[rec + 7]);
    let at = 0xA338 + (side ^ usize::from(turned));
    i32::from(ds[at] as i8)
}

/// `0143(rec, new, old)` (F281 item 1): the tile index; toggles `rec[6]` unless the positions are equal.
fn tile_index(ds: &mut [u8], rec: usize, new: u16, old: u16) -> u16 {
    let d = direction(ds, rec);
    let mut backward = usize::from(d == -1);
    let mut base = u16::from(ds[0x096A + backward]);
    let (nx, ny) = (new as u8, (new >> 8) as u8);
    let (ox, oy) = (old as u8, (old >> 8) as u8);
    if ny != oy {
        let ahead = d * i32::from(ny as i8) > d * i32::from(oy as i8);
        backward = usize::from(ahead == (backward == 1));
        base = u16::from(ds[0x096A + backward]);
    } else if nx != ox {
        base = u16::from(ds[0x096B]) + 2;
    }
    let answer = u16::from(ds[rec + 6]) + base + 6;
    if nx != ox || ny != oy {
        ds[rec + 6] = u8::from(ds[rec + 6] == 0);
    }
    answer
}

/// `0AB9:033E()` (F281 item 2).
pub fn line_tiles(ds: &mut [u8]) {
    let side = usize::from(ds[ACTOR] < 12);
    let slot = entry(usize::from(ds[D0D56 + side]) + 1);
    for i in 0..2 {
        let at = LINE + 7 * i;
        let (new, old) = (word(ds, at), word(ds, at + 2));
        let tile = tile_index(ds, slot, new, old).wrapping_add(0x500);
        set_word(ds, at + 4, tile);
    }
    let (new, old) = (word(ds, 0xCF3C), word(ds, 0xCF3E));
    let tile = tile_index(ds, slot, new, old).wrapping_add(0x500);
    set_word(ds, 0xCF40, tile);
}

/// `0AB9:0207` for the entry `rec` (`index` its slot number, the local of `02D7`): the byte by `mode`.
fn code_0207(
    world: &GuestWorld,
    ds: &mut [u8],
    rec: usize,
    index: u8,
    mode: u8,
) -> Result<u8, Unported> {
    let first = index < 12;
    Ok(match mode {
        0 => {
            let (new, old) = (word(ds, rec), word(ds, rec + 2));
            tile_index(ds, rec, new, old) as u8
        }
        1 => {
            let id = usize::from(word(ds, entry(usize::from(index)) + 0xE));
            let role = usize::from(world.u8(Region::Players8, 8 * id + 6));
            ds[0x8716 + role]
        }
        2 => {
            let turned = i32::from(word(ds, TURN_WORD)) > i32::from(ds[TURN_BYTE] as i8);
            ds[0x096E + (usize::from(first) ^ usize::from(turned))]
        }
        3 => ds[0x096C + usize::from(first)],
        4 => ((u16::from(index).wrapping_sub(1)) % 11 + 0x2F) as u8,
        _ => return Err(Unported("0AB9:0207 (a mode above 4 leaves a stale byte)")),
    })
}

/// `0AB9:02D7(rec)`.
fn code_02d7(world: &GuestWorld, ds: &mut [u8], rec: usize, mode: u8) -> Result<(), Unported> {
    let index = ds[rec + 7];
    let side = side_of(index);
    let value = if index == 1 || index == 12 {
        u16::from(ds[0xD0CA + side]) << 8 | 1
    } else {
        (u16::from(ds[0xD0C8 + side]) << 8)
            .wrapping_add(u16::from(code_0207(world, ds, rec, index, mode)?))
    };
    set_word(ds, rec + 4, value);
    Ok(())
}

/// `0AB9:03BB()`: the codes of the 22 entries, then the line tiles; `mode` is the byte `DS:D0C0` names.
pub fn refresh(world: &GuestWorld, ds: &mut [u8], mode: u8) -> Result<(), Unported> {
    for i in 1..=22 {
        code_02d7(world, ds, entry(i), mode)?;
    }
    line_tiles(ds);
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_scene_codes.py`): `codes mode`, 22 + 1 players' role bytes (`p8[6]` of the ids 1 ..= 23), then
/// the data segment's bytes `CCEF .. +25 * 23`, `CF2E .. +21`, `D09F`, `D0AC`, `D0AE(2)`, `D0C8 .. +4`, `0D56 .. +2`, the tables `096A .. +6` and `A338 .. +2`, `8716 .. +24`.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "codes" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let sizes = [1usize, 23, 25 * 23, 21, 1, 1, 2, 4, 2, 6, 2, 24];
    if n.len() != sizes.iter().sum::<usize>() {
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
    let mode = n[0] as u8;
    for (id, &role) in n[1..24].iter().enumerate() {
        m.world
            .set_u8(Region::Players8, 8 * (id + 1) + 6, role as u8);
    }
    let mut ds = m.ds_image();
    let mut at = 24;
    for (lo, len) in [
        (SCENE, 25 * 23),
        (LINE, 21),
        (ACTOR, 1),
        (TURN_BYTE, 1),
        (TURN_WORD, 2),
        (0xD0C8, 4),
        (D0D56, 2),
        (0x096A, 6),
        (0xA338, 2),
        (0x8716, 24),
    ] {
        for k in 0..len {
            ds[lo + k] = n[at + k] as u8;
        }
        at += len;
    }
    refresh(&m.world, &mut ds, mode).ok()?;
    let mut line = String::new();
    for (lo, len) in [(SCENE, 25 * 23), (LINE, 21)] {
        for b in &ds[lo..lo + len] {
            line.push_str(&format!("{b:02x}"));
        }
        line.push(' ');
    }
    Some(line.trim_end().to_string())
}
