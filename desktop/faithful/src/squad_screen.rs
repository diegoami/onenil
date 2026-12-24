//! [designed: T202] The Players screen of a loaded game (`0AB9:CBF0`): the squad list with the original's keys, every
//! action made on the game the week plays (`season::menu`, T257) as it is taken. [confirmed: F250, F462 entry and exit;
//! F254 the cursor; F624 §2.1 the list's rows, colours, keys and words]
//!
//! The screen works on the machine carried from the last week, so what a week leaves outside the save stays with it.
use crate::controller::Key;
use crate::original_screen::Page;
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::{
    machine::Machine,
    menu::{player, squad},
    week::{finance::WageTables, menu as main_menu},
    Unported,
};
use std::sync::Arc;

const PLACES: usize = 20;
const NOT_BUILT: &str = "Not in the window yet.";

/// What the keys are doing on the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    List,
    /// Return on a player: the next Return says where to put him.
    Picked(usize),
    /// `S` asked.
    Sell(usize),
    /// `F` asked, then the pay-off asked.
    Release(usize),
    PayOff(usize),
    /// A notice waits for any key.
    Notice,
}

#[derive(Clone)]
pub struct SquadScreen {
    pub machine: Machine,
    pub exe: Arc<Exe>,
    /// The row under the bar, 1 to 20.
    pub cursor: usize,
    pub mode: Mode,
    /// The words of the row 25, when the screen asks or says something.
    pub message: String,
    /// Changes made, so that the window draws them.
    pub revision: u32,
}

impl SquadScreen {
    /// Opening it puts the first eleven in order (`1B55:7777`).
    pub fn open(mut machine: Machine, exe: Arc<Exe>) -> Result<Self, String> {
        squad::enter(&mut machine.world).map_err(stopped)?;
        Ok(Self {
            machine,
            exe,
            cursor: 1,
            mode: Mode::List,
            message: String::new(),
            revision: 0,
        })
    }

    fn club(&self) -> u8 {
        let world = &self.machine.world;
        let turn = usize::from(world.u8(Region::State, 4)).clamp(1, 2);
        world.u8(Region::HumanClubs, turn - 1)
    }

    /// The player in a row, 0 for none.
    pub fn player_at(&self, row: usize) -> usize {
        let club = usize::from(self.club());
        if club == 0 || !(1..=PLACES).contains(&row) {
            return 0;
        }
        usize::from(
            self.machine
                .world
                .u16(Region::Clubs62, 62 * (club - 1) + 2 * (row - 1)),
        )
    }

    fn name(&self, row: usize) -> String {
        let world = &self.machine.world;
        let id = self.player_at(row);
        let initial = char::from(world.u8(Region::Initials, id));
        format!("{initial} {}", world.league().surname(id as u16))
    }

    fn say(&mut self, words: impl Into<String>) {
        self.mode = Mode::Notice;
        self.message = words.into();
    }

    fn ask(&mut self, mode: Mode, words: impl Into<String>) {
        self.mode = mode;
        self.message = words.into();
    }

    fn back(&mut self) {
        self.mode = Mode::List;
        self.message.clear();
    }

    /// One key; `true` when the screen is left, the game then standing at its menu.
    pub fn key(&mut self, key: Key) -> Result<bool, String> {
        self.revision += 1;
        match self.mode {
            Mode::Notice => self.back(),
            Mode::Sell(row) => match answer(key) {
                Some(true) => match player::sell(&mut self.machine.world, row) {
                    player::Sell::Youth => self.say("You can't sell youth players : hit any key"),
                    player::Sell::Listed => {
                        let name = self.name(row);
                        self.say(format!(
                            "{name} has been placed on the transfer market : hit any key"
                        ));
                    }
                    player::Sell::Nothing => self.back(),
                },
                Some(false) => self.back(),
                None => {}
            },
            Mode::Release(row) => match answer(key) {
                Some(true) => {
                    let tables = self.wages()?;
                    match squad::release_cost(&self.machine.world, &tables, row) {
                        squad::Release::Trialist => {
                            self.say("You can't sack trialists : hit any key");
                        }
                        squad::Release::Costs(0) => self.release(&tables, row),
                        squad::Release::Costs(cost) => self.ask(
                            Mode::PayOff(row),
                            format!("It will cost you {cost}. Ok? (Y/N)"),
                        ),
                        _ => self.back(),
                    }
                }
                Some(false) => self.back(),
                None => {}
            },
            Mode::PayOff(row) => match answer(key) {
                Some(true) => {
                    let tables = self.wages()?;
                    self.release(&tables, row);
                }
                Some(false) => self.back(),
                None => {}
            },
            Mode::Picked(from) => match key {
                Key::Enter => {
                    player::exchange(&mut self.machine.world, from, self.cursor)
                        .map_err(stopped)?;
                    self.back();
                }
                Key::Escape => self.back(),
                _ => self.move_bar(key),
            },
            Mode::List => return self.list_key(key),
        }
        Ok(false)
    }

    fn list_key(&mut self, key: Key) -> Result<bool, String> {
        let row = self.cursor;
        let empty = self.player_at(row) == 0;
        match key {
            Key::Escape => {
                squad::leave(&mut self.machine.world).map_err(stopped)?;
                main_menu::return_to_menu(&mut self.machine.world);
                return Ok(true);
            }
            Key::Enter if !empty => self.ask(Mode::Picked(row), "Where do you want to put him?"),
            Key::Char('s' | 'S') if !empty => {
                // a player already listed is not asked about (`66EE`)
                let id = self.player_at(row);
                if self.machine.world.u8(Region::Players15, 15 * id + 0xD) != 2 {
                    let name = self.name(row);
                    self.ask(Mode::Sell(row), format!("Sell {name}? (Y/N)"));
                }
            }
            Key::Char('f' | 'F') if !empty => {
                let name = self.name(row);
                self.ask(Mode::Release(row), format!("Get rid of {name}? (Y/N)"));
            }
            Key::Char('u' | 'U') if !empty => {
                match player::off_market(&mut self.machine.world, row) {
                    player::OffMarket::Refused => {
                        self.say("Your chairman won't let you : hit any key")
                    }
                    player::OffMarket::Contract => self.say(NOT_BUILT),
                    player::OffMarket::Off | player::OffMarket::Nothing => {}
                }
            }
            Key::Char(letter @ ('r' | 'R')) if !empty => {
                if !player::reposition(&mut self.machine.world, row, letter == 'r') {
                    self.say("Goalkeepers cannot be repositioned : hit any key");
                }
            }
            // [confirmed: the recorded visit `club-position`] back to the club's position at once
            Key::Char('c' | 'C') if !empty => {
                player::club_position(&mut self.machine.world, row);
            }
            // the contract, the youth player, the tactics and the player's screen
            Key::Char('n' | 'N' | 'h' | 'H' | 't' | 'T') | Key::Space => self.say(NOT_BUILT),
            _ => self.move_bar(key),
        }
        Ok(false)
    }

    /// [confirmed: F254] the cursor moves over the twenty rows; Left and Right do nothing. [designed] the ends stop.
    fn move_bar(&mut self, key: Key) {
        self.cursor = match key {
            Key::Up => self.cursor.saturating_sub(1).max(1),
            Key::Down => (self.cursor + 1).min(PLACES),
            Key::Home | Key::PageUp => 1,
            Key::End | Key::PageDown => PLACES,
            _ => self.cursor,
        };
    }

    fn wages(&self) -> Result<WageTables, String> {
        WageTables::from_world(&self.machine.world)
            .ok_or_else(|| "The wage table is missing.".into())
    }

    fn release(&mut self, tables: &WageTables, row: usize) {
        match squad::release(&mut self.machine.world, tables, row) {
            squad::Release::Refused => self.say("Your chairman won't let you : hit any key"),
            _ => self.back(),
        }
    }

    /// The screen: the list's frame and rows from the executable; `None` when it does not hold them.
    pub fn page(&self) -> Option<Page> {
        let mut page = Page::default();
        list_column(&mut page, &self.exe, &self.machine.world, self.club())?;
        page.stored(&self.exe, 0x4924)?;
        page.stored(&self.exe, 0x250A)?;
        if let Mode::Picked(row) = self.mode {
            page.paint(screen_row(row), 59, 14, 0x8F);
        }
        page.paint(screen_row(self.cursor), 59, 14, 0x70);
        if !self.message.is_empty() {
            let text: Vec<u8> = self.message.chars().map(|c| c as u8).take(78).collect();
            let at = (80 - text.len()) / 2 + 1;
            page.print(25, 1, &[0xFE; 80], 3);
            page.print(25, at, &text, 3);
        }
        Some(page)
    }
}

/// [confirmed: F624 §2.1, `0AB9:9FD0`] a row of the list on the screen: the eleven on 2 to 12, three substitutes on 14
/// to 16, the rest on 18 to 23.
pub(crate) fn screen_row(k: usize) -> usize {
    k + 1 + usize::from(k > 11) + usize::from(k > 14)
}

/// [confirmed: F624 §2.1, `1B55:1FF1`, `724A`] the list in the columns 58 to 74: the stored frame, each player's initial
/// and surname in the colour of his state or position, and his position's letter.
pub(crate) fn list_column(page: &mut Page, exe: &Exe, world: &GuestWorld, club: u8) -> Option<()> {
    page.stored(exe, 0x3D72)?;
    if club == 0 {
        return Some(());
    }
    for k in 1..=PLACES {
        let id =
            usize::from(world.u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * (k - 1)));
        if id == 0 {
            continue;
        }
        let role = usize::from(world.u8(Region::Players8, 8 * id + 6));
        let flags = world.u8(Region::Players15, 15 * id + 0xB);
        let position = exe.ds(0x8708 + role, 1)?[0];
        let colour = if world.u8(Region::Players15, 15 * id + 8) == 0 {
            6
        } else if flags & 0xA0 != 0 {
            5
        } else if flags & 2 != 0 {
            4
        } else {
            position
        };
        let row = screen_row(k);
        page.print(row, 60, &[world.u8(Region::Initials, id)], colour);
        let surname: Vec<u8> = world
            .league()
            .surname(id as u16)
            .chars()
            .map(|c| c as u8)
            .take(11)
            .collect();
        page.print(row, 62, &surname, colour);
        page.print(row, 73, exe.ds(0x8716 + role, 1)?, colour);
    }
    Some(())
}

/// `Y` and `N` answer a question; Escape is No; other keys are ignored.
fn answer(key: Key) -> Option<bool> {
    match key {
        Key::Y | Key::Char('y' | 'Y') => Some(true),
        Key::N | Key::Char('n' | 'N') | Key::Escape => Some(false),
        _ => None,
    }
}

fn stopped(stop: Unported) -> String {
    format!("This stops at {}, which is not ported.", stop.0)
}
