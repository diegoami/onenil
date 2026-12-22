//! T207: the shipped save's week 1 with Watch match on: the watched match runs from the engine's generated code over
//! the season machine. With the player's own files only (rule 14); skipped without them.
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

/// [confirmed: archaeology F160, `runs/T403`] the original's week 1 with Watch on: 176,134 draws and this image.
#[test]
fn the_watched_week_one_makes_the_originals_draws_and_image() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let mut rng = guest_rng();
    rng.attach_trace();
    m.advance(&mut rng, &Inputs::default()).unwrap();
    assert_eq!(rng.take_trace().unwrap().len(), 176_134);
    // [confirmed: F224 item 8] the original's image is taken at the menu
    menu::return_to_menu(&mut m.world);
    let image = Sha256::digest(m.world.to_save_bytes());
    let head: String = image.iter().take(4).map(|b| format!("{b:02x}")).collect();
    assert_eq!(head, "f3aa2e4f");
}
