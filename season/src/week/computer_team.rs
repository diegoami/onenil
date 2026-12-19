//! [confirmed: archaeology F200, `runs/T203/check.py`] The computer clubs' eleven: `0AB9:9CAC` with
//! `99C4`, `9A67`, `9B42`, `9882` and `1B55:500B`, `4B4A`, `4E81`, `4F05`, `4F89`.
//! [confirmed: archaeology F170] the squad sort `1B55:7777` (the human club's stable sort and the
//! computer clubs' Wirth quicksort), and [confirmed: F178] the formation's roles of `1998:0C7A`.
//!
//! The rule is written on a plain `Squad` (the club's twenty words, its count and the 8- and 15-byte
//! records of its players) so that archaeology's model can be compared with it state by state; the
//! guest-world functions at the end load a club into a `Squad` and store it back.
//!
//! [designed] The tables below are the decoded constants of the data segment that F200 and F178 cite
//! (`DS:0D9A`, `1287`, `129E`, `12BA`, `0BF6`, `0DA6`, `93F7` for `A` = 0 ..= 26, `9404`; the formation index `A` of ENGL-95 runs to 26; archaeology
//! `static/1-0-exe/data`, checked there by `runs/T203/check.py`): numbers of the game's rules, no
//! file of it. A group or position above 13 reads past a table in the original; here it counts as
//! no hand, no group and no weight.
//!
//! [designed] Not ported, by the finding's own limits: `1B55:4E0C` (the byte `53FB` asks first, read
//! by no finding), so `prepare_computer_club` refuses a club with a player in it (`Unported`) before it
//! changes anything. `0AB9:9EF3` and `A23C` (the selection's callers) are not read either.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};
use std::collections::BTreeMap;

/// The task that ports this file.
pub const OWNER: &str = "T172";
/// The routine that stops the composition of the match preparation (`0C7A` step 2: `53FB` asks `4E0C`).
pub const ROUTINE: &str = "1B55:4E0C";

/// The groups of a player's byte +7 (0 the goalkeeper) and the positions of byte +6.
pub const GROUPS: usize = 14;
/// [confirmed: F200 item 3] `DS:0D9A`: the sided positions; the 1-based place is the style index.
const STYLE: [u8; 6] = [3, 7, 10, 4, 8, 11];
/// [confirmed: F200 item 4] `DS:1287`, the goalkeeper's divisor.
const GOALKEEPER_DIVISOR: i32 = 16;
/// [confirmed: F200 item 2] `DS:12BA`: the hand row by `id mod 3`.
const HAND_ROW: [usize; 3] = [0, 1, 0];

const HAND_ROWS: [[u8; 14]; 2] = [
    [1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 0, 1, 1, 1],
    [0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0],
];
const REPLACEMENT_GROUPS: [[u8; 8]; 14] = [
    [1, 0, 0, 0, 0, 0, 0, 0],
    [2, 5, 1, 0, 0, 0, 0, 0],
    [1, 2, 0, 0, 0, 0, 0, 0],
    [2, 1, 3, 0, 0, 0, 0, 0],
    [2, 1, 4, 0, 0, 0, 0, 0],
    [7, 1, 3, 4, 7, 8, 6, 5],
    [4, 7, 8, 5, 6, 0, 0, 0],
    [5, 1, 3, 5, 6, 7, 0, 0],
    [5, 1, 4, 5, 6, 8, 0, 0],
    [4, 13, 10, 11, 9, 0, 0, 0],
    [5, 3, 7, 9, 13, 10, 0, 0],
    [5, 4, 8, 9, 13, 11, 0, 0],
    [1, 12, 0, 0, 0, 0, 0, 0],
    [5, 12, 10, 11, 9, 13, 0, 0],
];
const WEIGHTS: [[u8; 14]; 14] = [
    [14, 11, 13, 12, 12, 9, 8, 7, 6, 5, 4, 4, 3, 2],
    [2, 14, 13, 11, 11, 12, 10, 9, 9, 6, 5, 4, 3, 3],
    [2, 13, 14, 11, 11, 12, 10, 9, 9, 6, 5, 4, 3, 3],
    [2, 13, 12, 14, 7, 11, 10, 9, 4, 6, 8, 3, 3, 3],
    [2, 13, 12, 7, 14, 11, 10, 4, 9, 6, 3, 8, 3, 3],
    [2, 9, 8, 10, 10, 14, 13, 12, 12, 7, 4, 4, 3, 3],
    [2, 9, 8, 10, 10, 13, 14, 12, 12, 7, 4, 4, 3, 3],
    [2, 9, 10, 11, 6, 12, 13, 14, 7, 8, 10, 2, 4, 3],
    [2, 9, 10, 6, 11, 12, 13, 7, 14, 8, 2, 10, 4, 3],
    [2, 7, 3, 4, 4, 8, 9, 10, 10, 14, 13, 13, 12, 11],
    [2, 7, 3, 10, 3, 4, 5, 11, 3, 12, 14, 6, 3, 13],
    [2, 8, 3, 3, 10, 5, 6, 3, 11, 12, 7, 14, 4, 13],
    [2, 8, 11, 6, 6, 3, 4, 5, 5, 13, 3, 3, 14, 13],
    [2, 4, 3, 5, 5, 6, 7, 8, 8, 13, 12, 12, 11, 14],
];
const FORMATION_BYTE: [u8; 27] = [
    144, 163, 220, 247, 136, 210, 173, 71, 75, 54, 204, 225, 83, 75, 141, 215, 92, 133, 150, 201,
    212, 236, 133, 199, 206, 169, 234,
];
const ROLES: [[u8; 14]; 27] = [
    [
        75, 141, 215, 92, 133, 150, 201, 212, 236, 133, 199, 206, 169, 234,
    ],
    [13, 0, 1, 2, 2, 5, 6, 7, 8, 9, 13, 13, 5, 6],
    [13, 0, 1, 2, 2, 6, 6, 10, 11, 9, 12, 13, 2, 6],
    [13, 0, 1, 2, 2, 5, 6, 7, 8, 12, 13, 13, 5, 6],
    [13, 0, 1, 2, 2, 6, 7, 8, 9, 12, 13, 13, 5, 9],
    [13, 0, 1, 2, 2, 6, 8, 9, 10, 12, 12, 13, 2, 13],
    [13, 0, 1, 2, 2, 5, 6, 10, 11, 12, 12, 13, 6, 13],
    [13, 0, 2, 2, 3, 4, 5, 7, 8, 9, 13, 13, 6, 13],
    [13, 0, 2, 2, 3, 4, 5, 6, 10, 11, 12, 13, 2, 12],
    [13, 0, 1, 2, 3, 4, 6, 9, 10, 11, 12, 13, 5, 9],
    [13, 0, 1, 2, 3, 4, 5, 7, 8, 9, 13, 13, 6, 12],
    [13, 0, 1, 2, 3, 4, 6, 7, 9, 11, 12, 13, 8, 10],
    [13, 0, 2, 2, 3, 4, 5, 8, 9, 12, 13, 13, 6, 12],
    [13, 0, 2, 2, 3, 4, 7, 8, 9, 12, 13, 13, 5, 9],
    [13, 0, 1, 2, 3, 4, 6, 10, 11, 12, 12, 13, 2, 6],
    [13, 0, 1, 2, 3, 4, 5, 7, 8, 13, 13, 13, 1, 12],
    [13, 0, 2, 2, 3, 4, 5, 7, 8, 10, 11, 12, 1, 13],
    [13, 0, 1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 3, 9],
    [13, 0, 1, 2, 2, 3, 4, 5, 7, 8, 13, 13, 6, 10],
    [13, 0, 1, 2, 2, 3, 4, 7, 9, 11, 12, 13, 6, 10],
    [13, 0, 1, 2, 2, 3, 4, 7, 8, 12, 13, 13, 1, 5],
    [13, 0, 1, 2, 2, 3, 4, 5, 6, 12, 12, 13, 1, 5],
    [13, 0, 1, 2, 2, 3, 4, 6, 9, 12, 13, 13, 6, 11],
    [13, 0, 1, 2, 2, 3, 4, 5, 7, 9, 11, 12, 8, 12],
    [13, 0, 1, 2, 2, 3, 4, 5, 7, 8, 9, 13, 2, 13],
    [13, 0, 1, 2, 2, 3, 4, 6, 9, 10, 11, 12, 6, 12],
    [13, 0, 1, 2, 2, 3, 4, 5, 6, 6, 9, 13, 4, 13],
];

/// The 8-byte and 15-byte player records of a squad.
pub type P8 = [u8; 8];
pub type P15 = [u8; 15];

/// A club's squad as the selection sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Squad {
    /// The twenty squad words; slot `k` (1-based) is `slots[k - 1]`, 0 is empty.
    pub slots: [u16; 20],
    /// The club record's byte +0x32: the squad count.
    pub n: usize,
    pub p8: BTreeMap<u16, P8>,
    pub p15: BTreeMap<u16, P15>,
}

fn sbyte(x: u8) -> i32 {
    i32::from(x as i8)
}

impl Squad {
    pub fn new(slots: [u16; 20], n: usize) -> Self {
        let mut p8 = BTreeMap::new();
        let mut p15 = BTreeMap::new();
        p8.insert(0, [0; 8]);
        p15.insert(0, [0; 15]);
        Self {
            slots,
            n: n.min(20),
            p8,
            p15,
        }
    }

    pub fn p8(&self, id: u16) -> P8 {
        self.p8.get(&id).copied().unwrap_or([0; 8])
    }

    pub fn p15(&self, id: u16) -> P15 {
        self.p15.get(&id).copied().unwrap_or([0; 15])
    }

    fn p8_mut(&mut self, id: u16) -> &mut P8 {
        self.p8.entry(id).or_insert([0; 8])
    }

    /// [confirmed: F200 item 1, `1B55:4F89`] Unavailable: no id, or the signed fitness below 1, or one of
    /// the card bits 0x80, 0x20, 0x04, 0x02.
    pub fn unavailable(&self, id: u16) -> bool {
        if id == 0 {
            return true;
        }
        let q = self.p15(id);
        sbyte(q[8]) < 1 || (q[0xB] & 0xA6) != 0
    }

    /// [confirmed: F200 item 2, `1B55:4E81`] The hand of a player.
    pub fn hand(&self, id: u16) -> u8 {
        let group = usize::from(self.p8(id)[7]);
        HAND_ROWS[HAND_ROW[usize::from(id) % 3]]
            .get(group)
            .copied()
            .unwrap_or(0)
    }

    /// [confirmed: F200 item 3, `1B55:4F05`] A player on a position that does not suit him.
    pub fn mismatch(&self, id: u16) -> bool {
        let a = self.p8(id);
        let hand = self.hand(id);
        (hand != 0 && matches!(a[6], 3 | 7 | 10))
            || (hand == 0 && matches!(a[6], 4 | 8 | 11))
            || (a[6] == 0 && a[7] != 0)
            || (a[7] == 0 && a[6] != 0)
    }

    /// [confirmed: F200 item 4, `1B55:4B4A`] The value of a player; `mode` 1 is every caller here.
    pub fn value(&self, id: u16, mode: u8) -> i32 {
        if self.unavailable(id) {
            return 0;
        }
        let a = self.p8(id);
        let q = self.p15(id);
        let mut v = sbyte(q[8]) + i32::from(a[4]) - 62;
        let form = sbyte(q[6]);
        if form < 0x20 {
            v += form;
        } else if mode != 0 && a[7] == 0 {
            v -= v / GOALKEEPER_DIVISOR;
        } else if a[7] == 0 {
            v += 0x10;
        }
        v = v.clamp(0, 0x100);
        if self.mismatch(id) {
            v /= 2;
        }
        v
    }

    /// [confirmed: F200 item 4's style index, `DS:0D9A`] The 1-based place of a position, 0 if not sided.
    pub fn style(position: u8) -> usize {
        STYLE
            .iter()
            .position(|&p| p == position)
            .map_or(0, |i| i + 1)
    }

    fn wanted_hand(style: usize) -> u8 {
        u8::from(style > 3)
    }

    /// [confirmed: F200 item 5, `0AB9:99C4`] Register slot `k` as the best reserve of its group (strict `>`).
    pub fn register(&self, d: &mut [usize; GROUPS], s: &[u16; 21], k: usize) {
        let id = s[k];
        if self.unavailable(id) {
            return;
        }
        let g = usize::from(self.p8(id)[7]);
        if g >= GROUPS {
            return;
        }
        if d[g] != 0 && self.value(id, 1) <= self.value(s[d[g]], 1) {
            return;
        }
        d[g] = k;
    }

    /// [confirmed: F200 item 6, `0AB9:9882`] The reserve slot a starter's position asks for: the last group
    /// of the position's row that holds one (a sided position only takes the wanted hand).
    pub fn find(&self, d: &[usize; GROUPS], s: &[u16; 21], id: u16) -> usize {
        let position = self.p8(id)[6];
        let Some(row) = REPLACEMENT_GROUPS.get(usize::from(position)) else {
            return 0;
        };
        let style = Self::style(position);
        let mut found = 0;
        for m in 1..=usize::from(row[0]) {
            let slot = d.get(usize::from(row[m])).copied().unwrap_or(0);
            if slot != 0 && (style == 0 || self.hand(s[slot]) == Self::wanted_hand(style)) {
                found = slot;
            }
        }
        found
    }

    /// [confirmed: F200 item 7, `0AB9:9A67`] Swap starter `i` with reserve `r`.
    pub fn swap_start(&mut self, d: &mut [usize; GROUPS], s: &mut [u16; 21], i: usize, r: usize) {
        let group = usize::from(self.p8(s[r])[7]);
        if group < GROUPS {
            d[group] = 0;
        }
        s.swap(i, r);
        let old = self.p8(s[r]);
        self.p8_mut(s[i])[6] = old[6];
        self.p8_mut(s[r])[6] = old[7];
        let snapshot = *s;
        self.register(d, &snapshot, r);
    }

    /// [confirmed: F200 item 9, `1B55:500B`] The replacement for a position among slots 12 ..= n: the first
    /// of the largest weight above 0.
    pub fn fallback(&self, s: &[u16; 21], position: u8) -> usize {
        let Some(weights) = WEIGHTS.get(usize::from(position)) else {
            return 0;
        };
        let style = Self::style(position);
        let (mut best, mut best_weight) = (0, 0u8);
        for k in 12..=self.n {
            let id = s[k];
            if self.unavailable(id) {
                continue;
            }
            let mut w = weights
                .get(usize::from(self.p8(id)[7]))
                .copied()
                .unwrap_or(0);
            if style > 0 && Self::wanted_hand(style) != self.hand(id) {
                w >>= 1;
            }
            if w > best_weight {
                best = k;
                best_weight = w;
            }
        }
        best
    }

    /// [confirmed: F200 item 8, `0AB9:9B42`] The starters, slots 1 ..= 11 in order.
    pub fn starters(&mut self, d: &mut [usize; GROUPS], s: &mut [u16; 21]) {
        for i in 1..=11 {
            let id = s[i];
            let r = self.find(d, s, id);
            let a = self.p8(id);
            let mut r = r;
            let mut swap = false;
            if r != 0 {
                if self.value(s[r], 1) > self.value(id, 1) {
                    swap = true;
                } else if a[7] != a[6] && self.p8(s[r])[7] == a[6] {
                    swap = true;
                }
            }
            if !swap {
                let bad = self.unavailable(id) || self.mismatch(id) || (i == 1 && a[7] != 0);
                if bad {
                    if r != 0 {
                        swap = true;
                    } else {
                        r = self.fallback(s, a[6]);
                        swap = r != 0;
                    }
                }
            }
            if swap {
                self.swap_start(d, s, i, r);
            }
        }
    }

    /// [confirmed: F200 item 10, `0AB9:9CAC`] The bench, slots 12 ..= 14, when the squad has 15 or more.
    pub fn bench(&self, s: &mut [u16; 21]) {
        for j in [13, 14] {
            for k in 15..=self.n {
                let (pj, pk) = (s[j], s[k]);
                if self.p8(pj)[7] == 0
                    || self.unavailable(pj)
                    || (self.p8(pk)[7] != 0 && self.value(pk, 1) > self.value(pj, 1))
                {
                    s.swap(j, k);
                }
            }
        }
        for k in 15..=self.n {
            let (pj, pk) = (s[12], s[k]);
            if self.unavailable(pj)
                || (self.p8(pk)[7] == 0
                    && (self.p8(pj)[7] != 0 || self.value(pk, 1) > self.value(pj, 1)))
            {
                s.swap(12, k);
            }
        }
    }

    /// `0AB9:9CAC(club)`: the computer club's selection. Reorders the slots and rewrites the position
    /// played (byte +6) of the players it moves.
    pub fn select(&mut self) {
        let mut s = [0u16; 21];
        s[1..].copy_from_slice(&self.slots);
        let mut d = [0usize; GROUPS];
        for k in 12..=self.n {
            let snapshot = s;
            self.register(&mut d, &snapshot, k);
        }
        self.starters(&mut d, &mut s);
        if self.n >= 15 {
            self.bench(&mut s);
        }
        self.slots.copy_from_slice(&s[1..]);
    }

    /// [confirmed: F170, `1B55:7777`] Sort slots 1 ..= 11 by byte +6: a human club's stable bubble sort
    /// (`7688`) or a computer club's Wirth quicksort (`7541`). Empty slots take the key 14 in record 0
    /// meanwhile, and every key is written back to the record of the player now in its slot.
    pub fn sort_first_eleven(&mut self, human: bool) {
        let mut saved = [0u8; 12];
        for i in 1..=11 {
            let id = self.slots[i - 1];
            saved[i] = self.p8(id)[6];
            if id == 0 {
                self.p8_mut(0)[6] = 14;
            }
        }
        if human {
            for i in 2..=11 {
                for j in (i..=11).rev() {
                    if self.key(j) < self.key(j - 1) {
                        self.slots.swap(j - 1, j - 2);
                        saved.swap(j, j - 1);
                    }
                }
            }
        } else {
            self.quicksort(&mut saved, 1, 11);
        }
        for j in 1..=11 {
            let id = self.slots[j - 1];
            self.p8_mut(id)[6] = saved[j];
        }
    }

    fn key(&self, slot: usize) -> u8 {
        self.p8(self.slots[slot - 1])[6]
    }

    fn quicksort(&mut self, saved: &mut [u8; 12], lo: isize, hi: isize) {
        let (mut i, mut j) = (lo, hi);
        let pivot = self.key(((lo + hi) >> 1) as usize);
        loop {
            while self.key(i as usize) < pivot {
                i += 1;
            }
            while self.key(j as usize) > pivot {
                j -= 1;
            }
            if i <= j {
                self.slots.swap(i as usize - 1, j as usize - 1);
                saved.swap(i as usize, j as usize);
                i += 1;
                j -= 1;
            }
            if i > j {
                break;
            }
        }
        if lo < j {
            self.quicksort(saved, lo, j);
        }
        if i < hi {
            self.quicksort(saved, i, hi);
        }
    }

    /// [confirmed: F178 item 4, `1998:0D25-0D6C`] Slots 1 ..= 11: byte +6 of the player becomes the role
    /// of the slot in formation `a` (an empty slot writes into record 0, the last one winning).
    pub fn set_roles(&mut self, a: u8) -> Result<(), TeamError> {
        let row = ROLES.get(usize::from(a)).ok_or(TeamError::Formation(a))?;
        for slot in 1..=11 {
            let id = self.slots[slot - 1];
            self.p8_mut(id)[6] = row[slot];
        }
        Ok(())
    }
}

/// What a preparation can refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamError {
    /// A routine no finding reads sits on the path (named by its address).
    Unported(&'static str),
    /// A formation byte the table does not hold.
    Formation(u8),
}

impl From<TeamError> for Unported {
    fn from(e: TeamError) -> Self {
        match e {
            TeamError::Unported(r) => Unported(r),
            TeamError::Formation(_) => Unported("1998:0C7A"),
        }
    }
}

const WORDS: usize = 20;
const COUNT: usize = 0x32;
const FORMATION: usize = 0x39;

fn record(club: u8) -> usize {
    62 * (usize::from(club) - 1)
}

/// Load a club's squad from the guest world.
pub fn load_squad(world: &GuestWorld, club: u8) -> Squad {
    let base = record(club);
    let mut slots = [0u16; WORDS];
    for (k, slot) in slots.iter_mut().enumerate() {
        *slot = world.u16(Region::Clubs62, base + 2 * k);
    }
    let mut squad = Squad::new(slots, usize::from(world.u8(Region::Clubs62, base + COUNT)));
    for &id in slots.iter().filter(|&&id| id != 0) {
        let mut a = [0u8; 8];
        let mut q = [0u8; 15];
        for (i, b) in a.iter_mut().enumerate() {
            *b = world.u8(Region::Players8, 8 * usize::from(id) + i);
        }
        for (i, b) in q.iter_mut().enumerate() {
            *b = world.u8(Region::Players15, 15 * usize::from(id) + i);
        }
        squad.p8.insert(id, a);
        squad.p15.insert(id, q);
    }
    for i in 0..8 {
        squad.p8.get_mut(&0).unwrap()[i] = world.u8(Region::Players8, i);
    }
    squad
}

/// Store a squad back: the twenty words and every player's 8-byte record (record 0 too).
pub fn store_squad(world: &mut GuestWorld, club: u8, squad: &Squad) {
    let base = record(club);
    for (k, &id) in squad.slots.iter().enumerate() {
        world.set_u16(Region::Clubs62, base + 2 * k, id);
    }
    for (&id, a) in &squad.p8 {
        for (i, &b) in a.iter().enumerate() {
            world.set_u8(Region::Players8, 8 * usize::from(id) + i, b);
        }
    }
}

/// `0AB9:9CAC` on one club of the guest world.
pub fn select_club(world: &mut GuestWorld, club: u8) {
    let mut squad = load_squad(world, club);
    squad.select();
    store_squad(world, club, &squad);
}

/// `1B55:7777` on one club: the stable sort when the club is a human one (`0E7A`), else the quicksort.
pub fn sort_club(world: &mut GuestWorld, club: u8) {
    let human = is_human(world, club);
    let mut squad = load_squad(world, club);
    squad.sort_first_eleven(human);
    store_squad(world, club, &squad);
}

fn is_human(world: &GuestWorld, club: u8) -> bool {
    club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1)
}

/// [confirmed: F178 item 2] The formation byte `tab[A]` the club record's byte +0x39 takes.
pub fn formation_byte(a: u8) -> u8 {
    FORMATION_BYTE.get(usize::from(a)).copied().unwrap_or(0)
}

/// [confirmed: F178 item 2] The league file's `club_block_c` byte of the club: its formation index `A`.
pub fn formation_index(world: &GuestWorld, club: u8) -> u8 {
    world.league_region(LeagueRegion::ClubBlockC)[usize::from(club) - 1]
}

/// [confirmed: F178 items 3 and 4, `1998:0D0F-0D6C`] The sort and the roles of a computer club, and the
/// formation byte `rec[0x39] := tab[A]` (`0CEE-0D0C`).
pub fn sort_and_roles(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    let a = formation_index(world, club);
    let mut squad = load_squad(world, club);
    squad.sort_first_eleven(false);
    squad.set_roles(a)?;
    store_squad(world, club, &squad);
    let tab = FORMATION_BYTE
        .get(usize::from(a))
        .copied()
        .ok_or(TeamError::Formation(a))?;
    world.set_u8(Region::Clubs62, record(club) + FORMATION, tab);
    Ok(())
}

/// `1998:0C7A` for one club of a fixture: nothing for a human club; for a computer club the clear of byte
/// +0xA, the formation byte, `53FB` per player, the sort and the roles.
/// [designed] `53FB` asks `1B55:4E0C` first and no finding reads it: a club with a player in it is refused
/// with `Unported("1B55:4E0C")` before anything changes.
pub fn prepare_computer_club(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    if is_human(world, club) {
        return Ok(());
    }
    let squad = load_squad(world, club);
    if squad.slots.iter().any(|&id| id != 0) {
        return Err(TeamError::Unported(ROUTINE));
    }
    sort_and_roles(world, club)
}

/// The stub's entry: the pipeline has no step that calls it before T173 composes the preparation.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T172.py`): one
/// payload line, one answer line. `select`, `roles` and `sort` follow the spec's formats.
pub fn diff(input: &str) -> Option<String> {
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let nums: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let join = |v: Vec<u32>| v.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
    match op {
        // select n, then per slot (20): id, p8 (8 bytes), p15 (15 bytes)
        "select" => {
            if nums.len() != 1 + 20 * 24 {
                return None;
            }
            let mut slots = [0u16; 20];
            let mut sq = Squad::new([0; 20], nums[0] as usize);
            for (k, chunk) in nums[1..].chunks(24).enumerate() {
                let id = chunk[0] as u16;
                slots[k] = id;
                if id != 0 {
                    let a: [u8; 8] = std::array::from_fn(|i| chunk[1 + i] as u8);
                    let q: [u8; 15] = std::array::from_fn(|i| chunk[9 + i] as u8);
                    sq.p8.insert(id, a);
                    sq.p15.insert(id, q);
                }
            }
            sq.slots = slots;
            sq.select();
            let mut out: Vec<u32> = sq.slots.iter().map(|&id| u32::from(id)).collect();
            out.extend(sq.slots.iter().map(|&id| u32::from(sq.p8(id)[6])));
            Some(join(out))
        }
        // roles A: the formation byte, then the roles of slots 1 ..= 11
        "roles" => {
            let a = *nums.first()? as u8;
            let row = ROLES.get(usize::from(a))?;
            let mut out = vec![u32::from(formation_byte(a))];
            out.extend(row[1..=11].iter().map(|&r| u32::from(r)));
            Some(join(out))
        }
        // sort human|computer (1|0), then eleven keys (255: an empty slot): the ids by slot, then record 0's key
        "sort" => {
            if nums.len() != 12 {
                return None;
            }
            let mut slots = [0u16; 20];
            let mut sq = Squad::new([0; 20], 11);
            for (i, &k) in nums[1..].iter().enumerate() {
                if k != 255 {
                    let id = 101 + i as u16;
                    slots[i] = id;
                    sq.p8.insert(id, [0, 0, 0, 0, 0, 0, k as u8, 0]);
                }
            }
            sq.slots = slots;
            sq.sort_first_eleven(nums[0] == 1);
            let mut out: Vec<u32> = sq.slots[..11].iter().map(|&id| u32::from(id)).collect();
            out.push(u32::from(sq.p8(0)[6]));
            Some(join(out))
        }
        _ => None,
    }
}
