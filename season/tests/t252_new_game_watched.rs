//! [designed: T252] A new game whose first match is watched plays its week. Needs the originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_engine::watched_compiled::native::REFUSED_UNATTENDED;
use onenil_engine::watched_compiled::survey;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{
    guest_rng, new_game,
    watch::{self, At, Key, Moment, Seen},
    GameRng, Inputs,
};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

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

// [confirmed: T252] The fixture reaches a natural dismissal of the managed keeper in week 12.
fn forced_keeper_start() -> Option<(Machine, GameRng)> {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return None;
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
    Some((machine, rng))
}

/// [designed: T252, T694's case] A forced change that leaves no goalkeeper, with nobody at the keys: the run stops
/// saying what the screen waits for. The game is reached over unchecked callers, so with the sweep's survey open.
#[test]
fn a_side_left_without_a_goalkeeper_stops_an_unattended_run_by_that_name() {
    let Some((mut machine, mut rng)) = forced_keeper_start() else {
        return;
    };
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

/// [confirmed: F689 §2] A fit outfielder can cover the keeper spot after a dismissal.
#[test]
fn the_managed_side_can_finish_after_its_keeper_is_sent_off() {
    let Some((mut machine, mut rng)) = forced_keeper_start() else {
        return;
    };
    survey::open();
    for week in 1..12 {
        let report = machine.advance(&mut rng, &Inputs::default()).unwrap();
        assert_eq!(report.week, week);
        menu::return_to_menu(&mut machine.world);
    }

    #[derive(Default)]
    struct Evidence {
        starting_keeper: bool,
        observed_outfield_injury: bool,
        keeper_foul: bool,
        dismissed: bool,
        notice: bool,
        first_resumed: Option<(usize, u64)>,
        result: Option<[u8; 2]>,
    }
    let evidence = Arc::new(Mutex::new(Evidence::default()));
    let observed = evidence.clone();
    let scripted = evidence.clone();
    let mut keys = VecDeque::from([Key::Space, Key::Home, Key::R, Key::Esc, Key::Return]);
    let report = watch::watch(
        move |moment| {
            let mut proof = observed.lock().unwrap();
            match moment {
                Moment::Start(start) => {
                    let human = start.sides.iter().find(|side| side.human).unwrap();
                    assert_eq!(human.club, 4);
                    let keeper = human.squad[0].as_ref().unwrap();
                    proof.starting_keeper = (keeper.id, keeper.position) == (61, 0);
                }
                Moment::Seen(Seen::Mark(mark))
                    if mark["kind"] == "injury_role" && mark["player"] == 69 =>
                {
                    assert_eq!(mark["club"], 4);
                    assert_eq!(mark["position"], 9);
                    assert_eq!(mark["minute"], 59);
                    assert_eq!(mark["tick"], 652);
                    proof.observed_outfield_injury = true;
                }
                Moment::Seen(Seen::Mark(mark))
                    if mark["kind"] == "keeper_foul"
                        && mark["tick"] == 1062
                        && mark["minute"] == 67 =>
                {
                    assert_eq!(mark["target"], 61);
                    assert_eq!(mark["keeper_target"], true);
                    proof.keeper_foul = true;
                }
                Moment::Seen(Seen::Event {
                    tick: 1062,
                    code: 51,
                    player: 61,
                    minute: 67,
                    ..
                }) => {
                    proof.dismissed = true;
                }
                Moment::Seen(Seen::Tick { tick, snapshot, .. }) if proof.notice => {
                    let scenes = snapshot["scenes"].as_array().unwrap();
                    // [confirmed: F354/F638] A sent-off scene record retains its ID
                    // at the off-pitch coordinate (11, 0).
                    for scene in scenes.iter().filter(|scene| scene["word14"] == 61) {
                        assert_eq!(scene["word0"], 0x000B, "dismissed keeper at tick {tick}");
                    }
                    proof
                        .first_resumed
                        .get_or_insert((tick, scenes[0]["word14"].as_u64().unwrap()));
                }
                Moment::End(end) => proof.result = Some(end.match_score),
                _ => {}
            }
        },
        || {
            watch::keys(
                move |point| {
                    let mut proof = scripted.lock().unwrap();
                    if point.poll.at == At::Notice && point.poll.notice_seconds == Some(10) {
                        assert_eq!(point.poll.tick, 1062);
                        assert!(proof.dismissed);
                        proof.notice = true;
                    }
                    if point.poll.at == At::Screen && proof.notice {
                        let squad = watch::screen_squad();
                        let cover = &squad[0];
                        assert_eq!(cover.id, 62);
                        assert_eq!(cover.position, u8::from(keys.len() >= 3));
                        return Some(
                            keys.pop_front()
                                .expect("forced screen asked for an unexpected key"),
                        );
                    }
                    None
                },
                || machine.advance(&mut rng, &Inputs::default()),
            )
        },
    )
    .unwrap();
    survey::close();
    let proof = evidence.lock().unwrap();
    assert!(proof.starting_keeper && proof.dismissed && proof.notice);
    assert!(proof.observed_outfield_injury && proof.keeper_foul);
    assert_eq!(proof.first_resumed, Some((1062, 62)));
    assert_eq!(proof.result, Some([7, 0]));
    assert_eq!(report.week, 12);
    assert_eq!(machine.world.u8(Region::Players8, 8 * 62 + 6), 0);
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
