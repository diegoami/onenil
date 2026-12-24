//! [designed: T257] The human's bid for a player of the transfer market or of the scout's list. [confirmed: F211 item 8 and
//! F564, `01EF:0D49` the three gates; F208 and F619, `0B1F` the bid screen; `07CC` the club's answer, the contract screen
//! and the postings, F547]
//!
//! A screen calls [`gate`]; without a refusal it calls [`open`] once (the price is drawn then, and held while the screen is
//! up), moves the bid with [`crate::transfers::step_bid`] and calls [`confirm`] on Return. [`Bid::ends_screen`] says whether
//! the screen is left.
use super::turn;
use crate::transfers::{self, Tables};
use crate::week::finance::WageTables;
use crate::week::human_contracts::{self, Answer, Offer};
use crate::week::new_players;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

const CLUB: usize = 62;

/// Why the bid screen does not open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// "You have a full squad" (`1B55:5CFB`).
    Full,
    /// "Your chairman thinks you have enough players" (`1B55:5DC7`).
    Chairman,
    /// "… doesn't want to join you" (`01EF:06A2`).
    Unwilling,
}

/// `1B55:5DC7`: the players of both lists above 17 with a contract, against `22 + (the chairman's rating - 1) / 16`.
fn enough(world: &GuestWorld, m: usize, club: usize) -> bool {
    let base = CLUB * (club - 1);
    let listed = (0..20).map(|k| world.u16(Region::Clubs62, base + 2 * k));
    let own = (1..=20).map(|s| world.u16(Region::State, 0x28 * m + 0x30 + 2 * (s - 1)));
    let count = listed
        .chain(own)
        .map(usize::from)
        .filter(|&id| {
            id != 0
                && world.u8(Region::Players8, 8 * id + 1) > 17
                && world.u8(Region::Players15, 15 * id + 0xC) > 0
        })
        .count() as i32;
    let chairman = usize::from(world.u16(Region::Clubs62, base + 0x30));
    let rating = i32::from(world.u8(Region::Dcc8, 4 * chairman + 2));
    count >= 22 + (rating - 1) / 16
}

/// `01EF:0D49`: the gates, in their order. `None` when the screen may open (or there is no club or no player).
pub fn gate(world: &GuestWorld, pid: usize) -> Result<Option<Gate>, Unported> {
    let Some((m, club)) = turn(world) else {
        return Ok(None);
    };
    if pid == 0 {
        return Ok(None);
    }
    if transfers::squad_is_full(world, m) {
        return Ok(Some(Gate::Full));
    }
    if enough(world, m, usize::from(club)) {
        return Ok(Some(Gate::Chairman));
    }
    let seller = world.u8(Region::Players8, 8 * pid);
    let human = (0..2).any(|k| world.u8(Region::HumanClubs, k) == seller);
    if !human {
        let at = CLUB * usize::from(seller).wrapping_sub(1);
        let level = world.u8(Region::Clubs62, at + 0x37) as i8;
        let minimum = world
            .ds((0xA262 + i32::from(level)) as usize, 1)
            .ok_or(Unported("DS:A262 (no 1-0.EXE attached)"))?[0];
        if world.u8(Region::Clubs62, at + 0x32) < minimum {
            return Ok(Some(Gate::Unwilling));
        }
    }
    Ok(None)
}

/// The open screen: the club's price (not shown) and the bid it starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub price: i32,
    pub bid: i32,
}

/// `01EF:0B1F`'s entry: the price drawn, the default bid. `None` without a club.
pub fn open(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, pid: usize) -> Option<Screen> {
    let (m, _) = turn(world)?;
    Some(Screen {
        price: transfers::asking_price(world, rng, t, m, pid),
        bid: transfers::default_bid(world, t, pid),
    })
}

/// What Return on the bid screen led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bid {
    /// The chairman stops the bid (`1B55:3875`): the screen stays.
    Overruled,
    /// Below the club's price: the screen stays.
    Refused,
    /// The club agreed, the player did not (or is under 18): the screen ends.
    Unsigned,
    /// Signed and bought: the screen ends.
    Bought,
}

impl Bid {
    pub fn ends_screen(self) -> bool {
        matches!(self, Bid::Unsigned | Bid::Bought)
    }
}

/// Return on the bid screen: the chairman's test, then `07CC`: a computer club takes a bid at or above its price, the
/// contract screen (`C0A3(pid, bid)`, `ask` giving its fields at each offer) and, when it is signed, the purchase.
/// A bid for the other human manager's player stops (owner decision O5).
#[allow(clippy::too_many_arguments)]
pub fn confirm(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    wt: &WageTables,
    nt: &new_players::Tables,
    pid: usize,
    screen: Screen,
    bid: i32,
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
) -> Result<Bid, Unported> {
    let Some((m, club)) = turn(world) else {
        return Ok(Bid::Overruled);
    };
    if human_contracts::chairman_refuses(world, m, bid) {
        return Ok(Bid::Overruled);
    }
    let seller = world.u8(Region::Players8, 8 * pid);
    if seller != 0 && seller != club && seller == world.u8(Region::HumanClubs, 2 - m) {
        return Err(Unported(
            "01EF:096D (a bid on the other human manager's player)",
        ));
    }
    if !transfers::accepts(bid, screen.price) {
        return Ok(Bid::Refused);
    }
    // [confirmed: F207 item 2, C0C6] under 18 the contract screen only says so
    if world.u8(Region::Players8, 8 * pid + 1) < 0x12
        || !human_contracts::renegotiate(world, rng, wt, m, pid, bid, ask)?
    {
        return Ok(Bid::Unsigned);
    }
    transfers::purchase(world, rng, nt, m, pid, bid)?;
    Ok(Bid::Bought)
}
