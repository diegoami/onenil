//! [designed: T181] The managers' weekly checks: debt (`1B55:36B5`). Owner: T181.
//!
//! [confirmed: archaeology F204 item 3, F208 item 4, `runs/T211` `over_the_facility`] `1B55:36B5(m)` is true when manager
//! `m` has a club and his balance (`1B55:3673`: the funds less the pending purchases and contracts plus the pending sales)
//! is negative with a size above the club's overdraft facility (`1B55:364E`, twice its value).
//!
//! [confirmed: `static/1-0-exe/week.md` item 8] the week's step 8 asks it per human manager and, over the limit, runs the
//! forced sale `1B55:378A`: unread (archaeology A3), so the step stops there as `Unported("1B55:378A")`.
//! The board (`01EF:29CE`, A1) and the job offers (`01EF:3A66`, A2) have no finding and are not ported.
use super::finance;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T181";
/// The routine the first call reaches.
pub const ROUTINE: &str = "1B55:36B5";

const RECORD: usize = 0x5E;

/// [confirmed: F208 item 4, `1B55:3673`] the balance of manager `m`: `funds - pending bought - pending contracts + pending sold`.
pub fn balance(world: &GuestWorld, m: usize) -> i32 {
    let at = RECORD * (m - 1);
    let f = |field: usize| world.i32(Region::Managers, at + field);
    f(0x52)
        .wrapping_sub(f(0x32))
        .wrapping_sub(f(0x3A))
        .wrapping_add(f(0x2A))
}

/// [confirmed: F204, F208 item 4, `1B55:36B5`] the debt test.
pub fn over_the_facility(world: &GuestWorld, m: usize) -> bool {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    if club == 0 {
        return false;
    }
    let balance = balance(world, m);
    balance < 0 && i64::from(balance).abs() > i64::from(finance::overdraft_facility(world, club))
}

/// Step 8: the debt test per human manager; over the limit the forced sale (`378A`) is unread.
pub fn run(world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let managers = usize::from(world.u8(Region::State, 3));
    for m in 1..=managers.min(2) {
        if over_the_facility(world, m) {
            return Err(Unported("1B55:378A"));
        }
    }
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the debt test has no spec of its own (T181's Done-when has
/// none); the stub's answer stands.
pub fn diff(_input: &str) -> Option<String> {
    None
}
