//! [confirmed: archaeology F276 item 2, `runs/T281/check.py`; the listing `seg_0AB9_14.asm` 88DA-8972] `0AB9:88DA()`: the kit colours of a shown match.
//! `E1F2` calls it after the seed `19CA` (`E25A`). With `home` = the word `DS:D6E4` and `away` = the word `DS:D6E6` and the three-byte entries at
//! `DS:DA93 + 3 club` (the league file's kit block, `DS:DA96` for club 1), it writes `D0C9` := away byte 0, `D0CB` := away byte 2, `D0C8` := home byte 0,
//! `D0CA` := home byte 2; then `D0C8` := home byte 1 when `D0C9 = D0C8`, else `D0CA` := home byte 1 when `D0C9 = D0CA`; then `D0CB` := away byte 1 when
//! `D0C8 = D0CB` (the tests are made in that order, on the values just written).
//!
//! [designed: T213] `D0C8 ..= D0CB` have one writer, this function; the scene codes (T207) read them.
use crate::machine::Machine;

/// `DS:D6E4` (home club word), `DS:D6E6` (away club word).
pub const HOME: usize = 0xD6E4;
pub const AWAY: usize = 0xD6E6;
/// `DS:DA93`: the kit table base (three bytes a club, clubs 1-based).
pub const TABLE: usize = 0xDA93;
/// `DS:D0C8 ..= D0CB`: the home colour, the away colour, the home second colour, the away second colour.
pub const COLOURS: usize = 0xD0C8;

fn entry(ds: &[u8], club: u16, k: usize) -> u8 {
    ds[TABLE
        .wrapping_add(3usize.wrapping_mul(usize::from(club)))
        .wrapping_add(k)
        & 0xFFFF]
}

/// `0AB9:88DA()` on a data segment held as bytes (the matchday hooks' form).
pub fn kit_colours_ds(ds: &mut [u8]) {
    let word = |ds: &[u8], at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    let (home, away) = (word(ds, HOME), word(ds, AWAY));
    ds[COLOURS + 1] = entry(ds, away, 0);
    ds[COLOURS + 3] = entry(ds, away, 2);
    ds[COLOURS] = entry(ds, home, 0);
    ds[COLOURS + 2] = entry(ds, home, 2);
    if ds[COLOURS + 1] == ds[COLOURS] {
        ds[COLOURS] = entry(ds, home, 1);
    } else if ds[COLOURS + 1] == ds[COLOURS + 2] {
        ds[COLOURS + 2] = entry(ds, home, 1);
    }
    if ds[COLOURS] == ds[COLOURS + 3] {
        ds[COLOURS + 3] = entry(ds, away, 1);
    }
}

/// `0AB9:88DA()` on the machine.
pub fn kit_colours(machine: &mut Machine) {
    let mut ds = machine.ds_image();
    kit_colours_ds(&mut ds);
    for k in 0..4 {
        machine.set_u8(COLOURS + k, ds[COLOURS + k]);
    }
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T213.py`): `kit home away` and the two clubs' three kit bytes
/// (home's, then away's; the same club twice reads the later bytes) -> `D0C8 D0C9 D0CA D0CB`.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "kit" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 8 {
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
    let (home, away) = (n[0] as u16, n[1] as u16);
    m.set_u16(HOME, home);
    m.set_u16(AWAY, away);
    for (club, bytes) in [(home, &n[2..5]), (away, &n[5..8])] {
        for (k, &b) in bytes.iter().enumerate() {
            m.set_u8(TABLE + 3 * usize::from(club) + k, b as u8);
        }
    }
    kit_colours(&mut m);
    Some(
        (0..4)
            .map(|k| m.u8(COLOURS + k).to_string())
            .collect::<Vec<_>>()
            .join(" "),
    )
}
