//! [designed:T260] The other teams' browser as drawn (`0006:07A1(5)`; F244, F255, F682), the job application, the squad
//! behind Space (`01EF:0F98`; F254, F683) and the bid from it. The Fixture list is the same browser with a club's weeks on
//! the right (`0006:07A1(2)`; F231-F244, F252, F676).
use crate::{
    controller::Key,
    market_screen::{MarketScreen, Mode as Bidding},
    original_screen::{self, club_name, Page},
    player_panel::{self, View},
    squad_screen::{list_column, screen_row},
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::World,
};
use onenil_season::{
    guest_rng,
    machine::Machine,
    menu::{job, watch},
    Unported,
};
use std::sync::Arc;

const CLUBS: usize = 176;
/// The job is offered for the clubs of the first eighty places.
const APPLY: usize = 0x50;

/// [confirmed: F683] the squad's bar goes over all twenty rows, round the ends, and `Insert` turns the panel.
pub(crate) fn bar_key(cursor: &mut usize, panel: &mut View, key: Key) {
    match key {
        Key::Up => *cursor = (*cursor + 18) % 20 + 1,
        Key::Down => *cursor = *cursor % 20 + 1,
        Key::Home | Key::PageUp => *cursor = 1,
        Key::End | Key::PageDown => *cursor = 20,
        Key::Insert => *panel = panel.other(),
        _ => {}
    }
}

/// [confirmed: `0AB9:AC87`, F254 item 3] a club's squad: the list, the panel, the legend and the bar.
pub fn squad_view(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    players: &[usize],
    (cursor, panel): (usize, View),
    buys: bool,
) -> Option<()> {
    list_column(page, exe, world, players)?;
    page.stored(exe, 0x22AC)?;
    let under = *players.get(cursor.checked_sub(1)?)?;
    player_panel::draw(page, exe, world, under, panel)?;
    page.stored(exe, 0x6322)?;
    if buys {
        page.stored(exe, 0x250A)?;
    }
    page.paint(screen_row(cursor), 59, 14, 0x70);
    Some(())
}

#[derive(Clone)]
pub enum Mode {
    Browse,
    /// The question whether to take the job.
    Offer,
    /// A refusal waits for any key.
    Notice,
    /// The squad of the club under the bar.
    Squad,
    Bid(Box<MarketScreen>),
}

#[derive(Clone)]
pub struct TeamsScreen {
    pub machine: Machine,
    pub exe: Arc<Exe>,
    /// The clubs as the browser lists them: the table's order, the foreign clubs sorted by country.
    order: Vec<u8>,
    /// The page's first place (1, 17, ...) and the row on it, 1 to 16.
    pub top: usize,
    pub row: usize,
    /// The middle panel (`DS:0D90`).
    pub view: u8,
    /// The squad's bar (`DS:037E`) and the player panel's page (`DS:9A2A`).
    pub cursor: usize,
    pub panel: View,
    /// The Fixture list's first week in view (`DS:00E2`); `None` for Other teams.
    pub weeks: Option<usize>,
    /// [confirmed: F679 section 3] opened for one club's squad from the team histories: leaving it leaves the screen.
    pub from_history: bool,
    allows_jobs: bool,
    /// [confirmed: F244, archaeology ae1fc87d] The viewer flag disables jobs and squad bids.
    pub(crate) archived: bool,
    pub mode: Mode,
    pub message: String,
    pub revision: u32,
}

fn stopped(stop: Unported) -> String {
    format!("This stops at {}, which is not ported.", stop.0)
}

/// [confirmed: `0006:060F`, `0540`] the table's order; from the first place above 80 whose club is not of the home country,
/// the rest sorted by country with the original's quicksort.
fn order(world: &GuestWorld) -> Vec<u8> {
    let mut list = world.region(Region::TableOrder).to_vec();
    let countries = world.league_region(LeagueRegion::ClubBlockA);
    let country = |club: u8| countries.get(usize::from(club).wrapping_sub(1)).copied();
    let home = world.u8(Region::HeaderByte, 0);
    let first = (0x50..=CLUBS).find(|&p| country(list[p - 1]) != Some(home));
    if let Some(first) = first {
        sort(
            &mut list,
            &|c| country(c).unwrap_or(0),
            first - 1,
            CLUBS - 1,
        );
    }
    list
}

fn sort(list: &mut [u8], key: &dyn Fn(u8) -> u8, lo: usize, hi: usize) {
    let pivot = key(list[(lo + hi) >> 1]);
    let (mut i, mut j) = (lo as isize, hi as isize);
    loop {
        while key(list[i as usize]) < pivot {
            i += 1;
        }
        while key(list[j as usize]) > pivot {
            j -= 1;
        }
        if i <= j {
            list.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
        }
        if i > j {
            break;
        }
    }
    if (lo as isize) < j {
        sort(list, key, lo, j as usize);
    }
    if i < hi as isize {
        sort(list, key, i as usize, hi);
    }
}

/// [confirmed: F277 item 5, `0006:0112`] the points for a win (`DS:DCE0`, the league's byte, saved): 2 when it is 3,
/// else 3.
pub(crate) fn swap_win_points(world: &mut GuestWorld) {
    let points = if world.u8(Region::Dce0, 0) == 3 { 2 } else { 3 };
    world.set_u8(Region::Dce0, 0, points);
}

impl TeamsScreen {
    /// [confirmed: `0006:0685`] it opens on the page of the manager's own club, without one on the second page.
    pub fn open(machine: Machine, exe: Arc<Exe>, view: u8, cursor: usize, panel: View) -> Self {
        let order = order(&machine.world);
        let mut screen = Self {
            machine,
            exe,
            order,
            top: 17,
            row: 1,
            view,
            cursor,
            panel,
            weeks: None,
            from_history: false,
            allows_jobs: true,
            archived: false,
            mode: Mode::Browse,
            message: String::new(),
            revision: 0,
        };
        let own = screen.own();
        if let Some(place) = screen.order.iter().position(|&c| c == own && own != 0) {
            screen.set_place(place);
        }
        screen
    }

    fn set_place(&mut self, place: usize) {
        self.top = place / 16 * 16 + 1;
        self.row = place % 16 + 1;
    }

    /// [confirmed: F244 and F295, onenil-archaeology 88078834] Mode 4 opens on the opponent and offers no jobs.
    pub fn open_opponent(
        machine: Machine,
        exe: Arc<Exe>,
        view: u8,
        cursor: usize,
        panel: View,
        opponent: u8,
    ) -> Self {
        let mut screen = Self::open(machine, exe, view, cursor, panel);
        let place = screen
            .order
            .iter()
            .rposition(|&club| club == opponent)
            .unwrap_or(0);
        screen.set_place(place);
        screen.allows_jobs = false;
        screen
    }

    /// [confirmed: F679 section 3, `01EF:0F98`] the squad of `club` alone, as Space on its team histories opens it.
    pub fn open_club(
        machine: Machine,
        exe: Arc<Exe>,
        view: u8,
        cursor: usize,
        panel: View,
        club: u8,
    ) -> Option<Self> {
        let mut screen = Self::open(machine, exe, view, cursor, panel);
        let place = screen.order.iter().position(|&c| c == club)?;
        screen.set_place(place);
        screen.mode = Mode::Squad;
        screen.from_history = true;
        Some(screen)
    }

    /// [confirmed: `0006:075D`] the Fixture list opens on the sixteen weeks that hold the game's week.
    pub fn open_fixtures(
        machine: Machine,
        exe: Arc<Exe>,
        view: u8,
        cursor: usize,
        panel: View,
    ) -> Self {
        let week = usize::from(machine.world.u8(Region::State, 0));
        let mut screen = Self::open(machine, exe, view, cursor, panel);
        screen.weeks = Some(week.min(0x30) / 16 * 16 + 1);
        screen
    }

    fn own(&self) -> u8 {
        let world = &self.machine.world;
        let turn = usize::from(world.u8(Region::State, 4)).clamp(1, 2);
        world.u8(Region::HumanClubs, turn - 1)
    }

    /// The club under the bar.
    pub fn club(&self) -> u8 {
        self.order[self.top + self.row - 2]
    }

    fn place(&self) -> usize {
        self.top + self.row - 1
    }

    /// The last page's first place (`DS:0003`; the Fixture list's `DS:0002`).
    fn last(&self) -> usize {
        let at = if self.weeks.is_some() { 0x0002 } else { 0x0003 };
        self.exe.ds(at, 1).map_or(161, |b| usize::from(b[0]))
    }

    /// Whether the job can be asked for: not for a club of a human manager, nor below the fifth division's places.
    fn offers(&self) -> bool {
        let club = self.club();
        let humans = (0..2).any(|k| self.machine.world.u8(Region::HumanClubs, k) == club);
        !self.archived && self.allows_jobs && self.place() <= APPLY && !humans
    }

    fn name_of(&self, club: u8) -> String {
        self.machine.world.league().club_name(club)
    }

    /// One key; `true` when the browser is left.
    pub fn key(&mut self, key: Key) -> Result<bool, String> {
        self.revision += 1;
        match &mut self.mode {
            Mode::Browse => return self.browse_key(key),
            Mode::Notice => {
                self.mode = Mode::Browse;
                self.message.clear();
            }
            Mode::Offer => match key {
                Key::Y | Key::Char('y' | 'Y') => {
                    let club = self.club();
                    job::apply(&mut self.machine.world, &mut guest_rng(), club, true)
                        .map_err(stopped)?;
                    return Ok(true);
                }
                Key::N | Key::Char('n' | 'N') | Key::Escape => {
                    self.mode = Mode::Browse;
                    self.message.clear();
                }
                _ => {}
            },
            Mode::Squad => {
                self.squad_key(key);
                return Ok(self.from_history && matches!(self.mode, Mode::Browse));
            }
            Mode::Bid(bid) => {
                bid.key(key)?;
                if bid.mode == Bidding::List {
                    self.machine = bid.machine.clone();
                    self.panel = bid.view;
                    self.mode = Mode::Squad;
                }
            }
        }
        Ok(false)
    }

    fn browse_key(&mut self, key: Key) -> Result<bool, String> {
        let last = self.last();
        if let Some(first) = self.weeks {
            match key {
                Key::PageUp => {
                    self.weeks = Some(if first > 1 { first - 16 } else { first });
                    return Ok(false);
                }
                Key::PageDown => {
                    self.weeks = Some(if first < 0x31 { first + 16 } else { first });
                    return Ok(false);
                }
                _ => {}
            }
        }
        match key {
            Key::Escape => return Ok(true),
            // [confirmed: F277 item 5, `0006:0A2B`] in every mode of the browser; nothing on the screen changes
            Key::Tab => swap_win_points(&mut self.machine.world),
            Key::PageUp => self.row = 1,
            Key::PageDown => self.row = 16,
            Key::Up => self.row = (self.row + 14) % 16 + 1,
            Key::Down => self.row = self.row % 16 + 1,
            Key::Left => self.top = if self.top == 1 { last } else { self.top - 16 },
            Key::Right => self.top = if self.top == last { 1 } else { self.top + 16 },
            Key::Home => self.top = 1,
            Key::End => self.top = last,
            Key::Insert if self.weeks.is_none() => {
                self.view = original_screen::next_view(self.view)
            }
            Key::Space => self.mode = Mode::Squad,
            // [confirmed: F252] Return marks the club's match of the next game week to be watched
            Key::Enter if self.weeks.is_some() => {
                let club = self.club();
                watch::toggle(&mut self.machine.world, club);
            }
            Key::Enter if self.offers() => {
                let club = self.club();
                let name = self.name_of(club);
                if job::interested(&self.machine.world, club).map_err(stopped)? {
                    self.mode = Mode::Offer;
                    self.message = format!("{name} agree to employ you - ok? (Y/N)");
                } else {
                    self.mode = Mode::Notice;
                    self.message = format!("{name} are not interested : hit any key");
                }
            }
            _ => {}
        }
        Ok(false)
    }

    /// Whether the squad in view is another club's, whose players can be bought.
    fn buys(&self) -> bool {
        let own = self.own();
        !self.archived && own != 0 && own != self.club()
    }

    fn player(&self, row: usize) -> u16 {
        let at = 62 * (usize::from(self.club()) - 1) + 2 * (row - 1);
        self.machine.world.u16(Region::Clubs62, at)
    }

    /// [confirmed: F683] Return bids for another club's player.
    fn squad_key(&mut self, key: Key) {
        match key {
            Key::Escape => self.mode = Mode::Browse,
            // [confirmed: the listing `01EF:0FF9`-`103D`] only Escape leaves the squad
            Key::Enter if self.buys() => {
                let player = self.player(self.cursor);
                if player != 0 {
                    let bid = MarketScreen::bid_on(
                        self.machine.clone(),
                        self.exe.clone(),
                        player,
                        self.panel,
                    );
                    match bid {
                        Ok(bid) if bid.mode != Bidding::List => {
                            self.machine = bid.machine.clone();
                            self.mode = Mode::Bid(Box::new(bid));
                        }
                        Ok(_) => {}
                        Err(e) => self.message = e,
                    }
                }
            }
            _ => {
                bar_key(&mut self.cursor, &mut self.panel, key);
                self.machine
                    .set_u8(crate::squad_screen::BAR, self.cursor as u8);
            }
        }
    }

    pub fn page(&self) -> Option<Page> {
        let mut page = Page::default();
        if matches!(self.mode, Mode::Squad | Mode::Bid(_)) {
            self.squad(&mut page)?;
        } else {
            self.browser(&mut page)?;
        }
        if let Mode::Bid(bid) = &self.mode {
            bid.bid_alone(&mut page)?;
        }
        original_screen::message_line(&mut page, &self.message);
        Some(page)
    }

    fn squad(&self, page: &mut Page) -> Option<()> {
        let players: Vec<usize> = (1..=20).map(|row| usize::from(self.player(row))).collect();
        let at = (self.cursor, self.panel);
        squad_view(
            page,
            &self.exe,
            &self.machine.world,
            &players,
            at,
            self.buys(),
        )
    }

    /// [confirmed: `01EF:49EE`, `1B55:345A`, `0AB9:9FD0`] the division's sixteen clubs, the middle panel and the squad of
    /// the club under the bar.
    fn browser(&self, page: &mut Page) -> Option<()> {
        let exe = &*self.exe;
        let guest = &self.machine.world;
        let world = World::new(guest.to_save_bytes(), guest.league().clone()).ok()?;
        page.stored(exe, 0x4E12)?;
        let first = self.order[self.top - 1];
        let level = usize::from(guest.u8(Region::Clubs62, 62 * (usize::from(first) - 1) + 0x37));
        let names = guest.league_region(LeagueRegion::DivisionNames);
        let at = 16 * level;
        let length = usize::from(*names.get(at)?);
        let ink = exe.ds(0xA23C + level, 1)?[0];
        page.print(3, 3, names.get(at + 1..at + 1 + length)?, ink);
        for (k, &club) in self.order.iter().skip(self.top - 1).take(16).enumerate() {
            club_name(page, exe, &world, club, k + 5, 3)?;
        }
        let club = self.club();
        if let Some(first) = self.weeks {
            self.season(page, &world, club, first)?;
            page.paint(self.row + 4, 2, 17, 0x70);
            return Some(());
        }
        page.stored(exe, 0x132E)?;
        page.stored(exe, 0x6346)?;
        match self.view {
            1 => original_screen::club_view(page, exe, &world, club, false)?,
            2 => original_screen::staff_view(page, exe, &world, club)?,
            _ => original_screen::team_view(page, exe, &world, club)?,
        }
        let players: Vec<usize> = (0..20)
            .map(|k| {
                let at = 62 * (usize::from(club) - 1) + 2 * k;
                usize::from(guest.u16(Region::Clubs62, at))
            })
            .collect();
        list_column(page, exe, guest, &players)?;
        if self.offers() {
            page.stored(exe, 0x63A8)?;
        }
        page.paint(self.row + 4, 2, 17, 0x70);
        Some(())
    }

    /// [confirmed: `0006:02CA`; F676 section 2] sixteen weeks of `club`'s season: the tick, the date or the attendance, the
    /// opponent, the venue, the label and the score.
    fn season(&self, page: &mut Page, world: &World, club: u8, first: usize) -> Option<()> {
        let exe = &*self.exe;
        let image = world.save_bytes();
        for stored in [0x4F5E, 0x1AD6, 0x6322] {
            page.stored(exe, stored)?;
        }
        if first < 0x2F {
            page.paint(21, 25, 4, 0x0E);
        }
        if first > 1 {
            page.paint(21, 30, 4, 0x0E);
        }
        let next = usize::from(self.machine.world.u8(Region::State, 0)) + 1;
        let attendances = &image[Region::Dcdc.range()];
        for (line, week) in (first..=(first + 15).min(0x3A)).enumerate() {
            let row = 4 + line;
            let at = 174 * (usize::from(club) - 1) + 3 * (week - 1);
            let entry = image[Region::Clubs174.range()].get(at..at + 3)?;
            let marked = self
                .machine
                .world
                .u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x3A);
            if week == next && marked != 0 {
                page.print(row, 23, &[0xFB], 0x0F);
            }
            let league = exe.ds(0xA26A + week, 1)?[0] == 0;
            let mut ink = exe.ds(0x0DA2 + usize::from(league), 1)?[0];
            // [confirmed: `0006:03BD-0478`] both records of the week are printed in turn, the second over the first
            let mut attended = false;
            for k in 0..2 {
                let at = 232 * k + 4 * (week - 1);
                let record = attendances.get(at..at + 4)?;
                if record[3] == club {
                    let attendance = i32::from(record[0]) * 1000
                        + i32::from(u16::from_le_bytes([record[1], record[2]]));
                    let digits = original_screen::grouped(attendance);
                    original_screen::right(page, row, 30, digits.as_bytes(), ink);
                    attended = true;
                }
            }
            if !attended {
                if week == next {
                    ink |= 0x80;
                }
                let month = usize::from(exe.ds(0x10C7 + week, 1)?[0]);
                let month = original_screen::text(exe, 0x1098 + 4 * month)?;
                page.print(row, 25, &month, ink);
                let day = exe.ds(0x1101 + week, 1)?[0];
                if day != 0 {
                    page.print(row, 29, day.to_string().as_bytes(), ink);
                }
            }
            let label = original_screen::competition(exe, entry[0], week as u8)?;
            page.print(row, 56, &label, ink);
            if entry[1] != 0 {
                club_name(page, exe, world, entry[1], row, 32)?;
                // [confirmed: `232A:039D`] the venue takes the attribute last printed with, the name's
                let venue_ink = page.at(row, 32).1;
                let venue = original_screen::text(exe, 0xA244 + 8 * usize::from(entry[2] & 0xF))?;
                page.print(row, 48, &venue, venue_ink);
            }
            if entry[2] >> 4 > 1 {
                let goals = original_screen::score(world, club, week as u8);
                original_screen::goals_at(page, exe, row, 76, goals)?;
            }
        }
        Some(())
    }
}
