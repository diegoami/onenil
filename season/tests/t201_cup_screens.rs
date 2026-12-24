//! [designed: T201] A cup week tells the window its screens: the week, its class and the game as `01EF:4ACD` saw it. Output
//! only: the other week tests keep the original's draws and images.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, World};
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// [confirmed: F475 item 4, F422] of the shipped game's weeks 1 to 8, the friendlies' 1 to 4 have no screens, the league
/// weeks 5 to 7 have theirs and week 8 the League Cup's; each sees the game before the next round is drawn.
#[test]
fn the_weeks_screens_are_recorded() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut machine = Machine::load(exe, league.clone(), save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for week in 1..=8u8 {
        let report = machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
        // [confirmed: F186 item 1] the League Cup's week 8 draws its next round, which has a page; no week before it draws
        assert_eq!(
            report.drawn.as_ref().map(|d| d.kinds.clone()),
            (week == 8).then(|| vec![3]),
            "week {week}"
        );
        // [confirmed: F475 item 4] weeks 1 to 7 are league weeks (class 0), week 8 the League Cup's
        let Some(cup) = report.cup_draw else {
            assert!(week < 5, "week {week} has screens");
            continue;
        };
        assert_eq!(
            (cup.week, cup.class),
            (week, if week < 8 { 0 } else { 3 }),
            "week {week}"
        );
        assert!(week > 4, "week {week} is a friendly's");
        let then = World::new(cup.save, league.clone()).unwrap();
        assert_eq!(then.week(), week);
    }
}
