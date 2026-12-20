//! [designed: T169, ported T184] The staff ratings after a result (F223): the first half of `1998:1126` (the moves of the two
//! clubs' first two staff entries by the value gap over 32 and the margin, through `1B55:4A8F`) and, from F296 (T301), its player
//! side (`0F06` or `10CA` with `0E25`, `0F7E`, `0DD5`, `0DAE`: the rating byte `+6` of the 15-byte records).
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T184";
/// The routine the first call reaches (the player side that follows the moves).
pub const ROUTINE: &str = "0AB9:9840";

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
pub fn moves(
    world: &mut GuestWorld,
    home: u8,
    away: u8,
    goals_home: u8,
    goals_away: u8,
    gate: u8,
) -> (i16, i16) {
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
    (for_home, for_away)
}

/// The match's runtime cells of the data segment that the player side of `1126` reads (F296): the save does not hold them, the
/// shown or headless match leaves them. `scores` is the word table `DS:D146` (`40 * side + 2 * position`, position 1 ..= 20),
/// `flags` the bytes `DS:D0C4` and `D0C5`, `teams` the words `DS:D6E4` and `DS:D6E6`, `d075` the byte `DS:D075`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchCells {
    pub scores: [i16; 41],
    pub flags: [u8; 2],
    pub teams: [u16; 2],
    pub d075: u8,
}

impl Default for MatchCells {
    fn default() -> Self {
        Self {
            scores: [0; 41],
            flags: [0; 2],
            teams: [0; 2],
            d075: 0,
        }
    }
}

/// `1998:0DD5(player)` (F261): the step of a rating byte `p15[6]`: 2 below 8, 1 below 0x10, 0 below 0x18, else -1 (signed bytes).
fn step(world: &GuestWorld, id: u16) -> i16 {
    match world.u8(Region::Players15, 15 * usize::from(id) + 6) as i8 {
        ..=7 => 2,
        8..=15 => 1,
        16..=23 => 0,
        _ => -1,
    }
}

/// `1998:0DAE`: a signed byte clamped to 1 ..= 32.
fn clamp32(v: i16) -> u8 {
    (v as u8 as i8).clamp(1, 0x20) as u8
}

/// `1998:0E25(player, sign, spread)` (F296 item 1): the rating byte `+6` moves by the step and by the difference of two draws:
/// for a positive sign `random(2)` (`a`) then `random(spread + 2)` (`b`): `+ b - a`; for a negative one `- b + a`; for 0 two
/// draws of `random(spread + 2)`, `a` then `b`: `+ b - a` (0E25-0F02); each adds the step.
fn rating_step(world: &mut GuestWorld, rng: &mut GameRng, id: u16, sign: i16, spread: i16) {
    let t = step(world, id);
    let at = 15 * usize::from(id) + 6;
    let r = i16::from(world.u8(Region::Players15, at) as i8);
    let n = spread.wrapping_add(2) as u16;
    let v = if sign > 0 {
        let a = rng.draw(world.image_mut(), 2, "1998:0E51") as i16;
        let b = rng.draw(world.image_mut(), n, "1998:0E5D") as i16;
        r.wrapping_add(b).wrapping_sub(a).wrapping_add(t)
    } else if sign < 0 {
        let a = rng.draw(world.image_mut(), 2, "1998:0E96") as i16;
        let b = rng.draw(world.image_mut(), n, "1998:0EA2") as i16;
        r.wrapping_sub(b).wrapping_add(a).wrapping_add(t)
    } else {
        let a = rng.draw(world.image_mut(), n, "1998:0ED8") as i16;
        let b = rng.draw(world.image_mut(), n, "1998:0EE4") as i16;
        r.wrapping_add(b).wrapping_sub(a).wrapping_add(t)
    };
    world.set_u8(Region::Players15, at, clamp32(v));
}

fn squad_word(world: &GuestWorld, club: u8, position: usize) -> u16 {
    world.u16(
        Region::Clubs62,
        CLUB_RECORD * (usize::from(club) - 1) + 2 * (position - 1),
    )
}

/// `1998:0F06` (F296 item 1): for the positions 1 ..= 11 the home player, then the away player, step by their club's move.
fn side_one(world: &mut GuestWorld, rng: &mut GameRng, home: u8, away: u8, moves: (i16, i16)) {
    for position in 1..=11 {
        let id = squad_word(world, home, position);
        rating_step(world, rng, id, moves.0, moves.0.wrapping_abs());
        let id = squad_word(world, away, position);
        rating_step(world, rng, id, moves.1, moves.1.wrapping_abs());
    }
}

/// `1998:0F7E(player, position)` (F296 item 3): the offered value of the player's class steps his rating byte `+6`.
fn offered(world: &mut GuestWorld, cells: &MatchCells, id: u16, position: usize) {
    if id == 0 {
        return;
    }
    let p15 = |k: usize| world.u8(Region::Players15, 15 * usize::from(id) + k);
    if position >= 12 && p15(0xB) & 0x04 == 0 {
        return;
    }
    let p8 = |k: usize| world.u8(Region::Players8, 8 * usize::from(id) + k);
    let team = u16::from(p8(0));
    let mut value = if p8(7) == 0 && cells.flags[usize::from(team == cells.teams[0])] == 0 {
        0x190
    } else {
        let side = usize::from(team == cells.teams[1]);
        cells.scores[20 * side + position].wrapping_sub(0x37)
    };
    if value > 0x1388 {
        value = value.wrapping_sub(0x2710);
    }
    let class: i16 = match value {
        ..=-51 => -4,
        -50..=-1 => -3,
        0..=19 => -2,
        20..=39 => -1,
        40..=79 => 0,
        80..=149 => 1,
        150..=299 => 2,
        _ => 3,
    };
    let at = 15 * usize::from(id) + 6;
    let r = i16::from(world.u8(Region::Players15, at) as i8);
    let t = step(world, id);
    world.set_u8(
        Region::Players15,
        at,
        clamp32(r.wrapping_add(class).wrapping_add(t)),
    );
}

/// `1998:10CA` (F296 item 2): for the positions 1 ..= 20 the home player's offered value, then the away player's.
fn side_two(world: &mut GuestWorld, cells: &MatchCells, home: u8, away: u8) {
    for position in 1..=20 {
        let id = squad_word(world, home, position);
        offered(world, cells, id, position);
        let id = squad_word(world, away, position);
        offered(world, cells, id, position);
    }
}

/// `1998:1126(home, away)`: the staff moves, then the player side: `10CA` when either club's byte `+0x3A` is set (`1B99`) and
/// `DS:D075` is 0, else `0F06`.
pub fn result(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    cells: &MatchCells,
    home: u8,
    away: u8,
    goals: (u8, u8),
    gate: u8,
) {
    let moved = moves(world, home, away, goals.0, goals.1, gate);
    if crate::week::matchday::flagged(world, home, away) && cells.d075 == 0 {
        side_two(world, cells, home, away);
    } else {
        side_one(world, rng, home, away, moved);
    }
}

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported("0AB9:9840"))
}

const BASE: usize = 5 + 176 * 7 + 4 * 1001;
/// The player side's part of the blob: the seed (2), the two clubs' byte `+0x3A` (2), the two clubs' 20 slots of 6 bytes (word, `p8[0]`, `p8[7]`, `p15[6]`, `p15[0xB]`),
/// the cells (`D0C4` 2, `D6E4`/`D6E6` 4, `D075` 1, `D146` 41 words).
const BLOB: usize = BASE + 2 + 2 + 2 * 20 * 6 + 2 + 4 + 1 + 82;

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T184.py`): `ratings <hex>`: the gate,
/// the goals `D086` and `D087`, the home and away clubs, per club its rank, place, words `+0x28` and `+0x2A` and the 5th byte of
/// its first player (7 bytes), the staff table (1001 x 4), then the player side's part: the answer is the seed and a 32-bit FNV-1a of the staff table and the 15-byte records afterwards.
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
    w.region_mut(Region::Dcc8)[..4 * 1001].copy_from_slice(&b[5 + 176 * 7..BASE]);
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[BASE], b[BASE + 1]]));
    w.set_u8(
        Region::Clubs62,
        CLUB_RECORD * (usize::from(b[3]) - 1) + 0x3A,
        b[BASE + 2],
    );
    w.set_u8(
        Region::Clubs62,
        CLUB_RECORD * (usize::from(b[4]) - 1) + 0x3A,
        b[BASE + 3],
    );
    let mut at = BASE + 4;
    for club in [b[3], b[4]] {
        for k in 0..20usize {
            let word = u16::from_le_bytes([b[at], b[at + 1]]);
            w.set_u16(
                Region::Clubs62,
                CLUB_RECORD * (usize::from(club) - 1) + 2 * k,
                word,
            );
            let id = usize::from(word);
            w.set_u8(Region::Players8, 8 * id, b[at + 2]);
            w.set_u8(Region::Players8, 8 * id + 7, b[at + 3]);
            w.set_u8(Region::Players15, 15 * id + 6, b[at + 4]);
            w.set_u8(Region::Players15, 15 * id + 0xB, b[at + 5]);
            at += 6;
        }
    }
    let mut cells = MatchCells {
        flags: [b[at], b[at + 1]],
        teams: [
            u16::from_le_bytes([b[at + 2], b[at + 3]]),
            u16::from_le_bytes([b[at + 4], b[at + 5]]),
        ],
        d075: b[at + 6],
        ..MatchCells::default()
    };
    at += 7;
    for (i, score) in cells.scores.iter_mut().enumerate() {
        *score = i16::from_le_bytes([b[at + 2 * i], b[at + 2 * i + 1]]);
    }
    let mut rng = crate::guest_rng();
    result(&mut w, &mut rng, &cells, b[3], b[4], (b[1], b[2]), b[0]);
    let mut all = w.region(Region::Dcc8)[..4 * 1001].to_vec();
    all.extend_from_slice(&w.region(Region::Players15)[..15 * 3521]);
    Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
}
