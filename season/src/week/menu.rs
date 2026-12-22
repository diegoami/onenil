//! [confirmed: archaeology F224 item 8, `0006:1197`-`1444`, `1B55:40DF`] What drawing the main screen writes when the
//! weekly loop returns to the menu: the left panel marks the current manager's next opponent. It is not part of the week
//! advance `01EF:4D08`; whatever shows the menu calls it after [`crate::advance`].
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T182";

const CALENDAR: usize = 174;
const CLUB_RECORD: usize = 62;

/// `rec[opponent + 0x3A] := 1` (`135E`) for the next week's opponent of the current manager's club (`game[4]`,
/// `DS:DCB9 + m`). Nothing without a club (`11FD`), in week `0x3A` or when that week has no opponent (`40DF`). The byte
/// is never cleared here.
pub fn return_to_menu(world: &mut GuestWorld) {
    let manager = usize::from(world.u8(Region::State, 4));
    if !(1..=2).contains(&manager) {
        return;
    }
    let club = usize::from(world.u8(Region::HumanClubs, manager - 1));
    let week = usize::from(world.u8(Region::State, 0).wrapping_add(1));
    if club == 0 || week == 0 || week == 0x3A {
        return;
    }
    let at = CALENDAR * (club - 1) + 3 * (week - 1) + 1;
    let opponent = world.region(Region::Clubs174).get(at).copied().unwrap_or(0);
    if opponent == 0 {
        return;
    }
    let flag = CLUB_RECORD * (usize::from(opponent) - 1) + 0x3A;
    if flag < world.region(Region::Clubs62).len() {
        world.set_u8(Region::Clubs62, flag, 1);
    }
}
