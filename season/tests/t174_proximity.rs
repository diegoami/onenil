//! T174: the last two routines of `164F` (F397) on a synthetic machine: `3155` pairs equal words of neighbouring cells (the shift of a close pair), `21D7` picks the nearest cell of each side.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::proximity::{nearest, pair_cells};
use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    Machine::load(
        Arc::new(Exe::synthetic(&[])),
        League::new(data).unwrap(),
        save,
    )
    .unwrap()
}

#[test]
fn equal_words_shift_a_close_pair_and_the_nearest_cell_is_picked() {
    let mut m = machine();
    for id in 1..=22usize {
        m.world.set_u8(Region::Players15, 15 * id + 8, 100);
        m.world.set_u8(Region::Players8, 8 * id + 6, 1);
    }
    let mut ds = m.ds_image();
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    ds[0x0A3A + 2] = 2; // the word of role 1 = 2: |v| = 2, not above 4
    ds[0x0A3A + 3] = 0;
    ds[0xA338] = 255;
    ds[0xA339] = 1;
    ds[0xD09F] = 99; // nobody is the actor
    for i in 1..=22usize {
        let at = 0xCCEF + 25 * i;
        ds[at + 7] = i as u8;
        ds[at + 0xE..at + 0x10].copy_from_slice(&(i as u16).to_le_bytes());
        ds[at + 0x13] = 0;
        ds[at] = 0;
        ds[at + 1] = 0;
    }
    // the cell 5 of the side with base 0 (cells 1 ..= 11) is nearest to (CF46, CF47) = (3, 4)
    ds[0xCF46] = 3;
    ds[0xCF47] = 4;
    ds[0xCCEF + 25 * 5] = 3;
    ds[0xCCEF + 25 * 5 + 1] = 4;
    pair_cells(&m.world, &mut ds);
    // the cell 2 equals the cell 1 (|v| = 2: byte += 3, the previous -= 3), so the cell 3 no longer equals it; the cell 4 equals the cell 3: the cell 4 += 3 and the cell 3 -= 3
    assert_eq!(ds[0xCCEF + 25 * 2 + 0xA], 5);
    assert_eq!(ds[0xCCEF + 25 * 3 + 0xA], 0xFF);
    assert_eq!(ds[0xCCEF + 25 * 4 + 0xA], 5);
    nearest(&m.world, &mut ds);
    assert_eq!(ds[0xD0A4 + 1], 5);
}
