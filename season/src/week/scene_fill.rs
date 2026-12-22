//! [confirmed: archaeology F334 (`0AB9:8599`, T339; `seg_0AB9_14.asm` 8599-8660), F284 line 34 (`1E9F`), F260 (`1CBB`), F09 item 2 (`4A37`), F200 item 3 (`4F05`)] `0AB9:8599(record, role)`, the scene
//! record's fill, on the 25-byte entry at `DS:rec`:
//! 1. byte `+7` := the role;
//! 2. the slot `s` = `1E9F` (index `i` = byte `+7`: `i - 11` when `i > 11`, else `i`) and the side `d` = `1CBB` (1 when `i < 12`, else 0); the club is `DS:D6E4 + 2 d`; the player's id is the club record's
//!    squad word `s` (byte `2 s - 2`), stored in the word `+0xE`;
//! 3. byte `+0x12` := the low byte of `min(p15[0..2] as a word, 4A37(p8[0]))`, plus 0x20 when the age byte `p8[1]` is above 18, 0x10 when it is 18;
//! 4. byte `+0x16` := `4F05(id)`.
use crate::week::computer_team::{Squad, Tables};
use crate::week::headless::bonus;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:8599";

const D6E4: usize = 0xD6E4;

/// `0AB9:8599(record, role)` on the entry at the data-segment offset `rec`.
pub fn scene_fill(world: &GuestWorld, ds: &mut [u8], rec: usize, role: u8) -> Result<(), Unported> {
    let rec = rec & 0xFFFF;
    ds[rec + 7] = role;
    let index = usize::from(role);
    let slot = if index > 11 { index - 11 } else { index };
    let side = usize::from(index < 12);
    let club = ds[D6E4 + 2 * side];
    if club == 0 || club > 176 || slot == 0 || slot > 20 {
        return Err(Unported("0AB9:8599 (club or slot out of range)"));
    }
    let id = world.u16(
        Region::Clubs62,
        62 * (usize::from(club) - 1) + 2 * (slot - 1),
    );
    ds[rec + 0xE..rec + 0x10].copy_from_slice(&id.to_le_bytes());
    let p8 = |k: usize| world.u8(Region::Players8, 8 * usize::from(id) + k);
    let club_of = p8(0);
    let own = world.u16(Region::Players15, 15 * usize::from(id));
    // [confirmed: listing 85E6-860F; Gate A's measurement] the minimum is of the two words zero-extended. For a club
    // byte 0 (an empty place's player 0) `4A37(0)` reads words before the club block, which this rebuild does not hold;
    // its result is at least 16, so a word of 0 is the minimum whatever it reads
    let least = match club_of {
        0 if own == 0 => 0,
        1..=176 => own.min(bonus(world, club_of)),
        _ => return Err(Unported("1B55:4A37 (the player's club out of range)")),
    };
    let mut v = least as u8;
    match p8(1) {
        a if a > 18 => v = v.wrapping_add(0x20),
        18 => v = v.wrapping_add(0x10),
        _ => {}
    }
    ds[rec + 0x12] = v;
    let mut squad = Squad::new(Tables::read(world)?, [0; 20], 0);
    let mut a = [0u8; 8];
    for (k, b) in a.iter_mut().enumerate() {
        *b = p8(k);
    }
    squad.p8.insert(id, a);
    ds[rec + 0x16] = u8::from(squad.mismatch(id));
    Ok(())
}

/// `0AB9:8663(who, record)` (F365 item 1-4): the set-up of the entry at `DS:rec`: `8599(who, record)`; words `+0` and `+2` := the word `DS:0D32`; byte `+5` := `DS:D0CA[k]` for a goalkeeper
/// (`0000` of the byte `+7`: 1 or 12) else `DS:D0C8[k]`, `k` = `1CBB` (1 for a scene index below 12); words `+0xC` := the word `DS:0D2C`, `+0x14` := 0, `+0x17` := 0; bytes `+0x11`, `+6` := 0, `+0x10` := 5.
pub fn entry_setup(world: &GuestWorld, ds: &mut [u8], who: u8, rec: usize) -> Result<(), Unported> {
    scene_fill(world, ds, rec, who)?;
    let rec = rec & 0xFFFF;
    let word = |ds: &[u8], at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    let w = word(ds, 0x0D32);
    ds[rec..rec + 2].copy_from_slice(&w.to_le_bytes());
    ds[rec + 2..rec + 4].copy_from_slice(&w.to_le_bytes());
    let index = ds[rec + 7];
    let k = usize::from(index < 12);
    ds[rec + 5] = if index == 1 || index == 12 {
        ds[0xD0CA + k]
    } else {
        ds[0xD0C8 + k]
    };
    let w = word(ds, 0x0D2C);
    ds[rec + 0xC..rec + 0xE].copy_from_slice(&w.to_le_bytes());
    ds[rec + 0x14..rec + 0x16].fill(0);
    ds[rec + 0x11] = 0;
    ds[rec + 0x17..rec + 0x19].fill(0);
    ds[rec + 6] = 0;
    ds[rec + 0x10] = 5;
    Ok(())
}
