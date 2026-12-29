//! [confirmed: F635 §3, F636 §1] The short match's substitution notice at the natural week-12 injury.
use onenil_campaign::{exe::Exe, guest::Region, world::League};
use onenil_season::{
    guest_rng,
    machine::Machine,
    watch::{self, At, Key},
    week::menu,
    Inputs, Unported,
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

fn week_twelve() -> Option<Machine> {
    let files = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"))
        .join("One-Nil96");
    if !files.join("1-0.EXE").is_file() {
        eprintln!("skipped: no One-Nil96 originals");
        return None;
    }
    let exe = Arc::new(Exe::load(files.join("1-0.EXE")).unwrap());
    let league = League::load(files.join("ENGL-95.DAT")).unwrap();
    let shipped = std::fs::read(files.join("SAVE1.1-0")).unwrap();
    let mut machine = Machine::load(exe.clone(), league.clone(), shipped).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    for _ in 0..11 {
        machine
            .advance(&mut guest_rng(), &Inputs::default())
            .unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    let image = machine.world.to_save_bytes();
    assert_eq!(
        format!("{:x}", Sha256::digest(&image)),
        "520402e3adc22936fa3762e74179a8abbe78444ae9b9559794714ef8ff0bad65"
    );
    Some(Machine::load(exe, league, image).unwrap())
}

#[test]
fn letting_the_notice_pass_keeps_every_draw_and_the_original_save() {
    let Some(mut live) = week_twelve() else {
        return;
    };
    let mut baseline = live.clone();
    let mut expected = guest_rng();
    let mut actual = guest_rng();
    expected.attach_trace();
    actual.attach_trace();
    let original = Inputs::default();
    baseline.advance(&mut expected, &original).unwrap();
    let saw_offer = Arc::new(AtomicBool::new(false));
    let received = saw_offer.clone();
    watch::short_boards(
        |_, _| {},
        || {
            watch::keys(
                move |point| {
                    if point.poll.at == At::Notice {
                        let (_, seconds) = watch::take_injury_board().unwrap();
                        assert_eq!(seconds, 4);
                        received.store(true, Ordering::Relaxed);
                    }
                    None
                },
                || live.advance(&mut actual, &original).unwrap(),
            )
        },
    );
    assert!(saw_offer.load(Ordering::Relaxed));
    let draws = actual.take_trace().unwrap();
    assert_eq!(draws.len(), 17_226);
    assert_eq!(draws, expected.take_trace().unwrap());
    menu::return_to_menu(&mut live.world);
    assert_eq!(
        format!("{:x}", Sha256::digest(live.world.to_save_bytes())),
        "543ce08c25e03adb5b6cfcc85015669707ccc779ef73f646412eac8aada4b508"
    );
}

#[test]
fn a_forced_notice_opens_the_team_screen_even_without_a_key() {
    let Some(mut live) = week_twelve() else {
        return;
    };
    let forced = Arc::new(AtomicBool::new(false));
    let requested = forced.clone();
    let opened = Arc::new(AtomicBool::new(false));
    let shown = opened.clone();
    let result = watch::around_team_screen(
        |returned, world, ds| {
            if returned {
                // [designed: T262] Declared intervention, like F636's forced case: the
                // human's keeper is out while the existing injury request is pending.
                assert_ne!(ds[0xD6E2], 0);
                let club = usize::from(world.u8(Region::HumanClubs, 0));
                let keeper = usize::from(world.u16(Region::Clubs62, 62 * (club - 1)));
                world.set_u8(Region::Players15, 15 * keeper + 8, 0);
            }
        },
        || {
            watch::short_boards(
                |_, _| {},
                || {
                    watch::keys(
                        move |point| match point.poll.at {
                            At::Interval => Some(Key::F9),
                            At::Notice => {
                                let (_, seconds) = watch::take_injury_board().unwrap();
                                assert_eq!(point.poll.notice_seconds, Some(seconds));
                                if seconds == 10 {
                                    let page = watch::screen().unwrap();
                                    let line: Vec<_> = page[3840..]
                                        .iter()
                                        .step_by(2)
                                        .map(|code| code.to_ascii_lowercase())
                                        .collect();
                                    assert!(line
                                        .windows(b"no goalkeeper".len())
                                        .any(|part| part == b"no goalkeeper"));
                                    requested.store(true, Ordering::Relaxed);
                                }
                                None
                            }
                            At::Screen if requested.load(Ordering::Relaxed) => {
                                shown.store(true, Ordering::Relaxed);
                                None
                            }
                            At::Screen => Some(Key::Return),
                            _ => None,
                        },
                        || live.advance(&mut guest_rng(), &Inputs::default()),
                    )
                },
            )
        },
    );
    assert!(forced.load(Ordering::Relaxed), "no forced notice");
    assert!(
        opened.load(Ordering::Relaxed),
        "the forced notice never opened the team screen"
    );
    assert_eq!(result.err(), Some(Unported("0AB9:D5D6")));
}
