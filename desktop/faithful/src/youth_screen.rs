//! [designed:T202] The two boxes of the youth hire as drawn (F680 section 4): the fourteen positions (`1B55:5A60`) and the
//! trial's length beside the new player's panel (`0AB9:95D1`).
use crate::{
    original_screen::{text, Page},
    player_panel::{self, View},
};
use onenil_campaign::{exe::Exe, guest::GuestWorld};

/// The box of positions with the bar on `item` (1 the goalkeeper to 14).
pub fn positions(page: &mut Page, exe: &Exe, item: usize) -> Option<()> {
    page.stored(exe, 0x145E)?;
    page.stored(exe, 0x136A)?;
    for k in 0..14 {
        let name = text(exe, 0x8724 + 0x13 * k)?;
        page.print(k + 5, 60, &name, exe.ds(0x8708 + k, 1)?[0]);
    }
    page.paint(item + 4, 59, 20, 0x70);
    Some(())
}

/// The new player's panel and the box of the trial's length, 1 to 4 weeks.
pub fn length(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    player: usize,
    view: View,
    weeks: usize,
) -> Option<()> {
    page.stored(exe, 0x145E)?;
    player_panel::draw(page, exe, world, player, view)?;
    page.stored(exe, 0x2EF0)?;
    page.paint(5, usize::from(exe.ds(0x0BE9 + weeks, 1)?[0]), 1, 0x70);
    Some(())
}
