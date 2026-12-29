//! [confirmed: F640, original 96] A captain can be chosen before a watched match.
use onenil_campaign::{exe::Exe, guest::Region, world::League};
use onenil_season::{
    guest_rng,
    machine::Machine,
    watch::{around_team_screen, keys, screen, At, Key},
    week::menu,
    Inputs,
};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering},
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
    let club = u16::from(machine.world.u8(Region::HumanClubs, 0));
    let first_eleven: [u16; 11] = std::array::from_fn(|place| {
        machine
            .world
            .u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * place)
    });
    let mut focused = None;
    let chosen_player = Arc::new(AtomicU16::new(0));
    let chosen = Arc::clone(&chosen_player);
    let retained = Arc::new(AtomicBool::new(false));
    let inspected = Arc::clone(&retained);
    around_team_screen(
        move |returned, _, ds| {
            if returned || inspected.load(Ordering::Relaxed) {
                return;
            }
            // [confirmed: F328] The captain is the first word of the human side's five duties.
            let word = |at| u16::from_le_bytes([ds[at], ds[at + 1]]);
            let side = (0..2).find(|side| word(0xD6E4 + 2 * side) == club).unwrap();
            let player = chosen_player.load(Ordering::Relaxed);
            // The original's Down and Return chose this captain, recorded in T284.
            assert_eq!(player, 2591);
            assert_eq!(word(0xCF5E + 10 * side), player);
            inspected.store(true, Ordering::Relaxed);
        },
        || {
            keys(
                move |point| match point.poll.at {
                    At::PreMatch | At::Interval => Some(Key::F9),
                    At::Selection if chosen.load(Ordering::Relaxed) == 0 => {
                        let page = screen().expect("the captain choice shows a page");
                        let row = (1..=11)
                            .find(|row| page[2 * (80 * row + 58) + 1] == 0x70)
                            .expect("a captain is highlighted");
                        let duty: Vec<_> = page[2 * (19 * 80 + 62)..][..14]
                            .iter()
                            .step_by(2)
                            .copied()
                            .collect();
                        assert_eq!(duty.as_slice(), b"CAPTAIN");
                        if let Some(first) = focused {
                            assert_eq!(row, first % 11 + 1);
                            assert_ne!(first_eleven[row - 1], first_eleven[first - 1]);
                            chosen.store(first_eleven[row - 1], Ordering::Relaxed);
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
        },
    )
    .unwrap();
    assert!(
        retained.load(Ordering::Relaxed),
        "the chosen captain reached half time"
    );
    assert_eq!(machine.world.u8(Region::State, 0), start_week + 1);
}

// [confirmed: records/T284/original-r0001.json, shipped English save with manual selection] The original opened the captain and
// goal-kick choices and was given Escape at both. F640 says that a timeout also keeps the holder.
#[test]
fn keeping_the_captain_and_goal_kick_taker_matches_the_original_week() {
    let mut escape_trace = None;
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
        let trace = rng.take_trace().unwrap();
        assert_eq!(trace.len(), 176_134);
        if let Some(reference) = &escape_trace {
            assert!(
                reference == &trace,
                "timeout preserves the ordered trace from Escape"
            );
        } else {
            escape_trace = Some(trace);
        }
        assert_eq!(
            format!("{:x}", Sha256::digest(machine.world.to_save_bytes())),
            "19d7ac39d8a6cb2c9293bb7a9221b366ec08c8cc56a0cbc708d0518774440a6b",
            "the original fixture save with {key:?}",
        );
    }
}
