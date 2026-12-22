//! [confirmed: archaeology F382 (`0AB9:10B9`, T387) corrected by F400 (T405: the frame strings, `1000`, `26C9:0C6F` and `0BFE`), F366 (`1000`); the listing `seg_0AB9_02.asm` 10B9-13B7]
//! The marking assignment `10B9()`: for each side `s` = 0, 1 (`other` = 1 - `s`; the scene entries `DS:CCEF + 25 (DS:0D56[s] + j)`, the player the word `+0xE`, the mark the word `+0x14`):
//! 1. the mark of entry 1 := 0; that of entry 2 := 0 too when its player's class `p8[6]` is 1;
//! 2. two ten-character strings, `own` and `theirs`, character `j - 1` for `j` = 2 ..= 11: `own[j]` = the class of the side's player, or 0 when the class is 1, when the player marks (`24BC:0259(p15[+0xB], 7)`,
//!    the bit 0x40) or when he is absent (`1CA1`: `1B55:4F89` of his id); `theirs[j]` = the class of the other side's player `j`, 0 when absent;
//! 3. for each player `j` who marks: every `m` = 2 ..= 11 whose squad word of the other club equals his mark word has `theirs[m]` := 0;
//! 4. five placements `1000(frame, hi, lo)`, in the order (lo, hi) (0xC, 0xD), (9, 0xB), (5, 8), (1, 1), (2, 4): for the table `i` = 1 ..= 4 and `j` = 11 down to 2 with `v = theirs[j]` in `lo ..= hi`, the character `c = DS:09B0 + 14 i + v`;
//!    `p` = Pos(`c`, `own`) (1-based, 0 when absent): when `p >= 1`, `own[p + 1]` := 0, `theirs[j]` := 0 and `placed[p + 1]` := `j`;
//! 5. for `j` = 2 ..= 11: a player who does not mark has his mark := 0, then, when the club's byte 57 has the bit 0x80 (`0259(.., 8)`), the other club's squad word `placed[j]` (0 when none).
use crate::week::eligibility::cannot_play;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:10B9";

const SCENE: usize = 0xCCEF;
const D6E4: usize = 0xD6E4;
const D0D56: usize = 0x0D56;
/// The calls of `1000` as (lo, hi).
const BANDS: [(u8, u8); 5] = [(0xC, 0xD), (9, 0xB), (5, 8), (1, 1), (2, 4)];

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn entry(index: usize) -> usize {
    (SCENE + 25 * index) & 0xFFFF
}

fn marks(world: &GuestWorld, id: u16) -> bool {
    world.u8(Region::Players15, 15 * usize::from(id) + 0xB) & 0x40 != 0
}

fn class(world: &GuestWorld, id: u16) -> u8 {
    world.u8(Region::Players8, 8 * usize::from(id) + 6)
}

/// `0AB9:10B9()`.
pub fn marking(world: &GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    let squad_word = |ds: &[u8], side: usize, m: usize| -> Result<u16, Unported> {
        let club = usize::from(ds[D6E4 + 2 * side]);
        if club == 0 || club > 176 {
            return Err(Unported("0AB9:10B9 (club out of range)"));
        }
        Ok(world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (m - 1)))
    };
    for side in 0..2usize {
        let other = 1 - side;
        let base = [
            usize::from(ds[D0D56 + side]),
            usize::from(ds[D0D56 + other]),
        ];
        let put = |ds: &mut [u8], rec: usize, v: u16| {
            ds[(rec + 0x14) & 0xFFFF..][..2].copy_from_slice(&v.to_le_bytes());
        };
        let first = entry(base[0] + 1);
        put(ds, first, 0);
        let second = entry(base[0] + 2);
        if class(world, word(ds, second + 0xE)) == 1 {
            put(ds, second, 0);
        }
        let mut own = [0u8; 12];
        let mut theirs = [0u8; 12];
        let mut placed = [0u16; 12];
        for j in 2..=11usize {
            let rec = entry(base[0] + j);
            let id = word(ds, rec + 0xE);
            let c = class(world, id);
            own[j] = if c == 1 || marks(world, id) || cannot_play(world, id) {
                0
            } else {
                c
            };
            let rec2 = entry(base[1] + j);
            let id2 = word(ds, rec2 + 0xE);
            theirs[j] = if cannot_play(world, id2) {
                0
            } else {
                class(world, id2)
            };
        }
        for j in 2..=11usize {
            let rec = entry(base[0] + j);
            if marks(world, word(ds, rec + 0xE)) {
                for m in 2..=11usize {
                    if squad_word(ds, other, m)? == word(ds, rec + 0x14) {
                        theirs[m] = 0;
                    }
                }
            }
        }
        for (lo, hi) in BANDS {
            for i in 1..=4usize {
                for j in (2..=11usize).rev() {
                    let v = theirs[j];
                    if v < lo || v > hi {
                        continue;
                    }
                    let c = ds[(0x09B0 + 14 * i + usize::from(v)) & 0xFFFF];
                    if let Some(p) = (2..=11usize).find(|&k| own[k] == c) {
                        own[p] = 0;
                        theirs[j] = 0;
                        placed[p] = j as u16;
                    }
                }
            }
        }
        let club = usize::from(ds[D6E4 + 2 * side]);
        if club == 0 || club > 176 {
            return Err(Unported("0AB9:10B9 (club out of range)"));
        }
        let club_marks = world.u8(Region::Clubs62, 62 * (club - 1) + 57) & 0x80 != 0;
        for j in 2..=11usize {
            let rec = entry(base[0] + j);
            if marks(world, word(ds, rec + 0xE)) {
                continue;
            }
            put(ds, rec, 0);
            if !club_marks {
                continue;
            }
            let v = if placed[j] != 0 {
                squad_word(ds, other, usize::from(placed[j]))?
            } else {
                0
            };
            put(ds, rec, v);
        }
    }
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_marking.py`): `marking`, 31 players (8 + 15 bytes, the ids 1 ..= 31), the squads of clubs 3 and 9 (11 ids each), the club
/// bytes 57 of the two clubs, the scene entries (25 x 23), `D6E4` (4) and `0D56` (2); the answer is the scene entries as hex.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "marking" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 31 * 23 + 22 + 2 + 25 * 23 + 4 + 2 {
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
    for id in 1..=31usize {
        let rec = &n[23 * (id - 1)..23 * id];
        for (i, &b) in rec[..8].iter().enumerate() {
            m.world.set_u8(Region::Players8, 8 * id + i, b as u8);
        }
        for (i, &b) in rec[8..].iter().enumerate() {
            m.world.set_u8(Region::Players15, 15 * id + i, b as u8);
        }
    }
    let squads = &n[31 * 23..31 * 23 + 22];
    let bytes57 = &n[31 * 23 + 22..31 * 23 + 24];
    for (c, (club, first)) in [(3usize, 0usize), (9, 11)].into_iter().enumerate() {
        for k in 0..11 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * k,
                squads[first + k] as u16,
            );
        }
        m.world
            .set_u8(Region::Clubs62, 62 * (club - 1) + 57, bytes57[c] as u8);
    }
    let mut ds = m.ds_image();
    let rest = &n[31 * 23 + 24..];
    for k in 0..25 * 23 {
        ds[SCENE + k] = rest[k] as u8;
    }
    for k in 0..4 {
        ds[D6E4 + k] = rest[25 * 23 + k] as u8;
    }
    ds[D0D56] = rest[25 * 23 + 4] as u8;
    ds[D0D56 + 1] = rest[25 * 23 + 5] as u8;
    if marking(&m.world, &mut ds).is_err() {
        return Some("unported".into());
    }
    Some(
        ds[SCENE..SCENE + 25 * 23]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}
