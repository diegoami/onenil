//! [designed: T181] The managers' weekly checks: debt (`1B55:36B5`), the board (`01EF:29CE`) and the job offers
//! (`01EF:3A66`). Owner: T181.
//!
//! [confirmed: archaeology F204 item 3, F208 item 4, `runs/T211` `over_the_facility`] `1B55:36B5(m)` is true when manager
//! `m` has a club and his balance (`1B55:3673`: the funds less the pending purchases and contracts plus the pending sales)
//! is negative with a size above the club's overdraft facility (`1B55:364E`, twice its value).
//!
//! [confirmed: `static/1-0-exe/week.md` item 8, F322] the week's step 8 asks it for both managers and, over the limit, runs
//! the forced sale `1B55:378A`: every player over 17 with a contract left, in the club's squad and in the manager's second
//! list, is marked for sale. It draws nothing and asks nothing; its line ("transfer-listed", Escape) is a screen.
//!
//! [confirmed: archaeology F320, `01EF:29CE` and `1B55:26BD`] step 10 runs the board for both managers. It does nothing with
//! the game record's byte `0xF3` 0 or without a club. Below 20 it counts the weeks in the manager's counter; then, in the
//! entry's week, it takes the expectation; in week 58 it dismisses a manager whose entry is above the expectation plus 5 at a
//! club of skill above 3 (`01EF:291E`, `week::leave`).
//!
//! [confirmed: archaeology F316, `01EF:3A66`; F271 `3622`; F255 item 3 `6C6B`] step 11 runs the job offers: a pending offer
//! is answered and cleared; else, while the week is below `0x37`, a manager without a club draws `random(5)`, and from week 7
//! every manager draws `random(0xD0 - class)`; a success picks a club by a random start among the 80 entries of the table order.
//!
//! [derived: archaeology `runtime/emul/match.py`, the week oracles press `n` at every `(Y/N)` question; O11 is the same key for
//! the transfer question] The headless week answers **N** to the job offer's question (`01EF:3A21`): the byte clears. A yes is
//! the move `01EF:38C0` (F255; `menu::job::take_job`, T257). [designed: owner O12] a headless week answers N.
//! [confirmed: F625, archaeology ae1fc87d] A newly stored nonzero offer announces itself at `39F7` and waits for Escape.
use super::finance;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// The task that ports this file.
pub const OWNER: &str = "T181";
/// The routine the first call reaches.
pub const ROUTINE: &str = "1B55:36B5";

const RECORD: usize = 0x5E;

/// [confirmed: F208 item 4, `1B55:3673`] the balance of manager `m`: `funds - pending bought - pending contracts + pending sold`.
pub fn balance(world: &GuestWorld, m: usize) -> i32 {
    let at = RECORD * (m - 1);
    let f = |field: usize| world.i32(Region::Managers, at + field);
    f(0x52)
        .wrapping_sub(f(0x32))
        .wrapping_sub(f(0x3A))
        .wrapping_add(f(0x2A))
}

/// [confirmed: F204, F208 item 4, `1B55:36B5`] the debt test.
pub fn over_the_facility(world: &GuestWorld, m: usize) -> bool {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    if club == 0 {
        return false;
    }
    let balance = balance(world, m);
    balance < 0 && i64::from(balance).abs() > i64::from(finance::overdraft_facility(world, club))
}

/// [confirmed: F322 items 2 and 3, `1B55:378A` with its worker `3714`] the forced sale of manager `m`: over the club's 20
/// words and then the second list's 20 (`D7D2 + 0x28 m + 0x30`), an empty word skipped, a player above 17 with a contract
/// left and no mark 2 gets the mark 2 (`p15[0xD]`). Whether anyone was newly marked, which is when the notice is shown.
pub fn forced_sale(world: &mut GuestWorld, m: usize) -> bool {
    let mut listed = false;
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    let squad: [u16; 20] =
        std::array::from_fn(|k| world.u16(Region::Clubs62, 62 * (club - 1) + 2 * k));
    let second: [u16; 20] =
        std::array::from_fn(|k| world.u16(Region::State, 0x28 * m + 0x30 + 2 * k));
    for id in squad.into_iter().chain(second).map(usize::from) {
        if id != 0
            && world.u8(Region::Players8, 8 * id + 1) > 17
            && world.u8(Region::Players15, 15 * id + 0xC) != 0
        {
            listed |= world.u8(Region::Players15, 15 * id + 0xD) != 2;
            world.set_u8(Region::Players15, 15 * id + 0xD, 2);
        }
    }
    listed
}

/// Step 8: the debt test for both managers; over the limit the forced sale.
pub fn run(world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    for m in 1..=2 {
        if over_the_facility(world, m) && forced_sale(world, m) {
            crate::ask::notice(crate::ask::Question::Debt { manager: m as u8 }, world);
        }
    }
    Ok(())
}

// ---- the board (01EF:29CE) ----

/// [confirmed: F320 item 1, `1B55:26BD`] the expectation of `club`: `0x11 - skill + DS:101C[x]`, `x` the team record's byte
/// `+0x37` read as a signed byte.
pub fn expectation(world: &GuestWorld, club: usize) -> Result<u16, Unported> {
    let rec = 62 * (club - 1);
    let skill = u16::from(world.u8(Region::Clubs62, rec + 0x36));
    let x = world.u8(Region::Clubs62, rec + 0x37) as i8;
    let at = (0x101C_i32 + i32::from(x)) as usize;
    let add = world
        .ds(at, 1)
        .map(|b| u16::from(b[0]))
        .ok_or(Unported("DS:101C (no 1-0.EXE attached)"))?;
    Ok(0x11_u16.wrapping_sub(skill).wrapping_add(add))
}

/// [designed] a byte past the ids a game can give: not given here.
const UNSETTLED: Unported = Unported("01EF:2A94 (a byte of the data segment that is not settled)");

/// [confirmed: archaeology T712] the far pointers of the range, each by its first id and its segment less the address the
/// program is loaded at; the segments are allocated once, as the program starts.
const POINTERS: [(usize, u16); 11] = [
    (3, 0x65E0),
    (7, 0x664F),
    (11, 0x6849),
    (15, 0x6855),
    (19, 0x6950),
    (23, 0x6C00),
    (27, 0x6C3F),
    (35, 0x6C7E),
    (41, 0x6C9B),
    (163, 0x3C1C),
    (167, 0x3D16),
];

/// [confirmed: archaeology F629 (T634), T712] the byte `DS:DCB9 + id` as it stands after `291E`, for every person id a
/// game can give (the club chosen at its start, 1 to 176): the held clubs, the header, the division names from the game's
/// own blocks, the far pointers, and the cells fixed by then. `flag` is `DS:DD56` (0 in a fresh program, 1 after a result
/// screen). [designed] the segments are those of the one load base the game takes.
pub fn dismissal_byte(world: &GuestWorld, id: usize, flag: u8) -> Result<u8, Unported> {
    if let Some(&(first, segment)) = POINTERS
        .iter()
        .find(|&&(first, _)| (first..first + 4).contains(&id))
    {
        // the offset is 8, but 0 for `DCCC`, `DD5C` and `DD60`
        let offset: u16 = if matches!(first, 19 | 163 | 167) {
            0
        } else {
            8
        };
        let segment = crate::week::generated::LOAD_BASE.wrapping_add(segment);
        let [a, b] = offset.to_le_bytes();
        let [c, d] = segment.to_le_bytes();
        return Ok([a, b, c, d][id - first]);
    }
    Ok(match id {
        1 | 2 => world.u8(Region::HumanClubs, id - 1),
        31 => world.u8(Region::HeaderByte, 0),
        33 | 34 => world.u8(Region::HeaderYear, id - 33),
        39 => world.u8(Region::Dce0, 0),
        45..=156 => world.league_region(LeagueRegion::DivisionNames)[id - 45],
        157 => flag,
        // the screen buffers' offsets, the video segment B800
        159..=161 | 353..=355 | 357..=359 | 361 | 362 => 0,
        162 | 356 | 360 => 0xB8,
        // the printers' colour word: `291E` prints the surname last, in a human's club's colour
        171 => 15,
        172 => 0,
        365 => 0x6C,
        367 => 0x40,
        366 | 368 => 0,
        375 => 20,
        457 => 0x81,
        458 => 7,
        459 => 0x1C,
        460 => 0xA5,
        // cleared at boot and written by nothing, and the queue's cells with nothing typed ahead
        32 | 40 | 158 | 173..=332 | 352 | 369..=374 | 396..=456 | 467..=470 | 582 => 0,
        589 | 590 | 672..=802 | 885..=966 => 0,
        _ => return Err(UNSETTLED),
    })
}

/// [confirmed: F320 item 2.3, F629, `01EF:2A7F`-`2AAC`] `29CE(m)` with its dismissal: `291E` (`week::leave`), then the rating
/// byte of the staff entry indexed by the byte at `DS:DCB9 +` the manager's person id becomes its half plus one. (The
/// original indexes by the person id where the manager's slot was surely meant: reproduced.)
pub fn board(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    m: usize,
    flag: u8,
) -> Result<(), Unported> {
    if !verdict(world, m)? {
        return Ok(());
    }
    crate::week::leave::leaving(world, rng, m)?;
    let manager = usize::from(world.u16(Region::State, 3 + 2 * m));
    let at = 4 * usize::from(dismissal_byte(world, manager, flag)?) + 2;
    let class = world.u8(Region::Dcc8, at);
    world.set_u8(Region::Dcc8, at, (class >> 1).wrapping_add(1));
    Ok(())
}

/// [confirmed: F320 item 2, `01EF:29CE(m)`] the board's look at manager `m` (1 or 2): the counter, the expectation, and in
/// week 58 whether the manager is dismissed.
pub fn verdict(world: &mut GuestWorld, m: usize) -> Result<bool, Unported> {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    if world.u8(Region::State, 0xF3) == 0 || club == 0 {
        return Ok(false);
    }
    let entry = 0x18 + 3 * m;
    let counter = world.u8(Region::State, entry + 1);
    if counter < 0x14 {
        world.set_u8(Region::State, entry + 1, counter + 1);
        return Ok(false);
    }
    let week = world.u8(Region::State, 0);
    if week == world.u8(Region::State, entry + 2) {
        let v = expectation(world, club)?;
        world.set_u8(Region::State, entry, v as u8);
        return Ok(false);
    }
    if week != 0x3A {
        return Ok(false);
    }
    let v = expectation(world, club)?.wrapping_add(5) as i16;
    let held = i16::from(world.u8(Region::State, entry));
    if held <= v || world.u8(Region::Clubs62, 62 * (club - 1) + 0x36) <= 3 {
        return Ok(false);
    }
    Ok(true)
}

// ---- the job offers (01EF:3A66) ----

/// [confirmed: F255 item 3, `1B55:6C6B(w, club)`] would `club` take the staff entry `w`? Not the applicant's own club, a skill
/// above 3, the present manager rated below `max(the applicant's rating, 32)`, and not a human's club.
pub fn would_take(world: &GuestWorld, w: usize, club: usize) -> Result<bool, Unported> {
    if club == 0 {
        return Err(Unported("1B55:6C6B (club 0: the record before the first)"));
    }
    let rec = 62 * (club - 1);
    if usize::from(world.u8(Region::Dcc8, 4 * w + 1)) == club
        || world.u8(Region::Clubs62, rec + 0x36) <= 3
    {
        return Ok(false);
    }
    let need = world.u8(Region::Dcc8, 4 * w + 2).max(32);
    let present = usize::from(world.u16(Region::Clubs62, rec + 0x28));
    if world.u8(Region::Dcc8, 4 * present + 2) >= need {
        return Ok(false);
    }
    let human = (0..2).any(|k| usize::from(world.u8(Region::HumanClubs, k)) == club);
    Ok(!human)
}

/// [confirmed: F271 item 1, `01EF:3622(i)`] a club by a random start among the 80 entries of the table order (`DS:D7D5 +
/// cur`), or 0 when none takes the manager. `random(0x50)` is 1 .. 80 (`24BC:0CDC`).
fn pick(world: &mut GuestWorld, rng: &mut GameRng, i: usize) -> Result<u8, Unported> {
    let start = usize::from(rng.draw(world.image_mut(), 0x50, "01EF:3632"));
    let w = usize::from(world.u16(Region::State, 3 + 2 * i));
    let mut cur = start;
    loop {
        let club = world.u8(Region::TableOrder, cur - 1);
        if would_take(world, w, usize::from(club))? {
            return Ok(club);
        }
        cur = if cur < 0x50 { cur + 1 } else { 1 };
        if cur == start {
            return Ok(0);
        }
    }
}

/// [confirmed: F316, `01EF:3A66`] step 11: the job offers to the human managers (at most two).
pub fn jobs(world: &mut GuestWorld, rng: &mut GameRng) -> Result<(), Unported> {
    let n = usize::from(world.u8(Region::State, 3)).min(2);
    for i in 1..=n {
        if world.u8(Region::State, 0x18 + i) != 0 {
            // the question `3A21`: N in the headless week; a yes is the move `38C0`
            let club = world.u8(Region::State, 0x18 + i);
            let question = crate::ask::Question::Job {
                manager: i as u8,
                club,
            };
            // [confirmed: F625] only `Y` and `N` answer it: Escape and Return are ignored
            if crate::ask::yes_or_no(question, false, world) {
                crate::menu::job::take_job(world, rng, i, club)?;
            }
            world.set_u8(Region::State, 0x18 + i, 0);
            continue;
        }
        let week = world.u8(Region::State, 0);
        if week >= 0x37 {
            continue;
        }
        let mut offered = world.u8(Region::HumanClubs, i - 1) == 0
            && rng.chance(world.image_mut(), 5, "01EF:3AEA");
        if !offered {
            if week <= 6 {
                continue;
            }
            let w = usize::from(world.u16(Region::State, 3 + 2 * i));
            let class = u16::from(world.u8(Region::Dcc8, 4 * w + 2));
            offered = rng.chance(world.image_mut(), 0xD0_u16.wrapping_sub(class), "01EF:3B21");
        }
        if offered {
            let club = pick(world, rng, i)?;
            world.set_u8(Region::State, 0x18 + i, club);
            // [confirmed: F625, archaeology ae1fc87d] 3B41–3B4C announces an offer after storing its nonzero club.
            if club != 0 {
                crate::ask::notice(
                    crate::ask::Question::JobAnnouncement {
                        manager: i as u8,
                        club,
                    },
                    world,
                );
            }
        }
    }
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`, `tools/diff/T181.py`).
///
/// `sale m salt` answers an FNV of the marks of the players 0 ... 299; the words, ages, contracts and marks follow the
/// formulas the spec shares.
/// `board m week switch e0 e1 e2 club skill x` answers the three entry bytes, or `leave`.
/// `jobs seed salt n week h1 h2 offer1 offer2 w1 w2` answers `offer1 offer2 seed`; the clubs, staff and table order
/// follow the formulas the spec shares. The table `DS:0F9C ... 109B` is the synthetic `7 i mod 23`.
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    let v: Vec<u32> = it.map(|t| t.parse().ok()).collect::<Option<_>>()?;
    let table: Vec<u8> = (0..256u32).map(|i| (7 * i % 23) as u8).collect();
    let exe = onenil_campaign::exe::Exe::synthetic(&[(0x0F9C, &table)]);
    let mut w = super::blank_world().with_exe(std::sync::Arc::new(exe));
    match tag {
        "sale" if v.len() == 2 => {
            let (m, salt) = (v[0] as usize, v[1]);
            let club = 7;
            w.set_u8(Region::HumanClubs, m - 1, club);
            let word = |k: u32| {
                if (k + salt) % 7 == 0 {
                    0
                } else {
                    ((k * salt + 3) % 300) as u16
                }
            };
            for k in 0..20u32 {
                let at = 62 * (usize::from(club) - 1) + 2 * k as usize;
                w.set_u16(Region::Clubs62, at, word(k));
                w.set_u16(
                    Region::State,
                    0x28 * m + 0x30 + 2 * k as usize,
                    word(k + 20),
                );
            }
            for id in 0..300u32 {
                let i = id as usize;
                w.set_u8(Region::Players8, 8 * i + 1, ((id * salt) % 40) as u8);
                w.set_u8(Region::Players15, 15 * i + 0xC, ((id * 7 + salt) % 3) as u8);
                w.set_u8(Region::Players15, 15 * i + 0xD, ((id + salt) % 4) as u8);
            }
            forced_sale(&mut w, m);
            let mut hash = 0x811C_9DC5u32;
            for i in 0..300usize {
                let mark = w.u8(Region::Players15, 15 * i + 0xD);
                hash = (hash ^ u32::from(mark)).wrapping_mul(0x0100_0193);
            }
            Some(hash.to_string())
        }
        "board" if v.len() == 9 => {
            let (m, club) = (v[0] as usize, v[6] as usize);
            w.set_u8(Region::State, 0, v[1] as u8);
            w.set_u8(Region::State, 0xF3, v[2] as u8);
            for k in 0..3 {
                w.set_u8(Region::State, 0x18 + 3 * m + k, v[3 + k] as u8);
            }
            w.set_u8(Region::HumanClubs, m - 1, club as u8);
            if club != 0 {
                w.set_u8(Region::Clubs62, 62 * (club - 1) + 0x36, v[7] as u8);
                w.set_u8(Region::Clubs62, 62 * (club - 1) + 0x37, v[8] as u8);
            }
            Some(match verdict(&mut w, m) {
                Ok(true) => "leave".into(),
                Err(e) => e.0.into(),
                Ok(false) => (0..3)
                    .map(|k| w.u8(Region::State, 0x18 + 3 * m + k).to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
            })
        }
        "jobs" if v.len() == 10 => {
            let salt = v[1];
            for k in 0..176u32 {
                w.set_u8(
                    Region::TableOrder,
                    k as usize,
                    (1 + (k * salt + 7) % 176) as u8,
                );
            }
            for c in 1..=176u32 {
                let at = 62 * (c as usize - 1);
                w.set_u8(Region::Clubs62, at + 0x36, ((c * salt) % 8) as u8);
                w.set_u16(
                    Region::Clubs62,
                    at + 0x28,
                    ((c * 5 + salt) % 1000 + 1) as u16,
                );
            }
            for s in 0..1001u32 {
                w.set_u8(Region::Dcc8, 4 * s as usize + 1, ((s * salt) % 177) as u8);
                w.set_u8(
                    Region::Dcc8,
                    4 * s as usize + 2,
                    ((s * 37 + salt) % 256) as u8,
                );
            }
            w.set_u16(Region::Seed, 0, v[0] as u16);
            w.set_u8(Region::State, 3, v[2] as u8);
            w.set_u8(Region::State, 0, v[3] as u8);
            for k in 0..2 {
                w.set_u8(Region::HumanClubs, k, v[4 + k] as u8);
                w.set_u8(Region::State, 0x19 + k, v[6 + k] as u8);
                w.set_u16(Region::State, 5 + 2 * k, v[8 + k] as u16);
            }
            let mut rng = crate::guest_rng();
            jobs(&mut w, &mut rng).ok()?;
            Some(format!(
                "{} {} {}",
                w.u8(Region::State, 0x19),
                w.u8(Region::State, 0x1A),
                w.u16(Region::Seed, 0)
            ))
        }
        _ => None,
    }
}
