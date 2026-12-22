//! T174: the scene record's fill `0AB9:8599` (F334) for an empty place, whose player 0 has no club.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::scene_fill::scene_fill;
use onenil_season::Unported;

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

/// Player 0's word 0 is the minimum without reading the club bonus; above 0 the bonus would matter and the week stops.
#[test]
fn an_empty_places_record_takes_player_noughts_word_while_it_is_nought() {
    let mut m = machine();
    let mut ds = m.ds_image();
    ds[0xD6E4..0xD6E8].copy_from_slice(&[3, 0, 9, 0]);
    let rec = 0xCCEF + 25 * 3;
    ds[rec + 0x12] = 0xEE;
    // role 3: side 1, the third squad word of club 9, which is empty
    scene_fill(&m.world, &mut ds, rec, 3).unwrap();
    assert_eq!((ds[rec + 0xE], ds[rec + 0x12]), (0, 0));
    m.world.set_u16(Region::Players15, 0, 5);
    assert_eq!(
        scene_fill(&m.world, &mut ds, rec, 3),
        Err(Unported("1B55:4A37 (the player's club out of range)"))
    );
}
