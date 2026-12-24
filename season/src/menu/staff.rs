//! [designed: T257] The staff browser's hire and sack (`01EF:3524`, `311D`, `32DE`).
use super::turn;
use crate::week::finance::WageTables;
use crate::week::{awards, human_contracts, staff_ratings};
use crate::GameRng;
use onenil_campaign::guest::{GuestWorld, Region};

/// What Return on a member of staff did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staff {
    /// No club, or no member of staff.
    Nobody,
    /// "… is not interested in joining you".
    NotInterested,
    Hired,
    Sacked,
}

/// [confirmed: F471 item 3, `01EF:2EFA`] the browser's list of one kind of staff (`DS:027F`: 1 assistants, 2 physios,
/// 3 scouts): the clubs' own, the club ranked first (byte `+0x33`) first, then the free entries of the kind's group in
/// order. [confirmed: F523 item 4] the screen builds it when it opens and when the role changes, **not** after a hire or a
/// sack: the rows keep their members, so the window keeps its copy. `None` without the player's `1-0.EXE`.
pub fn list(world: &GuestWorld, kind: usize) -> Option<Vec<u16>> {
    let windows = awards::Tables::from_world(world)?.windows;
    Some(list_with(world, kind, windows.get(kind)?.wrapping_sub(1)))
}

/// [`list`] with the entry before the kind's group (`DS:027E + 2 kind`) given.
pub(super) fn list_with(world: &GuestWorld, kind: usize, base: u16) -> Vec<u16> {
    // the club of each rank; a rank nobody has holds 0, and of two with one rank the higher number stands
    let mut ranked = [0u8; 256];
    for club in 1..=176u8 {
        let rank = world.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x33);
        ranked[usize::from(rank)] = club;
    }
    let mut out: Vec<u16> = (1..=176)
        .filter_map(|rank| {
            let club = usize::from(ranked[rank]);
            (club != 0).then(|| awards::word(world, club, kind) as u16)
        })
        .filter(|&w| w != 0)
        .collect();
    out.extend(
        (base + 1..=base + 200).filter(|&j| world.u8(Region::Dcc8, 4 * usize::from(j)) == 0),
    );
    out.truncate(400);
    out
}

/// [confirmed: F523 item 4] whether Return on `id` offers to sack (he or she works for the manager's club) or to hire.
pub fn is_own(world: &GuestWorld, id: usize) -> bool {
    turn(world).is_some_and(|(_, club)| id != 0 && world.u8(Region::Dcc8, 4 * id) == club)
}

/// [confirmed: F563 item 3] whether `id` would join: not one whose previous team is the manager's club; else one without a
/// team, or whose team does not rank above it (`265B`).
pub fn would_join(world: &GuestWorld, id: usize) -> bool {
    would_join_by(world, id, |club| staff_ratings::value(world, club))
}

pub(super) fn would_join_by(world: &GuestWorld, id: usize, rank: impl Fn(u8) -> i16) -> bool {
    let Some((_, club)) = turn(world) else {
        return false;
    };
    let (team, previous) = (
        world.u8(Region::Dcc8, 4 * id),
        world.u8(Region::Dcc8, 4 * id + 1),
    );
    if previous == club {
        return false;
    }
    if team == 0 {
        return true;
    }
    let own = rank(club);
    rank(team) <= own
}

/// [confirmed: F563 item 3, F207 item 8] Return on a member of another team or of none, answered yes: the signing-on bonus
/// to the pending contracts, the club's holder of that role sacked, the new one hired, and a team that lost him or her takes
/// one from the pool (a draw). `None` when the pool's table is not there (the player's `1-0.EXE`).
pub fn hire(world: &mut GuestWorld, rng: &mut GameRng, t: &WageTables, id: usize) -> Option<Staff> {
    let pool = awards::Tables::from_world(world)?;
    let join = would_join(world, id);
    Some(hire_with(world, rng, t, &pool, id, join))
}

/// [`hire`] with the pool's table and `311D`'s answer already found.
pub(super) fn hire_with(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    pool: &awards::Tables,
    id: usize,
    join: bool,
) -> Staff {
    let Some((m, club)) = turn(world) else {
        return Staff::Nobody;
    };
    if id == 0 || is_own(world, id) {
        return Staff::Nobody;
    }
    if !join {
        return Staff::NotInterested;
    }
    let team = world.u8(Region::Dcc8, 4 * id);
    let role = usize::from(world.u8(Region::Dcc8, 4 * id + 3));
    human_contracts::post_hire(world, t, m, id);
    let holder = awards::word(world, usize::from(club), role);
    if holder != 0 {
        awards::sack(world, holder, usize::from(club));
    }
    awards::hire(world, id, usize::from(club));
    if team != 0 {
        let next = awards::pool(world, rng, pool, role);
        awards::hire(world, next, usize::from(team));
    }
    Staff::Hired
}

/// [confirmed: F563 item 4] Return on one's own member of staff, answered yes.
pub fn sack(world: &mut GuestWorld, id: usize) -> Staff {
    let Some((_, club)) = turn(world) else {
        return Staff::Nobody;
    };
    if !is_own(world, id) {
        return Staff::Nobody;
    }
    awards::sack(world, id, usize::from(club));
    Staff::Sacked
}
