//! [confirmed: archaeology F194, F195, F172; `runs/T197/check.py`, `runs/T198/check.py`; `seg_1998_02.asm`
//! 0DAE-0DD2, 11EC-12B1, 12BE-1391, 13F9-14A2; `seg_1998_03.asm` 14A5-15F7, 186C-1B96] The squad pass
//! after a result: the fitness (`11EC` the clamp, `13F9` the injury step, `14A5` the per-player step), the
//! form (`0DAE`), the cards (`12BE`), the human managers' rating (`154E` with `5284`), and `1897`, the pass of
//! one club over its twenty slots.
//!
//! The arithmetic is written as plain functions on the values the routine reads and the draws it takes (the
//! shape archaeology's `runs/T197` and `runs/T198` model it in), and the routines on the guest world draw in
//! the listing's order and call them. Draw sites are the return addresses of the original's calls.
//!
//! [designed] The match gate `DS:D6DD` is a transient of the matchday (`0AB9:E5EF`), not a field of the
//! save: it is an argument here. [confirmed: F195] a byte of goals-for of `0xFF` is the "no result" value.
//!
//! Step 6 (`run`) is `1998:16B1` for the two managers (`Squads::manager_pass`, F359, T174) and then `1998:15FA` (`Squads::no_fixture_pass`); `human_squads.rs` (a stub of T169) is left as it is. The third caller of `1897`,
//! `0AB9:ED56`, is not read (F195).
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T175";
/// The routine step 6 reaches first.
pub const ROUTINE: &str = "1998:16B1";

/// [designed: T237, CLAUDE.md rule 17] The tables the squad pass reads, taken from the player's own
/// `1-0.EXE` (`GuestWorld::ds`): [confirmed: F194 item 1] `DS:0D72` the fitness cap by `age > rating + 3`
/// (two bytes); [confirmed: F195 item 3] `DS:0D74` the weight of a goal by position (16 words) and
/// `DS:0D1A` the form a goal gives by position (16 bytes). None is copied here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    caps: [i32; 2],
    goal_weight: [u16; 16],
    goal_form: [u8; 16],
}

impl Tables {
    /// Read the tables through a span reader (`DS:offset`, length); None when a span is missing.
    fn read_with<'a>(ds: impl Fn(usize, usize) -> Option<&'a [u8]>) -> Option<Self> {
        let caps = ds(0x0D72, 2)?;
        let words = ds(0x0D74, 32)?;
        let mut t = Self {
            caps: [i32::from(caps[0]), i32::from(caps[1])],
            goal_weight: [0; 16],
            goal_form: [0; 16],
        };
        for (i, w) in t.goal_weight.iter_mut().enumerate() {
            *w = u16::from_le_bytes([words[2 * i], words[2 * i + 1]]);
        }
        t.goal_form.copy_from_slice(ds(0x0D1A, 16)?);
        Some(t)
    }

    /// The tables of the world's attached executable.
    pub fn read(world: &GuestWorld) -> Result<Self, Unported> {
        Self::read_with(|o, n| world.ds(o, n)).ok_or(Unported(
            "DS:0D72 tables of 1998:1897 (no 1-0.EXE attached, or a short one)",
        ))
    }

    /// The tables of an executable (a synthetic one in the tests).
    pub fn from_exe(exe: &onenil_campaign::exe::Exe) -> Option<Self> {
        Self::read_with(|o, n| exe.ds(o, n))
    }
}

/// The set element `n` of `232A:00D5` / `00F8` / `24BC:0259` is the bit `n - 1`.
const fn bit(n: u8) -> u8 {
    1 << (n - 1)
}

fn sbyte(x: i32) -> i32 {
    i32::from(x as u8 as i8)
}

// --- the arithmetic (the models of runs/T197 and runs/T198) ---------------------------------------

/// `1998:11EC`: the fitness clamp. The argument is a byte (its low byte, signed); the result is at least 1,
/// at most `DS:0D72[age > rating + 3]`, and for an age above 19 at most `27 + (physio >> 5)`.
pub fn clamp(t: &Tables, v: i32, age: u8, rating: u8, physio: u8) -> i32 {
    let mut v = sbyte(v).max(1);
    let cap = t.caps[usize::from(i32::from(age) > i32::from(rating) + 3)];
    v = v.min(cap);
    if age > 19 {
        v = v.min(27 + i32::from(physio >> 5));
    }
    v
}

/// `1998:14A5` with a flag other than 0 (14C6-14EE): `v + r8 - r2` clamped; `r2` is drawn first.
pub fn play_value(t: &Tables, v: i8, age: u8, rating: u8, physio: u8, r2: u16, r8: u16) -> i32 {
    clamp(
        t,
        i32::from(v) + i32::from(r8) - i32::from(r2),
        age,
        rating,
        physio,
    )
}

/// `1998:14A5` with the flag 0 (14F4-1527): `v + r2 - r3` clamped (`r3` is drawn first), then one more
/// below 0x19.
pub fn rest_value(t: &Tables, v: i8, age: u8, rating: u8, physio: u8, r3: u16, r2: u16) -> i32 {
    let v = clamp(
        t,
        i32::from(v) + i32::from(r2) - i32::from(r3),
        age,
        rating,
        physio,
    );
    if sbyte(v) < 0x19 {
        v + 1
    } else {
        v
    }
}

/// `1998:13F9` (1424-149A): the fitness `v + r2 - r8` clamped (`r2` is drawn first), the injury counter
/// minus `rd` (a draw of `1 ..= (physio >> 5) + 1`), floored at 0; returns the fitness, the counter and
/// whether the counter reached 0 (the recovery).
#[allow(clippy::too_many_arguments)]
pub fn injury_value(
    t: &Tables,
    v: i8,
    injury: u8,
    age: u8,
    rating: u8,
    physio: u8,
    r2: u16,
    r8: u16,
    rd: u16,
) -> (i32, u8, bool) {
    let fitness = clamp(
        t,
        i32::from(v) + i32::from(r2) - i32::from(r8),
        age,
        rating,
        physio,
    );
    let counter = (injury.wrapping_sub(rd as u8) as i8).max(0) as u8;
    (fitness, counter, counter == 0)
}

/// `1998:12BE` on the byte `p15[0xB]`: a suspension served (bits 2 and 8) is cleared, a sending-off (6)
/// suspends (sets 8) and is cleared, a booking (5): the first yellow sets 4, the second suspends (sets 8)
/// and clears 4; the booking is cleared.
pub fn cards(mut b: u8) -> u8 {
    b &= !bit(2) & !bit(8);
    if b & bit(6) != 0 {
        b |= bit(8);
    }
    b &= !bit(6);
    if b & bit(5) != 0 {
        if b & bit(4) == 0 {
            b |= bit(4);
        } else {
            b |= bit(8);
            b &= !bit(4);
        }
    }
    b & !bit(5)
}

/// `1998:0DAE`: a byte (its low byte, signed) clamped to 1 ..= 32.
pub fn form_clamp(v: i32) -> u8 {
    sbyte(v).clamp(1, 32) as u8
}

/// `1998:1897` at 1A44-1A6B: after the pass a computer club's reserve (slot above 11) plays his group.
pub fn reserve_position(position: u8, group: u8, slot: usize, human: bool) -> u8 {
    if slot > 11 && !human {
        group
    } else {
        position
    }
}

/// `1998:1897` at 1B20-1B4D: a goal goes to the picked player (group not 0) when the second draw
/// `random(rating)` is strictly above the first, `random(weight)`.
pub fn scorer_accepts(group: u8, weight_draw: u16, rating_draw: u16) -> bool {
    group != 0 && rating_draw > weight_draw
}

/// `1B55:5284` (F172 item 2): the rating after the age penalty, from the base rating `b`, age `a` and the
/// player's rating byte `r`.
pub fn aged_rating(base: u8, age: u8, r: u8) -> u8 {
    let (a, r) = (i32::from(age), i32::from(r));
    if r <= a && a <= r + 3 {
        return base;
    }
    let t = if a > r + 3 {
        (a - (r + 3)).min(15)
    } else {
        ((r - a) >> 1).min(15)
    };
    ((u32::from(base) * (16 - t as u32)) >> 4) as u8
}

// --- the routines on the guest world --------------------------------------------------------------

const CLUB_RECORD: usize = 62;
const CLUB_STAFF: usize = 0x2C;

/// The guest world with the game's random stream: every routine draws through it, in the listing's order.
pub struct Squads<'a> {
    pub world: &'a mut GuestWorld,
    pub rng: &'a mut GameRng,
    /// The data-segment tables of the world's executable.
    pub tables: Tables,
}

impl<'a> Squads<'a> {
    /// The pass over a world; the world needs its `1-0.EXE` attached (`GuestWorld::with_exe`).
    pub fn new(world: &'a mut GuestWorld, rng: &'a mut GameRng) -> Result<Self, Unported> {
        let tables = Tables::read(world)?;
        Ok(Self { world, rng, tables })
    }

    fn draw(&mut self, n: u16, site: &'static str) -> u16 {
        self.rng.draw(self.world.image_mut(), n, site)
    }
    fn p8(&self, id: u16, k: usize) -> u8 {
        self.world.u8(Region::Players8, 8 * usize::from(id) + k)
    }
    fn set_p8(&mut self, id: u16, k: usize, v: u8) {
        self.world
            .set_u8(Region::Players8, 8 * usize::from(id) + k, v);
    }
    fn p15(&self, id: u16, k: usize) -> u8 {
        self.world.u8(Region::Players15, 15 * usize::from(id) + k)
    }
    fn set_p15(&mut self, id: u16, k: usize, v: u8) {
        self.world
            .set_u8(Region::Players15, 15 * usize::from(id) + k, v);
    }

    /// The staff byte `+2` of the player's club (`DS:DCC8[club word +0x2C]`, 4 bytes an entry).
    fn physio(&self, id: u16) -> u8 {
        let club = usize::from(self.p8(id, 0));
        let index = usize::from(self.world.u16(
            Region::Clubs62,
            CLUB_RECORD * club.wrapping_sub(1) + CLUB_STAFF,
        ));
        self.world.u8(Region::Dcc8, 4 * index + 2)
    }

    /// `1B55:0E7A`: the club is one of the human managers'.
    pub fn is_human(&self, club: u8) -> bool {
        club == self.world.u8(Region::HumanClubs, 0) || club == self.world.u8(Region::HumanClubs, 1)
    }

    /// `1998:11EC(pid, v)`.
    pub fn clamp_fitness(&self, id: u16, v: i32) -> u8 {
        clamp(
            &self.tables,
            v,
            self.p8(id, 1),
            self.p8(id, 2),
            self.physio(id),
        ) as u8
    }

    /// `1998:13F9(pid)`: the injured player's step; true when the counter reached 0.
    pub fn injury_step(&mut self, id: u16) -> bool {
        let r2 = self.draw(2, "1998:1429");
        let r8 = self.draw(8, "1998:1431");
        let physio = self.physio(id);
        let fitness = self.clamp_fitness(
            id,
            i32::from(self.p15(id, 7) as i8) + i32::from(r2) - i32::from(r8),
        );
        self.set_p15(id, 7, fitness);
        let rd = self.draw(u16::from(physio >> 5) + 1, "1998:147B");
        let counter = (self.p15(id, 0xE).wrapping_sub(rd as u8) as i8).max(0) as u8;
        self.set_p15(id, 0xE, counter);
        counter == 0
    }

    /// `1998:14A5(pid, flag)`: a player's weekly fitness step.
    pub fn player_step(&mut self, id: u16, flag: bool) {
        if self.p15(id, 8) as i8 > 0 {
            let v = if flag {
                let r2 = self.draw(2, "1998:14D0");
                let r8 = self.draw(8, "1998:14D8");
                i32::from(self.p15(id, 7) as i8) + i32::from(r8) - i32::from(r2)
            } else {
                let r3 = self.draw(3, "1998:14FE");
                let r2 = self.draw(2, "1998:1506");
                i32::from(self.p15(id, 7) as i8) + i32::from(r2) - i32::from(r3)
            };
            let mut fitness = self.clamp_fitness(id, v);
            if !flag && (fitness as i8) < 0x19 {
                fitness = fitness.wrapping_add(1);
            }
            self.set_p15(id, 7, fitness);
        }
        if self.p15(id, 8) as i8 > 0 || self.injury_step(id) {
            let v = self.p15(id, 7);
            self.set_p15(id, 8, v);
        }
    }

    /// `1998:186C(pid)`: one more appearance when the match gate is set.
    pub fn appearance(&mut self, id: u16, gate: u8) {
        if gate != 0 {
            let v = self.p15(id, 4).wrapping_add(1);
            self.set_p15(id, 4, v);
            let word = self
                .world
                .u16(Region::Players15, 15 * usize::from(id))
                .wrapping_add(1);
            self.world
                .set_u16(Region::Players15, 15 * usize::from(id), word);
        }
    }

    /// `1B55:5284(pid)`: the rating after the age penalty, written to `p8[4]`.
    pub fn age_penalty(&mut self, id: u16) {
        let v = aged_rating(self.p8(id, 3), self.p8(id, 1), self.p8(id, 2));
        self.set_p8(id, 4, v);
    }

    /// `1998:154E(pid, flag)`: a human manager's player. With the flag 0 and bit 2 of `p15[0xB]` clear, a slow
    /// decay of the rating; else the rating moves one step toward `5284`'s.
    pub fn rating_step(&mut self, id: u16, flag: bool) {
        if !flag && self.p15(id, 0xB) & bit(2) == 0 {
            if self.p15(id, 0xC) > 0 && self.p8(id, 4) > 0x51 && self.draw(4, "1998:15EB") == 1 {
                let v = self.p8(id, 4) - 1;
                self.set_p8(id, 4, v);
            }
            return;
        }
        let mut x = i32::from(self.p8(id, 4));
        self.age_penalty(id);
        let after = i32::from(self.p8(id, 4));
        if after > x {
            x += 1;
        } else if after < x {
            x -= 1;
        }
        self.set_p8(id, 4, x as u8);
    }

    /// `1998:12BE(pid)`.
    pub fn card_pass(&mut self, id: u16) {
        let b = cards(self.p15(id, 0xB));
        self.set_p15(id, 0xB, b);
    }

    /// `1998:1897(club, goals for, goals against)` with the match gate `DS:D6DD`: the pass of one club after a
    /// played result. `goals_for` 0xFF is an unplayed result.
    pub fn pass_club(&mut self, club: u8, goals_for: u16, goals_against: u16, gate: u8) {
        let record = CLUB_RECORD * (usize::from(club) - 1);
        let human = self.is_human(club);
        let slot = |s: &Self, k: usize| s.world.u16(Region::Clubs62, record + 2 * (k - 1));
        for k in 1..=20usize {
            let id = slot(self, k);
            if id == 0 {
                continue;
            }
            let played = k < 12 || self.p15(id, 0xB) & bit(3) != 0;
            if played {
                if goals_for != 0xFF {
                    self.appearance(id, gate);
                }
                self.player_step(id, true);
                if human {
                    if self.p8(id, 1) < 0x12 && self.p8(id, 3) < 0xFF {
                        let v = self.p8(id, 3) + 1;
                        self.set_p8(id, 3, v);
                    }
                    self.rating_step(id, true);
                }
                if k > 11 {
                    let b = self.p15(id, 0xB) & !bit(3);
                    self.set_p15(id, 0xB, b);
                    let a = self.draw(2, "1998:1999");
                    let b = self.draw(2, "1998:19A1");
                    let form = i32::from(self.p15(id, 6) as i8) + i32::from(b) - i32::from(a);
                    self.set_p15(id, 6, form_clamp(form));
                }
            } else {
                let a = self.draw(4, "1998:19C5");
                let b = self.draw(2, "1998:19CD");
                let form = i32::from(self.p15(id, 6) as i8) + i32::from(b) - i32::from(a);
                self.set_p15(id, 6, form_clamp(form));
                self.player_step(id, false);
                if human && self.p8(id, 1) > 0x13 {
                    self.rating_step(id, false);
                }
            }
            self.card_pass(id);
            if k > 11 && !human {
                let group = self.p8(id, 7);
                self.set_p8(id, 6, group);
            }
        }
        if gate == 0 || goals_for == 0xFF {
            return;
        }
        let first = slot(self, 1);
        if self.p8(first, 7) == 0 {
            // the conceding side: the first-listed goalkeeper
            let words = self
                .world
                .u16(Region::Players15, 15 * usize::from(first) + 2);
            self.world.set_u16(
                Region::Players15,
                15 * usize::from(first) + 2,
                words.wrapping_add(goals_against),
            );
            let count = self.p15(first, 5).wrapping_add(goals_against as u8);
            self.set_p15(first, 5, count);
            let d = self.draw(goals_against, "1998:1AD7");
            let form = i32::from(self.p15(first, 6) as i8) + i32::from(d);
            self.set_p15(first, 6, form_clamp(form));
        }
        let mut remaining = goals_for as i16;
        while remaining > 0 {
            let pick = self.draw(10, "1998:1AFF") as usize + 1;
            let id = slot(self, pick);
            if self.p8(id, 7) == 0 {
                continue;
            }
            let position = usize::from(self.p8(id, 6));
            let weight = self.tables.goal_weight.get(position).copied().unwrap_or(0);
            let first_draw = self.draw(weight, "1998:1B3A");
            let second = self.draw(u16::from(self.p8(id, 4)), "1998:1B4A");
            if !scorer_accepts(self.p8(id, 7), first_draw, second) {
                continue;
            }
            let count = self.p15(id, 5).wrapping_add(1);
            self.set_p15(id, 5, count);
            let word = self
                .world
                .u16(Region::Players15, 15 * usize::from(id) + 2)
                .wrapping_add(1);
            self.world
                .set_u16(Region::Players15, 15 * usize::from(id) + 2, word);
            let add = i32::from(self.tables.goal_form.get(position).copied().unwrap_or(0));
            let form = i32::from(self.p15(id, 6) as i8) + add;
            self.set_p15(id, 6, form_clamp(form));
            remaining -= 1;
        }
    }

    /// `1998:16B1(m)` (F359 item 3), manager `m` = 1, 2: nothing without a club. For each non-empty slot 1 ..= 20 of the manager's second squad (`[DS:D7D2] + 0x28 m + 0x2E + 2 k`):
    /// the form `p15[6]` (less 1 when `p15[8]` is 0, else `random(2)` less `random(DS:0D74[young])`, the latter drawn first; `0DAE`), the fitness step `14A5` (its flag: the match day for the young, a rest day for the others), and on a match day `154E(young)` and `12BE`.
    pub fn manager_pass(&mut self, m: usize) -> Result<(), Unported> {
        let club = usize::from(self.world.u8(Region::HumanClubs, m - 1));
        if club == 0 {
            return Ok(());
        }
        let week = usize::from(self.world.u8(Region::State, 0));
        let at = (174 * club + 3 * week).wrapping_sub(176);
        let match_day = self
            .world
            .region(Region::Clubs174)
            .get(at)
            .copied()
            .unwrap_or(0)
            != 0;
        for k in 1..=20usize {
            let id = self.world.u16(Region::State, 0x28 * m + 0x2E + 2 * k);
            if id == 0 {
                continue;
            }
            let young = self.p8(id, 1) < 0x12;
            let form = self.p15(id, 6);
            let next = if self.p15(id, 8) == 0 {
                i32::from(form as i8) - 1
            } else {
                let weight = self
                    .world
                    .ds(0x0D74 + usize::from(young), 1)
                    .ok_or(Unported("DS:0D74 (no 1-0.EXE attached)"))?[0];
                let against = self.draw(u16::from(weight), "1998:17A9");
                let for_it = self.draw(2, "1998:17B1");
                i32::from(form as i8) + i32::from(for_it) - i32::from(against)
            };
            // `0DAE` clamps the signed low byte to 1 ..= 32
            self.set_p15(id, 6, form_clamp(i32::from(next as u8 as i8)));
            self.player_step(id, young == match_day);
            if match_day {
                self.rating_step(id, young);
                self.card_pass(id);
            }
        }
        Ok(())
    }

    /// `1998:15FA` (week.md step 6, second half): for every club 1 ..= 176 without a fixture this week (the
    /// opponent byte of its calendar entry is 0), every non-empty slot whose `p15[8]` is 0 takes the injury
    /// step and, if it recovers, `p15[8] := p15[7]`.
    pub fn no_fixture_pass(&mut self) {
        let week = usize::from(self.world.u8(Region::State, 0));
        for club in 1..=176usize {
            let at = 174 * (club - 1) + 3 * week.wrapping_sub(1) + 1;
            if self
                .world
                .region(Region::Clubs174)
                .get(at)
                .copied()
                .unwrap_or(0)
                != 0
            {
                continue;
            }
            for k in 1..=20usize {
                let id = self
                    .world
                    .u16(Region::Clubs62, CLUB_RECORD * (club - 1) + 2 * (k - 1));
                if id == 0 || self.p15(id, 8) != 0 {
                    continue;
                }
                if self.injury_step(id) {
                    let v = self.p15(id, 7);
                    self.set_p15(id, 8, v);
                }
            }
        }
    }
}

/// Step 6 (`01EF:4D08`, 4E14-4E2C): `1998:16B1` for the managers 1 and 2 (F359), then `1998:15FA`.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let mut squads = Squads::new(world, rng)?;
    for m in 1..=2 {
        squads.manager_pass(m)?;
    }
    squads.no_fixture_pass();
    Ok(())
}

/// [designed: T237] The differential reads the data-segment bytes from the player's own `1-0.EXE` in
/// `.cache` (`ONENIL_EXE` overrides), else the research checkout's listing of the data segment
/// (`Exe::for_differential`: differentials and tests only); without either it answers nothing.
fn diff_exe() -> Option<&'static onenil_campaign::exe::Exe> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<onenil_campaign::exe::Exe>> = OnceLock::new();
    EXE.get_or_init(onenil_campaign::exe::Exe::for_differential)
        .as_ref()
}

/// `16B1`'s differential (the spec is `tools/diff/T174_16b1.py`): `manager m seed week club opponent staff`, the manager's 20 squad words, then 20 players x (8 + 15 bytes); the answer is the 20 players' rows and the seed.
fn diff_manager(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let n: Vec<u32> = input
        .split_whitespace()
        .skip(1)
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 6 + 20 + 20 * 23 {
        return None;
    }
    let (m, seed, week, club) = (n[0] as usize, n[1] as u16, n[2] as u8, n[3] as u8);
    let (opponent, staff) = (n[4] as u8, n[5] as u8);
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::for_differential()?);
    let mut machine = Machine::load(exe, League::new(data).ok()?, save).ok()?;
    machine.set_u16(0xA51C, seed);
    let world = &mut machine.world;
    world.set_u8(Region::State, 0, week);
    world.set_u8(Region::HumanClubs, m - 1, club);
    if club != 0 {
        let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + 1;
        world.set_u8(Region::Clubs174, at, opponent);
    }
    // every player's club is 3: its record names the staff entry 5
    world.set_u16(Region::Clubs62, CLUB_RECORD * 2 + CLUB_STAFF, 5);
    world.set_u8(Region::Dcc8, 4 * 5 + 2, staff);
    for k in 0..20usize {
        world.set_u16(Region::State, 0x28 * m + 0x30 + 2 * k, n[6 + k] as u16);
        let rec = &n[26 + 23 * k..26 + 23 * (k + 1)];
        for i in 0..8 {
            world.set_u8(Region::Players8, 8 * (k + 1) + i, rec[i] as u8);
        }
        for i in 0..15 {
            world.set_u8(Region::Players15, 15 * (k + 1) + i, rec[8 + i] as u8);
        }
    }
    let mut rng = crate::guest_rng();
    Squads::new(world, &mut rng).ok()?.manager_pass(m).ok()?;
    let mut out = Vec::new();
    for k in 1..=20usize {
        out.extend((0..8).map(|i| machine.world.u8(Region::Players8, 8 * k + i)));
        out.extend((0..15).map(|i| machine.world.u8(Region::Players15, 15 * k + i)));
    }
    out.extend_from_slice(&machine.world.u16(Region::Seed, 0).to_le_bytes());
    Some(out.iter().map(|b| format!("{b:02x}")).collect())
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T175.py`): one payload
/// line, one answer line, on the arithmetic of F194 and F195 (the shape of archaeology's `runs/T197` and
/// `runs/T198`): `clamp age rating physio v`, `rest age rating physio v r3 r2`, `play age rating physio v r2 r8`,
/// `injury v injury age rating physio r2 r8 rd`, `cards b`, `form v`, `reserve position group slot human`,
/// `scorer group weight_draw rating_draw`.
pub fn diff(input: &str) -> Option<String> {
    if input.starts_with("manager ") {
        return diff_manager(input);
    }
    let t = &Tables::from_exe(diff_exe()?)?;
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let n: Vec<i32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<i32>>>()?;
    let a = |i: usize| n.get(i).copied();
    let out: Vec<i32> = match (op, n.len()) {
        ("clamp", 4) => vec![clamp(t, a(3)?, a(0)? as u8, a(1)? as u8, a(2)? as u8)],
        ("rest", 6) => vec![rest_value(
            t,
            a(3)? as i8,
            a(0)? as u8,
            a(1)? as u8,
            a(2)? as u8,
            a(4)? as u16,
            a(5)? as u16,
        )],
        ("play", 6) => vec![play_value(
            t,
            a(3)? as i8,
            a(0)? as u8,
            a(1)? as u8,
            a(2)? as u8,
            a(4)? as u16,
            a(5)? as u16,
        )],
        ("injury", 8) => {
            let (v, c, r) = injury_value(
                t,
                a(0)? as i8,
                a(1)? as u8,
                a(2)? as u8,
                a(3)? as u8,
                a(4)? as u8,
                a(5)? as u16,
                a(6)? as u16,
                a(7)? as u16,
            );
            vec![v, i32::from(c), i32::from(r)]
        }
        ("cards", 1) => vec![i32::from(cards(a(0)? as u8))],
        ("form", 1) => vec![i32::from(form_clamp(a(0)?))],
        ("reserve", 4) => vec![i32::from(reserve_position(
            a(0)? as u8,
            a(1)? as u8,
            a(2)? as usize,
            a(3)? != 0,
        ))],
        ("scorer", 3) => vec![i32::from(scorer_accepts(
            a(0)? as u8,
            a(1)? as u16,
            a(2)? as u16,
        ))],
        _ => return None,
    };
    Some(out.iter().map(i32::to_string).collect::<Vec<_>>().join(" "))
}
