//! [designed: T169, ported T184] The staff ratings after a result (F223): the first half of `1998:1126`, the moves of the two
//! clubs' first two staff entries by the value gap over 32 and the margin, through `1B55:4A8F`. The player side of `1126`
//! (`10CA` or `0F06`, byte `+6` of the 15-byte records) is not read: [`result`] stops there.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T184";
/// The routine the first call reaches (the player side that follows the moves).
pub const ROUTINE: &str = "1998:0F06";

const CLUB_RECORD: usize = 62;

fn rec(world: &GuestWorld, club: u8, at: usize) -> u8 {
    world.u8(Region::Clubs62, CLUB_RECORD * (usize::from(club) - 1) + at)
}

/// `1B55:265B(club)` (F204 items 1-2): `0xB1 - rank + 0x10 - place`, the place the record's byte `+0x36` or, when 0, byte 5 of the
/// 8-byte record of the club's first squad word. A word of 16 bits.
pub fn value(world: &GuestWorld, club: u8) -> i16 {
    if club == 0 || usize::from(club) > 176 {
        return 0;
    }
    let place = match rec(world, club, 0x36) {
        0 => {
            let first =
                usize::from(world.u16(Region::Clubs62, CLUB_RECORD * (usize::from(club) - 1)));
            i16::from(world.u8(Region::Players8, 8 * first + 5))
        }
        p => i16::from(p),
    };
    0xB1i16 - i16::from(rec(world, club, 0x33)) + 0x10 - place
}

/// `1B55:4A8F(club, v)` (F186, F223 item 4): the ratings of the club's first two staff entries (the words `+0x28` and `+0x2A`,
/// each when not 0) become `clamp(rating + v, 1, 0xB0)`; `v` is a signed word.
pub fn raise(world: &mut GuestWorld, club: u8, v: i16) {
    if club == 0 || usize::from(club) > 176 {
        return;
    }
    for k in 0..2 {
        let word = world.u16(
            Region::Clubs62,
            CLUB_RECORD * (usize::from(club) - 1) + 0x28 + 2 * k,
        );
        if word == 0 {
            continue;
        }
        let at = 4 * usize::from(word) + 2;
        let rating = i32::from(world.u8(Region::Dcc8, at)) + i32::from(v);
        world.set_u8(Region::Dcc8, at, rating.clamp(1, 0xB0) as u8);
    }
}

/// The first half of `1998:1126(home, away)` (F223 items 2-4): with the goals `DS:D086` (home) and `DS:D087` (away) and the gate
/// `DS:D6DD`, when the gate is not 0 the home club's staff moves by `trunc((v(away) - v(home)) / 32)` plus the margin for a win
/// or minus twice it for a defeat, the away club's by `trunc((v(home) - v(away)) / 32)` plus twice the margin for a win or minus
/// it for a defeat.
pub fn moves(world: &mut GuestWorld, home: u8, away: u8, goals_home: u8, goals_away: u8, gate: u8) {
    let m = (i16::from(goals_home) - i16::from(goals_away)).abs();
    let gap = i16::wrapping_sub(value(world, away), value(world, home));
    let mut for_home = gap / 32;
    if goals_home > goals_away {
        for_home = for_home.wrapping_add(m);
    } else {
        for_home = for_home.wrapping_sub(m.wrapping_mul(2));
    }
    let gap = i16::wrapping_sub(value(world, home), value(world, away));
    let mut for_away = gap / 32;
    if goals_away > goals_home {
        for_away = for_away.wrapping_add(m.wrapping_mul(2));
    } else {
        for_away = for_away.wrapping_sub(m);
    }
    if gate != 0 {
        raise(world, home, for_home);
        raise(world, away, for_away);
    }
}

/// `1998:1126`: the moves, then the player side (`10CA` or `0F06`), which is not read.
pub fn result(
    world: &mut GuestWorld,
    home: u8,
    away: u8,
    goals_home: u8,
    goals_away: u8,
    gate: u8,
) -> Result<(), Unported> {
    moves(world, home, away, goals_home, goals_away, gate);
    Err(Unported(ROUTINE))
}

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported("0AB9:9840"))
}

const BLOB: usize = 5 + 176 * 7 + 4 * 1001;

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T184.py`): `ratings <hex>`: the gate,
/// the goals `D086` and `D087`, the home and away clubs, per club its rank, place, words `+0x28` and `+0x2A` and the 5th byte of
/// its first player (7 bytes), the staff table (1001 x 4); the answer is a 32-bit FNV-1a of the staff table afterwards.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "ratings" {
        return None;
    }
    let hex = words.next()?;
    if hex.len() != 2 * BLOB {
        return None;
    }
    let b: Vec<u8> = (0..BLOB)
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
    for c in 0..176usize {
        let r = 5 + 7 * c;
        let at = CLUB_RECORD * c;
        w.set_u8(Region::Clubs62, at + 0x33, b[r]);
        w.set_u8(Region::Clubs62, at + 0x36, b[r + 1]);
        w.set_u16(
            Region::Clubs62,
            at + 0x28,
            u16::from_le_bytes([b[r + 2], b[r + 3]]),
        );
        w.set_u16(
            Region::Clubs62,
            at + 0x2A,
            u16::from_le_bytes([b[r + 4], b[r + 5]]),
        );
        let first = (20 * c + 1) as u16;
        w.set_u16(Region::Clubs62, at, first);
        w.set_u8(Region::Players8, 8 * usize::from(first) + 5, b[r + 6]);
    }
    w.region_mut(Region::Dcc8)[..4 * 1001].copy_from_slice(&b[5 + 176 * 7..]);
    moves(&mut w, b[3], b[4], b[1], b[2], b[0]);
    Some(format!("{}", fnv(&w.region(Region::Dcc8)[..4 * 1001])))
}
