//! [designed:T200] The original's own screens, drawn from the player's `1-0.EXE` and the loaded world as the original draws
//! them: 80 x 25 cells of a code and an attribute.
use onenil_campaign::{exe::Exe, guest::Region, world::World};

/// A cell: the code page 437 byte and the text attribute.
pub type Cell = (u8, u8);
pub const COLUMNS: usize = 80;
pub const ROWS: usize = 25;

#[derive(Clone, PartialEq, Eq)]
pub struct Page(pub Vec<Cell>);

impl Default for Page {
    fn default() -> Self {
        Self(vec![(0, 0); COLUMNS * ROWS])
    }
}

impl Page {
    /// The cell at a 1-based row and column, as the original counts them.
    pub fn at(&self, row: usize, column: usize) -> Cell {
        self.0[(row - 1) * COLUMNS + column - 1]
    }
    fn put(&mut self, index: usize, cell: Cell) {
        if let Some(slot) = self.0.get_mut(index) {
            *slot = cell;
        }
    }
    /// [confirmed: `232A:041B`, `039D`] `text` in attribute `attribute` from a row and column.
    fn print(&mut self, row: usize, column: usize, text: &[u8], attribute: u8) {
        for (i, &code) in text.iter().enumerate() {
            self.put((row - 1) * COLUMNS + column - 1 + i, (code, attribute));
        }
    }
    /// [confirmed: `232A:0203`, `24BC:034B`] the attribute alone over `count` cells: the highlight.
    fn paint(&mut self, row: usize, column: usize, count: usize, attribute: u8) {
        for i in 0..count {
            if let Some(slot) = self.0.get_mut((row - 1) * COLUMNS + column - 1 + i) {
                slot.1 = attribute;
            }
        }
    }
    /// [confirmed: listing `24BC:0000`] a stored screen at `DS:at`: the first cell (a word, 1-based), the rows, the cells
    /// of a row; `0xFF a` sets the attribute, `0 n` repeats the last cell `n` times.
    fn stored(&mut self, exe: &Exe, at: usize) -> Option<()> {
        let head = exe.ds(at, 4)?;
        let first = usize::from(u16::from_le_bytes([head[0], head[1]])).checked_sub(1)?;
        let (rows, width) = (usize::from(head[2]), usize::from(head[3]));
        let mut p = at + 4;
        let mut next = || {
            let byte = exe.ds(p, 1)?[0];
            p += 1;
            Some(byte)
        };
        let (mut attribute, mut last) = (0u8, (0u8, 0u8));
        for row in 0..rows {
            let mut column = 0;
            while column < width {
                let mut code = next()?;
                if code == 0xFF {
                    attribute = next()?;
                    code = next()?;
                }
                if code == 0 {
                    for _ in 0..next()? {
                        self.put(first + row * COLUMNS + column, last);
                        column += 1;
                    }
                } else {
                    last = (code, attribute);
                    self.put(first + row * COLUMNS + column, last);
                    column += 1;
                }
            }
        }
        Some(())
    }
}

/// [derived: the colours of the captured original main screen (`assets/cells.json`) against its attributes] The sixteen text
/// colours from the player's `1-0.PAL` (768 bytes of six-bit red, green, blue): attribute colour `n` shows entry `n + 1`.
pub fn palette(file: &[u8]) -> Option<[u32; 16]> {
    let wide = |v: u8| u32::from((v << 2) | (v >> 4));
    let mut colours = [0; 16];
    for (n, colour) in colours.iter_mut().enumerate() {
        let entry = file.get(3 * (n + 1)..3 * (n + 2))?;
        if entry.iter().any(|&v| v > 63) {
            return None;
        }
        *colour = (wide(entry[0]) << 16) | (wide(entry[1]) << 8) | wide(entry[2]);
    }
    Some(colours)
}

/// The bytes of a name the world decoded from the game's files (one byte a character).
fn bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| c as u8).collect()
}

/// [confirmed: `1B55:0EE3`, `0EA2`] a club's name field: fifteen dashes (`DS:0F10`) in attribute 9, then the name over them
/// in the club's colour (`DS:A23C` by its level; 0xF for a human's club). Club 0 leaves the dashes.
fn club_name(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    club: u8,
    row: usize,
    column: usize,
) -> Option<()> {
    let dashes = exe.ds(0x0F10, 16)?;
    page.print(row, column, dashes.get(1..1 + usize::from(dashes[0]))?, 9);
    if club == 0 {
        return Some(());
    }
    let image = world.save_bytes();
    let humans = &image[Region::HumanClubs.offset()..];
    let attribute = if humans[0] == club || humans[1] == club {
        0x0F
    } else {
        let level = image[Region::Clubs62.offset() + 62 * (usize::from(club) - 1) + 0x37];
        exe.ds(0xA23C + usize::from(level), 1)?[0]
    };
    page.print(row, column, &bytes(&world.club_name(club)), attribute);
    Some(())
}

/// [confirmed: listing `24BC:0000`] one stored screen on a page, for the checks against the original's decoder.
pub fn draw_stored(page: &mut Page, exe: &Exe, at: usize) -> Option<()> {
    page.stored(exe, at)
}

/// The character of a code page 437 byte.
pub fn character(code: u8) -> char {
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ";
    const LOW: &str = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";
    match code {
        0..=31 => LOW.chars().nth(usize::from(code)),
        32..=126 => Some(char::from(code)),
        127 => Some('⌂'),
        _ => HIGH.chars().nth(usize::from(code) - 128),
    }
    .unwrap_or(' ')
}

/// [confirmed: archaeology F623, `0006:1B52`, `1197`, `144B`] the main menu of the manager of the turn when they have no
/// club, with the highlight on the menu row `cursor` (the original's, from 1). `game` is the game's name. `None` when the
/// manager has a club (that screen is not drawn from here yet) or the executable does not hold a screen.
pub fn menu_without_club(exe: &Exe, world: &World, game: &str, cursor: usize) -> Option<Page> {
    let image = world.save_bytes();
    let state = &image[Region::State.offset()..];
    let (humans, turn) = (state[3], usize::from(state[4]));
    if !(1..=2).contains(&turn) || image[Region::HumanClubs.offset() + turn - 1] != 0 {
        return None;
    }
    let mut page = Page::default();
    page.stored(exe, 0x45E6)?;
    page.stored(exe, 0x4342)?;
    page.stored(
        exe,
        if humans == 1 {
            0x5A28
        } else if turn == 1 {
            0x5A4E
        } else {
            0x59EE
        },
    )?;
    page.print(2, 71, &bytes(game), 0x0B);
    page.paint(cursor + 4, 59, 20, 0x70);
    page.stored(exe, 0x69C4)?;
    page.print(5, 3, &bytes(&world.manager_name()), 0x07);
    page.stored(exe, 0x5066)?;
    match state[0x18 + turn] {
        0 => page.stored(exe, 0x516E)?,
        offer => {
            page.stored(exe, 0x55D6)?;
            club_name(&mut page, exe, world, offer, 14, 29)?;
        }
    }
    page.stored(exe, 0x145E)?;
    Some(page)
}
