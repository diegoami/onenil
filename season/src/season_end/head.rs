//! [designed: T196, 2026-12-19] The new season's head `01EF:2CD1` (F171, F179, F181, F184, F185, F186): the week and the season counter, the history record (T197), the continental cups'
//! entrants `06E8:0E75` with the qualification step `1B55:74AF`, the list reorder (T195), the calendar `1B55:4019` (the friendlies `3F0F`, the league rounds), the levels (T195), the human
//! managers' check `01EF:2AB4`, the ageing (T194), the domestic cups' first rounds (T186), the qualification byte `+0x38`, the ratings and the club links (T195). Read from the listing
//! (`seg_01EF_04.asm`, `seg_06E8_01/02.asm`, `seg_1B55_06/11.asm`). The draws go through the game's stream, named by their return address.
//!
//! The pieces are the other tasks' (`season_end::{players, clubs, history}`, `week::{cups, european}`): this file calls them in the head's order (see `docs/season/T195.md`).
//!
//! Stops: the first season, before anything changes (`1B55:6284`: the new game's players, T206); a human manager whose club is below the fifth level once the levels are set (`01EF:291E`,
//! the manager leaves: `01EF:368A` is unread; the world is then half-way through the head). `1B55:6F7F` (a screen of the other human managers) is skipped as presentation.
use crate::season_end::{clubs::Clubs, history, players};
use crate::week::cups::Cups;
use crate::week::european::European;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// The task that ports this file.
pub const OWNER: &str = "T196";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:2CD1";

/// [designed: T237, CLAUDE.md rule 17] The data-segment tables of the head, read from the player's own
/// `1-0.EXE` (`GuestWorld::ds`); none is copied here: `DS:1139 ..= 127F` by address (the block-swap starts
/// `+0x00` and `+0x12`, the 16 x 16 round matrix at `DS:1153`, the group offsets at `DS:1263`, the friendly
/// rounds at `DS:126F`; F181), `DS:89FD ..= 8A1C` the week of league round `r` (index `r`, 1 ..= 30;
/// [confirmed: F181 item 3]) and the schedule `DS:A26A + week` (the calendar's kind of a week).
#[derive(Clone, Debug)]
pub struct Tables {
    block: Vec<u8>,
    league_weeks: Vec<u8>,
    schedule: Vec<u8>,
    european: crate::week::european::Tables,
    clubs: crate::season_end::clubs::Tables,
}

impl Tables {
    /// The tables of the world's attached executable.
    pub fn read(world: &GuestWorld) -> Result<Self, Unported> {
        let none = Unported("DS:1139 tables of 01EF:2CD1 (no 1-0.EXE attached, or a short one)");
        Ok(Self {
            block: world.ds(0x1139, 327).ok_or(none)?.to_vec(),
            league_weeks: world.ds(0x89FD, 32).ok_or(none)?.to_vec(),
            schedule: world
                .ds(crate::week::SCHEDULE_AT, 0x3B)
                .ok_or(none)?
                .to_vec(),
            european: crate::week::european::Tables::read(world)?,
            clubs: crate::season_end::clubs::Tables::read(world)?,
        })
    }

    /// The tables of an executable (a synthetic one in the tests).
    pub fn from_exe(exe: &onenil_campaign::exe::Exe) -> Option<Self> {
        Some(Self {
            block: exe.ds(0x1139, 327)?.to_vec(),
            league_weeks: exe.ds(0x89FD, 32)?.to_vec(),
            schedule: exe.ds(crate::week::SCHEDULE_AT, 0x3B)?.to_vec(),
            european: crate::week::european::Tables::from_exe(exe)?,
            clubs: crate::season_end::clubs::Tables::from_exe(exe)?,
        })
    }

    fn ds(&self, addr: usize) -> u8 {
        self.block[addr - 0x1139]
    }
}

/// The new season's head on the guest world, with the game's random stream.
pub struct Head<'a> {
    pub world: &'a mut GuestWorld,
    pub rng: &'a mut GameRng,
    /// The data-segment tables of the world's executable.
    pub tables: Tables,
}

impl<'a> Head<'a> {
    /// The head over a world; it needs its `1-0.EXE` attached (`GuestWorld::with_exe`).
    pub fn new(world: &'a mut GuestWorld, rng: &'a mut GameRng) -> Result<Self, Unported> {
        let tables = Tables::read(world)?;
        Ok(Self { world, rng, tables })
    }

    fn european(&mut self) -> European<'_> {
        European {
            world: self.world,
            rng: self.rng,
            tables: self.tables.european.clone(),
        }
    }

    fn clubs(&mut self) -> Clubs<'_> {
        Clubs {
            world: self.world,
            rng: self.rng,
            tables: self.tables.clubs.clone(),
        }
    }

    fn list(&self, i: usize) -> u8 {
        self.world.u8(Region::TableOrder, i - 1)
    }
    fn set_list(&mut self, i: usize, c: u8) {
        self.world.set_u8(Region::TableOrder, i - 1, c);
    }
    fn q(&self, club: u8) -> u8 {
        self.world
            .u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x38)
    }
    fn set_q(&mut self, club: u8, v: u8) {
        self.world
            .set_u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x38, v);
    }
    fn is_home(&self, club: u8) -> bool {
        self.world.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1]
            == self.world.u8(Region::HeaderByte, 0)
    }
    fn country(&self, club: u8) -> usize {
        usize::from(self.world.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1])
    }

    // --- 01EF:3F0F, 4019 (F181) ------------------------------------------------------------------

    /// `1B55:3C82`: three blocks of eight list positions swapped, from a draw `random(3)`.
    fn swap_blocks(&mut self) {
        let a = usize::from(self.rng.draw(self.world.image_mut(), 3, "1B55:3C8D"));
        for k in 1..=6 {
            let (x, y) = (
                usize::from(self.tables.ds(0x1139 + 6 * a + k)),
                usize::from(self.tables.ds(0x114B + 6 * a + k)),
            );
            for t in 0..8 {
                let (u, v) = (
                    self.world.u8(Region::TableOrder, x - 1 + t),
                    self.world.u8(Region::TableOrder, y - 1 + t),
                );
                self.world.set_u8(Region::TableOrder, x - 1 + t, v);
                self.world.set_u8(Region::TableOrder, y - 1 + t, u);
            }
        }
    }

    fn matrix(&self, i: usize, j: usize) -> u8 {
        self.tables.ds(0x1153 + 16 * i + j)
    }

    fn pair(&mut self, kind: u8, week: u8, a: u8, b: u8) {
        self.european().write_pair(0, kind, week, a, b);
    }

    /// `1B55:3F0F`: the friendlies of the weeks 1-4: the list in rank order with its blocks swapped, every cell of the round matrix equal to `DS:126F[w]` of each of the eleven
    /// groups of sixteen is a friendly (kind 1); the list is restored afterwards.
    fn friendlies(&mut self) {
        let saved: Vec<u8> = (1..=176).map(|i| self.list(i)).collect();
        for &c in &saved {
            let rank = usize::from(
                self.world
                    .u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x33),
            );
            if (1..=176).contains(&rank) {
                self.set_list(rank, c);
            }
        }
        self.swap_blocks();
        for w in 1..=4u8 {
            for i in 1..=16 {
                for j in 1..=16 {
                    if self.matrix(i, j) == 0
                        || self.matrix(i, j) != self.tables.ds(0x126F + usize::from(w))
                    {
                        continue;
                    }
                    for g in 1..=11 {
                        let off = usize::from(self.tables.ds(0x1263 + g));
                        let (a, b) = (self.list(off + i), self.list(off + j));
                        self.pair(1, w, a, b);
                    }
                }
            }
        }
        for (i, &c) in saved.iter().enumerate() {
            self.set_list(i + 1, c);
        }
    }

    /// `1B55:4019`: the friendlies, then the league rounds of the first five groups of the list (positions 1-80) into the weeks of `DS:89FD`; the human clubs' byte `+0x3A` := 1.
    pub fn calendar(&mut self) {
        self.friendlies();
        for i in 1..=16 {
            for j in 1..=16 {
                let r = usize::from(self.matrix(i, j));
                if r == 0 {
                    continue;
                }
                for g in 1..=5 {
                    let off = usize::from(self.tables.ds(0x1263 + g));
                    let (a, b) = (self.list(off + i), self.list(off + j));
                    self.pair(0, self.tables.league_weeks[r], a, b);
                }
            }
        }
        for m in 0..2 {
            let club = self.world.u8(Region::HumanClubs, m);
            if club != 0 {
                self.world
                    .set_u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x3A, 1);
            }
        }
    }

    // --- 06E8:0E75 and 1B55:74AF (F184) -------------------------------------------------------------

    /// `1B55:7478(k, v)`: the club of the newest history record's bytes `2k - 6` has its qualification lowered to `v`.
    fn lower(&mut self, k: usize, v: u8) {
        let club = self.world.u8(Region::Dcbc, 2 * k - 6);
        if club != 0 && self.q(club) as i8 > v as i8 {
            self.set_q(club, v);
        }
    }

    /// `1B55:74AF`: who has qualified, from the newest history record (the cups' finalists) and the list.
    fn qualification(&mut self) -> Result<(), Unported> {
        let rec = |w: &GuestWorld, k: usize| w.u8(Region::Dcbc, k);
        let c = rec(self.world, 3);
        if c != 0 && (self.q(c) == 6 || self.list(17) == c) {
            self.lower(4, 7);
        }
        let c = rec(self.world, 1);
        if c != 0 && ((self.q(c) as i8) < 8 || self.list(17) == c) {
            self.lower(3, 8);
        }
        let c18 = self.list(18);
        if (self.q(c18) as i8) <= 8 {
            // 7432: the first club from position 18 whose qualification is above 8 gets 8
            let mut i = 18;
            loop {
                if i > 176 {
                    return Err(Unported("1B55:7432"));
                }
                let c = self.list(i);
                if self.q(c) as i8 > 8 {
                    self.set_q(c, 8);
                    break;
                }
                i += 1;
            }
        }
        Ok(())
    }

    // --- 06E8:0E75 (F184) --------------------------------------------------------------------------

    /// `06E8:0E75`: the continental cups' entrants and their first two rounds: the tables cleared and the calendar's default kinds written (`DS:A26A`), then the cups of kinds 6, 7 and 8
    /// filled with the seeds, the qualified clubs and a draw from the pool of the list's positions 81-176 under the country quota, paired for week 10 and week 12.
    pub fn entrants(&mut self) -> Result<(), Unported> {
        if self.world.u8(Region::State, 1) != 1 {
            self.qualification()?;
        }
        self.world.region_mut(Region::Dcdc).fill(0);
        self.world.region_mut(Region::Clubs174).fill(0);
        self.world.region_mut(Region::Clubs58).fill(0);
        self.world.region_mut(Region::Dca6).fill(0);
        self.world.region_mut(Region::Dcb6).fill(0);
        self.world.region_mut(Region::Clubs12).fill(0);
        for c in 1..=176usize {
            for w in 1..=0x3Ausize {
                self.world.set_u8(
                    Region::Clubs174,
                    174 * (c - 1) + 3 * (w - 1),
                    self.tables.schedule[w],
                );
            }
        }
        let mut cup = Cup {
            entered: [false; 177],
            country: [0; 256],
            slots: [0; 0xB1],
            count: 0,
        };
        for i in 0..0x60 {
            cup.slots[0x51 + i] = self.list(81 + i);
        }
        for i in 1..=4 {
            let c = self.list(i);
            self.enter(&mut cup, c, i);
        }
        let c = self.list(17);
        self.enter(&mut cup, c, 5);
        cup.count = 5;
        self.fill(&mut cup, 1, 6)?;
        cup.count = 0;
        for i in 5..=8 {
            let c = self.list(i);
            if !cup.entered[usize::from(c)] {
                let n = cup.count + 1;
                self.enter(&mut cup, c, n);
            }
        }
        self.fill(&mut cup, 1, 7)?;
        cup.count = 0;
        for i in (9..=16).chain([18]) {
            let c = self.list(i);
            if !cup.entered[usize::from(c)] {
                let n = cup.count + 1;
                self.enter(&mut cup, c, n);
            }
        }
        self.fill(&mut cup, 2, 8)
    }

    /// `06E8:0C23(club, slot)`: a club enters the cup.
    fn enter(&mut self, cup: &mut Cup, club: u8, slot: usize) {
        cup.count += 1;
        cup.slots[slot] = club;
        cup.entered[usize::from(club)] = true;
        let g = self.country(club);
        cup.country[g] = cup.country[g].wrapping_add(1);
    }

    /// `06E8:0DCC(kind, quota)`.
    fn fill(&mut self, cup: &mut Cup, quota: u8, kind: u8) -> Result<(), Unported> {
        // 0C68: every club qualified for this cup that has not entered
        for i in 1..=176 {
            let c = self.list(i);
            if self.q(c) == kind && !cup.entered[usize::from(c)] {
                let n = cup.count + 1;
                self.enter(cup, c, n);
            }
        }
        cup.country = [0; 256];
        self.draw_pool(cup, quota);
        if cup.count < 0x20 {
            self.draw_pool(cup, 0x20);
        }
        if cup.count < 0x20 {
            // the original pairs the stale bytes of its scratch buffer
            return Err(Unported("06E8:0DCC"));
        }
        let mut arr: Vec<u8> = cup.slots[..=0x20].to_vec();
        arr.resize(177, 0);
        self.european().draw(0, kind, 10, &mut arr, 0x20);
        for i in 1..=0x20usize {
            let c = arr[i];
            let at = 174 * (usize::from(c) - 1) + 3 * 9;
            if self.world.u8(Region::Clubs174, at + 2) & 0xF == 0 {
                let opponent = self.world.u8(Region::Clubs174, at + 1);
                self.european().write_pair(1, kind, 12, c, opponent);
            }
        }
        Ok(())
    }

    /// `06E8:0CD0(quota)`: the pool's clubs of other countries, once each in a random order, entered while the cup has fewer than 32 and the country is under the quota.
    fn draw_pool(&mut self, cup: &mut Cup, quota: u8) {
        let mut j = 0x60u16;
        loop {
            if cup.count >= 0x20 {
                return;
            }
            let r = usize::from(self.rng.draw(self.world.image_mut(), j, "06E8:0CF2")) + 0x50;
            let club = cup.slots[r];
            let home = r >= 0x51 && self.is_home(club);
            if !home
                && club != 0
                && !cup.entered[usize::from(club)]
                && cup.country[self.country(club)] < quota
            {
                let n = cup.count + 1;
                self.enter(cup, club, n);
            }
            cup.slots.swap(r, 0x50 + usize::from(j));
            if j <= 1 {
                return;
            }
            j -= 1;
        }
    }

    // --- 01EF:2CD1 ------------------------------------------------------------------------------------

    /// `01EF:2AB4`: the human managers whose club is below the fifth level leave (`291E`: stops here); the others get a screen (`6F7F`, skipped).
    fn managers_check(&self) -> Result<(), Unported> {
        for m in 0..usize::from(self.world.u8(Region::State, 3)) {
            let club = self.world.u8(Region::HumanClubs, m);
            if club != 0
                && self
                    .world
                    .u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x37)
                    as i8
                    > 4
            {
                return Err(Unported("01EF:291E"));
            }
        }
        Ok(())
    }

    /// `01EF:2CD1`.
    pub fn run(&mut self, inputs: &Inputs) -> Result<(), Unported> {
        let season = self.world.u8(Region::State, 1).wrapping_add(1);
        if season == 1 {
            return Err(Unported("1B55:6284"));
        }
        self.world.set_u8(Region::State, 0, 0);
        self.world.set_u8(Region::State, 1, season);
        history::history_record(self.world)?;
        self.entrants()?;
        self.clubs().reorder();
        self.calendar();
        self.clubs().levels();
        self.managers_check()?;
        players::run(self.world, self.rng, inputs)?;
        // (the two `06E8:0AD1` draws of the first cup rounds)
        Cups {
            world: self.world,
            rng: self.rng,
        }
        .round(8, 3)?;
        Cups {
            world: self.world,
            rng: self.rng,
        }
        .round(0x17, 4)?;
        for i in 1..=176 {
            let c = self.list(i);
            self.world
                .set_u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x38, 10);
        }
        let mut clubs = self.clubs();
        clubs.blend()?;
        clubs.step()?;
        clubs.staff();
        clubs.links()
    }
}

/// The scratch state of `06E8:0E75`'s frame: the entered flags, the country counters, the slots and the pool (`DS:D4FC`), the entrant count.
struct Cup {
    entered: [bool; 177],
    country: [u8; 256],
    slots: [u8; 0xB1],
    count: usize,
}

/// The new season's head (`01EF:2CD1`), called by the season end after the question and the clubs' scores (`25FD`).
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, inputs: &Inputs) -> Result<(), Unported> {
    Head::new(world, rng)?.run(inputs)
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The size of the differential's world blob: seed, the game's country, the two human clubs, the first 16 bytes of the game state, the list, the club countries, the newest history
/// record, the 176 club records and calendars.
pub const DIFF_BLOB: usize = 2 + 1 + 2 + 16 + 176 + 176 + 59 + 176 * (62 + 174);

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

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T196.py`): `calendar <hex>` runs `1B55:4019`, `entrants <hex>` runs `06E8:0E75`; the answer is the
/// seed and a hash of the list, the club records and the calendars (and the cup tables), or `unported`.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let hex = words.next()?;
    if hex.len() != 2 * DIFF_BLOB {
        return None;
    }
    let b: Vec<u8> = (0..DIFF_BLOB)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect::<Option<_>>()?;
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = b[2];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    data[2_934..2_934 + 176].copy_from_slice(&b[197..373]);
    let mut w = GuestWorld::load(save, League::new(data).ok()?)
        .ok()?
        .with_exe(diff_exe()?);
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[0], b[1]]));
    w.set_u8(Region::HeaderByte, 0, b[2]);
    w.set_u8(Region::HumanClubs, 0, b[3]);
    w.set_u8(Region::HumanClubs, 1, b[4]);
    w.region_mut(Region::State)[..16].copy_from_slice(&b[5..21]);
    w.region_mut(Region::TableOrder)[..176].copy_from_slice(&b[21..197]);
    w.region_mut(Region::Dcbc)[..59].copy_from_slice(&b[373..432]);
    let mut at = 432;
    w.region_mut(Region::Clubs62)[..176 * 62].copy_from_slice(&b[at..at + 176 * 62]);
    at += 176 * 62;
    w.region_mut(Region::Clubs174)[..176 * 174].copy_from_slice(&b[at..at + 176 * 174]);
    for region in [
        Region::Clubs58,
        Region::Dcb6,
        Region::Dca6,
        Region::Clubs12,
        Region::Dcdc,
    ] {
        w.region_mut(region).fill(0x5A); // stale bytes the entrants step must clear
    }
    let mut rng = crate::guest_rng();
    {
        let mut head = Head {
            world: &mut w,
            rng: &mut rng,
            tables: Tables::from_exe(&*diff_exe()?)?,
        };
        match op {
            "calendar" => head.calendar(),
            "entrants" => head.entrants().ok()?,
            _ => return None,
        }
    }
    let mut all = w.region(Region::TableOrder)[..176].to_vec();
    all.extend_from_slice(&w.region(Region::Clubs62)[..176 * 62]);
    all.extend_from_slice(&w.region(Region::Clubs174)[..176 * 174]);
    all.extend_from_slice(&w.region(Region::Clubs58)[..176 * 58]);
    all.extend_from_slice(&w.region(Region::Dcb6)[..96]);
    all.extend_from_slice(&w.region(Region::Dca6)[..8]);
    Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
}
