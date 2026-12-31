//! [designed: T257] Row 6, the scout. [confirmed: F210, `01EF:13BD` the walk and `1324` the filter; F211 and F547, `1569` the
//! conditions screen's flags] A screen calls [`open`] (with a scout), [`toggle`] on Return over a flag, [`search`] on DONE,
//! and takes the chosen player to [`super::bid`].
use super::turn;
use crate::transfers::{self, Tables};
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

const CLUB: usize = 62;
/// The manager's 37 condition bytes `K`, at `State + 0x83 + 37 m`.
const CONDITIONS: usize = 0x83;
const LENGTH: usize = 37;
/// The DONE cell and the first of the four pairs, counted from 1 as the screen's cursor.
const DONE: usize = 0x1D;
const PAIRS: std::ops::RangeInclusive<usize> = 0x1E..=0x25;
/// [confirmed: F210 item 3] the list holds at most 400 players.
const LIST: usize = 400;

fn flags(m: usize) -> usize {
    CONDITIONS + LENGTH * m
}

fn scout_word(world: &GuestWorld, club: u8) -> u16 {
    world.u16(Region::Clubs62, CLUB * (usize::from(club) - 1) + 0x2E)
}

/// [derived: F211] The manager's current conditions when the club has a scout.
pub fn conditions(world: &GuestWorld) -> Option<&[u8]> {
    let (m, club) = turn(world)?;
    (scout_word(world, club) != 0)
        .then(|| &world.region(Region::State)[flags(m)..flags(m) + LENGTH])
}

/// Entering the conditions screen: `false` without a club or a scout ("You don't have a scout"). The DONE flag is cleared.
pub fn open(world: &mut GuestWorld) -> bool {
    let Some((m, club)) = turn(world) else {
        return false;
    };
    if scout_word(world, club) == 0 {
        return false;
    }
    world.set_u8(Region::State, flags(m) + DONE - 1, 0);
    true
}

/// [confirmed: F211 item 4] Return with the cursor on `cell` (1 to 37): the flag flips; on a pair, when the pair's first
/// flag is then off, the other cell is set (the steps `DS:A338`), so no key leaves a pair with both off.
pub fn toggle(world: &mut GuestWorld, cell: usize) -> Result<(), Unported> {
    let Some((m, _)) = turn(world) else {
        return Ok(());
    };
    if !(1..=LENGTH).contains(&cell) {
        return Ok(());
    }
    let base = flags(m);
    let value = world.u8(Region::State, base + cell - 1);
    world.set_u8(Region::State, base + cell - 1, u8::from(value == 0));
    if PAIRS.contains(&cell) && world.u8(Region::State, base + cell - (cell & 1) - 1) == 0 {
        let step = world
            .ds(0xA338 + 1 - (cell & 1), 1)
            .ok_or(Unported("DS:A338 (no 1-0.EXE attached)"))?[0] as i8;
        let other = (cell as isize + isize::from(step) - 1) as usize;
        world.set_u8(Region::State, base + other, 1);
    }
    Ok(())
}

fn long(world: &GuestWorld, at: usize) -> Result<i32, Unported> {
    let b = world
        .ds(at, 4)
        .ok_or(Unported("DS:01E8 (no 1-0.EXE attached)"))?;
    Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// [confirmed: F210 item 2, `01EF:1324`] whether `pid` fits the manager's conditions.
fn fits(world: &GuestWorld, t: &Tables, m: usize, club: u8, pid: usize) -> Result<bool, Unported> {
    let k = |i: usize| world.u8(Region::State, flags(m) + i) != 0;
    let p8 = |f: usize| world.u8(Region::Players8, 8 * pid + f);
    let p15 = |f: usize| world.u8(Region::Players15, 15 * pid + f);
    let position = usize::from(p8(7));
    if p8(0) == club || !k(8 + position) {
        return Ok(false);
    }
    let home = world.league_region(LeagueRegion::PlayerBlockB).get(pid)
        == Some(&world.u8(Region::HeaderByte, 0));
    if !k(if home { 0x23 } else { 0x24 }) {
        return Ok(false);
    }
    let age = p8(1);
    let bounds = world
        .ds(0x1E4, 8)
        .ok_or(Unported("DS:01E4 (no 1-0.EXE attached)"))?;
    if !(0..7).any(|i| bounds[i] <= age && age < bounds[i + 1] && k(0x16 + i)) {
        return Ok(false);
    }
    // 4E0C: the hardness
    let hardness = if age < 18 {
        (i32::from(p8(5)) - 1 - 3 * (18 - i32::from(age))).max(0) as u8
    } else {
        p8(5).wrapping_sub(p8(3) & 1)
    };
    if !k(if hardness < 9 { 0x1D } else { 0x1E }) {
        return Ok(false);
    }
    if !k(if (p15(6) as i8) < 0x11 { 0x1F } else { 0x20 }) {
        return Ok(false);
    }
    let energy = p15(7) as i8;
    let unfit = k(0x21) && (p15(8) == 0 || energy < 9);
    let fit = k(0x22) && energy >= 9;
    if !(unfit || fit) {
        return Ok(false);
    }
    let value = transfers::transfer_value(world, t, pid, i32::from(p8(4)));
    // the eight price rows; the original's ninth turn reads a band no value reaches
    for i in 1..=8 {
        let at = 0x1E8 + 4 * i;
        if long(world, at)? <= value && value < long(world, at + 4)? && k(i - 1) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// [confirmed: F210 item 3, `01EF:13BD`] the walk: every other club's twenty places in the order of `DS:D7D6`, then the
/// other manager's own list; the players who fit, in walk order, at most 400. `None` without a club or a scout.
pub fn search(world: &GuestWorld, t: &Tables) -> Result<Option<Vec<u16>>, Unported> {
    let Some((m, club)) = turn(world) else {
        return Ok(None);
    };
    if scout_word(world, club) == 0 {
        return Ok(None);
    }
    let mut list = vec![];
    let mut add = |id: u16| -> Result<(), Unported> {
        if id != 0 && fits(world, t, m, club, usize::from(id))? && list.len() < LIST {
            list.push(id);
        }
        Ok(())
    };
    for place in 0..176 {
        let c = world.u8(Region::TableOrder, place);
        if c == club || c == 0 {
            continue;
        }
        for k in 0..20 {
            add(world.u16(Region::Clubs62, CLUB * (usize::from(c) - 1) + 2 * k))?;
        }
    }
    let other = usize::from(
        world
            .ds(0x20F + m, 1)
            .ok_or(Unported("DS:0210 (no 1-0.EXE attached)"))?[0],
    );
    if (1..=2).contains(&other) && world.u8(Region::HumanClubs, other - 1) != 0 {
        for s in 1..=20 {
            add(world.u16(Region::State, 0x28 * other + 0x30 + 2 * (s - 1)))?;
        }
    }
    Ok(Some(list))
}
