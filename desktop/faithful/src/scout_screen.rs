//! [designed:T260] The scout's conditions as drawn (`01EF:1569`; F211, F547, F681 section 2). The result is the market's
//! list titled SCOUT (`market_screen`).
use crate::{
    controller::Key,
    original_screen::{text, Page},
};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};

/// The cells: eight price rows, fourteen positions, six age bands, DONE and the four pairs, counted from 1.
pub const CELLS: usize = 0x25;
/// The DONE cell, where the screen opens.
pub const DONE: usize = 0x1D;

/// [confirmed: F211 item 4] where a key takes the cursor: left and right by the fixed graph (`DS:014B`, `0171`), up and
/// down one cell round, the ends.
pub fn moved(exe: &Exe, cell: usize, key: Key) -> usize {
    let graph = |at: usize| exe.ds(at + cell, 1).map_or(cell, |b| usize::from(b[0]));
    match key {
        Key::Left => graph(0x014B),
        Key::Right => graph(0x0171),
        Key::Up => (cell + CELLS - 2) % CELLS + 1,
        Key::Down => cell % CELLS + 1,
        Key::Home | Key::PageUp => 1,
        Key::End | Key::PageDown => CELLS,
        _ => cell,
    }
}

/// The screen with the cursor on `cell`.
pub fn draw(page: &mut Page, exe: &Exe, world: &GuestWorld, cell: usize) -> Option<()> {
    page.stored(exe, 0x6322)?;
    page.stored(exe, 0x3EBC)?;
    let byte = |at: usize| Some(usize::from(exe.ds(at, 1)?[0]));
    let turn = usize::from(world.u8(Region::State, 4));
    // the manager's condition byte of a cell, from 1
    let flag =
        |id: usize| usize::from(world.u8(Region::State, 0x83 + 37 * turn + id - 1) as i8 as u8);
    for k in 0..14 {
        let name = text(exe, 0x8724 + 0x13 * k)?;
        let ink = exe.ds(0x8708 + k, 1)?[0];
        page.print(byte(0x0125 + k + 9)?, byte(0x0197 + k + 9)? + 1, &name, ink);
    }
    // each cell's mark, in its column: the pairs, the positions, the prices, the ages
    let marks = (30..=37)
        .map(|id| (id, 78))
        .chain((9..=22).map(|id| (id, 49)))
        .chain((1..=8).map(|id| (id, 26)))
        .chain((23..=28).map(|id| (id, 61)));
    for (id, column) in marks {
        let on = flag(id);
        let mark = exe.ds(0x0122 + on, 1)?[0];
        page.print(
            byte(0x0125 + id)?,
            column,
            &[mark],
            exe.ds(0x0124 + on, 1)?[0],
        );
    }
    page.paint(
        byte(0x0125 + cell)?,
        byte(0x0197 + cell)?,
        byte(0x01BD + cell)?,
        0x70,
    );
    Some(())
}
