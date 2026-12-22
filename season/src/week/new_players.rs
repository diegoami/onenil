//! [designed: T180] New and replacement players. Owner: T180.
//!
//! [confirmed: archaeology F187, `runs/T189`] a new player's draws (`1B55:56E7`, `5516`) and the contract
//! (`6557`); [confirmed: F188, `runs/T191`] the slot refill (`1B55:6170`: the first empty id of the club's
//! three id blocks, `5E5C`, `5C2F`); [confirmed: F189, `runs/T192`] a leaving player's squad slot
//! (`06E8:2DC6`: refill or close, `2D45`, the closing-up); [confirmed: F172 item 2] `5284`.
//! Shared by the market (T179), the season end (T194) and the human sales (T192).
//!
//! [confirmed: F210, F359 item 2, F178] a refill ends with `1B55:53FB` (the position bits of byte `+0xA`), which reads `1B55:4E0C`; both are
//! `computer_team`'s (`bits_53fb`, `hardness`). A starter who leaves is replaced through `0AB9:9882` (`computer_team::Squad::find`).
//!
//! [designed] The tables the rules read are the executable's data segment, read through
//! `GuestWorld::ds` (T237, rule 17): [`Tables::from_world`]. The differential builds synthetic ones.
use super::computer_team;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T180";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:2BA1";

/// [designed] The functions of this file are called by the market, the season end and the sales; the
/// week advance has no step of its own for them, so the step answers its stub's stop.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The tables the rules of this file read (`DS` offsets in the comments).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    /// `DS:1313`: the contract terms (5).
    pub term: [u8; 5],
    /// `DS:1312`: a new player's age base, field player then goalkeeper (2).
    pub age_base: [u8; 2],
    /// `DS:12CE`: the rating base (2).
    pub rating_base: [u8; 2],
    /// `DS:12DE`: the zero-age base (2).
    pub zero_age_base: [u8; 2],
    /// `DS:12CF`: the divisor of `5516`, by position 1..=13 (index 0 unused) (14).
    pub position_divisor: [u8; 14],
    /// `DS:12E2`: the name classes: the count, then the values (22).
    pub names: [u8; 22],
    /// `DS:0370`: the goalkeepers a club of a level must keep (8).
    pub quota: [u8; 8],
    /// `DS:9404`: the formation rows, 14 bytes each (rows 0..=40).
    pub rows: Vec<u8>,
    /// `DS:0D84`: the slot to column map for slots 14..=20 (index by slot, 21).
    pub slot_column: [u8; 21],
}

impl Tables {
    /// Read the tables from the executable attached to the world; `None` without one.
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let take = |at, len| world.ds(at, len);
        let mut t = Self {
            term: [0; 5],
            age_base: [0; 2],
            rating_base: [0; 2],
            zero_age_base: [0; 2],
            position_divisor: [0; 14],
            names: [0; 22],
            quota: [0; 8],
            rows: take(0x9404, 14 * 41)?.to_vec(),
            slot_column: [0; 21],
        };
        t.term.copy_from_slice(take(0x1313, 5)?);
        t.age_base.copy_from_slice(take(0x1312, 2)?);
        t.rating_base.copy_from_slice(take(0x12CE, 2)?);
        t.zero_age_base.copy_from_slice(take(0x12DE, 2)?);
        t.position_divisor.copy_from_slice(take(0x12CF, 14)?);
        t.names.copy_from_slice(take(0x12E2, 22)?);
        t.quota.copy_from_slice(take(0x370, 8)?);
        t.slot_column.copy_from_slice(take(0x0D84, 21)?);
        Some(t)
    }

    /// [confirmed: F187 item 2.2] the position byte of slot `k` (1..=20) of a club of formation `row`.
    pub fn position(&self, row: usize, k: usize) -> u8 {
        let column = if k < 14 {
            k
        } else {
            usize::from(self.slot_column[k])
        };
        self.rows[14 * row + column]
    }
}

fn p8(id: usize, field: usize) -> usize {
    8 * id + field
}

fn p15(id: usize, field: usize) -> usize {
    15 * id + field
}

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

/// [confirmed: F172 item 2, `1B55:5284`] the rating after the age penalty, from age `a`, `r` and base `b`.
pub fn rating_after_age(a: u8, r: u8, b: u8) -> u8 {
    let (a, r) = (i32::from(a), i32::from(r));
    if r <= a && a <= r + 3 {
        return b;
    }
    let t = if a > r + 3 {
        (a - (r + 3)).min(15)
    } else {
        ((r - a) >> 1).min(15)
    };
    ((u32::from(b) * (16 - t as u32)) >> 4) as u8
}

/// [confirmed: F187 item 2.9, `1B55:6557` 65B0-669C] the contract term by the age against `r`.
pub fn contract_term(
    rng: &mut GameRng,
    image: &mut (impl onenil_engine::rng::SeedImage + ?Sized),
    t: &Tables,
    age: u8,
    r: u8,
) -> u8 {
    let (a, r) = (u16::from(age), u16::from(r));
    let term = |i: u16| t.term[usize::from(i)];
    if a > r + 2 {
        term(1)
    } else if a < 22 {
        term(rng.draw(image, 2, "1B55:65C4") + 2)
    } else if a < 25 {
        term(rng.draw(image, 3, "1B55:65FF") + 1)
    } else if a <= r || a == r + 1 {
        term(rng.draw(image, 2, "1B55:664E") + 1)
    } else {
        term(rng.draw(image, 4, "1B55:667D"))
    }
}

/// [confirmed: F187 item 5, `1B55:535B`] the rating window: `base + rb - ra`, raised to `age - 6`.
fn rating_window(
    rng: &mut GameRng,
    image: &mut (impl onenil_engine::rng::SeedImage + ?Sized),
    t: &Tables,
    kp: usize,
    age: u8,
) -> u8 {
    let ra = rng.draw(image, 3, "1B55:5378") as i32;
    let rb = rng.draw(image, 3, "1B55:5380") as i32;
    // [confirmed: F451 item 2] the byte is stored first (`& 0xFF`), the loop then raises it to `age - 6`
    let mut r = (i32::from(t.rating_base[kp]) + rb - ra) & 0xFF;
    while r + 6 < i32::from(age) {
        r += 1;
    }
    r as u8
}

/// [confirmed: F187 item 2.9, `1B55:6507`] the contract written into the player's records: `p15[0xC]`
/// the term, `p15[0xD] := 0`, `p15[9] := p8[4]`, bit 0 of `p15[0xB]` by `p8[4] > 0xB4`.
fn write_contract(world: &mut GuestWorld, id: usize, term: u8) {
    let rating = world.u8(Region::Players8, p8(id, 4));
    world.set_u8(Region::Players15, p15(id, 0xC), term);
    world.set_u8(Region::Players15, p15(id, 0xD), 0);
    world.set_u8(Region::Players15, p15(id, 9), rating);
    let bits = world.u8(Region::Players15, p15(id, 0xB));
    let bits = if rating > 0xB4 { bits | 1 } else { bits & !1 };
    world.set_u8(Region::Players15, p15(id, 0xB), bits);
}

/// [confirmed: F187 item 2.9, `1B55:6557`] a new contract for a player: the term by his age against `p8[2]`.
pub fn renew_contract(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, id: usize) {
    let age = world.u8(Region::Players8, p8(id, 1));
    let r = world.u8(Region::Players8, p8(id, 2));
    let term = contract_term(rng, world.image_mut(), t, age, r);
    write_contract(world, id, term);
}

/// [confirmed: F188 item 1, `1B55:5B7E`] the first empty record of the club's three id blocks, else
/// `random(0xDC0) - 1` scanning up (wrapping to 1 above 0xDC0); a draw of 1 gives id 0.
pub fn free_id(world: &mut GuestWorld, rng: &mut GameRng, club: usize) -> usize {
    let blocks = [0x3B, 0x3C, 0x3D].map(|f| usize::from(world.u8(Region::Clubs62, rec(club, f))));
    for b in blocks.into_iter().filter(|&b| b >= 1) {
        for k in 1..=20 {
            let id = 20 * (b - 1) + k;
            if world.u8(Region::Players8, p8(id, 0)) == 0 {
                return id;
            }
        }
    }
    let start = usize::from(rng.draw(world.image_mut(), 0xDC0, "1B55:5BFB")) - 1;
    let mut id = start;
    // [designed] one lap at most: the original loops for ever on a full table, which no game reaches
    for _ in 0..=0xDC0 {
        if world.u8(Region::Players8, p8(id, 0)) == 0 {
            return id;
        }
        id += 1;
        if id > 0xDC0 {
            id = 1;
        }
    }
    0
}

/// [confirmed: F188, F451 item 5, `1B55:6170`] a new player for `slot` (1..=20) of `club`, of `position`: `refill_records` and then `53FB`.
pub fn refill(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    club: usize,
    slot: usize,
    position: u8,
) -> Result<usize, Unported> {
    let id = refill_records(world, rng, t, club, slot, position);
    computer_team::bits_53fb(world, id as u16);
    Ok(id)
}

/// [confirmed: F188 items 1-6] everything of `6170` but its last step `53FB`: the id, the name class, the records and
/// the contract; the draws come from the game's running stream in the order of the finding.
pub fn refill_records(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    club: usize,
    slot: usize,
    position: u8,
) -> usize {
    let id = free_id(world, rng, club);
    // 5E5C: the name class
    let count = u16::from(t.names[0]);
    let class = t.names[usize::from(rng.draw(world.image_mut(), count, "1B55:5E6B"))];
    world.set_u8(Region::Initials, id, class);
    // 61A0-61D2: clear both records, place the id
    world.region_mut(Region::Players8)[p8(id, 0)..p8(id, 8)].fill(0);
    world.region_mut(Region::Players15)[p15(id, 0)..p15(id, 15)].fill(0);
    world.set_u16(Region::Clubs62, rec(club, 2 * slot - 2), id as u16);
    // 61E8-6258: the 8-byte record
    let kp = usize::from(position == 0);
    world.set_u8(Region::Players8, p8(id, 0), club as u8);
    world.set_u8(Region::Players8, p8(id, 7), position);
    world.set_u8(Region::Players8, p8(id, 6), position);
    let d5 = rng.draw(world.image_mut(), 16, "1B55:6203") as u8;
    world.set_u8(Region::Players8, p8(id, 5), d5);
    let a = rng.draw(world.image_mut(), 3, "1B55:6211") as i32;
    let b = rng.draw(world.image_mut(), 2, "1B55:6219") as i32;
    let age = (i32::from(t.age_base[kp]) + b - a) as u8;
    world.set_u8(Region::Players8, p8(id, 1), age);
    let r = rating_window(rng, world.image_mut(), t, kp, age);
    world.set_u8(Region::Players8, p8(id, 2), r);
    let rank = world.u8(Region::Clubs62, rec(club, 0x33));
    let base = 0xB0u8.wrapping_sub(rank).wrapping_add(0x50);
    world.set_u8(Region::Players8, p8(id, 3), base);
    world.set_u8(Region::Players8, p8(id, 4), rating_after_age(age, r, base));
    // 5C2F: fitness and its copies
    let f6 = rng.draw(world.image_mut(), 32, "1B55:5C4A") as u8;
    world.set_u8(Region::Players15, p15(id, 6), f6);
    let f7 = (rng.draw(world.image_mut(), 16, "1B55:5C58") + 8) as u8;
    world.set_u8(Region::Players15, p15(id, 7), f7);
    world.set_u8(Region::Players15, p15(id, 8), f7);
    renew_contract(world, rng, t, id);
    id
}

/// [confirmed: F189 item 3, `06E8:2D45`] does the club need a goalkeeper: the quota of its level is
/// above the nonzero slots whose player's byte `+7` is 0.
pub fn needs_goalkeeper(world: &GuestWorld, t: &Tables, club: usize) -> bool {
    let keepers = (0..20)
        .filter(|&k| {
            let id = usize::from(world.u16(Region::Clubs62, rec(club, 2 * k)));
            id != 0 && world.u8(Region::Players8, p8(id, 7)) == 0
        })
        .count();
    let level = usize::from(world.u8(Region::Clubs62, rec(club, 0x37)));
    usize::from(t.quota[level.min(7)]) > keepers
}

/// [confirmed: F189 item 4 (2E5B-2EB2), F200 item 6, F391 item 2, `0AB9:9882`] the reserve slot for the starter `id` in `slot`: `DS:D076` is cleared and, for each
/// slot from 12 to the squad size, set to that slot at the group (byte `+7`) of its player (the last wins), then `9882` picks. 0 when it finds none.
fn substitute(world: &GuestWorld, club: usize, slot: usize, id: usize) -> Result<usize, Unported> {
    let squad = computer_team::load_squad(world, club as u8).map_err(Unported::from)?;
    let size = usize::from(world.u8(Region::Clubs62, rec(club, 0x32))).min(20);
    let mut s = [0u16; 21];
    s[1..].copy_from_slice(&squad.slots);
    s[slot] = 0; // the leaver's word is zeroed (2DF7); his record stays readable
    let mut d = [0usize; computer_team::GROUPS];
    for k in 12..=size {
        let group = usize::from(squad.p8(s[k])[7]);
        if group < d.len() {
            d[group] = k;
        }
    }
    Ok(squad.find(&d, &s, id as u16))
}

/// [confirmed: F189 item 4, `06E8:2DC6` 2E43-2FA9] the squad closes over the leaver's slot (1-based).
/// `picked` is what `0AB9:9882` returns for a starter (0: the last filled slot from 12 up); the promoted
/// player takes the leaver's byte `+6` (`leaver_p6`). `None` when a starter has no substitute.
pub fn close_squad(
    world: &mut GuestWorld,
    club: usize,
    slot: usize,
    picked: usize,
    leaver_p6: u8,
) -> Option<()> {
    let size = usize::from(world.u8(Region::Clubs62, rec(club, 0x32)));
    let mut w: Vec<u16> = (0..20)
        .map(|k| world.u16(Region::Clubs62, rec(club, 2 * k)))
        .collect();
    w[slot - 1] = 0;
    let mut p = slot;
    if slot <= 11 {
        p = picked;
        if p == 0 {
            for k in 12..=size {
                if w[k - 1] != 0 {
                    p = k;
                }
            }
        }
        if p == 0 {
            return None;
        }
        let promoted = usize::from(w[p - 1]);
        world.set_u8(Region::Players8, p8(promoted, 6), leaver_p6);
        w.swap(slot - 1, p - 1);
    }
    if p > 11 && size > p {
        for k in p - 1..size - 1 {
            w[k] = w[k + 1];
        }
    }
    w[size - 1] = 0;
    for (k, word) in w.iter().enumerate() {
        world.set_u16(Region::Clubs62, rec(club, 2 * k), *word);
    }
    world.set_u8(Region::Clubs62, rec(club, 0x32), (size - 1) as u8);
    Some(())
}

/// [confirmed: F189 item 2, `06E8:2DC6` 2DFE-2E20] refill or close, the leaver's word already zero: a squad
/// under 14 is refilled; at 14 or more a player whose byte `+6` is not 0 is not, and a goalkeeper is when the
/// club needs one.
pub fn refills(world: &GuestWorld, t: &Tables, club: usize, leaver_p6: u8) -> bool {
    world.u8(Region::Clubs62, rec(club, 0x32)) < 14
        || (leaver_p6 == 0 && needs_goalkeeper(world, t, club))
}

/// [confirmed: F189, `06E8:2DC6`] a player has left `club`: a new player takes his slot (a squad under 14,
/// or a goalkeeper the club needs), or the squad closes up. A starter's closing needs `0AB9:9882`'s pick
/// (F189: `4E81` unread), which the week does not port here: that case stops as `Unported`.
pub fn leave(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    club: usize,
    id: usize,
) -> Result<(), Unported> {
    let Some(slot) =
        (1..=20).find(|&k| usize::from(world.u16(Region::Clubs62, rec(club, 2 * k - 2))) == id)
    else {
        return Ok(());
    };
    let p6 = world.u8(Region::Players8, p8(id, 6));
    world.set_u16(Region::Clubs62, rec(club, 2 * slot - 2), 0);
    if refills(world, t, club, p6) {
        refill(world, rng, t, club, slot, p6)?;
        return Ok(());
    }
    let picked = if slot <= 11 {
        world.set_u16(Region::Clubs62, rec(club, 2 * slot - 2), id as u16);
        let picked = substitute(world, club, slot, id)?;
        world.set_u16(Region::Clubs62, rec(club, 2 * slot - 2), 0);
        picked
    } else {
        0
    };
    close_squad(world, club, slot, picked, p6).ok_or(Unported(
        "06E8:2EC0 (a starter leaves and no reserve is left)",
    ))
}

/// One new game player's draws (`1B55:56E7` after the seed, then `5516`), as the finding orders them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    pub d5: u8,
    pub age: u8,
    pub r: u8,
    pub rating: u8,
    pub d6: u8,
    pub flagged: bool,
    pub term: u8,
    pub contract: u8,
    pub fitness: u8,
    pub w: u16,
    pub v: u16,
}

/// [confirmed: F187 item 2.1-2.12, `runs/T189` `generate`, `words_5516`] the draws of one player of id
/// `id`, keeper flag `kp`, on a squad of `n`; the generator is seeded with the id twice.
#[allow(clippy::too_many_arguments)]
pub fn generate(
    rng: &mut GameRng,
    image: &mut (impl onenil_engine::rng::SeedImage + ?Sized),
    t: &Tables,
    id: u16,
    kp: usize,
    age: u8,
    base: u8,
    n: u16,
    position: u8,
) -> Generated {
    rng.set_seed(image, id);
    let d5 = rng.draw(image, 16, "1B55:57BB") as u8;
    let mut age = age;
    if age == 0 {
        let r1 = rng.draw(image, 7, "1B55:57D0") as i32;
        let r2 = rng.draw(image, 7, "1B55:57D8") as i32;
        age = (r1 + i32::from(t.zero_age_base[kp]) - r2) as u8;
    }
    let r = rating_window(rng, image, t, kp, age);
    let rating = rating_after_age(age, r, base);
    let d6 = rng.draw(image, 32, "1B55:5887") as u8;
    let flagged = rng.draw(image, n, "1B55:58B1") == 1;
    let term = if flagged {
        0
    } else {
        contract_term(rng, image, t, age, r)
    };
    let contract = term.wrapping_sub(rng.draw(image, 0x39, "1B55:58EA") as u8);
    let fitness = if u16::from(age) > u16::from(r) + 4 {
        rng.draw(image, 25, "1B55:54EB") as u8
    } else {
        rng.draw(image, 32, "1B55:54FB") as u8
    };
    // 5516: seeded again
    rng.set_seed(image, id);
    let mut w: u32 = 0;
    for _ in 20..=u32::from(age) {
        if rng.draw(image, 2, "1B55:5575") == 1 {
            w += u32::from(rng.draw(image, 32, "1B55:5580"));
        }
    }
    let w = w as u16;
    let mut v = 0u16;
    if w > 0 {
        if position == 0 {
            let a = rng.draw(image, w >> 1, "1B55:55B2");
            let b = rng.draw(image, w, "1B55:55C0");
            v = w.wrapping_add(b).wrapping_sub(a);
        } else {
            let q = w / u16::from(t.position_divisor[usize::from(position)]);
            let a = rng.draw(image, q / 2, "1B55:560C");
            let b = rng.draw(image, q, "1B55:5615");
            let q = b.wrapping_add(q).wrapping_sub(a);
            if q > 0 && q < 0x8000 {
                v = q;
            }
        }
    }
    Generated {
        d5,
        age,
        r,
        rating,
        d6,
        flagged,
        term,
        contract,
        fitness,
        w,
        v,
    }
}

/// The synthetic tables of the differential (a formula both sides compute; no original byte): see
/// `tools/diff/T180.py`.
pub fn diff_tables() -> Tables {
    let mut t = Tables {
        term: [0; 5],
        age_base: [20, 23],
        rating_base: [25, 30],
        zero_age_base: [22, 27],
        position_divisor: [0; 14],
        names: [
            5, 65, 66, 67, 68, 69, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        quota: [2, 1, 1, 0, 1, 1, 2, 0],
        rows: vec![0; 14 * 41],
        slot_column: [0; 21],
    };
    for (i, v) in t.term.iter_mut().enumerate() {
        *v = (10 * (i + 1) + 3) as u8;
    }
    // `DS:12CF[0]` is also `DS:12CE[1]` (the tables overlap in the data segment)
    for (i, v) in t.position_divisor.iter_mut().enumerate() {
        *v = if i == 0 { 30 } else { (3 + i % 5) as u8 };
    }
    for (i, v) in t.rows.iter_mut().enumerate() {
        *v = ((i / 14) * 3 + (i % 14) * 7) as u8 % 13;
    }
    for (k, v) in t.slot_column.iter_mut().enumerate() {
        *v = ((k * 5) % 13 + 1) as u8;
    }
    t
}

fn nums(input: &str) -> Option<(&str, Vec<i64>)> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    let v = it.map(|x| x.parse().ok()).collect::<Option<Vec<i64>>>()?;
    Some((tag, v))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T180.py`). Tags:
/// `gen id kp age base n pos`, `free seed b1 b2 b3 k occupied..`, `leave level size p6 slot picked
/// w1..w20 p7_1..p7_20`, `rating age r base`.
pub fn diff(input: &str) -> Option<String> {
    let (tag, v) = nums(input)?;
    let t = diff_tables();
    match tag {
        "rating" if v.len() == 3 => {
            Some(rating_after_age(v[0] as u8, v[1] as u8, v[2] as u8).to_string())
        }
        "gen" if v.len() == 6 => {
            let mut rng = GameRng::at(0);
            let mut image = [0u8; 2];
            let g = generate(
                &mut rng,
                &mut image[..],
                &t,
                v[0] as u16,
                v[1] as usize,
                v[2] as u8,
                v[3] as u8,
                v[4] as u16,
                v[5] as u8,
            );
            Some(format!(
                "{} {} {} {} {} {} {} {} {} {} {}",
                g.d5,
                g.age,
                g.r,
                g.rating,
                g.d6,
                u8::from(g.flagged),
                g.term,
                g.contract,
                g.fitness,
                g.w,
                g.v
            ))
        }
        "free" if v.len() >= 5 => {
            let mut w = super::blank_world();
            let rng = &mut crate::guest_rng();
            rng.set_seed(w.image_mut(), v[0] as u16);
            for (i, b) in v[1..4].iter().enumerate() {
                w.set_u8(Region::Clubs62, 0x3B + i, *b as u8);
            }
            for occupied in &v[5..] {
                w.set_u8(Region::Players8, p8(*occupied as usize, 0), 1);
            }
            Some(free_id(&mut w, rng, 1).to_string())
        }
        "leave" if v.len() == 5 + 40 => {
            let mut w = super::blank_world();
            w.set_u8(Region::Clubs62, rec(1, 0x37), v[0] as u8);
            w.set_u8(Region::Clubs62, rec(1, 0x32), v[1] as u8);
            let (p6, slot, picked) = (v[2] as u8, v[3] as usize, v[4] as usize);
            for k in 0..20 {
                let id = v[5 + k] as usize;
                w.set_u16(Region::Clubs62, rec(1, 2 * k), id as u16);
                w.set_u8(Region::Players8, p8(id, 7), v[25 + k] as u8);
            }
            let id = usize::from(w.u16(Region::Clubs62, rec(1, 2 * slot - 2)));
            w.set_u16(Region::Clubs62, rec(1, 2 * slot - 2), 0);
            let _ = id;
            if refills(&w, &t, 1, p6) {
                return Some("refill".into());
            }
            if close_squad(&mut w, 1, slot, picked, p6).is_none() {
                return Some("none".into());
            }
            let words: Vec<String> = (0..20)
                .map(|k| w.u16(Region::Clubs62, rec(1, 2 * k)).to_string())
                .collect();
            Some(format!(
                "close {} {}",
                w.u8(Region::Clubs62, rec(1, 0x32)),
                words.join(" ")
            ))
        }
        _ => None,
    }
}
