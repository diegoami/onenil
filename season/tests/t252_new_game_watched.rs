//! [designed: T252] A new game whose first match is watched plays its week. Needs the originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, new_game, Inputs};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// [confirmed: archaeology F544, T709] `1AE2`'s unset word at the calls returning to `37BC`, `37D1`, `37FA` and `1C00` is
/// what the path has just computed: the games of clocks (12, m) and (10, m), club 1 + m, whose week 1 meets those.
#[test]
fn week_one_of_a_new_game_is_watched_to_its_end() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    for m in [18u8, 19] {
        let world = new_game::blank_world(league.clone()).unwrap();
        let mut world = world.with_exe(exe.clone());
        let mut rng = guest_rng();
        let answers = new_game::Answers::with_clocks((12, m), (10, m), vec![1 + m]);
        new_game::build(&mut world, &mut rng, &answers).unwrap();
        menu::return_to_menu(&mut world);
        let mut machine =
            Machine::load(exe.clone(), league.clone(), world.to_save_bytes()).unwrap();
        machine.world.set_u8(Region::State, 0xF2, 1);
        let week = machine.advance(&mut rng, &Inputs::default());
        assert!(week.is_ok(), "m {m}: {:?}", week.err().map(|e| e.0));
    }
}
