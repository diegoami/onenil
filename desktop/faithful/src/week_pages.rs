//! [designed: T264] Draw the world's pages at each stop and wait for the window's key.
use crate::controller::{Key, Screen};
use crate::cups::{self, Drawn};
use crate::original_screen::{self, Page};
use onenil_campaign::{exe::Exe, guest::GuestWorld, world::World};
use onenil_season::week::presentation::{self, Movement};
use std::cell::RefCell;
use std::sync::mpsc::{self, Sender};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Draw(Drawn),
    Friendly,
    Honours,
    Movement(Movement),
    News,
}

pub struct Pending {
    pub kind: Kind,
    pub page: Page,
    done: Sender<()>,
}

impl Pending {
    pub(crate) fn screen(&self) -> Screen {
        match self.kind {
            Kind::Draw(_) => Screen::CupDraw,
            Kind::Friendly => Screen::FriendlyNotice,
            Kind::Honours => Screen::Honours,
            Kind::Movement(Movement::Promoted) => Screen::Promoted,
            Kind::Movement(Movement::Relegated) => Screen::Relegated,
            Kind::News => Screen::WeekNews,
        }
    }

    pub(crate) fn ends(&self, key: Key) -> bool {
        match self.kind {
            Kind::Draw(drawn) => drawn.ends(key == Key::Insert),
            Kind::Friendly => key == Key::Escape,
            Kind::Honours | Kind::News => true,
            Kind::Movement(_) => key != Key::Insert,
        }
    }

    pub(crate) fn finish(self) {
        let _ = self.done.send(());
    }
}

#[derive(Default)]
pub(crate) struct Presenter {
    last_draw: RefCell<Option<Page>>,
}

impl Presenter {
    pub(crate) fn show(
        &self,
        event: presentation::Page,
        guest: &GuestWorld,
        exe: &Exe,
        display: &Sender<crate::asking::Message>,
    ) {
        let Ok(world) = World::new(guest.to_save_bytes(), guest.league().clone()) else {
            return;
        };
        match event {
            presentation::Page::Results { week, class } => {
                let draws = if class == 0 {
                    cups::league_screens(week, &world)
                } else {
                    let group_week = class == 5 && week > 22 && week < 57;
                    cups::week_screens(week, class, group_week)
                };
                self.draws(draws, &world, exe, display);
            }
            presentation::Page::Draw { kind } => {
                self.draws(cups::drawn_screens(&[kind]), &world, exe, display);
            }
            presentation::Page::Friendly { week, home, away } => {
                if let Some(page) = self
                    .last_draw
                    .borrow()
                    .clone()
                    .and_then(|page| friendly(page, exe, &world, usize::from(week), home, away))
                {
                    show(display, Kind::Friendly, page);
                }
            }
            presentation::Page::Honours { club, award } => {
                if let Some(page) = honours(exe, &world, club, award) {
                    show(display, Kind::Honours, page);
                }
            }
            presentation::Page::SeasonMovement { movement, clubs } => {
                if let Some(page) = movement_page(exe, &world, movement, &clubs) {
                    show(display, Kind::Movement(movement), page);
                }
            }
            presentation::Page::TransferNews => {
                let news = onenil_season::ask::week_news();
                if let Some(page) = original_screen::transfer_news(exe, &world, &news) {
                    show(display, Kind::News, page);
                }
            }
        }
    }

    fn draws(
        &self,
        draws: Vec<Drawn>,
        world: &World,
        exe: &Exe,
        display: &Sender<crate::asking::Message>,
    ) {
        for drawn in draws {
            if let Some(page) = cups::draw_screen(exe, world, drawn) {
                self.last_draw.replace(Some(page.clone()));
                show(display, Kind::Draw(drawn), page);
            }
        }
    }
}

fn show(display: &Sender<crate::asking::Message>, kind: Kind, page: Page) {
    let (done, key) = mpsc::channel();
    if display
        .send(crate::asking::Message::Page(Pending { kind, page, done }))
        .is_ok()
    {
        let _ = key.recv();
    }
}

/// [confirmed: F160, F435 §3] `3CE5` writes row 25 over the draw, with the date and the two club names.
fn friendly(
    mut page: Page,
    exe: &Exe,
    world: &World,
    week: usize,
    home: u8,
    away: u8,
) -> Option<Page> {
    page.stored(exe, 0x26D0)?;
    let ink = exe.ds(0x0DA2 + usize::from(exe.ds(0xA26A + week, 1)?[0] == 0), 1)?[0];
    let month = usize::from(exe.ds(0x10C7 + week, 1)?[0]);
    page.print(
        25,
        25,
        &original_screen::text(exe, 0x1098 + 4 * month)?,
        ink,
    );
    let day = exe.ds(0x1101 + week, 1)?[0];
    if day != 0 {
        page.print(25, 29, day.to_string().as_bytes(), ink);
    }
    let dashes = original_screen::text(exe, 0x0F10)?;
    original_screen::right(&mut page, 25, 49, &dashes, 9);
    let home_name = world.club_name(home);
    let home_name_ink = original_screen::club_ink(exe, world, home)?;
    let home_bytes: Vec<_> = home_name.chars().map(|c| c as u8).collect();
    original_screen::right(&mut page, 25, 49, &home_bytes, home_name_ink);
    original_screen::club_name(&mut page, exe, world, away, 25, 53)?;
    Some(page)
}

/// [confirmed: F292 §3, F487 §2] `6EDF` prints the club and the line `6F7F` selected over the stored picture.
fn honours(exe: &Exe, world: &World, club: u8, award: presentation::Honour) -> Option<Page> {
    use presentation::Honour;
    let mut page = Page::default();
    page.stored(exe, 0x2B70)?;
    original_screen::club_name(&mut page, exe, world, club, 1, 1)?;
    page.stored(exe, 0x4EDA)?;
    let mut line = Vec::new();
    match award {
        Honour::Cup { kind, week } => {
            line.extend(original_screen::text(exe, 0x1318)?);
            line.extend(original_screen::code_text(exe, 0x6F65)?);
            line.extend(cups::title(exe, kind, week)?);
        }
        Honour::Division { level } => {
            line.extend(original_screen::text(exe, 0x1318)?);
            if level == 0 {
                line.extend(original_screen::code_text(exe, 0x6F65)?);
            }
            line.extend(
                world
                    .league
                    .division_name(level)
                    .chars()
                    .map(|code| code as u8),
            );
        }
        Honour::Promotion => line = original_screen::code_text(exe, 0x6F6A)?,
    }
    line.truncate(80);
    page.print(23, 1, &line, 0x0F);
    Some(page)
}

/// [confirmed: F295 §4] `01EF:1FF2` prints the clubs in five blocks, using the block's division ink.
fn movement_page(exe: &Exe, world: &World, movement: Movement, clubs: &[u8; 42]) -> Option<Page> {
    let mut page = Page::default();
    page.stored(
        exe,
        match movement {
            Movement::Promoted => 0x5E10,
            Movement::Relegated => 0x5A8A,
        },
    )?;
    page.stored(exe, 0x5A76)?;
    let (first, second) = world.humans();
    for (level, entries) in clubs.chunks_exact(6).take(5).enumerate() {
        let row = usize::from(exe.ds(if level < 3 { 0x0212 } else { 0x0213 }, 1)?[0]);
        let col = usize::from(exe.ds(0x0214 + level, 1)?[0]);
        let ink = exe.ds(0xA23C + level, 1)?[0];
        let title: Vec<_> = world
            .league
            .division_name(level as u8)
            .chars()
            .map(|c| c as u8)
            .collect();
        page.print(row - 1, col, &title, ink);
        for (offset, club) in entries
            .iter()
            .copied()
            .filter(|&club| club != 0)
            .enumerate()
        {
            let club_ink = if club == first || club == second {
                0x0F
            } else {
                ink
            };
            original_screen::club_name_in_ink(
                &mut page,
                exe,
                world,
                club,
                (row + 1 + offset, col),
                club_ink,
            )?;
        }
    }
    Some(page)
}
