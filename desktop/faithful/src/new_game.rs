//! [designed: T209] The new game's prompts in the original's order, from the answer `N` to the opening question to the new
//! game's main menu: the game's name (F233), the starting season (F234), the number of players (F235), then the club
//! browser (F319, F646), the manager's name (F233 items 9-10) and nationality (F237). The screens are the original's own,
//! drawn from the player's `1-0.EXE`; the game is built by `season::new_game` (T206).
//!
//! [confirmed: F318] All of the build's draws come before the club browser and are the same whatever is answered next,
//! so the browser shows a game built with a club not yet chosen, and the answers build it again with the same clocks.
use crate::controller::Key;
use crate::original_screen::{self as screen, Page};
use crate::{remembered::Remembered, teams_screen};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::{League, World},
};
use onenil_season::{guest_rng, new_game, week::menu};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The longest name of the game (F233: `maxlen` 80) and of the manager (12).
const GAME_NAME: usize = 80;
const MANAGER_NAME: usize = 12;
/// The places of the browser: five pages of sixteen (F646: pages 1, 17, 33, 49, 65); a new game opens on page 17.
const LAST_PAGE: usize = 65;
const OPENS_ON: usize = 17;
const CLUBS: usize = 176;
/// [designed: owner, 2026-12-19, O5] the reason TWO is refused with.
pub const ONE_PLAYER_ONLY: &str = "This rebuild plays one manager: choose ONE.";

/// [designed: T204, T301] Read the two seed clocks in UTC. Tests can supply
/// the same pair of clocks used by an original run.
pub fn clocks() -> ((u8, u8), (u8, u8)) {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let now = (((seconds / 3600) % 24) as u8, ((seconds / 60) % 60) as u8);
    std::env::var("ONENIL_NEW_GAME_CLOCKS")
        .ok()
        .and_then(|text| declared_clocks(&text))
        .unwrap_or((now, now))
}

fn declared_clocks(text: &str) -> Option<((u8, u8), (u8, u8))> {
    let clock = |part: &str| {
        let (hour, minute) = part.split_once(':')?;
        Some((hour.parse().ok()?, minute.parse().ok()?))
    };
    let (start, new_game) = text.split_once(',')?;
    Some((clock(start)?, clock(new_game)?))
}

/// [confirmed: F237] The country at a place in the manager's nationality list.
pub fn nationality_name(exe: &Exe, country: u8) -> Option<Vec<u8>> {
    screen::text(exe, 0x9A2C + 16 * usize::from(country))
}

/// [confirmed: F233 items 2-9, `232A:0C5C`] the line editor of the prompts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    text: Vec<u8>,
    saved: Vec<u8>,
    max: usize,
    /// The cursor, a position from 1.
    at: usize,
    first: bool,
    insert: bool,
}

impl Editor {
    pub fn new(text: &str, max: usize) -> Self {
        let text: Vec<u8> = text.bytes().take(max).collect();
        Self {
            saved: text.clone(),
            text,
            max,
            at: 1,
            first: true,
            insert: true,
        }
    }

    pub fn text(&self) -> String {
        self.text.iter().map(|&b| char::from(b)).collect()
    }

    pub fn cursor(&self) -> usize {
        self.at
    }

    /// One key; `true` when it ends the editor (Return, or Escape, which puts the opening name back).
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::Enter => return self.end(),
            Key::Escape => {
                self.text = self.saved.clone();
                return self.end();
            }
            Key::Char(c) => {
                if c.is_ascii() && (' '..='~').contains(&c) {
                    self.put(c as u8);
                }
            }
            Key::Space => self.put(b' '),
            Key::Delete => self.delete(),
            Key::Backspace => {
                if self.at > 1 {
                    self.at -= 1;
                }
                self.delete();
            }
            Key::Insert => self.insert = !self.insert,
            Key::Left => {
                if self.at > 1 {
                    self.at -= 1;
                    if self.text.len() == self.at && self.text.last() == Some(&b' ') {
                        self.text.pop();
                    }
                }
            }
            Key::Right => {
                if self.max > self.at {
                    if self.text.len() + 1 == self.at {
                        self.write(b' ');
                    }
                    self.at += 1;
                }
            }
            Key::Home => self.at = 1,
            Key::End => self.at = (self.text.len() + 1).min(self.max),
            _ => {}
        }
        self.first = false;
        false
    }

    fn put(&mut self, byte: u8) {
        if self.first {
            self.text = vec![byte.to_ascii_uppercase()];
            self.at = 1;
        } else {
            // the character before the cursor; at the first cell the byte before is the length
            let before = if self.at == 1 {
                self.text.len() as u8
            } else {
                self.text.get(self.at - 2).copied().unwrap_or(0)
            };
            let byte = if before == b' ' {
                byte.to_ascii_uppercase()
            } else {
                byte
            };
            self.write(byte);
        }
        if self.max > self.at {
            self.at += 1;
        }
    }

    /// `232A:0BBA`: written over, or inserted when insert is on and there is room.
    fn write(&mut self, byte: u8) {
        let index = self.at - 1;
        let over = !(self.max > self.at) || (!self.insert && self.text.len() >= self.at);
        if !over && self.text.len() < self.max {
            self.text.insert(index.min(self.text.len()), byte);
        } else if index < self.text.len() {
            self.text[index] = byte;
        } else {
            self.text.push(byte);
        }
    }

    fn delete(&mut self) {
        if self.at <= self.text.len() {
            self.text.remove(self.at - 1);
        }
    }

    fn end(&mut self) -> bool {
        while self.text.last() == Some(&b' ') {
            self.text.pop();
        }
        if let Some(first) = self.text.first_mut() {
            first.make_ascii_uppercase();
        }
        self.at = 1;
        true
    }

    /// [confirmed: F233 item 6] the field's cells: the window that follows the cursor, shaded past the name.
    fn draw(&self, page: &mut Page, row: usize, column: usize, width: usize) {
        let from = self.at.saturating_sub(width - 1).max(1);
        let mut cells = vec![0xB1u8; width];
        for (cell, &byte) in cells.iter_mut().zip(self.text.iter().skip(from - 1)) {
            *cell = byte;
        }
        if self.text.len() < self.at {
            cells[(width - 1).min(self.text.len())] = b' ';
        }
        page.print(row, column, &cells, 6);
        // [designed] the cursor cell is held in white instead of blinking
        let cursor = (self.at - from).min(width - 1);
        page.paint(row, column + cursor, 1, 0x0F);
    }
}

/// A league file of the season list: its first three bytes are the country and the year (F234 item 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeagueFile {
    pub path: PathBuf,
    pub country: u8,
    pub year: u16,
}

/// [confirmed: F234 items 2-3] the `*.DAT` files of the game's folder, at most 40. [designed] in the order of their names
/// (the original takes the directory's order).
pub fn league_files(folder: &Path) -> Vec<LeagueFile> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dat"))
        })
        .collect();
    paths.sort();
    paths
        .into_iter()
        .filter_map(|path| {
            let head = std::fs::read(&path).ok()?;
            let head = head.get(..3)?;
            Some(LeagueFile {
                country: head[0],
                year: u16::from_le_bytes([head[1], head[2]]),
                path,
            })
        })
        .take(40)
        .collect()
}

/// [confirmed: F234 item 6] `1993/94` for a file of 1994.
pub fn season_text(year: u16) -> String {
    format!("{}/{:02}", year.wrapping_sub(1), year % 100)
}

/// [confirmed: F234 item 7, F646] the list's keys over `count` files: `bar` the row and `top` the first shown, from 1.
pub fn list_key(key: Key, count: usize, top: &mut usize, bar: &mut usize) {
    let here = *top + *bar - 1;
    match key {
        Key::Down if here < count => {
            if *bar == 9 {
                *top += 1;
            } else {
                *bar += 1;
            }
        }
        Key::Up if here > 1 => {
            if *bar == 1 {
                *top -= 1;
            } else {
                *bar -= 1;
            }
        }
        Key::PageUp => {
            if *top <= 1 {
                *bar = 1;
            } else {
                *top = top.saturating_sub(9).max(1);
            }
        }
        Key::PageDown => {
            if *top + 8 >= count {
                *bar = count.min(9);
            } else if *top + 18 > count {
                *top = count - 8;
            } else {
                *top += 9;
            }
        }
        Key::Home => (*top, *bar) = (1, 1),
        Key::End => (*top, *bar) = (count.saturating_sub(8).max(1), count.min(9)),
        _ => {}
    }
}

/// Where the browser stands (F319, F646): the page's first place, the row (1 to 16) and the middle box (`DS:0D90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Browser {
    pub page: usize,
    pub row: usize,
    pub view: u8,
}

impl Default for Browser {
    fn default() -> Self {
        Self {
            page: OPENS_ON,
            row: 1,
            view: 3,
        }
    }
}

impl Browser {
    pub fn key(&mut self, key: Key) {
        match key {
            Key::Up => self.row = if self.row == 1 { 16 } else { self.row - 1 },
            Key::Down => self.row = if self.row == 16 { 1 } else { self.row + 1 },
            Key::PageUp => self.row = 1,
            Key::PageDown => self.row = 16,
            Key::Left => {
                self.page = if self.page == 1 {
                    LAST_PAGE
                } else {
                    self.page - 16
                }
            }
            Key::Right => {
                self.page = if self.page == LAST_PAGE {
                    1
                } else {
                    self.page + 16
                }
            }
            Key::Home => self.page = 1,
            Key::End => self.page = LAST_PAGE,
            Key::Insert => self.view = if self.view == 3 { 1 } else { self.view + 1 },
            _ => {}
        }
    }

    /// The place under the bar, from 1.
    pub fn place(&self) -> usize {
        self.page + self.row - 1
    }
}

/// [confirmed: F237 item 3, `1B55:1BB2`-`1D69`] the nationality list's keys: no key wraps.
pub fn country_key(key: Key, start: &mut usize, row: &mut usize) {
    match key {
        Key::Up | Key::Left => {
            if *row > 1 {
                *row -= 1;
            } else if *start > 16 {
                (*start, *row) = (*start - 16, 16);
            }
        }
        Key::Down | Key::Right => {
            if *row < 16 {
                *row += 1;
            } else if *start < 113 {
                (*start, *row) = (*start + 16, 1);
            }
        }
        Key::PageUp if *start > 16 => *start -= 16,
        Key::PageDown if *start < 113 => *start += 16,
        Key::Home => (*start, *row) = (1, 1),
        Key::End => (*start, *row) = (113, 16),
        _ => {}
    }
}

/// Where the prompts stand.
#[derive(Debug, Clone)]
pub enum Stage {
    GameName(Editor),
    /// No file of the folder is a league file (F234 item 4); any key ends.
    NoFiles,
    Seasons {
        top: usize,
        bar: usize,
    },
    Players {
        two: bool,
    },
    Club(Browser),
    /// The squad of the club under the bar, to look at (`0AB9:AD43`, F683).
    Squad(Browser),
    ManagerName {
        browser: Browser,
        club: u8,
        editor: Editor,
    },
    Nationality {
        browser: Browser,
        club: u8,
        start: usize,
        row: usize,
    },
    /// The game is built: the window takes it.
    Made,
    /// [confirmed: F235, F237, F319] the original's program ends here; the window says why.
    Ended(&'static str),
}

/// A new game built from the answers.
#[derive(Debug, Clone)]
pub struct Made {
    pub world: World,
    /// The game's name (the file is `<name>.1-0`).
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct NewGame {
    exe: Arc<Exe>,
    pub files: Vec<LeagueFile>,
    /// The program's start and the moment of `Randomize`, each as hour and minute (F399).
    clocks: ((u8, u8), (u8, u8)),
    /// [confirmed: F277 item 5, F646] `Tab` was pressed an odd number of times in the club browser.
    swapped: bool,
    pub stage: Stage,
    pub name: String,
    pub league: Option<League>,
    preview: Option<World>,
    manager_default: String,
    pub made: Option<Made>,
    pub message: String,
    /// The program's remembered cells, which the browser and its squad read and leave.
    pub remembered: Remembered,
}

impl NewGame {
    /// `folder` holds the league files; `name` is the game name the prompt opens with.
    pub fn new(exe: Arc<Exe>, folder: &Path, name: &str, clocks: ((u8, u8), (u8, u8))) -> Self {
        Self {
            exe,
            remembered: Remembered::default(),
            files: league_files(folder),
            clocks,
            swapped: false,
            stage: Stage::GameName(Editor::new(name, GAME_NAME)),
            name: name.to_owned(),
            league: None,
            preview: None,
            manager_default: String::new(),
            made: None,
            message: String::new(),
        }
    }

    /// Whether the keys are typed into a name.
    pub fn typing(&self) -> bool {
        matches!(self.stage, Stage::GameName(_) | Stage::ManagerName { .. })
    }

    /// The game the club browser shows: built as far as the browser stands, no club taken yet.
    fn browsed(&self) -> Result<World, String> {
        let league = self.league.clone().ok_or("no league file")?;
        let guest = new_game::blank_world(league.clone()).map_err(|e| format!("{e:?}"))?;
        let mut guest = guest.with_exe(self.exe.clone());
        let answers = new_game::Answers::with_clocks(self.clocks.0, self.clocks.1, Vec::new());
        new_game::build_before_managers(&mut guest, &mut guest_rng(), &answers)
            .map_err(|stop| format!("The new game stopped at {}.", stop.0))?;
        World::new(guest.to_save_bytes(), league)
    }

    fn build(&self, club: u8, name: Option<String>, nationality: u8) -> Result<World, String> {
        let league = self.league.clone().ok_or("no league file")?;
        let guest = new_game::blank_world(league.clone()).map_err(|e| format!("{e:?}"))?;
        let mut guest = guest.with_exe(self.exe.clone());
        let mut rng = guest_rng();
        let mut answers = new_game::Answers::with_clocks(self.clocks.0, self.clocks.1, vec![club]);
        answers.names = vec![name];
        answers.nationalities = vec![nationality];
        new_game::build(&mut guest, &mut rng, &answers)
            .map_err(|stop| format!("The new game stopped at {}.", stop.0))?;
        // [confirmed: F224] the menu draws its next-match panel
        menu::return_to_menu(&mut guest);
        // the browser's flip, made on the built game: the build's draws do not read the byte
        if self.swapped {
            teams_screen::swap_win_points(&mut guest);
        }
        World::new(guest.to_save_bytes(), league)
    }

    /// The club of a place of the table order (`DS:D7D6`), from 1.
    fn club_at(&self, place: usize) -> u8 {
        match (&self.preview, place) {
            (Some(world), 1..=CLUBS) => world.save_bytes()[Region::TableOrder.offset() + place - 1],
            _ => 0,
        }
    }

    pub fn key(&mut self, key: Key) {
        self.message.clear();
        let stage = std::mem::replace(&mut self.stage, Stage::Made);
        self.stage = self.next(stage, key);
    }

    fn next(&mut self, stage: Stage, key: Key) -> Stage {
        match stage {
            Stage::GameName(mut editor) => {
                if !editor.key(key) {
                    return Stage::GameName(editor);
                }
                let name = editor.text();
                // [designed] the name is a file's: no separators, and never empty
                if name.is_empty() || name.contains(['/', '\\', '.', ':']) {
                    self.message = "A game needs a name a file can have.".into();
                    return Stage::GameName(Editor::new(&self.name, GAME_NAME));
                }
                self.name = name;
                match self.files.len() {
                    0 => Stage::NoFiles,
                    // [confirmed: F234 item 4] one file: no list
                    1 => self.choose_season(0),
                    _ => Stage::Seasons { top: 1, bar: 1 },
                }
            }
            Stage::NoFiles => Stage::Ended("Cannot find any data files."),
            Stage::Seasons { mut top, mut bar } => {
                if key == Key::Enter {
                    return self.choose_season(top + bar - 2);
                }
                list_key(key, self.files.len(), &mut top, &mut bar);
                Stage::Seasons { top, bar }
            }
            Stage::Players { two } => match key {
                Key::Left | Key::Up | Key::Right | Key::Down => Stage::Players { two: !two },
                Key::Home | Key::PageUp => Stage::Players { two: false },
                Key::End | Key::PageDown => Stage::Players { two: true },
                Key::Escape => Stage::Ended("Escape at the number of players ends the game."),
                Key::Enter if two => {
                    self.message = ONE_PLAYER_ONLY.into();
                    Stage::Players { two }
                }
                Key::Enter => match self.browsed() {
                    Ok(world) => {
                        self.preview = Some(world);
                        Stage::Club(Browser {
                            view: self.remembered.club_view,
                            ..Browser::default()
                        })
                    }
                    Err(e) => {
                        self.message = e;
                        Stage::Players { two }
                    }
                },
                _ => Stage::Players { two },
            },
            Stage::Club(mut browser) => match key {
                Key::Escape => Stage::Ended("Escape in the club browser ends the game."),
                Key::Enter => {
                    let club = self.club_at(browser.place());
                    match &self.preview {
                        Some(world) if club != 0 => {
                            self.manager_default = default_manager(world, club);
                            Stage::ManagerName {
                                browser,
                                club,
                                editor: Editor::new(&self.manager_default, MANAGER_NAME),
                            }
                        }
                        _ => Stage::Club(browser),
                    }
                }
                Key::Space => Stage::Squad(browser),
                Key::Tab => {
                    self.swapped = !self.swapped;
                    Stage::Club(browser)
                }
                _ => {
                    browser.key(key);
                    self.remembered.club_view = browser.view;
                    Stage::Club(browser)
                }
            },
            // [confirmed: F683] Return and Escape go back to the browser
            Stage::Squad(browser) => match key {
                Key::Escape | Key::Enter => Stage::Club(browser),
                _ => {
                    let cells = &mut self.remembered;
                    teams_screen::bar_key(&mut cells.squad_bar, &mut cells.panel, key);
                    Stage::Squad(browser)
                }
            },
            Stage::ManagerName {
                browser,
                club,
                mut editor,
            } => {
                if !editor.key(key) {
                    return Stage::ManagerName {
                        browser,
                        club,
                        editor,
                    };
                }
                self.manager_default = editor.text();
                let country =
                    usize::from(self.league.as_ref().map_or(0, |l| l.bytes()[0])).clamp(1, 128);
                let row = (country - 1) % 16 + 1;
                Stage::Nationality {
                    browser,
                    club,
                    start: country - row + 1,
                    row,
                }
            }
            Stage::Nationality {
                browser,
                club,
                mut start,
                mut row,
            } => {
                if key != Key::Enter {
                    country_key(key, &mut start, &mut row);
                    return Stage::Nationality {
                        browser,
                        club,
                        start,
                        row,
                    };
                }
                let typed = self
                    .preview
                    .as_ref()
                    .filter(|w| default_manager(w, club) != self.manager_default)
                    .map(|_| self.manager_default.clone());
                match self.build(club, typed, (start + row - 1) as u8) {
                    Ok(world) => {
                        self.made = Some(Made {
                            world,
                            name: self.name.clone(),
                        });
                        Stage::Made
                    }
                    Err(e) => {
                        self.message = e;
                        Stage::Club(browser)
                    }
                }
            }
            ended @ (Stage::Made | Stage::Ended(_)) => ended,
        }
    }

    fn choose_season(&mut self, index: usize) -> Stage {
        let Some(file) = self.files.get(index) else {
            return Stage::NoFiles;
        };
        match League::load(&file.path) {
            Ok(league) => {
                self.league = Some(league);
                // [confirmed: F235] a new game opens on ONE
                Stage::Players { two: false }
            }
            Err(e) => {
                self.message = format!("{} could not be read: {e}", file.path.display());
                Stage::Seasons {
                    top: 1,
                    bar: index.min(8) + 1,
                }
            }
        }
    }

    /// The screen of the stage; `None` when the executable does not hold it.
    pub fn page(&self) -> Option<Page> {
        let exe = &*self.exe;
        let mut page = Page::default();
        match &self.stage {
            Stage::GameName(editor) => {
                page.stored(exe, 0x6AE8)?;
                // [confirmed: F233] only the row 25 of `DS:0EC6` is moved over the title
                let mut prompt = Page::default();
                prompt.stored(exe, 0x0EC6)?;
                page.0[24 * 80..].copy_from_slice(&prompt.0[24 * 80..]);
                editor.draw(&mut page, 25, 36, 9);
            }
            Stage::NoFiles => {
                page.stored(exe, 0x6AE8)?;
                page.print(25, 22, b"Cannot find any data files : hit any key", 3);
            }
            Stage::Seasons { top, bar } => {
                page.stored(exe, 0x6AE8)?;
                // [confirmed: the run from the entry, `t260_newgame.rs`] the name's prompt leaves its row cleared
                page.print(25, 1, &[b' '; 80], 0x10);
                page.stored(exe, 0x8238)?;
                for (k, file) in self.files.iter().skip(top - 1).take(9).enumerate() {
                    let country = screen::text(exe, 0x9A2C + 16 * usize::from(file.country))?;
                    page.print(15 + k, 28, &country, 0x1F);
                    page.print(15 + k, 37, season_text(file.year).as_bytes(), 0x17);
                }
                page.paint(14 + bar, 27, 18, 0x70);
            }
            Stage::Players { two } => {
                page.stored(exe, 0x6AE8)?;
                page.print(25, 1, &[b' '; 80], 0x10);
                for row in 14..=25 {
                    page.print(row, 26, &[b' '; 38], 0x10);
                }
                page.stored(exe, 0x7B96)?;
                page.print(24, 36, if *two { b"TWO" } else { b"ONE" }, 5);
                page.paint(21, if *two { 41 } else { 33 }, 7, 0x70);
            }
            Stage::Club(browser) => self.browser_page(&mut page, *browser)?,
            Stage::Squad(browser) => self.squad_page(&mut page, *browser)?,
            Stage::ManagerName {
                browser, editor, ..
            } => {
                self.browser_page(&mut page, *browser)?;
                page.stored(exe, 0x226C)?;
                page.stored(exe, 0x49B2)?;
                editor.draw(&mut page, 23, 4, MANAGER_NAME);
            }
            Stage::Nationality {
                browser,
                start,
                row,
                ..
            } => {
                self.browser_page(&mut page, *browser)?;
                page.stored(exe, 0x3138)?;
                page.stored(exe, 0x145E)?;
                page.stored(exe, 0x7076)?;
                page.stored(exe, 0x6322)?;
                for k in 0..16 {
                    let name = nationality_name(exe, (start + k) as u8)?;
                    page.print(4 + k, 58, &name, 2);
                }
                page.paint(3 + row, 57, 17, 0x70);
                // [confirmed: F646] up is dark on the first name only, down is always lit
                if start + row - 1 > 1 {
                    page.paint(21, 58, 1, 0x0E);
                }
                page.paint(21, 59, 1, 0x0E);
            }
            Stage::Made | Stage::Ended(_) => return None,
        }
        // [designed: O5] Draw a refusal on the prompt where it happened.
        if !self.message.is_empty() {
            crate::original_screen::message_line(&mut page, &self.message);
        }
        Some(page)
    }

    fn squad_page(&self, page: &mut Page, browser: Browser) -> Option<()> {
        let world = self.preview.as_ref()?;
        let guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
            .ok()?
            .with_exe(self.exe.clone());
        let at = 62 * (usize::from(self.club_at(browser.place())).checked_sub(1)?);
        let players: Vec<usize> = (0..20)
            .map(|k| usize::from(guest.u16(Region::Clubs62, at + 2 * k)))
            .collect();
        let at = (self.remembered.squad_bar, self.remembered.panel);
        teams_screen::squad_view(page, &self.exe, &guest, &players, at, false)
    }

    /// [confirmed: F646] the browser: sixteen clubs, the box about the club under the bar, its eleven and substitutes.
    fn browser_page(&self, page: &mut Page, browser: Browser) -> Option<()> {
        let exe = &*self.exe;
        let world = self.preview.as_ref()?;
        let image = world.save_bytes();
        let club = self.club_at(browser.place());
        page.stored(exe, 0x4E12)?;
        let record =
            |club: u8| &image[Region::Clubs62.offset() + 62 * (usize::from(club) - 1)..][..62];
        let first = self.club_at(browser.page);
        if first != 0 {
            let level = record(first)[0x37];
            let division = world.league.division_name(level);
            // [confirmed: the run from the entry] the division's name takes its level's colour, as the other browsers'
            let ink = exe.ds(0xA23C + usize::from(level), 1)?[0];
            page.print(3, 3, division.as_bytes(), ink);
        }
        for k in 0..16 {
            let listed = self.club_at(browser.page + k);
            if listed != 0 {
                page.print(5 + k, 3, b"---------------", 9);
                screen::club_name(page, exe, world, listed, 5 + k, 3)?;
            }
        }
        page.paint(4 + browser.row, 2, 17, 0x70);
        page.stored(exe, 0x4F20)?;
        if club == 0 {
            return Some(());
        }
        match browser.view {
            1 => screen::club_view(page, exe, world, club, true)?,
            2 => screen::staff_view(page, exe, world, club)?,
            _ => screen::team_view(page, exe, world, club)?,
        }
        // [confirmed: listing `0AB9:9FD0`, `1B55:1FF1`] the eleven on the rows 2 to 12, three substitutes on 14 to 16,
        // the rest on 18 to 23, from the column 60
        page.stored(exe, 0x3D72)?;
        for k in 1..=20usize {
            let id = u16::from_le_bytes([record(club)[2 * k - 2], record(club)[2 * k - 1]]);
            if id == 0 {
                continue;
            }
            let row = k + match k {
                1..=11 => 1,
                12..=14 => 2,
                _ => 3,
            };
            let id_at = usize::from(id);
            let role = usize::from(image[Region::Players8.offset() + 8 * id_at + 6]);
            let attribute = exe.ds(0x8708 + role, 1)?[0];
            let initial = image[Region::Initials.offset() + id_at];
            page.print(row, 60, &[initial], attribute);
            let surname: Vec<u8> = world
                .league
                .surname(id)
                .chars()
                .map(|c| c as u8)
                .take(12)
                .collect();
            page.print(row, 62, &surname, attribute);
            page.print(row, 74, exe.ds(0x8716 + role, 1)?, attribute);
        }
        page.stored(exe, 0x132E)?;
        page.stored(exe, 0x7148)?;
        page.print(25, 78, b"1", 0x4F);
        Some(())
    }
}

/// [confirmed: F233 item 10] the name the manager's prompt opens with: the initial, a blank and the surname of the staff
/// entry of the club's word `+0x28`, cut at 12.
pub fn default_manager(world: &World, club: u8) -> String {
    let image = world.save_bytes();
    let at = Region::Clubs62.offset() + 62 * (usize::from(club) - 1) + 0x28;
    let entry = usize::from(u16::from_le_bytes([image[at], image[at + 1]]));
    let initial = image[Region::Dcd4.offset() + entry];
    let surname = &image[Region::Names11.offset() + 11 * entry..][..11];
    let length = usize::from(surname[0]).min(10);
    let mut name = vec![initial, b' '];
    name.extend_from_slice(&surname[1..1 + length]);
    name.truncate(MANAGER_NAME);
    name.iter().map(|&b| char::from(b)).collect()
}
