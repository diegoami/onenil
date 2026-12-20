//! [confirmed: archaeology F386 (`0AB9:164F`, T391; `seg_0AB9_03.asm` 164F-199F)] The lineup sort of the watched engine, for each side `s` = 0, 1 over the record of the club `DS:D6E4[s]` (the squad words 1..11 on the pitch):
//! 1. the strength `(sum of p8[4] of the available players among the 11) / 22 + 1` (available: `1B55:4F89` = 0) is stored in the word `DS:D12A + 2 (s == 0)` (the other side's slot);
//! 2. a key per slot 1..11: `p8[6]` of its player, 14 when he is not available;
//! 3. a selection sort of the slots by the key (unsigned): for `i` = 1..10, `j` = `i`+1..11, `key[j] < key[i]` swaps the squad words, the keys, the scene entries `DS:CCEF + 25 (DS:0D56[s] + slot)`, the
//!    score words `DS:D146 + 0x28 s + 2 slot` and the flag bytes `DS:D197 + 0x14 s + slot` of `i` and `j`, and `DS:D09F`, `DS:D0A0` follow the swapped entry;
//! 4. `8599(index, entry)` for the 11 entries of the side (`scene_fill`, F334); after the second side `10B9` (F382: its frame string is not stated, `Unported`), `03BB`, `1539`, `3155`, `21D7` and `DS:CD14`,
//!    `DS:CE27` := 0 (not ported).
//!
//! [designed] The long division is the runtime's `26C9:0A67`: an unsigned 32-bit division, the sum being at most 11 * 255.
use crate::week::eligibility::cannot_play;
use crate::week::scene_fill::scene_fill;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:164F";

const D6E4: usize = 0xD6E4;
const SCENE: usize = 0xCCEF;
const ENTRY_LEN: usize = 0x19;
const D0D56: usize = 0x0D56;

fn at(a: usize) -> usize {
    a & 0xFFFF
}

fn swap_bytes(ds: &mut [u8], a: usize, b: usize, n: usize) {
    for k in 0..n {
        ds.swap(at(a + k), at(b + k));
    }
}

/// `0AB9:164F()` as far as the routine's own work goes: the two sides' strength and sort; then the stop at `8599`.
pub fn lineup_sort(world: &mut GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    for side in 0..2usize {
        let club = ds[D6E4 + 2 * side];
        if club == 0 || club > 176 {
            return Err(Unported("0AB9:164F (no club)"));
        }
        let rec = 62 * (usize::from(club) - 1);
        let squad = |w: &GuestWorld, k: usize| w.u16(Region::Clubs62, rec + 2 * (k - 1));
        let mut total: u32 = 0;
        for k in 1..=11 {
            let id = squad(world, k);
            if !cannot_play(world, id) {
                total += u32::from(world.u8(Region::Players8, 8 * usize::from(id) + 4));
            }
        }
        let slot = (0xD12Ausize + 2 * usize::from(side == 0)) & 0xFFFF;
        let strength = ((total / 22) + 1) as u16;
        ds[slot..slot + 2].copy_from_slice(&strength.to_le_bytes());
        let mut key = [0u8; 12];
        for (k, cell) in key.iter_mut().enumerate().skip(1) {
            let id = squad(world, k);
            *cell = if cannot_play(world, id) {
                14
            } else {
                world.u8(Region::Players8, 8 * usize::from(id) + 6)
            };
        }
        let base = usize::from(ds[D0D56 + side]);
        for i in 1..=10usize {
            for j in i + 1..=11 {
                if key[j] >= key[i] {
                    continue;
                }
                let (wi, wj) = (squad(world, i), squad(world, j));
                world.set_u16(Region::Clubs62, rec + 2 * (i - 1), wj);
                world.set_u16(Region::Clubs62, rec + 2 * (j - 1), wi);
                key.swap(i, j);
                let (ea, eb) = (
                    SCENE + ENTRY_LEN * (base + i),
                    SCENE + ENTRY_LEN * (base + j),
                );
                swap_bytes(ds, ea & 0xFFFF, eb & 0xFFFF, ENTRY_LEN);
                swap_bytes(
                    ds,
                    0xD146 + 0x28 * side + 2 * i,
                    0xD146 + 0x28 * side + 2 * j,
                    2,
                );
                swap_bytes(ds, 0xD197 + 0x14 * side + i, 0xD197 + 0x14 * side + j, 1);
                for cell in [0xD09Fusize, 0xD0A0] {
                    if usize::from(ds[cell]) == (base + j) & 0xFF {
                        ds[cell] = ((base + i) & 0xFF) as u8;
                    } else if usize::from(ds[cell]) == (base + i) & 0xFF {
                        ds[cell] = ((base + j) & 0xFF) as u8;
                    }
                }
            }
        }
        for k in base + 1..=base + 11 {
            scene_fill(world, ds, SCENE + ENTRY_LEN * k, k as u8)?;
        }
    }
    Err(Unported("0AB9:10B9"))
}
