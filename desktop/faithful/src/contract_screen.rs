//! [designed:T202] The new-contract screen as drawn (`0AB9:C0A3`, F624 section 1): the player's panel and the box in the
//! columns 56 to 80, for any screen that asks for a contract. The keys are `asking::Dialog`'s; the interface is the world,
//! the player, the terms in hand and the page.
use crate::{
    original_screen::Page,
    player_panel::{self, View},
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::week::human_contracts::Offer;

/// Draw the screen: `field` 1 to 5 is the one in hand; `end` is the end screen, agreement or disagreement.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    page: &mut Page,
    exe: &Exe,
    world: &GuestWorld,
    player: usize,
    view: View,
    offer: &Offer,
    field: u8,
    end: Option<bool>,
) -> Option<()> {
    player_panel::draw(page, exe, world, player, view)?;
    page.stored(exe, 0x14A0)?;
    // the cleared row 25 (`DS:145E`)
    page.stored(exe, 0x145E)?;
    // the initial and, two cells on, the surname, in the player's colour (`1B55:724A`)
    let position = world.u8(Region::Players8, 8 * player + 6);
    let ink = player_panel::colour(exe, world, player, position)?;
    page.print(4, 59, &[world.u8(Region::Initials, player)], ink);
    let surname: Vec<u8> = world
        .league()
        .surname(player as u16)
        .chars()
        .map(|c| c as u8)
        .take(16)
        .collect();
    page.print(4, 61, &surname, ink);
    let row = [6, 9, 12, 15, 18][usize::from(field.clamp(1, 5) - 1)];
    page.print(row, 56, &[0x10], 14);
    // [confirmed: F624 section 1] the label of the field in hand is attribute 14
    page.paint(row, 58, 22, 14);
    let column_of =
        |page: &Page, row: usize, code: u8| (57..=79).find(|&c| page.at(row, c).0 == code);
    if let Some(column) = column_of(page, 7, b'0' + offer.length as u8) {
        page.paint(7, column, 1, 0x70);
    }
    let (word, width) = if offer.clause { (b'y', 3) } else { (b'n', 2) };
    if let Some(column) = column_of(page, 13, word) {
        page.paint(13, column, width, 0x70);
    }
    let lit = |k: u8| if field == k { 14 } else { 5 };
    // the wage of the code, not the code (as the panel prints it, F218)
    let rate = exe.ds(0x9828 + 2 * usize::from(offer.offered), 2)?;
    let wage = u16::from_le_bytes([rate[0], rate[1]]).wrapping_mul(2);
    page.print(10, 59, wage.to_string().as_bytes(), lit(2));
    page.print(16, 59, offer.fee.to_string().as_bytes(), lit(4));
    match end {
        Some(agreed) => page.stored(exe, if agreed { 0x16C0 } else { 0x1660 })?,
        // on the fifth field the help says Return offers
        None if field == 5 => page.stored(exe, 0x1600)?,
        None => {}
    }
    Some(())
}
