//! [designed: T169] Stub for the new-game builder. Owner: T206. Until that task lands this
//! returns `Unported("01EF:3CDA")` (F315: `1B55:0BA1` is the number-of-players box, not the builder); the port edits only this file.
use crate::season_end::clubs::Clubs;
use crate::season_end::head::Head;
use crate::season_end::players::Players;
use crate::week::cups::Cups;
use crate::week::managers::expectation;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};
use onenil_campaign::world::{League, SAVE_SIZE};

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
    /// Per manager, the characters typed at `0006:0002`, in order; `None` (or no entry) keeps the default the field holds.
    pub names: Vec<Option<String>>,
    /// Per manager, the country code chosen at `1B55:1C99` (1 ..= 128); 0 (or no entry) keeps the league file's country.
    pub nationalities: Vec<u8>,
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
            ..Self::default()
        }
    }
}

/// The league file's blocks the loader `1B55:0730` copies into the save's blocks, `(offset in the file, region)`
/// [confirmed: F03's read order, F411]: R03, R08 (the clubs' table order), R09, R10, R11, R14 (the initials), R17, R19. R12
/// (the name pool) moves the ones after it; R20, the pairs, is [`load_pairs`]'s.
fn loader_blocks(pool: usize) -> [(usize, Region); 8] {
    // R13 starts after the pool of `pool + 1` bytes
    let after = 16_299 + pool + 1;
    let block_c = after + 7_844 + 3_921 * 2;
    [
        (3, Region::Dce0),
        (3_110, Region::TableOrder),
        (3_286, Region::Dcd4),
        (4_287, Region::Names11),
        (15_298, Region::Dcd0),
        (after + 7_844, Region::Initials),
        (block_c + 176, Region::D936),
        (block_c + 176 * 2 + 528, Region::D9e6),
    ]
}

/// The world a new game starts from: the save's blocks as they are after the loader read the league file and before the
/// builder, with one human manager (the players box's answer, owner O5). The loader also sets the five settings `+0xF2 ... +0xF6`
/// of the game record to 1 (Watch match, Sacking, Auto save game, Friendlies, Auto player select) [confirmed: F05, F229,
/// `1B55:0730`]. Every other byte the loader does not fill is zero.
/// [confirmed: archaeology F318, F415; with these blocks the build's draws equal the original's]
/// A league file shorter than its blocks is refused.
pub fn blank_world(league: League) -> Result<GuestWorld, String> {
    let data = league.bytes();
    let pool = usize::from(u16::from_le_bytes([data[4], data[5]]));
    let whole = 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 176 + 7_840;
    if data.len() < whole {
        return Err("the league file is cut short".into());
    }
    let mut save = vec![0u8; SAVE_SIZE];
    // R01, R02: the header byte and the year
    save[..3].copy_from_slice(&data[..3]);
    for (at, region) in loader_blocks(pool) {
        save[region.range()].copy_from_slice(&data[at..at + region.size()]);
    }
    let mut world = GuestWorld::load(save, league)?;
    world.set_u8(Region::State, 3, 1);
    for setting in 0xF2..=0xF6 {
        world.set_u8(Region::State, setting, 1);
    }
    Ok(world)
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
/// the manager loop `0006:0B57` (week 0 is reached when it returns). Every unread step stops, naming it: the start seed
/// (`Unported("start seed (A11)")`), `Randomize` (`26C9:181A`), the club browser (`0006:07A1`, when `answers.clubs` lacks the
/// manager's club), and the base rating `0` the league file may hold, where the original reads the unwritten byte `DS:D78F` ([`players`]).
pub fn build(world: &mut GuestWorld, rng: &mut GameRng, answers: &Answers) -> Result<(), Unported> {
    build_before_managers(world, rng, answers)?;
    managers(world, answers)
}

/// The same build as far as `0006:0B57`, where the club browser stands (F318: every draw is made by then and nothing the
/// managers answer has been applied): the game the browser shows. The answers' clubs are not read.
pub fn build_before_managers(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    answers: &Answers,
) -> Result<(), Unported> {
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
    clubs.links()
}

/// `Randomize` (`26C9:181A`): the DOS clock, an outside input.
pub const RANDOMIZE: &str = "26C9:181A";

/// `0006:0B57` (F315 item 3, F237): the loop over the human managers. The byte +4 of the state is 0, then per manager `m`:
/// +4 := `m`; the club browser (`07A1`, an answer) gives the club into `DS:DCB9 + m`, and club 0 ends the program; the
/// club's staff word `+0x28` goes to the state's `+3 + 2m`; `0006:0AA0` asks the manager's name and nationality; the club's
/// byte `+0x3A` := 1; `01EF:27E1(m)` sets the job up. At the end +4 := 1.
pub fn managers(world: &mut GuestWorld, answers: &Answers) -> Result<(), Unported> {
    world.set_u8(Region::State, 4, 0);
    let count = usize::from(world.u8(Region::State, 3));
    if count == 0 {
        return Err(Unported("0006:1B52"));
    }
    if count > 2 {
        return Err(Unported("0006:0B57 (more than two managers)"));
    }
    for m in 1..=count {
        world.set_u8(Region::State, 4, m as u8);
        let club = *answers.clubs.get(m - 1).ok_or(Unported("0006:07A1"))?;
        if club == 0 || usize::from(club) > CLUBS {
            return Err(Unported("26C9:0116"));
        }
        world.set_u8(Region::HumanClubs, m - 1, club);
        let at = RECORD * (usize::from(club) - 1);
        let word = world.u16(Region::Clubs62, at + STAFF_WORD);
        world.set_u16(Region::State, 3 + 2 * m, word);
        let name = answers.names.get(m - 1).and_then(Option::as_deref);
        let nationality = answers.nationalities.get(m - 1).copied().unwrap_or(0);
        introduce(world, usize::from(word), name, nationality)?;
        world.set_u8(Region::Clubs62, at + 0x3A, 1);
        new_job(world, m, usize::from(club))?;
    }
    world.set_u8(Region::State, 4, 1);
    Ok(())
}

/// The longest name of the manager's field, and of the surname an entry of `[DS:DCCC]` holds.
const NAME_FIELD: usize = 12;
const SURNAME: usize = 10;

/// The field after the keys are typed over the default [confirmed: F233 items 4-5]: the first key and every key after a
/// blank are put in capitals, and in a full field a further key replaces its last character.
fn typed_field(keys: impl Iterator<Item = u8>) -> Vec<u8> {
    let mut field: Vec<u8> = Vec::new();
    for key in keys {
        // the character before the cursor: in a full field the cursor stays on the last cell
        let before = if field.len() == NAME_FIELD {
            field.get(NAME_FIELD - 2)
        } else {
            field.last()
        };
        let key = if before.is_none_or(|&b| b == b' ') {
            key.to_ascii_uppercase()
        } else {
            key
        };
        if field.len() == NAME_FIELD {
            field[NAME_FIELD - 1] = key;
        } else {
            field.push(key);
        }
    }
    field
}

/// `0006:0AA0(entry)` [confirmed: F233 items 9-10, F555, F237, F543]: the manager's name in the field `0006:0002` (the
/// default is the entry's initial, a blank and its surname, cut at 12; typing replaces it, [`typed_field`]), stored as the initial
/// `[DS:DCD4 + entry]` and the surname `[DS:DCCC] + 11 entry`; then the nationality `[DS:DCD0 + entry]` := the league
/// file's country `[DS:DCD8]`, and the list's answer over it when it is not 0.
fn introduce(
    world: &mut GuestWorld,
    entry: usize,
    typed: Option<&str>,
    nationality: u8,
) -> Result<(), Unported> {
    if entry > 1_000 {
        return Err(Unported("0006:0AA0 (a staff entry past the table)"));
    }
    let surname_at = 11 * entry;
    let mut field: Vec<u8> = match typed {
        // [designed] only the printable ASCII keys of the editor are taken from a typed string
        Some(name) if !name.bytes().all(|b| (0x20..0x7F).contains(&b)) => {
            return Err(Unported(
                "0006:0002 (a key that is not a printable character)",
            ))
        }
        Some(name) => typed_field(name.bytes()),
        None => {
            let len = usize::from(world.u8(Region::Names11, surname_at)).min(SURNAME);
            let mut field = vec![world.u8(Region::Dcd4, entry), b' '];
            field.extend((1..=len).map(|i| world.u8(Region::Names11, surname_at + i)));
            field.truncate(NAME_FIELD);
            field
        }
    };
    while field.last() == Some(&b' ') {
        field.pop();
    }
    let Some(first) = field.first_mut() else {
        return Err(Unported("0006:0002 (an emptied name)"));
    };
    *first = first.to_ascii_uppercase();
    let initial = field[0];
    let skip = 1 + usize::from(field.get(1) == Some(&b' '));
    let surname: Vec<u8> = field.into_iter().skip(skip).take(SURNAME).collect();
    world.set_u8(Region::Dcd4, entry, initial);
    world.set_u8(Region::Names11, surname_at, surname.len() as u8);
    for (i, byte) in surname.into_iter().enumerate() {
        world.set_u8(Region::Names11, surname_at + 1 + i, byte);
    }
    let country = if nationality == 0 {
        world.u8(Region::HeaderByte, 0)
    } else {
        nationality
    };
    world.set_u8(Region::Dcd0, entry, country);
    Ok(())
}

/// The human manager's record in `[DS:DCC4]`, and the field of the club's value in it.
const MANAGER: usize = 94;
const CLUB_VALUE: usize = 0x52;

/// `1B55:265B(club)` (F520 item 6): `0xB1 - [+0x33] + 0x10 - w`, `w` the byte +0x36, or the first squad player's `p8[5]`
/// when that byte is 0.
fn club_rank(world: &GuestWorld, club: usize) -> u16 {
    let at = RECORD * (club - 1);
    let w = match world.u8(Region::Clubs62, at + 0x36) {
        0 => {
            let first = usize::from(world.u16(Region::Clubs62, at));
            world.u8(Region::Players8, 8 * first + 5)
        }
        w => w,
    };
    (0xB1_u16 + 0x10)
        .wrapping_sub(u16::from(world.u8(Region::Clubs62, at + 0x33)))
        .wrapping_sub(u16::from(w))
}

/// `01EF:27E1(m)` (F255 item 8): the twenty players' byte +6 of the 15-byte record halved, read signed, at least 1; the
/// manager's record cleared and its dword `+0x52` := `1B55:357B(club)` = `(2 rating + rank + DS:D935[club]) 800` (F520);
/// the state's entry `+0x18 + 3m` := the expectation `1B55:26BD(club)`, 0, the week + 1.
pub(crate) fn new_job(world: &mut GuestWorld, m: usize, club: usize) -> Result<(), Unported> {
    let at = RECORD * (club - 1);
    for k in 0..20 {
        let id = usize::from(world.u16(Region::Clubs62, at + 2 * k));
        if id == 0 {
            continue;
        }
        if id > 3_920 {
            return Err(Unported("01EF:27E1 (a squad word that names no player)"));
        }
        let half = (world.u8(Region::Players15, 15 * id + 6) as i8) / 2;
        world.set_u8(Region::Players15, 15 * id + 6, half.max(1) as u8);
    }
    for i in 0..MANAGER {
        world.set_u8(Region::Managers, MANAGER * (m - 1) + i, 0);
    }
    let staff = usize::from(world.u16(Region::Clubs62, at + 0x30));
    if staff > 1_000 {
        return Err(Unported("1B55:357B (a staff word past the table)"));
    }
    let rating = i32::from(world.u8(Region::Dcc8, 4 * staff + 2));
    // the listing adds the rank word and the club's byte in 16 bits, then extends the sign
    let sum =
        club_rank(world, club).wrapping_add(u16::from(world.u8(Region::D936, club - 1))) as i16;
    let value = (2 * rating + i32::from(sum)).wrapping_mul(800);
    for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
        world.set_u8(Region::Managers, MANAGER * (m - 1) + CLUB_VALUE + i, byte);
    }
    let entry = 0x18 + 3 * m;
    let expected = expectation(world, club)? as u8;
    let week = world.u8(Region::State, 0).wrapping_add(1);
    world.set_u8(Region::State, entry, expected);
    world.set_u8(Region::State, entry + 1, 0);
    world.set_u8(Region::State, entry + 2, week);
    Ok(())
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
