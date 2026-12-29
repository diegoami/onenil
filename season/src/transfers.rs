//! [designed: T192] The human's transfers: the price, the bid's acceptance, the purchase's postings, the squad's bookkeeping and the
//! transfer log (F208, F209). Owner: T192.
//!
//! [confirmed: archaeology F208, `runs/T211`] the transfer value `1B55:485D` (the wage word at the index `age factor x base / 16`, times 1000), the
//! club's price (`01EF:0B1F`, `070C`, `49D7`, `342F`), the default bid, the keys, the acceptance (`01EF:07CC`: a computer club accepts a bid at or
//! above its price) and the purchase's postings (`R+0x32 += bid`); [confirmed: F209, `runs/T212`] the 18-byte log of `1B55:6350` (the newest first, 499
//! entries a manager), the arrival's slot and the seller's removal.
//!
//! [confirmed: F208 item 4, F326] **Sales**: the week's market pass (`06E8:3A1D`) offers a marked player of the human's club to a computer
//! club, `06E8:36EA` ([`sale`]). A bid on another human manager's player is a two-manager path (owner decision O5): it stops.
//! [designed] The tables (`DS:9828` to index 256, `DS:1274`, `DS:1284`) are read through `GuestWorld::ds` (T237).
use crate::week::market::{self, best_records};
use crate::week::new_players::{self, Tables as PlayerTables};
use crate::week::{managers, staff_ratings};
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T192";
/// The routine the first call reaches.
pub const ROUTINE: &str = "1B55:36EA";

const RECORD: usize = 0x5E;
/// [confirmed: F209 item 1] the log: 18-byte entries, 499 moved by a push, a block of 0x233A bytes a manager.
pub const ENTRY: usize = 18;
const BLOCK: usize = 0x233A;
const SHIFT: usize = 0x2316;
/// [confirmed: F208 item 2] the bid is kept within 0 ... 99,999,999.
pub const BID_MAX: i32 = 0x5F5E0FF;
const VALUE_UNIT: i32 = 1000;
const INDEX_CAP: i32 = 256;
const LEVEL_POINTS: i32 = 0x50;

/// The tables of the price (`DS` offsets in the comments).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    /// `DS:9828`: the words to the index 256 (257).
    pub words: Vec<u16>,
    /// `DS:1274`: the level adjustment, signed (16).
    pub adjustment: [i8; 16],
    /// `DS:1284`: the age limit of a full factor, outfield then goalkeeper (2).
    pub age_limit: [u8; 2],
    /// `DS:00EC + 4 key`: the bid steps of the keys 5 ... 12, signed longs (8).
    pub steps: [i32; 8],
}

impl Tables {
    /// Read the tables from the executable attached to the world; `None` without one.
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let raw = world.ds(0x9828, 2 * 257)?;
        let words = raw
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let mut t = Self {
            words,
            adjustment: [0; 16],
            age_limit: [0; 2],
            steps: [0; 8],
        };
        for (i, b) in world.ds(0x1274, 16)?.iter().enumerate() {
            t.adjustment[i] = *b as i8;
        }
        t.age_limit.copy_from_slice(world.ds(0x1284, 2)?);
        for key in 5..=12usize {
            let b = world.ds(0xEC + 4 * key, 4)?;
            t.steps[key - 5] = i32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        }
        Some(t)
    }
}

fn p8(id: usize, f: usize) -> usize {
    8 * id + f
}

fn p15(id: usize, f: usize) -> usize {
    15 * id + f
}

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

/// [confirmed: F208 item 1, `1B55:485D`] the transfer value from the (code, level, age, rating byte, goalkeeper, word2) of a player.
pub fn value(
    t: &Tables,
    code: i32,
    level: usize,
    age: i32,
    rating: i32,
    goalkeeper: bool,
    word2: i32,
) -> i32 {
    let limit = i32::from(t.age_limit[usize::from(goalkeeper)]);
    let factor = if limit >= age {
        16
    } else {
        (16 - (age - limit)).max(0)
    };
    let mut base = (code + i32::from(t.adjustment[level.min(15)])).max(0);
    if !goalkeeper && age <= rating + 2 {
        base += word2 / 10;
    }
    let index = (factor * base / 16).min(INDEX_CAP);
    i32::from(t.words[index as usize]) * VALUE_UNIT
}

/// [confirmed: F208 item 1] `485D(pid)` of a player as he stands, in the world.
pub fn transfer_value(world: &GuestWorld, t: &Tables, pid: usize, code: i32) -> i32 {
    let club = usize::from(world.u8(Region::Players8, p8(pid, 0)));
    let level = if club == 0 {
        0
    } else {
        usize::from(world.u8(Region::Clubs62, rec(club, 0x37)))
    };
    value(
        t,
        code,
        level,
        i32::from(world.u8(Region::Players8, p8(pid, 1))),
        i32::from(world.u8(Region::Players8, p8(pid, 2))),
        world.u8(Region::Players8, p8(pid, 7)) == 0,
        i32::from(world.u16(Region::Players15, p15(pid, 2))),
    )
}

/// [confirmed: F208 item 2, `1B55:49D7`] the code plus `random(6)` less `random(6)`, within 4 ... 255.
fn noisy_code(world: &mut GuestWorld, rng: &mut GameRng, code: i32) -> i32 {
    let r1 = rng.draw(world.image_mut(), 6, "1B55:49F4") as i32;
    let r2 = rng.draw(world.image_mut(), 6, "1B55:49FC") as i32;
    (code + r1 - r2).clamp(4, 255)
}

/// [confirmed: F208 item 2, `01EF:0B1F`, `070C`, `342F`] the price a computer club asks of the human manager `m`.
pub fn asking_price(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    m: usize,
    pid: usize,
) -> i32 {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    // [confirmed: F208 item 2, F204 items 1-2] the `place` of the rule is what `1B55:265B` answers, `0xB1 - rank + 0x10 - place`, not the place byte
    let place = i32::from(staff_ratings::value(world, club as u8));
    let code = i32::from(world.u8(Region::Players8, p8(pid, 4)));
    let used = if code - LEVEL_POINTS >= place {
        // 070C: min(255, 2 code - 0x50 - place), the difference read as an unsigned word, then drawn on
        let x = ((code + (code - LEVEL_POINTS) - place) & 0xFFFF).min(255);
        noisy_code(world, rng, x)
    } else {
        noisy_code(world, rng, code)
    };
    let price = transfer_value(world, t, pid, used);
    // 342F: four thirds for a player with mark 0
    if world.u8(Region::Players15, p15(pid, 0xD)) == 0 {
        (price.wrapping_mul(4)) / 3
    } else {
        price
    }
}

/// [confirmed: F208 item 2] the default bid: `485D` of the player as he is, no draw, no mark scaling.
pub fn default_bid(world: &GuestWorld, t: &Tables, pid: usize) -> i32 {
    transfer_value(
        world,
        t,
        pid,
        i32::from(world.u8(Region::Players8, p8(pid, 4))),
    )
}

/// [confirmed: F208 item 2 (0C4A-0CAE)] the keys 5 ... 12 add their step, the bid kept within 0 ... 99,999,999.
pub fn step_bid(t: &Tables, bid: i32, key: usize) -> i32 {
    bid.wrapping_add(t.steps[key - 5]).clamp(0, BID_MAX)
}

/// [confirmed: F208 item 3 (0841-0860)] a computer club accepts a bid at or above its price.
pub fn accepts(bid: i32, price: i32) -> bool {
    bid >= price
}

/// [confirmed: F208 items 2 and 3, F407 (T412: the Gould purchase replayed as machine code), `01EF:0B1F`, `0841`-`0858`] the computer club's answer to the
/// human manager `m`'s bid for `pid`: the bid is accepted when it is at or above the club's price (`01EF:0844`: `bid >= price`). The price is **drawn each time
/// the bid screen opens** (`49D7` then `485D` at `0B7F`: the code plus `random(6)` less `random(6)`; F407 saw 360,000 and then 350,000 for one player), and is the club
/// formula `070C` only where the branch `p8[4] - 0x50 >= place` is taken (not in the witnessed Gould state: `asking_price`).
pub fn answer(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    m: usize,
    pid: usize,
    bid: i32,
) -> bool {
    let price = asking_price(world, rng, t, m, pid);
    accepts(bid, price)
}

/// [confirmed: F209 item 2, `1B55:6350`] push a log entry for `pid` into manager `m`'s block: everything moves one place down (the oldest falls out),
/// the newest is written at entry 1; `amount` is the long the caller stores after the push at `+7`.
fn push_log(
    world: &mut GuestWorld,
    m: usize,
    pid: usize,
    club_arg: usize,
    other: usize,
    amount: i32,
) {
    let base = BLOCK * (m - 1);
    let manager_club = usize::from(world.u8(Region::HumanClubs, m - 1));
    let log = world.region_mut(Region::Dce2);
    log.copy_within(base..base + SHIFT, base + ENTRY);
    let class = world.u8(Region::Initials, pid);
    let age = world.u8(Region::Players8, p8(pid, 1));
    let position = world.u8(Region::Players8, p8(pid, 7));
    let w0 = world.u16(Region::Players15, p15(pid, 0));
    let w2 = world.u16(Region::Players15, p15(pid, 2));
    // the season is the byte +1 of the game record, stored as a word (`6424-643A`); the byte after it is not the season's
    let season = u16::from(world.u8(Region::State, 1));
    let week = world.u8(Region::State, 0);
    let e = base + ENTRY;
    world.set_u8(Region::Dce2, e, class);
    world.set_u16(Region::Dce2, e + 1, pid as u16);
    world.set_u8(Region::Dce2, e + 3, u8::from(manager_club == club_arg));
    world.set_u8(Region::Dce2, e + 4, other as u8);
    world.set_u8(Region::Dce2, e + 5, age);
    world.set_u8(Region::Dce2, e + 6, position);
    world.set_i32(Region::Dce2, e + 7, amount);
    world.set_u16(Region::Dce2, e + 0xB, w0);
    world.set_u16(Region::Dce2, e + 0xD, w2);
    world.set_u16(Region::Dce2, e + 0xF, season);
    world.set_u8(Region::Dce2, e + 0x11, week);
}

/// [confirmed: F209 item 5 (0D49-0D5F, 5CFB)] the squad is full when neither the club's list nor the manager's own list has a free slot.
pub fn squad_is_full(world: &GuestWorld, m: usize) -> bool {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    let club_free = (0..20).any(|k| world.u16(Region::Clubs62, rec(club, 2 * k)) == 0);
    let own_free = (1..=20).any(|s| world.u16(Region::State, 0x28 * m + 0x30 + 2 * (s - 1)) == 0);
    !club_free && !own_free
}

/// [confirmed: F208 item 3, F209 items 3 and 5, `01EF:07CC` 08A7-0A73] the purchase of `pid` from a computer club at `bid`, the contract signed
/// (the caller's `contract` is the contract screen `C0A3`, T191): the seller's best-player records and the log push, the pending purchases gain the bid,
/// the log's amount, the arrival in the first free slot (the club's list, else the manager's own), and the seller's squad (`2DC6`).
pub fn purchase(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    nt: &PlayerTables,
    m: usize,
    pid: usize,
    bid: i32,
) -> Result<(), Unported> {
    let seller = usize::from(world.u8(Region::Players8, p8(pid, 0)));
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    if seller == usize::from(world.u8(Region::HumanClubs, 1 - (m - 1).min(1)))
        && seller != club
        && seller != 0
    {
        return Err(Unported(
            "01EF:096D (a bid on the other human manager's player)",
        ));
    }
    let backup = world.clone();
    best_records(world, pid, seller);
    push_log(world, m, pid, seller, seller, bid);
    let at = RECORD * (m - 1) + 0x32;
    let v = world.i32(Region::Managers, at).wrapping_add(bid);
    world.set_i32(Region::Managers, at, v);
    // 09B2: the first free slot of the club's list, else of the manager's own list; 2CEA
    let slot = (0..20).find(|&k| world.u16(Region::Clubs62, rec(club, 2 * k)) == 0);
    match slot {
        Some(k) => world.set_u16(Region::Clubs62, rec(club, 2 * k), pid as u16),
        None => {
            if let Some(s) =
                (1..=20).find(|&s| world.u16(Region::State, 0x28 * m + 0x30 + 2 * (s - 1)) == 0)
            {
                world.set_u16(Region::State, 0x28 * m + 0x30 + 2 * (s - 1), pid as u16);
            }
        }
    }
    let size = world.u8(Region::Clubs62, rec(club, 0x32));
    world.set_u8(Region::Clubs62, rec(club, 0x32), size.wrapping_add(1));
    world.set_u8(Region::Players8, p8(pid, 0), club as u8);
    world.set_u16(Region::Players15, p15(pid, 0), 0);
    world.set_u16(Region::Players15, p15(pid, 2), 0);
    if let Err(stop) = new_players::leave(world, rng, nt, seller, pid) {
        *world = backup;
        return Err(stop);
    }
    Ok(())
}

/// [confirmed: F208 item 4, `06E8:35FB`] the offer a computer club makes for `pid`: `485D` with the code `49D7` draws; with a
/// contract left four thirds for mark 0 (`342F`), with none 110 %, 100 % or 90 % by `random(3)` (`DS:037A ..`).
pub fn offer(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    pid: usize,
) -> Result<i32, Unported> {
    let code = i32::from(world.u8(Region::Players8, p8(pid, 4)));
    let used = noisy_code(world, rng, code);
    let value = transfer_value(world, t, pid, used);
    if world.u8(Region::Players15, p15(pid, 0xC)) == 0 {
        let k = usize::from(rng.draw(world.image_mut(), 3, "06E8:3649"));
        let percent = world
            .ds(0x379 + k, 1)
            .ok_or(Unported("DS:037A (no 1-0.EXE attached)"))?[0];
        return Ok(value.wrapping_mul(i32::from(percent)) / 10);
    }
    Ok(if world.u8(Region::Players15, p15(pid, 0xD)) == 0 {
        value.wrapping_mul(4) / 3
    } else {
        value
    })
}

/// [confirmed: F208 item 4, F209 item 6, F326, `06E8:36EA`] the offer of `buyer` for a player of a human's club. [designed: owner
/// O11] the headless week answers **N** ([`crate::ask`]; a played week may answer Y, which sells): the player is kept, unless he has no contract left (any key then ends the screen and
/// the sale goes ahead) or the chairman overrules (`36B5`: the debt is beyond the overdraft facility). A sale: the seller's
/// best-player records and the log (`6447`), the arrival at the buyer (`3576`), his word zeroed in the seller's list (else in
/// the manager's own), the count lowered, the offer to the pending sales and into the log, and `p8[6] := p8[7]`. The squad is
/// not closed up (`2DC6` is not called). Returns whether he was sold.
pub fn sale(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    nt: &PlayerTables,
    pid: usize,
    buyer: usize,
) -> Result<bool, Unported> {
    let seller = usize::from(world.u8(Region::Players8, p8(pid, 0)));
    let m = if seller == usize::from(world.u8(Region::HumanClubs, 0)) {
        1
    } else {
        2
    };
    let contract = world.u8(Region::Players15, p15(pid, 0xC)) > 0;
    let amount = offer(world, rng, t, pid)?;
    // [designed: T202] the question: asked of the player, N in a headless week (O11)
    let question = crate::ask::Question::Offer {
        player: pid as u16,
        buyer: buyer as u8,
        amount,
        contract,
    };
    // [confirmed: F648 section 1] without a contract there is no question: whatever the key, he is sold
    let kept = if contract {
        !crate::ask::yes_or_no(question, true, world)
    } else {
        crate::ask::notice(question, world);
        false
    };
    if kept {
        if !managers::over_the_facility(world, m) {
            return Ok(false);
        }
        // [confirmed: F648 §1, `06E8:38DF`–`38EA`] A key dismisses the notice before the sale proceeds.
        crate::ask::notice(crate::ask::Question::ChairmanOverrules, world);
    }
    best_records(world, pid, seller);
    push_log(world, m, pid, seller, buyer, amount);
    market::join(world, rng, nt, pid, buyer);
    match (0..20).find(|&k| world.u16(Region::Clubs62, rec(seller, 2 * k)) == pid as u16) {
        Some(k) => world.set_u16(Region::Clubs62, rec(seller, 2 * k), 0),
        None => {
            // 399B: with no slot found the index is 0 and the word before the list is zeroed
            let at = (1..=20)
                .find(|&s| world.u16(Region::State, 0x28 * m + 0x30 + 2 * (s - 1)) == pid as u16)
                .unwrap_or(0);
            world.set_u16(Region::State, 0x28 * m + 0x2E + 2 * at, 0);
        }
    }
    let size = world.u8(Region::Clubs62, rec(seller, 0x32));
    world.set_u8(Region::Clubs62, rec(seller, 0x32), size.wrapping_sub(1));
    let at = RECORD * (m - 1) + 0x2A;
    let v = world.i32(Region::Managers, at).wrapping_add(amount);
    world.set_i32(Region::Managers, at, v);
    let p7 = world.u8(Region::Players8, p8(pid, 7));
    world.set_u8(Region::Players8, p8(pid, 6), p7);
    Ok(true)
}

/// The step's stop: the transfers are the human's actions (the bid screen, T201), not a step of the week.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T192.py`). Tags:
/// `value code level age rating gk word2`, `price code place r1 r2 mark level age rating gk word2` (the price with the draws as given),
/// `bid code level age rating gk word2 key`, `accept bid price`, `log n manager_club club other age pos w0 w2 season week amount ...`
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    let v: Vec<i64> = it.map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let t = diff_tables();
    match tag {
        "value" if v.len() == 6 => Some(
            value(
                &t,
                v[0] as i32,
                v[1] as usize,
                v[2] as i32,
                v[3] as i32,
                v[4] != 0,
                v[5] as i32,
            )
            .to_string(),
        ),
        "bid" if v.len() == 8 => {
            let b = value(
                &t,
                v[0] as i32,
                v[1] as usize,
                v[2] as i32,
                v[3] as i32,
                v[4] != 0,
                v[5] as i32,
            );
            Some(format!("{b} {}", step_bid(&t, b, v[7] as usize)))
        }
        "accept" if v.len() == 2 => Some(u8::from(accepts(v[0] as i32, v[1] as i32)).to_string()),
        "price" if v.len() == 10 => {
            let (code, place, r1, r2, mark) =
                (v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32, v[4]);
            let noisy = |c: i32| (c + r1 - r2).clamp(4, 255);
            let used = if code - LEVEL_POINTS >= place {
                noisy(((code + (code - LEVEL_POINTS) - place) & 0xFFFF).min(255))
            } else {
                noisy(code)
            };
            let price = value(
                &t,
                used,
                v[5] as usize,
                v[6] as i32,
                v[7] as i32,
                v[8] != 0,
                v[9] as i32,
            );
            Some(
                if mark == 0 {
                    price.wrapping_mul(4) / 3
                } else {
                    price
                }
                .to_string(),
            )
        }
        "log" if v.len() == 11 => {
            let mut w = crate::week::blank_world();
            w.set_u8(Region::HumanClubs, 0, v[1] as u8);
            for e in 0..v[0] as usize {
                w.set_u8(Region::Dce2, ENTRY * (e + 1) + 3, 7);
                w.set_u16(Region::Dce2, ENTRY * (e + 1) + 0xF, 1);
            }
            let pid = 9usize;
            w.set_u8(Region::Initials, pid, 66);
            w.set_u8(Region::Players8, p8(pid, 1), v[4] as u8);
            w.set_u8(Region::Players8, p8(pid, 7), v[5] as u8);
            w.set_u16(Region::Players15, p15(pid, 0), v[6] as u16);
            w.set_u16(Region::Players15, p15(pid, 2), v[7] as u16);
            w.set_u16(Region::State, 1, v[8] as u16);
            // another field's byte, which the entry must not take
            w.set_u8(Region::State, 2, 7);
            w.set_u8(Region::State, 0, v[9] as u8);
            push_log(&mut w, 1, pid, v[2] as usize, v[3] as usize, v[10] as i32);
            let log = w.region(Region::Dce2);
            let used = (0..=500usize)
                .filter(|e| log[ENTRY * e + 0xF] | log[ENTRY * e + 0x10] != 0)
                .count();
            Some(format!(
                "{} {}",
                used,
                log[ENTRY..2 * ENTRY]
                    .iter()
                    .map(|b| b.to_string())
                    .collect::<Vec<_>>()
                    .join(".")
            ))
        }
        _ => None,
    }
}

/// The synthetic tables of the differential (no original byte): `words[i] = i * 3 + i * i / 50`, the level adjustment `(l * 5) mod 11 - 5`,
/// the age limits 27 and 30, the bid steps `+/- 7, 700, 7000, 70000`.
pub fn diff_tables() -> Tables {
    let words = (0..257u32).map(|i| (i * 3 + i * i / 50) as u16).collect();
    let mut adjustment = [0i8; 16];
    for (l, a) in adjustment.iter_mut().enumerate() {
        *a = ((l * 5) % 11) as i8 - 5;
    }
    Tables {
        words,
        adjustment,
        age_limit: [27, 30],
        steps: [7, -7, 700, -700, 7000, -7000, 70_000, -70_000],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logs_season_is_one_byte_of_the_game_record() {
        let mut w = crate::week::blank_world();
        w.set_u8(Region::HumanClubs, 0, 1);
        w.set_u8(Region::State, 0, 9);
        w.set_u8(Region::State, 1, 2);
        w.set_u8(Region::State, 2, 7);
        push_log(&mut w, 1, 5, 1, 1, 100);
        let log = w.region(Region::Dce2);
        assert_eq!(&log[ENTRY + 0xF..2 * ENTRY], &[2, 0, 9]);
    }
}
