//! T174: the matchday's hooks wired to their routines: a computer club's selection `9CAC`, the squad pass `1897` and the cup tail `E87A` (F317).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::hooks::MachineHooks;
use onenil_season::week::matchday::Hooks;
use onenil_season::Unported;
use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    // the kind 2 is due in week 9 (`DS:0D0C`); no other table is read by the cup tail
    let exe = Arc::new(Exe::synthetic(&[(0x0D0C, &[0, 0, 9])]));
    Machine::load(exe, League::new(data).unwrap(), save).unwrap()
}

#[test]
fn the_cup_tail_ends_a_week_normally_and_pays_the_winner_in_a_final_week() {
    let mut m = machine();
    let at = 174 * 4 + 3 * 8; // club 5, week 9
    m.world.set_u8(Region::Clubs174, at, 2);
    let mut rng = onenil_season::guest_rng();
    let mut ds = m.ds_image();
    let mut hooks = MachineHooks {
        ds: &mut ds,
        shown: false,
        substitutions: Default::default(),
    };
    m.world.set_u8(Region::State, 0, 9);
    assert_eq!(hooks.cup_tail(&mut m.world, &mut rng, &[5], 9), Ok(()));
    // the final's week 0x25: club 5 lost week 9, so its opponent, club 7, is the winner: byte +0x38 := 8, the staff raise
    m.world.set_u8(Region::State, 0, 0x25);
    m.world.set_u8(Region::Clubs174, at + 1, 7);
    assert_eq!(hooks.cup_tail(&mut m.world, &mut rng, &[5], 9), Ok(()));
    assert_eq!(m.world.u8(Region::Clubs62, 62 * 6 + 0x38), 8);
    assert_eq!(m.world.u8(Region::Clubs62, 62 * 6 + 0x35), 2);
    // nothing is due for club 6
    assert_eq!(hooks.cup_tail(&mut m.world, &mut rng, &[6], 9), Ok(()));
    assert_eq!(rng.draw_count(), 0);
}

#[test]
fn the_selection_and_the_squad_pass_are_no_longer_unported() {
    let mut m = machine();
    let mut rng = onenil_season::guest_rng();
    let mut ds = m.ds_image();
    let mut hooks = MachineHooks {
        ds: &mut ds,
        shown: false,
        substitutions: Default::default(),
    };
    // the synthetic executable holds no selection tables: the routine is reached and asks for them
    let selection = hooks.selection(&mut m.world, 3);
    assert_ne!(selection, Err(Unported("0AB9:9CAC")));
    let pass = hooks.squad_pass(&mut m.world, &mut rng, 3, 1, 0, 0);
    assert_ne!(pass, Err(Unported("1998:1897")));
}
