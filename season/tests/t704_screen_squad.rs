//! [designed: T704] The squad a scripted player reads at a team screen. Needs the originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, screen_squad, At, Key};
use onenil_season::{guest_rng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

#[test]
fn a_wait_of_the_team_screen_shows_the_humans_twenty_places() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    let club = usize::from(m.world.u8(Region::HumanClubs, 0));
    let held: Vec<u16> = (0..20)
        .map(|k| m.world.u16(Region::Clubs62, 62 * (club - 1) + 2 * k))
        .collect();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let taken = seen.clone();
    keys(
        move |point| match point.poll.at {
            At::PreMatch => Some(Key::F9),
            At::Screen => {
                let mut taken = taken.lock().unwrap();
                if taken.is_empty() {
                    *taken = screen_squad();
                }
                Some(Key::Return)
            }
            _ => None,
        },
        || m.advance(&mut guest_rng(), &Inputs::default()),
    )
    .unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.iter().map(|p| p.id).collect::<Vec<_>>(), held);
    assert!(seen[0].fitness >= 1 && seen[0].position == 0);
}
