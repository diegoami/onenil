//! [designed:T202] The player's panel in the columns 1 to 54 (`0AB9:95B3`): the details (`8D6F`) and the skills (`1B55:478C`),
//! for any screen that shows a player. The interface is the world, the player and the page.
use crate::original_screen::{right, text, Page};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
};
use onenil_season::{
    transfers,
    week::{
        computer_team::{hardness, load_squad},
        eligibility::cannot_play,
        team_setup::leadership,
    },
};

/// [confirmed: F212 item 1] `DS:9A2A`: which of the two pages the panel shows; `INS` changes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Details,
    Skills,
}

impl View {
    pub fn other(self) -> Self {
        match self {
            Self::Details => Self::Skills,
            Self::Skills => Self::Details,
        }
    }
}

/// [confirmed: `1B55:724A`] the colour of a player: injured, suspended or sent off, on international duty, else the colour of
/// the position asked about.
pub fn colour(exe: &Exe, world: &GuestWorld, player: usize, position: u8) -> Option<u8> {
    let p15 = |k: usize| world.u8(Region::Players15, 15 * player + k);
    Some(if p15(8) == 0 {
        6
    } else if p15(0xB) & 0xA0 != 0 {
        5
    } else if p15(0xB) & 2 != 0 {
        4
    } else {
        exe.ds(0x8708 + usize::from(position), 1)?[0]
    })
}

/// [confirmed: F212] The player's position label at `DS:8724`.
pub fn position_name(exe: &Exe, position: u8) -> Option<Vec<u8>> {
    text(exe, 0x8724 + 0x13 * usize::from(position))
}

/// A byte of a table of the data segment, at an offset that may go below its start, as the original's 16 bits do.
fn table(exe: &Exe, at: usize, index: i32) -> Option<u8> {
    Some(exe.ds((at as i32 + index) as usize & 0xFFFF, 1)?[0])
}

/// A string of the program's code, at an offset of its image.
fn code_string(exe: &Exe, segment: usize, offset: usize) -> Option<Vec<u8>> {
    let at = 16 * segment + offset;
    let image = exe.image();
    let length = usize::from(*image.get(at)?);
    Some(image.get(at + 1..at + 1 + length)?.to_vec())
}

fn number(value: impl ToString) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// Draw the panel of a player (0: the empty panel) of a world that holds its executable.
pub fn draw(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    player: usize,
    view: View,
) -> Option<()> {
    match view {
        View::Details => details(page, exe, world, player),
        View::Skills => skills(page, exe, world, player),
    }
}

/// [confirmed: `1B55:44DC`] a player's surname alone, at most ten letters, as the screens' messages name him.
pub(crate) fn surname_alone(world: &GuestWorld, id: usize) -> String {
    world.league().surname(id as u16).chars().take(10).collect()
}

/// [confirmed: F215, `1B55:478C`] the frame and the 22 bars.
fn skills(page: &mut Page, exe: &Exe, world: &GuestWorld, id: usize) -> Option<()> {
    page.stored(exe, 0x1D5E)?;
    if id == 0 {
        return Some(());
    }
    let p8 = |k: usize| usize::from(world.u8(Region::Players8, 8 * id + k));
    let level = p8(4) + 1;
    for k in 1..=22 {
        let shown = usize::from(exe.ds(0x957D + 22 * p8(7) + k, 1)?[0]);
        let curve = usize::from(exe.ds(0x96B1 + 22 * p8(5) + shown, 1)?[0]);
        page.paint(k + 1, 22, (curve * level) >> 8, 0x70);
    }
    Some(())
}

/// [confirmed: F212, F213, F214, F483; `0AB9:8D6F`] the details, outside a match: every print takes the colour set last
/// (`DS:DD64`), so the order is the original's.
fn details(page: &mut Page, exe: &Exe, world: &GuestWorld, id: usize) -> Option<()> {
    page.stored(exe, 0x6734)?;
    if id == 0 {
        return Some(());
    }
    let p8 = |k: usize| world.u8(Region::Players8, 8 * id + k);
    let p15 = |k: usize| world.u8(Region::Players15, 15 * id + k);
    let signed = |k: usize| i32::from(p15(k) as i8);
    let word = |t: u8| text(exe, 0x8A0C + 16 * usize::from(t));

    // the header
    let mut ink = colour(exe, world, id, p8(6))?;
    page.print(2, 3, &[world.u8(Region::Initials, id)], ink);
    let surname: Vec<u8> = world
        .league()
        .surname(id as u16)
        .chars()
        .map(|c| c as u8)
        .take(10)
        .collect();
    page.print(2, 5, &surname, ink);
    page.print(3, 8, &position_name(exe, p8(6))?, ink);
    let country = usize::from(world.league_region(LeagueRegion::PlayerBlockB)[id]);
    page.print(4, 11, &text(exe, 0x9A2C + 16 * country)?, ink);
    page.print(2, 23, &number(p8(1)), ink);
    let rate = exe.ds(0x9828 + 2 * usize::from(p15(9)), 2)?;
    let wage = u16::from_le_bytes([rate[0], rate[1]]).wrapping_mul(2);
    page.print(4, 47, &number(wage), ink);
    let height = usize::from(exe.ds(0x1290 + usize::from(p8(7)), 1)?[0])
        + usize::from(world.league_region(LeagueRegion::NamePool)[id] % 6);
    page.print(4, 34, &number(height / 12), ink);
    right(page, 4, 37, &number(height % 12), ink);
    if u16::from(p8(1)) >= u16::from(p8(2)) + 5 {
        page.print(11, 32, &code_string(exe, 0x0AB9, 0x8D54)?, ink);
    }

    // the condition words, then their bars over the track
    let confidence = signed(6).min(32);
    page.print(6, 14, &word(table(exe, 0x935B, confidence)?)?, ink);
    let fitness = if p15(8) == 0 { 0 } else { signed(7) };
    page.print(7, 14, &word(table(exe, 0x93A0, fitness)?)?, ink);
    page.print(8, 14, &word(table(exe, 0x93C2, signed(8))?)?, ink);
    let hard = hardness(world, id as u16);
    page.print(9, 14, &word(table(exe, 0x937C, i32::from(hard))?)?, ink);
    let half = |v: i32| usize::try_from((v + 1) / 2).unwrap_or(0);
    if signed(6) < 32 {
        page.paint(6, 14, half(signed(6)), 0x70);
    }
    if p15(8) == 0 {
        page.paint(
            7,
            14,
            usize::try_from(signed(0xE).min(16)).unwrap_or(0),
            0x40,
        );
    } else {
        page.paint(7, 14, half(signed(7)), 0x70);
    }
    page.paint(8, 14, half(signed(8)), 0x70);
    page.paint(9, 14, usize::from(hard), 0x70);

    // the contract, the games and the goals
    page.print(
        11,
        19,
        &text(exe, 0x0BBC + 11 * usize::from(p15(0xD)))?,
        ink,
    );
    page.print(12, 19, &number(p15(0xC)), ink);
    let games = [u16::from(p15(4)), u16::from_le_bytes([p15(0), p15(1)])];
    let goals = [u16::from(p15(5)), u16::from_le_bytes([p15(2), p15(3)])];
    let keeper = p8(7) == 0;
    let bracketed = |value: String| {
        if keeper {
            format!("({value})").into_bytes()
        } else {
            value.into_bytes()
        }
    };
    for (row, (&played, &scored)) in [20, 21].into_iter().zip(games.iter().zip(&goals)) {
        right(page, row, 19, &number(played), ink);
        right(page, row, 27, &bracketed(scored.to_string()), ink);
        let average = u32::from(scored) * 100 / u32::from(played.max(1));
        let mut average = format!("{}.{:02}", average / 100, average % 100);
        average.truncate(10);
        right(page, row, 34, &bracketed(average), ink);
    }

    // the rating
    let club = p8(0);
    let mut squad = load_squad(world, club.max(1)).ok()?;
    squad.attach(id as u16, std::array::from_fn(p8), std::array::from_fn(p15));
    let rating = usize::try_from(squad.value(id as u16, 1) >> 4)
        .unwrap_or(0)
        .min(16);
    if rating == 0 && cannot_play(world, id as u16) {
        page.print(23, 10, &code_string(exe, 0x1B55, 0x4C2D)?, ink);
    } else if p8(1) < 18 {
        page.print(23, 10, &code_string(exe, 0x1B55, 0x4C38)?, ink);
    } else {
        page.print(23, 10, &word(table(exe, 0x938E, rating as i32)?)?, ink);
        page.paint(23, 10, rating, 0x70);
    }

    // the foot and the leadership
    let order = i32::from(table(exe, 0x12BA, (id % 3) as i32)?);
    let foot = table(exe, 0x129E, 14 * order + i32::from(p8(7)))?;
    right(
        page,
        6,
        42,
        &text(exe, 0x0BB0 + 6 * usize::from(foot))?,
        ink,
    );
    let lead = leadership(world, id as u16);
    page.print(7, 42, &word(table(exe, 0x93E4, i32::from(lead))?)?, ink);
    page.paint(7, 42, usize::from(lead.wrapping_mul(10) >> 3), 0x70);

    instructions(page, exe, world, id, ink)?;

    // [confirmed: `1B55:0EE3`] the club's name field: dashes, then the name in the club's colour
    let dashes = exe.ds(0x0F10, 16)?;
    ink = 9;
    page.print(2, 32, dashes.get(1..1 + usize::from(dashes[0]))?, ink);
    if club != 0 {
        let humans = [0, 1].map(|k| world.u8(Region::HumanClubs, k));
        ink = if humans.contains(&club) {
            0x0F
        } else {
            let level = world.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x37);
            table(exe, 0xA23C, i32::from(level as i8))?
        };
        let name: Vec<u8> = world
            .league()
            .club_name(club)
            .chars()
            .map(|c| c as u8)
            .collect();
        page.print(2, 32, &name, ink);
    }

    if p8(1) > 17 {
        ink = colour(exe, world, id, p8(7))?;
        page.print(3, 35, &position_name(exe, p8(7))?, ink);
        ink = colour(exe, world, id, p8(6))?;
        let tables = transfers::Tables::from_world(world)?;
        let value = transfers::default_bid(world, &tables, id);
        page.print(
            12,
            38,
            crate::original_screen::grouped(value).as_bytes(),
            ink,
        );
    }

    // the ticks
    let flags = p15(0xB);
    let ticks = [
        (14, flags & 0x08 != 0),
        (15, flags & 0x80 != 0),
        (16, flags & 0x02 != 0),
        (17, p15(8) == 0),
        (19, flags & 0x04 != 0),
        (20, flags & 0x10 != 0),
        (21, flags & 0x20 != 0),
    ];
    for (row, set) in ticks {
        if set {
            page.print(row, 53, &[0xFB], 0x0E);
        }
    }
    if flags & 1 == 0 {
        page.stored(exe, 0x3EB0)?;
    }
    Some(())
}

/// [confirmed: F213 items 2 and 3, `0AB9:8B0B`, outside a match] the four instructions, each the player's own (`P`) or the
/// club's, and the marking.
fn instructions(page: &mut Page, exe: &Exe, world: &GuestWorld, id: usize, ink: u8) -> Option<()> {
    let p8 = |k: usize| world.u8(Region::Players8, 8 * id + k);
    let own = world.u8(Region::Players15, 15 * id + 0xA);
    let flags = world.u8(Region::Players15, 15 * id + 0xB);
    let club = usize::from(p8(0));
    let team = match club {
        0 => 0,
        _ => world.u8(Region::Clubs62, 62 * (club - 1) + 0x39),
    };
    for i in 1..=4usize {
        let mine = (own >> (i + 3)) & 1 != 0;
        let bit = usize::from((if mine { own } else { team } >> (i - 1)) & 1);
        let at = match (p8(6), i) {
            (0, 1) => 0x0B70 + 16 * bit,
            (0, 3) => 0x0B90 + 16 * bit,
            _ => 0x85E8 + 32 * i + 16 * bit,
        };
        page.print(13 + i, 19, &text(exe, at)?, ink);
        if mine {
            page.print(13 + i, 35, b"P", ink);
        }
    }
    if p8(6) >= 2 {
        if flags & 0x40 != 0 {
            page.print(18, 19, &code_string(exe, 0x0AB9, 0x8A53)?, ink);
            page.print(18, 35, b"P", ink);
        } else {
            let bit = usize::from(team >> 7);
            page.print(18, 19, &text(exe, 0x0B5A + 11 * bit)?, ink);
        }
    }
    Some(())
}
