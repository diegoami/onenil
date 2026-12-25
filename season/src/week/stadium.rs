//! [designed: T254] The stadium work (`1B55:2DB9`) and the purchase of more seats (`1B55:2B43`).
//!
//! [confirmed: archaeology F490, F643] every time the cash-flow statement is left, a manager with a club has one week of
//! work counted off: at the end of the weekly finance pass (`06E8:0891`) and after the menu's Cashflow (`0006:1E78`), so
//! a visit from the menu finishes the work sooner. At 0 the seats are added to the ground. With no work under way the
//! Insert key offers more: nothing for a ground of 150,000 seats or a club that cannot pay for one thousand.
//! [confirmed: F643] the rows the statement shows after its key and the keys they take are here too, the weekly
//! statement and the menu's being one routine; their drawing is the window's.
use super::{finance, managers};
use onenil_campaign::guest::{GuestWorld, Region};

/// [confirmed: F490] the finance record's words: thousands of seats being built, and weeks of work left.
const SEATS: usize = 0x00;
const WEEKS_LEFT: usize = 0x02;
/// [confirmed: F201, F490] the statement's fields a purchase writes.
const GROUND: usize = 0x46;
const FUNDS: usize = 0x52;
const TOTAL_OUT: usize = 0x5A;
const RECORD: usize = 0x5E;

/// [confirmed: F490] the largest ground, in thousands of seats (`0x96`).
pub const LARGEST: u8 = 150;
/// [confirmed: F490] the price of a thousand seats.
pub const PRICE: i32 = 500_000;
/// [confirmed: F490] the weeks a purchase takes (`0x1D`).
pub const WEEKS: u16 = 29;

/// What leaving the statement did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Left {
    /// No club, so nothing at all.
    NoClub,
    /// The last week of work: the seats are in the ground (the original shows a notice).
    Finished,
    /// One week counted off, this many left (shown on Insert).
    Running(u16),
    /// No work under way: Insert asks for [`offer`].
    Idle,
}

/// What Insert gets with no work under way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    NoClub,
    /// "Your stadium is as big as it's going to get!!"
    Full,
    /// "You don't have enough money"
    NoMoney,
    /// Up to `most` thousands of seats can be bought.
    Buy {
        most: u8,
    },
}

fn club_of(world: &GuestWorld, m: usize) -> usize {
    usize::from(world.u8(Region::HumanClubs, m - 1))
}

fn capacity(world: &GuestWorld, club: usize) -> u8 {
    world.u8(Region::D9e6, club - 1)
}

fn long(world: &GuestWorld, m: usize, field: usize) -> i32 {
    world.i32(Region::Managers, RECORD * (m - 1) + field)
}

fn set_long(world: &mut GuestWorld, m: usize, field: usize, value: i32) {
    world.set_i32(Region::Managers, RECORD * (m - 1) + field, value);
}

/// [confirmed: F490 item 2, F643] `2DB9(m)`'s countdown, for manager `m` (1 or 2).
pub fn leave(world: &mut GuestWorld, m: usize) -> Left {
    let club = club_of(world, m);
    if club == 0 {
        return Left::NoClub;
    }
    let at = RECORD * (m - 1);
    let weeks = world.u16(Region::Managers, at + WEEKS_LEFT);
    if weeks == 0 {
        return Left::Idle;
    }
    let weeks = weeks - 1;
    world.set_u16(Region::Managers, at + WEEKS_LEFT, weeks);
    if weeks > 0 {
        return Left::Running(weeks);
    }
    let seats = world.u8(Region::Managers, at + SEATS);
    let ground = capacity(world, club).wrapping_add(seats);
    world.set_u8(Region::D9e6, club - 1, ground);
    world.set_u16(Region::Managers, at + SEATS, 0);
    Left::Finished
}

/// [confirmed: F490 items 2 and 3] the answer to Insert with no work under way.
pub fn offer(world: &GuestWorld, m: usize) -> Offer {
    match club_of(world, m) {
        0 => Offer::NoClub,
        club => offer_with(world, m, finance::overdraft_facility(world, club)),
    }
}

/// [`offer`] with the club's overdraft facility already found (`364E`).
fn offer_with(world: &GuestWorld, m: usize, overdraft: i32) -> Offer {
    let club = club_of(world, m);
    if club == 0 {
        return Offer::NoClub;
    }
    let ground = capacity(world, club);
    if ground >= LARGEST {
        return Offer::Full;
    }
    let limit = overdraft.wrapping_neg();
    let cash = managers::balance(world, m);
    if cash.wrapping_sub(PRICE) <= limit {
        return Offer::NoMoney;
    }
    // [confirmed: F490 item 3, `2B95-2BEF`] from all the room there is, one less until it can be paid for
    let mut most = i32::from(LARGEST - ground);
    while cash.wrapping_add(most.wrapping_neg().wrapping_mul(PRICE)) < limit {
        most -= 1;
    }
    Offer::Buy { most: most as u8 }
}

/// [confirmed: F490 item 3, F643] buys `count` thousand seats when they are on offer; `false` and nothing written otherwise.
pub fn buy(world: &mut GuestWorld, m: usize, count: u8) -> bool {
    let club = club_of(world, m);
    if club == 0 {
        return false;
    }
    buy_with(world, m, count, finance::overdraft_facility(world, club))
}

fn buy_with(world: &mut GuestWorld, m: usize, count: u8, overdraft: i32) -> bool {
    let at = RECORD * (m - 1);
    let on_offer = matches!(offer_with(world, m, overdraft), Offer::Buy { most } if (1..=most).contains(&count));
    if !on_offer || world.u16(Region::Managers, at + WEEKS_LEFT) != 0 {
        return false;
    }
    let cost = i32::from(count).wrapping_mul(PRICE);
    world.set_u16(Region::Managers, at + SEATS, u16::from(count));
    set_long(world, m, FUNDS, long(world, m, FUNDS).wrapping_sub(cost));
    set_long(world, m, GROUND, long(world, m, GROUND).wrapping_add(cost));
    set_long(
        world,
        m,
        TOTAL_OUT,
        long(world, m, TOTAL_OUT).wrapping_add(cost),
    );
    world.set_u16(Region::Managers, at + WEEKS_LEFT, WEEKS);
    true
}

/// The rule differential's entry (`tools/diff_rules.py`, `tools/diff/T254.py`): the payload is
/// `m club capacity seats weeks funds bought contracts sold ground total_out overdraft insert choice`, `choice` the
/// count bought when offered (0: the first, 1: the most, 2: the second, 3: none). The answer is
/// `outcome seats weeks capacity funds ground total_out`, the outcome 0 no club, 1 finished, 2 running, 3 idle, 4 full,
/// 5 no money, 6 offered.
pub fn diff(input: &str) -> Option<String> {
    let v: Vec<i64> = input
        .split_whitespace()
        .map(|t| t.parse().ok())
        .collect::<Option<_>>()?;
    let &[m, club, ground, seats, weeks, funds, bought, contracts, sold, maintenance, out, overdraft, insert, choice] =
        v.as_slice()
    else {
        return None;
    };
    let (m, club) = (m as usize, club as usize);
    let mut world = super::blank_world();
    world.set_u8(Region::HumanClubs, m - 1, club as u8);
    let at = RECORD * (m - 1);
    world.set_u16(Region::Managers, at + SEATS, seats as u16);
    world.set_u16(Region::Managers, at + WEEKS_LEFT, weeks as u16);
    for (field, value) in [
        (FUNDS, funds),
        (0x32, bought),
        (0x3A, contracts),
        (0x2A, sold),
        (GROUND, maintenance),
        (TOTAL_OUT, out),
    ] {
        set_long(&mut world, m, field, value as i32);
    }
    if club != 0 {
        world.set_u8(Region::D9e6, club - 1, ground as u8);
    }
    let mut outcome = match leave(&mut world, m) {
        Left::NoClub => 0,
        Left::Finished => 1,
        Left::Running(_) => 2,
        Left::Idle => 3,
    };
    if outcome == 3 && insert != 0 {
        outcome = match offer_with(&world, m, overdraft as i32) {
            Offer::NoClub => 0,
            Offer::Full => 4,
            Offer::NoMoney => 5,
            Offer::Buy { most } => {
                let count = match choice {
                    0 => 1,
                    1 => most,
                    2 => most.min(2),
                    _ => 0,
                };
                if count != 0 && !buy_with(&mut world, m, count, overdraft as i32) {
                    return None;
                }
                6
            }
        };
    }
    let ground = if club == 0 {
        ground as u8
    } else {
        capacity(&world, club)
    };
    Some(format!(
        "{outcome} {} {} {ground} {} {} {}",
        world.u16(Region::Managers, at + SEATS),
        world.u16(Region::Managers, at + WEEKS_LEFT),
        long(&world, m, FUNDS),
        long(&world, m, GROUND),
        long(&world, m, TOTAL_OUT),
    ))
}

/// Escape, Return and Insert as the program reads them (F643).
pub const ESC: u8 = 1;
pub const RETURN: u8 = 2;
pub const INSERT: u8 = 13;

/// What row 25 shows over the statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// The work is finished: only Escape leaves it.
    Finished,
    /// "Your stadium will be ready in <w> weeks".
    Ready(u16),
    Full,
    NoMoney,
    /// The purchase: `count` thousand seats, at most `most`.
    Buy {
        count: u8,
        most: u8,
    },
    /// "Ok...improvements will take a few months".
    Bought,
}

/// The statement's own key, for manager `m`: the countdown, then what Insert offers. `None` leaves the screen.
pub fn left(world: &mut GuestWorld, m: usize, key: u8) -> Option<Row> {
    let insert = key == INSERT;
    match leave(world, m) {
        Left::NoClub => None,
        Left::Finished => Some(Row::Finished),
        Left::Running(weeks) => insert.then_some(Row::Ready(weeks)),
        Left::Idle if insert => match offer(world, m) {
            Offer::NoClub => None,
            Offer::Full => Some(Row::Full),
            Offer::NoMoney => Some(Row::NoMoney),
            Offer::Buy { most } => Some(Row::Buy { count: 1, most }),
        },
        Left::Idle => None,
    }
}

/// A key at `row`: the row that stands after it, `None` when the screen is left.
pub fn key(world: &mut GuestWorld, m: usize, row: Row, key: u8) -> Option<Row> {
    match row {
        Row::Finished => (key != ESC).then_some(row),
        Row::Ready(_) | Row::Full | Row::NoMoney | Row::Bought => None,
        Row::Buy { count, most } => {
            // [confirmed: F643, `232A:0EC4`] Up and Right one more, Down and Left one fewer, round the ends; Home and
            // PgUp one, End and PgDn the most
            let count = match key {
                ESC => return None,
                RETURN => {
                    return buy(world, m, count).then_some(Row::Bought);
                }
                5 | 8 => {
                    if count < most {
                        count + 1
                    } else {
                        1
                    }
                }
                6 | 7 => {
                    if count > 1 {
                        count - 1
                    } else {
                        most
                    }
                }
                9 | 11 => 1,
                10 | 12 => most,
                _ => count,
            };
            Some(Row::Buy { count, most })
        }
    }
}

/// [confirmed: F643; `06E8:0891`] the week's own statement: shown, and `2DB9` after its key and each key at its rows.
/// Finished work is the notice that only Esc closes.
pub(super) fn week_statement(world: &mut GuestWorld, m: usize) {
    let manager = m as u8;
    let mut row: Option<Row> = None;
    loop {
        let question = crate::ask::Question::Statement { manager, row };
        let pressed = match crate::ask::reply(question, world) {
            crate::ask::Reply::Key(code) => code,
            _ => ESC,
        };
        row = match row {
            None => left(world, m, pressed),
            Some(shown) => key(world, m, shown, pressed),
        };
        match row {
            Some(Row::Finished) => {
                let question = crate::ask::Question::StadiumReady { manager };
                crate::ask::notice(question, world);
                return;
            }
            Some(_) => {}
            None => return,
        }
    }
}
