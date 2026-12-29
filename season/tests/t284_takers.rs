//! [confirmed: F640, original 96] A captain can be chosen before a watched match.
use onenil_campaign::{exe::Exe, guest::Region, world::League};
use onenil_season::{
    guest_rng,
    machine::Machine,
    watch::{keys, screen, At, Key},
    week::menu,
    Inputs,
};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
};

fn manual_selection_week() -> Option<Machine> {
    let originals = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.cache"));
    let game = originals.join("One-Nil96");
    if !game.join("1-0.EXE").exists() {
        eprintln!("skipped: the original 96 files are unavailable");
        return None;
    }
    let save = std::fs::read(game.join("SAVE1.1-0")).unwrap();
    let league = League::load(game.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(game.join("1-0.EXE")).unwrap());
    let mut machine = Machine::load(exe, league, save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 1);
    machine.world.set_u8(Region::State, 0xF6, 0);
    Some(machine)
}

#[test]
fn a_manual_captain_choice_leads_to_kickoff_and_a_finished_week() {
    let Some(mut machine) = manual_selection_week() else {
        return;
    };
    let start_week = machine.world.u8(Region::State, 0);
    let mut focused = None;
    let mut chosen = false;
    let kicked_off = Arc::new(AtomicBool::new(false));
    let played = Arc::clone(&kicked_off);
    keys(
        move |point| match point.poll.at {
            At::PreMatch => Some(Key::F9),
            At::Play => {
                if chosen {
                    played.store(true, Ordering::Relaxed);
                }
                None
            }
            At::Selection if !chosen => {
                let page = screen().expect("the captain choice shows a page");
                let row = (1..=11)
                    .find(|row| page[2 * (80 * row + 58) + 1] == 0x70)
                    .expect("a captain is highlighted");
                assert_eq!(
                    &page[2 * (19 * 80 + 62)..][..14]
                        .iter()
                        .step_by(2)
                        .copied()
                        .collect::<Vec<_>>(),
                    b"CAPTAIN"
                );
                if let Some(first) = focused {
                    assert_eq!(row, first % 11 + 1);
                    chosen = true;
                    Some(Key::Return)
                } else {
                    focused = Some(row);
                    Some(Key::Down)
                }
            }
            At::Screen => Some(Key::Return),
            _ => None,
        },
        || machine.advance(&mut guest_rng(), &Inputs::default()),
    )
    .unwrap();
    assert!(
        kicked_off.load(Ordering::Relaxed),
        "the captain was chosen before play continued"
    );
    assert_eq!(machine.world.u8(Region::State, 0), start_week + 1);
}

// [confirmed: 96, shipped English save with manual selection] The original opened the captain and
// goal-kick choices and was given Escape at both. F640 says that a timeout also keeps the holder.
#[test]
fn keeping_the_captain_and_goal_kick_taker_matches_the_original_week() {
    for key in [Some(Key::Esc), None] {
        let Some(mut machine) = manual_selection_week() else {
            return;
        };
        let choices = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&choices);
        let mut rng = guest_rng();
        rng.attach_trace();
        keys(
            move |point| match point.poll.at {
                At::PreMatch | At::Interval => Some(Key::F9),
                At::Screen => Some(Key::Return),
                At::Selection => {
                    let page = screen().expect("the selection screen has a page");
                    let duty: Vec<_> = page[2 * (19 * 80 + 61)..2 * (19 * 80 + 73)]
                        .iter()
                        .step_by(2)
                        .copied()
                        .collect();
                    let expected: &[u8] = match seen.fetch_add(1, Ordering::Relaxed) {
                        0 => b"CAPTAIN",
                        1 => b"GOAL KICK",
                        _ => panic!("the original has two selection prompts in this fixture"),
                    };
                    assert!(duty
                        .windows(expected.len())
                        .any(|letters| letters == expected));
                    key
                }
                _ => None,
            },
            || machine.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        menu::return_to_menu(&mut machine.world);
        assert_eq!(choices.load(Ordering::Relaxed), 2);
        assert_eq!(rng.take_trace().unwrap().len(), 176_134);
        assert_eq!(
            format!("{:x}", Sha256::digest(machine.world.to_save_bytes())),
            "19d7ac39d8a6cb2c9293bb7a9221b366ec08c8cc56a0cbc708d0518774440a6b",
            "the original fixture save with {key:?}",
        );
    }
}
