//! T174: the marking assignment `10B9` (F382, F400) on a synthetic machine: the marks of entries 1 and 2 are cleared, an opponent class is paired with an own player through `DS:09B0` and the pair is written as a mark.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::marking::marking;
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
fn the_marks_are_cleared_and_an_opponent_class_is_paired_with_an_own_player() {
    let mut m = machine();
    // clubs 3 (side 0, base 11: entries 12 ..= 22) and 9 (side 1, base 0: entries 1 ..= 11); squads 1 ..= 11 and 21 ..= 31
    for (club, first) in [(3usize, 1u16), (9, 21)] {
        for k in 0..11u16 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * usize::from(k),
                first + k,
            );
        }
        m.world.set_u8(Region::Clubs62, 62 * (club - 1) + 57, 0x80);
    }
    for id in 1..=31usize {
        m.world.set_u8(Region::Players15, 15 * id + 8, 100);
        m.world.set_u8(Region::Players8, 8 * id + 6, 3); // every class 3
    }
    let mut ds = m.ds_image();
    ds[0xD6E4..0xD6E8].copy_from_slice(&[3, 0, 9, 0]);
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    // the pairing table `DS:09B0 + 14 i + v` for the opponent class 3 and the table 1: the own class 3 (the character is `3`)
    ds[0x09B0 + 14 + 3] = 3;
    for e in 1..=22usize {
        let rec = 0xCCEF + 25 * e;
        // the entry of the player in squad slot `j` of its side: side 1 (entries 1 ..= 11) holds club 9's ids, side 0 (12 ..= 22) club 3's
        let (id, _) = if e <= 11 {
            (20 + e as u16, 9)
        } else {
            (e as u16 - 11, 3)
        };
        ds[rec + 0xE..rec + 0x10].copy_from_slice(&id.to_le_bytes());
        ds[rec + 0x14..rec + 0x16].copy_from_slice(&0xFFFFu16.to_le_bytes()); // a stale mark
    }
    marking(&m.world, &mut ds).unwrap();
    let mark =
        |e: usize| u16::from_le_bytes([ds[0xCCEF + 25 * e + 0x14], ds[0xCCEF + 25 * e + 0x15]]);
    // entries 1 and 12 (the first of each side) are cleared; the table 1 pairs the opponent class 3 with the own class 3: the opponents are placed from index 11 down
    assert_eq!(mark(1), 0);
    assert_eq!(mark(12), 0);
    // side 1's player at entry 2 gets the placed opponent: placed[2] = 11 (the first own class-3 character searched from j = 11 down): club 3's squad word 11 = 11
    assert_eq!(mark(2), 11);
    assert_eq!(mark(3), 10);
}
