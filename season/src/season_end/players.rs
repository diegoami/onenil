//! [designed: T194, 2026-12-19] The season end's players: the ageing pass `06E8:32E3` (F171) with its helpers `1B55:54A6`, `5284` (F172),
//! the computer clubs' replacement `1B55:6170` (F188, with `5B7E`, `5E5C`, `535B`, `5C2F`, `6557`, `6507`, `53FB`, `4E0C`) and the
//! human clubs' retirement `67BD` with the stray decrement of F176. Every routine is read from the listing (`seg_06E8_05.asm`
//! 3123-3377, `seg_1B55_08/09/10.asm`); the draws are made through the game's stream, in the listing's order, and named by their return address.
//!
//! The state it works on is the guest image's own: the players' two records (`Players8`, `Players15`), the clubs' squad words (`Clubs62`),
//! the club order (`TableOrder`), the human clubs (`HumanClubs`), the game state (`State`: the manager byte +4 and the second lists at
//! `0x30 + 0x28 m`), the players' initials (`Initials`) and the staff table (`Dcc8`, the stray decrement).
//!
//! What is not here: the notice screens `06E8:2FB1` (a text and a key, no state: F171 item 4-6), and the human contract decision
//! `06E8:30CB` (F171 item 4, F387 item 1): the headless week presses N (owner O13), which releases the player.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T194";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:32E3";
const CLUB_RECORD: usize = 62;
const CLUBS: usize = 176;
/// [designed: T237, CLAUDE.md rule 17] The data-segment tables of this part, read from the player's own
/// `1-0.EXE` (`GuestWorld::ds`); none is copied here. `DS:1312` the base of a new player's age by `kp`
/// (1 for a goalkeeper) [confirmed: F188 item 4]; `DS:12CE` the base of a new player's rating byte
/// [confirmed: F187 item 2.5]; `DS:1313` the five contract terms [confirmed: F187 item 2.9]; `DS:12E3` the
/// 21 name classes (`DS:12E2[0]` = 21) [confirmed: F188 item 2].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    age_base: [u8; 2],
    rating_base: [u8; 2],
    terms: [u8; 5],
    name_class: [u8; 21],
}

impl Tables {
    fn read_with<'a>(ds: impl Fn(usize, usize) -> Option<&'a [u8]>) -> Option<Self> {
        Some(Self {
            age_base: ds(0x1312, 2)?.try_into().ok()?,
            rating_base: ds(0x12CE, 2)?.try_into().ok()?,
            terms: ds(0x1313, 5)?.try_into().ok()?,
            name_class: ds(0x12E3, 21)?.try_into().ok()?,
        })
    }

    /// The tables of the world's attached executable.
    pub fn read(world: &GuestWorld) -> Result<Self, Unported> {
        Self::read_with(|o, n| world.ds(o, n)).ok_or(Unported(
            "DS:1312 tables of 06E8:3123 (no 1-0.EXE attached, or a short one)",
        ))
    }

    /// The tables of an executable (a synthetic one in the tests).
    pub fn from_exe(exe: &onenil_campaign::exe::Exe) -> Option<Self> {
        Self::read_with(|o, n| exe.ds(o, n))
    }
}

/// The staff entry the stray decrement lands on (F176 item 3): entry 315, byte +0.
const STRAY: usize = 4 * 315;

/// `1B55:5284` (F172 item 2): the rating `p8[4]` after the age penalty, from the base `b`, the age `a` and the rating byte `r`.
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

/// A list of twenty squad words: a club's own (`Clubs62`) or a human manager's second list (`State` +0x30 + 0x28 m).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Club(u8),
    State(usize),
}

/// The season end's players on the guest world, with the game's random stream.
pub struct Players<'a> {
    pub world: &'a mut GuestWorld,
    pub rng: &'a mut GameRng,
    /// The data-segment tables of the world's executable.
    pub tables: Tables,
}

impl<'a> Players<'a> {
    /// The season end's players over a world; it needs its `1-0.EXE` attached (`GuestWorld::with_exe`).
    pub fn new(world: &'a mut GuestWorld, rng: &'a mut GameRng) -> Result<Self, Unported> {
        let tables = Tables::read(world)?;
        Ok(Self { world, rng, tables })
    }

    pub(crate) fn draw(&mut self, n: u16, site: &'static str) -> u16 {
        self.rng.draw(self.world.image_mut(), n, site)
    }
    pub(crate) fn p8(&self, id: u16, k: usize) -> u8 {
        self.world.u8(Region::Players8, 8 * usize::from(id) + k)
    }
    pub(crate) fn set_p8(&mut self, id: u16, k: usize, v: u8) {
        self.world
            .set_u8(Region::Players8, 8 * usize::from(id) + k, v);
    }
    pub(crate) fn p15(&self, id: u16, k: usize) -> u8 {
        self.world.u8(Region::Players15, 15 * usize::from(id) + k)
    }
    pub(crate) fn set_p15(&mut self, id: u16, k: usize, v: u8) {
        self.world
            .set_u8(Region::Players15, 15 * usize::from(id) + k, v);
    }
    fn club_byte(&self, club: u8, k: usize) -> u8 {
        self.world.u8(
            Region::Clubs62,
            CLUB_RECORD * usize::from(club).wrapping_sub(1) + k,
        )
    }

    fn word_at(&self, list: List, slot: usize) -> (Region, usize) {
        match list {
            List::Club(c) => (
                Region::Clubs62,
                CLUB_RECORD * (usize::from(c) - 1) + 2 * (slot - 1),
            ),
            List::State(off) => (Region::State, off + 2 * (slot - 1)),
        }
    }
    fn word(&self, list: List, slot: usize) -> u16 {
        let (r, at) = self.word_at(list, slot);
        self.world.u16(r, at)
    }
    fn set_word(&mut self, list: List, slot: usize, v: u16) {
        let (r, at) = self.word_at(list, slot);
        self.world.set_u16(r, at, v);
    }

    /// `1B55:0E7A`: the club is a human manager's.
    pub fn is_human(&self, club: u8) -> bool {
        club == self.world.u8(Region::HumanClubs, 0) || club == self.world.u8(Region::HumanClubs, 1)
    }

    /// `1B55:54A6` (F172 item 1): the fitness redrawn, `random(25)` past `r + 4`, else `random(32)`.
    pub fn fitness_reset(&mut self, id: u16) {
        let (age, r) = (i32::from(self.p8(id, 1)), i32::from(self.p8(id, 2)));
        let v = if age > r + 4 {
            self.draw(25, "1B55:54EB")
        } else {
            self.draw(32, "1B55:54FB")
        } as u8;
        self.set_p15(id, 7, v);
        self.set_p15(id, 8, v);
        self.set_p15(id, 0xE, 0);
    }

    /// `1B55:5284(id)`: `p8[4]` from `p8[3]`, the age and `p8[2]`.
    pub(crate) fn age_penalty(&mut self, id: u16) {
        let v = aged_rating(self.p8(id, 3), self.p8(id, 1), self.p8(id, 2));
        self.set_p8(id, 4, v);
    }

    /// `1B55:678A(id)`: both records zeroed.
    pub fn clear_player(&mut self, id: u16) {
        for k in 0..8 {
            self.set_p8(id, k, 0);
        }
        for k in 0..15 {
            self.set_p15(id, k, 0);
        }
    }

    /// `1B55:67BD(slot, list)`: the player's records zeroed, then the list word.
    pub(crate) fn release(&mut self, list: List, slot: usize) {
        let id = self.word(list, slot);
        self.clear_player(id);
        self.set_word(list, slot, 0);
    }

    /// `1B55:4E0C(id)` (F210): a byte from the age and `p8[5]`.
    fn hardness(&self, id: u16) -> u8 {
        let (age, d5) = (i32::from(self.p8(id, 1)), i32::from(self.p8(id, 5)));
        if age < 0x12 {
            (d5 - 1 - 3 * (0x12 - age)).max(0) as u8
        } else {
            (d5 as u8).wrapping_sub(self.p8(id, 3) & 1)
        }
    }

    /// `1B55:53FB(id)` (F178): the bits of `p15[0xA]` from the position byte `p8[6]`; no draw.
    pub(crate) fn role_bits(&mut self, id: u16) {
        let mut b = self.p15(id, 0xA);
        if self.hardness(id) < 4 {
            b = (b | 0x80) & !0x08; // 53C6: bit 8 set, bit 4 cleared
        }
        match self.p8(id, 6) {
            0 | 1 | 3 | 4 => b |= 0x10 | 0x01,
            2 => b |= 0x10 | 0x20 | 0x02,
            _ => {}
        }
        self.set_p15(id, 0xA, b);
    }

    /// `1B55:6557(id)` with `6507`: the contract term from the age against the rating byte (F187 item 2.9).
    pub(crate) fn contract(&mut self, id: u16) {
        let (age, r) = (i32::from(self.p8(id, 1)), i32::from(self.p8(id, 2)));
        let t = if age > r + 2 {
            self.tables.terms[1]
        } else if age < 0x16 {
            self.tables.terms[self.draw(2, "1B55:65C4") as usize + 2]
        } else if age < 0x19 {
            self.tables.terms[self.draw(3, "1B55:65FF") as usize + 1]
        } else if age <= r || age == r + 1 {
            self.tables.terms[self.draw(2, "1B55:664E") as usize + 1]
        } else {
            self.tables.terms[self.draw(4, "1B55:667D") as usize]
        };
        let rating = self.p8(id, 4);
        self.set_p15(id, 0xD, 0);
        self.set_p15(id, 0xC, t);
        self.set_p15(id, 9, rating);
        let bits = self.p15(id, 0xB);
        self.set_p15(
            id,
            0xB,
            if rating > 0xB4 {
                bits | 0x01
            } else {
                bits & !0x01
            },
        );
    }

    /// `1B55:535B(id)` (F187 item 5): the age `p8[2]` from which he declines, never more than 6 below his age.
    pub(crate) fn potential(&mut self, id: u16) {
        let age = self.p8(id, 1);
        let kp = usize::from(self.p8(id, 7) == 0);
        let ra = self.draw(3, "1B55:5378") as u8;
        let rb = self.draw(3, "1B55:5380") as u8;
        let mut r = self.tables.rating_base[kp]
            .wrapping_add(rb)
            .wrapping_sub(ra);
        while i32::from(r) + 6 < i32::from(age) {
            r = r.wrapping_add(1);
        }
        self.set_p8(id, 2, r);
    }

    /// `1B55:5C2F(id)`: the fitness bytes of a new player.
    pub(crate) fn fitness(&mut self, id: u16) {
        let v = self.draw(32, "1B55:5C4A") as u8;
        self.set_p15(id, 6, v);
        let v = (self.draw(16, "1B55:5C58") + 8) as u8;
        self.set_p15(id, 7, v);
        self.set_p15(id, 8, v);
    }

    /// `1B55:5E5C`: a name class drawn.
    pub(crate) fn name_class(&mut self, site: &'static str) -> u8 {
        self.tables.name_class[self.draw(21, site) as usize - 1]
    }

    /// `1B55:5B7E(club)` (F188 item 1): the first free id of the club's three id blocks, else a random one.
    fn free_id(&mut self, club: u8) -> Result<u16, Unported> {
        for j in 0x3B..=0x3D {
            let block = u16::from(self.club_byte(club, j));
            if block == 0 {
                return Err(Unported("1B55:5B7E"));
            }
            let base = (block - 1) * 20;
            for k in 1..=20u16 {
                if self.p8(base + k, 0) == 0 {
                    return Ok(base + k);
                }
            }
        }
        let mut i = self.draw(0xDC0, "1B55:5BFB") - 1;
        while self.p8(i, 0) != 0 {
            i += 1;
            if i > 0xDC0 {
                i = 1;
            }
        }
        Ok(i)
    }

    /// `1B55:6170(club, slot, position)` (F188): a new player in the club's slot; returns his id.
    pub fn refill(&mut self, club: u8, slot: usize, position: u8) -> Result<u16, Unported> {
        let id = self.free_id(club)?;
        let class = self.name_class("1B55:5E6B");
        self.world.set_u8(Region::Initials, usize::from(id), class);
        self.clear_player(id);
        self.set_word(List::Club(club), slot, id);
        self.set_p8(id, 0, club);
        self.set_p8(id, 7, position);
        self.set_p8(id, 6, position);
        let v = self.draw(16, "1B55:6203") as u8;
        self.set_p8(id, 5, v);
        let a = self.draw(3, "1B55:6211") as u8;
        let b = self.draw(2, "1B55:6219") as u8;
        let kp = usize::from(self.p8(id, 7) == 0);
        let age = self.tables.age_base[kp].wrapping_add(b).wrapping_sub(a);
        self.set_p8(id, 1, age);
        self.potential(id);
        let rank = self.club_byte(club, 0x33);
        self.set_p8(id, 3, 0xB0u8.wrapping_sub(rank).wrapping_add(0x50));
        self.age_penalty(id);
        self.fitness(id);
        self.contract(id);
        self.role_bits(id);
        Ok(id)
    }

    /// The club's squad count (byte `+0x32`) falls by one (30F0-30FA).
    /// [confirmed: F171 item 4, F648] the contract screen after a yes at `30CB`; given up, the byte `+0xD` becomes 2.
    fn offer_contract(&mut self, id: u16) -> Result<(), Unported> {
        use crate::week::{finance::WageTables, human_contracts};
        let tables = WageTables::from_world(self.world)
            .ok_or(Unported("DS:9828 (the wage table: no 1-0.EXE attached)"))?;
        let m = if self.p8(id, 0) == self.world.u8(Region::HumanClubs, 0) {
            1
        } else {
            2
        };
        let signed = human_contracts::renegotiate(
            self.world,
            self.rng,
            &tables,
            m,
            usize::from(id),
            0,
            &mut human_contracts::accept_default,
        )?;
        if !signed {
            self.set_p15(id, 0xD, 2);
        }
        Ok(())
    }

    fn drop_count(&mut self, club: u8) {
        let at = CLUB_RECORD * usize::from(club.wrapping_sub(1)) + 0x32;
        self.world.add_u8(Region::Clubs62, at, 0xFF);
    }

    /// `06E8:3123(list, caller's frame)`: the ageing of one list of twenty squad words; `human` is the caller's flag.
    pub fn pass(&mut self, list: List, human: bool) -> Result<(), Unported> {
        for slot in 1..=20usize {
            let id = self.word(list, slot);
            if id == 0 {
                continue;
            }
            self.set_p15(id, 4, 0);
            self.set_p15(id, 5, 0);
            let age = self.p8(id, 1).wrapping_add(1);
            self.set_p8(id, 1, age);
            self.fitness_reset(id);
            let v = self.draw(32, "06E8:31AB") as u8;
            self.set_p15(id, 6, v);
            let r = self.p8(id, 2);
            if i32::from(age) < i32::from(r) + 6 {
                if !human {
                    self.age_penalty(id);
                    let v = self.p8(id, 4);
                    self.set_p15(id, 9, v);
                } else if i32::from(age) != i32::from(r) + 5 && age > 17 && self.p15(id, 0xD) == 1 {
                    // [confirmed: F171 item 4, F387 item 1] `30CB` asks "offer him a contract (Y/N)"; the headless week
                    // presses N, the oracle's key: `67BD` releases him and the club's count falls by one. A yes opens the
                    // contract screen (F648)
                    let question = crate::ask::Question::KeepYouth { player: id };
                    if crate::ask::yes_or_no(question, true, self.world) {
                        self.offer_contract(id)?;
                    } else {
                        let club = self.p8(id, 0);
                        self.release(list, slot);
                        self.drop_count(club);
                    }
                } else if i32::from(age) == i32::from(r) + 5 {
                    // [confirmed: F171 item 4, F648] a human club's stayer at `a = r + 5` only sees the notice
                    let question = crate::ask::Question::Retiring { player: id };
                    crate::ask::notice(question, self.world);
                }
            } else if !human {
                let (club, position) = (self.p8(id, 0), self.p8(id, 6));
                // the replacement takes the slot, then the old id's records are zeroed (3295, 329D)
                self.refill(club, slot, position)?;
                self.clear_player(id);
            } else {
                crate::ask::notice(crate::ask::Question::Retired { player: id }, self.world);
                self.release(list, slot);
                // 32C1-32D2: the club byte is read again from the zeroed record: 0, so the decrement lands 12 bytes before the
                // club block, which wraps to byte +0 of staff entry 315 (F176)
                self.world.add_u8(Region::Dcc8, STRAY, 0xFF);
            }
        }
        Ok(())
    }

    /// `06E8:32E3`: every club in table order, a human club's second list after its squad.
    pub fn age_all(&mut self) -> Result<(), Unported> {
        for i in 0..CLUBS {
            let club = self.world.u8(Region::TableOrder, i);
            if club == 0 || usize::from(club) > CLUBS {
                continue;
            }
            let human = self.is_human(club);
            let m = if human {
                let m = if club == self.world.u8(Region::HumanClubs, 0) {
                    1
                } else {
                    2
                };
                self.world.set_u8(Region::State, 4, m as u8);
                m
            } else {
                0
            };
            self.pass(List::Club(club), human)?;
            if human {
                self.pass(List::State(0x30 + 0x28 * m), human)?;
            }
        }
        Ok(())
    }
}

/// The season end's ageing (`06E8:32E3`, called by the new season's state head `01EF:2CD1`, week.md step 10).
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Players::new(world, rng)?.age_all()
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

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T194.py`).
/// `pass seed human club rank1 b11 b12 b13 ... rank4 b41 b42 b43` then the club's 20 squad words, then the ids 1 ..= 80 as 8 + 15
/// bytes: the answer is `1B55`'s `06E8:3123` run on the club's list (`human` the caller's flag): the 20 words, the stray byte,
/// the seed and a hash of the two player records, the initials and the club records. A human list that reaches the contract
/// decision answers `unported`.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "pass" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 3 + 16 + 20 + 80 * 23 {
        return None;
    }
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).ok()?).ok()?;
    let (seed, human, club) = (n[0] as u16, n[1] != 0, n[2] as u8);
    if !(1..=4).contains(&club) {
        return None;
    }
    w.set_u16(Region::Seed, 0, seed);
    for c in 0..4usize {
        let at = CLUB_RECORD * c;
        w.set_u8(Region::Clubs62, at + 0x33, n[3 + 4 * c] as u8);
        for j in 0..3 {
            w.set_u8(Region::Clubs62, at + 0x3B + j, n[4 + 4 * c + j] as u8);
        }
    }
    let at = CLUB_RECORD * (usize::from(club) - 1);
    for k in 0..20 {
        w.set_u16(Region::Clubs62, at + 2 * k, n[19 + k] as u16);
    }
    for id in 1..=80usize {
        let base = 39 + 23 * (id - 1);
        for k in 0..8 {
            w.set_u8(Region::Players8, 8 * id + k, n[base + k] as u8);
        }
        for k in 0..15 {
            w.set_u8(Region::Players15, 15 * id + k, n[base + 8 + k] as u8);
        }
    }
    let mut rng = crate::guest_rng();
    let mut players = Players {
        world: &mut w,
        rng: &mut rng,
        tables: Tables::from_exe(diff_exe()?)?,
    };
    players.pass(List::Club(club), human).ok()?;
    let mut out: Vec<String> = (1..=20)
        .map(|k| w.u16(Region::Clubs62, at + 2 * (k - 1)).to_string())
        .collect();
    out.push(w.u8(Region::Dcc8, STRAY).to_string());
    out.push(w.u16(Region::Seed, 0).to_string());
    let mut all = w.region(Region::Players8)[..3_921 * 8].to_vec();
    all.extend_from_slice(&w.region(Region::Players15)[..3_921 * 15]);
    all.extend_from_slice(&w.region(Region::Initials)[..3_921]);
    all.extend_from_slice(&w.region(Region::Clubs62)[..176 * CLUB_RECORD]);
    out.push(fnv(&all).to_string());
    Some(out.join(" "))
}
