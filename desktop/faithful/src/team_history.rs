//! [confirmed:archaeology T53 W043/W044/W045, `runs/T53/session-r0001`] The
//! history chapter's recorded screens: the two refusal notices, the empty
//! PLAYER TRANSFER HISTORY page and the three recorded team-history panels.
//! Every league counter and NOW value is 0 because the supplied save has
//! played no league match, so the browser is only admitted at that witnessed
//! state; movement turns recorded screen to recorded screen and never draws a
//! panel the capture does not show.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const SCREENS_SHA: &str = "2ea62e315ba6a0585996e5240e27f6d7cf677a1a8378b0a533e17a030883d593";
pub const STATISTICS_REFUSAL: &str = "Not available until after league match #4 : hit any key";
pub const SEASONAL_REFUSAL: &str =
    "No history available until a full season is completed : hit any key";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedScreen {
    pub id: String,
    pub division: String,
    pub club: String,
    pub lines: Vec<String>,
    /// The capture's own moves: Down Blackburn→Manchester Utd and Right
    /// Manchester Utd→Aston Villa. The reverse directions are derived here,
    /// never stored as if they had been captured.
    #[serde(default)]
    pub down: Option<String>,
    #[serde(default)]
    pub right: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedPage {
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screens {
    pub schema: String,
    pub research_commit: String,
    pub source_sha256: BTreeMap<String, String>,
    pub statistics_refusal: String,
    pub seasonal_refusal: String,
    pub transfer_history: RecordedPage,
    pub team_screens: Vec<RecordedScreen>,
    pub evidence: String,
}

impl Screens {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/history-screens.json");
        if format!("{:x}", Sha256::digest(raw)) != SCREENS_SHA {
            return Err("history screens identity differs".into());
        }
        let screens: Screens = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        screens.validate()?;
        Ok(screens)
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema != "history-screens/1" {
            return Err("history screens schema differs".into());
        }
        if self.statistics_refusal != STATISTICS_REFUSAL {
            return Err("the statistics refusal notice differs".into());
        }
        if self.seasonal_refusal != SEASONAL_REFUSAL {
            return Err("the seasonal refusal notice differs".into());
        }
        if self.source_sha256.len() != 6 {
            return Err("history screens source records differ".into());
        }
        if self.transfer_history.lines.is_empty()
            || !self
                .transfer_history
                .lines
                .iter()
                .any(|line| line.contains("PLAYER TRANSFER HISTORY"))
        {
            return Err("the transfer-history page differs".into());
        }
        let clubs = ["Blackburn R", "Manchester Utd", "Aston Villa"];
        let divisions = ["PREMIER LEAGUE", "PREMIER LEAGUE", "DIVISION ONE"];
        if self.team_screens.len() != 3 {
            return Err("three team-history panels are recorded".into());
        }
        for (index, screen) in self.team_screens.iter().enumerate() {
            if screen.club != clubs[index] || screen.division != divisions[index] {
                return Err("the recorded team-history panels differ".into());
            }
            if screen.lines.is_empty() {
                return Err(format!("{} draws no recorded panel", screen.id));
            }
        }
        let markers = [
            ("A Shearer", "N Marker"),
            ("B McLair", "B McLair"),
            ("D Atkinson", "P McGrath"),
        ];
        for (screen, (scorer, games)) in self.team_screens.iter().zip(markers) {
            let joined = screen.lines.join("\n");
            if !joined.contains(scorer) || !joined.contains(games) {
                return Err(format!("{} is not the recorded panel", screen.id));
            }
        }
        for screen in &self.team_screens {
            for target in [&screen.down, &screen.right].into_iter().flatten() {
                if !self.team_screens.iter().any(|s| &s.id == target) {
                    return Err(format!("{} moves to an unrecorded screen", screen.id));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// The recorded empty PLAYER TRANSFER HISTORY page.
    TransferHistory,
    /// The recorded team histories browser.
    TeamBrowse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Leave,
}

pub struct Browser {
    screens: Screens,
    pub stage: Stage,
    pub screen: usize,
}

impl Browser {
    pub fn new() -> Self {
        let screens = Screens::pinned().unwrap_or_else(|_| empty());
        Self {
            screens,
            stage: Stage::TransferHistory,
            screen: 0,
        }
    }

    pub fn screens(&self) -> &Screens {
        &self.screens
    }

    fn current(&self) -> Option<&RecordedScreen> {
        self.screens.team_screens.get(self.screen)
    }

    /// The club and division whose recorded panel is drawn, if any.
    pub fn club(&self) -> Option<&str> {
        self.current().map(|screen| screen.club.as_str())
    }

    pub fn division(&self) -> Option<&str> {
        self.current().map(|screen| screen.division.as_str())
    }

    /// The recorded lines now on screen: the page or the panel, verbatim.
    pub fn page(&self) -> &[String] {
        match self.stage {
            Stage::TransferHistory => &self.screens.transfer_history.lines,
            Stage::TeamBrowse => self
                .current()
                .map(|screen| screen.lines.as_slice())
                .unwrap_or(&[]),
        }
    }

    fn index_of(&self, id: &str) -> Option<usize> {
        self.screens.team_screens.iter().position(|s| s.id == id)
    }

    /// Move to the recorded target, or stay: an unrecorded direction clamps
    /// the way the staff browser turns recorded page to recorded page.
    fn step(&mut self, target: Option<&String>) {
        if let Some(index) = target.and_then(|id| self.index_of(id)) {
            self.screen = index;
        }
    }

    /// The reverse of a recorded move: the screen that moves to mine.
    fn reverse(&self, edge: &dyn Fn(&RecordedScreen) -> &Option<String>) -> Option<String> {
        let mine = self.current().map(|screen| screen.id.clone())?;
        self.screens
            .team_screens
            .iter()
            .find(|screen| edge(screen).as_deref() == Some(mine.as_str()))
            .map(|screen| screen.id.clone())
    }

    pub fn key(&mut self, key: crate::controller::Key) -> Action {
        use crate::controller::Key;
        match self.stage {
            // [confirmed:T53 W044] Down left an empty page; the recorded
            // movement is Enter to the team histories and Esc-exit.
            Stage::TransferHistory => match key {
                Key::Enter => self.stage = Stage::TeamBrowse,
                Key::Escape => return Action::Leave,
                _ => (),
            },
            Stage::TeamBrowse => match key {
                Key::Down => {
                    let down = self.current().and_then(|screen| screen.down.clone());
                    self.step(down.as_ref());
                }
                Key::Up => {
                    let back = self.reverse(&|screen| &screen.down);
                    self.step(back.as_ref());
                }
                Key::Right => {
                    let right = self.current().and_then(|screen| screen.right.clone());
                    self.step(right.as_ref());
                }
                Key::Left => {
                    let back = self.reverse(&|screen| &screen.right);
                    self.step(back.as_ref());
                }
                // [confirmed:T53 W044] Escape returns directly to management.
                Key::Escape => return Action::Leave,
                _ => (),
            },
        }
        Action::None
    }
}

impl Default for Browser {
    fn default() -> Self {
        Self::new()
    }
}

fn empty() -> Screens {
    Screens {
        schema: "history-screens/1".into(),
        research_commit: String::new(),
        source_sha256: BTreeMap::new(),
        statistics_refusal: STATISTICS_REFUSAL.into(),
        seasonal_refusal: SEASONAL_REFUSAL.into(),
        transfer_history: RecordedPage { lines: Vec::new() },
        team_screens: Vec::new(),
        evidence: String::new(),
    }
}

// --- the original's own screens (T200) -----------------------------------------------------------------------------------

use crate::controller::Key;
use crate::original_screen::{club_name, grouped, right, text, Page};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_season::season_end::history::squad_records;

const ENTRY: usize = 18;
const LOG: usize = 9018;

/// Where the player history list and the team histories stand (`0006:0F7B`, `07A1(3)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Histories {
    /// The list's top entry, from 1.
    pub top: usize,
    /// The team page: the division's first place in the table order and the bar's row, from 1.
    pub team: Option<(usize, usize)>,
}

impl Default for Histories {
    fn default() -> Self {
        Self { top: 1, team: None }
    }
}

/// What a key did.
#[derive(Debug, PartialEq, Eq)]
pub enum Turned {
    Stays,
    Leaves,
    /// `space` on the team page: the club's squad.
    Squad,
}

/// The manager's transfer log: its offset in the region and the number of its last entry with a season (`0F84`-`0FBD`).
fn log(world: &World) -> (usize, usize) {
    let image = world.save_bytes();
    let state = &image[Region::State.offset()..];
    let base = Region::Dce2.offset() + LOG * usize::from(state[4].clamp(1, 2) - 1);
    let count = (1..=500)
        .filter(|&i| image[base + ENTRY * i + 15] != 0 || image[base + ENTRY * i + 16] != 0)
        .last()
        .unwrap_or(0);
    (base, count)
}

/// [confirmed: listing `0006:060F`, `0540`, `1B55:1B8E`] the table order as this screen leaves it: from the eightieth
/// place on, the first club that is not of the home country starts a sort of the rest by country (the original writes it
/// back to its table; this screen reads only).
fn places(world: &World) -> Vec<u8> {
    let image = world.save_bytes();
    let mut order = world.table_order().to_vec();
    // the league file's country byte of each of the 176 clubs (`[DS:D7B6]`)
    let countries = &world.league.bytes()[2_934..3_110];
    let country = |club: u8| {
        countries
            .get(usize::from(club).wrapping_sub(1))
            .copied()
            .unwrap_or(0)
    };
    let home = image[Region::HeaderByte.offset()];
    for i in 79..order.len() {
        if country(order[i]) != home {
            let end = order.len() - 1;
            by_country(&mut order, &country, i, end);
        }
    }
    order
}

/// Hoare's quicksort with the middle club's country as the pivot, ascending (`0540`).
fn by_country(order: &mut [u8], country: &dyn Fn(u8) -> u8, lo: usize, hi: usize) {
    let (mut i, mut j) = (lo as isize, hi as isize);
    let pivot = country(order[(lo + hi) >> 1]);
    loop {
        while country(order[i as usize]) < pivot {
            i += 1;
        }
        while country(order[j as usize]) > pivot {
            j -= 1;
        }
        if i <= j {
            order.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
        }
        if i > j {
            break;
        }
    }
    if (lo as isize) < j {
        by_country(order, country, lo, j as usize);
    }
    if i < hi as isize {
        by_country(order, country, i as usize, hi);
    }
}

/// [confirmed: F679 section 3, `0685`] the team page opens on the human's club, without one on the second division's first.
fn opening(world: &World) -> (usize, usize) {
    let club = world.managed_club();
    let place = places(world)
        .iter()
        .enumerate()
        .filter(|(_, &c)| c == club)
        .map(|(i, _)| i)
        .last();
    match place {
        Some(place) if club != 0 => (place / 16 * 16 + 1, place % 16 + 1),
        _ => (17, 1),
    }
}

impl Histories {
    /// [confirmed: F679 sections 2 and 3] the keys of the two screens. `last` is the first place of the last division
    /// (`DS:0002`).
    pub fn key(&mut self, world: &World, last: usize, key: Key) -> Turned {
        let Some((first, bar)) = self.team else {
            let count = log(world).1;
            let end = count.saturating_sub(6).max(1);
            match key {
                Key::Down | Key::Right => self.top = (self.top + 1).min(end),
                Key::Up | Key::Left => self.top = self.top.saturating_sub(1).max(1),
                Key::PageDown => {
                    self.top = if self.top + 7 < count.saturating_sub(6) {
                        self.top + 7
                    } else {
                        end
                    }
                }
                Key::PageUp => self.top = if self.top > 7 { self.top - 7 } else { 1 },
                Key::Home => self.top = 1,
                Key::End => self.top = end,
                Key::Enter => self.team = Some(opening(world)),
                Key::Escape => return Turned::Leaves,
                _ => (),
            }
            return Turned::Stays;
        };
        self.team = Some(match key {
            Key::Up => (first, (bar + 14) % 16 + 1),
            Key::Down => (first, bar % 16 + 1),
            Key::Left => (if first == 1 { last } else { first - 16 }, bar),
            Key::Right => (if first == last { 1 } else { first + 16 }, bar),
            Key::Home => (1, bar),
            Key::End => (last, bar),
            Key::PageUp => (first, 1),
            Key::PageDown => (first, 16),
            Key::Enter => {
                self.team = None;
                return Turned::Stays;
            }
            Key::Escape => return Turned::Leaves,
            Key::Space => return Turned::Squad,
            _ => (first, bar),
        });
        Turned::Stays
    }

    /// The screen as it stands.
    pub fn page(&self, exe: &Exe, world: &World) -> Option<Page> {
        match self.team {
            None => history_page(exe, world, self.top),
            Some((first, bar)) => team_page(exe, world, first, bar),
        }
    }
}

/// The club under the bar of the team page.
pub fn team_club(world: &World, first: usize, bar: usize) -> Option<u8> {
    let at = (first + bar).checked_sub(2)?;
    places(world).get(at).copied().filter(|&club| club != 0)
}

/// [confirmed: F679 section 2, `0006:0C1E`] the player history list from the entry `top`: up to seven framed entries.
pub fn history_page(exe: &Exe, world: &World, top: usize) -> Option<Page> {
    let image = world.save_bytes();
    let mut page = Page::default();
    page.stored(exe, 0x4B7A)?;
    let (base, count) = log(world);
    let start = u32::from(u16::from_le_bytes([
        image[Region::HeaderYear.offset()],
        image[Region::HeaderYear.offset() + 1],
    ]));
    let mut row = 3;
    for i in (top..=top + 6).take_while(|&i| i <= count) {
        let e = &image[base + ENTRY * i..base + ENTRY * (i + 1)];
        if e[5] <= 14 {
            continue;
        }
        page.stored_at(exe, 0x7C7E, (row - 1) * 80 + 1)?;
        let sold = usize::from(e[3]);
        let ink = exe.ds(0x12 + sold, 1)?[0];
        let word = |at: usize| u32::from(u16::from_le_bytes([e[at], e[at + 1]]));
        let season = start + word(15);
        let label = format!(
            "{}/{:02}",
            season.wrapping_sub(2),
            (season.wrapping_sub(1)) % 100
        );
        page.print(row, 2, label.as_bytes(), ink);
        page.print(row, 16, e[17].to_string().as_bytes(), ink);
        page.print(row, 19, &text(exe, 4 + 7 * sold)?, ink);
        page.print(row, 26, &e[0..1], ink);
        let id = u16::from_le_bytes([e[1], e[2]]);
        let surname: Vec<u8> = world.surname(id).chars().map(|c| c as u8).collect();
        page.print(row, 28, &surname, ink);
        page.print(row, 39, &text(exe, 0x14 + 5 * sold)?, ink);
        let club: Vec<u8> = world.club_name(e[4]).chars().map(|c| c as u8).collect();
        page.print(row, 44, &club, ink);
        let fee = i32::from_le_bytes([e[7], e[8], e[9], e[10]]);
        page.print(row, 64, grouped(fee).as_bytes(), ink);
        page.print(row + 1, 10, e[5].to_string().as_bytes(), ink);
        let (games, goals) = (word(11), word(13));
        page.print(row + 1, 24, games.to_string().as_bytes(), ink);
        let keeper = e[6] == 0;
        let scored = if keeper {
            format!("({goals})")
        } else {
            goals.to_string()
        };
        page.print(row + 1, 35, scored.as_bytes(), ink);
        let ratio = ratio(goals, games);
        let ratio = if keeper { format!("({ratio})") } else { ratio };
        let end = usize::from(exe.ds(0x1E + usize::from(keeper), 1)?[0]);
        right(&mut page, row + 1, end, ratio.as_bytes(), ink);
        let position = usize::from(e[6]);
        let colour = exe.ds(0x8708 + position, 1)?[0];
        page.print(row + 1, 60, &text(exe, 0x8724 + 19 * position)?, colour);
        row += 3;
    }
    Some(page)
}

/// [confirmed: `1B55:5634`] `of` over `over` (at least one) to two places.
fn ratio(of: u32, over: u32) -> String {
    let q = of * 100 / over.max(1);
    format!("{}.{:02}", q / 100, q % 100)
}

/// [confirmed: `01EF:49EE`, `06E8:1E98`, `0203`; F679 section 3, F232] the team histories: the division's clubs with the
/// bar, and the barred club's record.
pub fn team_page(exe: &Exe, world: &World, first: usize, bar: usize) -> Option<Page> {
    if !(1..=65).contains(&first)
        || !(1..=16).contains(&bar)
        || !crate::original_screen::whole_league(world)
    {
        return None;
    }
    let image = world.save_bytes();
    let order = places(world).get(first - 1..first + 15)?.to_vec();
    let club = order[bar - 1];
    if club == 0 {
        return None;
    }
    let mut page = Page::default();
    page.stored(exe, 0x4E12)?;
    let level = usize::from(world.division(order[0]));
    let name = |level: usize| -> Vec<u8> {
        world
            .league
            .division_name(level as u8)
            .chars()
            .map(|c| c as u8)
            .collect()
    };
    page.print(3, 3, &name(level), exe.ds(0xA23C + level, 1)?[0]);
    for (&c, row) in order.iter().zip(5..) {
        club_name(&mut page, exe, world, c, row, 3)?;
    }

    page.stored(exe, 0x72DE)?;
    page.stored(exe, 0x6322)?;
    let at = Region::Clubs46.offset() + 46 * (usize::from(club) - 1);
    let record = image.get(at..at + 46)?;
    let number = |page: &mut Page, row: usize, end: usize, value: u16, ink: u8| {
        right(page, row, end, value.to_string().as_bytes(), ink);
    };
    for i in 0..5 {
        let ink = exe.ds(0xA23C + i, 1)?[0];
        page.print(i + 4, 26, &name(i), ink);
        number(&mut page, i + 4, 46, record[i].into(), ink);
    }
    let ink = club_name(&mut page, exe, world, club, 14, 63)?;
    for i in 0..2 {
        let end = usize::from(exe.ds(0x356 + i, 1)?[0]);
        number(&mut page, 3, end, record[5 + i].into(), ink);
        number(&mut page, 4, end, record[7 + i].into(), ink);
    }
    number(&mut page, 11, 51, record[9].into(), ink);
    number(
        &mut page,
        12,
        51,
        u16::from_le_bytes([record[10], record[11]]),
        ink,
    );
    for i in 0..2 {
        let end = usize::from(exe.ds(0x358 + i, 1)?[0]);
        for (row, at) in [(13, 0xC), (14, 0xE), (15, 0x10), (16, 0x12)] {
            number(&mut page, row, end, record[at + i].into(), ink);
        }
    }
    let mut ink = ink;
    for (at, row) in [(0x14, 7), (0x18, 10)] {
        let [other, level, score] = [record[at], record[at + 1], record[at + 2]];
        if other == 0 {
            continue;
        }
        club_name(&mut page, exe, world, 0, row, 61)?;
        let name: Vec<u8> = world.club_name(other).chars().map(|c| c as u8).collect();
        page.print(row, 61, &name, exe.ds(0xA23C + usize::from(level), 1)?[0]);
        let (low, high) = (score & 0xF, score >> 4);
        ink = if low == high {
            6
        } else {
            exe.ds(0x0FE0 + usize::from(low > high), 1)?[0]
        };
        number(&mut page, row, 56, low.into(), ink);
        page.print(row, 58, high.to_string().as_bytes(), ink);
    }
    let _ = ink;
    best_rows(&mut page, exe, world, club)?;
    page.paint(bar + 4, 2, 17, 0x70);
    Some(page)
}

/// [confirmed: F232 items 4 to 6, `06E8:1E98`] the three best players, with the squad offered to the records first; the
/// records themselves stay as they were.
fn best_rows(page: &mut Page, exe: &Exe, world: &World, club: u8) -> Option<()> {
    let mut offered = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone()).ok()?;
    let words = |world: &GuestWorld, region: Region, at: usize| -> [u16; 20] {
        std::array::from_fn(|k| world.u16(region, at + 2 * k))
    };
    let squad = words(&offered, Region::Clubs62, 62 * (usize::from(club) - 1));
    squad_records(&mut offered, squad, club);
    let (human, second) = world.humans();
    if club == human || (second != 0 && club == second) {
        let at = if club == human { 0x58 } else { 0x80 };
        let list = words(&offered, Region::State, at);
        squad_records(&mut offered, list, club);
    }
    for (at, row) in [(0x1C, 19), (0x22, 20), (0x28, 21)] {
        let entry = 46 * (usize::from(club) - 1) + at;
        let value = offered.u16(Region::Clubs46, entry + 2);
        if value == 0 {
            continue;
        }
        let id = offered.u16(Region::Clubs46, entry);
        let position = usize::from(offered.u8(Region::Clubs46, entry + 5));
        let mut label = vec![offered.u8(Region::Clubs46, entry + 4), b' '];
        label.extend(world.surname(id).chars().map(|c| c as u8));
        let ink = exe.ds(0x8708 + position, 1)?[0];
        page.print(row, 49, &label, ink);
        right(page, row, 66, value.to_string().as_bytes(), ink);
    }
    Some(())
}
