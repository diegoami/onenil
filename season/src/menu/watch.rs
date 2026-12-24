//! [designed: T257] The watch mark: Return on a row of the fixtures (`1B55:4119`).
use onenil_campaign::guest::{GuestWorld, Region};

/// [confirmed: F252] Return on `club`'s row: the mark `+0x3A` of the club and of its opponent in the next game week is
/// turned over, one by one. `false` and nothing written in game week 58, with no game, or when either is a human
/// manager's club (whose game is shown anyway).
pub fn toggle(world: &mut GuestWorld, club: u8) -> bool {
    let week = world.u8(Region::State, 0).wrapping_add(1);
    if week == 0x3A || week == 0 || club == 0 {
        return false;
    }
    let entry = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1) + 1;
    let opponent = world.u8(Region::Clubs174, entry);
    let human = |c| (0..2).any(|k| world.u8(Region::HumanClubs, k) == c);
    if opponent == 0 || human(club) || human(opponent) {
        return false;
    }
    for c in [club, opponent] {
        let at = 62 * (usize::from(c) - 1) + 0x3A;
        let mark = world.u8(Region::Clubs62, at);
        world.set_u8(Region::Clubs62, at, u8::from(mark == 0));
    }
    true
}
