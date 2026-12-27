//! [designed: T202] The Players screen of a loaded game (`0AB9:CBF0`): the squad list with the original's keys, every
//! action made on the game the week plays (`season::menu`, T257) as it is taken. [confirmed: F250, F462 entry and exit;
//! F254 the cursor; F624 §2.1 the list's rows, colours, keys and words]
//!
//! The screen works on the machine carried from the last week, so what a week leaves outside the save stays with it.
use crate::asking::{self, Dialog};
use crate::controller::Key;
use crate::original_screen::Page;
use crate::{
    contract_screen, original_screen,
    player_panel::{self, View},
    player_screen, youth_screen,
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_season::{
    ask::{Question, Reply},
    guest_rng,
    machine::Machine,
    menu::{player, squad, youth},
    week::{
        finance::WageTables,
        human_contracts::{self, Offer, Refusal},
        menu as main_menu,
    },
    Unported,
};
use std::sync::Arc;

const PLACES: usize = 20;

/// [confirmed: F462] the list in view: the club's squad or the manager's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    Club,
    Own,
}

/// What the keys are doing on the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `N`: the contract screen is up.
    Contract,
    /// Its message on the row 25; then the screen again, or its end.
    Answered {
        over: bool,
        agreed: bool,
    },
    /// The end screen: agreement or disagreement.
    End {
        agreed: bool,
    },
    List,
    /// Return on a player: the next Return says where to put him.
    Picked(List, usize),
    /// `S` asked.
    Sell(usize),
    /// `F` asked, then the pay-off asked.
    Release(usize),
    PayOff(usize),
    /// A notice waits for any key.
    Notice,
    /// [confirmed: F680 §4] `H`: the position of the youth player, then the trial's length.
    Position,
    Trial,
    /// [confirmed: F339] the screen of the player under the list's bar.
    Player,
    /// [confirmed: F333 item 2] his four tactics, from the list's `T` or the player screen's fifth item.
    OwnTactics,
    /// [confirmed: F639] the team's tactics, from the main menu; the cursor is the row, 1 to 8.
    Tactics,
}

/// [confirmed: F207, F582] the contract screen of one player: the game as it was when the screen opened and the offers
/// confirmed since, from which every round is played again, so that the draws are the original's.
#[derive(Clone)]
pub struct Contracting {
    before: Machine,
    row: usize,
    offers: Vec<Offer>,
    pub dialog: Dialog,
}

/// The squad bar's cell, `DS:037E`, the squad page's before the match too.
pub(crate) const BAR: usize = 0x37E;

#[derive(Clone)]
pub struct SquadScreen {
    pub machine: Machine,
    pub exe: Arc<Exe>,
    /// The row under the bar, 1 to 20.
    pub cursor: usize,
    pub mode: Mode,
    /// The words of the row 25, when the screen asks or says something.
    pub message: String,
    pub contract: Option<Box<Contracting>>,
    /// Which page of the panel shows (`DS:9A2A`).
    pub view: View,
    /// The player screen stands under the question or screen in hand.
    on_player: bool,
    /// [confirmed: F339 and T274] The already drawn player-menu item under a release question.
    release_menu_item: Option<usize>,
    /// The game and the list as they were when a message's key was taken: nothing under it is drawn again.
    unmoved: Option<(Box<Machine>, List)>,
    /// The picked place while a player screen or prompt is open.
    held: Option<(List, usize)>,
    /// [confirmed: F462] the list in view: the club's squad or the manager's own (`Left` and `Right`).
    pub list: List,
    /// The youth hire's position (1 to 14, `DS:12E0`) and length (1 to 4, `DS:0BE8`).
    pub youth_line: usize,
    pub weeks: usize,
    /// The player screen's item (`DS:0CD4`) and the tactic in hand (`DS:0C74`), kept between openings.
    pub item: usize,
    pub own_row: usize,
    /// The main menu behind the tactics: its row and the game's name.
    behind: (usize, String),
    /// Changes made, so that the window draws them.
    pub revision: u32,
}

impl SquadScreen {
    /// Opening it puts the first eleven in order (`1B55:7777`).
    pub fn open(mut machine: Machine, exe: Arc<Exe>) -> Result<Self, String> {
        squad::enter(&mut machine.world).map_err(stopped)?;
        // [confirmed: `232A:0EC4`, `0AB9:CCB2`] the bar is where it was left (the program starts it at the first row)
        let cursor = usize::from(machine.u8(BAR)).clamp(1, PLACES);
        Ok(Self {
            machine,
            exe,
            cursor,
            mode: Mode::List,
            message: String::new(),
            contract: None,
            view: View::default(),
            on_player: false,
            release_menu_item: None,
            held: None,
            unmoved: None,
            list: List::Club,
            youth_line: 1,
            weeks: 1,
            item: 1,
            own_row: 1,
            behind: (0, String::new()),
            revision: 0,
        })
    }

    /// [confirmed: F639, F230] `T` at the main menu: the tactics, opening on the row left last. Nothing is sorted.
    pub fn tactics(machine: Machine, exe: Arc<Exe>, row: usize, menu: usize, game: &str) -> Self {
        Self {
            machine,
            exe,
            cursor: row.clamp(1, 8),
            mode: Mode::Tactics,
            message: String::new(),
            contract: None,
            view: View::default(),
            on_player: false,
            release_menu_item: None,
            held: None,
            unmoved: None,
            list: List::Club,
            youth_line: 1,
            weeks: 1,
            item: 1,
            own_row: 1,
            behind: (menu, game.to_owned()),
            revision: 0,
        }
    }

    fn club(&self) -> u8 {
        let world = &self.machine.world;
        let turn = usize::from(world.u8(Region::State, 4)).clamp(1, 2);
        world.u8(Region::HumanClubs, turn - 1)
    }

    /// The player in a row, 0 for none.
    pub fn player_at(&self, row: usize) -> usize {
        self.player_in(self.list, row)
    }

    fn player_in(&self, list: List, row: usize) -> usize {
        let club = usize::from(self.club());
        if club == 0 || !(1..=PLACES).contains(&row) {
            return 0;
        }
        let world = &self.machine.world;
        usize::from(match list {
            List::Club => world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (row - 1)),
            List::Own => {
                let turn = usize::from(world.u8(Region::State, 4));
                world.u16(Region::State, 0x28 * turn + 0x30 + 2 * (row - 1))
            }
        })
    }

    /// A row of the list in view, as the season crate counts rows.
    fn at(list: List, row: usize) -> usize {
        match list {
            List::Club => row,
            List::Own => squad::OWN + row,
        }
    }

    /// [confirmed: `1B55:44DC`] the messages name him by the surname alone.
    fn name(&self, row: usize) -> String {
        player_panel::surname_alone(&self.machine.world, self.player_at(row))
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
        self.unmoved = None;
        self.release_menu_item = None;
        self.mode = if self.on_player {
            Mode::Player
        } else if let Some((list, row)) = self.held.take() {
            Mode::Picked(list, row)
        } else {
            Mode::List
        };
        self.message.clear();
    }

    /// The picked row, when it is in the list in view.
    fn picked_row(&self) -> Option<usize> {
        let (list, row) = match self.mode {
            Mode::Picked(list, row) => Some((list, row)),
            Mode::Sell(_) | Mode::Release(_) | Mode::PayOff(_) | Mode::Notice
                if !self.on_player && self.release_menu_item.is_none() =>
            {
                self.held
            }
            _ => None,
        }?;
        (list == self.list).then_some(row)
    }

    /// One key; `true` when the screen is left, the game then standing at its menu.
    pub fn key(&mut self, key: Key) -> Result<bool, String> {
        self.revision += 1;
        // [confirmed: F624 §1, §2.1] INS turns the panel on the list and on the contract
        if key == Key::Insert
            && matches!(
                self.mode,
                Mode::List | Mode::Picked(..) | Mode::Contract | Mode::Player
            )
        {
            self.view = self.view.other();
            return Ok(false);
        }
        match self.mode {
            // [confirmed: F639 §2] the eight rows wrap; Return flips the row's bit of the club's byte
            Mode::Tactics => match key {
                Key::Up | Key::Left => self.cursor = (self.cursor + 6) % 8 + 1,
                Key::Down | Key::Right => self.cursor = self.cursor % 8 + 1,
                Key::Home | Key::PageUp => self.cursor = 1,
                Key::End | Key::PageDown => self.cursor = 8,
                Key::Enter => {
                    player::team_tactic(&mut self.machine.world, self.cursor as u8);
                }
                Key::Escape => return Ok(true),
                _ => {}
            },
            Mode::Notice => {
                self.back();
                // [confirmed: 96 replay for #568] INS closes the notice and turns the picked list's panel.
                if key == Key::Insert && matches!(self.mode, Mode::Picked(..)) {
                    self.view = self.view.other();
                }
            }
            Mode::Player => self.player_key(key)?,
            // [confirmed: F680, keys] both boxes wrap; Escape leaves the positions, and does nothing to the length
            Mode::Position => match key {
                Key::Up | Key::Left => self.youth_line = (self.youth_line + 12) % 14 + 1,
                Key::Down | Key::Right => self.youth_line = self.youth_line % 14 + 1,
                Key::Home | Key::PageUp => self.youth_line = 1,
                Key::End | Key::PageDown => self.youth_line = 14,
                // [confirmed: 96 replay for #568] The panel view carries into the trial length.
                Key::Enter => self.mode = Mode::Trial,
                Key::Escape => self.back(),
                _ => {}
            },
            Mode::Trial => match key {
                Key::Up | Key::Left => self.weeks = (self.weeks + 2) % 4 + 1,
                Key::Down | Key::Right => self.weeks = self.weeks % 4 + 1,
                Key::Home | Key::PageUp => self.weeks = 1,
                Key::End | Key::PageDown => self.weeks = 4,
                Key::Insert => self.view = self.view.other(),
                Key::Enter => {
                    let tables = youth::Tables::from_world(&self.machine.world)
                        .ok_or("The youth player's tables are missing.")?;
                    youth::hire(
                        &mut self.machine.world,
                        &mut guest_rng(),
                        &tables,
                        self.youth_line as u8 - 1,
                        self.weeks as u8,
                    )
                    .map_err(stopped)?;
                    self.back();
                }
                _ => {}
            },
            // [confirmed: F333 item 2] four rows outside a match; Return takes the tactic round
            Mode::OwnTactics => match key {
                Key::Up | Key::Left => self.own_row = (self.own_row + 2) % 4 + 1,
                Key::Down | Key::Right => self.own_row = self.own_row % 4 + 1,
                Key::Home | Key::PageUp => self.own_row = 1,
                Key::End | Key::PageDown => self.own_row = 4,
                Key::Enter => {
                    let row = Self::at(self.list, self.cursor);
                    player::own_tactic(&mut self.machine.world, row, self.own_row as u8);
                }
                // [confirmed: F333 §3] Insert leaves B271 and sets the panel to Skills.
                Key::Insert => {
                    self.view = View::Skills;
                    self.back();
                }
                Key::Escape => self.back(),
                _ => {}
            },
            Mode::Contract => self.contract_key(key)?,
            // [confirmed: F624 §1] any key closes the message; then the terms again, or the end screen
            Mode::Answered { over, agreed } => {
                self.message.clear();
                if over {
                    self.mode = Mode::End { agreed };
                    self.message = "hit any key".into();
                } else {
                    self.mode = Mode::Contract;
                }
            }
            Mode::End { .. } => {
                self.contract = None;
                self.back();
            }
            Mode::Sell(row) => match answer(key) {
                Some(true) => match {
                    // [confirmed: the routine run, `t260_answers.rs`] the panel says `listed` once the message is gone
                    self.unmoved = Some((Box::new(self.machine.clone()), self.list));
                    player::sell(&mut self.machine.world, Self::at(self.list, row))
                } {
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
                    match squad::release_cost(
                        &self.machine.world,
                        &tables,
                        Self::at(self.list, row),
                    ) {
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
            Mode::Picked(list, from) => match key {
                Key::Enter => {
                    let from = from + if list == List::Own { squad::OWN } else { 0 };
                    let to = Self::at(self.list, self.cursor);
                    player::exchange_picked(&mut self.machine.world, from, to).map_err(stopped)?;
                    self.back();
                }
                Key::Escape => self.back(),
                // [confirmed: F462's correction and F680, onenil-archaeology 88078834]
                // The same list keys still act at the bar. A box can open over the picked place.
                _ => {
                    self.held = Some((list, from));
                    self.mode = Mode::List;
                    let result = self.list_key(key);
                    if self.mode == Mode::List {
                        self.back();
                    }
                    return result;
                }
            },
            Mode::List => return self.list_key(key),
        }
        Ok(false)
    }

    fn open_player(&mut self) {
        self.on_player = true;
        self.view = View::Details;
        self.mode = Mode::Player;
        self.message.clear();
    }

    fn list_key(&mut self, key: Key) -> Result<bool, String> {
        self.unmoved = None;
        let row = self.cursor;
        let empty = self.player_at(row) == 0;
        match key {
            Key::Escape => {
                squad::leave(&mut self.machine.world).map_err(stopped)?;
                main_menu::return_to_menu(&mut self.machine.world);
                return Ok(true);
            }
            Key::Enter if !empty => self.ask(Mode::Picked(self.list, row), ""),
            Key::Char('s' | 'S') if !empty => self.ask_sale(row),
            Key::Char('f' | 'F') if !empty => self.ask_release(row)?,
            Key::Char('u' | 'U') if !empty => self.take_off_market(row)?,
            Key::Char(letter @ ('r' | 'R')) if !empty => {
                if !player::reposition(
                    &mut self.machine.world,
                    Self::at(self.list, row),
                    letter == 'r',
                ) {
                    self.say("Goalkeepers cannot be repositioned : hit any key");
                }
            }
            // [confirmed: the recorded visit `club-position`] back to the club's position at once
            Key::Char('c' | 'C') if !empty => {
                player::club_position(&mut self.machine.world, Self::at(self.list, row));
            }
            Key::Char('n' | 'N') if !empty => self.open_contract(row)?,
            Key::Char('t' | 'T') if !empty => self.own_tactics(),
            Key::Space if !empty => self.open_player(),
            // [confirmed: F462 item 3] the manager's own list comes into view whatever follows
            Key::Char('h' | 'H') => {
                // a refusal stands over the list the key was taken on
                self.unmoved = Some((Box::new(self.machine.clone()), self.list));
                self.list = List::Own;
                match youth::refused(&self.machine.world) {
                    Some(youth::Youth::FullSquad) => {
                        self.say("You have a full squad : hit any key");
                    }
                    Some(youth::Youth::TooMany) => {
                        self.say("Your chairman thinks you have enough trialists : hit any key");
                    }
                    Some(_) => {}
                    None => {
                        self.mode = Mode::Position;
                        self.message.clear();
                    }
                }
            }
            Key::Left | Key::Right => {
                self.list = match self.list {
                    List::Club => List::Own,
                    List::Own => List::Club,
                };
            }
            _ => self.move_bar(key),
        }
        Ok(false)
    }

    /// Play the screen from its opening with the offers confirmed: the machine after it, what it ended in, and the offer
    /// it now asks about when the confirmed ones are not enough.
    fn replay(
        &self,
        before: &Machine,
        row: usize,
        offers: &[Offer],
    ) -> Result<(Machine, player::Contract, Option<Offer>), String> {
        let mut machine = before.clone();
        let tables = WageTables::from_world(&machine.world).ok_or("The wage table is missing.")?;
        let mut given = offers.iter();
        let mut asked = None;
        let done = player::contract(
            &mut machine.world,
            &mut guest_rng(),
            &tables,
            Self::at(self.list, row),
            &mut |offer| {
                let next = given.next().cloned();
                if next.is_none() && asked.is_none() {
                    asked = Some(offer.clone());
                }
                next
            },
        )
        .map_err(stopped)?;
        Ok((machine, done, asked))
    }

    fn dialog(&self, machine: &Machine, id: usize, offer: Offer) -> Dialog {
        let question = Question::Contract {
            player: id as u16,
            offer,
        };
        Dialog::new(asking::asked(&question, &machine.world), Some(&self.exe))
    }

    fn open_contract(&mut self, row: usize) -> Result<(), String> {
        let before = self.machine.clone();
        let (after, done, asked) = self.replay(&before, row, &[])?;
        let id = self.player_at(row);
        match (done, asked) {
            (player::Contract::Youth, _) => {
                // [confirmed: `0AB9:C0DA-C0E4`] the surname alone
                let name = self.name(row);
                self.say(format!("{name} is not 18 yet : hit any key"));
            }
            (_, Some(offer)) => {
                let dialog = self.dialog(&after, id, offer);
                // [confirmed: `0AB9:C0F5`] the panel turns to the details as the screen opens
                self.view = View::Details;
                // the screen's opening has drawn: the game keeps those draws whatever is answered
                self.machine = after;
                self.contract = Some(Box::new(Contracting {
                    before,
                    row,
                    offers: Vec::new(),
                    dialog,
                }));
                self.mode = Mode::Contract;
                self.message.clear();
            }
            _ => self.back(),
        }
        Ok(())
    }

    fn contract_key(&mut self, key: Key) -> Result<(), String> {
        let Some(mut contract) = self.contract.take() else {
            self.back();
            return Ok(());
        };
        match contract.dialog.key(key) {
            None => self.contract = Some(contract),
            // [confirmed: F624 §1] Escape on the length ends the screen with nothing posted
            Some(Reply::Contract(answer)) => {
                let id = self.player_at(contract.row);
                let reason = self.refusal(id, &answer);
                contract.offers.push(answer.clone());
                let (after, done, asked) =
                    self.replay(&contract.before, contract.row, &contract.offers)?;
                self.machine = after;
                let agreed = done == player::Contract::Signed;
                let words = if agreed {
                    "CONTRACT ACCEPTED : hit any key".to_owned()
                } else {
                    match reason {
                        Some(Refusal::Money) => {
                            "REJECTED: not enough money offered : hit any key".into()
                        }
                        Some(Refusal::Internationals) => {
                            "REJECTED: internationals demanded : hit any key".into()
                        }
                        Some(Refusal::Chairman) => {
                            "Your chairman won't release the money : hit any key".into()
                        }
                        Some(Refusal::OwnClub) => {
                            // [confirmed: `0AB9:BB43-BB65`] the surname alone
                            let name = self.name(contract.row);
                            format!("REJECTED: {name} wants to leave : hit any key")
                        }
                        None => "REJECTED : hit any key".into(),
                    }
                };
                let over = asked.is_none();
                if let Some(offer) = asked {
                    contract.dialog = self.dialog(&self.machine, id, offer);
                }
                self.contract = Some(contract);
                self.mode = Mode::Answered { over, agreed };
                self.message = words;
            }
            Some(_) => self.back(),
        }
        Ok(())
    }

    /// Why this answer is refused, by the rule the screen itself judges with.
    fn refusal(&self, id: usize, answer: &Offer) -> Option<Refusal> {
        let tables = WageTables::from_world(&self.machine.world)?;
        let world = &self.machine.world;
        let m = usize::from(world.u8(Region::State, 4));
        let own = world.u8(Region::Players8, 8 * id) == self.club();
        human_contracts::judge(world, &tables, m, id, answer, own, 0)
    }

    /// [confirmed: F680 §2] `S`: a listed player nothing, a youth player a message and no question.
    fn ask_sale(&mut self, row: usize) {
        let id = self.player_at(row);
        let world = &self.machine.world;
        if world.u8(Region::Players15, 15 * id + 0xD) == 2 {
            return;
        }
        if world.u8(Region::Players8, 8 * id + 1) < 0x12 {
            self.say("You can't sell youth players : hit any key");
        } else {
            let name = self.name(row);
            self.ask(Mode::Sell(row), format!("Sell {name}? (Y/N)"));
        }
    }

    /// [confirmed: F680 §1] `F`: a trialist is refused before any question.
    fn ask_release(&mut self, row: usize) -> Result<(), String> {
        let tables = self.wages()?;
        if squad::release_cost(&self.machine.world, &tables, Self::at(self.list, row))
            == squad::Release::Trialist
        {
            self.say("You can't sack trialists : hit any key");
        } else {
            let name = self.name(row);
            self.ask(Mode::Release(row), format!("Get rid of {name}? (Y/N)"));
        }
        Ok(())
    }

    /// [confirmed: F680 §3] `U`: with no weeks left, the contract screen.
    fn take_off_market(&mut self, row: usize) -> Result<(), String> {
        match player::off_market(&mut self.machine.world, Self::at(self.list, row)) {
            player::OffMarket::Refused => self.say("Your chairman won't let you : hit any key"),
            player::OffMarket::Contract => self.open_contract(row)?,
            player::OffMarket::Off | player::OffMarket::Nothing => {}
        }
        Ok(())
    }

    /// [confirmed: F333 item 2, `0AB9:B271`] the player's tactics open on the details.
    fn own_tactics(&mut self) {
        self.view = View::Details;
        self.mode = Mode::OwnTactics;
        self.message.clear();
    }

    /// [confirmed: F339] the eight items: the arrows, Return on one that can be chosen, and the letters of the first seven.
    fn player_key(&mut self, key: Key) -> Result<(), String> {
        let row = self.cursor;
        let drawn_item = self.item;
        let mut upwards = true;
        let chosen = match key {
            Key::Up | Key::Left => {
                self.item = (self.item + 6) % 8 + 1;
                return Ok(());
            }
            Key::Down | Key::Right => {
                self.item = self.item % 8 + 1;
                return Ok(());
            }
            Key::Home | Key::PageUp => {
                self.item = 1;
                return Ok(());
            }
            Key::End | Key::PageDown => {
                self.item = 8;
                return Ok(());
            }
            Key::Escape => 8,
            Key::Enter => self.item,
            // `r` moves him one way, `R` the other
            Key::Char(letter) => {
                upwards = letter != 'R';
                match "rcsutnf".find(letter.to_ascii_lowercase()) {
                    Some(k) => k + 1,
                    None => return Ok(()),
                }
            }
            _ => return Ok(()),
        };
        if key != Key::Escape {
            self.item = chosen;
        }
        let id = self.player_at(row);
        if chosen < 8 && !player_screen::choices(&self.machine.world, id)[chosen - 1] {
            return Ok(());
        }
        match chosen {
            1 => {
                if !player::reposition(&mut self.machine.world, Self::at(self.list, row), upwards) {
                    self.say("Goalkeepers cannot be repositioned : hit any key");
                }
            }
            2 => {
                player::club_position(&mut self.machine.world, Self::at(self.list, row));
            }
            3 => self.ask_sale(row),
            4 => self.take_off_market(row)?,
            5 => self.own_tactics(),
            6 => self.open_contract(row)?,
            // [confirmed: F339 and T274] Keep the drawn menu until the release routine returns.
            7 => {
                self.release_menu_item = Some(drawn_item);
                self.on_player = false;
                self.ask_release(row)?;
            }
            _ => {
                self.on_player = false;
                self.back();
            }
        }
        Ok(())
    }

    /// [confirmed: F254, the listing `232A:0EC4`] the cursor moves over the twenty rows and round the ends.
    /// The bar is kept in `DS:037E` for the next screen.
    fn move_bar(&mut self, key: Key) {
        self.cursor = match key {
            // [confirmed: the routine run, `t260_squad.rs`] the bar goes round the ends
            Key::Up => (self.cursor + PLACES - 2) % PLACES + 1,
            Key::Down => self.cursor % PLACES + 1,
            Key::Home | Key::PageUp => 1,
            Key::End | Key::PageDown => PLACES,
            _ => self.cursor,
        };
        self.machine.set_u8(BAR, self.cursor as u8);
    }

    fn wages(&self) -> Result<WageTables, String> {
        WageTables::from_world(&self.machine.world)
            .ok_or_else(|| "The wage table is missing.".into())
    }

    fn release(&mut self, tables: &WageTables, row: usize) {
        match squad::release(&mut self.machine.world, tables, Self::at(self.list, row)) {
            squad::Release::Refused => {
                self.say("Your chairman won't release the money : hit any key");
            }
            _ => self.back(),
        }
    }

    /// [confirmed: F680 §4] the new player is made before the length is chosen: his panel is that of the hire the game is
    /// about to make, the same draws from the same seed, with no weeks yet.
    fn trial_box(&self, page: &mut Page) -> Option<()> {
        let mut world = self.machine.world.clone();
        let tables = youth::Tables::from_world(&world)?;
        let done = youth::hire(
            &mut world,
            &mut guest_rng(),
            &tables,
            self.youth_line as u8 - 1,
            1,
        );
        let youth::Youth::Hired(id) = done.ok()? else {
            return None;
        };
        let id = usize::from(id);
        world.set_u8(Region::Players15, 15 * id + 0xC, 0);
        youth_screen::length(page, &self.exe, &world, id, self.view, self.weeks)
    }

    /// The screen: the list's frame and rows from the executable; `None` when it does not hold them.
    pub fn page(&self) -> Option<Page> {
        if self.mode == Mode::Tactics {
            return self.tactics_page();
        }
        if let (Mode::Notice, Some((machine, list))) = (self.mode, &self.unmoved) {
            let mut before = self.clone();
            before.machine = (**machine).clone();
            before.list = *list;
            before.unmoved = None;
            return before.page();
        }
        let mut page = Page::default();
        // [confirmed: the routine run, `t260_contract.rs`] from a confirmation's message to the screen's end the page is
        // the game's as the terms were asked, though they are posted already
        let held = matches!(self.mode, Mode::Answered { .. } | Mode::End { .. });
        let world = match &self.contract {
            Some(contract) if held => &contract.before.world,
            _ => &self.machine.world,
        };
        let shown: Vec<usize> = (1..=PLACES).map(|row| self.player_at(row)).collect();
        list_column(&mut page, &self.exe, world, &shown)?;
        page.stored(&self.exe, 0x22AC)?;
        // [confirmed: F254] the panel of the player under the bar.
        // [confirmed: 96 replay for #568] The youth positions open over the panel that was already shown.
        let panel_list = match (self.mode, &self.unmoved) {
            (Mode::Position, Some((_, list))) => *list,
            _ => self.list,
        };
        let under = self.player_in(panel_list, self.cursor);
        player_panel::draw(&mut page, &self.exe, world, under, self.view)?;
        page.stored(&self.exe, 0x4924)?;
        // [confirmed: F462 item 3] `←→-reserves` over the club's list, `←→-first team` over the manager's
        page.stored(
            &self.exe,
            match self.list {
                List::Club => 0x1D0E,
                List::Own => 0x1648,
            },
        )?;
        if self.mode == Mode::Position {
            youth_screen::positions(&mut page, &self.exe, self.youth_line)?;
            return Some(page);
        }
        if self.mode == Mode::Trial {
            self.trial_box(&mut page)?;
            return Some(page);
        }
        if self.mode == Mode::OwnTactics {
            player_panel::draw(&mut page, &self.exe, world, under, self.view)?;
            page.stored(&self.exe, 0x176C)?;
            page.stored(&self.exe, 0x145E)?;
            page.paint(13 + self.own_row, 2, 35, 0x70);
            return Some(page);
        }
        if matches!(self.mode, Mode::Picked(..)) {
            // [confirmed: `0AB9:CDA6-CDBA`] the row 25 then says `PUT HERE`
            page.stored(&self.exe, 0x498C)?;
        }
        if self.list == List::Own {
            // [confirmed: `0AB9:CE0F-CE1F`] the list's own heading, `RESERVES`
            page.stored(&self.exe, 0x1D24)?;
        }
        if let Some(row) = self.picked_row() {
            page.paint(screen_row(row), 59, 14, 0x8F);
        }
        page.paint(screen_row(self.cursor), 59, 14, 0x70);
        if self.contract.is_none() {
            if let Some(item) = self
                .release_menu_item
                .or(self.on_player.then_some(self.item))
            {
                player_screen::draw(&mut page, &self.exe, world, under, self.view, item)?;
            }
        }
        if let Some(contract) = &self.contract {
            // the message and the end screen stand over the terms as they were confirmed, on the fifth field
            let (offer, field) = match (held, contract.offers.last()) {
                (true, Some(offer)) => (offer, 5),
                _ => contract.dialog.contract()?,
            };
            let end = match self.mode {
                Mode::End { agreed } => Some(agreed),
                _ => None,
            };
            contract_screen::draw(
                &mut page,
                &self.exe,
                world,
                self.player_at(contract.row),
                self.view,
                offer,
                field,
                end,
            )?;
        }
        if matches!(self.mode, Mode::End { .. }) {
            // [confirmed: `0AB9:C068`] the stored `press any key`
            page.stored(&self.exe, 0x4EDA)?;
        } else {
            original_screen::message_line(&mut page, &self.message);
        }
        Some(page)
    }
}

impl SquadScreen {
    /// [confirmed: F639 §1] the main menu with the team in the middle, the stored box over its column, the row lit.
    fn tactics_page(&self) -> Option<Page> {
        let world = World::new(
            self.machine.world.to_save_bytes(),
            self.machine.world.league().clone(),
        )
        .ok()?;
        let (menu, game) = &self.behind;
        let mut page = original_screen::main_menu(&self.exe, &world, game, *menu, 3)?;
        page.stored(&self.exe, 0x176C)?;
        page.stored(&self.exe, 0x145E)?;
        // [confirmed: `0AB9:96A5`, `1B55:3323`] the team's box is drawn again each time, over what the two stored blocks put
        // in its columns
        let turn = usize::from(world.save_bytes()[Region::State.offset() + 4]).clamp(1, 2);
        let club = world.save_bytes()[Region::HumanClubs.offset() + turn - 1];
        original_screen::team_view(&mut page, &self.exe, &world, club)?;
        page.paint(15 + self.cursor, 22, 33, 0x70);
        Some(page)
    }
}

/// [confirmed: F624 §2.1, `0AB9:9FD0`] a row of the list on the screen: the eleven on 2 to 12, three substitutes on 14
/// to 16, the rest on 18 to 23.
pub(crate) fn screen_row(k: usize) -> usize {
    k + 1 + usize::from(k > 11) + usize::from(k > 14)
}

/// [confirmed: F624 §2.1, `1B55:1FF1`, `724A`] the list in the columns 58 to 74: the stored frame, each player's initial
/// and surname in the colour of his state or position, and his position's letter (column 74, as the original's routine draws it).
pub(crate) fn list_column(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    players: &[usize],
) -> Option<()> {
    page.stored(exe, 0x3D72)?;
    for (k, &id) in (1..).zip(players) {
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
        // [confirmed: F690] the letter keeps the position's colour: only the name is marked
        page.print(row, 74, exe.ds(0x8716 + role, 1)?, position);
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
