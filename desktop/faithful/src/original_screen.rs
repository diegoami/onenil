//! [designed:T200] The original's own screens, drawn from the player's `1-0.EXE` and the loaded world as the original draws
//! them: 80 x 25 cells of a code and an attribute.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::World,
};
use onenil_season::week::finance::overdraft_facility;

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

/// [confirmed: `26C9:0B53`] the length-prefixed string at `DS:at`.
fn text(exe: &Exe, at: usize) -> Option<Vec<u8>> {
    let length = usize::from(exe.ds(at, 1)?[0]);
    Some(exe.ds(at + 1, length)?.to_vec())
}

/// A string of the code segment `1B55` (the labels `1334` copies), read from the executable.
fn code_text(exe: &Exe, offset: usize) -> Option<Vec<u8>> {
    let at = 0x1B550 + offset;
    let image = exe.image();
    let length = usize::from(*image.get(at)?);
    Some(image.get(at + 1..at + 1 + length)?.to_vec())
}

/// [confirmed: F224 item 4, `1B55:0F95`] a sum with a comma before every third digit.
fn grouped(value: i32) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if value < 0 {
        out.insert(0, '-');
    }
    out
}

/// [confirmed: `232A:0283`, `030C`] `text` ending on a column.
fn right(page: &mut Page, row: usize, end: usize, text: &[u8], attribute: u8) {
    page.print(row, (end + 1).saturating_sub(text.len()), text, attribute);
}

/// [confirmed: F218 item 4, listing `1B55:101E`] a sum from column 54 leftwards, two cells a digit in attribute 0x70, a comma
/// in the cell right of the next digit in `DS:0F21`'s.
fn sum(page: &mut Page, exe: &Exe, value: i32, row: usize) -> Option<()> {
    let comma = exe.ds(0x0F21, 1)?[0];
    let mut column = 54;
    for &c in grouped(value).as_bytes().iter().rev() {
        if c == b',' {
            page.print(row, column + 1, &[c], comma);
        } else {
            page.print(row, column, &[c], 0x70);
            column -= 2;
        }
    }
    Some(())
}

/// [confirmed: F224 item 7, `1B55:142B`, `1334`] the competition and the round of the next week.
fn competition(exe: &Exe, kind: u8, week: u8) -> Option<Vec<u8>> {
    let mut label = text(exe, 0x0F30 + 16 * usize::from(kind))?;
    label.push(b' ');
    let class = exe.ds(0xA26A + usize::from(week), 1)?[0];
    if class == kind {
        label.extend(text(exe, 0x8826 + 8 * usize::from(week))?);
    } else if class == 5 && (6..=8).contains(&kind) {
        if week <= 0x16 {
            label.extend(text(exe, 0x8826 + 8 * usize::from(week))?);
        } else {
            let round = match (kind, week) {
                (6, 0x39) => Some(0x1314),
                (6, _) => Some(0x132E),
                (_, 0x1B) => Some(0x12F8),
                (_, 0x21) => Some(0x12FF),
                (_, 0x27) => Some(0x1306),
                (_, 0x2B) => Some(0x130D),
                (7, 0x30) => Some(0x1314),
                (_, 0x30) => Some(0x131A),
                (_, 0x35) => Some(0x1324),
                _ => None,
            };
            if let Some(at) = round {
                label.extend(code_text(exe, at)?);
            }
        }
    }
    label.truncate(20);
    if label.last() == Some(&b' ') {
        label.pop();
    }
    Some(label)
}

fn club_record(image: &[u8], club: u8) -> &[u8] {
    &image[Region::Clubs62.offset() + 62 * (usize::from(club) - 1)..][..62]
}

fn pool_name(image: &[u8], entry: u16) -> Vec<u8> {
    let at = Region::Names11.offset() + 11 * usize::from(entry);
    let length = usize::from(image[at]).min(10);
    image[at + 1..at + 1 + length].to_vec()
}

fn league_text(world: &World, level: u8) -> Vec<u8> {
    let name = world.league.division_name(level);
    bytes(&name)
}

/// [confirmed: F224, `0006:1197`] the left panel's values: money, the club, its place, the season and the next opponent.
fn left_panel(page: &mut Page, exe: &Exe, world: &World, turn: usize, club: u8) -> Option<()> {
    let image = world.save_bytes();
    let state = &image[Region::State.offset()..];
    let at = Region::Managers.offset() + 0x5E * (turn - 1) + 0x52;
    let money = i32::from_le_bytes(image[at..at + 4].try_into().ok()?);
    page.print(7, 3, grouped(money).as_bytes(), 0x07);
    club_name(page, exe, world, club, 3, 3)?;
    let record = club_record(image, club);
    right(page, 8, 17, record[0x36].to_string().as_bytes(), 0x0F);
    let base = u16::from_le_bytes([
        image[Region::HeaderYear.offset()],
        image[Region::HeaderYear.offset() + 1],
    ]);
    let year = u16::from(state[1]).wrapping_add(base).wrapping_sub(2);
    let season = format!("{year}/{:02}", year.wrapping_add(1) % 100);
    right(page, 9, 17, season.as_bytes(), 0x0B);

    let week = state[0].wrapping_add(1);
    let at = 174 * (usize::from(club) - 1) + 3 * usize::from(state[0]);
    let calendar = &image[Region::Clubs174.range()];
    let [kind, opponent, venue] = match calendar.get(at..at + 3) {
        Some(e) => [e[0], e[1], e[2]],
        None => [0; 3],
    };
    page.print(21, 2, &competition(exe, kind, week)?, 0x05);
    if week == 0x3A || opponent == 0 {
        return Some(());
    }
    club_name(page, exe, world, opponent, 13, 3)?;
    let record = club_record(image, opponent);
    let manager = u16::from_le_bytes([record[0x28], record[0x29]]);
    page.print(15, 3, &pool_name(image, manager), 0x03);
    page.print(17, 3, &league_text(world, record[0x37]), 0x03);
    if (record[0x37] as i8) < 5 {
        right(page, 18, 17, record[0x36].to_string().as_bytes(), 0x03);
    }
    let word = text(exe, 0xA244 + 8 * usize::from(venue & 0xF))?;
    right(page, 22, 17, &word, 0x05);
    Some(())
}

/// [confirmed: F227, F532, `1B55:2EFA`] the middle box, view 1: the club and its cash and overdraft.
fn club_view(page: &mut Page, exe: &Exe, world: &World, club: u8) -> Option<()> {
    let image = world.save_bytes();
    let record = club_record(image, club);
    let index = usize::from(club) - 1;
    let guest = GuestWorld::load(image.to_vec(), world.league.clone())
        .ok()?
        .with_exe(std::sync::Arc::new(exe.clone()));
    page.stored(exe, 0x23D8)?;
    let dashes = text(exe, 0x0F10)?;
    right(page, 4, 53, &dashes, 9);
    right(page, 4, 53, &bytes(&world.club_name(club)), 0x0F);
    let colours = guest.league_region(LeagueRegion::ClubBlock528);
    for k in 0..3 {
        page.print(6, 49 + 2 * k, &[2], colours[3 * index + k]);
    }
    let country = usize::from(guest.league_region(LeagueRegion::ClubBlockA)[index]);
    right(page, 8, 53, &text(exe, 0x9A2C + 16 * country)?, 0x0F);
    right(page, 10, 53, &league_text(world, record[0x37]), 0x0F);
    right(page, 12, 53, record[0x36].to_string().as_bytes(), 0x0F);
    let capacity = i32::from(image[Region::D9e6.offset() + index]) * 1000;
    right(page, 14, 53, capacity.to_string().as_bytes(), 0x0F);
    let step = usize::from(image[Region::D936.offset() + index] / 18).min(11);
    let word = usize::from(exe.ds(0x93EC + step, 1)?[0]);
    right(page, 16, 53, &text(exe, 0x8A0C + 16 * word)?, 0x0F);
    right(page, 18, 53, record[0x32].to_string().as_bytes(), 0x0F);
    page.stored(exe, 0x2522)?;
    let manager = usize::from(image[Region::HumanClubs.offset()] != club);
    let at = Region::Managers.offset() + 0x5E * manager + 0x52;
    sum(
        page,
        exe,
        i32::from_le_bytes(image[at..at + 4].try_into().ok()?),
        20,
    )?;
    sum(page, exe, overdraft_facility(&guest, usize::from(club)), 22)
}

/// A league file holds every block the screens read; a shorter one is not drawn from.
fn whole_league(world: &World) -> bool {
    let data = world.league.bytes();
    data.get(4..6).is_some_and(|n| {
        let n = usize::from(u16::from_le_bytes([n[0], n[1]]));
        data.len() >= 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2
    })
}

/// [confirmed: archaeology F623, `0006:1B52`; F224, F227] the main menu of the manager of the turn, with the highlight on the
/// menu row `cursor` (the original's, from 1): with a club the left panel and the club's view (view 1; views 2 and 3 are not
/// drawn), without one the sacked notice. `game` is the game's name. `None` when the executable does not hold a screen or the
/// league file is cut short.
pub fn main_menu(exe: &Exe, world: &World, game: &str, cursor: usize) -> Option<Page> {
    let image = world.save_bytes();
    let state = &image[Region::State.offset()..];
    let (humans, turn) = (state[3], usize::from(state[4]));
    if !(1..=2).contains(&turn) || !whole_league(world) {
        return None;
    }
    let club = image[Region::HumanClubs.offset() + turn - 1];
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
    if club != 0 {
        left_panel(&mut page, exe, world, turn, club)?;
        page.stored(exe, 0x132E)?;
        page.stored(exe, 0x6346)?;
        club_view(&mut page, exe, world, club)?;
        page.stored(exe, 0x132E)?;
    } else {
        page.stored(exe, 0x5066)?;
        match state[0x18 + turn] {
            0 => page.stored(exe, 0x516E)?,
            offer => {
                page.stored(exe, 0x55D6)?;
                club_name(&mut page, exe, world, offer, 14, 29)?;
            }
        }
        page.stored(exe, 0x145E)?;
    }
    Some(page)
}
