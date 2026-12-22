//! T174: the extra event of a match step, `0AB9:DBC6` (F361), run from the engine's generated code.
use onenil_campaign::exe::Exe;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::short_step::step;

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
fn a_step_of_a_gated_match_with_no_goal_runs_the_extra_event() {
    let mut m = machine();
    let mut ds = m.ds_image();
    ds[0xD6E4..0xD6E8].copy_from_slice(&[3, 0, 9, 0]);
    ds[0x0D56] = 0;
    ds[0x0D57] = 11;
    ds[0xD6DD] = 1; // the gate: this match has extra events
    ds[0xD074] = 1; // Watch match off
    let mut rng = onenil_season::guest_rng();
    rng.attach_trace();
    step(&mut m.world, &mut ds, &mut rng).unwrap();
    let sites: Vec<String> = rng
        .take_trace()
        .unwrap()
        .into_iter()
        .map(|d| d.site)
        .collect();
    assert!(
        sites.iter().any(|s| s == "0AB9:DBD1"),
        "the event draws its slot: {sites:?}"
    );
}
