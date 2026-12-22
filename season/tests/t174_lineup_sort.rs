//! T174: the lineup sort `0AB9:164F` (F386) on a synthetic world: strength words, the unsigned selection sort by role key with the unavailable last, the swapped scene entries / scores / flags,
//! the follow cells, the scene fill (8599, F334) and the stop at `10B9`.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::lineup_sort::lineup_sort;
use onenil_season::Unported;
use std::sync::Arc;

/// The bytes the hand tables read (T172's: style, divisor, hand rows, hand row by id mod 3).
fn exe() -> Exe {
    let mut spans: Vec<(usize, Vec<u8>)> = vec![
        (0x0D9A, vec![6, 3, 7, 10, 4, 8, 11]),
        (0x1287, vec![16]),
        (0x12BA, vec![0, 1, 0]),
    ];
    for g in 0..14usize {
        spans.push((0x129E + g, vec![u8::from(![3, 7, 10].contains(&g))]));
        spans.push((0x129E + 14 + g, vec![u8::from([4, 8, 11].contains(&g))]));
    }
    let refs: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    Exe::synthetic(&refs)
}

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    Machine::load(Arc::new(exe()), League::new(data).unwrap(), save).unwrap()
}

#[test]
fn sorts_by_key_swaps_companions_and_stops_at_10b9() {
    let mut m = machine();
    let mut ds = vec![0u8; 0x10000];
    // clubs 3 and 4; side 0 = club 3 with squad ids 1..=11, side 1 = club 4 with ids 21..=31
    ds[0xD6E4] = 3;
    ds[0xD6E6] = 4;
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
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
        m.world
            .set_u8(Region::Players8, p8, if id <= 11 { 3 } else { 4 });
        m.world.set_u8(Region::Players8, p8 + 1, 19);
        let role = if id <= 11 { 12 - id as u8 } else { 3 };
        m.world.set_u8(Region::Players8, p8 + 6, role);
    }
    m.world.set_u8(Region::Players15, 15 * 3 + 8, 0);
    // scene entry marker bytes and a follow cell
    for e in 12..=22usize {
        ds[0xCCEF + 25 * e] = (e - 11) as u8;
    }
    ds[0xD0A0] = 22;
    let r = lineup_sort(&mut m.world, &mut ds);
    assert_eq!(r, Err(Unported("0AB9:3155")));
    // strength: side 0 has ten available players of 22: 220/22+1 = 11, stored in side 1's slot (D12A + 2*(s==0) = D12C)
    assert_eq!(u16::from_le_bytes([ds[0xD12C], ds[0xD12D]]), 11);
    // keys: id 11 has role 1 ... id 1 has role 11, id 3 has key 14 (last)
    let ids: Vec<u16> = (0..11)
        .map(|k| m.world.u16(Region::Clubs62, 62 * 2 + 2 * k))
        .collect();
    assert_eq!(ids, vec![11, 10, 9, 8, 7, 6, 5, 4, 2, 1, 3]);
    // the scene entry that began in slot 11 (id 11 moved to slot 1) is now entry 1
    assert_eq!(ds[0xCCEF + 25 * 12], 11);
    assert_eq!(ds[0xD0A0], 12);
    // 8599 for the entry of index 1 (side 1: the club of D6E6 = 4; slot 1 = id 21): role, id, the rating byte (min(0, 16) + 0x20), no mismatch
    let e = 0xCCEF + 25;
    assert_eq!(ds[e + 7], 1);
    assert_eq!(u16::from_le_bytes([ds[e + 0xE], ds[e + 0xF]]), 21);
    assert_eq!(ds[e + 0x12], 0x20);
}
