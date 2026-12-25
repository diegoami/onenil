//! [confirmed:W027,archaeology011a341] History navigation; no invented actions.
//! [designed:T73] 77 columns,18 lines and clamped line/page scrolling.
use crate::timeline::Event;
pub const PAGE_LINES: usize = 18;
pub const COLUMNS: usize = 77;
pub fn lines(events: &[Event]) -> Vec<String> {
    let mut output = Vec::new();
    for event in events {
        let text = format!("{} {}", event.native["minute"], event.text);
        for paragraph in text.split('\n') {
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let chars: Vec<_> = word.chars().collect();
                for chunk in chars.chunks(COLUMNS) {
                    if !line.is_empty() && line.chars().count() + 1 + chunk.len() > COLUMNS {
                        output.push(std::mem::take(&mut line));
                    }
                    if !line.is_empty() {
                        line.push(' ');
                    }
                    line.extend(chunk);
                }
            }
            if !line.is_empty() {
                output.push(line);
            }
        }
    }
    output
}

// --- the season's end (T203) -------------------------------------------------------------------------------------------------

use crate::controller::{Controller, Key, Screen};
use crate::original_screen::{draw_stored, Cell, Page, COLUMNS as ACROSS};
use onenil_campaign::{exe::Exe, guest::Region, world::World};

/// [confirmed: F241 item 1, `0006:1A6F`] the history block's records, of which at most this many.
const MOST: usize = 30;
const RECORD: usize = 0x3B;
/// The stored frame of the list's page (F246).
const FRAME: usize = 0x8324;

/// Where the season's screens stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Season {
    /// The week-58 question (F240), before the week is played.
    #[default]
    Question,
    /// The list of past seasons (`0006:1A67`) with its cursor, 1 the newest.
    List { cursor: usize },
    /// The list's notice when no season is complete.
    NoHistory,
    /// The list's notice when the season's file is not there.
    Missing { cursor: usize },
    /// The viewer's menu over a past season, its highlight on `row` (from 1, of 7).
    Viewer { cursor: usize, row: usize },
}

/// The viewer's rows (F241 item 5.6).
const VIEWER_ROWS: usize = 7;

/// The records in use: those whose byte `+0x18` (the first club of the champions) is set, counted as the original counts.
pub fn seasons(world: &World) -> usize {
    let block = &world.save_bytes()[Region::Dcbc.range()];
    (0..MOST).filter(|n| block[RECORD * n + 0x18] != 0).count()
}

/// [confirmed: F645 section 2] the cursor after a key: it stops at both ends.
fn step(count: usize, cursor: usize, key: Key) -> usize {
    match key {
        Key::Up | Key::Left => cursor.saturating_sub(1).max(1),
        Key::Down | Key::Right => (cursor + 1).min(count),
        Key::Home | Key::PageUp => 1,
        Key::End | Key::PageDown => count,
        _ => cursor,
    }
}

fn put(page: &mut Page, row: usize, column: usize, cell: Cell) {
    if let Some(slot) = page.0.get_mut((row - 1) * ACROSS + column - 1) {
        *slot = cell;
    }
}

fn print(page: &mut Page, row: usize, column: usize, text: &[u8], attribute: u8) {
    for (i, &code) in text.iter().enumerate() {
        put(page, row, column + i, (code, attribute));
    }
}

fn pascal(exe: &Exe, at: usize) -> Option<&[u8]> {
    let length = usize::from(exe.ds(at, 1)?[0]);
    exe.ds(at + 1, length)
}

/// [confirmed: F645 section 1] row 25 of the question of week 58: `■` runs around it, the two answers' letters in
/// attribute 0x87.
pub fn question_row(page: &mut Page) {
    let mut text = vec![0xFE; 11];
    text.extend(b" Do you want to save the full seasonal information? (Y/N) ");
    text.extend([0xFE; 11]);
    print(page, 25, 1, &text, 3);
    for column in [65, 67] {
        let code = page.at(25, column).0;
        put(page, 25, column, (code, 0x87));
    }
}

/// [confirmed: F645 section 2, F218] row 25 alone: `message : hit any key`, centred with the smaller share on the left.
fn notice_row(page: &mut Page, message: &str) {
    let text = format!("{message} : hit any key");
    let left = (ACROSS - text.len()) / 2;
    let row = format!("{:left$}{text:<rest$}", "", rest = ACROSS - left);
    print(page, 25, 1, row.as_bytes(), 3);
}

/// [confirmed: F241 item 5.2] the season's file is not there. [designed: T203] the original first shows a DOS error bar
/// naming the file (F243); only its notice is shown here.
pub fn missing_row(page: &mut Page) {
    notice_row(page, "Cannot find seasonal info for this year...");
}

pub fn no_history_row(page: &mut Page) {
    notice_row(
        page,
        "No history available until a full season is completed",
    );
}

/// [confirmed: F246, F645, `0006:17DC`] the list's page for the record `cursor`: the stored frame, the season's years, the
/// five cups' finalists, the three first of the five divisions, and the manager's own place and rounds.
pub fn list_page(exe: &Exe, world: &World, cursor: usize) -> Option<Page> {
    let image = world.save_bytes();
    let block = &image[Region::Dcbc.range()];
    let record = block.get(RECORD * (cursor - 1)..RECORD * cursor)?;
    let manager = usize::from(world.manager_slot()).clamp(1, 2);
    let own = &record[0x20 + 9 * manager..0x20 + 9 * manager + 9];
    let level_colour = |level: usize| Some(exe.ds(0xA23C + level, 1)?[0]);
    // [confirmed: F246 item 6, `175A`] a club's field: fifteen dashes in attribute 9, the name over them
    let field = |page: &mut Page, club: u8, colour: u8, row: usize, column: usize| -> Option<()> {
        print(page, row, column, pascal(exe, 0x0F10)?, 9);
        if club != 0 {
            let colour = if club == own[2] { 15 } else { colour };
            let name: Vec<u8> = world.club_name(club).chars().map(|c| c as u8).collect();
            print(page, row, column, &name, colour);
        }
        Some(())
    };
    let mut page = Page::default();
    draw_stored(&mut page, exe, FRAME)?;
    let year = u16::from_le_bytes([record[0x27], record[0x28]]);
    let label = format!("{}/{:02}", year.wrapping_sub(3), year.wrapping_sub(2) % 100);
    print(&mut page, 1, 74, label.as_bytes(), 14);
    let row_of = |kind: usize| Some(usize::from(exe.ds(0x00D1 + kind, 1)?[0]));
    for kind in [3, 4, 6, 7, 8] {
        for side in 0..2 {
            let column = usize::from(exe.ds(0x00DA + side, 1)?[0]);
            let club = record[2 * kind + side - 6];
            field(
                &mut page,
                club,
                record[2 * kind + side + 6],
                row_of(kind)?,
                column,
            )?;
        }
    }
    for division in 0..5 {
        let colour = level_colour(division)?;
        let at = 6 + 16 * division;
        let bytes = world.league.bytes();
        let name = &bytes[at + 1..at + 1 + usize::from(bytes[at]).min(15)];
        print(&mut page, 17 + division, 5, name, colour);
        for place in 1..=3 {
            let column = usize::from(exe.ds(0x00DB + place, 1)?[0]);
            let club = record[0x17 + 3 * division + place];
            field(&mut page, club, colour, 17 + division, column)?;
        }
    }
    if own[2] != 0 {
        field(&mut page, own[2], 15, 4, 59)?;
        let level = usize::from(own[0]);
        let colour = level_colour(level)?;
        let place = own[1].to_string();
        print(
            &mut page,
            17 + level,
            77 - place.len(),
            place.as_bytes(),
            colour,
        );
        for kind in [3, 4, 6, 7, 8] {
            let value = usize::from(own[kind]);
            if value == 0 {
                continue;
            }
            // [confirmed: F246 item 8, `16B7`] the round's text
            let mut index = match kind {
                3 | 4 => value + 2,
                6 => usize::from(exe.ds(0x00C7 + value, 1)?[0]),
                _ => usize::from(exe.ds(0x00BD + value, 1)?[0]),
            };
            if index == 8 && record[2 * kind - 5] == own[2] {
                index = 10;
            }
            print(
                &mut page,
                row_of(kind)?,
                59,
                pascal(exe, 0x0024 + 14 * index)?,
                colour,
            );
        }
    }
    Some(page)
}

/// [confirmed: F241 item 4] the season file the viewer is given for the record `cursor`: the game's name before its first
/// point, a point, the two digits of the record's year less 2, cut at 12.
pub fn season_file(world: &World, game: &str, cursor: usize) -> String {
    let block = &world.save_bytes()[Region::Dcbc.range()];
    let at = RECORD * (cursor - 1) + 0x27;
    let year = u16::from_le_bytes([block[at], block[at + 1]]).wrapping_sub(2);
    let base: String = game
        .split('.')
        .next()
        .unwrap_or("")
        .chars()
        .take(15)
        .collect();
    format!("{base}.{:02}", year % 100)
        .chars()
        .take(12)
        .collect()
}

impl Controller {
    /// [confirmed: F240] the next week ends the season when the week byte stands at `0x39`: its question is asked first.
    /// [designed: T203] the original asks it in the middle of the week, over the week's screen; here it is asked before the
    /// week is played, which changes no draw.
    pub(crate) fn ask_season_end(&mut self) -> bool {
        let ends = self.editor.campaign.world().is_some_and(|w| w.week() == 57);
        if ends {
            self.season = Season::Question;
            self.screen = Screen::Season;
        }
        ends
    }

    /// The main menu's `Seasonal history` in a world session (F241).
    pub(crate) fn open_history(&mut self) {
        let Some(world) = self.editor.campaign.world() else {
            return;
        };
        self.season = if seasons(world) == 0 {
            Season::NoHistory
        } else {
            Season::List { cursor: 1 }
        };
        self.screen = Screen::Season;
    }

    pub(crate) fn season_key(&mut self, key: Key) {
        match self.season {
            // [confirmed: F645 section 1] Y yes; N and Escape no; every other key leaves it waiting
            Season::Question => {
                let answer = match key {
                    Key::Y => b'Y',
                    Key::N | Key::Escape => b'N',
                    _ => return,
                };
                self.week_answers = vec![answer];
                self.play_week_requested = true;
                self.screen = Screen::Main;
            }
            Season::NoHistory => self.screen = Screen::Main,
            // [confirmed: F243] the key that closes the notice is the list's next: Escape ends it
            Season::Missing { cursor } => match key {
                Key::Escape => self.screen = Screen::Main,
                _ => self.season = Season::List { cursor },
            },
            Season::Viewer { cursor, row } => self.viewer_key(cursor, row, key),
            Season::List { cursor } => {
                let count = self.editor.campaign.world().map_or(0, seasons);
                match key {
                    Key::Escape => self.screen = Screen::Main,
                    Key::Enter => self.past_requested = Some(cursor),
                    _ => {
                        self.season = Season::List {
                            cursor: step(count, cursor, key),
                        };
                        self.message.clear();
                    }
                }
            }
        }
    }

    /// [confirmed: F235, `0EC4`] the viewer's menu wraps; [confirmed: F241 item 5.6] Escape and the seventh item leave.
    fn viewer_key(&mut self, cursor: usize, row: usize, key: Key) {
        // [confirmed: archaeology T707] the bar (`DS:0028`) stays between visits for as long as the program runs
        let mut to = |row| {
            self.viewer_row = row;
            self.season = Season::Viewer { cursor, row };
        };
        match key {
            Key::Up | Key::Left => to((row + VIEWER_ROWS - 2) % VIEWER_ROWS + 1),
            Key::Down | Key::Right => to(row % VIEWER_ROWS + 1),
            Key::Home | Key::PageUp => to(1),
            Key::End | Key::PageDown => to(VIEWER_ROWS),
            Key::Escape => self.leave_past(cursor),
            Key::Enter => match row {
                1 => {
                    self.league_division = self.opening_table();
                    self.screen = Screen::LeagueTables;
                }
                // [confirmed: F244] the game's own screens over the loaded season: the cup results (`01EF:48DB`) on their
                // first page and the fixture list (`0006:07A1(2)`)
                2 => {
                    self.cup_page = 1;
                    self.screen = Screen::CupResults;
                }
                3 => {
                    self.fixture_list = true;
                    self.teams_requested = true;
                }
                4 => self.open_statistics(),
                5 => {
                    self.histories = Some(crate::team_history::Histories::default());
                    self.screen = Screen::TeamHistory;
                }
                6 => self.players(),
                7 => self.leave_past(cursor),
                _ => (),
            },
            _ => (),
        }
    }

    /// [confirmed: F241 item 5, F242] a loaded past season stands in for the game until the viewer is left.
    pub(crate) fn enter_past(&mut self, past: onenil_campaign::Campaign, cursor: usize) {
        self.live = Some(Box::new(std::mem::replace(&mut self.editor.campaign, past)));
        self.season = Season::Viewer {
            cursor,
            row: self.viewer_row,
        };
        self.screen = Screen::Season;
        self.message.clear();
    }

    fn leave_past(&mut self, cursor: usize) {
        if let Some(live) = self.live.take() {
            self.editor.campaign = *live;
        }
        self.season = Season::List { cursor };
        self.message.clear();
    }

    /// The page of the season's screens, with the colours to show it in; `None` without the player's executable.
    pub fn season_page(&self) -> Option<(Page, [u32; 16])> {
        let (world, original) = (self.editor.campaign.world()?, self.original.as_ref()?);
        // the question and the notice are one row over the screen that was there
        let under = || {
            crate::original_screen::main_menu(
                &original.exe,
                world,
                &self.game_name,
                1,
                self.remembered.club_view,
            )
        };
        let page = match self.season {
            Season::Question => {
                let mut page = under()?;
                question_row(&mut page);
                page
            }
            Season::NoHistory => {
                let mut page = under()?;
                no_history_row(&mut page);
                page
            }
            Season::List { cursor } => list_page(&original.exe, world, cursor)?,
            Season::Missing { cursor } => {
                let mut page = list_page(&original.exe, world, cursor)?;
                missing_row(&mut page);
                page
            }
            Season::Viewer { row, .. } => {
                crate::original_screen::viewer_menu(&original.exe, world, &self.game_name, row)?
            }
        };
        Some((page, original.colours))
    }
}
