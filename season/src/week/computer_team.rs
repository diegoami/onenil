//! [confirmed: archaeology F200, `runs/T203/check.py`] The computer clubs' eleven: `0AB9:9CAC` with
//! `99C4`, `9A67`, `9B42`, `9882` and `1B55:500B`, `4B4A`, `4E81`, `4F05`, `4F89`.
//! [confirmed: archaeology F170] the squad sort `1B55:7777` (the human club's stable sort and the
//! computer clubs' Wirth quicksort), and [confirmed: F178] the formation's roles of `1998:0C7A`.
//!
//! The rule is written on a plain `Squad` (the club's twenty words, its count and the 8- and 15-byte
//! records of its players) so that archaeology's model can be compared with it state by state; the
//! guest-world functions at the end load a club into a `Squad` and store it back.
//!
//! [designed: T237, rule 17] The rule tables (`DS:0D9A`, `1287`, `129E`, `12BA`, `0BF6`, `0DA6`, `93F7`,
//! `9404`; the formation index `A` of ENGL-95 runs to 26) are read from the player's own `1-0.EXE`
//! (`Tables`, through `GuestWorld::ds`); none is copied here.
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
/// [designed: T237, CLAUDE.md rule 17] The rule tables F200 and F178 cite, read from the player's own
/// `1-0.EXE` through `GuestWorld::ds` (or `Exe::ds` for a test's synthetic one); no copy of them is
/// kept in this repository. `DS:0D9A` the style string (a count, then the sided positions; the 1-based
/// place is the style index), `1287` the goalkeeper's divisor, `129E` the hand rows (14 bytes each),
/// `12BA` the row by `id mod 3`, `0DA6` the 14 x 14 weights, `0BF6` the 14 x 8 replacement groups,
/// `93F7` the formation byte by `A` (0 ..= 26), `9404` the roles (14 bytes per `A`).
/// A group or position above 13 reads past a table in the original; here it counts as no hand, no
/// group and no weight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    style: Vec<u8>,
    divisor: i32,
    hand_rows: [[u8; GROUPS]; 2],
    hand_row: [usize; 3],
    replacement_groups: [[u8; 8]; GROUPS],
    weights: [[u8; GROUPS]; GROUPS],
    formation_byte: [u8; FORMATIONS],
    roles: [[u8; GROUPS]; FORMATIONS],
}

/// The formation indexes `A` of ENGL-95 (0 ..= 26).
const FORMATIONS: usize = 27;

impl Tables {
    /// Read the tables through a span reader (`DS:offset`, length); None when a span is missing.
    fn read_with<'a>(ds: impl Fn(usize, usize) -> Option<&'a [u8]>) -> Option<Self> {
        let mut t = Self {
            style: Vec::new(),
            divisor: 0,
            hand_rows: [[0; GROUPS]; 2],
            hand_row: [0; 3],
            replacement_groups: [[0; 8]; GROUPS],
            weights: [[0; GROUPS]; GROUPS],
            formation_byte: [0; FORMATIONS],
            roles: [[0; GROUPS]; FORMATIONS],
        };
        let count = usize::from(ds(0x0D9A, 1)?[0]);
        t.style = ds(0x0D9B, count.min(6))?.to_vec();
        t.divisor = i32::from(ds(0x1287, 1)?[0]);
        for (r, row) in t.hand_rows.iter_mut().enumerate() {
            row.copy_from_slice(ds(0x129E + GROUPS * r, GROUPS)?);
        }
        for (i, v) in ds(0x12BA, 3)?.iter().enumerate() {
            t.hand_row[i] = usize::from(*v);
        }
        for (r, row) in t.replacement_groups.iter_mut().enumerate() {
            row.copy_from_slice(ds(0x0BF6 + 8 * r, 8)?);
        }
        for (r, row) in t.weights.iter_mut().enumerate() {
            row.copy_from_slice(ds(0x0DA6 + GROUPS * r, GROUPS)?);
        }
        t.formation_byte.copy_from_slice(ds(0x93F7, FORMATIONS)?);
        for (a, row) in t.roles.iter_mut().enumerate() {
            row.copy_from_slice(ds(0x9404 + GROUPS * a, GROUPS)?);
        }
        Some(t)
    }

    /// The tables of the world's attached executable.
    pub fn read(world: &GuestWorld) -> Result<Self, Unported> {
        Self::read_with(|o, n| world.ds(o, n)).ok_or(Unported(
            "DS tables of 0AB9:9CAC (no 1-0.EXE attached, or a short one)",
        ))
    }

    /// The tables of an executable (a synthetic one in the tests).
    pub fn from_exe(exe: &onenil_campaign::exe::Exe) -> Option<Self> {
        Self::read_with(|o, n| exe.ds(o, n))
    }

    /// [confirmed: F178 item 2] The formation byte `tab[A]` the club record's byte +0x39 takes.
    pub fn formation_byte(&self, a: u8) -> u8 {
        self.formation_byte
            .get(usize::from(a))
            .copied()
            .unwrap_or(0)
    }
}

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
    /// The rule tables of the executable's data segment.
    pub tables: Tables,
}

fn sbyte(x: u8) -> i32 {
    i32::from(x as i8)
}

impl Squad {
    pub fn new(tables: Tables, slots: [u16; 20], n: usize) -> Self {
        let mut p8 = BTreeMap::new();
        let mut p15 = BTreeMap::new();
        p8.insert(0, [0; 8]);
        p15.insert(0, [0; 15]);
        Self {
            slots,
            n: n.min(20),
            p8,
            p15,
            tables,
        }
    }

    pub fn p8(&self, id: u16) -> P8 {
        self.p8.get(&id).copied().unwrap_or([0; 8])
    }

    pub fn p15(&self, id: u16) -> P15 {
        self.p15.get(&id).copied().unwrap_or([0; 15])
    }

    /// Attach a player outside the twenty slots (the man a match substitution takes off), so that `find` reads his record.
    pub fn attach(&mut self, id: u16, p8: P8, p15: P15) {
        self.p8.insert(id, p8);
        self.p15.insert(id, p15);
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
        self.tables
            .hand_rows
            .get(self.tables.hand_row[usize::from(id) % 3])
            .and_then(|row| row.get(group))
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
            v -= v / self.tables.divisor.max(1);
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
    pub fn style(&self, position: u8) -> usize {
        self.tables
            .style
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
        let Some(row) = self.tables.replacement_groups.get(usize::from(position)) else {
            return 0;
        };
        let style = self.style(position);
        let mut found = 0;
        for m in 1..=usize::from(row[0]).min(7) {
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

    /// `fallback` over the slots 12 ..= `n` (`A94B` passes `1998:0B76`'s count).
    pub fn fallback_among(&self, s: &[u16; 21], position: u8, n: usize) -> usize {
        let mut squad = self.clone();
        squad.n = n.min(20);
        squad.fallback(s, position)
    }

    /// [confirmed: F200 item 9, `1B55:500B`] The replacement for a position among slots 12 ..= n: the first
    /// of the largest weight above 0.
    pub fn fallback(&self, s: &[u16; 21], position: u8) -> usize {
        let Some(weights) = self.tables.weights.get(usize::from(position)) else {
            return 0;
        };
        let style = self.style(position);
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
        let row = *self
            .tables
            .roles
            .get(usize::from(a))
            .ok_or(TeamError::Formation(a))?;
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
pub fn load_squad(world: &GuestWorld, club: u8) -> Result<Squad, TeamError> {
    let tables = Tables::read(world).map_err(|u| TeamError::Unported(u.0))?;
    let base = record(club);
    let mut slots = [0u16; WORDS];
    for (k, slot) in slots.iter_mut().enumerate() {
        *slot = world.u16(Region::Clubs62, base + 2 * k);
    }
    let mut squad = Squad::new(
        tables,
        slots,
        usize::from(world.u8(Region::Clubs62, base + COUNT)),
    );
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
    Ok(squad)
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
pub fn select_club(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    let mut squad = load_squad(world, club)?;
    squad.select();
    store_squad(world, club, &squad);
    Ok(())
}

/// `1B55:7777` on one club: the stable sort when the club is a human one (`0E7A`), else the quicksort.
pub fn sort_club(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    let human = is_human(world, club);
    let mut squad = load_squad(world, club)?;
    squad.sort_first_eleven(human);
    store_squad(world, club, &squad);
    Ok(())
}

fn is_human(world: &GuestWorld, club: u8) -> bool {
    club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1)
}

/// [confirmed: F178 item 2] The league file's `club_block_c` byte of the club: its formation index `A`.
pub fn formation_index(world: &GuestWorld, club: u8) -> u8 {
    world.league_region(LeagueRegion::ClubBlockC)[usize::from(club) - 1]
}

/// [confirmed: F178 items 3 and 4, `1998:0D0F-0D6C`] The sort and the roles of a computer club, and the
/// formation byte `rec[0x39] := tab[A]` (`0CEE-0D0C`).
pub fn sort_and_roles(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    let a = formation_index(world, club);
    let mut squad = load_squad(world, club)?;
    squad.sort_first_eleven(false);
    squad.set_roles(a)?;
    store_squad(world, club, &squad);
    let tab = *squad
        .tables
        .formation_byte
        .get(usize::from(a))
        .ok_or(TeamError::Formation(a))?;
    world.set_u8(Region::Clubs62, record(club) + FORMATION, tab);
    Ok(())
}

/// [confirmed: F210 (`1B55:4E0C`, read with `4E0C-4E7E`)] `1B55:4E0C(id)`: the player's hardness byte: under age 0x12, `max(0, p8[5] - 1 - 3 (0x12 - age))` (`24BC:04C0` the signed
/// maximum), else `p8[5] - (p8[3] & 1)` (a byte).
pub fn hardness(world: &GuestWorld, id: u16) -> u8 {
    let p8 = |k: usize| world.u8(Region::Players8, 8 * usize::from(id) + k);
    if p8(1) < 0x12 {
        let v = i32::from(p8(5)) - 1 - 3 * (0x12 - i32::from(p8(1)));
        v.max(0) as u8
    } else {
        p8(5).wrapping_sub(p8(3) & 1)
    }
}

/// [confirmed: F178 item 2, F289 item 2] `1B55:53FB(id)` (with `53C6`): bits of the byte `+0xA` of the player's 15-byte record (`232A:00D5` sets the bit `n - 1`, `00F8` clears it):
/// a hardness below 4 sets bit 8 (0x80) and clears bit 4 (0x08) (`53C6`); then by the position class `p8[6]`: 0, 1, 3 or 4 sets 5 and 1 (0x10, 0x01), 2 sets 5, 6 and 2
/// (0x10, 0x20, 0x02), any other class nothing more.
pub fn bits_53fb(world: &mut GuestWorld, id: u16) {
    let at = 15 * usize::from(id) + 0xA;
    let mut b = world.u8(Region::Players15, at);
    if hardness(world, id) < 4 {
        b = (b | 0x80) & !0x08;
    }
    match world.u8(Region::Players8, 8 * usize::from(id) + 6) {
        0 | 1 | 3 | 4 => b |= 0x10 | 0x01,
        2 => b |= 0x10 | 0x20 | 0x02,
        _ => {}
    }
    world.set_u8(Region::Players15, at, b);
}

/// The ids of a club's twenty squad words (0 an empty slot), None for a word beyond the player file.
fn slot_ids(world: &GuestWorld, club: u8) -> Option<Vec<u16>> {
    let base = record(club);
    let ids: Vec<u16> = (0..WORDS)
        .map(|k| world.u16(Region::Clubs62, base + 2 * k))
        .collect();
    ids.iter().all(|&id| id <= 3920).then_some(ids)
}

/// [confirmed: F178 item 2, `1998:0C23-0C77`] `1998:0C23(club, byte)`: the club's strategy byte `rec[0x39]` := `byte`, then `53FB` for each of the twenty slots with a player.
pub fn set_strategy_byte(world: &mut GuestWorld, club: u8, byte: u8) -> Result<(), TeamError> {
    let ids = slot_ids(world, club).ok_or(TeamError::Unported("1998:0C23"))?;
    world.set_u8(Region::Clubs62, record(club) + FORMATION, byte);
    for id in ids.into_iter().filter(|&id| id != 0) {
        bits_53fb(world, id);
    }
    Ok(())
}

/// [confirmed: F375 item 2] `0AB9:9EF3(club)`: for k = 1 ..= n (the squad count, byte `+0x32`), a nonempty squad word's player has byte `+0xA` of his 15-byte record cleared and `53FB` called.
pub fn reset_club(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    let base = record(club);
    let n = usize::from(world.u8(Region::Clubs62, base + COUNT));
    let len = world.region(Region::Clubs62).len();
    for k in 1..=n {
        if base + 2 * (k - 1) + 1 >= len {
            return Err(TeamError::Unported("0AB9:9EF3"));
        }
        let id = world.u16(Region::Clubs62, base + 2 * (k - 1));
        if id > 3920 {
            return Err(TeamError::Unported("0AB9:9EF3"));
        }
        if id != 0 {
            world.set_u8(Region::Players15, 15 * usize::from(id) + 0xA, 0);
            bits_53fb(world, id);
        }
    }
    Ok(())
}

/// `1998:0C7A` for one club of a fixture: nothing for a human club; for a computer club the clear of byte
/// +0xA of the twenty slots' records, the formation byte with `53FB` per player (`0C23`), the sort and the roles
/// ([confirmed: F178 item 2]; `53FB` and `4E0C` are read: F178, F289, F210).
pub fn prepare_computer_club(world: &mut GuestWorld, club: u8) -> Result<(), TeamError> {
    if is_human(world, club) {
        return Ok(());
    }
    let squad = load_squad(world, club)?;
    let a = formation_index(world, club);
    let ids = slot_ids(world, club).ok_or(TeamError::Unported("1998:0C7A"))?;
    for &id in ids.iter().filter(|&&id| id != 0) {
        world.set_u8(Region::Players15, 15 * usize::from(id) + 0xA, 0);
    }
    let tab = squad.tables.formation_byte(a);
    set_strategy_byte(world, club, tab)?;
    sort_and_roles(world, club)
}

/// The stub's entry: the pipeline has no step that calls it before T173 composes the preparation.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// [designed: T237] The differential reads the tables from the player's own `1-0.EXE` in `.cache`
/// (`ONENIL_EXE` overrides), else from the research checkout's listing of the data segment
/// (`Exe::for_differential`); without either it answers nothing.
fn diff_tables() -> Option<Tables> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<onenil_campaign::exe::Exe>> = OnceLock::new();
    let exe = EXE.get_or_init(onenil_campaign::exe::Exe::for_differential);
    Tables::from_exe(exe.as_ref()?)
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T172.py`): one
/// payload line, one answer line. `select`, `roles` and `sort` follow the spec's formats.
pub fn diff(input: &str) -> Option<String> {
    let tables = diff_tables()?;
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
            let mut sq = Squad::new(tables, [0; 20], nums[0] as usize);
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
            let row = tables.roles.get(usize::from(a))?;
            let mut out = vec![u32::from(tables.formation_byte(a))];
            out.extend(row[1..=11].iter().map(|&r| u32::from(r)));
            Some(join(out))
        }
        // sort human|computer (1|0), then eleven keys (255: an empty slot): the ids by slot, then record 0's key
        "sort" => {
            if nums.len() != 12 {
                return None;
            }
            let mut slots = [0u16; 20];
            let mut sq = Squad::new(tables, [0; 20], 11);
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
