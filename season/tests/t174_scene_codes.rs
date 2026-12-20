//! T174: the scene codes `03BB` (F287, F281, F260) on a synthetic machine: the goalkeeper code, the modes 3 and 4 of `0207`, the line tiles and the stop at an unknown mode.
use onenil_campaign::exe::Exe;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::scene_codes::refresh;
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

fn setup(ds: &mut [u8]) {
    for i in 1..=22usize {
        ds[0xCCEF + 25 * i + 7] = i as u8;
    }
    ds[0xD0C8] = 3; // side 0 colour
    ds[0xD0C9] = 4; // side 1 colour
    ds[0xD0CA] = 5;
    ds[0xD0CB] = 6;
    ds[0x096C] = 0x40; // mode 3 table
    ds[0x096D] = 0x41;
    ds[0x096A] = 150;
    ds[0x096B] = 140;
    ds[0xA338] = 255;
    ds[0xA339] = 1;
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
}

#[test]
fn goalkeepers_and_modes() {
    let m = machine();
    let mut ds = m.ds_image();
    setup(&mut ds);
    refresh(&m.world, &mut ds, 4).unwrap();
    let w = |ds: &[u8], i: usize| {
        u16::from_le_bytes([ds[0xCCEF + 25 * i + 4], ds[0xCCEF + 25 * i + 5]])
    };
    // indices 1 and 12 are goalkeepers: D0CA[side] * 256 + 1 (index 1: side 1 -> D0CB, index 12: side 0 -> D0CA)
    assert_eq!(w(&ds, 1), 0x0601);
    assert_eq!(w(&ds, 12), 0x0501);
    // mode 4, index 2 (side 1): D0C9 * 256 + (2 - 1) mod 11 + 0x2F
    assert_eq!(w(&ds, 2), 0x0400 + 0x30);
    // mode 3, index 13 (side 0): D0C8 * 256 + 0x096C[0]
    refresh(&m.world, &mut ds, 3).unwrap();
    assert_eq!(w(&ds, 13), 0x0300 + 0x40);
    assert_eq!(w(&ds, 3), 0x0400 + 0x41);
}

#[test]
fn unknown_mode_stops() {
    let m = machine();
    let mut ds = m.ds_image();
    setup(&mut ds);
    assert!(
        matches!(refresh(&m.world, &mut ds, 5), Err(Unported(a)) if a.starts_with("0AB9:0207"))
    );
}

#[test]
fn line_tiles_use_the_actor_slot() {
    let m = machine();
    let mut ds = m.ds_image();
    setup(&mut ds);
    ds[0xD09F] = 3; // side 1 (actor below 12): slot 0x0D57 + 1 = 1
                    // line record 0: new (x 1, y 0) and old (x 0, y 0): x differs -> base = 0x096B + 2 = 142; rec[6] = 0 -> 0 + 142 + 6 + 0x500
    ds[0xCF2E..0xCF32].copy_from_slice(&[1, 0, 0, 0]);
    refresh(&m.world, &mut ds, 4).unwrap();
    assert_eq!(
        u16::from_le_bytes([ds[0xCF32], ds[0xCF33]]),
        142 + 6 + 0x500
    );
}
