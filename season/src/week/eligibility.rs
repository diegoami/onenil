//! [confirmed: archaeology F160 section 3, F162 item 4, F200 item 1; `seg_1B55_08.asm` 4F89-5008] Who can play:
//! `1B55:4F89(player)` answers 1 for a player who cannot, and 0 for one who can. A player cannot play when he is
//! the empty slot (id 0), when his signed fitness byte `p15[8]` is below 1, or when any of the bits 8, 6, 2 or 3
//! of `p15[0xB]` is set (the values 0x80, 0x20, 0x02, 0x04: a suspension served or due, a sending-off, an
//! international's call-up, a substitute); the listing tests them in the order 8, 6, 2, 3 (`24BC:0259`, where
//! the set element `n` is the bit `n - 1`).
//!
//! It is a query: the week calls it from the squad screens and the selection (T172's `unavailable` is the same
//! rule on a plain squad); `run` has nothing to do in a week. [designed] The refusal's screen ("Can't play") is
//! the shell's (T202); this returns the answer.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T185";
/// The routine that is the rule.
pub const ROUTINE: &str = "1B55:4F89";

/// The bits of `p15[0xB]` that keep a player out: 8, 6, 2 and 3.
pub const OUT_BITS: u8 = 0x80 | 0x20 | 0x02 | 0x04;

/// `1B55:4F89(id)`: true when the player cannot play.
pub fn cannot_play(world: &GuestWorld, id: u16) -> bool {
    if id == 0 {
        return true;
    }
    let at = 15 * usize::from(id);
    let fitness = world.u8(Region::Players15, at + 8) as i8;
    let bits = world.u8(Region::Players15, at + 0xB);
    fitness < 1 || bits & OUT_BITS != 0
}

/// Nothing to run in a week: the rule is a query (see the module's text).
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Ok(())
}

/// The differential harness entry for this step: the `play` operation (see `duty::diff`, which also answers `duty`).
pub fn diff(input: &str) -> Option<String> {
    super::duty::diff(input)
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}
