//! [designed: T210] A watched cup tie that goes to a shoot-out.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// [confirmed: archaeology `runs/T638/run-A-r0001.json` at e64187b7] week 41 of the shipped save watched, after 40 weeks
/// with Watch off: extra time and a shoot-out, won 4-2 by club 112. The original's draws and image.
#[test]
fn the_watched_shoot_out_makes_the_originals_draws_and_image() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe.clone(), league.clone(), save).unwrap();
    let mut rng = guest_rng();
    m.world.set_u8(Region::State, 0xF2, 0); // Watch match off
    for _ in 1..=40 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut m.world);
    }
    // as the original's run starts: the save of week 40, loaded
    let mut m = Machine::load(exe, league, m.world.to_save_bytes()).unwrap();
    let mut rng = guest_rng();
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    rng.attach_trace();
    m.advance(&mut rng, &Inputs::default()).unwrap();
    assert_eq!(rng.take_trace().unwrap().len(), 250_273);
    menu::return_to_menu(&mut m.world);
    let head: String = Sha256::digest(m.world.to_save_bytes())
        .iter()
        .take(4)
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(head, "be9cc134");
}
