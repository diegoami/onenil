//! [designed: T176] The weekly statement of every human manager (`06E8:067E`): the finance step of
//! the week. Owner: T176.
//!
//! [confirmed: archaeology F201, `runs/T204`] the loop over the human managers, the eight expense and
//! seven income rows, TOTAL IN / TOTAL OUT, the interest on an overdraft beyond 660 from the funds at
//! the start of the week, the funds moved by the difference, and the week's pending postings moved to
//! their printed rows. [confirmed: F129] the staff row; [confirmed: F203, `runs/T206`] the player
//! salaries and the win bonus; [confirmed: F204, `runs/T207`] the sundries and the directors' hand-out.
//!
//! Rows that are not this task's (`0596` sponsorship, `0278` TV and radio, `04DB` ground
//! maintenance, `051B` the season-end hand-out: T177) run through a hook between the staff row and
//! `0380`, in the original's order; `run` passes `income::weekly_rows` (T177).
//!
//! [designed] The two tables the rules read are the executable's own data (the wage table `DS:9828`,
//! 256 words; the staff role table `DS:02DC`): original bytes, never in git (CLAUDE.md rule 14).
//! `WageTables::from_world` reads them through `GuestWorld::ds` from the player's own `1-0.EXE`
//! (T237, the owner's decision of 2026-12-19); `run_with` takes them as a value.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T176";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:067E";

/// One manager's record in the managers' block, `0x5E` bytes (F201 item 1).
const RECORD: usize = 0x5E;
// [confirmed: F201 items 3-6] the record's fields (dwords unless noted).
const STAFF: usize = 0x04; // a word
const TV: usize = 0x06;
const RADIO: usize = 0x0A;
const SPONSOR: usize = 0x0E;
const DIRECTORS: usize = 0x12;
const SUNDRIES: usize = 0x16;
const PENDING_GATE: usize = 0x1A;
const GATE: usize = 0x1E;
const PENDING_PRIZE: usize = 0x22;
const PRIZE: usize = 0x26;
const PENDING_SOLD: usize = 0x2A;
const SOLD: usize = 0x2E;
const PENDING_BOUGHT: usize = 0x32;
const BOUGHT: usize = 0x36;
const PENDING_CONTRACTS: usize = 0x3A;
const CONTRACTS: usize = 0x3E;
const INTEREST: usize = 0x42;
const GROUND: usize = 0x46;
const SALARIES: usize = 0x4A;
const BONUSES: usize = 0x4E;
const FUNDS: usize = 0x52;
const TOTAL_IN: usize = 0x56;
const TOTAL_OUT: usize = 0x5A;

/// [confirmed: F201 item 4] the income rows summed into TOTAL IN.
const IN_ROWS: [usize; 7] = [
    PENDING_GATE,
    PENDING_PRIZE,
    TV,
    RADIO,
    SPONSOR,
    PENDING_SOLD,
    DIRECTORS,
];
/// [confirmed: F201 item 4] the expense rows summed into TOTAL OUT (the staff word is zero-extended).
const OUT_ROWS: [usize; 7] = [
    INTEREST,
    PENDING_BOUGHT,
    PENDING_CONTRACTS,
    SUNDRIES,
    GROUND,
    SALARIES,
    BONUSES,
];
/// [confirmed: F201 item 6] `0657(dest, src)`: `*dest := *src; *src := 0`.
const MOVES: [(usize, usize); 5] = [
    (GATE, PENDING_GATE),
    (PRIZE, PENDING_PRIZE),
    (SOLD, PENDING_SOLD),
    (BOUGHT, PENDING_BOUGHT),
    (CONTRACTS, PENDING_CONTRACTS),
];

/// [confirmed: F201 item 5] the overdraft that charges interest, and its divisor.
const INTEREST_FLOOR: i32 = -660;
const INTEREST_DIVISOR: i32 = 660;
/// [confirmed: F204 item 4] the funds above which the excess is added to the sundries.
const FUNDS_CAP: i32 = 99_000_000;
/// [confirmed: F203 item 3] a win bonus is a fifth of the bill.
const BONUS_DIVISOR: i32 = 5;

/// The executable's two tables the statement reads (`DS:9828`, `DS:02DC`).
#[derive(Clone, PartialEq, Eq)]
pub struct WageTables {
    /// `DS:9828`: 256 words; a wage is twice the word at a player's wage code (F203 item 1).
    pub wage_words: [u16; 256],
    /// `DS:02DC`: the role table; index is a staff entry's role byte (F129; `06E8:01DF`).
    pub role_cost: [u8; 256],
}

impl std::fmt::Debug for WageTables {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WageTables{..}")
    }
}

impl WageTables {
    /// [designed: T237, rule 17] From the executable attached to the world (`GuestWorld::ds`): the wage
    /// table at `DS:9828` and the role table at `DS:02DC`. `None` without an executable.
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let words = world.ds(0x9828, 512)?;
        let roles = world.ds(0x2DC, 256)?;
        let mut wage_words = [0u16; 256];
        for (i, word) in wage_words.iter_mut().enumerate() {
            *word = u16::from_le_bytes([words[2 * i], words[2 * i + 1]]);
        }
        let mut role_cost = [0u8; 256];
        role_cost.copy_from_slice(roles);
        Some(Self {
            wage_words,
            role_cost,
        })
    }

    /// [confirmed: F203 item 1, `1B55:483C`] a wage: twice the word of the code, as a 16-bit value.
    pub fn wage(&self, code: u8) -> u16 {
        self.wage_words[usize::from(code)] << 1
    }
}

pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let tables = WageTables::from_world(world).ok_or(Unported("DS:9828 (no 1-0.EXE attached)"))?;
    run_with(world, rng, &tables, &mut super::income::weekly_rows)
}

fn dword(world: &GuestWorld, m: usize, field: usize) -> i32 {
    world.i32(Region::Managers, RECORD * (m - 1) + field)
}

fn set_dword(world: &mut GuestWorld, m: usize, field: usize, value: i32) {
    world.set_i32(Region::Managers, RECORD * (m - 1) + field, value);
}

fn trunc_div(a: i32, b: i32) -> i32 {
    a.wrapping_div(b)
}

/// The club of manager `m` (`DS:DCBA[m - 1]`), 0 for none.
fn club_of(world: &GuestWorld, m: usize) -> usize {
    usize::from(world.u8(Region::HumanClubs, m - 1))
}

fn club_word(world: &GuestWorld, club: usize, at: usize) -> u16 {
    world.u16(Region::Clubs62, 62 * (club - 1) + at)
}

/// [confirmed: F204 items 1-2] the place term inside `1B55:265B(club)`: the club record's byte `+0x36`, else byte 5 of the
/// 8-byte player entry of the club's first word. `265B` itself answers `0xB1 - rank + 0x10 - ` this (`staff_ratings::value`).
pub fn place_term(world: &GuestWorld, club: usize) -> i32 {
    let place = world.u8(Region::Clubs62, 62 * (club - 1) + 0x36);
    if place != 0 {
        return i32::from(place);
    }
    let first = usize::from(club_word(world, club, 0));
    i32::from(world.u8(Region::Players8, 8 * first + 5))
}

/// [confirmed: F204 item 1] `1B55:35F5(club)`: `trunc((rating + 0xB1 - rec[0x33] + 0x10 - place) / 2) * 10000`.
fn club_value(world: &GuestWorld, club: usize, rating: u8) -> i32 {
    let x = 0xB1 - i32::from(world.u8(Region::Clubs62, 62 * (club - 1) + 0x33)) + 0x10
        - place_term(world, club);
    trunc_div(i32::from(rating) + x, 2).wrapping_mul(10_000)
}

/// [confirmed: F204 item 3, `1B55:364E`] the overdraft facility of a club: twice its value (read by the debt test, T181).
pub fn overdraft_facility(world: &GuestWorld, club: usize) -> i32 {
    let chairman = usize::from(club_word(world, club, 0x30));
    let rating = world.u8(Region::Dcc8, 4 * chairman + 2);
    club_value(world, club, rating).wrapping_mul(2)
}

/// The calendar entry (kind, opponent, status byte) of a club's week (`DS:D7CA`, 3 bytes a week).
fn calendar(world: &GuestWorld, club: usize, week: u8) -> [u8; 3] {
    let at = (club - 1) * 174 + 3 * usize::from(week);
    let cal = world.region(Region::Clubs174);
    match at.checked_sub(3) {
        Some(at) if at + 3 <= cal.len() => [cal[at], cal[at + 1], cal[at + 2]],
        _ => [0; 3],
    }
}

/// [confirmed: F203 item 4, `1B55:1735`] did the club win the week: more goals than the opponent, or
/// the calendar's status nibble 8.
fn club_won(world: &GuestWorld, club: usize, week: u8) -> bool {
    let at = (club - 1) * 58 + usize::from(week);
    let byte = world
        .region(Region::Clubs58)
        .get(at.wrapping_sub(1))
        .copied()
        .unwrap_or(0);
    let (own, opponent) = (byte & 15, byte >> 4);
    own > opponent || calendar(world, club, week)[2] >> 4 == 8
}

/// [confirmed: F203 item 2, `06E8:0030`] the player bill of manager `m`, and (item 3) its win bonus.
fn wage_rows(world: &mut GuestWorld, tables: &WageTables, m: usize) {
    let club = club_of(world, m);
    let week = world.u8(Region::State, 0);
    let mut bill: u32 = 0;
    let mut add = |world: &GuestWorld, id: u16| {
        if id != 0 {
            let code = world.u8(Region::Players15, 15 * usize::from(id) + 9);
            bill = bill.wrapping_add(u32::from(tables.wage(code)));
        }
    };
    for k in 0..20 {
        add(world, club_word(world, club, 2 * k));
    }
    for slot in 1..=20 {
        add(world, world.u16(Region::State, 0x28 * m + 0x2E + 2 * slot));
    }
    set_dword(world, m, SALARIES, bill as i32);
    let [kind, opponent, _] = calendar(world, club, week);
    let paid = opponent != 0 && !matches!(kind, 1 | 2 | 9) && club_won(world, club, week);
    set_dword(
        world,
        m,
        BONUSES,
        if paid {
            trunc_div(bill as i32, BONUS_DIVISOR)
        } else {
            0
        },
    );
}

/// [confirmed: F129, `06E8:021A` / `06E8:01DF`] the staff row: the sum over the club's four staff slots
/// of the role table's byte times the staff entry's rating byte (16-bit products and sum).
fn staff_row(world: &mut GuestWorld, tables: &WageTables, m: usize) {
    let club = club_of(world, m);
    let mut sum: u16 = 0;
    for slot in 1..=4 {
        let id = usize::from(club_word(world, club, 0x28 + 2 * slot));
        let rating = u16::from(world.u8(Region::Dcc8, 4 * id + 2));
        let role = usize::from(world.u8(Region::Dcc8, 4 * id + 3));
        sum = sum.wrapping_add(u16::from(tables.role_cost[role]).wrapping_mul(rating));
    }
    world.set_u16(Region::Managers, RECORD * (m - 1) + STAFF, sum);
}

/// [confirmed: F204 item 4, `06E8:0380`] the directors' hand-out and the sundries.
fn sundries_rows(world: &mut GuestWorld, rng: &mut GameRng, m: usize) {
    let club = club_of(world, m);
    let week = world.u8(Region::State, 0);
    set_dword(world, m, DIRECTORS, 0);
    let [kind, opponent, _] = calendar(world, club, week);
    let chairman = usize::from(club_word(world, club, 0x30));
    let rating = world.u8(Region::Dcc8, 4 * chairman + 2);
    let value = club_value(world, club, rating);
    if opponent != 0 && !matches!(kind, 1 | 2) {
        let overdraft = value.wrapping_mul(2);
        set_dword(
            world,
            m,
            SUNDRIES,
            trunc_div(overdraft, 120).wrapping_sub(7000).max(500),
        );
    } else {
        set_dword(world, m, SUNDRIES, 0);
    }
    if chairman == 0 {
        return;
    }
    let funds = dword(world, m, FUNDS);
    if funds < 0 {
        let n = (0xB0u16.wrapping_sub(u16::from(rating)).wrapping_add(0x20)) >> 2;
        if rng.chance(world.image_mut(), n, "06E8:0488") {
            set_dword(world, m, DIRECTORS, trunc_div(value, 4));
            return;
        }
    }
    if funds > FUNDS_CAP {
        let sundries = dword(world, m, SUNDRIES);
        set_dword(world, m, SUNDRIES, sundries.wrapping_add(funds - FUNDS_CAP));
    }
}

/// [confirmed: F201 items 4-6, `06E8:0728-088E`] the totals, the interest, the funds and the moves.
fn settle(world: &mut GuestWorld, m: usize) {
    let funds = dword(world, m, FUNDS);
    let total_in = IN_ROWS
        .iter()
        .fold(0i32, |s, &f| s.wrapping_add(dword(world, m, f)));
    let interest = if funds >= INTEREST_FLOOR {
        0
    } else {
        trunc_div(funds.wrapping_abs(), INTEREST_DIVISOR)
    };
    set_dword(world, m, INTEREST, interest);
    let staff = i32::from(world.u16(Region::Managers, RECORD * (m - 1) + STAFF));
    let total_out = OUT_ROWS
        .iter()
        .fold(staff, |s, &f| s.wrapping_add(dword(world, m, f)));
    set_dword(world, m, TOTAL_IN, total_in);
    set_dword(world, m, TOTAL_OUT, total_out);
    set_dword(
        world,
        m,
        FUNDS,
        funds.wrapping_add(total_in).wrapping_sub(total_out),
    );
    for (dest, src) in MOVES {
        let value = dword(world, m, src);
        set_dword(world, m, dest, value);
        set_dword(world, m, src, 0);
    }
}

/// `06E8:067E`: the statement of every human manager. `rows` is the hook that runs `0596`, `0278` and
/// `04DB` of manager `m` (T177) after the staff row; the season's end (`051B`) belongs to it too.
pub fn run_with(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    tables: &WageTables,
    rows: &mut dyn FnMut(&mut GuestWorld, &mut GameRng, u8) -> Result<(), Unported>,
) -> Result<(), Unported> {
    let managers = usize::from(world.u8(Region::State, 3));
    for m in 1..=managers.min(2) {
        world.set_u8(Region::State, 4, m as u8);
        if club_of(world, m) == 0 {
            continue;
        }
        wage_rows(world, tables, m);
        staff_row(world, tables, m);
        rows(world, rng, m as u8)?;
        sundries_rows(world, rng, m);
        settle(world, m);
        // [confirmed: F490, F643; `06E8:0891`] the statement is shown, and leaving it counts off a week of stadium work
        if super::stadium::leave(world, m) == super::stadium::Left::Finished {
            let question = crate::ask::Question::StadiumReady { manager: m as u8 };
            crate::ask::notice(question, world);
        }
    }
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T176.py`): one payload line
/// of the spec's integers answers the statement fields of one manager's week.
pub fn diff(input: &str) -> Option<String> {
    let v: Vec<i64> = input
        .split_whitespace()
        .map(|t| t.parse().ok())
        .collect::<Option<_>>()?;
    if v.len() != DIFF_LEN {
        return None;
    }
    let (tables, mut world, mut rng) = diff_world(&v);
    run_with(&mut world, &mut rng, &tables, &mut |w, _, m| {
        // the T177 rows are state of the payload
        let m = usize::from(m);
        for (field, value) in [
            (TV, v[15]),
            (RADIO, v[16]),
            (SPONSOR, v[17]),
            (GROUND, v[18]),
        ] {
            set_dword(w, m, field, value as i32);
        }
        Ok(())
    })
    .ok()?;
    let fields = [
        STAFF,
        DIRECTORS,
        SUNDRIES,
        INTEREST,
        SALARIES,
        BONUSES,
        TOTAL_IN,
        TOTAL_OUT,
        FUNDS,
        GATE,
        PRIZE,
        SOLD,
        BOUGHT,
        CONTRACTS,
        PENDING_GATE,
        PENDING_PRIZE,
        PENDING_SOLD,
        PENDING_BOUGHT,
        PENDING_CONTRACTS,
    ];
    let mut out: Vec<String> = fields
        .iter()
        .map(|&f| {
            if f == STAFF {
                world.u16(Region::Managers, STAFF).to_string()
            } else {
                dword(&world, 1, f).to_string()
            }
        })
        .collect();
    out.push(rng.seed(world.image()).to_string());
    Some(out.join(" "))
}

/// The payload's length: `week kind opponent own opp status funds seed rec33 place`, five pending
/// postings, `tv radio sponsor ground`, four staff ids, ten (rating, role) entries, the forty
/// wage codes (256 is an empty word), and the first-team player's byte 5.
const DIFF_LEN: usize = 10 + 5 + 4 + 4 + 20 + 40 + 1;

/// The synthetic tables of the differential (designed here; no original byte): both sides compute
/// `wage_words[i] = min(19000, i + i * i / 7)` and `role_cost[r] = (7 r + 3) mod 256`.
pub fn diff_tables() -> WageTables {
    let mut tables = WageTables {
        wage_words: [0; 256],
        role_cost: [0; 256],
    };
    for i in 0..256usize {
        tables.wage_words[i] = (i + i * i / 7).min(19_000) as u16;
        tables.role_cost[i] = (7 * i + 3) as u8;
    }
    tables
}

fn diff_world(v: &[i64]) -> (WageTables, GuestWorld, GameRng) {
    let mut w = super::blank_world();
    let club = 1usize;
    let (week, kind, opponent, own, opp, status) =
        (v[0] as u8, v[1] as u8, v[2] as u8, v[3], v[4], v[5]);
    w.set_u8(Region::State, 0, week);
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, club as u8);
    let at = (club - 1) * 174 + 3 * usize::from(week);
    if at >= 3 && at <= Region::Clubs174.size() {
        w.set_u8(Region::Clubs174, at - 3, kind);
        w.set_u8(Region::Clubs174, at - 2, opponent);
        w.set_u8(Region::Clubs174, at - 1, (status as u8) << 4);
    }
    w.set_u8(
        Region::Clubs58,
        usize::from(week.wrapping_sub(1)),
        (own as u8 & 15) | ((opp as u8 & 15) << 4),
    );
    set_dword(&mut w, 1, FUNDS, v[6] as i32);
    let rng = {
        let rng = crate::guest_rng();
        rng.set_seed(w.image_mut(), v[7] as u16);
        rng
    };
    w.set_u8(Region::Clubs62, 0x33, v[8] as u8);
    w.set_u8(Region::Clubs62, 0x36, v[9] as u8);
    for (i, field) in [
        PENDING_GATE,
        PENDING_PRIZE,
        PENDING_SOLD,
        PENDING_BOUGHT,
        PENDING_CONTRACTS,
    ]
    .iter()
    .enumerate()
    {
        set_dword(&mut w, 1, *field, v[10 + i] as i32);
    }
    // staff ids in slots 1..4 (record words +0x2A, +0x2C, +0x2E, +0x30), the entries 0..9
    for slot in 0..4 {
        w.set_u16(Region::Clubs62, 0x2A + 2 * slot, v[19 + slot] as u16);
    }
    for entry in 0..10 {
        w.set_u8(Region::Dcc8, 4 * entry + 2, v[23 + 2 * entry] as u8);
        w.set_u8(Region::Dcc8, 4 * entry + 3, v[24 + 2 * entry] as u8);
    }
    // forty players: ids 1..=40 in the first twenty words and the twenty reserve slots
    for i in 0..40usize {
        let code = v[43 + i];
        if code < 256 {
            let id = (i + 1) as u16;
            w.set_u8(Region::Players15, 15 * usize::from(id) + 9, code as u8);
            if i < 20 {
                w.set_u16(Region::Clubs62, 2 * i, id);
            } else {
                w.set_u16(Region::State, 0x28 + 0x2E + 2 * (i - 19), id);
            }
        }
    }
    // the first-team player's byte 5 (`265B` when the place byte is 0); player 1 is the first word
    w.set_u8(Region::Players8, 8 + 5, v[83] as u8);
    (diff_tables(), w, rng)
}
