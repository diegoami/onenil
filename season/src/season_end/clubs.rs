//! [designed: T195, 2026-12-19] The season end's clubs: the scores and ranks of `01EF:25FD` (F180), the new season's club-list reorder
//! `06E8:2B01` (F185), the levels and places `01EF:2142` (F179), the ratings `01EF:232F`, `1B55:2A7C`, `01EF:24E4` (F173) and the
//! three club links `01EF:2B18` (F174). Every routine is read from the listing (`seg_01EF_03/04.asm`, `seg_06E8_03/04.asm`,
//! `seg_1B55_01/03/04.asm`, `seg_24BC_01.asm`); the draws go through the game's stream, in the listing's order, named by their return address.
//!
//! The original runs these in the season-end entry (`01EF:3DCE`: `25FD`) and in the new season's head `01EF:2CD1` (F171): `2B01`, the calendar
//! (`1B55:4019`, T196), `2142`, the ageing (`06E8:32E3`, T194), `232F`, `2A7C`, `24E4`, `2B18`. [`run`] is the entry's own part (`25FD`);
//! the head's parts are the public methods below, for T196 to call in the head's order.
//!
//! The list's order at the season end (`1B55:6B5A`, A6) and the finalists `1735`/`1ADA` come from the save.
use crate::{week::presentation, GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// The task that ports this file.
pub const OWNER: &str = "T195";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:25FD";

const CLUB_RECORD: usize = 62;
const CLUBS: usize = 176;

/// [confirmed: F179 §4, F467 §1.4] The entries of each row are written in new club-list order.
/// A seventh entry overwrites the next row in the original's contiguous grid.
struct MovementList {
    clubs: [u8; 42],
    counts: [usize; 7],
}

impl Default for MovementList {
    fn default() -> Self {
        Self {
            clubs: [0; 42],
            counts: [0; 7],
        }
    }
}

impl MovementList {
    fn push(&mut self, level: u8, club: u8) {
        let row = usize::from(level);
        if let Some(count) = self.counts.get_mut(row) {
            if let Some(entry) = self.clubs.get_mut(6 * row + *count) {
                *entry = club;
                *count += 1;
            }
        }
    }
}

/// [designed: T237, CLAUDE.md rule 17] The data-segment tables of this part, read from the player's own
/// `1-0.EXE` (`GuestWorld::ds`); none is copied here. `DS:0221` the score table by a draw of 1 ..= 15
/// (bytes; F180 item 2); the Pascal sets `DS:0232` and `DS:0252` (32-byte bit sets, F180 item 3: the last
/// three of the levels 1-3 and the first three of the next); `DS:0E69[country]` the country score
/// (F180 item 4, a country byte up to 0x20); `DS:021A` the level table of the blend and `DS:1088` the step
/// caps (F173 items 1 and 2); `DS:02D8` the level boundaries of the promotion swaps and `DS:0360` the
/// moves (+3 and -3) (F185 item 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    score_t: [u16; 16],
    set_lose: [u8; 32],
    set_gain: [u8; 32],
    country_score: [u8; 33],
    level_t1: [u8; 7],
    step_t2: [u8; 3],
    boundaries: [u8; 3],
    moves: [u8; 2],
}

impl Tables {
    fn read_with<'a>(ds: impl Fn(usize, usize) -> Option<&'a [u8]>) -> Option<Self> {
        let mut score_t = [0u16; 16];
        for (t, b) in score_t.iter_mut().zip(ds(0x0221, 16)?) {
            *t = u16::from(*b);
        }
        Some(Self {
            score_t,
            set_lose: ds(0x0232, 32)?.try_into().ok()?,
            set_gain: ds(0x0252, 32)?.try_into().ok()?,
            country_score: ds(0x0E69, 33)?.try_into().ok()?,
            level_t1: ds(0x021A, 7)?.try_into().ok()?,
            step_t2: ds(0x1088, 3)?.try_into().ok()?,
            boundaries: ds(0x02D8, 3)?.try_into().ok()?,
            moves: ds(0x0360, 2)?.try_into().ok()?,
        })
    }

    /// The tables of the world's attached executable.
    pub fn read(world: &GuestWorld) -> Result<Self, Unported> {
        Self::read_with(|o, n| world.ds(o, n)).ok_or(Unported(
            "DS:0221 tables of 01EF:25FD (no 1-0.EXE attached, or a short one)",
        ))
    }

    /// The tables of an executable (a synthetic one in the tests).
    pub fn from_exe(exe: &onenil_campaign::exe::Exe) -> Option<Self> {
        Self::read_with(|o, n| exe.ds(o, n))
    }

    /// Whether `element` is in a Pascal set of 32 bytes.
    fn member(set: &[u8; 32], element: u16) -> bool {
        set.get(usize::from(element >> 3))
            .is_some_and(|b| b >> (element & 7) & 1 != 0)
    }
}

/// The season end's clubs on the guest world, with the game's random stream.
pub struct Clubs<'a> {
    pub world: &'a mut GuestWorld,
    pub rng: &'a mut GameRng,
    /// The data-segment tables of the world's executable.
    pub tables: Tables,
}

impl<'a> Clubs<'a> {
    /// The season end's clubs over a world; it needs its `1-0.EXE` attached (`GuestWorld::with_exe`).
    pub fn new(world: &'a mut GuestWorld, rng: &'a mut GameRng) -> Result<Self, Unported> {
        let tables = Tables::read(world)?;
        Ok(Self { world, rng, tables })
    }

    fn draw(&mut self, n: u16, site: &'static str) -> u16 {
        self.rng.draw(self.world.image_mut(), n, site)
    }
    /// The club list `DS:D7D5 + i` (`i` = 1 ..= 176; position 0 is the byte before the list: 0 here).
    pub fn list(&self, i: usize) -> u8 {
        if (1..=CLUBS).contains(&i) {
            self.world.u8(Region::TableOrder, i - 1)
        } else {
            0
        }
    }
    fn set_list(&mut self, i: usize, club: u8) {
        self.world.set_u8(Region::TableOrder, i - 1, club);
    }
    fn rec(&self, club: u8, k: usize) -> u8 {
        if club == 0 {
            return 0;
        }
        self.world
            .u8(Region::Clubs62, CLUB_RECORD * (usize::from(club) - 1) + k)
    }
    fn set_rec(&mut self, club: u8, k: usize, v: u8) {
        self.world.set_u8(
            Region::Clubs62,
            CLUB_RECORD * (usize::from(club) - 1) + k,
            v,
        );
    }
    fn rec_word(&self, club: u8, k: usize) -> u16 {
        self.world
            .u16(Region::Clubs62, CLUB_RECORD * (usize::from(club) - 1) + k)
    }
    /// The club's country byte (`[DS:D7B6] + c - 1`, the league file's block).
    fn country(&self, club: u8) -> u8 {
        self.world.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1]
    }
    /// `1B55:1B8E(club)`: the club is of the game's country (`DS:DCD8`).
    pub fn is_home(&self, club: u8) -> bool {
        self.country(club) == self.world.u8(Region::HeaderByte, 0)
    }
    /// `1B55:0E7A`: the club is a human manager's.
    pub fn is_human(&self, club: u8) -> bool {
        club == self.world.u8(Region::HumanClubs, 0) || club == self.world.u8(Region::HumanClubs, 1)
    }
    /// The season counter `State + 1`.
    fn season(&self) -> u8 {
        self.world.u8(Region::State, 1)
    }

    // --- 01EF:25FD (F180) ----------------------------------------------------------------------------

    /// `01EF:25BC(club, v)`: the saturating byte `+0x34` (a word `v`, as the listing adds it).
    fn add_score(&mut self, club: u8, v: u16) {
        let total = u16::from(self.rec(club, 0x34)).wrapping_add(v);
        let value = if total > 0xFF {
            0xFF
        } else {
            self.rec(club, 0x34).wrapping_add(v as u8)
        };
        self.set_rec(club, 0x34, value);
    }

    /// `1B55:0000(country)`.
    fn country_score(&self, country: u8) -> u16 {
        if country > 0x20 {
            0x61
        } else {
            u16::from(self.tables.country_score[usize::from(country)])
        }
    }

    /// `01EF:25FD`: every list position adds a score to byte `+0x34`, then the list is ranked (`22CE`) and the bytes are cleared.
    pub fn score_and_rank(&mut self) {
        for i in 1..=CLUBS {
            let club = self.list(i);
            let base = 0x81u16.wrapping_sub(i as u16);
            let v = match i {
                1..=16 => {
                    let home = self.is_home(club);
                    let site = if home { "01EF:262F" } else { "01EF:265B" };
                    let t = self.tables.score_t[self.draw(15, site) as usize];
                    base.wrapping_add(if home { t >> 1 } else { t })
                }
                17..=80 => {
                    if Tables::member(&self.tables.set_lose, i as u16) {
                        base.wrapping_sub(6)
                    } else if Tables::member(&self.tables.set_gain, i as u16) {
                        base.wrapping_add(6)
                    } else {
                        base
                    }
                }
                81..=96 if self.is_home(club) => base,
                _ => {
                    let t = self.tables.score_t
                        [self.draw(15, if i <= 96 { "01EF:2740" } else { "01EF:278B" }) as usize];
                    t.wrapping_add(self.country_score(self.country(club)))
                }
            };
            self.add_score(club, v);
        }
        self.rank();
        for c in 1..=CLUBS as u8 {
            self.set_rec(c, 0x34, 0);
        }
    }

    /// `01EF:21F0(lo, hi)`: the Hoare quicksort of the list on byte `+0x34`, highest first (not stable).
    fn sort(&mut self, lo: u16, hi: u16) {
        let (mut i, mut j) = (lo, hi);
        let pivot = self.rec(self.list(usize::from((lo + hi) >> 1)), 0x34);
        loop {
            while self.rec(self.list(usize::from(i)), 0x34) > pivot {
                i += 1;
            }
            while self.rec(self.list(usize::from(j)), 0x34) < pivot {
                j = j.wrapping_sub(1);
            }
            if i <= j {
                let (a, b) = (self.list(usize::from(i)), self.list(usize::from(j)));
                self.set_list(usize::from(i), b);
                self.set_list(usize::from(j), a);
                i += 1;
                j = j.wrapping_sub(1);
            }
            if i > j {
                break;
            }
        }
        if lo < j {
            self.sort(lo, j);
        }
        if i < hi {
            self.sort(i, hi);
        }
    }

    /// `01EF:22CE`: the list sorted by byte `+0x34` (highest first); byte `+0x33` := the position; the list restored.
    pub fn rank(&mut self) {
        let saved: Vec<u8> = (1..=CLUBS).map(|i| self.list(i)).collect();
        self.sort(1, CLUBS as u16);
        for i in 1..=CLUBS {
            let club = self.list(i);
            self.set_rec(club, 0x33, i as u8);
        }
        for (i, club) in saved.into_iter().enumerate() {
            self.set_list(i + 1, club);
        }
    }

    // --- 06E8:2B01 (F185) ----------------------------------------------------------------------------

    fn entry(&self, k: usize) -> u8 {
        self.world.u8(Region::State, 8 + k)
    }
    fn set_entry(&mut self, k: usize, v: u8) {
        self.world.set_u8(Region::State, 8 + k, v);
    }

    /// `06E8:1C86`: who moves and where: the finalists of the cups (entries `State + 9 ..= 0xE`) that are not top-division clubs get the
    /// positions 16, 15, 14, 13 ... as targets (`State + 0x13 ..= 0x18`).
    fn finalists(&mut self) {
        for k in 1..=6 {
            self.world.set_u8(Region::State, 0x12 + k, 0);
        }
        let saved: Vec<u8> = (1..=6).map(|k| self.entry(k)).collect();
        for k in 1..=6 {
            if self.rec(self.entry(k), 0x37) == 0 {
                self.set_entry(k, 0);
            }
        }
        for k in [1, 3, 5] {
            if self.entry(k) == 0 {
                let (a, b) = (self.entry(k), self.entry(k + 1));
                self.set_entry(k, b);
                self.set_entry(k + 1, a);
            }
        }
        if (1..=6).any(|k| self.entry(k) != 0) {
            let mut t = 16usize;
            for k in 1..=6 {
                if self.entry(k) == 0 {
                    continue;
                }
                while t > 0 && saved.contains(&self.list(t)) {
                    t -= 1;
                }
                self.world.set_u8(Region::State, 0x12 + k, t as u8);
                t = t.saturating_sub(1);
            }
        }
    }

    /// `06E8:27AA(frame, p6, p8)`: exchanges the copy's two positions and moves the entry that names one of them.
    fn exchange(&mut self, copy: &mut [u8; 177], p6: u8, p8: u8) {
        copy.swap(usize::from(p6), usize::from(p8));
        for k in 1..=6 {
            let e = self.entry(k);
            if e == p6 || e == p8 {
                let v = self.tables.moves[usize::from(e == p8)];
                self.set_entry(k, e.wrapping_add(v));
                break;
            }
        }
    }

    /// `06E8:2836`: the entries become list positions; the three promotion and relegation swaps of each boundary.
    fn promotion(&mut self, copy: &mut [u8; 177]) {
        for k in 1..=6 {
            let e = self.entry(k);
            if e != 0 {
                for (i, &c) in copy.iter().enumerate().skip(1) {
                    if c == e {
                        self.set_entry(k, i as u8);
                        break;
                    }
                }
            }
        }
        for b in self.tables.boundaries {
            for k in 1..=3u8 {
                self.exchange(copy, b - 3 + k, b + k);
            }
        }
    }

    /// `06E8:28E5`: a club of the positions 17 ..= 80 that is not of the home country goes to position 96.
    fn foreign_out(&mut self) {
        loop {
            let mut clean = true;
            for i in 17..=80usize {
                let c = self.list(i);
                if !self.is_home(c) {
                    clean = false;
                    for p in i..96 {
                        let next = self.list(p + 1);
                        self.set_list(p, next);
                    }
                    self.set_list(96, c);
                    break;
                }
            }
            if clean {
                return;
            }
        }
    }

    /// `06E8:2956`: a home club of the top level found in the positions `p + 1 ..= 96` goes to position 17.
    fn home_in(&mut self) {
        let mut p = 0x11usize;
        loop {
            let mut clean = true;
            if p + 1 > 0x60 {
                return;
            }
            for i in p + 1..=96 {
                let c = self.list(i);
                if self.rec(c, 0x37) == 0 && self.is_home(c) {
                    clean = false;
                    for q in (17..i).rev() {
                        let v = self.list(q);
                        self.set_list(q + 1, v);
                    }
                    self.set_list(17, c);
                    p += 1;
                    break;
                }
            }
            if clean {
                return;
            }
        }
    }

    /// `06E8:29E7`: a home club of the top level found in the positions 97 ..= 176 exchanges with position 96 and goes to position 17.
    fn home_back(&mut self) {
        loop {
            let mut clean = true;
            for i in 97..=CLUBS {
                let c = self.list(i);
                if self.is_home(c) && self.rec(c, 0x37) == 0 {
                    clean = false;
                    let old96 = self.list(96);
                    self.set_list(i, old96);
                    for q in (17..96).rev() {
                        let v = self.list(q);
                        self.set_list(q + 1, v);
                    }
                    self.set_list(17, c);
                    break;
                }
            }
            if clean {
                return;
            }
        }
    }

    /// `06E8:2B01`: the new season's reorder of the club list (a season counter other than 1).
    pub fn reorder(&mut self) {
        self.finalists();
        let mut copy = [0u8; 177];
        for i in 1..=CLUBS {
            copy[i] = self.list(i);
        }
        self.promotion(&mut copy);
        // 2A76: the copy becomes the list; each entry's club exchanges with the target's
        for i in 1..=CLUBS {
            self.set_list(i, copy[i]);
        }
        for k in 1..=6 {
            let e = self.entry(k);
            if e != 0 {
                let target = usize::from(self.world.u8(Region::State, 0x12 + k));
                let (a, b) = (self.list(usize::from(e)), self.list(target));
                self.set_list(usize::from(e), b);
                self.set_list(target, a);
            }
        }
        self.foreign_out();
        self.home_in();
        self.home_back();
    }

    // --- 01EF:2142 (F179) ----------------------------------------------------------------------------

    /// `01EF:2142`: the levels (`+0x37`) and places (`+0x36`) from the list's positions.
    pub fn levels(&mut self) {
        let show_movement = self.season() != 1 && presentation::enabled();
        let mut promoted = MovementList::default();
        let mut relegated = MovementList::default();
        for (level, lo, hi) in [
            (0u8, 1usize, 16usize),
            (1, 17, 32),
            (2, 33, 48),
            (3, 49, 64),
            (4, 65, 80),
            (5, 81, 96),
            (6, 97, 176),
        ] {
            for (place, i) in (lo..=hi).enumerate() {
                let club = self.list(i);
                let l = if level == 5 && !self.is_home(club) {
                    6
                } else {
                    level
                };
                if show_movement {
                    let old = self.rec(club, 0x37);
                    match (old as i8).cmp(&(l as i8)) {
                        std::cmp::Ordering::Greater => promoted.push(l, club),
                        std::cmp::Ordering::Less => relegated.push(old, club),
                        std::cmp::Ordering::Equal => {}
                    }
                }
                self.set_rec(club, 0x37, l);
                self.set_rec(club, 0x36, if l < 5 { place as u8 + 1 } else { 0 });
            }
        }
        if show_movement {
            use presentation::{Movement, Page};
            for (movement, list) in [
                (Movement::Promoted, promoted),
                (Movement::Relegated, relegated),
            ] {
                presentation::show(
                    Page::SeasonMovement {
                        movement,
                        clubs: list.clubs,
                    },
                    self.world,
                );
            }
        }
    }

    // --- the ratings (F173) ----------------------------------------------------------------------------

    fn level_index(&self, club: u8, len: usize) -> Result<usize, Unported> {
        let b = self.rec(club, 0x37);
        if usize::from(b) < len {
            Ok(usize::from(b))
        } else {
            Err(Unported("01EF:232F"))
        }
    }

    /// `01EF:232F`: the blend toward the level table (a season counter other than 1), in the list's order.
    pub fn blend(&mut self) -> Result<(), Unported> {
        if self.season() == 1 {
            return Ok(());
        }
        for i in 1..=CLUBS {
            let c = self.list(i);
            let t1 = u16::from(self.tables.level_t1[self.level_index(c, 7)?]);
            let rank = u16::from(self.rec(c, 0x33));
            let r = u16::from(self.world.u8(Region::D936, usize::from(c) - 1));
            let sum = (3 * r + 3).wrapping_add(t1.wrapping_sub(rank));
            self.world
                .set_u8(Region::D936, usize::from(c) - 1, (sum >> 2) as u8);
        }
        Ok(())
    }

    /// `1B55:2A7C`: the step of 5 to the cap of a computer club of level 0-2, in club-number order.
    pub fn step(&mut self) -> Result<(), Unported> {
        for c in 1..=CLUBS as u8 {
            if self.is_human(c) || (self.rec(c, 0x37) as i8) >= 3 {
                continue;
            }
            let cap =
                self.tables.step_t2[self.level_index(c, 3).map_err(|_| Unported("1B55:2A7C"))?];
            if cap > self.world.u8(Region::D9e6, usize::from(c) - 1) {
                self.world.add_u8(Region::D9e6, usize::from(c) - 1, 5);
            }
        }
        Ok(())
    }

    /// `01EF:23B9(club)`: a computer club's two staff entries: the stronger first (the entries' contents are exchanged in four tables).
    fn staff_order_of(&mut self, club: u8) {
        if self.is_human(club) {
            return;
        }
        let (a, b) = (
            usize::from(self.rec_word(club, 0x28)),
            usize::from(self.rec_word(club, 0x2A)),
        );
        if b == 0 || a == 0 {
            return;
        }
        let rating = |w: &GuestWorld, k: usize| w.u8(Region::Dcc8, 4 * k + 2);
        if rating(self.world, b) <= rating(self.world, a) {
            return;
        }
        let w = &mut *self.world;
        let swap = |w: &mut GuestWorld, region: Region, size: usize| {
            for k in 0..size {
                let (x, y) = (w.u8(region, size * a + k), w.u8(region, size * b + k));
                w.set_u8(region, size * a + k, y);
                w.set_u8(region, size * b + k, x);
            }
        };
        swap(w, Region::Dcd4, 1);
        swap(w, Region::Names11, 11);
        swap(w, Region::Dcc8, 4);
        swap(w, Region::Dcd0, 1);
        w.set_u8(Region::Dcc8, 4 * a + 3, 0);
        w.set_u8(Region::Dcc8, 4 * b + 3, 1);
    }

    /// `01EF:24E4` pass 1: the stronger staff entry of every computer club first, in the list's order.
    pub fn staff_order(&mut self) {
        for i in 1..=CLUBS {
            let c = self.list(i);
            self.staff_order_of(c);
        }
    }

    /// `01EF:24E4` pass 2: a staff rating from the club, in club-number order, two draws per club with a staff word.
    pub fn staff_rating(&mut self) {
        for c in 1..=CLUBS as u8 {
            let w = usize::from(self.rec_word(c, 0x30));
            if w == 0 {
                continue;
            }
            let b = i32::from(self.world.u8(Region::Dcc8, 4 * w + 2));
            let d1 = i32::from(self.draw(32, "01EF:256C"));
            let d2 = i32::from(self.draw(32, "01EF:2574"));
            let rank = i32::from(self.rec(c, 0x33));
            let base = (3 * b + 3 + (0xB1 - rank)) / 4;
            let v = (base + d2 - d1).max(1);
            self.world.set_u8(Region::Dcc8, 4 * w + 2, v as u8);
        }
    }

    /// `01EF:24E4`: both passes.
    pub fn staff(&mut self) {
        self.staff_order();
        self.staff_rating();
    }

    // --- 01EF:2B18 (F174) ----------------------------------------------------------------------------

    /// `01EF:2B18`: the three club links `+0x3B ..= 0x3D`: three draws per club among the clubs of its own country.
    pub fn links(&mut self) -> Result<(), Unported> {
        const FRAME: usize = 0xAEC;
        let mut f = vec![0u8; FRAME];
        // offsets from bp (negative): cnt[g] at -0xAE5 + g, B[k] at -0xA65 + k, A[k][g] at -0xA81 + 128 k + g
        let at = |off: i32| -> Result<usize, Unported> {
            let i = FRAME as i32 + off;
            if (0..FRAME as i32).contains(&i) {
                Ok(i as usize)
            } else {
                Err(Unported("01EF:2B18"))
            }
        };
        for c in 1..=CLUBS as u8 {
            for j in 0..3 {
                self.set_rec(c, 0x3B + j, 0);
            }
            let g = i32::from(self.country(c));
            let a = at(-0xAE5 + g)?;
            f[a] = f[a].wrapping_add(1);
            let k = i32::from(f[a]);
            if self.is_home(c) {
                f[at(-0xA65 + k)?] = c;
            } else {
                f[at(-0xA81 + 128 * k + g)?] = c;
            }
        }
        for c in 1..=CLUBS as u8 {
            let g = i32::from(self.country(c));
            let n = u16::from(f[at(-0xAE5 + g)?]);
            for j in 1..=3usize {
                let v = if self.is_home(c) {
                    let r = i32::from(self.draw(n, "01EF:2C4B"));
                    f[at(-0xA65 + r)?]
                } else {
                    let r = i32::from(self.draw(n, "01EF:2CA3"));
                    f[at(-0xA81 + 128 * r + g)?]
                };
                self.set_rec(c, 0x3A + j, v);
            }
        }
        Ok(())
    }
}

/// The season-end entry's part (`01EF:3DCE` calls `25FD`): the scores, the ranks and the cleared scores. The head's parts (`reorder`,
/// `levels`, `blend`, `step`, `staff`, `links` of [`Clubs`]) are called by the new season's head (T196) in `01EF:2CD1`'s order.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Clubs::new(world, rng)?.score_and_rank();
    Ok(())
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// [designed: T237] The differential reads the data-segment bytes from the player's own `1-0.EXE` in
/// `.cache` (`ONENIL_EXE` overrides); without it the differential answers nothing.
fn diff_exe() -> Option<&'static onenil_campaign::exe::Exe> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<onenil_campaign::exe::Exe>> = OnceLock::new();
    EXE.get_or_init(onenil_campaign::exe::Exe::for_differential)
        .as_ref()
}

/// The staff entries the differential world holds.
const STAFF: usize = 64;

/// The size of the differential's world blob: seed, country byte, season, two human clubs, the six finalists, the list, the country
/// bytes, the 176 club records, `D936`, `D9E6` and the four staff tables of 64 entries.
pub const DIFF_BLOB: usize =
    2 + 1 + 1 + 2 + 6 + 176 + 176 + 176 * 62 + 176 + 176 + STAFF * (4 + 1 + 11 + 1);

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T195.py`): `<op> <hex of the blob>`, the
/// ops `rank` (`01EF:25FD`), `reorder` (`06E8:2B01`), `levels` (`01EF:2142`), `blend` (`232F`), `step` (`1B55:2A7C`),
/// `staff` (`24E4`), `links` (`2B18`); the answer is the seed and a hash of everything the routines may write.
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
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let mut at = 12 + 176;
    data[2_934..2_934 + 176].copy_from_slice(&b[at..at + 176]);
    let mut w = GuestWorld::load(save, League::new(data).ok()?).ok()?;
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[0], b[1]]));
    w.set_u8(Region::HeaderByte, 0, b[2]);
    w.set_u8(Region::State, 1, b[3]);
    w.set_u8(Region::HumanClubs, 0, b[4]);
    w.set_u8(Region::HumanClubs, 1, b[5]);
    for k in 0..6 {
        w.set_u8(Region::State, 9 + k, b[6 + k]);
    }
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, b[12 + i]);
    }
    at += 176;
    w.region_mut(Region::Clubs62)[..176 * 62].copy_from_slice(&b[at..at + 176 * 62]);
    at += 176 * 62;
    w.region_mut(Region::D936)[..176].copy_from_slice(&b[at..at + 176]);
    at += 176;
    w.region_mut(Region::D9e6)[..176].copy_from_slice(&b[at..at + 176]);
    at += 176;
    w.region_mut(Region::Dcc8)[..4 * STAFF].copy_from_slice(&b[at..at + 4 * STAFF]);
    at += 4 * STAFF;
    w.region_mut(Region::Dcd4)[..STAFF].copy_from_slice(&b[at..at + STAFF]);
    at += STAFF;
    w.region_mut(Region::Names11)[..11 * STAFF].copy_from_slice(&b[at..at + 11 * STAFF]);
    at += 11 * STAFF;
    w.region_mut(Region::Dcd0)[..STAFF].copy_from_slice(&b[at..at + STAFF]);
    let mut rng = crate::guest_rng();
    {
        let mut clubs = Clubs {
            world: &mut w,
            rng: &mut rng,
            tables: Tables::from_exe(diff_exe()?)?,
        };
        match op {
            "rank" => clubs.score_and_rank(),
            "reorder" => clubs.reorder(),
            "levels" => clubs.levels(),
            "blend" => clubs.blend().ok()?,
            "step" => clubs.step().ok()?,
            "staff" => clubs.staff(),
            "links" => clubs.links().ok()?,
            _ => return None,
        }
    }
    let mut all = w.region(Region::TableOrder)[..176].to_vec();
    all.extend_from_slice(&w.region(Region::Clubs62)[..176 * 62]);
    all.extend_from_slice(&w.region(Region::State)[..0x30]);
    all.extend_from_slice(&w.region(Region::D936)[..176]);
    all.extend_from_slice(&w.region(Region::D9e6)[..176]);
    all.extend_from_slice(&w.region(Region::Dcc8)[..4 * STAFF]);
    all.extend_from_slice(&w.region(Region::Dcd4)[..STAFF]);
    all.extend_from_slice(&w.region(Region::Names11)[..11 * STAFF]);
    all.extend_from_slice(&w.region(Region::Dcd0)[..STAFF]);
    Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
}
