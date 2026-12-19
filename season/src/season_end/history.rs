//! [designed: T197, 2026-12-19] The season end's record and its saves: the history block of `06E8:26C3` (F182, F247: the shift of the thirty records, the year, the champions
//! `246E`, the clubs' best `24E9`, the cup finalists `2207`, the managers' seasons `25E7`/`2593`, the squads' best-player records `1D4F`/`6447`/`6308`), the season-end
//! question and the seasonal game `1B55:7991` (F240) and the autosave (F248, F250). Read from the listing (`seg_06E8_03/04.asm`, `seg_1B55_03/10/12.asm`, `seg_01EF_07.asm`).
//!
//! The record runs on the old season's state (the list, the rows, the calendars and the levels of the last week), after the head has added 1 to the season counter
//! (`01EF:2CE1`, the year word is the counter plus the save's year): T198 calls [`history_record`] there. [`run`] is that call. The finalists of the cups (`State +9 ..= 0x12`)
//! are an input (A6). The saves are values: their bytes and the seasonal file's name; writing them is T199's.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T197";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:26C3";

const RECORD: usize = 0x3B;
const CLUBS: usize = 176;
/// [designed: T237, CLAUDE.md rule 17] `DS:035A`: the first list position of the five divisions
/// [confirmed: F182 item 3], read from the player's own `1-0.EXE`.
fn starts(w: &GuestWorld) -> Result<[usize; 5], Unported> {
    let bytes = w.ds(0x035A, 5).ok_or(NO_EXE)?;
    Ok(std::array::from_fn(|k| usize::from(bytes[k])))
}

/// [designed: T237] `DS:A23C`: the code of a club's level in the history record [confirmed: F182 item 5],
/// read from the player's own `1-0.EXE`.
fn level_codes(w: &GuestWorld) -> Result<&[u8], Unported> {
    w.ds(0xA23C, 8).ok_or(NO_EXE)
}

const NO_EXE: Unported =
    Unported("DS:035A, DS:A23C of 06E8:26C3 (no 1-0.EXE attached, or a short one)");

fn list(w: &GuestWorld, i: usize) -> u8 {
    w.u8(Region::TableOrder, i - 1)
}

/// A club's 62-byte record byte (club 0 reads zeros: the original's address wraps into nothing).
fn rec62(w: &GuestWorld, club: u8, k: usize) -> u8 {
    if club == 0 {
        0
    } else {
        w.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + k)
    }
}

fn cal(w: &GuestWorld, club: u8, week: u8, k: usize) -> u8 {
    w.u8(
        Region::Clubs174,
        174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + k,
    )
}

fn score(w: &GuestWorld, club: u8, week: u8) -> u8 {
    w.u8(
        Region::Clubs58,
        58 * (usize::from(club) - 1) + usize::from(week) - 1,
    )
}

/// `1B55:1735(club, week)`: the club won a single match (the score byte's goals for above against) or the decider marked it 8.
pub fn won(w: &GuestWorld, club: u8, week: u8) -> bool {
    if club == 0 {
        return false;
    }
    let s = score(w, club, week);
    s & 0xF > s >> 4 || cal(w, club, week, 2) >> 4 == 8
}

/// `1B55:1ADA(club, w1, w2)` (F197): the club goes through a two-legged tie.
pub fn advances(w: &GuestWorld, club: u8, w1: u8, w2: u8) -> bool {
    if club == 0 {
        return false;
    }
    let (a, b) = (score(w, club, w1), score(w, club, w2));
    let (gf, ga) = (
        (a & 0xF).wrapping_add(b & 0xF),
        (a >> 4).wrapping_add(b >> 4),
    );
    if gf > ga {
        return true;
    }
    if gf != ga {
        return false;
    }
    let leg = |f: u8| {
        if cal(w, club, w1, 2) & 0xF == f {
            w1
        } else {
            w2
        }
    };
    let (home, away) = (leg(1), leg(0));
    let (away_goals, conceded_at_home) = (score(w, club, away) & 0xF, score(w, club, home) >> 4);
    if away_goals > conceded_at_home {
        return true;
    }
    away_goals == conceded_at_home && cal(w, club, w2, 2) >> 4 == 8
}

fn rec46(club: u8, k: usize) -> usize {
    46 * (usize::from(club) - 1) + k
}

/// `06E8:24E9`: every club's best points (byte `+9`) and goals (word `+10`) of its 46-byte record rise to its league row's.
fn clubs_best(w: &mut GuestWorld) {
    for i in 1..=CLUBS {
        let c = list(w, i);
        if c == 0 {
            continue;
        }
        let at = 12 * (usize::from(c) - 1);
        let (points, goals) = (
            w.u8(Region::Clubs12, at + 1),
            w.u16(Region::Clubs12, at + 8),
        );
        if w.u8(Region::Clubs46, rec46(c, 9)) < points {
            w.set_u8(Region::Clubs46, rec46(c, 9), points);
        }
        if w.u16(Region::Clubs46, rec46(c, 10)) < goals {
            w.set_u16(Region::Clubs46, rec46(c, 10), goals);
        }
    }
}

/// `06E8:2207`: the cups' winners and runners-up into the record's bytes 0-11, their levels' codes into 12-23, and the clubs' title counts.
fn cup_finalists(w: &mut GuestWorld) -> Result<(), Unported> {
    // (the kind, the record's first byte, the state bytes of the two finalists, the test: a single match of this week, or the final's two legs)
    #[derive(Clone, Copy)]
    enum Test {
        Single(u8),
        Legs,
    }
    let plan: [(usize, usize, [usize; 2], Test); 5] = [
        (0, 3, [0x0F, 0x10], Test::Single(0x25)),
        (2, 4, [0x11, 0x12], Test::Single(0x33)),
        (6, 6, [0x09, 0x0A], Test::Single(0x39)),
        (8, 7, [0x0B, 0x0C], Test::Single(0x30)),
        (10, 8, [0x0D, 0x0E], Test::Legs),
    ];
    for (base, _kind, sources, test) in plan {
        for at in sources {
            let club = w.u8(Region::State, at);
            let result = match test {
                Test::Single(week) => won(w, club, week),
                Test::Legs => advances(w, club, 0x30, 0x35),
            };
            w.set_u8(Region::Dcbc, base + usize::from(result), club);
        }
    }
    for (_, m, _, _) in plan {
        for j in 0..2usize {
            let club = w.u8(Region::Dcbc, 2 * m + j - 6);
            let level = usize::from(rec62(w, club, 0x37));
            let code = *level_codes(w)?.get(level).ok_or(Unported("06E8:2207"))?;
            w.set_u8(Region::Dcbc, 2 * m + j + 6, code);
        }
    }
    for (_, m, _, _) in plan {
        for j in 0..2usize {
            let club = w.u8(Region::Dcbc, 2 * m + j - 6);
            if club == 0 {
                continue;
            }
            let k = if m <= 4 { 5 + j } else { 7 + j };
            w.add_u8(Region::Clubs46, rec46(club, k), 1);
        }
    }
    Ok(())
}

/// `06E8:246E`: the first three clubs of each of the five divisions (`DS:035A`) into the record's bytes `0x18 + 3k`; the first club's title count `+k`.
fn champions(w: &mut GuestWorld) -> Result<(), Unported> {
    for (k, start) in starts(w)?.into_iter().enumerate() {
        for j in 0..3 {
            let club = list(w, start + j);
            w.set_u8(Region::Dcbc, 0x18 + 3 * k + j, club);
        }
        let first = w.u8(Region::Dcbc, 0x18 + 3 * k);
        if first != 0 {
            w.add_u8(Region::Clubs46, rec46(first, k), 1);
        }
    }
    Ok(())
}

/// `06E8:2593(club, kind)`: the calendar weeks 1 ..= 0x3A of the club with this kind and an opponent.
fn weeks_of_kind(w: &GuestWorld, club: u8, kind: u8) -> u8 {
    (1..=0x3Au8)
        .filter(|&week| cal(w, club, week, 0) == kind && cal(w, club, week, 1) != 0)
        .count() as u8
}

/// `06E8:25E7`: each human manager's 9-byte entry at `+0x20 + 9 m`: the club's level, place and number, and its weeks of each competition.
fn managers_seasons(w: &mut GuestWorld) {
    for m in 1..=usize::from(w.u8(Region::State, 3)) {
        let club = w.u8(Region::HumanClubs, m - 1);
        if club == 0 {
            continue;
        }
        let at = 0x20 + 9 * m;
        w.set_u8(Region::Dcbc, at + 2, club);
        let (level, place) = (rec62(w, club, 0x37), rec62(w, club, 0x36));
        w.set_u8(Region::Dcbc, at, level);
        w.set_u8(Region::Dcbc, at + 1, place);
        for kind in [3u8, 4, 6, 7, 8] {
            let n = weeks_of_kind(w, club, kind);
            w.set_u8(Region::Dcbc, at + usize::from(kind), n);
        }
    }
}

/// One of the three best-player entries of a club's 46-byte record (`06E8:6308`): the id, the value, the name class and the position byte.
fn write_entry(w: &mut GuestWorld, club: u8, entry: usize, id: u16, value: u16) {
    let at = rec46(club, entry);
    w.set_u16(Region::Clubs46, at, id);
    w.set_u16(Region::Clubs46, at + 2, value);
    let class = w.u8(Region::Initials, usize::from(id));
    w.set_u8(Region::Clubs46, at + 4, class);
    let position = w.u8(Region::Players8, 8 * usize::from(id) + 7);
    w.set_u8(Region::Clubs46, at + 5, position);
}

/// `1B55:6447(id, club, 0, 0, 0)` (F191): the three records of the club's best players, each only rising (strictly).
fn best_player(w: &mut GuestWorld, id: u16, club: u8) {
    let p15 = 15 * usize::from(id);
    let v0 = w.u16(Region::Players15, p15);
    if v0 > w.u16(Region::Clubs46, rec46(club, 0x2A)) {
        write_entry(w, club, 0x28, id, v0);
    }
    if w.u8(Region::Players8, 8 * usize::from(id) + 7) == 0 {
        return;
    }
    let v1 = u16::from(w.u8(Region::Players15, p15 + 5));
    if v1 > w.u16(Region::Clubs46, rec46(club, 0x1E)) {
        write_entry(w, club, 0x1C, id, v1);
    }
    let v2 = w.u16(Region::Players15, p15 + 2);
    if v2 > w.u16(Region::Clubs46, rec46(club, 0x24)) {
        write_entry(w, club, 0x22, id, v2);
    }
}

/// `06E8:1D4F(list, club)`: `6447` for each of the 20 slots that is not empty.
fn squad_records(w: &mut GuestWorld, words: [u16; 20], club: u8) {
    if club == 0 {
        return;
    }
    for id in words {
        if id != 0 {
            best_player(w, id, club);
        }
    }
}

/// `06E8:26C3` (F182, F247): the new season's history record, first in the block of thirty. The season counter is already the new one.
pub fn history_record(world: &mut GuestWorld) -> Result<(), Unported> {
    let block = world.region_mut(Region::Dcbc);
    block.copy_within(0..0x6AF, RECORD);
    block[..RECORD].fill(0);
    let year = u16::from(world.u8(Region::State, 1)).wrapping_add(world.u16(Region::HeaderYear, 0));
    world.set_u16(Region::Dcbc, 0x27, year);
    clubs_best(world);
    cup_finalists(world)?;
    champions(world)?;
    managers_seasons(world);
    for i in 1..=CLUBS {
        let c = list(world, i);
        if c == 0 {
            continue;
        }
        let at = 62 * (usize::from(c) - 1);
        let words: [u16; 20] = std::array::from_fn(|k| world.u16(Region::Clubs62, at + 2 * k));
        squad_records(world, words, c);
    }
    // the human managers' own second squads: the loop runs once per manager and takes the manager of the turn (State +4) each time
    for m in 1..=usize::from(world.u8(Region::State, 3)) {
        if world.u8(Region::HumanClubs, m - 1) == 0 {
            continue;
        }
        let turn = usize::from(world.u8(Region::State, 4));
        let at = 0x30 + 0x28 * turn;
        let words: [u16; 20] = std::array::from_fn(|k| world.u16(Region::State, at + 2 * k));
        let club = if turn == 0 {
            0
        } else {
            world.u8(Region::HumanClubs, turn - 1)
        };
        squad_records(world, words, club);
    }
    Ok(())
}

/// The season end's record (the new season's head calls `26C3` after adding 1 to the season counter).
pub fn run(world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    history_record(world)
}

// --- the saves (F240, F248) ------------------------------------------------------------------------

/// The last week of a season: the advance asks the season-end question when the week byte reaches it (`01EF:4E75`).
pub const LAST_WEEK: u8 = 0x3A;

/// A game file to write: its name beside the main save and the 28 blocks of F03.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// [designed] The season-end question `Do you want to save the full seasonal information`: the first answer of the inputs, a key; `Y` and `y` say yes, any
/// other key (`Escape`, `N`, `n`) or no answer says no (`232A:06E5`, F240 item 2).
pub fn wants_seasonal_save(inputs: &Inputs) -> bool {
    matches!(inputs.answers.first(), Some(b'Y' | b'y'))
}

/// `1B55:795A` and the name of `1B55:7991` (F240 item 3): the part of the game's file name before its first point (at most 15 characters), a point, the two digits of
/// the year (`State +1` plus the save's year less 1) and the cut to 12 characters. The game `SAVE1.1-0` of 1995 gives `SAVE1.95`.
pub fn seasonal_name(world: &GuestWorld, game_name: &str) -> String {
    let base: String = game_name
        .split('.')
        .next()
        .unwrap_or("")
        .chars()
        .take(15)
        .collect();
    let year = u16::from(world.u8(Region::State, 1))
        .wrapping_add(world.u16(Region::HeaderYear, 0))
        .wrapping_sub(1);
    format!("{base}.{:02}", year % 100)
        .chars()
        .take(12)
        .collect()
}

/// `1B55:7991` (F240): when the answer is yes, the whole game once more under the seasonal name with the week byte one lower (`0x39`); the week byte is then set
/// to the constant `0x3A`. With no answer to yes the game is left alone and there is no file.
pub fn seasonal_save(world: &mut GuestWorld, game_name: &str, inputs: &Inputs) -> Option<SaveFile> {
    if !wants_seasonal_save(inputs) {
        return None;
    }
    let week = world.u8(Region::State, 0);
    world.set_u8(Region::State, 0, week.wrapping_sub(1));
    let bytes = world.to_save_bytes();
    let name = seasonal_name(world, game_name);
    world.set_u8(Region::State, 0, LAST_WEEK);
    Some(SaveFile { name, bytes })
}

/// `0006:1D1C-1D2A` (F248): after a week advance, with `Auto save game` on (`State +0xF4` not 0), the game is written under its own name; the file is the state at the
/// end of the advance (before the Players screen's reorder, F250).
pub fn autosave(world: &GuestWorld, game_name: &str) -> Option<SaveFile> {
    (world.u8(Region::State, 0xF4) != 0).then(|| SaveFile {
        name: game_name.to_string(),
        bytes: world.to_save_bytes(),
    })
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// [designed: T237] The differential reads the data-segment bytes from the player's own `1-0.EXE` in
/// `.cache` (`ONENIL_EXE` overrides); without it the differential answers nothing.
fn diff_exe() -> Option<std::sync::Arc<onenil_campaign::exe::Exe>> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<std::sync::Arc<onenil_campaign::exe::Exe>>> = OnceLock::new();
    EXE.get_or_init(|| {
        let path = std::env::var_os("ONENIL_EXE")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                // beside the crate, or (a copy of the crate under a temporary directory) from the cwd up
                let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                let cwd = std::env::current_dir().ok()?;
                [here]
                    .into_iter()
                    .chain(cwd.ancestors().map(std::path::Path::to_path_buf))
                    .map(|d| d.join(".cache/One-Nil96/1-0.EXE"))
                    .find(|p| p.exists())
            })?;
        onenil_campaign::exe::Exe::load(path)
            .ok()
            .map(std::sync::Arc::new)
    })
    .clone()
}

/// The clubs whose calendars and score bytes the differential's world holds.
const NC: usize = 48;
/// The players whose records it holds (ids 1 ..= 80).
const NP: usize = 81;
/// The size of the differential's world blob.
pub const DIFF_BLOB: usize =
    30 * RECORD + 2 + 0x100 + 176 + 2 + 176 * (12 + 46 + 62) + NC * (174 + 58) + NP * (8 + 15 + 1);

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T197.py`): `record <hex of the blob>` runs `06E8:26C3`; the answer is a hash
/// of the history block and the clubs' 46-byte records. `save <game name> <hex of the blob>` answers the seasonal file's name.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let (name, hex) = match op {
        "record" => (None, words.next()?),
        "save" => {
            let name = words.next()?;
            (Some(name), words.next()?)
        }
        _ => return None,
    };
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
    let mut w = GuestWorld::load(save, League::new(data).ok()?)
        .ok()?
        .with_exe(diff_exe()?);
    let mut at = 0;
    let mut take = |n: usize| {
        let s = &b[at..at + n];
        at += n;
        s
    };
    w.region_mut(Region::Dcbc)[..30 * RECORD].copy_from_slice(take(30 * RECORD));
    let year = take(2);
    w.set_u16(
        Region::HeaderYear,
        0,
        u16::from_le_bytes([year[0], year[1]]),
    );
    w.region_mut(Region::State)
        .copy_from_slice(&take(0x100)[..247]);
    w.region_mut(Region::TableOrder)[..176].copy_from_slice(take(176));
    w.region_mut(Region::HumanClubs)[..2].copy_from_slice(take(2));
    w.region_mut(Region::Clubs12)[..176 * 12].copy_from_slice(take(176 * 12));
    w.region_mut(Region::Clubs46)[..176 * 46].copy_from_slice(take(176 * 46));
    w.region_mut(Region::Clubs62)[..176 * 62].copy_from_slice(take(176 * 62));
    w.region_mut(Region::Clubs174)[..NC * 174].copy_from_slice(take(NC * 174));
    w.region_mut(Region::Clubs58)[..NC * 58].copy_from_slice(take(NC * 58));
    w.region_mut(Region::Players8)[..NP * 8].copy_from_slice(take(NP * 8));
    w.region_mut(Region::Players15)[..NP * 15].copy_from_slice(take(NP * 15));
    w.region_mut(Region::Initials)[..NP].copy_from_slice(take(NP));
    if let Some(name) = name {
        return Some(seasonal_name(&w, name));
    }
    history_record(&mut w).ok()?;
    let mut all = w.region(Region::Dcbc)[..30 * RECORD].to_vec();
    all.extend_from_slice(&w.region(Region::Clubs46)[..176 * 46]);
    Some(fnv(&all).to_string())
}
