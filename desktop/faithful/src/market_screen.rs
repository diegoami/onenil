//! [designed:T202] The transfer market's list and the bid as drawn (`01EF:0EA4`, `0D49`, `0B1F`; F681, F624 section 3).
//! The list is the scout's too: it takes the players and its title.
use crate::{
    asking::{self, Dialog},
    contract_screen,
    controller::Key,
    original_screen::{self, grouped, text, Page},
    player_panel::{self, View},
    scout_screen,
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::{
    ask::{Question, Reply},
    guest_rng,
    machine::Machine,
    menu::{bid, market, scout},
    transfers,
    week::{
        finance::WageTables,
        human_contracts::{self, Offer, Refusal},
        new_players,
    },
    Unported,
};
use std::sync::Arc;

const PAGE: usize = 20;

/// [confirmed: `01EF:0626`] the list's title: `DS:00E4 + 9 kind`.
pub const FOREIGN: u8 = 0;
pub const DOMESTIC: u8 = 1;
pub const SCOUT: u8 = 2;

/// [confirmed: `232A:0FD7`] where the list stands: its first row shown and the bar's row on the page, both from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub top: usize,
    pub row: usize,
}

impl Default for Place {
    fn default() -> Self {
        Self { top: 1, row: 1 }
    }
}

impl Place {
    /// The entry under the bar, from 1.
    pub fn index(self) -> usize {
        self.top + self.row - 1
    }

    /// The keys of the list: up, down, a page, the ends.
    pub fn key(&mut self, key: Key, count: usize) {
        let Self { mut top, mut row } = *self;
        match key {
            Key::Down if self.index() < count => {
                if row == PAGE {
                    top += 1;
                } else {
                    row += 1;
                }
            }
            Key::Up if self.index() > 1 => {
                if row == 1 {
                    top -= 1;
                } else {
                    row -= 1;
                }
            }
            Key::PageUp if top <= 1 => row = 1,
            Key::PageUp => top = if PAGE + 1 > top { 1 } else { top - PAGE },
            Key::PageDown if top + PAGE - 1 >= count => row = count.min(PAGE),
            Key::PageDown => {
                top = if 2 * PAGE + top > count {
                    count - PAGE + 1
                } else {
                    top + PAGE
                }
            }
            Key::Home => (top, row) = (1, 1),
            Key::End => (top, row) = (count.saturating_sub(PAGE - 1).max(1), count.min(PAGE)),
            _ => {}
        }
        *self = Self { top, row };
    }
}

/// The list in the right column with the panel of the player under the bar.
pub fn list_page(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    players: &[u16],
    kind: u8,
    at: Place,
    view: View,
) -> Option<()> {
    page.stored(exe, 0x317C)?;
    page.print(2, 60, &text(exe, 0x00E4 + 9 * usize::from(kind))?, 7);
    for (line, &id) in players.iter().skip(at.top - 1).take(PAGE).enumerate() {
        player_row(page, exe, world, usize::from(id), line + 4)?;
    }
    // [confirmed: `232A:0167`] the two marks of more list above and below
    if at.index() > 1 {
        page.paint(24, 60, 1, 0x0E);
    }
    if at.index() < players.len() {
        page.paint(24, 61, 1, 0x0E);
    }
    page.paint(at.row + 3, 59, 14, 0x70);
    let under = players.get(at.index() - 1).copied().unwrap_or(0);
    player_panel::draw(page, exe, world, usize::from(under), view)?;
    page.stored(exe, 0x24C4)?;
    if kind == SCOUT {
        page.stored(exe, 0x2B5A)?;
        page.stored(exe, 0x2B64)?;
    }
    Some(())
}

/// [confirmed: `1B55:1FF1`] a player's row: initial, surname and position letter in the colour of `724A`.
fn player_row(page: &mut Page, exe: &Exe, world: &GuestWorld, id: usize, row: usize) -> Option<()> {
    if id == 0 {
        return Some(());
    }
    let position = world.u8(Region::Players8, 8 * id + 6);
    let ink = player_panel::colour(exe, world, id, position)?;
    page.print(row, 60, &[world.u8(Region::Initials, id)], ink);
    let surname: Vec<u8> = world
        .league()
        .surname(id as u16)
        .chars()
        .map(|c| c as u8)
        .collect();
    page.print(row, 62, &surname, ink);
    let letter = exe.ds(0x8716 + usize::from(position), 1)?;
    // [confirmed: F690] the letter keeps the position's colour: only the name is marked
    page.print(
        row,
        74,
        letter,
        exe.ds(0x8708 + usize::from(position), 1)?[0],
    );
    Some(())
}

/// [confirmed: `01EF:0B1F`, `1B55:101E`] the bid screen: the panel, the heading and box, the offer's digits; `refused`
/// leaves the stored `BID REFUSED` of the last answer.
pub fn bid_page(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    player: usize,
    view: View,
    offer: i32,
    refused: bool,
) -> Option<()> {
    player_panel::draw(page, exe, world, player, view)?;
    page.stored(exe, 0x145E)?;
    if refused {
        page.stored(exe, 0x171E)?;
    }
    page.stored(exe, 0x1862)?;
    page.stored(exe, 0x1746)?;
    // from the right: a digit takes two columns, a comma the gap after the digit that follows it
    let mut column = 76;
    let comma_ink = exe.ds(0x0F21, 1)?[0];
    for c in grouped(offer).bytes().rev().take(20) {
        if c == b',' {
            page.print(12, column + 1, &[c], comma_ink);
        } else {
            page.print(12, column, &[c], 0x70);
            column -= 2;
        }
    }
    Some(())
}

/// What the keys are doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// [confirmed: F211] the scout's conditions, the cursor in `cell`.
    Conditions,
    /// "You don't have a scout": any key, and the screen is left.
    NoScout,
    /// "There are no players fitting these conditions": any key, and the conditions again.
    Nobody,
    List,
    /// A message on the row 25, waiting for any key; then the list.
    Notice,
    Bid,
    /// The bid's message, then the bid again.
    Told,
    Contract,
    /// The contract's message; then the terms again, or the end screen.
    Answered {
        over: bool,
        agreed: bool,
    },
    End {
        agreed: bool,
    },
}

#[derive(Clone)]
struct Bidding {
    player: usize,
    screen: bid::Screen,
    offer: i32,
    refused: bool,
}

/// The contract after an accepted bid: the game before Return and the terms confirmed since, played again each time so that
/// the draws are the original's.
#[derive(Clone)]
struct Contracting {
    before: Machine,
    offers: Vec<Offer>,
    dialog: Dialog,
}

#[derive(Clone)]
pub struct MarketScreen {
    pub machine: Machine,
    pub exe: Arc<Exe>,
    pub players: Vec<u16>,
    pub kind: u8,
    pub place: Place,
    pub view: View,
    pub mode: Mode,
    pub message: String,
    /// The conditions' cursor (`DS:01E3`).
    pub cell: usize,
    bidding: Option<Bidding>,
    contract: Option<Box<Contracting>>,
    pub revision: u32,
}

fn stopped(stop: Unported) -> String {
    format!("This stops at {}, which is not ported.", stop.0)
}

impl MarketScreen {
    /// [confirmed: F681 section 1] the main menu's row: `None` without a club, where nothing happens.
    pub fn open(machine: Machine, exe: Arc<Exe>, view: View) -> Option<Self> {
        let kind = market::kind(&machine.world)?;
        let players = market::list(&machine.world, kind);
        Some(Self {
            machine,
            exe,
            players,
            kind,
            place: Place::default(),
            view,
            mode: Mode::List,
            message: String::new(),
            cell: scout_screen::DONE,
            bidding: None,
            contract: None,
            revision: 0,
        })
    }

    /// [confirmed: F211 items 3 and 7, F547] the main menu's `Use scout`: `None` without a club, where nothing happens;
    /// without a scout a message, else the conditions.
    pub fn scout(machine: Machine, exe: Arc<Exe>, view: View) -> Option<Self> {
        let mut screen = Self::open(machine, exe, view)?;
        screen.kind = SCOUT;
        screen.players = Vec::new();
        screen.conditions();
        if screen.mode != Mode::Conditions {
            screen.say(Mode::NoScout, "You don't have a scout : hit any key");
        }
        Some(screen)
    }

    /// The conditions open: the cursor on DONE and DONE cleared.
    fn conditions(&mut self) {
        self.cell = scout_screen::DONE;
        self.message.clear();
        if scout::open(&mut self.machine.world) {
            self.mode = Mode::Conditions;
        }
    }

    /// [confirmed: F210, F211 item 5] the walk; the list from its top, or the message.
    fn search(&mut self) -> Result<(), String> {
        let tables = transfers::Tables::from_world(&self.machine.world)
            .ok_or("The transfer tables are missing.")?;
        self.players = scout::search(&self.machine.world, &tables)
            .map_err(stopped)?
            .unwrap_or_default();
        self.place = Place::default();
        self.mode = Mode::List;
        Ok(())
    }

    fn conditions_key(&mut self, key: Key) -> Result<bool, String> {
        match key {
            Key::Escape => return Ok(true),
            Key::Enter => {
                scout::toggle(&mut self.machine.world, self.cell).map_err(stopped)?;
            }
            _ => self.cell = scout_screen::moved(&self.exe, self.cell, key),
        }
        // [confirmed: F211 item 4] after every key a set DONE starts the search
        let turn = usize::from(self.machine.world.u8(Region::State, 4));
        if self
            .machine
            .world
            .u8(Region::State, 0x83 + 37 * turn + scout_screen::DONE - 1)
            != 0
        {
            self.search()?;
            if self.players.is_empty() {
                self.say(
                    Mode::Nobody,
                    "There are no players fitting these conditions : hit any key",
                );
            }
        }
        Ok(false)
    }

    /// [confirmed: F683] the bid for one player, from a squad's list; in `Mode::List` when it is over.
    pub fn bid_on(
        machine: Machine,
        exe: Arc<Exe>,
        player: u16,
        view: View,
    ) -> Result<Self, String> {
        let mut screen = Self {
            machine,
            exe,
            players: vec![player],
            kind: DOMESTIC,
            place: Place::default(),
            view,
            mode: Mode::List,
            message: String::new(),
            cell: scout_screen::DONE,
            bidding: None,
            contract: None,
            revision: 0,
        };
        screen.open_bid()?;
        Ok(screen)
    }

    /// The player under the bar, 0 for none.
    pub fn under(&self) -> usize {
        usize::from(
            self.players
                .get(self.place.index() - 1)
                .copied()
                .unwrap_or(0),
        )
    }

    /// The bid in hand.
    pub fn offer(&self) -> Option<i32> {
        self.bidding.as_ref().map(|b| b.offer)
    }

    /// [derived: T202] Read the status of the bid and the contract it opened.
    pub fn bid_refused(&self) -> bool {
        self.bidding.as_ref().is_some_and(|bid| bid.refused)
    }

    pub fn contract_dialog(&self) -> Option<&Dialog> {
        self.contract.as_ref().map(|contract| &contract.dialog)
    }

    /// [confirmed: `1B55:44DC`] the messages name him by the surname alone.
    fn name(&self, id: usize) -> String {
        player_panel::surname_alone(&self.machine.world, id)
    }

    fn say(&mut self, mode: Mode, words: impl Into<String>) {
        self.mode = mode;
        self.message = words.into();
    }

    fn to_list(&mut self) {
        self.bidding = None;
        self.contract = None;
        self.mode = Mode::List;
        self.message.clear();
    }

    /// The list made anew, from its top.
    fn relist(&mut self) {
        if self.kind == SCOUT {
            // the walk again; finding nobody it prints nothing (F547)
            if let Err(e) = self.search() {
                self.message = e;
            }
        } else {
            self.players = market::list(&self.machine.world, self.kind);
            self.place = Place::default();
        }
    }

    /// [confirmed: `01EF:0F31-0F5D`] the bid screen is over: a bought player is off the list, which is made anew.
    fn leave_bid(&mut self) {
        let bought = self.bidding.as_ref().is_some_and(|b| {
            let club = self.machine.world.u8(Region::Players8, 8 * b.player);
            let turn = usize::from(self.machine.world.u8(Region::State, 4)).clamp(1, 2);
            club == self.machine.world.u8(Region::HumanClubs, turn - 1)
        });
        if bought {
            self.relist();
        }
        self.to_list();
    }

    /// One key; `true` when the screen is left.
    pub fn key(&mut self, key: Key) -> Result<bool, String> {
        self.revision += 1;
        if key == Key::Insert && matches!(self.mode, Mode::List | Mode::Bid | Mode::Contract) {
            self.view = self.view.other();
            return Ok(false);
        }
        match self.mode {
            Mode::Conditions => return self.conditions_key(key),
            Mode::NoScout => return Ok(true),
            Mode::Nobody => self.conditions(),
            Mode::List => match key {
                Key::Escape if self.kind == SCOUT => self.conditions(),
                Key::Escape => return Ok(true),
                Key::Enter => self.open_bid()?,
                Key::Left | Key::Right if self.kind != SCOUT => {
                    self.kind = if self.kind == DOMESTIC {
                        FOREIGN
                    } else {
                        DOMESTIC
                    };
                    self.relist();
                }
                _ => self.place.key(key, self.players.len()),
            },
            Mode::Notice => self.to_list(),
            Mode::Bid => self.bid_key(key)?,
            Mode::Told => {
                self.mode = Mode::Bid;
                self.message.clear();
            }
            Mode::Contract => self.contract_key(key)?,
            Mode::Answered { over, agreed } => {
                self.message.clear();
                if over {
                    self.say(Mode::End { agreed }, "hit any key");
                } else {
                    self.mode = Mode::Contract;
                }
            }
            Mode::End { .. } => self.leave_bid(),
        }
        Ok(false)
    }

    /// [confirmed: F624 section 3] the gates, then the screen; its price is drawn as it opens.
    fn open_bid(&mut self) -> Result<(), String> {
        let player = self.under();
        if player == 0 {
            return Ok(());
        }
        match bid::gate(&self.machine.world, player).map_err(stopped)? {
            Some(bid::Gate::Full) => {
                self.say(Mode::Notice, "You have a full squad : hit any key");
            }
            Some(bid::Gate::Chairman) => self.say(
                Mode::Notice,
                "Your chairman thinks you have enough players : hit any key",
            ),
            Some(bid::Gate::Unwilling) => {
                let name = self.name(player);
                self.say(
                    Mode::Notice,
                    format!("{name} doesn't want to join you : hit any key"),
                );
            }
            None => {
                let tables = transfers::Tables::from_world(&self.machine.world)
                    .ok_or("The transfer tables are missing.")?;
                if let Some(screen) =
                    bid::open(&mut self.machine.world, &mut guest_rng(), &tables, player)
                {
                    self.view = View::Details;
                    self.bidding = Some(Bidding {
                        player,
                        screen,
                        offer: screen.bid,
                        refused: false,
                    });
                    self.mode = Mode::Bid;
                }
            }
        }
        Ok(())
    }

    fn bid_key(&mut self, key: Key) -> Result<(), String> {
        let step = match key {
            Key::Up => 5,
            Key::Down => 6,
            Key::Left => 7,
            Key::Right => 8,
            Key::Home => 9,
            Key::End => 10,
            Key::PageUp => 11,
            Key::PageDown => 12,
            Key::Escape => {
                self.leave_bid();
                return Ok(());
            }
            Key::Enter => return self.confirm(Vec::new(), None),
            _ => return Ok(()),
        };
        let tables = transfers::Tables::from_world(&self.machine.world)
            .ok_or("The transfer tables are missing.")?;
        if let Some(bidding) = self.bidding.as_mut() {
            // [confirmed: `01EF:0C55`] a price key clears the refusal even at the price limit.
            bidding.refused = false;
            bidding.offer = transfers::step_bid(&tables, bidding.offer, step);
        }
        Ok(())
    }

    /// Play Return from the game before it, with the terms confirmed so far.
    fn replay(
        &self,
        before: &Machine,
        offers: &[Offer],
    ) -> Result<(Machine, bid::Bid, Option<Offer>), String> {
        let bidding = self.bidding.as_ref().ok_or("No bid is open.")?;
        let mut machine = before.clone();
        let wages = WageTables::from_world(&machine.world).ok_or("The wage table is missing.")?;
        let players = new_players::Tables::from_world(&machine.world)
            .ok_or("The new players' tables are missing.")?;
        let mut given = offers.iter();
        let mut asked = None;
        let done = bid::confirm(
            &mut machine.world,
            &mut guest_rng(),
            &wages,
            &players,
            bidding.player,
            bidding.screen,
            bidding.offer,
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

    fn dialog(&self, machine: &Machine, player: usize, offer: Offer) -> Dialog {
        let question = Question::Contract {
            player: player as u16,
            offer,
        };
        Dialog::new(asking::asked(&question, &machine.world), Some(&self.exe))
    }

    /// Return on the bid, or the next round of its contract.
    fn confirm(&mut self, offers: Vec<Offer>, before: Option<Machine>) -> Result<(), String> {
        let before = before.unwrap_or_else(|| self.machine.clone());
        let (after, done, asked) = self.replay(&before, &offers)?;
        let player = self.bidding.as_ref().map_or(0, |b| b.player);
        let answered = offers.last().cloned();
        let reason = answered.as_ref().and_then(|a| self.refusal(player, a));
        self.machine = after;
        match answered {
            // the first Return: the chairman, the club, then the terms
            None => match (done, asked) {
                (bid::Bid::Overruled, _) => self.say(
                    Mode::Told,
                    "Your chairman won't release the money : hit any key",
                ),
                (bid::Bid::Refused, _) => {
                    if let Some(bidding) = self.bidding.as_mut() {
                        bidding.refused = true;
                    }
                }
                (_, Some(offer)) => {
                    let dialog = self.dialog(&self.machine, player, offer);
                    self.view = View::Details;
                    self.contract = Some(Box::new(Contracting {
                        before,
                        offers,
                        dialog,
                    }));
                    self.mode = Mode::Contract;
                }
                _ => {
                    if self.machine.world.u8(Region::Players8, 8 * player + 1) < 0x12 {
                        // [confirmed: `0AB9:C0DA-C0E4`] the surname alone
                        let name = self.name(player);
                        self.say(Mode::Notice, format!("{name} is not 18 yet : hit any key"));
                    } else {
                        self.leave_bid();
                    }
                }
            },
            Some(_) => {
                let agreed = done == bid::Bid::Bought;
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
                            let name = self.name(player);
                            format!("REJECTED: {name} wants to leave : hit any key")
                        }
                        None => "REJECTED : hit any key".into(),
                    }
                };
                let over = asked.is_none();
                let next = asked.map(|offer| self.dialog(&self.machine, player, offer));
                if let Some(contract) = self.contract.as_mut() {
                    contract.offers = offers;
                    if let Some(dialog) = next {
                        contract.dialog = dialog;
                    }
                }
                self.say(Mode::Answered { over, agreed }, words);
            }
        }
        Ok(())
    }

    fn refusal(&self, player: usize, answer: &Offer) -> Option<Refusal> {
        let tables = WageTables::from_world(&self.machine.world)?;
        let world = &self.machine.world;
        let m = usize::from(world.u8(Region::State, 4));
        let fee = self.bidding.as_ref().map_or(0, |b| b.offer);
        human_contracts::judge(world, &tables, m, player, answer, false, fee)
    }

    fn contract_key(&mut self, key: Key) -> Result<(), String> {
        let Some(mut contract) = self.contract.take() else {
            self.leave_bid();
            return Ok(());
        };
        match contract.dialog.key(key) {
            Some(Reply::Contract(answer)) => {
                let mut offers = contract.offers.clone();
                offers.push(answer);
                let before = contract.before.clone();
                self.contract = Some(contract);
                self.confirm(offers, Some(before))?;
            }
            None => self.contract = Some(contract),
            // Escape on the length: the discussions end with nothing posted
            Some(_) => self.leave_bid(),
        }
        Ok(())
    }

    /// The bid's screen, its contract and its message over whatever the page holds.
    pub fn bid_alone(&self, page: &mut Page) -> Option<()> {
        self.overlay(page)?;
        self.foot(page)
    }

    /// [confirmed: the routine run, `t260_contract.rs`] from a confirmation's message to the screen's end nothing under it
    /// is drawn again: the page is the game's as the terms were asked, though they are posted already.
    fn shown(&self) -> &GuestWorld {
        match (&self.contract, self.mode) {
            (Some(contract), Mode::Answered { .. } | Mode::End { .. }) => &contract.before.world,
            _ => &self.machine.world,
        }
    }

    fn overlay(&self, page: &mut Page) -> Option<()> {
        let world = self.shown();
        let Some(bidding) = &self.bidding else {
            return Some(());
        };
        match &self.contract {
            Some(contract) => {
                // the message and the end screen stand over the terms as they were confirmed, on the fifth field
                let (offer, field) = match (self.mode, contract.offers.last()) {
                    (Mode::Answered { .. } | Mode::End { .. }, Some(offer)) => (offer, 5),
                    _ => contract.dialog.contract()?,
                };
                let end = match self.mode {
                    Mode::End { agreed } => Some(agreed),
                    _ => None,
                };
                contract_screen::draw(
                    page,
                    &self.exe,
                    world,
                    bidding.player,
                    self.view,
                    offer,
                    field,
                    end,
                )
            }
            None => bid_page(
                page,
                &self.exe,
                world,
                bidding.player,
                self.view,
                bidding.offer,
                bidding.refused,
            ),
        }
    }

    fn message_line(&self, page: &mut Page) {
        original_screen::message_line(page, &self.message);
    }

    /// The row 25: the message, or on the contract's end screen the stored `press any key` (`0AB9:C068`, `DS:4EDA`).
    fn foot(&self, page: &mut Page) -> Option<()> {
        if matches!(self.mode, Mode::End { .. }) {
            page.stored(&self.exe, 0x4EDA)
        } else {
            self.message_line(page);
            Some(())
        }
    }

    pub fn page(&self) -> Option<Page> {
        let mut page = Page::default();
        let world = self.shown();
        if matches!(self.mode, Mode::Conditions | Mode::Nobody | Mode::NoScout) {
            if self.mode != Mode::NoScout {
                scout_screen::draw(&mut page, &self.exe, world, self.cell)?;
            }
            self.message_line(&mut page);
            return Some(page);
        }
        list_page(
            &mut page,
            &self.exe,
            world,
            &self.players,
            self.kind,
            self.place,
            self.view,
        )?;
        self.overlay(&mut page)?;
        self.foot(&mut page)?;
        Some(page)
    }
}
