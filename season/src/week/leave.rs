//! [designed: season end] A human manager leaves their club, `01EF:291E` (F280 item 4), with `01EF:368A` (F255 item 7), the new
//! club's squad rebuild `1B55:68EB` (F331) and the trim `6835` (F280 item 3). The screens of `291E` and its key are
//! presentation; its screen is a stop (`season::ask`). Its callers: the board's dismissal in week 58 (F320) and `2AB4` for a club below the
//! fifth level (`season_end::head`).
use crate::season_end::players::{List, Players};
use crate::week::{awards, computer_team};
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

const RECORD: usize = 62;
const SLOTS: usize = 20;
/// The manager's second list: the word of slot `i` (1 ..= 20) is at the game record's `+0x28 m + 0x2E + 2 i`.
const SECOND: usize = 0x2E;
const COUNT: usize = 0x32;
const LEVEL: usize = 0x37;
const SIZE_BY_LEVEL: usize = 0xA262;
const ROLE_ROWS: usize = 0x9404;
const ROW: usize = 14;
const EXTRA_SLOT: usize = 0x0D84;

fn ds(world: &GuestWorld, at: usize) -> Result<u8, Unported> {
    world
        .ds(at & 0xFFFF, 1)
        .map(|b| b[0])
        .ok_or(Unported("DS:9404 (no 1-0.EXE attached)"))
}

/// The squad-size limit of the club's level, `DS:A262[level]`, the level a signed byte.
fn size_limit(world: &GuestWorld, rec: usize) -> Result<u8, Unported> {
    let level = world.u8(Region::Clubs62, rec + LEVEL) as i8;
    ds(
        world,
        (SIZE_BY_LEVEL as isize + isize::from(level)) as usize,
    )
}

/// The rebuild of the club the manager leaves (`68EB`).
struct Squad<'a, 'w> {
    players: &'a mut Players<'w>,
    club: u8,
    rec: usize,
    second: usize,
}

impl Squad<'_, '_> {
    fn w(&self) -> &GuestWorld {
        self.players.world
    }
    fn count(&self) -> u8 {
        self.w().u8(Region::Clubs62, self.rec + COUNT)
    }
    fn bump(&mut self, by: u8) {
        let at = self.rec + COUNT;
        self.players.world.add_u8(Region::Clubs62, at, by);
    }
    fn word(&self, i: usize) -> u16 {
        self.w().u16(Region::Clubs62, self.rec + 2 * (i - 1))
    }
    fn set_word(&mut self, i: usize, id: u16) {
        let at = self.rec + 2 * (i - 1);
        self.players.world.set_u16(Region::Clubs62, at, id);
    }
    fn p8(&self, id: u16, f: usize) -> u8 {
        self.w().u8(Region::Players8, 8 * usize::from(id) + f)
    }
    fn p15(&self, id: u16, f: usize) -> u8 {
        self.w().u8(Region::Players15, 15 * usize::from(id) + f)
    }
    fn second_word(&self, i: usize) -> u16 {
        self.w().u16(Region::State, self.second + 2 * i)
    }
    fn set_second(&mut self, i: usize, id: u16) {
        let at = self.second + 2 * i;
        self.players.world.set_u16(Region::State, at, id);
    }
    fn words(&self, second: bool, i: usize) -> u16 {
        if second {
            self.second_word(i)
        } else {
            self.word(i)
        }
    }

    /// `67E6`: `67BD` releases the listed player, and the club's count falls.
    fn release(&mut self, second: bool, i: usize) {
        let list = if second {
            List::State(self.second + 2)
        } else {
            List::Club(self.club)
        };
        self.players.release(list, i);
        self.bump(0xFF);
    }

    /// `6835`: while the count is at the level's size, the listed players under 19 or without weeks left are released.
    fn trim(&mut self, second: bool) -> Result<(), Unported> {
        for i in 1..=SLOTS {
            if size_limit(self.w(), self.rec)? > self.count() {
                continue;
            }
            let id = self.words(second, i);
            if id != 0 && (self.p8(id, 1) < 19 || self.p15(id, 0xC) == 0) {
                self.release(second, i);
            }
        }
        Ok(())
    }

    /// `680B`: `6170` puts a new player of the role in the slot, and the count rises.
    fn refill(&mut self, i: usize, role: u8) -> Result<(), Unported> {
        self.players.refill(self.club, i, role)?;
        self.bump(1);
        Ok(())
    }

    /// `1B55:68EB` (F331 items 1 to 7).
    fn rebuild(&mut self) -> Result<(), Unported> {
        let level = self.w().league_region(LeagueRegion::ClubBlockC)[usize::from(self.club) - 1];
        let row = ROLE_ROWS + ROW * usize::from(level);
        let formation = ds(self.w(), 0x93F7 + usize::from(level))?;
        let at = self.rec + 0x39;
        self.players.world.set_u8(Region::Clubs62, at, formation);
        self.trim(true)?;
        self.trim(false)?;
        // the second list's players into the free places of the squad; those left are released
        for i in 1..=SLOTS {
            let id = self.second_word(i);
            if id != 0 {
                if let Some(k) = (1..=SLOTS).find(|&k| self.word(k) == 0) {
                    self.set_word(k, id);
                    self.set_second(i, 0);
                }
            }
        }
        for i in 1..=SLOTS {
            if self.second_word(i) != 0 {
                self.release(true, i);
            }
        }
        // the listed words keep their order, the zeros go to the end
        let mut listed: Vec<u16> = (1..=SLOTS)
            .map(|i| self.word(i))
            .filter(|&id| id != 0)
            .collect();
        listed.resize(SLOTS, 0);
        for (k, id) in listed.into_iter().enumerate() {
            self.set_word(k + 1, id);
        }
        for i in 1..=13 {
            if self.word(i) == 0 {
                let role = ds(self.w(), row + i)?;
                self.refill(i, role)?;
            }
        }
        let limit = usize::from(size_limit(self.w(), self.rec)?);
        for i in 14..=limit.min(SLOTS) {
            if self.word(i) == 0 {
                let extra = ds(self.w(), EXTRA_SLOT + i)?;
                let role = ds(self.w(), row + usize::from(extra))?;
                self.refill(i, role)?;
            }
        }
        for i in 1..=usize::from(self.count()).min(SLOTS) {
            let id = self.word(i);
            let first = self.p8(id, 7);
            let at = 8 * usize::from(id) + 6;
            self.players.world.set_u8(Region::Players8, at, first);
        }
        computer_team::sort_club(self.players.world, self.club)
            .map_err(|_| Unported("1B55:7777"))?;
        if self.p8(self.word(1), 7) != 0 {
            let next = usize::from(self.count()) + 1;
            if next > SLOTS {
                return Err(Unported("1B55:6BA3 (a full squad without a goalkeeper)"));
            }
            self.refill(next, 0)?;
            let last = usize::from(self.count()).min(SLOTS);
            let (a, b) = (self.word(1), self.word(last));
            self.set_word(1, b);
            self.set_word(last, a);
        }
        for i in 1..=usize::from(self.count()).min(SLOTS) {
            let id = self.word(i);
            if i < 12 {
                let role = ds(self.w(), row + i)?;
                let at = 8 * usize::from(id) + 6;
                self.players.world.set_u8(Region::Players8, at, role);
            }
            let p = 15 * usize::from(id);
            self.players.world.set_u8(Region::Players15, p + 0xA, 0);
            if self.p15(id, 0xC) != 0 {
                if self.p15(id, 0xD) == 2 {
                    self.players.world.set_u8(Region::Players15, p + 0xD, 0);
                }
            } else if self.p8(id, 1) < 0x12 {
                self.players.contract(id);
            }
        }
        Ok(())
    }
}

/// [confirmed: F280 item 4, F255 item 7, F222 items 3 to 5] `01EF:291E(m)`: human manager `m` (1 or 2) leaves the club. The
/// club's tick byte clears; its squad is rebuilt (`68EB`), the manager is sacked (`2DDA`), a free entry of the pool is hired
/// (`2E68(0)`, `2E1C`), the club held becomes none and the club's two staff are ordered (`23B9`).
pub fn leaving(world: &mut GuestWorld, rng: &mut GameRng, m: usize) -> Result<(), Unported> {
    let club = world.u8(Region::HumanClubs, m - 1);
    if club == 0 {
        return Err(Unported("01EF:291E (a manager without a club)"));
    }
    // [confirmed: F625] the screen is shown before anything changes
    crate::ask::notice(crate::ask::Question::Dismissed { manager: m as u8 }, world);
    world.set_u8(Region::Clubs62, RECORD * (usize::from(club) - 1) + 0x3A, 0);
    quit(world, rng, m, true)?;
    world.set_u8(Region::HumanClubs, m - 1, 0);
    awards::order(world, usize::from(club));
    Ok(())
}

/// [confirmed: F255 item 7, `01EF:368A(m)`] the club lets manager `m` go: its squad is rebuilt (`68EB`; `rebuild` off only
/// in a differential that stubs it), the manager is sacked and a free entry of the pool hired (one draw).
pub(crate) fn quit(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    m: usize,
    rebuild: bool,
) -> Result<(), Unported> {
    let club = world.u8(Region::HumanClubs, m - 1);
    let manager = usize::from(world.u16(Region::State, 3 + 2 * m));
    let rec = RECORD * (usize::from(club) - 1);
    if rebuild {
        let mut players = Players::new(world, rng)?;
        Squad {
            players: &mut players,
            club,
            rec,
            second: SECOND + 0x28 * m,
        }
        .rebuild()?;
    }
    let tables =
        awards::Tables::from_world(world).ok_or(Unported("DS:0272 (no 1-0.EXE attached)"))?;
    awards::sack(world, manager, usize::from(club));
    let entry = awards::pool(world, rng, &tables, 0);
    awards::hire(world, entry, usize::from(club));
    Ok(())
}

/// The differential's entry (`tools/diff_rules.py`; `tools/diff/T198.py`): `rebuild salt seed` runs `68EB(1)` on a world and
/// tables built from the formulas the spec shares, and answers an FNV of what it may write, and the seed.
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    if it.next()? != "rebuild" {
        return None;
    }
    let salt: u32 = it.next()?.parse().ok()?;
    let seed: u16 = it.next()?.parse().ok()?;
    let spans = diff_spans(salt);
    let refs: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    let exe = onenil_campaign::exe::Exe::synthetic(&refs);
    let mut w = crate::week::blank_world().with_exe(std::sync::Arc::new(exe));
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::Clubs62, LEVEL, (salt % 7) as u8);
    w.set_u8(Region::Clubs62, 0x33, (salt % 177) as u8);
    for j in 0..3 {
        w.set_u8(Region::Clubs62, 0x3B + j, 11 + j as u8);
    }
    let mut count = 0u8;
    for i in 1..=SLOTS as u32 {
        let squad = diff_word(salt, i);
        w.set_u16(Region::Clubs62, 2 * (i as usize - 1), squad);
        let second = diff_word(salt / 3 + 7, i + 20);
        w.set_u16(Region::State, 0x28 + SECOND + 2 * i as usize, second);
        count += u8::from(squad != 0) + u8::from(second != 0);
    }
    w.set_u8(Region::Clubs62, COUNT, count);
    for id in 1..=60u32 {
        let p = id as usize;
        let h = id * 13 + salt;
        w.set_u8(Region::Players8, 8 * p, 1);
        w.set_u8(Region::Players8, 8 * p + 1, 15 + (h % 20) as u8);
        w.set_u8(Region::Players8, 8 * p + 2, 25 + (h % 9) as u8);
        w.set_u8(Region::Players8, 8 * p + 4, (h % 200) as u8);
        w.set_u8(Region::Players8, 8 * p + 6, (h % 14) as u8);
        w.set_u8(Region::Players8, 8 * p + 7, ((h / 3) % 4) as u8);
        w.set_u8(Region::Players15, 15 * p + 0xA, (h % 256) as u8);
        w.set_u8(Region::Players15, 15 * p + 0xC, ((h % 5) * 11) as u8);
        w.set_u8(Region::Players15, 15 * p + 0xD, (h / 5 % 4) as u8);
    }
    w.set_u16(Region::Seed, 0, seed);
    let mut rng = crate::guest_rng();
    {
        let mut players = Players::new(&mut w, &mut rng).ok()?;
        Squad {
            players: &mut players,
            club: 1,
            rec: 0,
            second: SECOND + 0x28,
        }
        .rebuild()
        .ok()?;
    }
    let mut bytes = w.region(Region::Clubs62)[..RECORD].to_vec();
    bytes.extend_from_slice(&w.region(Region::State)[0x56..0x80]);
    bytes.extend_from_slice(&w.region(Region::Players8)[..8 * 400]);
    bytes.extend_from_slice(&w.region(Region::Players15)[..15 * 400]);
    bytes.extend_from_slice(&w.region(Region::Initials)[..400]);
    let mut hash = 0x811C_9DC5u32;
    for b in bytes {
        hash = (hash ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    Some(format!("{hash} {}", w.u16(Region::Seed, 0)))
}

/// A squad word of the differential: an id of 1 ..= 60 (its own slot's, so none repeats), or none.
fn diff_word(salt: u32, slot: u32) -> u16 {
    if (slot * 7 + salt) % 10 < (salt % 9) {
        0
    } else {
        (slot + 20 * (salt % 2) * u32::from(slot <= 20)) as u16
    }
}

/// The synthetic data-segment tables of the rebuild (no original byte).
fn diff_spans(salt: u32) -> Vec<(usize, Vec<u8>)> {
    let row: Vec<u8> = (0..14u32)
        .map(|i| {
            if i <= 1 {
                0
            } else {
                (1 + (i + salt) % 13) as u8
            }
        })
        .collect();
    vec![
        (0x93F7, vec![(salt % 5) as u8]),
        (ROLE_ROWS, row),
        (SIZE_BY_LEVEL, vec![19, 18, 17, 16, 15, 14, 20]),
        (
            EXTRA_SLOT + 14,
            (0..7u32).map(|k| (2 + (k + salt) % 11) as u8).collect(),
        ),
        (0x12CE, vec![22, 27]),
        (0x1312, vec![18, 18]),
        (0x1313, vec![13, 23, 33, 43, 53]),
        (0x12E3, (1..=21).collect()),
    ]
}
