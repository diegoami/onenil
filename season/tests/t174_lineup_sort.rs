//! T174: the lineup sort `0AB9:164F` (F386) on a synthetic world: strength words, the unsigned selection sort by role key with the unavailable last, the swapped scene entries / scores / flags,
//! the follow cells, and the stop at `8599`.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::lineup_sort::lineup_sort;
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

#[test]
fn sorts_by_key_swaps_companions_and_stops_at_8599() {
    let mut m = machine();
    let mut ds = vec![0u8; 0x10000];
    // clubs 3 and 4; side 0 = club 3 with squad ids 1..=11, side 1 = club 4 with ids 21..=31
    ds[0xD6E4] = 3;
    ds[0xD6E6] = 4;
    ds[0x0D56] = 0;
    ds[0x0D57] = 11;
    for (club, first) in [(3usize, 1u16), (4, 21)] {
        for k in 0..11u16 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * usize::from(k),
                first + k,
            );
        }
    }
    // keys (p8[6]) for side 0: ids 1..=11 get roles 5,4,3,... ; fitness 10 (available); id 3 is unavailable (fitness 0)
    for id in 1..=31u16 {
        let p8 = 8 * usize::from(id);
        let p15 = 15 * usize::from(id);
        m.world.set_u8(Region::Players15, p15 + 8, 10);
        m.world.set_u8(Region::Players8, p8 + 4, 22);
        let role = if id <= 11 { 12 - id as u8 } else { 3 };
        m.world.set_u8(Region::Players8, p8 + 6, role);
    }
    m.world.set_u8(Region::Players15, 15 * 3 + 8, 0);
    // scene entry marker bytes and a follow cell
    for e in 1..=11usize {
        ds[0xCCEF + 25 * e] = e as u8;
    }
    ds[0xD0A0] = 11;
    let r = lineup_sort(&mut m.world, &mut ds);
    assert_eq!(r, Err(Unported("0AB9:8599")));
    // strength: side 0 has ten available players of 22: 220/22+1 = 11, stored in side 1's slot (D12A + 2*(s==0) = D12C)
    assert_eq!(u16::from_le_bytes([ds[0xD12C], ds[0xD12D]]), 11);
    // keys: id 11 has role 1 ... id 1 has role 11, id 3 has key 14 (last)
    let ids: Vec<u16> = (0..11)
        .map(|k| m.world.u16(Region::Clubs62, 62 * 2 + 2 * k))
        .collect();
    assert_eq!(ids, vec![11, 10, 9, 8, 7, 6, 5, 4, 2, 1, 3]);
    // the scene entry that began in slot 11 (id 11 moved to slot 1) is now entry 1
    assert_eq!(ds[0xCCEF + 25], 11);
    assert_eq!(ds[0xD0A0], 1);
}
