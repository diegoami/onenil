//! T174: the goal routine `0AB9:5083` (F325).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::goal::goal;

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
fn a_goal_enters_the_sides_list_with_the_scorers_word_and_counts_it() {
    let mut m = machine();
    let mut ds = m.ds_image();
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    ds[0xD6E4..0xD6E8].copy_from_slice(&[3, 0, 9, 0]);
    ds[0xD6DD] = 1;
    for cell in [0xD0A0usize, 0xD0B7, 0xD0B9, 0xD1CA, 0xD128, 0xD129] {
        ds[cell] = 0;
    }
    ds[0xD0D6] = 0;
    ds[0x0380..0x0382].fill(0); // the event queue is empty
                                // the actor is the record 14: place 3 of the side 0 (base 11), the player 7
    let rec = 0xCCEF + 25 * 14;
    ds[rec + 7] = 14;
    ds[rec + 0xE..rec + 0x10].copy_from_slice(&7u16.to_le_bytes());
    ds[0xD09F] = 14;
    m.world.set_u16(Region::Clubs62, 62 * 2 + 4, 7);
    m.world.set_u8(Region::Players8, 8 * 7 + 7, 1);
    let mut rng = onenil_season::guest_rng();
    goal(&mut m.world, &mut ds, &mut rng, 0, 14, 23).unwrap();
    assert_eq!((ds[0xD128], ds[0xD129], ds[0xD0D6]), (1, 0, 1));
    assert_eq!(&ds[0xD0E6..0xD0E9], &[7, 0, 23]);
    assert_eq!(m.world.u8(Region::Players15, 15 * 7 + 5), 1);
    assert_eq!(m.world.u16(Region::Players15, 15 * 7 + 2), 1);
}
