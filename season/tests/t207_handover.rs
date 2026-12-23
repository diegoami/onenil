//! T207: the hand-over to the engine's generated match, on made-up data (no original byte). A whole watched match
//! cannot run here: the movement and pitch tables it reads are the original's (`1-0.EXE`), and with them empty the
//! ball never comes into play. `t207_watched` runs the whole week with the player's own files.
use onenil_campaign::exe::Exe;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_engine::watched_compiled::native::{self, Block, Cells, Routine};
use onenil_season::machine::Machine;
use onenil_season::week::match_play::drive;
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

/// With `DS:D074` clear the match driver is the engine's; the same machine and seed give the same outcome, and the run is
/// bounded: it ends with an address, never hangs.
#[test]
fn the_watched_driver_is_handed_to_the_engine_and_ends_with_an_address() {
    let play = || {
        let mut m = machine();
        let mut ds = m.ds_image();
        ds[0x0D56] = 11;
        ds[0xD6E4..0xD6E8].copy_from_slice(&[3, 0, 9, 0]);
        ds[0xD074] = 0;
        let mut rng = onenil_season::guest_rng();
        rng.attach_trace();
        let result = drive(&mut m.world, &mut ds, &mut rng);
        (result, rng.take_trace().unwrap().len(), ds)
    };
    let (result, draws, ds) = play();
    assert_eq!(result, Err(Unported("0AB9:7C3F")));
    assert_eq!(play(), (result, draws, ds));
}

/// A byte nobody wrote is never read as zero: the run stops and names it.
#[test]
fn a_read_of_a_byte_the_machine_does_not_hold_stops_with_its_address() {
    let mut ds = vec![0u8; 0x10000];
    let mut blocks = vec![Block {
        slot: 0xDCC0,
        bytes: vec![0; 64],
    }];
    let cells = Cells {
        code: &[],
        load_base: 0,
        unknown: &[(0xD074, 0xD075)], // the driver's first test reads it
        mode: (0xDCC0, 0x17),
    };
    let stop = native::run(Routine::Half, &mut ds, &mut blocks, &cells).unwrap_err();
    assert!(stop.contains("unknown byte 0D074"), "{stop}");
}
