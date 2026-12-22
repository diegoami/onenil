//! [confirmed: archaeology F278 items 3 (`0AB9:759A`, `75E5`; T283), with `1ECC` (F260); the listing `seg_0AB9_12.asm` 759A-760B]
//! The two line records of a watched match, reset before its loop: `75E5` calls `759A(1)` and `759A(0)`.
use crate::week::scene_codes::direction;

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:75E5";

const LINE: usize = 0xCF2E;

/// `0AB9:759A(side)`: the line record `CF2E + 7 side` takes 8 times the direction of the side's first player, `+1` := 0, and the word `+2` := the word `+0`.
fn reset_line(ds: &mut [u8], side: usize) {
    let first = 0xCCEF + 25 * (usize::from(ds[0x0D56 + side]) + 1);
    let d = direction(ds, first);
    let at = LINE + 7 * side;
    ds[at] = (d * 8) as u8;
    ds[at + 1] = 0;
    ds[at + 2] = ds[at];
    ds[at + 3] = ds[at + 1];
}

/// `0AB9:75E5()`.
pub fn reset(ds: &mut [u8]) {
    reset_line(ds, 1);
    reset_line(ds, 0);
    ds[0xCF3D] = 0;
    ds[0xCF3C] = 1;
    let word = [ds[0xCF3C], ds[0xCF3D]];
    ds[0xCF3E..0xCF40].copy_from_slice(&word);
    ds[0xCF43..0xCF45].copy_from_slice(&word);
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_75e5.py`): `lines D056(2) D0AC D0AE(2) A338(2) CF2E(24) 23 x byte+7`; the answer is `CF2E .. +24`.
pub fn diff(input: &str) -> Option<String> {
    let mut words = input.split_whitespace();
    if words.next()? != "lines" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 2 + 1 + 2 + 2 + 24 + 23 {
        return None;
    }
    let mut ds = vec![0u8; 0x10000];
    for (k, at) in [0x0D56usize, 0x0D57, 0xD0AC, 0xD0AE, 0xD0AF, 0xA338, 0xA339]
        .into_iter()
        .enumerate()
    {
        ds[at] = n[k] as u8;
    }
    for k in 0..24 {
        ds[LINE + k] = n[7 + k] as u8;
    }
    for i in 0..23 {
        ds[0xCCEF + 25 * i + 7] = n[31 + i] as u8;
    }
    reset(&mut ds);
    Some(
        ds[LINE..LINE + 24]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}
