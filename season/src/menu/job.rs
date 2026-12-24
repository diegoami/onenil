//! [designed: T257] The job application from the club browser (`0006:01D0`) and the move of a manager (`01EF:38C0`),
//! which the week's job offer answered yes (`01EF:3A21`) makes too.
use crate::week::{awards, leave, managers};
use crate::{new_game, GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The game record's byte of the club offered to manager `m`.
const OFFER: usize = 0x18;

/// [confirmed: F255 items 7-8, `01EF:38C0(m, club)`] manager `m` moves to `club`: the old club, if any, lets the manager go
/// and hires another (one draw); the new club's manager goes and `m` takes the place; then the new job's set-up (`27E1`).
pub fn take_job(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    m: usize,
    club: u8,
) -> Result<(), Unported> {
    move_to(world, rng, m, club, true)
}

/// [`take_job`] with the squad's rebuild of the old club (`68EB`, T198) optional.
pub(super) fn move_to(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    m: usize,
    club: u8,
    rebuild: bool,
) -> Result<(), Unported> {
    let old = world.u8(Region::HumanClubs, m - 1);
    let manager = usize::from(world.u16(Region::State, 3 + 2 * m));
    if old != 0 {
        leave::quit(world, rng, m, rebuild)?;
    }
    let holder = awards::word(world, usize::from(club), 0);
    awards::sack(world, holder, usize::from(club));
    awards::hire(world, manager, usize::from(club));
    world.set_u8(Region::HumanClubs, m - 1, club);
    if old != 0 {
        awards::order(world, usize::from(old));
    }
    new_game::new_job(world, m, usize::from(club))
}

/// What asking a club for its job led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Application {
    /// "… are not interested".
    NotInterested,
    /// "… agree to employ you": [`apply`] takes it when `accept` says yes.
    Declined,
    Taken,
}

/// [confirmed: F255 items 2-4, `1B55:6C6B`] whether `club` would employ the manager of the turn: without a test when it is
/// the club that made the offer.
pub fn interested(world: &GuestWorld, club: u8) -> Result<bool, Unported> {
    let m = usize::from(world.u8(Region::State, 4));
    if world.u8(Region::State, OFFER + m) == club {
        return Ok(true);
    }
    let manager = usize::from(world.u16(Region::State, 3 + 2 * m));
    managers::would_take(world, manager, usize::from(club))
}

/// [confirmed: F255, `0006:01D0(club)`] the application, the question answered by `accept`.
pub fn apply(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    club: u8,
    accept: bool,
) -> Result<Application, Unported> {
    apply_with(world, rng, club, accept, true)
}

pub(super) fn apply_with(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    club: u8,
    accept: bool,
    rebuild: bool,
) -> Result<Application, Unported> {
    if !interested(world, club)? {
        return Ok(Application::NotInterested);
    }
    if !accept {
        return Ok(Application::Declined);
    }
    // [confirmed: F255 item 6] an offer of this club to either manager is gone
    for k in 1..=2 {
        if world.u8(Region::State, OFFER + k) == club {
            world.set_u8(Region::State, OFFER + k, 0);
        }
    }
    let m = usize::from(world.u8(Region::State, 4));
    move_to(world, rng, m, club, rebuild)?;
    Ok(Application::Taken)
}
