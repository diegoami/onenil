//! [designed:T202] The week's boxes that stand beside the player's panel, as the original draws them (F648 sections 1 to 3,
//! F624 section 1). The interface is the world, the box with what its keys have changed, and the page.
use crate::{
    contract_screen,
    original_screen::{grouped, message_line, Page},
    player_panel::{self, View},
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::{
    ask::{Question, Said},
    week::human_contracts::{Offer, Refusal},
};

/// What a box's keys have changed: the panel's page, the contract's terms and field, a youth's wage code, and whether the
/// wage was just refused.
pub struct Held<'a> {
    pub view: View,
    pub offer: Option<&'a Offer>,
    pub field: u8,
    pub wage: u8,
    pub refused: bool,
}

/// The initial (the panel's letter before a name).
fn initial(world: &GuestWorld, id: u16) -> u8 {
    world.u8(Region::Initials, usize::from(id))
}

fn surname(world: &GuestWorld, id: u16) -> Vec<u8> {
    world
        .league()
        .surname(id)
        .chars()
        .map(|c| c as u8)
        .collect()
}

/// [confirmed: `1B55:724A`, archaeology F690] the colour of a player's name: by what keeps him out, else his position.
fn ink(exe: &Exe, world: &GuestWorld, id: u16) -> Option<u8> {
    let position = world.u8(Region::Players8, 8 * usize::from(id) + 6);
    player_panel::colour(exe, world, usize::from(id), position)
}

/// The initial and, two cells on, the surname.
fn named(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    id: u16,
    at: (usize, usize),
) -> Option<()> {
    let ink = ink(exe, world, id)?;
    page.print(at.0, at.1, &[initial(world, id)], ink);
    page.print(at.0, at.1 + 2, &surname(world, id), ink);
    Some(())
}

/// [confirmed: F625, archaeology ae1fc87d] The initial and surname of a person named on a job row.
fn job_person(page: &mut Page, world: &GuestWorld, person: usize, column: usize, ink: u8) {
    page.print(25, column, &[world.u8(Region::Dcd4, person)], ink);
    let entry = 11 * person;
    let length = usize::from(world.u8(Region::Names11, entry)).min(10);
    let surname: Vec<u8> = (1..=length)
        .map(|k| world.u8(Region::Names11, entry + k))
        .collect();
    page.print(25, column + 2, &surname, ink);
}

/// [confirmed: `1B55:0EA2`, as F625 item 3] a club's colour: white for a human's, else by its level.
fn club_ink(exe: &Exe, world: &GuestWorld, club: u8) -> Option<u8> {
    let humans = [0, 1].map(|k| world.u8(Region::HumanClubs, k));
    if humans.contains(&club) {
        return Some(0x0F);
    }
    let level = world.u8(Region::Clubs62, 62 * (usize::from(club.max(1)) - 1) + 0x37);
    Some(exe.ds(0xA23C + usize::from(level), 1)?[0])
}

/// [confirmed: F648 section 1] a sum ending on `column`: a digit in every second cell, the comma between.
fn sum(page: &mut Page, exe: &Exe, value: i32, row: usize, mut column: usize) -> Option<()> {
    let comma = exe.ds(0x0F21, 1)?[0];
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

/// A string of the program's code, at an offset of its image.
pub(crate) fn code_string(exe: &Exe, segment: usize, offset: usize) -> Option<Vec<u8>> {
    let at = 16 * segment + offset;
    let image = exe.image();
    let length = usize::from(*image.get(at)?);
    Some(image.get(at + 1..at + 1 + length)?.to_vec())
}

/// [confirmed: F624 section 1] the contract screen's words for a verdict.
pub fn verdict(name: &str, said: Said) -> String {
    let words = match said {
        Said::Under18 => format!("{name} is not 18 yet"),
        Said::Accepted => "CONTRACT ACCEPTED".into(),
        Said::Refused(Refusal::Money) => "REJECTED: not enough money offered".into(),
        Said::Refused(Refusal::Internationals) => "REJECTED: internationals demanded".into(),
        Said::Refused(Refusal::Chairman) => "Your chairman won't release the money".into(),
        Said::Refused(Refusal::OwnClub) => format!("REJECTED: {name} wants to leave"),
    };
    format!("{words} : hit any key")
}

/// Draw the box of `question`; `None` for a question that has no box beside the panel.
pub fn draw(exe: &Exe, world: &GuestWorld, question: &Question, held: &Held) -> Option<Page> {
    draw_on(Page::default(), exe, world, question, held)
}

pub(crate) fn draw_on(
    mut page: Page,
    exe: &Exe,
    world: &GuestWorld,
    question: &Question,
    held: &Held,
) -> Option<Page> {
    let panel =
        |page: &mut Page, id: u16| player_panel::draw(page, exe, world, usize::from(id), held.view);
    match question {
        // [confirmed: F648 section 1, `06E8:36EA`]
        Question::Offer {
            player,
            buyer,
            amount,
            contract,
        } => {
            panel(&mut page, *player)?;
            page.stored(exe, 0x2828)?;
            let dashes = exe.ds(0x0F10, 16)?;
            page.print(4, 61, dashes.get(1..1 + usize::from(dashes[0]))?, 9);
            let club: Vec<u8> = world
                .league()
                .club_name(*buyer)
                .chars()
                .map(|c| c as u8)
                .collect();
            page.print(4, 61, &club, club_ink(exe, world, *buyer)?);
            sum(&mut page, exe, *amount, 12, 76)?;
            named(&mut page, exe, world, *player, (18, 67))?;
            if *contract {
                page.stored(exe, 0x2030)?;
                page.print(25, 22, &surname(world, *player), ink(exe, world, *player)?);
            } else {
                page.print(7, 66, &code_string(exe, 0x06E8, 0x36C8)?, 0x0B);
                page.stored(exe, 0x2004)?;
                page.stored(exe, 0x2060)?;
                page.print(25, 1, &surname(world, *player), ink(exe, world, *player)?);
            }
        }
        // [confirmed: F648 section 2, `06E8:3B6B`]
        Question::Trial { player, .. } => {
            panel(&mut page, *player)?;
            page.stored(exe, 0x2FA4)?;
            page.print(6, 59, &surname(world, *player), ink(exe, world, *player)?);
            let rate = exe.ds(0x9828 + 2 * usize::from(held.wage), 2)?;
            let wage = u16::from_le_bytes([rate[0], rate[1]]).wrapping_mul(2);
            page.print(9, 59, wage.to_string().as_bytes(), 0x0E);
            page.stored(exe, 0x145E)?;
            if held.refused {
                let said = String::from_utf8(code_string(exe, 0x06E8, 0x3B60)?).ok()?;
                message_line(&mut page, &format!("{said} : hit any key"));
            }
        }
        // [confirmed: F648 section 3, `06E8:30CB`, `2FB1`]
        Question::KeepYouth { player } => {
            panel(&mut page, *player)?;
            page.stored(exe, 0x211A)?;
            page.stored(exe, 0x222E)?;
            named(&mut page, exe, world, *player, (7, 59))?;
        }
        // [confirmed: the listing `01EF:00E4`-`00FC`, `06E8:3082`] the same box with the ten weeks' words
        Question::TenWeeks { player } => {
            panel(&mut page, *player)?;
            page.stored(exe, 0x44E4)?;
            page.stored(exe, 0x222E)?;
            named(&mut page, exe, world, *player, (7, 59))?;
        }
        Question::Retiring { player } | Question::Retired { player } => {
            panel(&mut page, *player)?;
            let retired = matches!(question, Question::Retired { .. });
            page.stored(exe, if retired { 0x2098 } else { 0x4872 })?;
            page.stored(exe, 0x4EDA)?;
            named(&mut page, exe, world, *player, (7, 59))?;
        }
        // [confirmed: F625, archaeology ae1fc87d] 39F7 and 3A21 share 3930's job row, with different club columns.
        Question::JobAnnouncement { manager, club } | Question::Job { manager, club } => {
            let announcement = matches!(question, Question::JobAnnouncement { .. });
            let (template, club_column) = if announcement {
                (0x2B28, 52)
            } else {
                (0x1468, 39)
            };
            page.stored(exe, template)?;
            let person = usize::from(world.u16(Region::State, 3 + 2 * usize::from(*manager)));
            job_person(&mut page, world, person, 4, 0x0F);
            let dashes = exe.ds(0x0F10, 16)?;
            page.print(
                25,
                club_column,
                dashes.get(1..1 + usize::from(dashes[0]))?,
                9,
            );
            let name: Vec<u8> = world
                .league()
                .club_name(*club)
                .chars()
                .map(|c| c as u8)
                .collect();
            let ink = club_ink(exe, world, *club)?;
            page.print(25, club_column, &name, ink);
            if announcement {
                let record = 62 * usize::from(club.checked_sub(1)?);
                let person = usize::from(world.u16(Region::Clubs62, record + 0x30));
                job_person(&mut page, world, person, 19, ink | 0x80);
            }
        }
        // [confirmed: F610, `1B55:7090`] five rows from the nineteenth: each league, the club of the month, its manager
        Question::MonthAward => {
            page.stored(exe, 0x716A)?;
            page.stored(exe, 0x4EDA)?;
            for k in 0..5usize {
                let ink = exe.ds(0xA23C + k, 1)?[0];
                let league: Vec<u8> = world
                    .league()
                    .division_name(k as u8)
                    .chars()
                    .map(|c| c as u8)
                    .collect();
                page.print(19 + k, 15, &league, ink);
                let club = world.u8(Region::State, 0x21 + k);
                let dashes = exe.ds(0x0F10, 16)?;
                page.print(19 + k, 51, dashes.get(1..1 + usize::from(dashes[0]))?, 9);
                let attribute = if club == 0 {
                    9
                } else {
                    let name: Vec<u8> = world
                        .league()
                        .club_name(club)
                        .chars()
                        .map(|c| c as u8)
                        .collect();
                    let attribute = club_ink(exe, world, club)?;
                    page.print(19 + k, 51, &name, attribute);
                    attribute
                };
                let person = usize::from(world.u16(Region::State, 0x26 + 2 * k));
                let entry = 11 * person;
                let length = usize::from(world.u8(Region::Names11, entry)).min(10);
                let name: Vec<u8> = (1..=length)
                    .map(|i| world.u8(Region::Names11, entry + i))
                    .collect();
                page.print(19 + k, 32, &name, attribute);
            }
        }
        // [confirmed: F624 section 1]
        Question::Contract { player, .. } => contract_screen::draw(
            &mut page,
            exe,
            world,
            usize::from(*player),
            held.view,
            held.offer?,
            held.field,
            None,
        )?,
        // [confirmed: F624 section 1] the message over the screen as it was confirmed, on its fifth field
        Question::ContractTold {
            player,
            offer,
            said,
        } => {
            if let Some(offer) = offer {
                contract_screen::draw(
                    &mut page,
                    exe,
                    world,
                    usize::from(*player),
                    held.view,
                    offer,
                    5,
                    None,
                )?;
            }
            // the surname alone (`0AB9:BADB`, `C094`)
            let name: String = surname(world, *player)
                .into_iter()
                .map(char::from)
                .collect();
            message_line(&mut page, &verdict(&name, *said));
        }
        Question::ContractOver {
            player,
            offer,
            agreed,
        } => {
            contract_screen::draw(
                &mut page,
                exe,
                world,
                usize::from(*player),
                held.view,
                offer,
                5,
                Some(*agreed),
            )?;
            page.stored(exe, 0x4EDA)?;
        }
        // [confirmed: F648 section 2] the wage's box, the words of its acceptance over it
        Question::YouthSigned { player, wage } => {
            panel(&mut page, *player)?;
            page.stored(exe, 0x2FA4)?;
            page.print(6, 59, &surname(world, *player), ink(exe, world, *player)?);
            let rate = exe.ds(0x9828 + 2 * usize::from(*wage), 2)?;
            let paid = u16::from_le_bytes([rate[0], rate[1]]).wrapping_mul(2);
            page.print(9, 59, paid.to_string().as_bytes(), 0x0E);
            page.stored(exe, 0x30BE)?;
            page.stored(exe, 0x4EDA)?;
        }
        _ => return None,
    }
    Some(page)
}
