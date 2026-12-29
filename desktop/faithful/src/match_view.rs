//! [confirmed: archaeology F638, `0AB9:DA41` and its callees] The match view: the three stored screens `DS:63E2`, `66B4`,
//! `19DE`, then the names, the competition, the score, the attendance, the clock's seven-segment digits, the three lines of
//! commentary, row 25's speed and the pitch. A pure function of what the screen shows; the keys and the flow are not here.
use crate::original_screen::{right, Page};
use crate::watched::Statistics;
use onenil_campaign::exe::Exe;
use onenil_season::watch::{MatchPlayer, MatchStart};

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
/// running figure), by his position's letter, by the way his side attacks, by `H` or `A`, or by number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    Game,
    /// The position's letters, which the game draws itself.
    Letters,
    Arrows,
    Sides,
    /// [designed: owner, 2026-11-08] original-style numbers, shown where the save holds no choice.
    #[default]
    Numbers,
}

impl Style {
    /// [confirmed: F638 §6.2] the styles by the save's view byte (`[DS:DCC0] + 0x17`), 0 to 4.
    pub const VIEWS: [Style; 5] = [
        Style::Game,
        Style::Letters,
        Style::Arrows,
        Style::Sides,
        Style::Numbers,
    ];
}

/// [confirmed: F638 §6.2, `02D7`] the character of an outfield figure in the style. Side 1 holds the slots below 12; the
/// sides change ends once the clock is at the half's mark.
fn character_of(exe: &Exe, view: &View, figure: &Figure) -> Option<u8> {
    let side = u8::from(figure.slot < 12);
    Some(match view.style {
        _ if figure.slot == 0 => figure.code,
        Style::Game | Style::Letters => figure.code,
        // [designed: T253] a saved view with letters shows the letters
        _ if figure.code.is_ascii_uppercase() => figure.code,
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
pub(crate) fn draw_clock(page: &mut Page, exe: &Exe, value: u16, attribute: u8) -> Option<()> {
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
                    page.print(row, column, &[0xDF], attribute);
                }
            } else {
                for (cell, code) in [(cell - 1, 0xDC), (cell + 79, 0xDB)] {
                    let (row, column) = at(cell);
                    page.print(row, column, &[code], attribute);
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

/// [confirmed: F635 §4, `E008`] the match over: the view with the result row, which names the keys.
pub fn result(exe: &Exe, view: &View) -> Option<Page> {
    let mut page = draw(exe, view)?;
    page.stored(exe, 0x4B12)?;
    Some(page)
}

/// [confirmed: F389, F690] `ADD0` draws the replacement and the outgoing player's surnames in row 25.
pub(crate) fn replacement_notice(
    exe: &Exe,
    mut page: Page,
    incoming: &[u8],
    outgoing: &[u8],
    colours: [u8; 2],
) -> Option<Page> {
    page.stored(exe, 0x2EB8)?;
    right(&mut page, 25, 29, incoming, colours[0]);
    page.print(25, 38, outgoing, colours[1]);
    Some(page)
}

/// [confirmed: `0AB9:0B53`, `09BD`] the list of the match's events over the screen: the stored box `DS:1A1C`, on the
/// side away from the ball (`DS:0976` by the sign of `CF47`), its help row `DS:1A82`, and seventeen rows, 7 to 23, the
/// event `newest` (from 1) on the lowest and older ones above it. A row with no event is blank, over one cell more
/// than a line takes; the screen keeps that, so `least`, the lowest `newest` shown since the list was opened, says on
/// which rows the cell stays blank.
pub fn events(
    exe: &Exe,
    view: &View,
    mut page: Page,
    book: &[Line],
    newest: usize,
    least: usize,
) -> Option<Page> {
    let away = view.ball.is_some_and(|ball| ball.column < 0);
    let at = exe.ds(0x0976 + 2 * usize::from(away), 2)?;
    let at = usize::from(u16::from_le_bytes([at[0], at[1]]));
    page.stored_at(exe, 0x1A1C, at.checked_sub(1)?)?;
    page.stored(exe, 0x1A82)?;
    // the word is `X`: the list's lines start at column `X - 0x18F`
    let column = at.checked_sub(0x18F)?;
    for row in 0..17 {
        let line = newest
            .checked_sub(row)
            .and_then(|k| book.get(k.checked_sub(1)?));
        if row >= least {
            page.print(23 - row, column + 32, b" ", 0);
        }
        match line {
            Some(line) => page.print(
                23 - row,
                column,
                &sentence(exe, line)?,
                view.colours[usize::from(line.side & 1)],
            ),
            None => page.print(23 - row, column, &[b' '; 33], 0),
        }
    }
    Some(page)
}

/// [confirmed: `runs/T640/table-r0001.json`; `DS:DD64` := 4] the attribute of a goal's minute and of `P` and `og`.
const MINUTE: u8 = 4;

/// [confirmed: F383, F635 §4, the listing `1998:045C`-`080x`] statistics over the match view.
pub fn statistics(
    exe: &Exe,
    view: &View,
    table: &Statistics,
    half: Option<[u8; 2]>,
    start: &MatchStart,
    first_leg: Option<u8>,
) -> Option<Page> {
    let mut page = draw(exe, view)?;
    if !table.without_prompt {
        page.stored(exe, 0x4EDA)?;
    }
    page.stored(exe, 0x35AC)?;
    right(
        &mut page,
        2,
        19,
        table.goals[1].to_string().as_bytes(),
        0x70,
    );
    right(
        &mut page,
        4,
        19,
        table.goals[0].to_string().as_bytes(),
        0x70,
    );
    if table.skipped {
        page.stored(exe, 0x6188)?;
    } else {
        // [confirmed: `0338`] the score at half time, side 1's first
        if let Some([first, second]) = half {
            page.stored(exe, 0x1B10)?;
            right(&mut page, 6, 14, second.to_string().as_bytes(), 7);
            page.print(6, 16, first.to_string().as_bytes(), 7);
        }
        // [confirmed: `039A`, `1B55:1542`] a second leg's line: the first leg's score, side 1's goals first
        if let Some(score) = first_leg {
            page.stored(exe, 0x1CDC)?;
            let (low, high) = (score & 0xF, score >> 4);
            let ink = if low == high {
                6
            } else {
                exe.ds(0x0FE0 + usize::from(low > high), 1)?[0]
            };
            right(&mut page, 6, 75, low.to_string().as_bytes(), ink);
            page.print(6, 77, high.to_string().as_bytes(), ink);
        }
        if table.man_of_match != 0 {
            page.stored(exe, 0x1B30)?;
            if let Some((_, player)) = found(start, table.man_of_match) {
                let colour = match player.marked {
                    0 => exe.ds(0x8708 + usize::from(player.position), 1)?[0],
                    marked => marked,
                };
                page.print(22, 43, &[player.initial as u8], colour);
                page.print(22, 45, &bytes(&player.surname), colour);
            }
        }
        for side in 0..2usize {
            let column = usize::from(exe.ds(0x0D64 + side, 1)?[0]);
            for row in 0..9usize {
                let colour = exe.ds(0x0D66 + row, 1)?[0];
                let number = table.numbers[side][row].to_string();
                right(&mut page, row + 9, column, number.as_bytes(), colour);
            }
        }
        // [confirmed: `03DB`] each bar of 24 cells split by two counts, side 1's part first
        for (row, [first, second]) in [(19, table.possession), (20, table.territory)] {
            let sum = first.wrapping_add(second);
            if sum != 0 {
                let cells = usize::from(second.wrapping_mul(24) / sum).min(24);
                page.paint(row, 35, cells, view.colours[1]);
                page.paint(row, 35 + cells, 24 - cells, view.colours[0]);
            }
        }
    }
    for side in 0..2usize {
        let name = bytes(&start.sides[side].name);
        let column = usize::from(exe.ds(0x0D60 + side, 1)?[0]);
        page.print(7, column, &name, view.colours[side]);
        let base = usize::from(exe.ds(0x0D62 + side, 1)?[0]);
        for (line, &(id, minute)) in table.scorers[side].iter().enumerate() {
            let row = line + 12;
            let Some((_, player)) = found(start, id) else {
                continue;
            };
            let colour = exe.ds(0x8708 + usize::from(player.position), 1)?[0];
            let mut text = vec![player.initial as u8, b' '];
            text.extend(bytes(&player.surname));
            page.print(row, base, &text, colour);
            // a minute above 80h is a penalty when the scorer is the side's own, else an own goal
            let minute = if minute > 0x80 {
                if found(start, id).is_some_and(|(of, _)| of == side) {
                    page.print(row, base + 14, b"P", MINUTE);
                } else {
                    page.print(row, base + 13, b"og", MINUTE);
                }
                minute - 0x80
            } else {
                minute
            };
            right(
                &mut page,
                row,
                base + 18,
                minute.to_string().as_bytes(),
                MINUTE,
            );
        }
    }
    Some(page)
}

fn bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| c as u8).collect()
}

/// The side and the player of an id among the two squads.
fn found(start: &MatchStart, id: u16) -> Option<(usize, &MatchPlayer)> {
    (0..2).find_map(|side| {
        start.sides[side]
            .squad
            .iter()
            .flatten()
            .find(|player| player.id == id)
            .map(|player| (side, player))
    })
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
        draw_clock(&mut page, exe, value, 3)?;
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
