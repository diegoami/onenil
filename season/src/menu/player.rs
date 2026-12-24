//! [designed: T257] The squad screen's actions on one player or two places (`0AB9:CBF0`'s keys), and the team's tactics
//! (`0AB9:966F`). Rows are the club list's places (1 to 20) as the opened screen shows them ([`super::squad::enter`]).
use super::{squad::player, turn};
use crate::week::finance::WageTables;
use crate::week::human_contracts::{self, Answer, Offer};
use crate::week::{computer_team, managers};
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

const CLUB: usize = 62;
/// [confirmed: F230] the club record's byte of the eight team tactics.
const TACTICS: usize = 0x39;

fn p8(id: usize, k: usize) -> usize {
    8 * id + k
}
fn p15(id: usize, k: usize) -> usize {
    15 * id + k
}

/// The player in `row`, when there is a club and the row is not empty.
fn picked(world: &GuestWorld, row: usize) -> Option<(u8, usize)> {
    let (_, club) = turn(world)?;
    let id = player(world, club, row);
    (id != 0).then_some((club, id))
}

/// [confirmed: F335 item 6, `0AB9:C3C6`] Return on a player and then on a place (which may be empty): the two words are
/// exchanged and the eleven sorted again (`1B55:7777`). `false` when the first row is empty.
pub fn exchange(world: &mut GuestWorld, from: usize, to: usize) -> Result<bool, Unported> {
    exchange_lists(world, (List::Club, from), (List::Club, to))
}

/// [confirmed: F462 items 1 and 3] the two lists of the squad screen: the club's squad and the manager's own twenty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    Club,
    Own,
}

/// [confirmed: F462, `0AB9:C3C6`] the exchange between any two places of the two lists; only the club's eleven is sorted
/// after it. `false` when the first place is empty.
pub fn exchange_lists(
    world: &mut GuestWorld,
    from: (List, usize),
    to: (List, usize),
) -> Result<bool, Unported> {
    let Some((m, club)) = turn(world) else {
        return Ok(false);
    };
    let place = |(list, row): (List, usize)| match list {
        _ if !(1..=20).contains(&row) => None,
        List::Club => Some((
            Region::Clubs62,
            CLUB * (usize::from(club) - 1) + 2 * (row - 1),
        )),
        List::Own => Some((Region::State, 0x28 * m + 0x30 + 2 * (row - 1))),
    };
    let (Some((r1, a1)), Some((r2, a2))) = (place(from), place(to)) else {
        return Ok(false);
    };
    let id = world.u16(r1, a1);
    if id == 0 {
        return Ok(false);
    }
    let other = world.u16(r2, a2);
    world.set_u16(r1, a1, other);
    world.set_u16(r2, a2, id);
    computer_team::sort_club(world, club).map_err(|_| Unported("1B55:7777"))?;
    Ok(true)
}

/// [confirmed: F324 item 1, `0AB9:ABD9`; F480 `232A:0EC4`] `r` (`up`) and `R`: the role `p8+6` steps through 0 to 13.
/// Nothing for a goalkeeper (`p8+7` 0), of whom the screen says so.
pub fn reposition(world: &mut GuestWorld, row: usize, up: bool) -> bool {
    let Some((_, id)) = picked(world, row) else {
        return false;
    };
    if world.u8(Region::Players8, p8(id, 7)) == 0 {
        return false;
    }
    // the role is raised by one, stepped within 1 to 14 (`24BC:042B`), and lowered again, in bytes
    let v = i32::from(world.u8(Region::Players8, p8(id, 6)).wrapping_add(1));
    let stepped = if up {
        if v + 1 <= 14 {
            v + 1
        } else {
            v - 13
        }
    } else if v - 1 >= 1 {
        v - 1
    } else {
        v + 13
    };
    world.set_u8(Region::Players8, p8(id, 6), (stepped as u8).wrapping_sub(1));
    true
}

/// [confirmed: F268 item 5, `0AB9:AC52`] `C`: back to the club's position, `p8+6 := p8+7`, for a player above 17.
pub fn club_position(world: &mut GuestWorld, row: usize) -> bool {
    let Some((_, id)) = picked(world, row) else {
        return false;
    };
    if world.u8(Region::Players8, p8(id, 1)) <= 0x11 {
        return false;
    }
    let own = world.u8(Region::Players8, p8(id, 7));
    world.set_u8(Region::Players8, p8(id, 6), own);
    true
}

/// What `S` on a player led to (the question answered yes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sell {
    /// Nobody there, or already on the market: nothing is even asked.
    Nothing,
    /// "You can't sell youth players".
    Youth,
    /// "… has been placed on the transfer market".
    Listed,
}

/// [confirmed: F330, `1B55:66EE`] `S`: the mark `p15+D := 2`.
pub fn sell(world: &mut GuestWorld, row: usize) -> Sell {
    let Some((_, id)) = picked(world, row) else {
        return Sell::Nothing;
    };
    if world.u8(Region::Players15, p15(id, 0xD)) == 2 {
        return Sell::Nothing;
    }
    if world.u8(Region::Players8, p8(id, 1)) < 0x12 {
        return Sell::Youth;
    }
    world.set_u8(Region::Players15, p15(id, 0xD), 2);
    Sell::Listed
}

/// What `U` on a player led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffMarket {
    /// Nobody there, or a player below 18.
    Nothing,
    /// "Your chairman won't let you".
    Refused,
    /// The mark is gone.
    Off,
    /// No weeks of contract left: the original opens the contract screen ([`contract`]), which draws as it opens.
    Contract,
}

/// [`off_market`] with the debt test's answer (`1B55:36B5`) given.
pub(super) fn off_market_with(world: &mut GuestWorld, row: usize, in_debt: bool) -> OffMarket {
    let Some((_, id)) = picked(world, row) else {
        return OffMarket::Nothing;
    };
    if world.u8(Region::Players8, p8(id, 1)) < 0x12 {
        return OffMarket::Nothing;
    }
    if in_debt {
        return OffMarket::Refused;
    }
    if world.u8(Region::Players15, p15(id, 0xC)) == 0 {
        return OffMarket::Contract;
    }
    world.set_u8(Region::Players15, p15(id, 0xD), 0);
    OffMarket::Off
}

/// [confirmed: F268 item 7, `0AB9:C358`] `U`.
pub fn off_market(world: &mut GuestWorld, row: usize) -> OffMarket {
    let Some((m, _)) = turn(world) else {
        return OffMarket::Nothing;
    };
    let in_debt = managers::over_the_facility(world, m);
    off_market_with(world, row, in_debt)
}

/// [confirmed: F333 item 2, `0AB9:B271`] `T` on a player, Return on the panel's row `item` (1 to 4): the player's own
/// tactic goes round: as the team, then own and off, own and on, and as the team again, with the team's value.
pub fn own_tactic(world: &mut GuestWorld, row: usize, item: u8) -> bool {
    let Some((_, id)) = picked(world, row) else {
        return false;
    };
    if !(1..=4).contains(&item) {
        return false;
    }
    let (value, own) = (1u8 << (item - 1), 1u8 << (item + 3));
    let bits = world.u8(Region::Players15, p15(id, 0xA));
    let next = if bits & own == 0 {
        (bits | own) & !value
    } else if bits & value == 0 {
        bits | value
    } else {
        let club = usize::from(world.u8(Region::Players8, p8(id, 0)));
        let team = match club {
            0 => 0,
            c => world.u8(Region::Clubs62, CLUB * (c - 1) + TACTICS),
        };
        (bits & !own & !value) | (team & value)
    };
    world.set_u8(Region::Players15, p15(id, 0xA), next);
    true
}

/// [confirmed: F230 item 3, F550] `T` at the main menu, Return on the row `item` (1 to 8): that tactic of the club flips.
pub fn team_tactic(world: &mut GuestWorld, item: u8) -> bool {
    let Some((_, club)) = turn(world) else {
        return false;
    };
    if !(1..=8).contains(&item) {
        return false;
    }
    let at = CLUB * (usize::from(club) - 1) + TACTICS;
    let bits = world.u8(Region::Clubs62, at);
    world.set_u8(Region::Clubs62, at, bits ^ (1 << (item - 1)));
    true
}

/// What `N` on a player led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contract {
    /// Nobody there.
    Nothing,
    /// "… is not 18 yet".
    Youth,
    Signed,
    /// Left with Esc, or every round refused.
    Unsigned,
}

/// [confirmed: F207 items 2-6, `0AB9:C0A3(pid, 0)`, its entry `C0C6-C0F2`] `N`: the new-contract screen for the player in
/// `row`. `ask` gives the screen's fields at each offer (`None` leaves it). Opening it draws, whether or not anything is
/// offered.
pub fn contract(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    row: usize,
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
) -> Result<Contract, Unported> {
    let Some((_, id)) = picked(world, row) else {
        return Ok(Contract::Nothing);
    };
    contract_of(world, rng, t, id, ask)
}

/// [`contract`] by the player's number.
pub(super) fn contract_of(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    id: usize,
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
) -> Result<Contract, Unported> {
    let Some((m, _)) = turn(world) else {
        return Ok(Contract::Nothing);
    };
    if world.u8(Region::Players8, p8(id, 1)) < 0x12 {
        return Ok(Contract::Youth);
    }
    Ok(
        if human_contracts::renegotiate(world, rng, t, m, id, 0, ask)? {
            Contract::Signed
        } else {
            Contract::Unsigned
        },
    )
}
