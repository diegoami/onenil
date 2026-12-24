//! [designed: T257] `H`, hire a youth player on trial (`1B55:5E79` with its screen `5A60` and the free id `5B3C`).
use super::turn;
use crate::season_end::players::Players;
use crate::transfers::squad_is_full;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// [confirmed: F491 item 1] the screen's lines, the goalkeeper first.
pub const LINES: u8 = 14;

/// What `H` led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Youth {
    /// No club.
    Nothing,
    /// "You have a full squad".
    FullSquad,
    /// "Your chairman thinks you have enough trialists".
    TooMany,
    /// The new player's number.
    Hired(u16),
}

/// The tables the routine reads from the player's `1-0.EXE` (rule 17).
#[derive(Debug, Clone)]
pub struct Tables {
    /// `DS:0D9A`, a string: the lines whose drawn position is checked against the foot.
    pub footed: Vec<u8>,
    /// `DS:0DA6`, 14 bytes a line: each position's weight.
    pub weights: Vec<u8>,
    /// `DS:130A`, by the club's level: the odds of a rating from nowhere.
    pub odds: [u8; 8],
    /// `DS:12BA` and `DS:129E`: the foot of a position.
    pub foot_row: [u8; 3],
    pub foot: Vec<u8>,
}

impl Tables {
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let footed = world.ds(0x0D9A, 12)?;
        Some(Self {
            footed: footed[1..1 + usize::from(footed[0]).min(11)].to_vec(),
            weights: world.ds(0x0DA6, 14 * usize::from(LINES))?.to_vec(),
            odds: world.ds(0x130A, 8)?.try_into().ok()?,
            foot_row: world.ds(0x12BA, 3)?.try_into().ok()?,
            foot: world.ds(0x129E, 14 * 3)?.to_vec(),
        })
    }
}

/// [confirmed: F491 item 4] what stops the screen from opening.
pub fn refused(world: &GuestWorld) -> Option<Youth> {
    let Some((m, club)) = turn(world) else {
        return Some(Youth::Nothing);
    };
    if squad_is_full(world, m) {
        return Some(Youth::FullSquad);
    }
    // [confirmed: F274 item 5, `1B55:59C1`] eleven or more on trial, over both lists
    let base = 62 * (usize::from(club) - 1);
    let words = (0..20)
        .map(|k| world.u16(Region::Clubs62, base + 2 * k))
        .chain((0..20).map(|k| world.u16(Region::State, 0x28 * m + 0x30 + 2 * k)));
    let trialists = words
        .filter(|&id| id != 0 && world.u8(Region::Players15, 15 * usize::from(id) + 0xD) == 3)
        .count();
    (trialists >= 11).then_some(Youth::TooMany)
}

/// [confirmed: F491; `0AB9:95D1`] `H`, the screen's line `line` (0 to 13) chosen and then the trial period (1 to 4, written
/// to the player's contract byte `+0xC`): a new player on trial in the first free place of the manager's own list, else the
/// club's. [confirmed: F668] at a club abroad the youth takes the club's country in memory only
/// ([`GuestWorld::set_nationality`]): a load brings the league file's byte back, and with it another price for him.
pub fn hire(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    line: u8,
    period: u8,
) -> Result<Youth, Unported> {
    if let Some(why) = refused(world) {
        return Ok(why);
    }
    let Some((m, club)) = turn(world) else {
        return Ok(Youth::Nothing);
    };
    if line >= LINES || !(1..=4).contains(&period) {
        return Ok(Youth::Nothing);
    }
    let country = world.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1];
    let abroad = country != world.u8(Region::HeaderByte, 0);
    let mut p = Players::new(world, rng)?;
    // [confirmed: F491 item 2, `5B3C`] the trialists' block
    let mut id = 0xDC0u16.wrapping_add(p.draw(0x190, "1B55:5B43"));
    let mut tried = 0;
    while p.p8(id, 0) != 0 {
        id += 1;
        if id > 0xF50 {
            id = 0xDC1;
        }
        tried += 1;
        if tried > 0x200 {
            return Err(Unported(
                "1B55:5B3C (no free row: the original never returns)",
            ));
        }
    }
    let mut position = line;
    if line != 0 {
        let limit = (p.draw(5, "1B55:5EBA").wrapping_add(9)) as u8 as i8;
        let found = t
            .footed
            .iter()
            .position(|&c| c == line)
            .map_or(0, |i| i + 1);
        let mut draws = 0;
        position = loop {
            draws += 1;
            if draws > 10_000 {
                return Err(Unported(
                    "1B55:5E79 (no position to draw: the original never returns)",
                ));
            }
            let d = p.draw(0xD, "1B55:5EE6");
            p.set_p8(id, 7, d as u8);
            let weight = t.weights[14 * usize::from(line) + usize::from(d)] as i8;
            if weight < limit {
                continue;
            }
            if found != 0 {
                // [confirmed: F200 item 2, `4E81`] the foot of a player at that position
                let row = usize::from(t.foot_row[usize::from(id % 3)]);
                let foot = t.foot[14 * row + usize::from(d)];
                if foot != u8::from(found > 3) {
                    continue;
                }
            }
            break d as u8;
        };
    }
    if abroad {
        // [confirmed: F668, `1B55:1B8E`] in memory only: it is no block of the save
        p.world.set_nationality(usize::from(id), country);
    }
    let class = p.name_class("1B55:5E6B");
    p.world.set_u8(Region::Initials, usize::from(id), class);
    p.clear_player(id);
    // [confirmed: F491 item 3.4] the manager's own list first
    let own = 0x28 * m + 0x30;
    let club_base = 62 * (usize::from(club) - 1);
    let free_own = (0..20).find(|k| p.world.u16(Region::State, own + 2 * k) == 0);
    match free_own {
        Some(k) => p.world.set_u16(Region::State, own + 2 * k, id),
        None => {
            let k = (0..20)
                .find(|k| p.world.u16(Region::Clubs62, club_base + 2 * k) == 0)
                .ok_or(Unported("1B55:5CA9 (no free place)"))?;
            p.world.set_u16(Region::Clubs62, club_base + 2 * k, id);
        }
    }
    p.set_p8(id, 0, club);
    p.set_p8(id, 7, position);
    p.set_p8(id, 6, line);
    let v = p.draw(16, "1B55:6072") as u8;
    p.set_p8(id, 5, v);
    let age = if position == 0 {
        0x11
    } else {
        (p.draw(3, "1B55:608A") as u8).wrapping_add(0xE)
    };
    p.set_p8(id, 1, age);
    p.potential(id);
    // [confirmed: F491 item 3.6] the rating
    let level = p.world.u8(Region::Clubs62, club_base + 0x37);
    let rank = p.world.u8(Region::Clubs62, club_base + 0x33);
    let size = t.odds[usize::from(level.min(7))];
    let rating = if p.draw(u16::from(size), "24BC:0D2A") == 1 {
        p.draw(0xB0, "1B55:60D3")
    } else {
        let chairman = usize::from(p.world.u16(Region::Clubs62, club_base + 0x2E));
        let best = p.world.u8(Region::Dcc8, 4 * chairman + 2);
        let first = p.draw(u16::from(best), "1B55:60F0");
        let second = p.draw(0xB1u16.wrapping_sub(u16::from(rank)), "1B55:6106");
        first.wrapping_add(second)
    };
    let half = (rating.wrapping_add(0x4F) as i16) / 2;
    p.set_p8(id, 3, half as u8);
    p.age_penalty(id);
    let value = p.p8(id, 4);
    let less = p.draw(u16::from(value / 2), "1B55:6130") as u8;
    p.set_p8(id, 4, value.wrapping_sub(less));
    p.fitness(id);
    p.set_p15(id, 9, 0x14);
    p.set_p15(id, 0xD, 3);
    p.role_bits(id);
    // [confirmed: `0AB9:9663-9669`] the trial period's screen, which only Return leaves
    p.set_p15(id, 0xC, period);
    p.world.add_u8(Region::Clubs62, club_base + 0x32, 1);
    Ok(Youth::Hired(id))
}
