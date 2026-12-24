//! [designed: T257] Row 17, the game configuration box's keys on the settings. [confirmed: F229, `0006:10BF`] The five rows are
//! the bytes `+0xF2 … +0xF6` of the game record: Watch match, Sacking, Auto save game, Friendlies, Auto player select.

use onenil_campaign::guest::{GuestWorld, Region};

/// Return on a row: the setting of rows 1 to 5 is toggled (0 becomes 1, anything else 0). Row 6 is Continue: nothing.
pub fn toggle(world: &mut GuestWorld, row: u8) {
    if (1..=5).contains(&row) {
        let at = 0xF1 + usize::from(row);
        let value = world.u8(Region::State, at);
        world.set_u8(Region::State, at, u8::from(value == 0));
    }
}
