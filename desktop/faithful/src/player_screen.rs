//! [designed:T202] The screen of one player as drawn (`0AB9:C4CD`; F339, F624 section 2.2): the panel, the name and the
//! eight items with their marks. The interface is the world, the player and the page.
use crate::{
    original_screen::Page,
    player_panel::{self, View},
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};

/// [confirmed: F339 item 2] which of the eight items can be chosen outside a match: reposition, club position, sell, off
/// the market, tactics, new contract, fire, continue.
pub fn choices(world: &GuestWorld, player: usize) -> [bool; 8] {
    let p8 = |k: usize| world.u8(Region::Players8, 8 * player + k);
    let status = world.u8(Region::Players15, 15 * player + 0xD);
    let mut on = [true; 8];
    on[0] = p8(7) != 0;
    on[if status == 2 { 2 } else { 3 }] = false;
    if p8(1) < 0x12 {
        for item in [2, 3, 4, 6] {
            on[item - 1] = false;
        }
    }
    if status == 3 {
        on[6] = false;
    }
    on
}

/// Draw the screen with the bar on `item` (1 to 8).
pub fn draw(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    player: usize,
    view: View,
    item: usize,
) -> Option<()> {
    page.stored(exe, 0x6322)?;
    page.stored(exe, 0x437A)?;
    player_panel::draw(page, exe, world, player, view)?;
    let position = world.u8(Region::Players8, 8 * player + 6);
    let ink = player_panel::colour(exe, world, player, position)?;
    let mut name = vec![world.u8(Region::Initials, player)];
    let image = exe.image();
    let at = 0x0AB90 + 0xC4CB;
    name.extend_from_slice(image.get(at + 1..at + 1 + usize::from(*image.get(at)?))?);
    name.extend(
        world
            .league()
            .surname(player as u16)
            .chars()
            .map(|c| c as u8),
    );
    page.print(3, 60, &name, ink);
    let row = |k: usize| Some(usize::from(exe.ds(0x0CCB + k, 1)?[0]));
    page.paint(row(item)?, 59, 17, 0x70);
    for (k, on) in choices(world, player).into_iter().enumerate() {
        // the two marks are the characters at `DS:A2EA` and the one after
        let mark = exe.ds(0xA2EA + usize::from(on), 1)?[0];
        page.print(row(k + 1)?, 77, &[mark], 0x0E);
    }
    Some(())
}
