//! [designed:T260] The staff browser as drawn (`01EF:3524`, `3377`, `2FF3`; F218, F523, F682), with its hire and sack.
use crate::{
    controller::Key,
    market_screen::Place,
    original_screen::{self, grouped, text, Page},
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::{guest_rng, machine::Machine, menu::staff, week::finance::WageTables};
use std::sync::Arc;

/// What the keys are doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    List,
    Hire(usize),
    Sack(usize),
    /// A refusal waits for any key.
    Notice,
}

#[derive(Clone)]
pub struct StaffScreen {
    pub machine: Machine,
    pub exe: Arc<Exe>,
    /// The rows keep their members through a hire or a sack (F523 item 4): the list of the role in view.
    pub list: Vec<u16>,
    /// The role in view, 1 assistants, 2 physios, 3 scouts (`DS:027F`).
    pub role: usize,
    /// The list's top and row (`DS:027C`, `027E`).
    pub place: Place,
    pub mode: Mode,
    pub message: String,
    pub revision: u32,
}

impl StaffScreen {
    pub fn open(machine: Machine, exe: Arc<Exe>, role: usize, place: Place) -> Option<Self> {
        let role = role.clamp(1, 3);
        let list = staff::list(&machine.world, role)?;
        Some(Self {
            machine,
            exe,
            list,
            role,
            place,
            mode: Mode::List,
            message: String::new(),
            revision: 0,
        })
    }

    /// The member under the bar, 0 past the list's end.
    pub fn under(&self) -> usize {
        usize::from(self.list.get(self.place.index() - 1).copied().unwrap_or(0))
    }

    /// The messages name a member by the surname alone.
    fn name(&self, id: usize) -> String {
        surname(&self.machine.world, id)
    }

    fn done(&mut self) {
        self.mode = Mode::List;
        self.message.clear();
    }

    fn say(&mut self, mode: Mode, words: String) {
        self.mode = mode;
        self.message = words;
    }

    fn turn_role(&mut self, forward: bool) {
        self.role = if forward {
            self.role % 3 + 1
        } else {
            (self.role + 1) % 3 + 1
        };
        if let Some(list) = staff::list(&self.machine.world, self.role) {
            self.list = list;
        }
    }

    /// One key; `true` when the screen is left.
    pub fn key(&mut self, key: Key) -> Result<bool, String> {
        self.revision += 1;
        match self.mode {
            Mode::List => match key {
                Key::Escape => return Ok(true),
                Key::Right | Key::Insert => self.turn_role(true),
                Key::Left | Key::Delete => self.turn_role(false),
                Key::Enter => self.choose(),
                // [confirmed: `3603-3616`] the list's keys over 200 places
                _ => self.place.key(key, 200),
            },
            Mode::Hire(id) | Mode::Sack(id) => match key {
                Key::Y | Key::Char('y' | 'Y') => {
                    if self.mode == Mode::Hire(id) {
                        let tables = WageTables::from_world(&self.machine.world)
                            .ok_or("The wage table is missing.")?;
                        staff::hire(&mut self.machine.world, &mut guest_rng(), &tables, id)
                            .ok_or("The staff tables are missing.")?;
                    } else {
                        staff::sack(&mut self.machine.world, id);
                    }
                    self.done();
                }
                Key::N | Key::Char('n' | 'N') | Key::Escape => self.done(),
                _ => {}
            },
            Mode::Notice => self.done(),
        }
        Ok(false)
    }

    /// [confirmed: F523 item 4] Return: the sack of one's own, else the hire of one who would join.
    fn choose(&mut self) {
        let id = self.under();
        if id == 0 {
            return;
        }
        if staff::is_own(&self.machine.world, id) {
            let name = self.name(id);
            self.say(Mode::Sack(id), format!("Sack {name}? (Y/N)"));
        } else if staff::would_join(&self.machine.world, id) {
            let name = self.name(id);
            self.say(
                Mode::Hire(id),
                format!("{name} agrees to join you. Okay? (Y/N)"),
            );
        } else {
            let name = self.name(id);
            self.say(
                Mode::Notice,
                format!("{name} is not interested in joining you : hit any key"),
            );
        }
    }

    pub fn page(&self) -> Option<Page> {
        let mut page = Page::default();
        draw(
            &mut page,
            &self.exe,
            &self.machine.world,
            &self.list,
            self.role,
            self.place,
        )?;
        original_screen::message_line(&mut page, &self.message);
        Some(page)
    }
}

/// A member's surname (`DS:DCCC + 11 id`, a string with its length).
fn surname(world: &GuestWorld, id: usize) -> String {
    let names = world.region(Region::Names11);
    let at = 11 * id;
    let length = usize::from(names[at]).min(10);
    names[at + 1..at + 1 + length]
        .iter()
        .map(|&b| b as char)
        .collect()
}

/// [derived: F523] A staff member's display name and the terms on their panel.
pub fn member_name(world: &GuestWorld, id: usize) -> String {
    format!(
        "{} {}",
        char::from(world.u8(Region::Dcd4, id)),
        surname(world, id)
    )
}

pub fn member_terms(world: &GuestWorld, id: usize, tables: &WageTables) -> (u16, i32) {
    let at = 4 * id;
    let role = usize::from(world.u8(Region::Dcc8, at + 3));
    let cost =
        u16::from(tables.role_cost[role]).wrapping_mul(u16::from(world.u8(Region::Dcc8, at + 2)));
    let bonus = if world.u8(Region::Dcc8, at) == 0 {
        0
    } else {
        i32::from(cost) * 58
    };
    (cost, bonus)
}

/// [confirmed: `01EF:28E1`] a member's colour: 7 without a team, else the club's.
fn colour(exe: &Exe, world: &GuestWorld, id: usize) -> Option<u8> {
    let team = world.u8(Region::Dcc8, 4 * id);
    if team == 0 {
        return Some(7);
    }
    club_colour(exe, world, team)
}

/// [confirmed: `1B55:0EA2`] 0Fh for a human's club, else the level's colour.
fn club_colour(exe: &Exe, world: &GuestWorld, club: u8) -> Option<u8> {
    if (0..2).any(|k| world.u8(Region::HumanClubs, k) == club) {
        return Some(0x0F);
    }
    let level = world.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x37);
    Some(exe.ds((0xA23C + i32::from(level as i8)) as usize & 0xFFFF, 1)?[0])
}

fn chars(value: &str) -> Vec<u8> {
    value.chars().map(|c| c as u8).collect()
}

fn draw(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    list: &[u16],
    role: usize,
    place: Place,
) -> Option<()> {
    page.stored(exe, 0x6CC2)?;
    for (line, &id) in list.iter().skip(place.top - 1).take(20).enumerate() {
        let id = usize::from(id);
        let ink = colour(exe, world, id)?;
        page.print(line + 4, 11, &[world.u8(Region::Dcd4, id)], ink);
        page.print(line + 4, 13, &chars(&surname(world, id)), ink);
    }
    page.paint(place.row + 3, 10, 14, 0x70);
    let id = usize::from(list.get(place.index() - 1).copied().unwrap_or(0));
    let role_name = |r: usize| text(exe, 0x0279 + 13 * r);
    let own = staff_is_own(world, id);
    if own {
        let image = exe.image();
        let at = 16 * 0x01EF + 0x3372;
        let length = usize::from(*image.get(at)?);
        page.print(23, 44, image.get(at + 1..at + 1 + length)?, 0x0B);
    }
    let ink = colour(exe, world, id)?;
    page.print(23, 49, &chars(&surname(world, id)), ink);
    page.print(21, 43, &role_name(role % 3 + 1)?, 7);
    page.print(22, 43, &role_name((role + 1) % 3 + 1)?, 7);
    page.print(2, 61, &role_name(role)?, 0x70);
    // [confirmed: `232A:0167`] the marks of more list above and below
    if place.index() > 1 {
        page.paint(24, 11, 1, 0x0E);
    }
    if place.index() < 200 {
        page.paint(24, 12, 1, 0x0E);
    }
    panel(page, exe, world, id)?;
    page.stored(exe, 0x6322)?;
    Some(())
}

fn staff_is_own(world: &GuestWorld, id: usize) -> bool {
    staff::is_own(world, id)
}

/// [confirmed: `01EF:2FF3`] the member's panel: the name, the country, the rating's word, the two teams, the cost of a
/// game and the signing-on bonus.
fn panel(page: &mut Page, exe: &Exe, world: &GuestWorld, id: usize) -> Option<()> {
    let p = |k: usize| world.u8(Region::Dcc8, 4 * id + k);
    let mut ink = colour(exe, world, id)?;
    let name = chars(&surname(world, id));
    original_screen::right(page, 5, 75, &name, ink);
    original_screen::right(
        page,
        5,
        75 - name.len() - 1,
        &[world.u8(Region::Dcd4, id)],
        ink,
    );
    let country = usize::from(world.u8(Region::Dcd0, id));
    original_screen::right(page, 7, 75, &text(exe, 0x9A2C + 16 * country)?, ink);
    // [confirmed: `1B55:1D7E`] the rating's word, its first letter a capital
    let kind = usize::from(p(3).max(1));
    let rating = usize::from(p(2)).min(0xB0);
    let step = rating.wrapping_sub(1);
    let entry = if kind == 1 {
        0x0FE1 + step / 8 + 1
    } else {
        0x0FE0 + 12 * kind + step / 16 + 1
    };
    let mut word = text(exe, 0x8A0C + 16 * usize::from(exe.ds(entry, 1)?[0]))?;
    if let Some(first) = word.first_mut() {
        first.make_ascii_uppercase();
    }
    original_screen::right(page, 9, 75, &word, ink);
    for (offset, row, empty) in [(0, 11, 0x2FE3), (1, 13, 0x2FEE)] {
        let team = p(offset);
        if team == 0 {
            let image = exe.image();
            let at = 16 * 0x01EF + empty;
            let length = usize::from(*image.get(at)?);
            original_screen::right(page, row, 75, image.get(at + 1..at + 1 + length)?, ink);
        } else {
            let dashes = exe.ds(0x0F10, 16)?;
            ink = 9;
            original_screen::right(
                page,
                row,
                75,
                dashes.get(1..1 + usize::from(dashes[0]))?,
                ink,
            );
            ink = club_colour(exe, world, team)?;
            let club = chars(&world.league().club_name(team));
            original_screen::right(page, row, 75, &club, ink);
        }
    }
    let tables = WageTables::from_world(world)?;
    let (cost, bonus) = member_terms(world, id, &tables);
    sum(page, exe, 15, i32::from(cost))?;
    sum(page, exe, 17, bonus)
}

/// [confirmed: `1B55:101E`, F224 item 4] a sum into the digit boxes ending at column 76, in attribute 70h.
fn sum(page: &mut Page, exe: &Exe, row: usize, value: i32) -> Option<()> {
    let comma_ink = exe.ds(0x0F21, 1)?[0];
    let mut column = 76;
    for c in grouped(value).bytes().rev().take(20) {
        if c == b',' {
            page.print(row, column + 1, &[c], comma_ink);
        } else {
            page.print(row, column, &[c], 0x70);
            column -= 2;
        }
    }
    Some(())
}
