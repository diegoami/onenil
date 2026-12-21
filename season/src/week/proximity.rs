//! [confirmed: archaeology F397 (`0AB9:3155`, `21D7`, T402; `seg_0AB9_05.asm` 3155-325E and `seg_0AB9_04.asm` 21D7-2303), F284 (`1CA1`), F260 (`1ECC`)] The last two routines of `164F`.
//! With `cell(n)` = `DS:CCEF + 25 n` and `low` = `DS:0D56 + s` for the side `s`:
//! - `3155()`: for the cells `i` = `low + 1 ..= low + 11`: the word `+0xA` := the word `DS:0A3A + 2 r`, `r` the player's byte `p8[6]`; for `i` above `low + 1`, when the word `+0xA` equals the previous cell's: with `v` the signed byte `+0xA`,
//!   `|v| > 4`: the byte `+0xA` -= 3 x the signed byte `DS:A338 + (v > 0)` and the previous cell's byte `+0xB` -= 3; else the byte `+0xA` += 3 and the previous cell's byte `+0xA` -= 3.
//! - `21D7()`: `DS:D0A4 + s` := `low + 1`, `DS:D0A2 + s` := 0, `best` = `second` = 0x64; for `i` = `low + 2 ..= low + 11` skip an absent player (`1CA1`), the cell whose byte `+7` is `DS:D09F` and a byte `+0x13` of 0xD;
//!   `score` = `|x - DS:CF46| + |y - DS:CF47|` (signed bytes): below `best`: `D0A4 + s` := its byte `+7`; then (`1ECC` twice) with `first` = `s1` x signed `CF47`, `other` = `s2` x signed byte `+1`: `other < first` and `score < second`: `D0A2 + s` := its byte `+7`.
use crate::week::eligibility::cannot_play;
use crate::week::scene_codes::direction;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routines that are the rules.
pub const ROUTINE: &str = "0AB9:3155";

const SCENE: usize = 0xCCEF;
const D0D56: usize = 0x0D56;

fn entry(index: usize) -> usize {
    (SCENE + 25 * index) & 0xFFFF
}

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

/// `0AB9:3155()`.
pub fn pair_cells(world: &GuestWorld, ds: &mut [u8]) {
    for side in 0..2usize {
        let low = usize::from(ds[D0D56 + side]);
        for i in low + 1..=low + 11 {
            let cell = entry(i);
            let id = usize::from(word(ds, cell + 0xE));
            let role = usize::from(world.u8(Region::Players8, 8 * id + 6));
            let w = word(ds, (0x0A3A + 2 * role) & 0xFFFF).to_le_bytes();
            ds[cell + 0xA] = w[0];
            ds[cell + 0xB] = w[1];
            if i == low + 1 {
                continue;
            }
            let prev = entry(i - 1);
            if word(ds, cell + 0xA) != word(ds, prev + 0xA) {
                continue;
            }
            let v = ds[cell + 0xA] as i8;
            if i32::from(v).abs() > 4 {
                let step = i32::from(ds[(0xA338 + usize::from(v > 0)) & 0xFFFF] as i8);
                ds[cell + 0xA] = (i32::from(ds[cell + 0xA]) - 3 * step) as u8;
                ds[prev + 0xB] = ds[prev + 0xB].wrapping_sub(3);
            } else {
                ds[cell + 0xA] = ds[cell + 0xA].wrapping_add(3);
                ds[prev + 0xA] = ds[prev + 0xA].wrapping_sub(3);
            }
        }
    }
}

/// `0AB9:21D7()`.
pub fn nearest(world: &GuestWorld, ds: &mut [u8]) {
    for side in 0..2usize {
        let low = usize::from(ds[D0D56 + side]);
        ds[0xD0A4 + side] = (low + 1) as u8;
        ds[0xD0A2 + side] = 0;
        let (mut best, mut second) = (0x64i32, 0x64i32);
        for i in low + 2..=low + 11 {
            let at = entry(i);
            if cannot_play(world, word(ds, at + 0xE))
                || ds[at + 7] == ds[0xD09F]
                || ds[at + 0x13] == 0xD
            {
                continue;
            }
            let (cx, cy) = (i32::from(ds[0xCF46] as i8), i32::from(ds[0xCF47] as i8));
            let score =
                (i32::from(ds[at] as i8) - cx).abs() + (i32::from(ds[at + 1] as i8) - cy).abs();
            if score < best {
                ds[0xD0A4 + side] = ds[at + 7];
                best = score;
            }
            let (s1, s2) = (direction(ds, at), direction(ds, at));
            let first = s1 * cy;
            let other = s2 * i32::from(ds[at + 1] as i8);
            if other < first && score < second {
                ds[0xD0A2 + side] = ds[at + 7];
                second = score;
            }
        }
    }
}
