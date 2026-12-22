//! [confirmed: archaeology F324 (`0AB9:DB68`, `1998:0B76`; T329; `seg_0AB9_20.asm` DB68-DBC5, `seg_1998_02.asm` 0B76-0B99)] The pause prompt of a shown match and the substitution allowance.
//! - `DB68()`: nothing when `DS:D074` is non-zero, or the word `DS:D0AE` is 0, or `DS:D0B9` is non-zero. Otherwise, with `DS:D0B8` non-zero (a hold): `DS:D074` := 1, `DS:D075` := 1, `DS:D1CC` := 0 and `1998:045C(0, 1)`
//!   (F383: the line-up screen, `line_up_screen`); without it: the prompt (`232A:041B`, a display) is shown when `DS:D1CC` is 0 and `DS:D1CC` := 1 in either case.
//! - `1998:0B76()`: `DS:D6DD + 0xB + DS:0D58[the signed byte DS:D6DD]` (a word).
use crate::Unported;

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:DB68";

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at], ds[at + 1]])
}

/// `0AB9:DB68()` on the data segment.
pub fn pause_prompt(ds: &mut [u8]) -> Result<(), Unported> {
    if ds[0xD074] != 0 || word(ds, 0xD0AE) == 0 || ds[0xD0B9] != 0 {
        return Ok(());
    }
    if ds[0xD0B8] != 0 {
        ds[0xD074] = 1;
        ds[0xD075] = 1;
        ds[0xD1CC] = 0;
        line_up_screen(ds);
        return Ok(());
    }
    // the prompt (a display) when `D1CC` is 0
    ds[0xD1CC] = 1;
    Ok(())
}

/// [confirmed: F383 (`1998:045C`, T388): "the routine's own writes are two"] the line-up screen: `DS:DD64` := 4 and `DS:DE88` := 0; the screen it builds is display (the shell's), and what its stubbed callees do is not read.
pub fn line_up_screen(ds: &mut [u8]) {
    ds[0xDD64..0xDD66].copy_from_slice(&4u16.to_le_bytes());
    ds[0xDE88] = 0;
}

/// `1998:0B76()`: the substitutions' count of the match (a word).
pub fn substitutions(ds: &[u8]) -> u16 {
    let gate = ds[0xD6DD];
    u16::from(gate).wrapping_add(0xB).wrapping_add(u16::from(
        ds[(0x0D58isize + isize::from(gate as i8)) as usize & 0xFFFF],
    ))
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_pause.py`): `pause`, then `D074 D075 D0AE(2) D0B9 D0B8 D1CC D6DD` and the 256 bytes from `0D58 - 128`; the answer is
/// `D074 D075 D1CC` and `0B76`'s word.
pub fn diff(input: &str) -> Option<String> {
    let mut words = input.split_whitespace();
    if words.next()? != "pause" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 8 + 256 {
        return None;
    }
    let mut ds = vec![0u8; 0x10000];
    ds[0xD074] = n[0] as u8;
    ds[0xD075] = n[1] as u8;
    ds[0xD0AE] = n[2] as u8;
    ds[0xD0AF] = n[3] as u8;
    ds[0xD0B9] = n[4] as u8;
    ds[0xD0B8] = n[5] as u8;
    ds[0xD1CC] = n[6] as u8;
    ds[0xD6DD] = n[7] as u8;
    for k in 0..256 {
        ds[0x0D58 - 128 + k] = n[8 + k] as u8; // the table around `0D58`, for a signed index
    }
    let count = substitutions(&ds);
    if pause_prompt(&mut ds).is_err() {
        return None;
    }
    Some(format!(
        "{} {} {} {}",
        ds[0xD074], ds[0xD075], ds[0xD1CC], count
    ))
}
