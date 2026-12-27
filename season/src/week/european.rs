//! [designed: T188, 2026-12-19] The European cups' knockout rounds (F197, F198): the week handler's calls `01EF:4A8F` (weeks 12, 33, 43), the round `06E8:1384`
//! with its survivors `1081`, the advance test `1B55:1ADA` (aggregate, away goals, the status nibble 8: `17F9`, `1A8B`, `1A1C`, `19CD`),
//! the payment `1B55:4B1C` (+ the staff raise `1B55:4A8F`), the draw `06E8:08A3`, the calendar writer `1B55:3B99`, the next week `06E8:102E`, and the human
//! managers' prize `1B55:34B1`. Read from the listing (`seg_01EF_07.asm`, `seg_06E8_01/02.asm`, `seg_1B55_03/05/06/07.asm`, `seg_232A_01.asm`).
//!
//! The draws go through the game's stream, in the listing's order (the draw's `random(n)`, named by its return address).
//!
//! The European Cup's group draw `06E8:120B` (week 22) and final `06E8:117C` (week 53) are T189's `european_groups`, called from `round`. `1B55:3D6D(week)`,
//! the friendly pairing, runs after the rounds of the weeks 10 to 22 (F523) and after the domestic cups' draws (`cups`). The draw screens
//! `06E8:1B31` are text and a key, no state.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T188";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:4A8F";

const CLUB_RECORD: usize = 62;
/// [designed: T237, CLAUDE.md rule 17] The data-segment tables of this part, read from the player's own
/// `1-0.EXE` (`GuestWorld::ds`); none is copied here. `DS:113C` and `DS:113E` the venue nibbles of the two
/// clubs of a pair, by `single` (F197 item 4); `DS:108A` the human prize by the competition kind, in
/// thousands (word table, kinds 0 ..= 9; [confirmed: `1B55:353D`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    venue_first: [u8; 2],
    venue_second: [u8; 2],
    prize: [u16; 10],
}

impl Tables {
    fn read_with<'a>(ds: impl Fn(usize, usize) -> Option<&'a [u8]>) -> Option<Self> {
        let words = ds(0x108A, 20)?;
        let mut prize = [0u16; 10];
        for (k, p) in prize.iter_mut().enumerate() {
            *p = u16::from_le_bytes([words[2 * k], words[2 * k + 1]]);
        }
        Some(Self {
            venue_first: ds(0x113C, 2)?.try_into().ok()?,
            venue_second: ds(0x113E, 2)?.try_into().ok()?,
            prize,
        })
    }

    /// The tables of the world's attached executable.
    pub fn read(world: &GuestWorld) -> Result<Self, Unported> {
        Self::read_with(|o, n| world.ds(o, n)).ok_or(Unported(
            "DS:108A tables of 1B55:3B99 (no 1-0.EXE attached, or a short one)",
        ))
    }

    /// The tables of an executable (a synthetic one in the tests).
    pub fn from_exe(exe: &onenil_campaign::exe::Exe) -> Option<Self> {
        Self::read_with(|o, n| exe.ds(o, n))
    }
}

const MANAGER_RECORD: usize = 0x5E;

/// The European cups on the guest world, with the game's random stream.
pub struct European<'a> {
    pub world: &'a mut GuestWorld,
    pub rng: &'a mut GameRng,
    /// The data-segment tables of the world's executable.
    pub tables: Tables,
}

impl<'a> European<'a> {
    /// The European cups over a world; it needs its `1-0.EXE` attached (`GuestWorld::with_exe`).
    pub fn new(world: &'a mut GuestWorld, rng: &'a mut GameRng) -> Result<Self, Unported> {
        let tables = Tables::read(world)?;
        Ok(Self { world, rng, tables })
    }

    fn record(&self, club: u8, k: usize) -> u8 {
        self.world
            .u8(Region::Clubs62, CLUB_RECORD * (usize::from(club) - 1) + k)
    }
    fn cal(&self, club: u8, week: u8, k: usize) -> u8 {
        self.world.u8(
            Region::Clubs174,
            174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + k,
        )
    }
    fn set_cal(&mut self, club: u8, week: u8, k: usize, v: u8) {
        self.world.set_u8(
            Region::Clubs174,
            174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + k,
            v,
        );
    }
    fn score(&self, club: u8, week: u8) -> u8 {
        self.world.u8(
            Region::Clubs58,
            58 * (usize::from(club) - 1) + usize::from(week) - 1,
        )
    }

    /// `1B55:17F9`: the goals for and against of the club over two weeks (byte sums of the score bytes' nibbles).
    pub fn goals(&self, club: u8, w1: u8, w2: u8) -> (u8, u8) {
        let (a, b) = (self.score(club, w1), self.score(club, w2));
        (
            (a & 0xF).wrapping_add(b & 0xF),
            (a >> 4).wrapping_add(b >> 4),
        )
    }

    /// `1B55:1A8B` / `19CD(flag)`: the week of the two in which the club's venue nibble is `flag`, else the second.
    fn leg_week(&self, club: u8, w1: u8, w2: u8, flag: u8) -> u8 {
        if self.cal(club, w1, 2) & 0xF == flag {
            w1
        } else {
            w2
        }
    }

    /// `1B55:1A1C`: the aggregate is level and so are the away goals.
    pub fn full_tie(&self, club: u8, w1: u8, w2: u8) -> bool {
        let (gf, ga) = self.goals(club, w1, w2);
        if gf != ga {
            return false;
        }
        let home = self.leg_week(club, w1, w2, 1);
        let away = self.leg_week(club, w1, w2, 0);
        // the goals the club scored away against the goals it conceded at home (the opponent's away goals)
        self.score(club, away) & 0xF == self.score(club, home) >> 4
    }

    /// `1B55:1ADA(club, w1, w2)` (F197 item 1): the club goes through on the aggregate, then the away goals, then a full tie marked 8 in the
    /// status nibble of its second leg.
    pub fn advances(&self, club: u8, w1: u8, w2: u8) -> bool {
        let (gf, ga) = self.goals(club, w1, w2);
        if gf > ga {
            return true;
        }
        if gf == ga {
            let home = self.leg_week(club, w1, w2, 1);
            let away = self.leg_week(club, w1, w2, 0);
            if self.score(club, away) & 0xF > self.score(club, home) >> 4 {
                return true;
            }
        }
        self.full_tie(club, w1, w2) && self.cal(club, w2, 2) >> 4 == 8
    }

    /// `06E8:102E`: the second leg's week.
    pub fn second_leg_week(week: u8) -> u8 {
        match week {
            0x14 => 0x16,
            0x1B => 0x21,
            0x27 => 0x2B,
            0x30 => 0x35,
            _ => 0,
        }
    }

    /// `1B55:3B99(flag, kind, week, a, b)` (F197 item 3): both clubs' calendar entries of the pair; `a` is the first-named club (venue
    /// `DS:113C`), `b` its opponent (`DS:113E`).
    pub fn write_pair(&mut self, flag: u8, kind: u8, week: u8, a: u8, b: u8) {
        let single = usize::from(
            (kind == 3 && week > 0x19)
                || (kind == 4 && week > 0x29)
                || (kind == 6 && week == 0x39)
                || (kind == 7 && week == 0x30),
        );
        self.set_cal(a, week, 1, b);
        self.set_cal(a, week, 0, kind);
        self.set_cal(
            a,
            week,
            2,
            (flag << 4).wrapping_add(self.tables.venue_first[single]),
        );
        self.set_cal(b, week, 1, a);
        self.set_cal(b, week, 0, kind);
        self.set_cal(
            b,
            week,
            2,
            (flag << 4).wrapping_add(self.tables.venue_second[single]),
        );
    }

    /// [confirmed: F387 item 2, F314 (`1B55:3C82`), F435 (`3CE5`)] `1B55:3D6D(week)`, the pairing of friendlies: the table
    /// order is replaced by the clubs in the order of their rank byte `+0x33`, `3C82` swaps six pairs of 8-club blocks by
    /// `random(3)`, `random(30)` picks the pairs of places of the 16 x 16 table `DS:1163 ..`, and for each and each of the 11
    /// offsets `DS:1264 ..` the two clubs meet (`3B99`, kind 2) unless both are of level 5 or more, either has an opponent
    /// that week, or one is a human's and the game record's `+0xF5` is 0. The table order is restored.
    pub fn friendlies(&mut self, week: u8) -> Result<(), Unported> {
        const NO_TABLES: Unported = Unported("DS:1139 tables of 1B55:3D6D (no 1-0.EXE attached)");
        let pairs = self
            .world
            .ds(0x1153 + 17, 16 * 16)
            .ok_or(NO_TABLES)?
            .to_vec();
        let offsets = self.world.ds(0x1264, 11).ok_or(NO_TABLES)?.to_vec();
        let firsts = self.world.ds(0x1139, 25).ok_or(NO_TABLES)?.to_vec();
        let seconds = self.world.ds(0x114B, 25).ok_or(NO_TABLES)?.to_vec();
        let saved = self.world.region(Region::TableOrder).to_vec();
        for &club in &saved {
            let place = usize::from(self.record(club, 0x33));
            if place == 0 || place > saved.len() {
                return Err(Unported("1B55:3D6D (a rank byte outside 1 ... 176)"));
            }
            self.world.set_u8(Region::TableOrder, place - 1, club);
        }
        let which = usize::from(self.rng.draw(self.world.image_mut(), 3, "1B55:3C8D"));
        for i in 1..=6 {
            let (a, b) = (firsts[6 * which + i], seconds[6 * which + i]);
            if !(1..=169).contains(&a) || !(1..=169).contains(&b) {
                return Err(Unported("1B55:3C82 (a block outside the list)"));
            }
            let order = self.world.region_mut(Region::TableOrder);
            for k in 0..8 {
                order.swap(usize::from(a) - 1 + k, usize::from(b) - 1 + k);
            }
        }
        let drawn = self.rng.draw(self.world.image_mut(), 0x1E, "1B55:3DC4");
        for i in 0..16usize {
            for j in 0..16usize {
                let value = pairs[16 * i + j];
                if value == 0 || u16::from(value) != drawn {
                    continue;
                }
                for &offset in &offsets {
                    let at = |k: usize| self.world.u8(Region::TableOrder, usize::from(offset) + k);
                    let (a, c) = (at(i), at(j));
                    let high = |club| (self.record(club, 0x37) as i8) >= 5;
                    if (high(a) && high(c))
                        || self.cal(a, week, 1) != 0
                        || self.cal(c, week, 1) != 0
                    {
                        continue;
                    }
                    let human = (0..2).any(|k| {
                        let h = self.world.u8(Region::HumanClubs, k);
                        h == a || h == c
                    });
                    if human && self.world.u8(Region::State, 0xF5) == 0 {
                        continue;
                    }
                    // [confirmed: F160, F435 §3] `3CE5` waits with the notice before the calendar write.
                    if human {
                        super::presentation::show(
                            super::presentation::Page::Friendly {
                                week,
                                home: a,
                                away: c,
                            },
                            self.world,
                        );
                    }
                    self.write_pair(0, 2, week, a, c);
                }
            }
        }
        self.world
            .region_mut(Region::TableOrder)
            .copy_from_slice(&saved);
        Ok(())
    }

    /// `1B55:4A8F(club, v)`: the ratings of the club's first two staff entries rise by `v`, clamped to 1 ..= 0xB0.
    fn staff_raise(&mut self, club: u8, v: u8) {
        let at = CLUB_RECORD * (usize::from(club) - 1);
        for k in 0..2 {
            let w = usize::from(self.world.u16(Region::Clubs62, at + 0x28 + 2 * k));
            if w != 0 {
                let r = (i32::from(self.world.u8(Region::Dcc8, 4 * w + 2)) + i32::from(v))
                    .clamp(1, 0xB0);
                self.world.set_u8(Region::Dcc8, 4 * w + 2, r as u8);
            }
        }
    }

    /// `1B55:4B1C(club, v)`: `+0x35` and `+0x34` rise by `v` (bytes), then the staff raise.
    pub fn pay(&mut self, club: u8, v: u8) {
        let at = CLUB_RECORD * (usize::from(club) - 1);
        self.world.add_u8(Region::Clubs62, at + 0x35, v);
        self.world.add_u8(Region::Clubs62, at + 0x34, v);
        self.staff_raise(club, v);
    }

    /// `06E8:08A3(flag, kind, week, n)`: the survivors (1-based `arr[1 ..= n]`) shuffled by `random(n)` swaps, two per pair, and paired from the
    /// end: `3B99` of `arr[m + 1]` and `arr[m + 2]`.
    pub fn draw(&mut self, flag: u8, kind: u8, week: u8, arr: &mut [u8], n: u16) {
        let mut n = n;
        for _ in 1..=(n >> 1) {
            for _ in 0..2 {
                let r = self.rng.draw(self.world.image_mut(), n, "06E8:08D1");
                arr.swap(usize::from(r), usize::from(n));
                n -= 1;
            }
            let (a, b) = (arr[usize::from(n) + 1], arr[usize::from(n) + 2]);
            self.write_pair(flag, kind, week, a, b);
        }
    }

    /// `1B55:34B1(manager, week, kind)`: a human manager whose club is drawn into the round (a calendar entry of the kind with an opponent
    /// in the round's first week) is paid the kind's prize.
    pub fn prize(&mut self, manager: usize, week: u8, kind: u8) {
        let club = self.world.u8(Region::HumanClubs, manager - 1);
        if club == 0 || self.cal(club, week, 1) == 0 || self.cal(club, week, 0) != kind {
            return;
        }
        let amount = u32::from(self.tables.prize[usize::from(kind).min(9)]).wrapping_mul(1000);
        let at = MANAGER_RECORD * manager - 0x3C;
        let old = self.world.i32(Region::Managers, at) as u32;
        self.world
            .set_i32(Region::Managers, at, old.wrapping_add(amount) as i32);
    }

    /// [confirmed: F206 item 2, F317 item 2, the listing `seg_1B55_11.asm` 72D6-73D2] `1B55:72D6`, the winner of a final held by
    /// `club` in `week`: the club itself when `1735` says it won, or for kind 8 (two legs) when `1ADA` says it advances
    /// over the weeks 0x30 and 0x35; else its opponent. The winner gets the staff raise `4B1C` by `raise`, byte `+0x38 :=
    /// slot`, and a human winner the congratulations screen `6F7F` and the prize `34B1` [confirmed: F487 §2].
    pub fn final_won(
        &mut self,
        club: u8,
        week: u8,
        kind: u8,
        slot: u8,
        raise: u8,
    ) -> Result<(), Unported> {
        let won = if kind == 8 {
            self.advances(club, 0x30, 0x35)
        } else {
            crate::week::cups::won(self.world, club, week)
        };
        let winner = if won { club } else { self.cal(club, week, 1) };
        if winner == 0 {
            return Err(Unported("1B55:72D6 (a final without an opponent)"));
        }
        self.pay(winner, raise);
        let at = CLUB_RECORD * (usize::from(winner) - 1) + 0x38;
        self.world.set_u8(Region::Clubs62, at, slot);
        let first = self.world.u8(Region::HumanClubs, 0);
        if winner == first || winner == self.world.u8(Region::HumanClubs, 1) {
            use super::presentation::{self, Honour, Page};
            // [confirmed: F206 §2, F487 §2] `73AE` congratulates the human winner before paying the prize.
            let current_week = self.world.u8(Region::State, 0);
            presentation::show(
                Page::Honours {
                    club: winner,
                    award: Honour::Cup {
                        kind,
                        week: current_week,
                    },
                },
                self.world,
            );
            self.prize(if winner == first { 1 } else { 2 }, week, kind);
        }
        Ok(())
    }

    /// The survivors of the round: in the club list's order, the clubs with an entry of the kind and an opponent in the first week
    /// that go through (`06E8:1081`).
    fn survivors(&self, kind: u8, w1: u8, w2: u8) -> Vec<u8> {
        (1..=176)
            .map(|i| self.world.u8(Region::TableOrder, i - 1))
            .filter(|&c| {
                c != 0
                    && self.cal(c, w1, 1) != 0
                    && self.cal(c, w1, 0) == kind
                    && self.advances(c, w1, w2)
            })
            .collect()
    }

    /// `06E8:1384(week, kind)` for the knockout rounds (kind 7 and 8 at the weeks 20, 27, 39, 48; kind 6 at 20): the survivors are paid 4, the
    /// last two are noted for the game record, the next round is drawn, the away clubs of the first legs host the second legs, and the human
    /// managers drawn in are paid. Stops, before changing anything, at the routines of T189 and at a round the listing does not reach.
    pub fn round(&mut self, kind: u8, week: u8) -> Result<(), Unported> {
        if kind == 6 && week == 0x39 {
            return crate::week::european_groups::final_draw(self);
        }
        if kind == 6 && week == 0x1B {
            return crate::week::european_groups::group_draw(self);
        }
        let (n, w1, w2) = match week {
            0x14 => (16u16, 0x0A, 0x0C),
            0x1B => (8, 0x14, 0x16),
            0x27 => (4, 0x1B, 0x21),
            0x30 => (2, 0x27, 0x2B),
            _ => return Err(Unported("06E8:1384")),
        };
        if kind == 6 && week != 0x14 {
            return Err(Unported("06E8:1384"));
        }
        let found = self.survivors(kind, w1, w2);
        if found.len() < usize::from(n) {
            // the original pays and draws the first n bytes of its scratch buffer, stale ones included
            return Err(Unported("06E8:1081"));
        }
        let mut arr = vec![0u8; 177];
        for (i, &c) in found.iter().enumerate() {
            arr[i + 1] = c;
        }
        for i in 1..=usize::from(n) {
            self.pay(arr[i], 4);
        }
        if n == 2 {
            let at = if kind == 7 { 0x0B } else { 0x0D };
            self.world.set_u8(Region::State, at, arr[1]);
            self.world.set_u8(Region::State, at + 1, arr[2]);
        }
        let final_single = week == 0x30 && kind == 7;
        self.draw(u8::from(final_single), kind, week, &mut arr, n);
        if !(week == 0x30 && kind != 8) {
            for i in 1..=usize::from(n) {
                let club = arr[i];
                if self.cal(club, week, 2) & 0xF == 0 {
                    let opponent = self.cal(club, week, 1);
                    self.write_pair(1, kind, Self::second_leg_week(week), club, opponent);
                }
            }
        }
        // [confirmed: F198 §2] `1B31`, after the ties have been written and before the human prize.
        super::presentation::show(super::presentation::Page::Draw { kind }, self.world);
        for m in 1..=usize::from(self.world.u8(Region::State, 3)) {
            self.prize(m, week, kind);
        }
        Ok(())
    }

    /// `01EF:4A8F(week, flag)`: the rounds of kinds 6 (when `flag`), 7 and 8.
    pub fn after_week(&mut self, week: u8, flag: bool) -> Result<(), Unported> {
        if flag {
            self.round(6, week)?;
        }
        self.round(7, week)?;
        self.round(8, week)?;
        if (0x0A..=0x16).contains(&week) {
            self.friendlies(week)?;
        }
        Ok(())
    }
}

/// The group table's order `DS:DCAE` (F198 item 3): the 1-based position of the clubs of `DS:DCA6` in the table rows `[DS:DCB6]` (12 bytes: played +0,
/// points +1, goals for the word +8, goals against the word +10). `01EF:41EC` sorts the positions 1-4 and 5-8 each by `3FC3` (a quicksort on the
/// points, highest first, not stable) then `40A1` (an insertion pass: equal points, the lower goal difference (a signed byte) or the equal one with
/// fewer goals for moves down). T189's group matches call it; `01EF:4ACD` does in the group weeks.
pub fn sort_groups(world: &mut GuestWorld) {
    fn order(w: &GuestWorld, i: u16) -> u8 {
        w.u8(Region::Dcae, usize::from(i) - 1)
    }
    // an empty position (0, before the group draw) has no row: it reads as zeros
    fn points(w: &GuestWorld, i: u16) -> u8 {
        match order(w, i) {
            0 => 0,
            v => w.u8(Region::Dcb6, 12 * (usize::from(v) - 1) + 1),
        }
    }
    fn goals(w: &GuestWorld, i: u16) -> (u16, u16) {
        match order(w, i) {
            0 => (0, 0),
            v => {
                let at = 12 * (usize::from(v) - 1);
                (w.u16(Region::Dcb6, at + 8), w.u16(Region::Dcb6, at + 10))
            }
        }
    }
    fn quick(w: &mut GuestWorld, lo: u16, hi: u16) {
        let (mut i, mut j) = (lo, hi);
        let pivot = points(w, (lo + hi) >> 1);
        loop {
            while points(w, i) > pivot {
                i += 1;
            }
            while points(w, j) < pivot {
                j = j.wrapping_sub(1);
            }
            if i <= j {
                let (a, b) = (order(w, i), order(w, j));
                w.set_u8(Region::Dcae, usize::from(i) - 1, b);
                w.set_u8(Region::Dcae, usize::from(j) - 1, a);
                i += 1;
                j = j.wrapping_sub(1);
            }
            if i > j {
                break;
            }
        }
        if lo < j {
            quick(w, lo, j);
        }
        if i < hi {
            quick(w, i, hi);
        }
    }
    fn insertion(w: &mut GuestWorld, lo: u16, hi: u16) {
        for i in lo + 1..=hi {
            for j in (i..=hi).rev() {
                if points(w, j) != points(w, j - 1) {
                    continue;
                }
                let (gf, ga) = goals(w, j);
                let (pf, pa) = goals(w, j - 1);
                let (d, pd) = (
                    gf.wrapping_sub(ga) as u8 as i8,
                    pf.wrapping_sub(pa) as u8 as i8,
                );
                if pd < d || (pd == d && gf > pf) {
                    let (a, b) = (order(w, j), order(w, j - 1));
                    w.set_u8(Region::Dcae, usize::from(j) - 1, b);
                    w.set_u8(Region::Dcae, usize::from(j) - 2, a);
                }
            }
        }
    }
    for a in [1u16, 5] {
        quick(world, a, a + 3);
        insertion(world, a, a + 3);
    }
}

/// The European part of step 4 (`01EF:4DB1`-`4E0A`): by the week just played, 12 -> `4A8F(0x14, 1)`, 22 -> `4A8F(0x1B, 1)`, 33 -> `4A8F(0x27, 0)`,
/// 43 -> `4A8F(0x30, 0)`, 53 -> `1384(0x39, 6)`; the group draw (22) and the final (53) are T189's `european_groups`.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let week = world.u8(Region::State, 0);
    if !matches!(week, 12 | 22 | 33 | 43 | 53) {
        return Ok(());
    }
    let mut eu = European::new(world, rng)?;
    match week {
        12 => eu.after_week(0x14, true),
        22 => eu.after_week(0x1B, true),
        33 => eu.after_week(0x27, false),
        43 => eu.after_week(0x30, false),
        53 => eu.round(6, 0x39),
        _ => Ok(()),
    }
}

/// The pairing's differential (`tools/diff/T247.py`): `friendly seed week h1 h2 f5 salt` answers an FNV of the calendars,
/// the table order and the seed. The tables, ranks, levels and calendars follow the formulas the spec shares.
pub fn friendly_diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    if it.next()? != "friendly" {
        return None;
    }
    let v: Vec<u32> = it.map(|t| t.parse().ok()).collect::<Option<_>>()?;
    let [seed, week, h1, h2, f5, salt] = v[..] else {
        return None;
    };
    let t = friendly_tables(salt);
    let spans: Vec<(usize, &[u8])> = t.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    let exe = onenil_campaign::exe::Exe::synthetic(&spans);
    let mut w = super::blank_world().with_exe(std::sync::Arc::new(exe));
    for k in 0..176u32 {
        w.set_u8(Region::TableOrder, k as usize, friendly_order(salt, k));
    }
    for c in 1..=176u32 {
        let at = CLUB_RECORD * (c as usize - 1);
        w.set_u8(Region::Clubs62, at + 0x33, friendly_rank(salt, c));
        w.set_u8(Region::Clubs62, at + 0x37, ((c * salt) % 9) as u8);
        if (c * 3 + salt) % 11 == 0 {
            let cal = 174 * (c as usize - 1) + 3 * (week as usize - 1) + 1;
            w.set_u8(Region::Clubs174, cal, 1);
        }
    }
    w.set_u16(Region::Seed, 0, seed as u16);
    w.set_u8(Region::HumanClubs, 0, h1 as u8);
    w.set_u8(Region::HumanClubs, 1, h2 as u8);
    w.set_u8(Region::State, 0xF5, f5 as u8);
    let mut rng = crate::guest_rng();
    European::new(&mut w, &mut rng)
        .ok()?
        .friendlies(week as u8)
        .ok()?;
    let mut bytes = w.region(Region::Clubs174).to_vec();
    bytes.extend_from_slice(w.region(Region::TableOrder));
    let mut hash = 0x811C_9DC5u32;
    for b in bytes {
        hash = (hash ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    Some(format!("{hash} {}", w.u16(Region::Seed, 0)))
}

fn friendly_order(salt: u32, k: u32) -> u8 {
    (1 + (k * 7 + salt) % 176) as u8
}

/// a permutation of 1 ... 176
fn friendly_rank(salt: u32, c: u32) -> u8 {
    (1 + (c * 5 + salt) % 176) as u8
}

/// The synthetic data-segment tables of the pairing (no original byte): the 3 x 6 block places of `3C82`, a 16 x 16 table
/// of draw values and 11 offsets.
fn friendly_tables(salt: u32) -> Vec<(usize, Vec<u8>)> {
    let block = |k: u32, shift: u32| (1 + 8 * ((k * 3 + salt + shift) % 22)) as u8;
    let firsts: Vec<u8> = (0..25).map(|k| block(k, 0)).collect();
    let seconds: Vec<u8> = (0..25).map(|k| block(k, 9)).collect();
    let pairs: Vec<u8> = (0..256u32).map(|k| ((k * 13 + salt) % 41) as u8).collect();
    let offsets: Vec<u8> = (0..11).map(|t| (16 * t) as u8).collect();
    vec![
        (0x113C, vec![1, 2]),
        (0x113E, vec![0, 2]),
        (0x1139 + 7, firsts[7..].to_vec()),
        (0x114B + 7, seconds[7..].to_vec()),
        (0x1153 + 17, pairs),
        (0x1264, offsets),
        (0x108A, vec![0; 20]),
    ]
}

/// The final winner's differential (`tools/diff/T174_final.py`): `final week kind slot raise club h1 h2 salt` answers an
/// FNV of the club records, the staff table and the managers' records. The calendars, scores, records and staff follow the
/// formulas the spec shares; the clubs are 1 ... 16 and the prize words are `7 k`.
pub fn final_diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    if it.next()? != "final" {
        return None;
    }
    let v: Vec<u32> = it.map(|t| t.parse().ok()).collect::<Option<_>>()?;
    let [week, kind, slot, raise, club, h1, h2, salt] = v[..] else {
        return None;
    };
    let words: Vec<u8> = (0..10u16).flat_map(|k| (7 * k).to_le_bytes()).collect();
    let exe = onenil_campaign::exe::Exe::synthetic(&[(0x108A, &words)]);
    let mut w = super::blank_world().with_exe(std::sync::Arc::new(exe));
    for c in 1..=16u32 {
        let at = CLUB_RECORD * (c as usize - 1);
        w.set_u8(Region::Clubs62, at + 0x34, ((c * salt) % 251) as u8);
        w.set_u8(Region::Clubs62, at + 0x35, ((c + salt) % 253) as u8);
        w.set_u16(Region::Clubs62, at + 0x28, (c * 2 - 1) as u16);
        w.set_u16(Region::Clubs62, at + 0x2A, ((c * 2) % 30) as u16);
        for week in [week, 0x30, 0x35] {
            let h = c * 31 + week * 17 + salt;
            let at = 174 * (c as usize - 1) + 3 * (week as usize - 1);
            w.set_u8(Region::Clubs174, at, kind as u8);
            w.set_u8(Region::Clubs174, at + 1, (1 + (c + h / 7) % 16) as u8);
            w.set_u8(
                Region::Clubs174,
                at + 2,
                (((h / 3) % 10) * 16 + h % 2) as u8,
            );
            let score = 58 * (c as usize - 1) + week as usize - 1;
            w.set_u8(
                Region::Clubs58,
                score,
                (((h % 4) << 4) | ((h / 5) % 4)) as u8,
            );
        }
    }
    for s in 1..=32u32 {
        w.set_u8(Region::Dcc8, 4 * s as usize + 2, ((s * salt) % 200) as u8);
    }
    w.set_u8(Region::HumanClubs, 0, h1 as u8);
    w.set_u8(Region::HumanClubs, 1, h2 as u8);
    let mut rng = crate::guest_rng();
    European::new(&mut w, &mut rng)
        .ok()?
        .final_won(club as u8, week as u8, kind as u8, slot as u8, raise as u8)
        .ok()?;
    let mut hash = 0x811C_9DC5u32;
    for region in [Region::Clubs62, Region::Dcc8, Region::Managers] {
        for &b in w.region(region) {
            hash = (hash ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
    }
    Some(hash.to_string())
}

/// The differential's world from its blob (`DIFF_BLOB` bytes), shared with T189's.
pub fn diff_world(b: &[u8]) -> Option<GuestWorld> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).ok()?).ok()?;
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[0], b[1]]));
    w.set_u8(Region::HumanClubs, 0, b[2]);
    w.set_u8(Region::HumanClubs, 1, b[3]);
    w.set_u8(Region::State, 3, b[4]);
    w.region_mut(Region::State)[..16].copy_from_slice(&b[5..21]);
    w.set_u8(Region::State, 3, b[4]);
    let mut at = 21;
    w.region_mut(Region::TableOrder)[..176].copy_from_slice(&b[at..at + 176]);
    at += 176;
    w.region_mut(Region::Clubs62)[..NC * 62].copy_from_slice(&b[at..at + NC * 62]);
    at += NC * 62;
    w.region_mut(Region::Clubs174)[..NC * 174].copy_from_slice(&b[at..at + NC * 174]);
    at += NC * 174;
    w.region_mut(Region::Clubs58)[..NC * 58].copy_from_slice(&b[at..at + NC * 58]);
    at += NC * 58;
    w.region_mut(Region::Dcc8)[..256].copy_from_slice(&b[at..at + 256]);
    at += 256;
    w.region_mut(Region::Managers)[..188].copy_from_slice(&b[at..at + 188]);
    Some(w)
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// [designed: T237] The differential reads the data-segment bytes from the player's own `1-0.EXE` in
/// `.cache` (`ONENIL_EXE` overrides), else the research listing (`Exe::for_differential`, differentials and tests only).
fn diff_exe() -> Option<&'static onenil_campaign::exe::Exe> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<onenil_campaign::exe::Exe>> = OnceLock::new();
    EXE.get_or_init(onenil_campaign::exe::Exe::for_differential)
        .as_ref()
}

/// The clubs the differential's world holds.
const NC: usize = 48;
/// The size of the differential's world blob: seed, the human clubs and the manager count, the first 16 bytes of the game state, the
/// list, the club records, calendars and score bytes of the first 48 clubs, 64 staff entries and the two managers' records.
pub const DIFF_BLOB: usize = 2 + 2 + 1 + 16 + 176 + NC * (62 + 174 + 58) + 64 * 4 + 188;

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T188.py`): `round <kind> <week> <hex of the blob>`
/// runs `06E8:1384(week, kind)`; the answer is the seed and a hash of everything the round may write.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    if op == "groups" {
        let hex = words.next()?;
        if hex.len() != 2 * (8 + 96) {
            return None;
        }
        let b: Vec<u8> = (0..104)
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
        w.region_mut(Region::Dcae)[..8].copy_from_slice(&b[..8]);
        w.region_mut(Region::Dcb6)[..96].copy_from_slice(&b[8..]);
        sort_groups(&mut w);
        return Some(
            w.region(Region::Dcae)[..8]
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    if op != "round" {
        return None;
    }
    let kind: u8 = words.next()?.parse().ok()?;
    let week: u8 = words.next()?.parse().ok()?;
    let hex = words.next()?;
    if hex.len() != 2 * DIFF_BLOB {
        return None;
    }
    let b: Vec<u8> = (0..DIFF_BLOB)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect::<Option<_>>()?;
    let mut w = diff_world(&b)?;
    let mut rng = crate::guest_rng();
    European {
        world: &mut w,
        rng: &mut rng,
        tables: Tables::from_exe(diff_exe()?)?,
    }
    .round(kind, week)
    .ok()?;
    let mut all = w.region(Region::State)[..16].to_vec();
    all.extend_from_slice(&w.region(Region::Clubs62)[..NC * 62]);
    all.extend_from_slice(&w.region(Region::Clubs174)[..NC * 174]);
    all.extend_from_slice(&w.region(Region::Dcc8)[..256]);
    all.extend_from_slice(&w.region(Region::Managers)[..188]);
    Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
}
