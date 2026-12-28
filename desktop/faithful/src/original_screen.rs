//! [designed:T200] The original's own screens, drawn from the player's `1-0.EXE` and the loaded world as the original draws
//! them: 80 x 25 cells of a code and an attribute.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::World,
};
use onenil_season::{
    transfers,
    week::{eligibility::cannot_play, finance::overdraft_facility, staff_ratings, team_screen},
    TransferNews,
};

/// A cell: the code page 437 byte and the text attribute.
pub type Cell = (u8, u8);
pub const COLUMNS: usize = 80;
pub const ROWS: usize = 25;

#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub(crate) fn put(&mut self, index: usize, cell: Cell) {
        if let Some(slot) = self.0.get_mut(index) {
            *slot = cell;
        }
    }
    /// [confirmed: `232A:041B`, `039D`] `text` in attribute `attribute` from a row and column.
    pub(crate) fn print(&mut self, row: usize, column: usize, text: &[u8], attribute: u8) {
        for (i, &code) in text.iter().enumerate() {
            self.put((row - 1) * COLUMNS + column - 1 + i, (code, attribute));
        }
    }
    /// [confirmed: `232A:0203`, `24BC:034B`] the attribute alone over `count` cells: the highlight.
    pub(crate) fn paint(&mut self, row: usize, column: usize, count: usize, attribute: u8) {
        for i in 0..count {
            if let Some(slot) = self.0.get_mut((row - 1) * COLUMNS + column - 1 + i) {
                slot.1 = attribute;
            }
        }
    }
    /// [confirmed: listing `24BC:0000`] a stored screen at `DS:at`: the first cell (a word, 1-based), the rows, the cells
    /// of a row; `0xFF a` sets the attribute, `0 n` repeats the last cell `n` times.
    pub(crate) fn stored(&mut self, exe: &Exe, at: usize) -> Option<()> {
        let head = exe.ds(at, 2)?;
        let first = usize::from(u16::from_le_bytes([head[0], head[1]])).checked_sub(1)?;
        self.stored_at(exe, at, first)
    }
    /// The same screen from the cell `first` (from 0), for a screen the original moves about.
    pub(crate) fn stored_at(&mut self, exe: &Exe, at: usize, first: usize) -> Option<()> {
        let head = exe.ds(at, 4)?;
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
pub(crate) fn club_name(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    club: u8,
    row: usize,
    column: usize,
) -> Option<u8> {
    let attribute = if club == 0 {
        9
    } else {
        club_ink(exe, world, club)?
    };
    club_name_in_ink(page, exe, world, club, (row, column), attribute)?;
    Some(attribute)
}

pub(crate) fn club_name_in_ink(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    club: u8,
    (row, column): (usize, usize),
    attribute: u8,
) -> Option<()> {
    page.print(row, column, &text(exe, 0x0F10)?, 9);
    if club != 0 {
        page.print(row, column, &bytes(&world.club_name(club)), attribute);
    }
    Some(())
}

pub(crate) fn club_ink(exe: &Exe, world: &World, club: u8) -> Option<u8> {
    let image = world.save_bytes();
    let humans = &image[Region::HumanClubs.offset()..];
    if humans[0] == club || humans[1] == club {
        Some(0x0F)
    } else {
        let level = image[Region::Clubs62.offset() + 62 * (usize::from(club) - 1) + 0x37];
        Some(exe.ds(0xA23C + usize::from(level), 1)?[0])
    }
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
pub(crate) fn text(exe: &Exe, at: usize) -> Option<Vec<u8>> {
    let length = usize::from(exe.ds(at, 1)?[0]);
    Some(exe.ds(at + 1, length)?.to_vec())
}

/// A string of the code segment `1B55` (the labels `1334` copies), read from the executable.
pub(crate) fn code_text(exe: &Exe, offset: usize) -> Option<Vec<u8>> {
    let at = 0x1B550 + offset;
    let image = exe.image();
    let length = usize::from(*image.get(at)?);
    Some(image.get(at + 1..at + 1 + length)?.to_vec())
}

/// [confirmed: F224 item 4, `1B55:0F95`] a sum with a comma before every third digit.
pub(crate) fn grouped(value: i32) -> String {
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

/// [confirmed: the records of F624, F680, F681] the row 25's message, centred in attribute 3: a notice over spaces; a
/// `(Y/N)` question over squares with its two letters in 87h.
pub(crate) fn message_line(page: &mut Page, message: &str) {
    if message.is_empty() {
        return;
    }
    let line: Vec<u8> = message.chars().map(|c| c as u8).take(78).collect();
    let at = (80 - line.len()) / 2 + 1;
    let question = message.contains("(Y/N)");
    page.print(25, 1, &[if question { 0xFE } else { b' ' }; 80], 3);
    page.print(25, at - 1, b" ", 3);
    page.print(25, at, &line, 3);
    page.print(25, at + line.len(), b" ", 3);
    if question {
        if let Some(open) = message.find("(Y/N)") {
            page.paint(25, at + open + 1, 1, 0x87);
            page.paint(25, at + open + 3, 1, 0x87);
        }
    }
}

/// The row 25's message alone, for the checks against the original.
pub fn message_over(page: &mut Page, message: &str) {
    message_line(page, message);
}

/// [confirmed: `232A:0283`, `030C`] `text` ending on a column.
pub(crate) fn right(page: &mut Page, row: usize, end: usize, text: &[u8], attribute: u8) {
    page.print(row, (end + 1).saturating_sub(text.len()), text, attribute);
}

/// [confirmed: F218 item 4, listing `1B55:101E`] a sum from column 54 leftwards, two cells a digit in attribute 0x70, a comma
/// in the cell right of the next digit in `DS:0F21`'s.
/// [confirmed: `1B55:357B`; F520] a computer club's money: twice its chairman's rating, its rank and the club's byte of
/// `DS:D936`, times 800.
fn computer_cash(world: &GuestWorld, club: u8) -> i32 {
    let at = 62 * (usize::from(club) - 1);
    let chairman = usize::from(world.u16(Region::Clubs62, at + 0x30));
    let rating = i32::from(world.u8(Region::Dcc8, 4 * chairman + 2));
    let byte = world.u8(Region::D936, usize::from(club) - 1);
    let rank = (staff_ratings::value(world, club) as u16).wrapping_add(u16::from(byte)) as i16;
    (2 * rating + i32::from(rank)).wrapping_mul(800)
}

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
pub(crate) fn competition(exe: &Exe, kind: u8, week: u8) -> Option<Vec<u8>> {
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
    // [confirmed: the routine run, `t260_menu.rs`; `1B55:0F3B`] the lines below take the colour the name was printed in
    let ink = page.at(13, 3).1;
    page.print(15, 3, &pool_name(image, manager), ink);
    page.print(17, 3, &league_text(world, record[0x37]), ink);
    if (record[0x37] as i8) < 5 {
        right(page, 18, 17, record[0x36].to_string().as_bytes(), ink);
    }
    let word = text(exe, 0xA244 + 8 * usize::from(venue & 0xF))?;
    right(page, 22, 17, &word, 0x05);
    Some(())
}

/// [confirmed: F227, F532, `1B55:2EFA`] the middle box, view 1: the club and its cash and overdraft.
pub(crate) fn club_view(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    club: u8,
    money: bool,
) -> Option<()> {
    let image = world.save_bytes();
    let record = club_record(image, club);
    let index = usize::from(club) - 1;
    let guest = GuestWorld::load(image.to_vec(), world.league.clone())
        .ok()?
        .with_exe(std::sync::Arc::new(exe.clone()));
    page.stored(exe, 0x23D8)?;
    let dashes = text(exe, 0x0F10)?;
    right(page, 4, 53, &dashes, 9);
    // [confirmed: `1B55:0F3B`] the name's colour stays for the rows below
    let humans = &image[Region::HumanClubs.offset()..][..2];
    let ink = if humans.contains(&club) {
        0x0F
    } else {
        exe.ds(0xA23C + usize::from(record[0x37]), 1)?[0]
    };
    right(page, 4, 53, &bytes(&world.club_name(club)), ink);
    let colours = guest.league_region(LeagueRegion::ClubBlock528);
    for k in 0..3 {
        page.print(6, 49 + 2 * k, &[2], colours[3 * index + k]);
    }
    let country = usize::from(guest.league_region(LeagueRegion::ClubBlockA)[index]);
    right(page, 8, 53, &text(exe, 0x9A2C + 16 * country)?, ink);
    right(page, 10, 53, &league_text(world, record[0x37]), ink);
    right(page, 12, 53, record[0x36].to_string().as_bytes(), ink);
    let capacity = i32::from(image[Region::D9e6.offset() + index]) * 1000;
    right(page, 14, 53, capacity.to_string().as_bytes(), ink);
    let step = usize::from(image[Region::D936.offset() + index] / 18).min(11);
    let word = usize::from(exe.ds(0x93EC + step, 1)?[0]);
    right(page, 16, 53, &text(exe, 0x8A0C + 16 * word)?, ink);
    right(page, 18, 53, record[0x32].to_string().as_bytes(), ink);
    // [confirmed: `1B55:2EFA` 3075-3097] the money rows only for a human's club and the two the game record names
    // (`+19h`, `+1Ah`); [confirmed: `0006:0883`] the new game's browser asks for them for every club
    let state = &image[Region::State.offset()..];
    if !(money || humans.contains(&club) || state[0x19] == club || state[0x1A] == club) {
        return Some(());
    }
    page.stored(exe, 0x2522)?;
    let cash = if humans.contains(&club) {
        let manager = usize::from(humans[0] != club);
        let at = Region::Managers.offset() + 0x5E * manager + 0x52;
        i32::from_le_bytes(image[at..at + 4].try_into().ok()?)
    } else {
        computer_cash(&guest, club)
    };
    sum(page, exe, cash, 20)?;
    sum(page, exe, overdraft_facility(&guest, usize::from(club)), 22)
}

/// A league file holds every block the screens read; a shorter one is not drawn from.
pub(crate) fn whole_league(world: &World) -> bool {
    let data = world.league.bytes();
    data.get(4..6).is_some_and(|n| {
        let n = usize::from(u16::from_le_bytes([n[0], n[1]]));
        data.len() >= 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2
    })
}

/// The twenty words that open a club's record: its squad, the first eleven first.
fn squad_word(image: &[u8], club: u8, k: usize) -> u16 {
    let record = club_record(image, club);
    u16::from_le_bytes([record[2 * k], record[2 * k + 1]])
}

/// [confirmed: F226, `1B55:1D7E`] a staff entry's rating word, its first letter upper-cased; `colour` 9 is England's joke.
fn staff_word(exe: &Exe, world: &World, id: u16) -> Option<Vec<u8>> {
    let image = world.save_bytes();
    let entry = &image[Region::Dcc8.offset() + 4 * usize::from(id)..][..4];
    let (level, role) = (i32::from(entry[2].min(0xB0)), usize::from(entry[3].max(1)));
    let mut word = if id == 0x3BE && image[Region::HeaderByte.offset()] == 9 {
        code_text(exe, 0x1D73)?
    } else {
        // the signed division `26C9:0A67` truncates toward zero, so level 0 reads as level 1
        let at = if role == 1 {
            0x0FE1 + ((level - 1) / 8 + 1) as usize
        } else {
            0x0FE0 + 12 * role + ((level - 1) / 16 + 1) as usize
        };
        text(exe, 0x8A0C + 16 * usize::from(exe.ds(at, 1)?[0]))?
    };
    word.truncate(15);
    if let Some(first) = word.first_mut() {
        first.make_ascii_uppercase();
    }
    Some(word)
}

/// [confirmed: F226, `1B55:1F46`] view 2: the club's five staff.
pub(crate) fn staff_view(page: &mut Page, exe: &Exe, world: &World, club: u8) -> Option<()> {
    let image = world.save_bytes();
    page.stored(exe, 0x39AA)?;
    // the colour the club's name leaves is the one the rest is printed in
    let colour = club_name(page, exe, world, club, 2, 34)?;
    let record = club_record(image, club);
    for k in 0..5 {
        let id = u16::from_le_bytes([record[0x28 + 2 * k], record[0x29 + 2 * k]]);
        if id == 0 {
            continue;
        }
        let row = 4 + 4 * k;
        let surname = pool_name(image, id);
        right(page, row, 53, &surname, colour);
        let initial = image[Region::Dcd4.offset() + usize::from(id)];
        right(
            page,
            row,
            52usize.checked_sub(surname.len())?,
            &[initial],
            colour,
        );
        let country = usize::from(image[Region::Dcd0.offset() + usize::from(id)]);
        right(
            page,
            row + 1,
            53,
            &text(exe, 0x9A2C + 16 * country)?,
            colour,
        );
        right(page, row + 2, 53, &staff_word(exe, world, id)?, colour);
    }
    Some(())
}

/// [confirmed: F225, `1B55:3323`] view 3: the first eleven's formation, averages, ratings, value and the eight tactics.
pub(crate) fn team_view(page: &mut Page, exe: &Exe, world: &World, club: u8) -> Option<()> {
    let image = world.save_bytes();
    let guest = GuestWorld::load(image.to_vec(), world.league.clone())
        .ok()?
        .with_exe(std::sync::Arc::new(exe.clone()));
    page.stored(exe, 0x3B82)?;
    let colour = club_name(page, exe, world, club, 1, 0x17)?;
    let tactics = club_record(image, club)[0x39];
    for k in 1..=8 {
        let bit = usize::from((tactics >> (k - 1)) & 1);
        let word = text(exe, 0x85E8 + 32 * k + 16 * bit)?;
        right(page, 15 + k, 53, &word, colour);
    }
    let mut groups = [0usize; 4];
    let mut value = 0u32;
    let tables = transfers::Tables::from_world(&guest)?;
    for k in 0..11 {
        let id = squad_word(image, club, k);
        if id != 0 && guest.u8(Region::Players8, 8 * usize::from(id) + 1) > 17 {
            value =
                value.wrapping_add(transfers::default_bid(&guest, &tables, usize::from(id)) as u32);
        }
        if !cannot_play(&guest, id) {
            let position = usize::from(guest.u8(Region::Players8, 8 * usize::from(id) + 6));
            if let Some(n) = groups.get_mut(usize::from(exe.ds(0x0F22 + position, 1)?[0])) {
                *n += 1;
            }
        }
    }
    let formation = format!("{}-{}-{}", groups[1], groups[2], groups[3]);
    right(page, 2, 53, formation.as_bytes(), colour);
    // a copy of the initialised data segment to compute in
    let mut ds = vec![0u8; 0x10000];
    ds[..0xA530].copy_from_slice(exe.ds(0, 0xA530)?);
    let (averages, bars) = team_screen::panel_values(&guest, &mut ds, club).ok()?;
    for (i, (average, table)) in averages
        .into_iter()
        .zip([0x935B, 0x93A0, 0x93C2, 0x937C])
        .enumerate()
    {
        let word = usize::from(exe.ds(table + usize::from(average), 1)?[0]);
        right(page, 4 + i, 53, &text(exe, 0x8A0C + 16 * word)?, colour);
    }
    for (k, bar) in bars.into_iter().enumerate() {
        page.paint(9 + k, 39, usize::from(bar >> 4), 0x70);
    }
    sum(page, exe, value as i32, 14)
}

/// [confirmed: F228 item 2, `1B55:421A`, `791E`, as corrected by F563] the week's matches as their home clubs: the clubs
/// in the table's order with an opponent and a home or neutral venue, each tie once, then five blocks of eight (from the
/// places `DS:1328` on) sorted by the home club's name. (A week of another class is listed unsorted; the league results are
/// only shown for league weeks.)
/// [designed:T260] The club under the fixtures' cursor line `entry` (from 1): the home club of that row (F228).
pub fn fixture_club(exe: &Exe, world: &World, week: u8, entry: usize) -> Option<u8> {
    week_list(exe, world, week)?
        .get(entry.checked_sub(1)?)
        .copied()
}

fn week_list(exe: &Exe, world: &World, week: u8) -> Option<Vec<u8>> {
    let image = world.save_bytes();
    let calendar = &image[Region::Clubs174.range()];
    let at = |club: u8| 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    let mut list: Vec<u8> = Vec::new();
    let mut away = [false; 256];
    for &club in &image[Region::TableOrder.range()] {
        if club == 0 || away[usize::from(club)] {
            continue;
        }
        let entry = calendar.get(at(club)..at(club) + 3)?;
        if entry[1] != 0 && entry[2] & 0xF != 0 {
            list.push(club);
            away[usize::from(entry[1])] = true;
        }
    }
    let sorted = exe.ds(0xA26A + usize::from(week), 1)? == [0];
    for &first in exe.ds(0x1328, 5)?.iter().filter(|_| sorted) {
        let start = usize::from(first).checked_sub(1)?;
        let end = (start + 8).min(list.len()).max(start);
        if let Some(block) = list.get_mut(start..end) {
            block.sort_by_key(|&club| bytes(&world.club_name(club)));
        }
    }
    Some(list)
}

/// [confirmed: F216 item 4, `1B55:167D`, `1542`, `15CF`] one match line around the column `middle` (38 on the league results): the home name, `v`, the
/// away name, the score when the match is played and the tick of the side that went through.
fn match_line(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    row: usize,
    week: u8,
    home: u8,
    middle: usize,
) -> Option<()> {
    let (away, status) = entry(world, home, week)?;
    let goals = (status >> 4 > 1).then(|| score(world, home, week));
    fields(page, exe, world, row, home, away, middle)?;
    result(page, exe, world, row, middle, goals, (home, away), week)
}

/// A club's calendar entry of a week: its opponent and the venue and state byte.
pub(crate) fn entry(world: &World, club: u8, week: u8) -> Option<(u8, u8)> {
    let at = 174 * (usize::from(club).checked_sub(1)?) + 3 * (usize::from(week).checked_sub(1)?);
    let entry = world.save_bytes()[Region::Clubs174.range()].get(at..at + 3)?;
    Some((entry[1], entry[2]))
}

/// The goals of a club's match of a week: its own, then its opponent's (`DS:D7CE`, the two nibbles).
pub(crate) fn score(world: &World, club: u8, week: u8) -> (u8, u8) {
    let at = Region::Clubs58.offset() + 58 * (usize::from(club) - 1) + (usize::from(week) - 1);
    let byte = world.save_bytes()[at];
    (byte & 0xF, byte >> 4)
}

/// The two club fields of a match line with `v` between them.
pub(crate) fn fields(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    row: usize,
    home: u8,
    away: u8,
    middle: usize,
) -> Option<()> {
    let image = world.save_bytes();
    let dashes = text(exe, 0x0F10)?;
    let name = bytes(&world.club_name(home));
    right(page, row, middle - 3, &dashes, 9);
    // the dashed field's colour stays under the dashes; the name takes the club's
    let record = club_record(image, home);
    let humans = &image[Region::HumanClubs.offset()..];
    let colour = if humans[0] == home || humans[1] == home {
        0x0F
    } else {
        exe.ds(0xA23C + usize::from(record[0x37]), 1)?[0]
    };
    right(page, row, middle - 3, &name, colour);
    club_name(page, exe, world, away, row, middle + 5)?;
    page.print(row, middle + 1, b"v", 0x05);
    Some(())
}

/// [confirmed: `1B55:1542`] a score, its first number ending on `column` and its second from `column + 2`, in the colour
/// of a draw or of the first side's win or loss. The colour is answered.
pub(crate) fn goals_at(
    page: &mut Page,
    exe: &Exe,
    row: usize,
    column: usize,
    (scored, conceded): (u8, u8),
) -> Option<u8> {
    let colour = if scored == conceded {
        6
    } else {
        exe.ds(0x0FE0 + usize::from(scored > conceded), 1)?[0]
    };
    right(page, row, column, scored.to_string().as_bytes(), colour);
    page.print(row, column + 2, conceded.to_string().as_bytes(), colour);
    Some(colour)
}

/// The score of a match line, if there is one, and the tick of the side marked through in the week `tick`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn result(
    page: &mut Page,
    exe: &Exe,
    world: &World,
    row: usize,
    middle: usize,
    goals: Option<(u8, u8)>,
    (home, away): (u8, u8),
    tick: u8,
) -> Option<()> {
    let colour = match goals {
        Some(goals) => goals_at(page, exe, row, middle, goals)?,
        None => 0x05,
    };
    let through = |club: u8| club != 0 && entry(world, club, tick).is_some_and(|e| e.1 >> 4 == 8);
    if through(home) {
        page.print(row, middle - 2, &[0xFB], colour);
    } else if through(away) {
        page.print(row, middle + 4, &[0xFB], colour);
    }
    Some(())
}

/// [confirmed: F219, `01EF:3DD9`] the LEAGUE RESULTS page of `week` (1 to 57) for the division `league` (1 to 5): the frame
/// `DS:7204`, the browsing prompt `DS:6C12`, the week's label and up to eight league matches.
pub fn league_results(exe: &Exe, world: &World, week: u8, league: u8) -> Option<Page> {
    if week == 0 || !whole_league(world) {
        return None;
    }
    let image = world.save_bytes();
    let mut page = Page::default();
    page.stored(exe, 0x6C12)?;
    page.stored(exe, 0x7204)?;
    page.print(3, 10, &text(exe, 0x8826 + 8 * usize::from(week))?, 0x0E);
    let first = usize::from(exe.ds(0x02B5 + usize::from(league), 1)?[0]).checked_sub(1)?;
    let list = week_list(exe, world, week)?;
    let mut row = 4;
    for (i, &home) in list.iter().skip(first).take(8).enumerate() {
        if i == 0 {
            let level = club_record(image, home)[0x37];
            let colour = exe.ds(0xA23C + usize::from(level), 1)?[0];
            page.print(5, 21, &league_text(world, level), colour);
        }
        let at = 174 * (usize::from(home) - 1) + 3 * (usize::from(week) - 1);
        let entry = image[Region::Clubs174.range()].get(at..at + 3)?;
        if entry[0] == 0 && entry[2] & 0xF == 1 {
            row += 2;
            match_line(&mut page, exe, world, row, week, home, 38)?;
        }
    }
    Some(page)
}

/// [confirmed: F642, `01EF:4743`, `467A`, `44D1`] the league table of `page` (1 to 5) as it is browsed from the menu: the
/// stored screen `DS:7766`, the browsing prompt `DS:6C6C`, the league's name and sixteen places of the saved order, each row
/// in its club's colour. A place without a club keeps its dashes and gets no numbers ([designed]: the original prints the
/// bytes before its table there).
pub fn league_table(exe: &Exe, world: &World, page: u8) -> Option<Page> {
    if !(1..=5).contains(&page) || !whole_league(world) {
        return None;
    }
    let order = world.table_order();
    let order = &order[16 * usize::from(page - 1)..16 * usize::from(page)];
    let mut screen = Page::default();
    screen.stored(exe, 0x7766)?;
    screen.stored(exe, 0x6C6C)?;
    if order[0] != 0 {
        let level = club_record(world.save_bytes(), order[0])[0x37];
        let colour = exe.ds(0xA23C + usize::from(level), 1)?[0];
        screen.print(2, 7, &league_text(world, level), colour);
    }
    for (&club, row) in order.iter().zip(4..) {
        let attribute = club_name(&mut screen, exe, world, club, row, 7)?;
        if club == 0 {
            continue;
        }
        let line = world.league_row(club);
        let [hw, hd, hl] = line.home.map(u16::from);
        let [aw, ad, al] = line.away.map(u16::from);
        table_numbers(
            &mut screen,
            row,
            attribute,
            [
                u16::from(line.played),
                hw,
                hd,
                hl,
                aw,
                ad,
                al,
                line.goals_for,
                line.goals_against,
                u16::from(line.points),
            ],
        );
    }
    Some(screen)
}

/// [confirmed: F642, F217, `01EF:44D1`] the ten numbers of a table's row, each ending on its column: played, the home and
/// away wins, draws and losses, goals for and against, points.
pub(crate) fn table_numbers(page: &mut Page, row: usize, attribute: u8, numbers: [u16; 10]) {
    for (number, end) in numbers
        .into_iter()
        .zip([26, 31, 36, 41, 46, 51, 56, 62, 68, 74])
    {
        right(page, row, end, number.to_string().as_bytes(), attribute);
    }
}

/// [confirmed: F643] what the statement prints: the club's name, the seventeen rows in the order eight of the left column
/// (money in, then TOTAL IN) and nine of the right (money out, then TOTAL OUT), the funds and the overdraft facility.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Statement {
    pub club: Vec<u8>,
    pub rows: [i32; 17],
    pub funds: i32,
    pub overdraft: i32,
}

/// The offsets in a manager's finance record of [`Statement::rows`]; the eleventh (staff salaries) is a word.
const STATEMENT_ROWS: [usize; 17] = [
    0x1E, 0x26, 0x06, 0x0A, 0x2E, 0x0E, 0x12, 0x56, 0x4A, 0x4E, 0x04, 0x46, 0x36, 0x3E, 0x42, 0x16,
    0x5A,
];

/// [confirmed: F643, `1B55:101E`] a number ending on a column: from the right a character every second column, a comma
/// between two digits in the column after, in attribute 7.
fn number(page: &mut Page, value: i32, row: usize, end: usize, attribute: u8) {
    let mut column = end;
    for &c in grouped(value).as_bytes().iter().rev() {
        if c == b',' {
            page.print(row, column + 1, &[c], 7);
        } else {
            page.print(row, column, &[c], attribute);
            column -= 2;
        }
    }
}

/// [confirmed: F643, `1B55:38EF`] the statement: the stored screen `DS:7CC4` with the club's name over its dashes and the
/// numbers.
pub fn statement_page(exe: &Exe, shown: &Statement) -> Option<Page> {
    let mut page = Page::default();
    page.stored(exe, 0x7CC4)?;
    let dashes = exe.ds(0x0F10, 16)?;
    page.print(2, 21, dashes.get(1..1 + usize::from(dashes[0]))?, 9);
    page.print(2, 21, &shown.club, 0x0F);
    let places = (6..=20)
        .step_by(2)
        .map(|row| (row, 38, 0x70))
        .chain((4..=20).step_by(2).map(|row| (row, 79, 0x40)));
    for (&value, (row, end, attribute)) in shown.rows.iter().zip(places) {
        number(&mut page, value, row, end, attribute);
    }
    number(&mut page, shown.overdraft, 23, 79, 0x50);
    number(&mut page, shown.funds, 23, 38, 0x50);
    Some(page)
}

/// The weeks of stadium work left in the record of the manager of the turn (word `+2`).
pub fn stadium_work(world: &World) -> Option<u16> {
    let record = finance_record(world)?;
    Some(u16::from_le_bytes([record[2], record[3]]))
}

/// The finance record of the manager of the turn (`0x5E` bytes).
fn finance_record(world: &World) -> Option<Vec<u8>> {
    let image = world.save_bytes();
    let turn = usize::from(image[Region::State.offset() + 4]);
    if !(1..=2).contains(&turn) {
        return None;
    }
    let at = Region::Managers.offset() + 0x5E * (turn - 1);
    image.get(at..at + 0x5E).map(<[u8]>::to_vec)
}

/// [confirmed: F643] the statement of the manager of the turn; `None` without a club.
pub fn statement(exe: &Exe, world: &World) -> Option<Page> {
    if !whole_league(world) {
        return None;
    }
    let record = finance_record(world)?;
    let club = world.managed_club();
    if club == 0 {
        return None;
    }
    let long = |at: usize| i32::from_le_bytes(record[at..at + 4].try_into().unwrap_or_default());
    let mut rows = STATEMENT_ROWS.map(long);
    rows[10] = i32::from(u16::from_le_bytes([record[4], record[5]]));
    let guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .ok()?
        .with_exe(std::sync::Arc::new(exe.clone()));
    statement_page(
        exe,
        &Statement {
            club: bytes(&world.club_name(club)),
            rows,
            funds: long(0x52),
            overdraft: overdraft_facility(&guest, usize::from(club)),
        },
    )
}

/// [confirmed: F558 item 1, `232A:0FD7`] the list navigator: `cursor` is the line of the window (from 1), `top` the list's
/// entry on its first line. The keys step a line or a page and go to the first or the last.
pub fn navigate(cursor: &mut usize, top: &mut usize, step: Step, page: usize, count: usize) {
    let last_top = count.saturating_sub(page) + 1;
    match step {
        Step::Down => {
            if *cursor < page.min(count) {
                *cursor += 1;
            } else if *top + page <= count {
                *top += 1;
            }
        }
        Step::Up => {
            if *cursor > 1 {
                *cursor -= 1;
            } else if *top > 1 {
                *top -= 1;
            }
        }
        Step::PageUp => {
            if *top == 1 {
                *cursor = 1;
            } else {
                *top = top.saturating_sub(page).max(1);
            }
        }
        Step::PageDown => {
            if *top >= last_top {
                *cursor = count.min(page);
            } else {
                *top = (*top + page).min(last_top);
            }
        }
        Step::Home => {
            (*cursor, *top) = (1, 1);
        }
        Step::End => {
            (*cursor, *top) = (count.min(page), last_top);
        }
    }
}

/// A key of the list navigator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

/// The matches the weekly fixtures of `week` list; `None` outside the weeks 1 to 57.
pub fn fixture_count(exe: &Exe, world: &World, week: u8) -> Option<usize> {
    if !(1..=57).contains(&week) || !whole_league(world) {
        return None;
    }
    Some(week_list(exe, world, week)?.len())
}

/// [confirmed: F228, `1B55:42D7`] the weekly fixtures of `week`: the frames `DS:2906` and `DS:4342`, sixteen matches from the
/// entry `top` with their numbers, the watched ones ticked, the match line and the competition, `DS:1CFC` and the cursor's
/// cell on the line `cursor`.
pub fn fixtures(exe: &Exe, world: &World, week: u8, top: usize, cursor: usize) -> Option<Page> {
    if fixture_count(exe, world, week)? == 0 {
        return None;
    }
    let image = world.save_bytes();
    let list = week_list(exe, world, week)?;
    let mut page = Page::default();
    page.stored(exe, 0x2906)?;
    page.stored(exe, 0x4342)?;
    right(&mut page, 2, 24, week.to_string().as_bytes(), 0x0B);
    for (k, (number, &home)) in list
        .iter()
        .enumerate()
        .skip(top.saturating_sub(1))
        .take(16)
        .enumerate()
        .map(|(k, (i, club))| (k, (i + 1, club)))
    {
        let row = 6 + k;
        right(&mut page, row, 17, number.to_string().as_bytes(), 0x05);
        if club_record(image, home)[0x3A] != 0 {
            page.print(row, 19, &[0xFB], 0x0E);
        }
        match_line(&mut page, exe, world, row, week, home, 39)?;
        let at = 174 * (usize::from(home) - 1) + 3 * (usize::from(week) - 1);
        let kind = *image[Region::Clubs174.range()].get(at)?;
        page.print(row, 62, &competition(exe, kind, week)?, 0x05);
    }
    page.stored(exe, 0x1CFC)?;
    page.paint(cursor + 5, 19, 1, 0x70);
    // [confirmed: `232A:0167`] the arrows light while there is a match before the bar and after it
    let entry = top + cursor - 1;
    if entry > 1 {
        page.paint(23, 22, 1, 0x0E);
    }
    if entry < list.len() {
        page.paint(23, 23, 1, 0x0E);
    }
    Some(page)
}

/// [confirmed: F220, `06E8:346F`] the TRANSFER NEWS page: the frame `DS:2706`, the prompt `DS:4EDA`, the empty club fields,
/// and a line a transfer (the first twelve): the initial, the surname cut at ten letters, the seller and the buyer.
pub fn transfer_news(exe: &Exe, world: &World, news: &[TransferNews]) -> Option<Page> {
    if !whole_league(world) {
        return None;
    }
    let mut page = Page::default();
    page.stored(exe, 0x2706)?;
    page.stored(exe, 0x4EDA)?;
    for row in 3..=14 {
        club_name(&mut page, exe, world, 0, row, 33)?;
        club_name(&mut page, exe, world, 0, row, 54)?;
    }
    for (line, row) in news.iter().zip(3..=14) {
        let initial = bytes(&world.initial(line.player).to_string());
        page.print(row, 12, &initial, line.colour);
        let mut surname = bytes(&world.surname(line.player));
        surname.truncate(10);
        page.print(row, 14, &surname, line.colour);
        club_name(&mut page, exe, world, line.seller, row, 33)?;
        club_name(&mut page, exe, world, line.buyer, row, 54)?;
    }
    Some(page)
}

/// [confirmed: F253, `1B55:3108`] the view the Insert key goes to: 1, 2, 3 and 1 again.
pub fn next_view(view: u8) -> u8 {
    if view >= 3 {
        1
    } else {
        view + 1
    }
}

/// [confirmed: F253 and F244, archaeology ae1fc87d] The live and archived menus share the middle panel's mode.
fn menu_club_view(page: &mut Page, exe: &Exe, world: &World, club: u8, view: u8) -> Option<()> {
    match view {
        2 => staff_view(page, exe, world, club),
        3 => team_view(page, exe, world, club),
        _ => club_view(page, exe, world, club, false),
    }
}

/// [confirmed: F241 item 5.6, F623, `0006:1553-1687`] the menu of the viewer of a past season over its world: the left panel
/// and the middle panel in the shared `view`, or the sacked notice, with the highlight on row `cursor` (from 1, of 7).
/// `game` is the current game's name, which the load leaves.
pub fn viewer_menu(exe: &Exe, world: &World, game: &str, cursor: usize, view: u8) -> Option<Page> {
    let image = world.save_bytes();
    let state = &image[Region::State.offset()..];
    let turn = usize::from(state[4]);
    if !(1..=2).contains(&turn) || !whole_league(world) {
        return None;
    }
    let club = image[Region::HumanClubs.offset() + turn - 1];
    let mut page = Page::default();
    page.stored(exe, 0x4C6E)?;
    page.stored(exe, 0x4342)?;
    page.print(2, 71, &bytes(game), 0x0B);
    page.paint(usize::from(exe.ds(0x0029 + cursor, 1)?[0]), 59, 20, 0x70);
    page.stored(exe, 0x69C4)?;
    page.print(5, 3, &bytes(&world.manager_name()), 0x07);
    if club != 0 {
        left_panel(&mut page, exe, world, turn, club)?;
    }
    for row in 11..=23 {
        page.print(row, 1, &[b' '; 19], 0);
    }
    if club != 0 {
        page.stored(exe, 0x132E)?;
        page.stored(exe, 0x6346)?;
        menu_club_view(&mut page, exe, world, club, view)?;
    } else {
        page.stored(exe, 0x5066)?;
        match state[0x18 + turn] {
            0 => page.stored(exe, 0x516E)?,
            offer => {
                page.stored(exe, 0x55D6)?;
                club_name(&mut page, exe, world, offer, 14, 29)?;
            }
        }
    }
    page.stored(exe, 0x6322)?;
    page.stored(exe, 0x4C4A)?;
    Some(page)
}

/// [confirmed: archaeology F623, `0006:1B52`; F224, F227] the main menu of the manager of the turn, with the highlight on the
/// menu row `cursor` (the original's, from 1): with a club the left panel and the middle box in `view` (`DS:0D90`: 1 the club,
/// 2 its staff, 3 its team), without one the sacked notice. `game` is the game's name. `None` when the executable does not hold a screen or the
/// league file is cut short.
/// [designed:T260] The Game configuration box over whatever `page` holds (`0006:10BF`; F229, F682): `cursor` is the row
/// from 1, Continue the sixth. The rows' lines are the bytes `DS:0022 ...` and each mark is `DS:A2EA` at the setting.
pub fn configuration(page: &mut Page, exe: &Exe, world: &World, cursor: usize) -> Option<()> {
    page.stored(exe, 0x145E)?;
    page.stored(exe, 0x49E8)?;
    page.paint(usize::from(exe.ds(0x21 + cursor, 1)?[0]), 58, 20, 0x70);
    for row in 1..=6 {
        // [confirmed: `0006:1138`] Continue is marked as a setting of 1; the byte is taken as signed (`108F`)
        let value = if row == 6 {
            1
        } else {
            world.save_bytes()[Region::State.offset() + 0xF1 + row]
        };
        let at = 0xA2EAusize.wrapping_add_signed(isize::from(value as i8));
        let line = usize::from(exe.ds(0x21 + row, 1)?[0]);
        page.print(line, 79, &exe.ds(at, 1)?, 0x0E);
    }
    Some(())
}

pub fn main_menu(exe: &Exe, world: &World, game: &str, cursor: usize, view: u8) -> Option<Page> {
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
        menu_club_view(&mut page, exe, world, club, view)?;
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

/// [confirmed: F238 items 3 and 5, `1B55:03A5`] The saved-game list over the title: the box of the lists, its help
/// `saved game`, nine names from the entry `top` and the bar on the row `bar`, both from 1.
pub fn saved_games(
    exe: &Exe,
    names: &[String],
    (top, bar): (usize, usize),
) -> Option<Page> {
    let mut page = Page::default();
    for screen in [0x6AE8, 0x8238, 0x4366] {
        page.stored(exe, screen)?;
    }
    for (k, name) in names.iter().skip(top.saturating_sub(1)).take(9).enumerate() {
        let name: Vec<u8> = name.chars().map(|c| c as u8).collect();
        page.print(15 + k, 28, &name, 0x1F);
    }
    page.paint(14 + bar, 27, 18, 0x70);
    Some(page)
}
