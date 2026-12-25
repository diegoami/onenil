//! [designed: T254's window] What follows the cash-flow statement's key (`1B55:2DB9`, `2B43`; archaeology F643, F490): the
//! week of stadium work counted off, the notice that it is finished, and on Insert the weeks left or more seats to buy. The
//! rules are `onenil_season::week::stadium`; here are the rows the screen shows and the keys they take. Keys are the
//! program's own codes. The statement's numbers are not drawn again: they stay as they were before the key.
use crate::controller::Key;
use crate::original_screen::{grouped, Page};
use onenil_campaign::exe::Exe;

pub use onenil_season::week::stadium::{key, left, Row, ESC, INSERT, RETURN};

/// [confirmed: F643] the program's code of a window key at the statement.
pub fn code(pressed: Key) -> u8 {
    match pressed {
        Key::Escape => ESC,
        Key::Enter => RETURN,
        Key::Up => 5,
        Key::Down => 6,
        Key::Left => 7,
        Key::Right => 8,
        Key::Home => 9,
        Key::End => 10,
        Key::PageUp => 11,
        Key::PageDown => 12,
        Key::Insert => INSERT,
        // any other key: the letters, the space
        _ => b' ',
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
            page.print(
                25,
                42,
                grouped(count * onenil_season::week::stadium::PRICE).as_bytes(),
                0x0B,
            );
        }
        Row::Bought => message(page, "Ok...improvements will take a few months"),
    }
    Some(())
}
