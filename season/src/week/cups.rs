//! [designed: T186, 2026-12-19] The domestic cups' draws (F186): the week handler's `06E8:106A` (the next-round table `DS:02FC`) and `06E8:0AD1(week, kind)` with its round-1 pools `0926`,
//! the later rounds' survivors `0A44` (through `1B55:1735`), their payment `09AE` (`1B55:4B1C`), the draw `08A3`, the human managers' prize `1B55:34B1`. Read from the listing
//! (`seg_06E8_01.asm` 08A3-0C20, `seg_06E8_02.asm` 106A, `seg_01EF_07.asm` 4D70-4DAF, `seg_1B55_03.asm` 1735).
//!
//! `3B99`, `08A3`, `4B1C` and `34B1` are T188's (`week::european::European`): one rule, one implementation. The tie-break flag's writer is unread (A6): `1735` reads its effect.
//! The rounds of the weeks 14, 18, 25 (kind 3) and 29, 35, 41 (kind 4) also pair the week's friendlies, `1B55:3D6D` (F387).
use crate::week::european::European;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// The task that ports this file.
pub const OWNER: &str = "T186";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:106A";

/// `DS:02FC[week]`: the next round's week after a cup week (kind 3: 8, 14, 18, 25, 31, 37; kind 4: 23, 29, 35, 41, 46, 51). [confirmed: F186 item 1]
pub fn next_round(week: u8) -> u8 {
    match week {
        8 => 14,
        14 => 18,
        18 => 25,
        25 => 31,
        31 => 37,
        23 => 29,
        29 => 35,
        35 => 41,
        41 => 46,
        46 => 51,
        _ => 0,
    }
}

/// `1B55:1735(club, week)`: the club won its match (goals for above against) or the decider marked it (venue nibble 8).
pub fn won(w: &GuestWorld, club: u8, week: u8) -> bool {
    let s = w.u8(
        Region::Clubs58,
        58 * (usize::from(club) - 1) + usize::from(week) - 1,
    );
    s & 0xF > s >> 4
        || w.u8(
            Region::Clubs174,
            174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + 2,
        ) >> 4
            == 8
}

/// The domestic cups on the guest world, with the game's random stream.
pub struct Cups<'a> {
    pub world: &'a mut GuestWorld,
    pub rng: &'a mut GameRng,
}

impl Cups<'_> {
    fn list(&self, i: usize) -> u8 {
        self.world.u8(Region::TableOrder, i - 1)
    }
    fn is_home(&self, club: u8) -> bool {
        self.world.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1]
            == self.world.u8(Region::HeaderByte, 0)
    }
    fn cal(&self, club: u8, week: u8, k: usize) -> u8 {
        self.world.u8(
            Region::Clubs174,
            174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + k,
        )
    }

    /// `06E8:0926`: the 64 clubs of the first round: kind 3 the list's positions 17 ..= 80, kind 4 the first 64 of the home country in list order.
    fn first_round(&self, kind: u8) -> Vec<u8> {
        if kind == 3 {
            (0x11..=0x50).map(|i| self.list(i)).collect()
        } else {
            (1..=176)
                .map(|i| self.list(i))
                .filter(|&c| self.is_home(c))
                .take(0x40)
                .collect()
        }
    }

    /// `06E8:0A44(n, prev)`: the winners of the previous round's week, in list order.
    fn winners(&self, kind: u8, prev: u8) -> Vec<u8> {
        (1..=176)
            .map(|i| self.list(i))
            .filter(|&c| {
                self.cal(c, prev, 1) != 0
                    && self.cal(c, prev, 0) == kind
                    && won(self.world, c, prev)
            })
            .collect()
    }

    /// `06E8:0AD1(week, kind)`: draws the round of `week`. Stops where the pool is not the round's size (the original draws
    /// the stale bytes of its scratch buffer).
    pub fn round(&mut self, week: u8, kind: u8) -> Result<(), Unported> {
        let (n, pool, first) = match (kind, week) {
            (3, 8) | (4, 0x17) => (0x40u16, self.first_round(kind), true),
            (3, 14 | 18 | 25 | 31 | 37) | (4, 29 | 35 | 41 | 46 | 51) => {
                let (n, prev) = match (kind, week) {
                    (3, 14) => (32, 8),
                    (3, 18) => (16, 14),
                    (3, 25) => (8, 18),
                    (3, 31) => (4, 25),
                    (3, 37) => (2, 31),
                    (4, 29) => (32, 23),
                    (4, 35) => (16, 29),
                    (4, 41) => (8, 35),
                    (4, 46) => (4, 41),
                    _ => (2, 46),
                };
                (n, self.winners(kind, prev), false)
            }
            _ => return Err(Unported("06E8:0AD1")),
        };
        if pool.len() < usize::from(n) {
            return Err(Unported("06E8:0A44"));
        }
        let mut arr = vec![0u8; 177];
        for (i, &c) in pool.iter().enumerate() {
            arr[i + 1] = c;
        }
        {
            let mut eu = European::new(self.world, self.rng)?;
            if !first {
                let v = if week == 0x25 || week == 0x33 { 2 } else { 1 };
                for i in 1..=usize::from(n) {
                    eu.pay(arr[i], v);
                }
            }
        }
        if !first && n == 2 {
            let at = if kind == 3 { 0x0F } else { 0x11 };
            self.world.set_u8(Region::State, at, arr[1]);
            self.world.set_u8(Region::State, at + 1, arr[2]);
        }
        let mut eu = European::new(self.world, self.rng)?;
        eu.draw(1, kind, week, &mut arr, n);
        if !first {
            // [confirmed: F186 §1] `1B31` shows the ties before `3D6D` pairs the friendlies.
            super::presentation::show(super::presentation::Page::Draw { kind }, eu.world);
            if matches!(week, 14 | 18 | 25 | 29 | 35 | 41) {
                eu.friendlies(week)?;
            }
            for m in 1..=usize::from(eu.world.u8(Region::State, 3)) {
                eu.prize(m, week, kind);
            }
        }
        Ok(())
    }
}

/// The cup part of step 4 (`01EF:4D70`-`4DAF`): a week of kind 3 or 4 that is not a final (0x25, 0x33) draws the next round.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let week = world.u8(Region::State, 0);
    let kind =
        super::schedule_kind(world, week).ok_or(Unported("DS:A26A (no 1-0.EXE attached)"))?;
    if !(3..=4).contains(&kind) || week == 0x25 || week == 0x33 {
        return Ok(());
    }
    Cups { world, rng }.round(next_round(week), kind)
}

/// [designed: T201] the cups whose next round the week just drew, in the order shown: a domestic cup's round after its
/// first (`0BA1`-`0BBE`), and each European round of [`super::european::run`] (`1384`: every path ends at its page). Read
/// only.
pub fn drawn(world: &GuestWorld) -> Vec<u8> {
    let week = world.u8(Region::State, 0);
    let mut kinds = Vec::new();
    if let Some(kind @ 3..=4) = super::schedule_kind(world, week) {
        if week != 0x25 && week != 0x33 && !matches!(next_round(week), 8 | 0x17) {
            kinds.push(kind);
        }
    }
    kinds.extend_from_slice(match week {
        12 | 22 => &[6, 7, 8],
        33 | 43 => &[7, 8],
        53 => &[6],
        _ => &[],
    });
    kinds
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// [designed: T237] The differential reads the data-segment bytes from the player's own `1-0.EXE` in
/// `.cache` (`ONENIL_EXE` overrides), else the research listing (`Exe::for_differential`, differentials and tests only).
fn diff_exe() -> Option<std::sync::Arc<onenil_campaign::exe::Exe>> {
    use std::sync::OnceLock;
    static EXE: OnceLock<Option<std::sync::Arc<onenil_campaign::exe::Exe>>> = OnceLock::new();
    EXE.get_or_init(|| onenil_campaign::exe::Exe::for_differential().map(std::sync::Arc::new))
        .clone()
}

/// The clubs whose calendars and score bytes the differential's world holds.
const NC: usize = 48;
/// The size of the differential's world blob: seed, the human clubs and the manager count, the first 16 bytes of the game state, the game's country byte, the list,
/// the 176 club countries, the 48 clubs' records, calendars and score rows, 64 staff entries and the two managers' records.
pub const DIFF_BLOB: usize = 2 + 2 + 1 + 16 + 1 + 176 + 176 + NC * (62 + 174 + 58) + 256 + 188;

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T186.py`): `cup <kind> <week> <hex of the blob>` runs `06E8:0AD1(week, kind)`; the
/// answer is the seed and a hash of everything the draw may write, or `unported`.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "cup" {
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
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = b[21];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    data[2_934..2_934 + 176].copy_from_slice(&b[198..198 + 176]);
    let mut w = GuestWorld::load(save, League::new(data).ok()?)
        .ok()?
        .with_exe(diff_exe()?);
    w.set_u16(Region::Seed, 0, u16::from_le_bytes([b[0], b[1]]));
    w.set_u8(Region::HumanClubs, 0, b[2]);
    w.set_u8(Region::HumanClubs, 1, b[3]);
    w.region_mut(Region::State)[..16].copy_from_slice(&b[5..21]);
    w.set_u8(Region::State, 3, b[4]);
    w.region_mut(Region::TableOrder)[..176].copy_from_slice(&b[22..198]);
    let mut at = 198 + 176;
    w.region_mut(Region::Clubs62)[..NC * 62].copy_from_slice(&b[at..at + NC * 62]);
    at += NC * 62;
    w.region_mut(Region::Clubs174)[..NC * 174].copy_from_slice(&b[at..at + NC * 174]);
    at += NC * 174;
    w.region_mut(Region::Clubs58)[..NC * 58].copy_from_slice(&b[at..at + NC * 58]);
    at += NC * 58;
    w.region_mut(Region::Dcc8)[..256].copy_from_slice(&b[at..at + 256]);
    at += 256;
    w.region_mut(Region::Managers)[..188].copy_from_slice(&b[at..at + 188]);
    let mut rng = crate::guest_rng();
    Cups {
        world: &mut w,
        rng: &mut rng,
    }
    .round(week, kind)
    .ok()?;
    let mut all = w.region(Region::State)[..16].to_vec();
    all.extend_from_slice(&w.region(Region::Clubs62)[..NC * 62]);
    all.extend_from_slice(&w.region(Region::Clubs174)[..NC * 174]);
    all.extend_from_slice(&w.region(Region::Dcc8)[..256]);
    all.extend_from_slice(&w.region(Region::Managers)[..188]);
    Some(format!("{} {}", w.u16(Region::Seed, 0), fnv(&all)))
}
