//! [confirmed: archaeology F386 (`0AB9:164F`, T391; `seg_0AB9_03.asm` 164F-199F)] The lineup sort of the watched engine, for each side `s` = 0, 1 over the record of the club `DS:D6E4[s]` (the squad words 1..11 on the pitch):
//! 1. the strength `(sum of p8[4] of the available players among the 11) / 22 + 1` (available: `1B55:4F89` = 0) is stored in the word `DS:D12A + 2 (s == 0)` (the other side's slot);
//! 2. a key per slot 1..11: `p8[6]` of its player, 14 when he is not available;
//! 3. a selection sort of the slots by the key (unsigned): for `i` = 1..10, `j` = `i`+1..11, `key[j] < key[i]` swaps the squad words, the keys, the scene entries `DS:CCEF + 25 (DS:0D56[s] + slot)`, the
//!    score words `DS:D146 + 0x28 s + 2 slot` and the flag bytes `DS:D197 + 0x14 s + slot` of `i` and `j`, and `DS:D09F`, `DS:D0A0` follow the swapped entry;
//! 4. `8599(index, entry)` for the 11 entries of the side (`scene_fill`, F334); after the second side `10B9` (`marking`, F382 with F400), `03BB` (`scene_codes::refresh`, its mode byte `DS:D0C0` names is the match block `DCC0`'s byte 0x17, F423), `1539` (`team_setup`), then `3155` and `21D7` (`proximity`, F397) and `DS:CD14`, `DS:CE27` := 0.
//!
//! [designed] The long division is the runtime's `26C9:0A67`: an unsigned 32-bit division, the sum being at most 11 * 255.
use crate::week::eligibility::cannot_play;
use crate::week::marking::marking;
use crate::week::proximity::{nearest, pair_cells};
use crate::week::scene_codes::refresh;
use crate::week::scene_fill::scene_fill;
use crate::week::team_setup::setup;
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
    marking(world, ds)?;
    // `03BB`: the byte `DS:D0C0` names is the match's block `DCC0` at 0x17 (F423: zero at the boot, loaded whole from the save, written by no routine before this)
    let mode = world.u8(Region::Clubs46, 0x17);
    refresh(world, ds, mode)?;
    setup(world, ds)?;
    pair_cells(world, ds);
    nearest(world, ds);
    ds[0xCD14..0xCD16].fill(0);
    ds[0xCE27..0xCE29].fill(0);
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174.py`): `sort`, 22 ids (club 3's squad slots 1 ..= 11, club 9's), 22 players (8 + 15 bytes), 4 staff
/// bytes (the entries 5 ..= 8), the cells `D09F`, `D0A0`, the mode byte of `03BB`, `CF46` and `CF47`, the tables `0A3A` (28) and `A338` (2) and the filler of the scene entries, `D146` and `D197`; the answer is the two squads, then the cells and tables as hex. The stop at
/// The oracle runs `164F` to its end; `unported` answers `B6BD` and the unread stack words.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "sort" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 22 + 22 * 23 + 4 + 2 + 1 + 2 + 28 + 2 + 25 * 23 + 80 + 40 {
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
    let ids = &n[..22];
    for (k, &id) in ids.iter().enumerate() {
        let rec = &n[22 + 23 * k..22 + 23 * k + 23];
        for (i, &b) in rec[..8].iter().enumerate() {
            m.world
                .set_u8(Region::Players8, 8 * id as usize + i, b as u8);
        }
        for (i, &b) in rec[8..].iter().enumerate() {
            m.world
                .set_u8(Region::Players15, 15 * id as usize + i, b as u8);
        }
    }
    for (club, first, entries) in [(3usize, 0usize, (5u16, 6u16)), (9, 11, (7, 8))] {
        let at = 62 * (club - 1);
        for k in 0..11 {
            m.world
                .set_u16(Region::Clubs62, at + 2 * k, ids[first + k] as u16);
        }
        m.world.set_u16(Region::Clubs62, at + 0x28, entries.0);
        m.world.set_u16(Region::Clubs62, at + 0x2A, entries.1);
    }
    let rest = &n[22 + 22 * 23..];
    for (e, b2) in [5usize, 6, 7, 8].into_iter().zip(&rest[..4]) {
        m.world.set_u8(Region::Dcc8, 4 * e + 2, *b2 as u8);
    }
    let mut ds = m.ds_image();
    ds[D6E4] = 3;
    ds[D6E4 + 1] = 0;
    ds[D6E4 + 2] = 9;
    ds[D6E4 + 3] = 0;
    ds[0xD09F] = rest[4] as u8;
    ds[0xD0A0] = rest[5] as u8;
    ds[0xD1CE] = 1;
    ds[0xD1CF] = 1;
    m.world.set_u8(Region::Clubs46, 0x17, rest[6] as u8);
    ds[0xCF46] = rest[7] as u8;
    ds[0xCF47] = rest[8] as u8;
    for k in 0..28 {
        ds[0x0A3A + k] = rest[9 + k] as u8;
    }
    ds[0xA338] = rest[37] as u8;
    ds[0xA339] = rest[38] as u8;
    let fill: Vec<u8> = rest[39..].iter().map(|&b| b as u8).collect();
    ds[SCENE..SCENE + 25 * 23].copy_from_slice(&fill[..25 * 23]);
    ds[0xD146..0xD146 + 80].copy_from_slice(&fill[25 * 23..25 * 23 + 80]);
    ds[0xD197..0xD197 + 40].copy_from_slice(&fill[25 * 23 + 80..]);
    match lineup_sort(&mut m.world, &mut ds) {
        Ok(()) => {}
        Err(_) => return Some("unported".into()),
    }
    let mut out: Vec<String> = Vec::new();
    for club in [3usize, 9] {
        for k in 0..11 {
            out.push(
                m.world
                    .u16(Region::Clubs62, 62 * (club - 1) + 2 * k)
                    .to_string(),
            );
        }
    }
    let mut line = out.join(" ");
    for (lo, len) in [
        (0xD09Fusize, 2usize),
        (0xD0A2, 4),
        (0xD12A, 4),
        (0xD146, 80),
        (0xD197, 40),
        (SCENE, 25 * 23),
    ] {
        line.push(' ');
        for b in &ds[lo..lo + len] {
            line.push_str(&format!("{b:02x}"));
        }
    }
    Some(line)
}
