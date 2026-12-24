//! [designed: T254's window] What follows the cash-flow statement's key (`1B55:2DB9`, `2B43`; archaeology F643, F490): the
//! week of stadium work counted off, the notice that it is finished, and on Insert the weeks left or more seats to buy. The
//! rules are `onenil_season::week::stadium`; here are the rows the screen shows and the keys they take. Keys are the
//! program's own codes. The statement's numbers are not drawn again: they stay as they were before the key.
use crate::original_screen::{grouped, Page};
use onenil_campaign::{exe::Exe, guest::GuestWorld};
use onenil_season::week::stadium::{self, Left, Offer};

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
    match stadium::leave(world, m) {
        Left::NoClub => None,
        Left::Finished => Some(Row::Finished),
        Left::Running(weeks) => insert.then_some(Row::Ready(weeks)),
        Left::Idle if insert => match stadium::offer(world, m) {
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
                    return stadium::buy(world, m, count).then_some(Row::Bought);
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

/// [confirmed: `24BC:0702`] a message on row 25, centred on blanks in attribute 3.
fn message(page: &mut Page, text: &str) {
    let text = format!("{text} : hit any key");
    page.print(25, 1, &[b' '; 80], 3);
    page.print(25, (80 - text.len()) / 2 + 1, text.as_bytes(), 3);
}

/// Row 25 over the statement; `manager` is the initial and the name of the one looking.
pub fn draw(page: &mut Page, exe: &Exe, row: Row, manager: (u8, &[u8])) -> Option<()> {
    match row {
        Row::Finished => {
            page.stored(exe, 0x32DA)?;
            page.print(25, 1, &[manager.0], 0x0F);
            page.print(25, 3, manager.1, 0x0F);
        }
        Row::Ready(weeks) => message(
            page,
            &format!("Your stadium will be ready in {weeks} weeks"),
        ),
        Row::Full => message(page, "Your stadium is as big as it's going to get!!"),
        Row::NoMoney => message(page, "You don't have enough money"),
        Row::Buy { count, .. } => {
            page.stored(exe, 0x331E)?;
            let count = i32::from(count);
            page.print(25, 16, grouped(count * 1000).as_bytes(), 0x0B);
            page.print(25, 42, grouped(count * stadium::PRICE).as_bytes(), 0x0B);
        }
        Row::Bought => message(page, "Ok...improvements will take a few months"),
    }
    Some(())
}
