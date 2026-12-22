//! [designed: T169] Stub for the new-game builder. Owner: T206. Until that task lands this
//! returns `Unported("01EF:3CDA")` (F315: `1B55:0BA1` is the number-of-players box, not the builder); the port edits only this file.
use crate::season_end::clubs::Clubs;
use crate::season_end::head::Head;
use crate::season_end::players::Players;
use crate::week::cups::Cups;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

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

/// The squad size by division level `DS:A262 + level` [confirmed: F187 item 1, `1B55:62B2`], the formation rows `DS:9404`
/// (14 bytes a row), the slot map `DS:0D84`, the bases `DS:12DE` (age) and `DS:12CE` (rating), the divisors `DS:12CF`
/// and the flag `DS:0DA4` are read from the player's own `1-0.EXE` (CLAUDE.md rule 17); none is copied here.
fn table(world: &GuestWorld, at: usize, n: usize, what: &'static str) -> Result<Vec<u8>, Unported> {
    world.ds(at, n).map(<[u8]>::to_vec).ok_or(Unported(what))
}

/// `1B55:6284` with `56E7` and `5516` (F187): every club's squad of a new game. For the clubs `c` = 1 ..= 176 the squad size
/// is `DS:A262[level]`, the words are the ids `20 * (c - 1) + k`, and each player is set up by `56E7`, each seeded by his id.
/// [confirmed: F187] The age `p8[1]` and the base rating `p8[3]` of a player exist before `56E7` (the original reads them,
/// and draws an age only when the byte is 0): they are the league file's pairs, which the loader put in the records ([`load_pairs`],
/// F351, F399 item 4); this routine reads the world's player records. [designed] Where the base rating is 0 and `DS:0DA4` is 0 the
/// original reads `[DS:D78F]`, a byte past the executable's initialised data that nothing ported writes: the routine stops there
/// (`Unported("DS:D78F")`) rather than invent it.
pub fn players(world: &mut GuestWorld, rng: &mut GameRng) -> Result<(), Unported> {
    let mut p = Players::new(world, rng)?;
    let sizes = table(p.world, 0xA262, 7, "DS:A262 (no 1-0.EXE attached)")?;
    let rows = table(p.world, 0x9404, 14 * 32, "DS:9404 formation rows")?;
    let slots = table(p.world, 0x0D84, 21, "DS:0D84 slot map")?;
    let age_base = table(p.world, 0x12DE, 2, "DS:12DE age bases")?;
    let rating_base = table(p.world, 0x12CE, 2, "DS:12CE rating bases")?;
    let divisors = table(p.world, 0x12CF, 14, "DS:12CF divisors")?;
    let flag = table(p.world, 0x0DA4, 1, "DS:0DA4")?[0];
    for club in 1..=CLUBS {
        let rec = RECORD * (club - 1);
        let level = usize::from(p.world.u8(Region::Clubs62, rec + 0x37));
        let size = *sizes.get(level).ok_or(Unported("DS:A262 past the table"))?;
        p.world.set_u8(Region::Clubs62, rec + 0x32, size);
        for k in 1..=usize::from(size) {
            let id = (20 * (club - 1) + k) as u16;
            p.world.set_u16(Region::Clubs62, rec + 2 * (k - 1), id);
        }
        for k in 1..=usize::from(size) {
            let id = (20 * (club - 1) + k) as u16;
            // 574A: the seed is the player's id; 5753: his club
            p.world.set_u16(Region::Seed, 0, id);
            p.set_p8(id, 0, club as u8);
            let formation = usize::from(p.world.league_region(LeagueRegion::ClubBlockC)[club - 1]);
            let slot = if k < 14 { k } else { usize::from(slots[k]) };
            let position = *rows
                .get(14 * formation + slot)
                .ok_or(Unported("DS:9404 past the rows"))?;
            p.set_p8(id, 7, position);
            p.set_p8(id, 6, position);
            let v = p.draw(16, "1B55:57BB") as u8;
            p.set_p8(id, 5, v);
            let kp = usize::from(position == 0);
            if p.p8(id, 1) == 0 {
                let r1 = p.draw(7, "1B55:57D0") as u8;
                let r2 = p.draw(7, "1B55:57D8") as u8;
                p.set_p8(id, 1, age_base[kp].wrapping_sub(r2).wrapping_add(r1));
            }
            // 535B
            let age = p.p8(id, 1);
            let ra = p.draw(3, "1B55:5378") as u8;
            let rb = p.draw(3, "1B55:5380") as u8;
            let mut r = rating_base[kp].wrapping_add(rb).wrapping_sub(ra);
            while i32::from(r) + 6 < i32::from(age) {
                r = r.wrapping_add(1);
            }
            p.set_p8(id, 2, r);
            if flag != 0 {
                let rank = p.world.u8(Region::Clubs62, rec + 0x33);
                p.set_p8(id, 3, 0xB0u8.wrapping_sub(rank).wrapping_add(0x50));
            } else if p.p8(id, 3) == 0 {
                return Err(Unported("DS:D78F"));
            }
            p.age_penalty(id);
            let rating = p.p8(id, 4);
            p.set_p15(id, 9, rating);
            let v = p.draw(32, "1B55:5887") as u8;
            p.set_p15(id, 6, v);
            if p.rng
                .chance(p.world.image_mut(), u16::from(size), "1B55:58B1")
            {
                p.set_p15(id, 0xD, 2);
            } else {
                p.contract(id);
            }
            let v = p.draw(57, "1B55:58EA") as u8;
            let c = p.p15(id, 0xC).wrapping_sub(v);
            p.set_p15(id, 0xC, c);
            if p.p8(id, 4) > 0xB4 {
                let bits = p.p15(id, 0xB);
                p.set_p15(id, 0xB, bits | 1);
            }
            p.role_bits(id);
            p.fitness_reset(id);
            words_5516(&mut p, id, &divisors)?;
        }
    }
    Ok(())
}

/// `1B55:5516(id)` (F187 item 2.12): the seed is the id again; the word `p15[0..1]` is the sum of a `random(32)` for each
/// age from 20 to the player's age whose `random(2)` is 1, and `p15[2..3]` follows from it.
fn words_5516(p: &mut Players, id: u16, divisors: &[u8]) -> Result<(), Unported> {
    p.world.set_u16(Region::Seed, 0, id);
    p.set_p15(id, 0, 0);
    p.set_p15(id, 1, 0);
    p.set_p15(id, 2, 0);
    p.set_p15(id, 3, 0);
    let age = u16::from(p.p8(id, 1));
    let mut w: u16 = 0;
    if age >= 20 {
        for _ in 20..=age {
            if p.rng.coin(p.world.image_mut(), "1B55:5575") {
                w = w.wrapping_add(p.draw(32, "1B55:5580"));
            }
        }
    }
    p.world.set_u16(Region::Players15, 15 * usize::from(id), w);
    if w == 0 {
        return Ok(());
    }
    let position = usize::from(p.p8(id, 7));
    if position == 0 {
        let a1 = p.draw(w >> 1, "1B55:55B2");
        let a2 = p.draw(w, "1B55:55C0");
        let v = w.wrapping_add(a2).wrapping_sub(a1);
        p.world
            .set_u16(Region::Players15, 15 * usize::from(id) + 2, v);
    } else {
        let div = *divisors
            .get(position)
            .filter(|d| **d != 0)
            .ok_or(Unported("DS:12CF divisor"))?;
        let q = w / u16::from(div);
        let a1 = p.draw(((q as i16) / 2) as u16, "1B55:560C");
        let a2 = p.draw(q, "1B55:5615");
        let v = (q.wrapping_add(a2).wrapping_sub(a1)) as i16;
        if v > 0 {
            p.world
                .set_u16(Region::Players15, 15 * usize::from(id) + 2, v as u16);
        }
    }
    Ok(())
}

/// `01EF:3CDA`'s own writes (F315 item 2) [confirmed: `seg_01EF_06.asm` 3CDA-3DCB]: the human clubs `DS:DCBA` and `DCBB` are 0;
/// the game state's byte +4 is 1 and +2 is 7; for the list places `i` = 0x11 ..= 0x14 the club's byte +0x38 is `DS:[0x2A1 + i]`;
/// for the places 1 ..= 0xB0 its byte +0x39 is `DS:[0x93F7 + f]` with `f` the club's formation byte; the 0x25-byte block at the
/// state's +0xA8 gets its last 8 bytes (+0xC5) and the bytes +0x18, +0x19, +0x15 and +0x04 set to 1 (`24BC:0222`), and is
/// moved to +0xCD (`26C9:0A12`). The tables come from the player's `1-0.EXE`.
pub fn builder_writes(world: &mut GuestWorld) -> Result<(), Unported> {
    let none = Unported("DS:02A1 / DS:93F7 (no 1-0.EXE attached, or a short one)");
    world.set_u8(Region::HumanClubs, 0, 0);
    world.set_u8(Region::HumanClubs, 1, 0);
    world.set_u8(Region::State, 4, 1);
    world.set_u8(Region::State, 2, 7);
    for i in 0x11..=0x14usize {
        let club = usize::from(world.u8(Region::TableOrder, i - 1));
        let v = world.ds(0x2A1 + i, 1).ok_or(none)?[0];
        world.set_u8(Region::Clubs62, RECORD * (club - 1) + 0x38, v);
    }
    for i in 1..=0xB0usize {
        let club = usize::from(world.u8(Region::TableOrder, i - 1));
        let f = usize::from(world.league_region(LeagueRegion::ClubBlockC)[club - 1]);
        let v = world.ds(0x93F7 + f, 1).ok_or(none)?[0];
        world.set_u8(Region::Clubs62, RECORD * (club - 1) + 0x39, v);
    }
    for k in 0x1D..0x1D + 8 {
        world.set_u8(Region::State, 0xA8 + k, 1);
    }
    for k in [0x18, 0x19, 0x15, 0x04] {
        world.set_u8(Region::State, 0xA8 + k, 1);
    }
    let block: Vec<u8> = world.region(Region::State)[0xA8..0xA8 + 0x25].to_vec();
    world.region_mut(Region::State)[0xCD..0xCD + 0x25].copy_from_slice(&block);
    Ok(())
}

/// The answers a new game takes from outside the original's code: the two seeds (the program's start seed, which `3CB1`'s
/// draws use, and the seed `Randomize` leaves, `26C9:181A`, the DOS clock) and the club each human manager chooses in the
/// club browser (`0006:07A1`, mode 0). [designed] A missing answer stops the build naming what is missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answers {
    pub start_seed: Option<u16>,
    pub randomize_seed: Option<u16>,
    pub clubs: Vec<u8>,
}

/// [confirmed: archaeology F399 items 2-3, T404] The generator's seed at a clock `hour:minute`: `DS:A51C = hour << 8 | minute`; the
/// seconds are stored in `A51E` and never read. The first 1,977 draws of a new game use the title state's own seed
/// ([`TITLE_STATE_SEED`], the minute of that state's start), the draws from number 1,977 on the seed `Randomize` (`01EF:2CF7`) leaves.
pub const fn clock_seed(hour: u8, minute: u8) -> u16 {
    (hour as u16) << 8 | minute as u16
}

/// [confirmed: F399 item 3, in all four runs] The first draw's seed in the pinned title state of the oracle: 12:29 as `hour:minute`.
pub const TITLE_STATE_SEED: u16 = clock_seed(12, 29);

impl Answers {
    /// The seeds of a clock: the program's start (`start`: hour, minute) and the moment `Randomize` is called (`new_game`).
    pub fn with_clocks(start: (u8, u8), new_game: (u8, u8), clubs: Vec<u8>) -> Self {
        Self {
            start_seed: Some(clock_seed(start.0, start.1)),
            randomize_seed: Some(clock_seed(new_game.0, new_game.1)),
            clubs,
        }
    }
}

/// `1B55:0730`, the league-file loader's pairs (F351, F399 item 4, F411): for k = 1 ..= 3920 the byte `+1` (age) of player `k`'s 8-byte
/// record is the league file's R20 byte `2k - 2` and the byte `+3` (the base rating) is `2k - 1`. The loader writes no other byte of the
/// records, and nothing overwrites these before week 0.
pub fn load_pairs(world: &mut GuestWorld) {
    let pairs = world.league_region(LeagueRegion::PlayerPairs).to_vec();
    for k in 1..=3_920usize {
        world.set_u8(Region::Players8, 8 * k + 1, pairs[2 * k - 2]);
        world.set_u8(Region::Players8, 8 * k + 3, pairs[2 * k - 1]);
    }
}

/// The new game's build: `01EF:3CDA`'s own writes, `25FD` (the clubs' scores and ranks), `3CB1` (the staff table) and
/// `2CD1` of the first season (F171: the week 0, the season counter 1, the entrants, the calendar, the levels, the players
/// `1B55:6284` where later seasons age them, the first cup rounds, the places' byte +0x38, the blend and the club links), then
/// the manager loop `0006:0B57` up to its first unread routine. Every unread step stops, naming it: the start seed
/// (`Unported("start seed (A11)")`), `Randomize` (`26C9:181A`), the club browser (`0006:07A1`, when `answers.clubs` lacks the
/// manager's club), `0006:0AA0`, and the base rating `0` the league file may hold, where the original reads the unwritten byte `DS:D78F` ([`players`]).
pub fn build(world: &mut GuestWorld, rng: &mut GameRng, answers: &Answers) -> Result<(), Unported> {
    let start = answers.start_seed.ok_or(Unported("start seed (A11)"))?;
    let randomize = answers.randomize_seed.ok_or(Unported(RANDOMIZE))?;
    // [designed: T240] a league file cut inside R20 passes the machine's load; it is refused here
    if world.try_league_region(LeagueRegion::PlayerPairs).is_none() {
        return Err(Unported("the league file is cut short"));
    }
    load_pairs(world);
    builder_writes(world)?;
    rng.set_seed(world.image_mut(), start);
    Clubs::new(world, rng)?.score_and_rank();
    staff_table(world, rng);
    world.set_u8(Region::State, 0, 0);
    let season = world.u8(Region::State, 1).wrapping_add(1);
    world.set_u8(Region::State, 1, season);
    if season != 1 {
        return Err(Unported("the build of a game past its first season"));
    }
    rng.set_seed(world.image_mut(), randomize);
    {
        let mut head = Head::new(world, rng)?;
        head.entrants()?;
        head.calendar();
    }
    Clubs::new(world, rng)?.levels();
    players(world, rng)?;
    Cups { world, rng }.round(8, 3)?;
    Cups { world, rng }.round(0x17, 4)?;
    for i in 1..=CLUBS {
        let club = usize::from(world.u8(Region::TableOrder, i - 1));
        world.set_u8(Region::Clubs62, RECORD * (club - 1) + 0x38, 10);
    }
    let mut clubs = Clubs::new(world, rng)?;
    clubs.blend()?;
    clubs.links()?;
    managers(world, answers)
}

/// `Randomize` (`26C9:181A`): the DOS clock, an outside input.
pub const RANDOMIZE: &str = "26C9:181A";

/// `0006:0B57` (F315 item 3) up to its first unread callee: the byte +4 of the state is 0, then per manager `m` it is incremented
/// and the club browser (`07A1`, an answer) gives the club into `DS:DCB9 + m`; club 0 ends the program; the club's staff word
/// `+0x28` goes to the state's `+3 + 2m`; then `0006:0AA0(that word)`, which is not read.
pub fn managers(world: &mut GuestWorld, answers: &Answers) -> Result<(), Unported> {
    world.set_u8(Region::State, 4, 0);
    if world.u8(Region::State, 3) == 0 {
        return Err(Unported("0006:1B52"));
    }
    // the first manager; the loop's first call of `0006:0AA0` stops it
    world.set_u8(Region::State, 4, 1);
    let club = *answers.clubs.first().ok_or(Unported("0006:07A1"))?;
    if club == 0 || usize::from(club) > CLUBS {
        return Err(Unported("26C9:0116"));
    }
    world.set_u8(Region::HumanClubs, 0, club);
    let word = world.u16(
        Region::Clubs62,
        RECORD * (usize::from(club) - 1) + STAFF_WORD,
    );
    world.set_u16(Region::State, 5, word);
    Err(Unported("0006:0AA0"))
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

/// The blob of the `players` op: seed (2), per club its level, rank and formation byte, per id its age and base rating.
const PLAYER_IDS: usize = 20 * CLUBS;
const PLAYERS_BLOB: usize = 2 + 3 * CLUBS + 2 * PLAYER_IDS;

/// [designed: T237] The differential reads the data-segment tables from the player's own `1-0.EXE` in `.cache`
/// (`ONENIL_EXE` overrides), else the research listing (`Exe::for_differential`, differentials and tests only).
fn diff_exe() -> Option<std::sync::Arc<onenil_campaign::exe::Exe>> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<std::sync::Arc<onenil_campaign::exe::Exe>>> = OnceLock::new();
    EXE.get_or_init(|| onenil_campaign::exe::Exe::for_differential().map(std::sync::Arc::new))
        .clone()
}

fn unhex(hex: &str, n: usize) -> Option<Vec<u8>> {
    if hex.len() != 2 * n {
        return None;
    }
    (0..n)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect()
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T206.py`): `staff <hex>` runs
/// `01EF:3CB1` (seed, the 176 club records, the staff table), `players <hex>` runs `1B55:6284` (seed, per club level, rank
/// and formation byte, per id age and base rating); the answer is the seed and a 32-bit FNV-1a of what the routine may write.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let hex = words.next()?;
    let pool = 40usize;
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    match op {
        "staff" => {
            let b = unhex(hex, DIFF_BLOB)?;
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
        "players" => {
            let b = unhex(hex, PLAYERS_BLOB)?;
            let formation_at = 16_299 + pool + 1 + 7_844 + 3_921 * 2;
            for c in 0..CLUBS {
                data[formation_at + c] = b[2 + 3 * c + 2];
            }
            let mut w = GuestWorld::load(save, League::new(data).ok()?)
                .ok()?
                .with_exe(diff_exe()?);
            for c in 0..CLUBS {
                w.set_u8(Region::Clubs62, RECORD * c + 0x37, b[2 + 3 * c]);
                w.set_u8(Region::Clubs62, RECORD * c + 0x33, b[2 + 3 * c + 1]);
            }
            let ids = 2 + 3 * CLUBS;
            for id in 1..=PLAYER_IDS {
                let at = ids + 2 * (id - 1);
                w.set_u8(Region::Players8, 8 * id + 1, b[at]);
                w.set_u8(Region::Players8, 8 * id + 3, b[at + 1]);
            }
            let mut rng = crate::guest_rng();
            if players(&mut w, &mut rng).is_err() {
                return Some("unported".into());
            }
            let mut all = w.region(Region::Clubs62)[..CLUBS * RECORD].to_vec();
            all.extend_from_slice(&w.region(Region::Players8)[..8 * (PLAYER_IDS + 1)]);
            all.extend_from_slice(&w.region(Region::Players15)[..15 * (PLAYER_IDS + 1)]);
            Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
        }
        _ => None,
    }
}
