//! [designed: T257] The squad screen of the main menu (`0AB9:CBF0`) and the release in it (`0AB9:A0A4`).
use super::turn;
use crate::week::finance::WageTables;
use crate::week::{computer_team, human_contracts, market, team_repair};
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

const CLUB: usize = 62;
const COUNT: usize = 0x32;
const WORDS: usize = 20;
/// [confirmed: F377, F207] the pending contracts of a manager's finance record.
const PENDING_CONTRACTS: usize = 0x3A;
const RECORD: usize = 0x5E;

/// [confirmed: F462 item 1, F250, F170] opening the screen: the club's first eleven is put in `1B55:7777`'s order (holes to
/// the end of the eleven, which also writes byte `+6` of player record 0). Nothing without a club.
pub fn enter(world: &mut GuestWorld) -> Result<(), Unported> {
    let Some((_, club)) = turn(world) else {
        return Ok(());
    };
    computer_team::sort_club(world, club).map_err(|_| Unported("1B55:7777"))
}

/// [confirmed: F462 item 4, F169] leaving it: the club's count `+0x32` from the occupied words of both lists, and the
/// manager's own list put in order.
pub fn leave(world: &mut GuestWorld) -> Result<(), Unported> {
    let Some((_, club)) = turn(world) else {
        return Ok(());
    };
    team_repair::leave_screen(world, club)
}

/// What `F` on a player of the squad leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Release {
    /// No club, or an empty row.
    Nobody,
    /// "You can't sack trialists" (the contract byte `+0xD` is 3).
    Trialist,
    /// The pay-off the screen names, asked before [`release`]; 0 with no weeks left, when nothing is asked.
    Costs(i32),
    /// The chairman will not release the money.
    Refused,
    /// Done, at this pay-off.
    Released(i32),
}

/// [confirmed: F462 items 1 and 3; archaeology T689] the squad screen shows the club's squad or the manager's own twenty
/// words, and every key acts on either by the same rules: the row `OWN + k` is the own list's row `k`.
pub const OWN: usize = 100;

/// Where the word of a row stands.
pub(super) fn slot(world: &GuestWorld, club: u8, row: usize) -> Option<(Region, usize)> {
    match row {
        1..=WORDS => Some((
            Region::Clubs62,
            CLUB * (usize::from(club) - 1) + 2 * (row - 1),
        )),
        _ if (OWN + 1..=OWN + WORDS).contains(&row) => {
            let (m, _) = turn(world)?;
            Some((Region::State, 0x28 * m + 0x30 + 2 * (row - OWN - 1)))
        }
        _ => None,
    }
}

pub(super) fn player(world: &GuestWorld, club: u8, row: usize) -> usize {
    slot(world, club, row).map_or(0, |(region, at)| usize::from(world.u16(region, at)))
}

/// [confirmed: F377 items 1-2, F207 item 7] what releasing the player in `row` (1 to 20) of the club's squad would cost.
pub fn release_cost(world: &GuestWorld, t: &WageTables, row: usize) -> Release {
    let Some((_, club)) = turn(world) else {
        return Release::Nobody;
    };
    let id = player(world, club, row);
    if id == 0 {
        return Release::Nobody;
    }
    if world.u8(Region::Players15, 15 * id + 0xD) == 3 {
        return Release::Trialist;
    }
    let weeks = world.u8(Region::Players15, 15 * id + 0xC);
    let code = world.u8(Region::Players15, 15 * id + 9);
    Release::Costs(human_contracts::payoff(t, code, weeks))
}

/// [confirmed: F377 items 2-3] the release with both questions answered yes: the pay-off to the pending contracts (the
/// chairman permitting), the club's best-player records, the player's two records and squad word cleared, the count lowered.
pub fn release(world: &mut GuestWorld, t: &WageTables, row: usize) -> Release {
    release_with(world, t, row, None)
}

/// [`release`] with the paying club's overdraft facility given (`364E`), else found.
pub(super) fn release_with(
    world: &mut GuestWorld,
    t: &WageTables,
    row: usize,
    facility: Option<i32>,
) -> Release {
    let Release::Costs(cost) = release_cost(world, t, row) else {
        return release_cost(world, t, row);
    };
    let Some((_, club)) = turn(world) else {
        return Release::Nobody;
    };
    let id = player(world, club, row);
    if world.u8(Region::Players15, 15 * id + 0xC) > 0 {
        // [confirmed: F377 item 2] the record charged is the player's club's manager's: 1 for the first human's club
        let payer =
            1 + usize::from(world.u8(Region::Players8, 8 * id) != world.u8(Region::HumanClubs, 0));
        let refused = match facility {
            Some(f) => human_contracts::chairman_refuses_with(world, payer, cost, f),
            None => human_contracts::chairman_refuses(world, payer, cost),
        };
        if refused {
            return Release::Refused;
        }
        let at = RECORD * (payer - 1) + PENDING_CONTRACTS;
        let pending = world.i32(Region::Managers, at).wrapping_add(cost);
        world.set_i32(Region::Managers, at, pending);
    }
    market::best_records(world, id, usize::from(club));
    // [confirmed: F377 item 3, `1B55:67BD`] both records and the squad word
    for k in 0..8 {
        world.set_u8(Region::Players8, 8 * id + k, 0);
    }
    for k in 0..15 {
        world.set_u8(Region::Players15, 15 * id + k, 0);
    }
    let base = CLUB * (usize::from(club) - 1);
    let Some((region, at)) = slot(world, club, row) else {
        return Release::Nobody;
    };
    world.set_u16(region, at, 0);
    let count = world.u8(Region::Clubs62, base + COUNT).wrapping_sub(1);
    world.set_u8(Region::Clubs62, base + COUNT, count);
    Release::Released(cost)
}
