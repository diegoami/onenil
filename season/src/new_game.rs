//! [designed: T169] Stub for the new-game builder. Owner: T206. Until that task lands this
//! returns `Unported("01EF:3CDA")` (F315: `1B55:0BA1` is the number-of-players box, not the builder); the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T206";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:3CDA";

const CLUBS: usize = 176;
const ENTRIES: usize = 200;
const KINDS: usize = 5;
/// The club record's byte of the club's rank (F180, written by `01EF:25FD`).
const RANK: usize = 0x33;
const RECORD: usize = 62;
/// The club record's first staff word (`+0x28`): one word per kind.
const STAFF_WORD: usize = 0x28;

/// `01EF:3CB1` with `3B5C` (F183) [confirmed: archaeology F183, `seg_01EF_06.asm` 3B5C-3CD9]: a new game's staff
/// table `[DS:DCC8]`, five kinds of 200 four-byte entries (entry `200 * kind + n`, `n` = 1 ..= 200, in table order).
/// Byte +3 is the kind; byte +0 is the club `n` for the first 176 and 0 for the last 24; the club's staff word `kind`
/// (`+0x28 + 2 * kind`) becomes the entry's index. A free entry's rating (byte +2) is `random(44)` (draw site
/// `01EF:3BE9`). A club's is `max(1, 177 - rank - 32 * [kind = 1] + d2 - d1)` with `d1` then `d2` two draws of
/// `random(32)` (the sites `3C08` and `3C10` for kind 1, `3C54` and `3C5C` for the others), at most `0xB0`.
/// The rank is the club's byte +0x33, so `01EF:25FD` must have run: this routine reads it, as the original does.
/// A new game makes 5 * (176 * 2 + 24) = 1,880 draws here.
pub fn staff_table(world: &mut GuestWorld, rng: &mut GameRng) {
    for kind in 0..KINDS {
        for n in 1..=ENTRIES {
            let index = ENTRIES * kind + n;
            let at = 4 * index;
            let club = if n <= CLUBS { n as u8 } else { 0 };
            world.set_u8(Region::Dcc8, at + 3, kind as u8);
            world.set_u8(Region::Dcc8, at, club);
            if club == 0 {
                let rating = rng.draw(world.image_mut(), 44, "01EF:3BE9");
                world.set_u8(Region::Dcc8, at + 2, rating as u8);
                continue;
            }
            let word = RECORD * (n - 1) + STAFF_WORD + 2 * kind;
            world.set_u8(Region::Clubs62, word, index as u8);
            world.set_u8(Region::Clubs62, word + 1, (index >> 8) as u8);
            let (s1, s2) = if kind == 1 {
                ("01EF:3C08", "01EF:3C10")
            } else {
                ("01EF:3C54", "01EF:3C5C")
            };
            let d1 = i32::from(rng.draw(world.image_mut(), 32, s1));
            let d2 = i32::from(rng.draw(world.image_mut(), 32, s2));
            let rank = i32::from(world.u8(Region::Clubs62, RECORD * (n - 1) + RANK));
            let base = 0xB1 - rank - if kind == 1 { 0x20 } else { 0 } + d2 - d1;
            world.set_u8(Region::Dcc8, at + 2, base.clamp(1, 0xB0) as u8);
        }
    }
}

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The records the differential's blob holds: the 176 club records and the staff table's 1,001 entries.
const DIFF_STAFF: usize = 1 + KINDS * ENTRIES;
const DIFF_BLOB: usize = 2 + CLUBS * RECORD + 4 * DIFF_STAFF;

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T206.py`): `staff <hex of the
/// blob>` runs `01EF:3CB1` (seed, the 176 club records, the staff table); the answer is the seed and a 32-bit FNV-1a of
/// the club records and the table afterwards.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "staff" {
        return None;
    }
    let hex = words.next()?;
    if hex.len() != 2 * DIFF_BLOB {
        return None;
    }
    let b: Vec<u8> = (0..DIFF_BLOB)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect::<Option<_>>()?;
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).ok()?).ok()?;
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[0], b[1]]));
    let recs = 2 + CLUBS * RECORD;
    w.region_mut(Region::Clubs62)[..CLUBS * RECORD].copy_from_slice(&b[2..recs]);
    w.region_mut(Region::Dcc8)[..4 * DIFF_STAFF].copy_from_slice(&b[recs..]);
    let mut rng = crate::guest_rng();
    staff_table(&mut w, &mut rng);
    let mut all = w.region(Region::Clubs62)[..CLUBS * RECORD].to_vec();
    all.extend_from_slice(&w.region(Region::Dcc8)[..4 * DIFF_STAFF]);
    Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
}
