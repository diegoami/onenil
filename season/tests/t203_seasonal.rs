//! T203: the week that ends the season hands back the seasonal game when its question is answered yes (F240). The window's
//! side is `desktop/faithful`'s; the comparison with the original's file is recorded in `docs/season/T203.md`.
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::{guest_rng, Inputs};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::Arc;

/// With the player's files: `saves/post-league30` played to its season's end with `y` gives the file the original wrote
/// (`SAVE1.95`, its digest), and the same game as with no answer.
#[test]
fn the_seasonal_game_of_post_league30_is_the_originals() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.cache"));
    let (Ok(save), Ok(league), Some(exe)) = (
        std::fs::read(root.join("saves/post-league30/SAVE1.1-0")),
        std::fs::read(root.join("One-Nil96/ENGL-95.DAT")),
        onenil_campaign::exe::Exe::load(root.join("One-Nil96/1-0.EXE")).ok(),
    ) else {
        eprintln!("skipped: no originals under .cache (rule 14)");
        return;
    };
    let exe = Arc::new(exe);
    let run = |answers: Vec<u8>| {
        let league = League::new(league.clone()).unwrap();
        let mut machine = Machine::load(exe.clone(), league, save.clone()).unwrap();
        machine.world.set_u8(Region::State, 0xF2, 0);
        let inputs = Inputs {
            watch_match: false,
            answers,
        };
        let mut rng = guest_rng();
        let mut seasonal = Vec::new();
        for _ in 0..2 {
            let report = machine.advance(&mut rng, &inputs).expect("the week runs");
            seasonal.extend(report.seasonal);
            onenil_season::week::menu::return_to_menu(&mut machine.world);
        }
        (machine.world.to_save_bytes(), seasonal)
    };
    let (no_image, no_files) = run(Vec::new());
    let (yes_image, yes_files) = run(vec![b'y']);
    assert!(no_files.is_empty());
    assert_eq!(yes_files.len(), 1, "one season ended");
    assert_eq!(
        no_image, yes_image,
        "the answer changes no byte of the game"
    );
    let digest = format!("{:x}", Sha256::digest(&yes_files[0]));
    assert_eq!(&digest[..16], "d1652e7905bc0243", "the original's SAVE1.95");
}
