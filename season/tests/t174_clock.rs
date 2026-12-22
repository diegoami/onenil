//! T174: the match clock `0AB9:7B7B` (F279 item 3).
use onenil_campaign::exe::Exe;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::short_step::clock;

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
fn the_clock_waits_out_a_pause_counts_down_and_ends_the_half_with_an_event() {
    let m = machine();
    let mut ds = m.ds_image();
    let word = |ds: &[u8], at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    let put = |ds: &mut [u8], at: usize, v: u16| ds[at..at + 2].copy_from_slice(&v.to_le_bytes());
    ds[0xD0B8] = 1;
    ds[0x0D28] = 0;
    ds[0xD0AC] = 45;
    put(&mut ds, 0xD0B0, 1);
    put(&mut ds, 0xD0AE, 47);
    put(&mut ds, 0xD0B2, 0);
    put(&mut ds, 0xD0B4, 0);
    put(&mut ds, 0x0380, 0);
    assert!(!clock(&m.world, &mut ds));
    assert_eq!(
        (word(&ds, 0xD0B0), word(&ds, 0xD0AE)),
        (0, 47),
        "a pause only counts down"
    );
    assert!(!clock(&m.world, &mut ds));
    assert_eq!((word(&ds, 0xD0AE), word(&ds, 0xD0B2)), (46, 1));
    assert!(clock(&m.world, &mut ds), "the half ends at D0AC");
    assert_eq!((word(&ds, 0xD0AE), ds[0xA530]), (45, 0x40));
}
