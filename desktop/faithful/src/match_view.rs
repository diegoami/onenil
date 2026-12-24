//! [confirmed: archaeology F638, `0AB9:DA41` and its callees] The match view: the three stored screens `DS:63E2`, `66B4`,
//! `19DE`, then the names, the competition, the score, the attendance, the clock's seven-segment digits, the three lines of
//! commentary, row 25's speed and the pitch. A pure function of what the screen shows; the keys and the flow are not here.
use crate::original_screen::{right, Page};
use onenil_campaign::exe::Exe;

/// A line of commentary: the template's number (68 of them at `DS:0382`), the two players' names and the event's side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub code: u8,
    pub first: Vec<u8>,
    pub second: Vec<u8>,
    pub side: u8,
}

/// Something written on the pitch: a position from the centre spot (row, column), a character and an attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figure {
    pub row: i8,
    pub column: i8,
    pub code: u8,
    pub attribute: u8,
    /// The slot, 1 to 22, of an outfield player, whose character the style may replace; 0 for anything else.
    pub slot: u8,
}

/// [confirmed: F638 §1] what the view shows. Side 1 is the listed club (`DS:D6E6`, the upper name), side 0 the other.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    pub names: [Vec<u8>; 2],
    /// The shirt colour of each side.
    pub colours: [u8; 2],
    pub competition: Vec<u8>,
    pub attendance: i32,
    pub score: [u8; 2],
    /// `DS:D0AE`; nothing is drawn before the clock's first step.
    pub clock: Option<u16>,
    /// The newest last; at most three are shown, the newest on row 4.
    pub lines: Vec<Line>,
    /// The game record's byte `+2`.
    pub speed: u8,
    /// How outfield players show.
    pub style: Style,
    /// The players, then the officials, in the order they are drawn.
    pub figures: Vec<Figure>,
    /// The ball, drawn only on a cell that shows the bare background.
    pub ball: Option<Figure>,
}

/// [confirmed: F638 §6.2; F647: these give the same match] how an outfield player shows: as the game drew him (the
/// running figure in the shipped save), by the way his side attacks, by `H` or `A`, or by number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    Game,
    Arrows,
    Sides,
    /// [designed: owner, 2026-11-08] original-style numbers, the window's first choice.
    #[default]
    Numbers,
}

impl Style {
    const ORDER: [Style; 4] = [Style::Numbers, Style::Game, Style::Arrows, Style::Sides];
    /// The next style, `step` places on (4 - 1 places back).
    pub fn turned(self, step: usize) -> Style {
        let at = Self::ORDER.iter().position(|&s| s == self).unwrap_or(0);
        Self::ORDER[(at + step) % Self::ORDER.len()]
    }
}

/// [confirmed: F638 §6.2, `02D7`] the character of an outfield figure in the style. Side 1 holds the slots below 12; the
/// sides change ends once the clock is at the half's mark.
fn character_of(exe: &Exe, view: &View, figure: &Figure) -> Option<u8> {
    let side = u8::from(figure.slot < 12);
    Some(match view.style {
        _ if figure.slot == 0 => figure.code,
        Style::Game => figure.code,
        Style::Numbers => 0x2F + (figure.slot - 1) % 11,
        Style::Sides => exe.ds(0x096C + usize::from(side), 1)?[0],
        Style::Arrows => {
            let first_half = u8::from(view.clock.is_none_or(|clock| clock > 45));
            exe.ds(0x096E + usize::from(side != first_half), 1)?[0]
        }
    })
}

/// [confirmed: F638 §6.1] a position is off the pitch at (11, 0).
const OFF: (i8, i8) = (11, 0);

/// [confirmed: F638 §4] the template of `code` with the names cut to ten letters, cut or padded to 32 cells.
pub fn sentence(exe: &Exe, line: &Line) -> Option<Vec<u8>> {
    let at = 0x0382 + 21 * usize::from(line.code);
    let length = usize::from(exe.ds(at, 1)?[0]).min(20);
    let mut text = exe.ds(at + 1, length)?.to_vec();
    let cut = |name: &[u8]| name[..name.len().min(10)].to_vec();
    let (first, second) = (cut(&line.first), cut(&line.second));
    if text.first() == Some(&1) {
        text = [first.clone(), vec![b' '], text.split_off(1)].concat();
    }
    if text.last() == Some(&1) {
        text.pop();
        text = [text, vec![b' '], first].concat();
    }
    if text.last() == Some(&2) {
        text.pop();
        text = [text, vec![b' '], second].concat();
    }
    text.resize(32, b' ');
    Some(text)
}

/// [confirmed: F638 §3, `00D6`] the digits of the clock: the segments a character lights (`DS:08DC + 10 segment + c`) at
/// the places `DS:095A`; a bar is four cells, an upright two, one under the other. The tens show only for two digits.
fn clock(page: &mut Page, exe: &Exe, value: u16) -> Option<()> {
    let shown = value.to_string().into_bytes();
    let tens = (shown.len() == 2).then(|| (shown[0], 29));
    for (character, column) in tens.into_iter().chain([(*shown.last()?, 35)]) {
        for segment in 1..8usize {
            if exe.ds(0x08DC + 10 * segment + usize::from(character), 1)?[0] == 0 {
                continue;
            }
            let offset = exe.ds(0x095A + 2 * segment, 2)?;
            let cell = column + usize::from(u16::from_le_bytes([offset[0], offset[1]]));
            // the cell, from 0, as a row and column of the page
            let at = |c: usize| (c / 80 + 1, c % 80 + 1);
            if segment < 4 {
                for i in 0..4 {
                    let (row, column) = at(cell + i);
                    page.print(row, column, &[0xDF], 3);
                }
            } else {
                for (cell, code) in [(cell - 1, 0xDC), (cell + 79, 0xDB)] {
                    let (row, column) = at(cell);
                    page.print(row, column, &[code], 3);
                }
            }
        }
    }
    Some(())
}

/// The screen cell of a figure, when it is on the screen.
fn cell(figure: &Figure) -> Option<(usize, usize)> {
    if (figure.row, figure.column) == OFF {
        return None;
    }
    let row = 15 + i32::from(figure.row);
    let column = 40 + i32::from(figure.column);
    ((1..=25).contains(&row) && (1..=80).contains(&column))
        .then_some((row as usize, column as usize))
}

/// The view as it stands. `None` when the executable does not hold the stored screens or tables.
pub fn draw(exe: &Exe, view: &View) -> Option<Page> {
    let mut page = Page::default();
    for stored in [0x63E2, 0x66B4, 0x19DE] {
        page.stored(exe, stored)?;
    }
    for side in 0..2usize {
        let row = usize::from(exe.ds(0x0CDE + side, 1)?[0]);
        let name = view.names[side].to_ascii_uppercase();
        page.print(row, 2, &name, view.colours[side]);
    }
    page.print(1, 42, &view.competition.to_ascii_uppercase(), 5);
    right(&mut page, 2, 19, view.score[1].to_string().as_bytes(), 0x70);
    right(&mut page, 4, 19, view.score[0].to_string().as_bytes(), 0x70);
    right(&mut page, 3, 27, view.attendance.to_string().as_bytes(), 6);
    if let Some(value) = view.clock {
        clock(&mut page, exe, value)?;
    }
    for (line, row) in view.lines.iter().rev().take(3).zip([4, 3, 2]) {
        let colour = view.colours[usize::from(line.side & 1)];
        page.print(row, 42, &sentence(exe, line)?, colour);
    }
    let speed = if view.speed == 0 {
        "turbo".to_owned()
    } else {
        format!("{}    ", 30 - i32::from(view.speed))
    };
    page.print(25, 23, speed.as_bytes(), 0x0E);
    let background = page.clone();
    for figure in &view.figures {
        if let Some((row, column)) = cell(figure) {
            let code = character_of(exe, view, figure)?;
            page.print(row, column, &[code], figure.attribute);
        }
    }
    if let Some(ball) = &view.ball {
        if let Some((row, column)) = cell(ball) {
            if page.at(row, column) == background.at(row, column) {
                page.print(row, column, &[ball.code], ball.attribute);
            }
        }
    }
    Some(page)
}
