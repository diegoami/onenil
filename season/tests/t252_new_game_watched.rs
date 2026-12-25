//! [designed: T252] A new game whose first match is watched plays its week. Needs the originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_engine::watched_compiled::native::REFUSED_UNATTENDED;
use onenil_engine::watched_compiled::survey;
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

/// [designed: T252, T694's case] A forced change that leaves no goalkeeper, with nobody at the keys: the run stops
/// saying what the screen waits for. The game is reached over unchecked callers, so with the sweep's survey open.
#[test]
fn a_side_left_without_a_goalkeeper_stops_an_unattended_run_by_that_name() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let world = new_game::blank_world(league.clone()).unwrap();
    let mut world = world.with_exe(exe.clone());
    let mut rng = guest_rng();
    let answers = new_game::Answers::with_clocks((12, 3), (10, 3), vec![4]);
    new_game::build(&mut world, &mut rng, &answers).unwrap();
    menu::return_to_menu(&mut world);
    let mut machine = Machine::load(exe, league, world.to_save_bytes()).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 1);
    for week in 1..=12 {
        survey::open();
        let result = machine.advance(&mut rng, &Inputs::default()).map(|_| ());
        survey::close();
        if week < 12 {
            result.unwrap_or_else(|e| panic!("week {week}: {}", e.0));
            menu::return_to_menu(&mut machine.world);
        } else {
            assert_eq!(result.unwrap_err().0, REFUSED_UNATTENDED);
        }
    }
}

/// [confirmed: archaeology T709, the run of new game 93] A stack address left unset is read 6 lower in the second half:
/// `41A7` finds `3E60h` in the first and `3E5Ah` in the second.
#[test]
fn the_second_half_runs_six_bytes_lower_on_the_stack() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let world = new_game::blank_world(league.clone()).unwrap();
    let mut world = world.with_exe(exe.clone());
    let mut rng = guest_rng();
    let answers = new_game::Answers::with_clocks((12, 93), (10, 93), vec![94]);
    new_game::build(&mut world, &mut rng, &answers).unwrap();
    menu::return_to_menu(&mut world);
    let mut machine = Machine::load(exe, league, world.to_save_bytes()).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 1);
    survey::open();
    machine.advance(&mut rng, &Inputs::default()).unwrap();
    let held: Vec<u16> = survey::close()
        .keys()
        .filter(|(ret, _)| *ret == 0x41A7)
        .map(|&(_, word)| word)
        .collect();
    assert_eq!(held, [0x3E5A, 0x3E60]);
}

/// [confirmed: archaeology T709, F701: the original's own weeks] Week 1 of five new games, watched, to the draw and the
/// saved image: `2BC6`'s word from the mouse poll, both stack depths and `4180`'s with `DS:CF54` set are all met.
#[test]
fn week_one_of_five_new_games_is_the_originals() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    for (m, draws, image) in [
        (1u16, 177_340, "0fddc825"),
        (2, 194_467, "098b379b"),
        (6, 192_623, "bc173639"),
        (93, 182_705, "c9e1ad47"),
        (176, 201_008, "e795475f"),
    ] {
        let club = 1 + (m % 176) as u8;
        let world = new_game::blank_world(league.clone()).unwrap();
        let mut world = world.with_exe(exe.clone());
        let mut rng = guest_rng();
        let clock = m as u8;
        let answers = new_game::Answers::with_clocks((12, clock), (10, clock), vec![club]);
        new_game::build(&mut world, &mut rng, &answers).unwrap();
        menu::return_to_menu(&mut world);
        let mut machine =
            Machine::load(exe.clone(), league.clone(), world.to_save_bytes()).unwrap();
        machine.world.set_u8(Region::State, 0xF2, 1);
        rng.attach_trace();
        let week = machine.advance(&mut rng, &Inputs::default());
        assert!(week.is_ok(), "m {m}: {:?}", week.err().map(|e| e.0));
        assert_eq!(rng.take_trace().unwrap().len(), draws, "m {m}");
        menu::return_to_menu(&mut machine.world);
        let digest = <sha2::Sha256 as sha2::Digest>::digest(machine.world.to_save_bytes());
        assert!(
            format!("{digest:x}").starts_with(image),
            "m {m}: {digest:x}"
        );
    }
}

/// [confirmed: archaeology T709, the run of new game 93 at delay 0] With no mouse poll the older word stands where
/// `2BC6`'s way A reads: the first such entry finds `010Bh`, and the week runs on.
#[test]
fn at_delay_zero_the_older_word_stands_where_2bc6_reads() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let world = new_game::blank_world(league.clone()).unwrap();
    let mut world = world.with_exe(exe.clone());
    let mut rng = guest_rng();
    let answers = new_game::Answers::with_clocks((12, 93), (10, 93), vec![94]);
    new_game::build(&mut world, &mut rng, &answers).unwrap();
    menu::return_to_menu(&mut world);
    // the delay byte, `[DS:D7D2]+2`
    world.set_u8(Region::State, 2, 0);
    let mut machine = Machine::load(exe, league, world.to_save_bytes()).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 1);
    survey::open();
    machine.advance(&mut rng, &Inputs::default()).unwrap();
    let held: Vec<u16> = survey::close()
        .keys()
        .filter(|(ret, _)| *ret == 0x2BDF)
        .map(|&(_, word)| word)
        .collect();
    assert!(held.contains(&0x010B), "{held:04X?}");
}
