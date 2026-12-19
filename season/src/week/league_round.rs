//! [confirmed: archaeology F41, F153, F158, F159; `seg_01EF_06.asm` 4227-4450, `seg_01EF_07.asm` 4ACD-4C83,
//! `seg_1B55_04.asm` 20B1-24C0] The league's round: a result's table row, counters, form rows and the
//! club's place (`1B55:2301` with `223F`, `210F`, `20B1`), and the round end `01EF:4450` that re-sorts each
//! division's table and writes the places.
//!
//! - `result(week, club)` is `1B55:2301`: the score byte of the listed (home) club, its low nibble the
//!   listed club's goals and its high nibble the opponent's, updates both clubs' 12-byte table rows (played,
//!   points, wins, draws, losses by venue, goals), byte +0x35 of both club records (+2 a win, +1 a draw), the
//!   form counters (`223F`; the draw path 23D9-24A1) and, through `210F`, the season bests and the division's
//!   four form rows (the club whose counter strictly exceeds the stored count). It is the result routine's
//!   (`E679`, T174) call.
//! - `resort` is `01EF:4450`: for each of the five groups of 16 positions of `DS:D7D6`, the quicksort on
//!   points descending (`4227`), the bubble pass (`4305`: equal points, then the signed low byte of the goal
//!   difference, then goals for), then the places 1 ..= 16 into byte +0x36 of the club records.
//! - `run` is step 3 of the week (`01EF:4ACD`) for a league week and for the weeks that call nothing; a
//!   cup or European week stops at the first routine of T186 and T188.
//!
//! [designed] A club id of 0 or above 176 in the table order reads a row of zeros and writes nothing (the
//! original reads and writes what lies before and after the blocks).
use crate::week::SCHEDULE;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T183";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:4ACD";

const CLUBS: usize = 176;
const ROW: usize = 12;
const COUNTERS: usize = 46;
const CALENDAR: usize = 174;
const SCORE: usize = 58;
const RECORD: usize = 62;

fn valid(club: u8) -> bool {
    club != 0 && usize::from(club) <= CLUBS
}

fn row_at(club: u8, k: usize) -> usize {
    ROW * (usize::from(club) - 1) + k
}

fn rec_at(club: u8, k: usize) -> usize {
    RECORD * (usize::from(club) - 1) + k
}

fn cnt_at(club: u8, k: usize) -> usize {
    COUNTERS * (usize::from(club) - 1) + k
}

fn row_byte(w: &GuestWorld, club: u8, k: usize) -> u8 {
    if valid(club) {
        w.u8(Region::Clubs12, row_at(club, k))
    } else {
        0
    }
}

fn row_word(w: &GuestWorld, club: u8, k: usize) -> u16 {
    if valid(club) {
        w.u16(Region::Clubs12, row_at(club, k))
    } else {
        0
    }
}

fn add_row(w: &mut GuestWorld, club: u8, k: usize, by: u8) {
    if valid(club) {
        let v = w.u8(Region::Clubs12, row_at(club, k)).wrapping_add(by);
        w.set_u8(Region::Clubs12, row_at(club, k), v);
    }
}

fn add_row_word(w: &mut GuestWorld, club: u8, k: usize, by: u16) {
    if valid(club) {
        let v = w.u16(Region::Clubs12, row_at(club, k)).wrapping_add(by);
        w.set_u16(Region::Clubs12, row_at(club, k), v);
    }
}

fn add_rec(w: &mut GuestWorld, club: u8, k: usize, by: u8) {
    if valid(club) {
        let v = w.u8(Region::Clubs62, rec_at(club, k)).wrapping_add(by);
        w.set_u8(Region::Clubs62, rec_at(club, k), v);
    }
}

fn counter(w: &mut GuestWorld, club: u8, k: usize, f: impl Fn(u8) -> u8) {
    if valid(club) {
        let v = f(w.u8(Region::Clubs46, cnt_at(club, k)));
        w.set_u8(Region::Clubs46, cnt_at(club, k), v);
    }
}

/// `1B55:223F(winner, loser, winner's venue, loser's venue)`: the decided match.
fn decided(w: &mut GuestWorld, winner: u8, loser: u8, winner_venue: usize, loser_venue: usize) {
    counter(w, winner, 0xD, |v| v.wrapping_add(1)); // consecutive wins
    counter(w, winner, 0x13, |v| v.wrapping_add(1)); // games without defeat
    counter(w, winner, 0x11, |_| 0);
    counter(w, winner, 0xF, |_| 0);
    counter(w, loser, 0xF, |v| v.wrapping_add(1)); // consecutive defeats
    counter(w, loser, 0x11, |v| v.wrapping_add(1)); // games without a win
    counter(w, loser, 0xD, |_| 0);
    counter(w, loser, 0x13, |_| 0);
    add_row(w, winner, 1 + winner_venue, 1); // home wins +2, away wins +3
    let points = w.u8(Region::Dce0, 0);
    add_row(w, winner, 1, points);
    add_rec(w, winner, 0x35, 2);
    add_row(w, loser, 5 + loser_venue, 1); // home losses +6, away losses +7
}

/// `1B55:20B1(club, row, value)`: the division's form row.
fn set_form_row(w: &mut GuestWorld, division: u8, row: usize, club: u8, value: u8) {
    let base = 4 * usize::from(division) + row;
    w.set_u8(Region::State, 0x2F + base, club);
    w.set_u8(Region::State, 0x43 + base, value);
}

/// `1B55:210F(club)`: the season bests and the division's form rows.
fn form(w: &mut GuestWorld, club: u8) {
    if !valid(club) {
        return;
    }
    for (best, now) in [(0xC, 0xD), (0xE, 0xF), (0x10, 0x11), (0x12, 0x13)] {
        let n = w.u8(Region::Clubs46, cnt_at(club, now));
        if n > w.u8(Region::Clubs46, cnt_at(club, best)) {
            w.set_u8(Region::Clubs46, cnt_at(club, best), n);
        }
    }
    let division = w.u8(Region::Clubs62, rec_at(club, 0x37));
    for row in 1..=4usize {
        let n = w.u8(Region::Clubs46, cnt_at(club, 0xD + 2 * (row - 1)));
        let stored = w.u8(Region::State, 0x43 + 4 * usize::from(division) + row);
        if stored < n {
            set_form_row(w, division, row, club, n);
        }
    }
}

/// `1B55:2301(club, week)`: the listed club's league result, from its score byte.
pub fn result(w: &mut GuestWorld, week: u8, club: u8) {
    if !valid(club) || week == 0 {
        return;
    }
    let score = w.u8(
        Region::Clubs58,
        SCORE * (usize::from(club) - 1) + usize::from(week) - 1,
    );
    let (goals, against) = (score & 0x0F, score >> 4);
    let opponent = w.u8(
        Region::Clubs174,
        CALENDAR * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + 1,
    );
    add_row(w, club, 0, 1);
    add_row(w, opponent, 0, 1);
    add_row_word(w, club, 8, u16::from(goals));
    add_row_word(w, opponent, 10, u16::from(goals));
    add_row_word(w, club, 10, u16::from(against));
    add_row_word(w, opponent, 8, u16::from(against));
    if goals > against {
        decided(w, club, opponent, 1, 2);
    } else if goals == against {
        for c in [club, opponent] {
            counter(w, c, 0x13, |v| v.wrapping_add(1));
            counter(w, c, 0x11, |v| v.wrapping_add(1));
            counter(w, c, 0xF, |_| 0);
            counter(w, c, 0xD, |_| 0);
        }
        add_row(w, club, 4, 1); // home draws
        add_row(w, club, 1, 1);
        add_rec(w, club, 0x35, 1);
        add_row(w, opponent, 5, 1); // away draws
        add_row(w, opponent, 1, 1);
        add_rec(w, opponent, 0x35, 1);
    } else {
        decided(w, opponent, club, 2, 1);
    }
    form(w, club);
    form(w, opponent);
}

fn order(w: &GuestWorld, i: usize) -> u8 {
    w.u8(Region::TableOrder, i - 1)
}

fn points(w: &GuestWorld, i: usize) -> u8 {
    row_byte(w, order(w, i), 1)
}

/// `01EF:4227(lo, hi)`: Hoare's quicksort of the club index on the points byte, descending.
fn quicksort(w: &mut GuestWorld, lo: usize, hi: usize) {
    let (mut i, mut j) = (lo as isize, hi as isize);
    let pivot = points(w, (lo + hi) >> 1);
    loop {
        while points(w, i as usize) > pivot {
            i += 1;
        }
        while points(w, j as usize) < pivot {
            j -= 1;
        }
        if i <= j {
            let (a, b) = (order(w, i as usize), order(w, j as usize));
            w.set_u8(Region::TableOrder, i as usize - 1, b);
            w.set_u8(Region::TableOrder, j as usize - 1, a);
            i += 1;
            j -= 1;
        }
        if i > j {
            break;
        }
    }
    if (lo as isize) < j {
        quicksort(w, lo, j as usize);
    }
    if i < hi as isize {
        quicksort(w, i as usize, hi);
    }
}

/// The signed low byte of goals for minus goals against (F41's comparator).
fn goal_difference(w: &GuestWorld, club: u8) -> i8 {
    row_word(w, club, 8).wrapping_sub(row_word(w, club, 10)) as u8 as i8
}

/// `01EF:4305(lo, hi)`: the bubble pass: among equal points, the better signed goal difference, then more goals.
fn bubble(w: &mut GuestWorld, lo: usize, hi: usize) {
    for i in lo + 1..=hi {
        for j in (i..=hi).rev() {
            let (prev, cur) = (order(w, j - 1), order(w, j));
            if row_byte(w, cur, 1) != row_byte(w, prev, 1) {
                continue;
            }
            let (gp, gc) = (goal_difference(w, prev), goal_difference(w, cur));
            if gp < gc || (gp == gc && row_word(w, cur, 8) > row_word(w, prev, 8)) {
                w.set_u8(Region::TableOrder, j - 2, cur);
                w.set_u8(Region::TableOrder, j - 1, prev);
            }
        }
    }
}

/// `01EF:4450`: the round end: each of the five divisions' table re-sorted and its places written.
pub fn resort(w: &mut GuestWorld) {
    for group in 0..5usize {
        let base = 1 + 16 * group;
        quicksort(w, base, base + 15);
        bubble(w, base, base + 15);
        for (place, i) in (base..base + 16).enumerate() {
            let club = order(w, i);
            if valid(club) {
                w.set_u8(Region::Clubs62, rec_at(club, 0x36), place as u8 + 1);
            }
        }
    }
}

/// Step 3 of the week (`01EF:4ACD`): the league week's round end and the active manager (state byte +4 is the last
/// human manager's slot, set before the table screen's test); other weeks stop at the routine of the task that owns
/// the cup or European draw.
pub fn run(world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let week = world.u8(Region::State, 0);
    let kind = SCHEDULE.get(usize::from(week)).copied().unwrap_or(0xFF);
    if kind == 0 {
        resort(world);
        for manager in 1..=world.u8(Region::State, 3) {
            if world.u8(Region::HumanClubs, usize::from(manager) - 1) != 0 {
                world.set_u8(Region::State, 4, manager);
            }
        }
        return Ok(());
    }
    // 4B6C: `1B55:1798(week)` (a European week from 23 to 56) calls `01EF:41EC`
    if kind == 5 && week > 0x16 && week < 0x39 {
        return Err(Unported("01EF:41EC"));
    }
    match kind {
        3 => Err(Unported(if week < 0x0E {
            "06E8:15E2"
        } else {
            "06E8:1B31"
        })),
        4 => Err(Unported(if week < 0x1D {
            "06E8:15E2"
        } else {
            "06E8:1B31"
        })),
        5 => Err(Unported(if week < 0x14 {
            "06E8:1615"
        } else {
            "06E8:1B31"
        })),
        _ => Ok(()),
    }
}

fn synthetic() -> Option<GuestWorld> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    GuestWorld::load(save, League::new(data).ok()?).ok()
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T183.py`).
/// `resort`, then the table order (176) and each club's points, goals for and goals against (176 x 3): the answer is
/// the order of the five divisions (80) and the 176 clubs' byte +0x36. `result week club opponent score points`, then
/// the two clubs' divisions, 12-byte rows and counter bytes +0xC ..= +0x13, bytes +0x35, and the state bytes
/// +0x2F ..= +0x5A: the answer is the same fields after `1B55:2301`.
pub fn diff(input: &str) -> Option<String> {
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let mut w = synthetic()?;
    let join = |v: Vec<u32>| v.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
    match op {
        "resort" if n.len() == CLUBS + 3 * CLUBS => {
            for i in 0..CLUBS {
                w.set_u8(Region::TableOrder, i, n[i] as u8);
                let (pts, gf, ga) = (n[CLUBS + 3 * i], n[CLUBS + 3 * i + 1], n[CLUBS + 3 * i + 2]);
                w.set_u8(Region::Clubs12, 12 * i + 1, pts as u8);
                w.set_u16(Region::Clubs12, 12 * i + 8, gf as u16);
                w.set_u16(Region::Clubs12, 12 * i + 10, ga as u16);
            }
            resort(&mut w);
            let mut out: Vec<u32> = (0..80)
                .map(|i| u32::from(w.u8(Region::TableOrder, i)))
                .collect();
            out.extend((0..CLUBS).map(|c| u32::from(w.u8(Region::Clubs62, RECORD * c + 0x36))));
            Some(join(out))
        }
        "result" if n.len() == 5 + 2 + 24 + 16 + 2 + 41 => {
            let (week, club, opp) = (n[0] as u8, n[1] as u8, n[2] as u8);
            let at = CALENDAR * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
            w.set_u8(Region::Clubs174, at + 1, opp);
            w.set_u8(
                Region::Clubs58,
                SCORE * (usize::from(club) - 1) + usize::from(week) - 1,
                n[3] as u8,
            );
            w.set_u8(Region::Dce0, 0, n[4] as u8);
            let mut k = 5;
            for c in [club, opp] {
                w.set_u8(Region::Clubs62, rec_at(c, 0x37), n[k] as u8);
                k += 1;
            }
            for c in [club, opp] {
                for i in 0..12 {
                    w.set_u8(Region::Clubs12, row_at(c, i), n[k] as u8);
                    k += 1;
                }
            }
            for c in [club, opp] {
                for i in 0..8 {
                    w.set_u8(Region::Clubs46, cnt_at(c, 0xC + i), n[k] as u8);
                    k += 1;
                }
            }
            for c in [club, opp] {
                w.set_u8(Region::Clubs62, rec_at(c, 0x35), n[k] as u8);
                k += 1;
            }
            for i in 0..41 {
                w.set_u8(Region::State, 0x2F + i, n[k + i] as u8);
            }
            result(&mut w, week, club);
            let mut out = vec![];
            for c in [club, opp] {
                out.extend((0..12).map(|i| u32::from(w.u8(Region::Clubs12, row_at(c, i)))));
            }
            for c in [club, opp] {
                out.extend((0..8).map(|i| u32::from(w.u8(Region::Clubs46, cnt_at(c, 0xC + i)))));
            }
            for c in [club, opp] {
                out.push(u32::from(w.u8(Region::Clubs62, rec_at(c, 0x35))));
            }
            out.extend((0..41).map(|i| u32::from(w.u8(Region::State, 0x2F + i))));
            Some(join(out))
        }
        _ => None,
    }
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}
