//! [designed: T249] The shown match as an output of the week.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{watch, Moment, Seen};
use onenil_season::week::generated::{self, Entry};
use onenil_season::week::{blank_world, menu};
use onenil_season::{guest_rng, Inputs};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// One half on a blank world whose clock has three ticks to run: what it returns, its draws and its bytes.
fn half() -> (String, Vec<u8>, Vec<u8>, String) {
    let mut world = blank_world();
    let mut ds = vec![0u8; 0x10000];
    ds[0xD0B8] = 1; // the clock runs
    ds[0xD0AE] = 3; // ticks left
    for k in 1..=22usize {
        ds[0x0B17 + k] = k as u8; // the order of the turns
    }
    ds[0xCCEF + 25 * 5] = 9; // a byte of one player's record
    ds[0xCF2E] = 7; // and of a linesman's
    let mut rng = guest_rng();
    rng.attach_trace();
    let result = generated::run(&mut world, &mut ds, &mut rng, Entry::Half);
    let draws = format!("{:?}", rng.take_trace());
    (format!("{result:?}"), ds, world.to_save_bytes(), draws)
}

#[test]
fn a_shown_half_is_told_tick_by_tick_and_runs_as_it_does_unwatched() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let watched = watch(move |m| log.lock().unwrap().push(m), half);
    assert_eq!(watched, half(), "observing changes nothing");
    let seen = seen.lock().unwrap();
    assert_eq!(seen.first(), Some(&Moment::Part(Entry::Half)));
    let ticks: Vec<usize> = seen
        .iter()
        .filter_map(|m| match m {
            Moment::Seen(Seen::Tick { tick, snapshot, .. }) => {
                assert_eq!(snapshot["scenes"].as_array().map(Vec::len), Some(22));
                assert!(snapshot["ball"].is_object());
                Some(*tick)
            }
            _ => None,
        })
        .collect();
    assert_eq!(ticks, [1, 2, 3]);
    let left: Vec<u64> = seen
        .iter()
        .filter_map(|m| match m {
            Moment::Seen(Seen::Clock { clock, .. }) => clock["remaining"].as_u64(),
            _ => None,
        })
        .collect();
    assert_eq!(left.last(), Some(&0));
    let turns: Vec<(usize, u8, u8)> = seen
        .iter()
        .filter_map(|m| match m {
            Moment::Seen(Seen::Turn {
                tick, slot, player, ..
            }) => Some((*tick, *slot, player[0])),
            _ => None,
        })
        .collect();
    let slots: Vec<u8> = turns.iter().filter(|t| t.0 == 1).map(|t| t.1).collect();
    assert_eq!(slots, (1..=22).collect::<Vec<u8>>());
    assert_eq!(turns.len(), 3 * 22);
    assert!(seen
        .iter()
        .any(|m| matches!(m, Moment::Seen(Seen::Officials { .. }))));
    // the half's end is queued (`0F94`, code 0x40) in its tick
    assert!(seen.iter().any(|m| matches!(
        m,
        Moment::Seen(Seen::Event {
            tick: 3,
            code: 0x40,
            minute: 3,
            ..
        })
    )));
    assert!(seen
        .iter()
        .any(|m| matches!(m, Moment::Seen(Seen::Mark(mark)) if mark["kind"] == "remaining_time")));
}

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// [confirmed: archaeology F160, F473, `runs/T478`] the original's weeks 1-9 with Watch on: draws and image digests,
/// kept with the observer on; each shown match is told from its kick-off to its end.
#[test]
fn the_originals_weeks_keep_their_draws_and_images_under_observation() {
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
    // (draws, image digest, the goal lists as (side, scorer), the substitutions as (off, on)). Goals: weeks 1-4 as
    // `records/T207/scorers-r0001.json`; weeks 5-8 goals and substitutions as archaeology
    // `runs/T478/watched-shots-r0005.json`..`r0008.json` at 7e2a9542. Substitutions of weeks 1-4 [derived: what the
    // run whose draws and image are the original's holds]. Week 9's: `watched-shots-r0009.json` at eab3cc0a.
    type Week = (
        usize,
        &'static str,
        &'static [(u8, u16)],
        &'static [(u16, u16)],
    );
    let weeks: [Week; 9] = [
        (
            176134,
            "f3aa2e4f",
            &[(0, 329), (0, 325), (0, 329), (0, 330), (1, 2591)],
            &[],
        ),
        (187221, "c0c3a6a3", &[(0, 2590), (1, 3510)], &[(3505, 3517)]),
        (
            183207,
            "cc464890",
            &[(1, 556), (1, 551), (1, 556)],
            &[(544, 555)],
        ),
        (
            188948,
            "7cc8b1ba",
            &[(0, 976), (1, 2588), (1, 2586)],
            &[(966, 974)],
        ),
        (191146, "859e2bd1", &[(0, 2076)], &[]),
        (
            190003,
            "e38d6ea5",
            &[(0, 2590), (0, 2591), (0, 2589)],
            &[(2666, 2665), (2669, 2672)],
        ),
        (
            184506,
            "4312b769",
            &[(1, 2588), (1, 2590)],
            &[(2143, 2144), (2147, 2157)],
        ),
        (
            188942,
            "a462a245",
            &[(1, 2590), (1, 2585), (1, 2587)],
            &[(2856, 2853), (2854, 2846)],
        ),
        (
            197_789,
            "5eda439f",
            &[(0, 2591), (0, 2591), (0, 2588), (1, 2113)],
            &[(2111, 2113), (2108, 2112)],
        ),
    ];
    for (draws, image, goals, subs) in weeks {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        rng.attach_trace();
        watch(
            move |moment| log.lock().unwrap().push(moment),
            || m.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        assert_eq!(rng.take_trace().unwrap().len(), draws);
        menu::return_to_menu(&mut m.world);
        let head: String = Sha256::digest(m.world.to_save_bytes())
            .iter()
            .take(4)
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(head, image);
        check_matches(&m, &seen.lock().unwrap(), goals, subs);
    }
}

/// Every match told is whole, and its score and goal lists agree with each other.
fn check_matches(m: &Machine, seen: &[Moment], goals: &[(u8, u16)], subs: &[(u16, u16)]) {
    let starts = seen
        .iter()
        .filter(|m| matches!(m, Moment::Start(_)))
        .count();
    let ends: Vec<_> = seen
        .iter()
        .filter_map(|m| match m {
            Moment::End(end) => Some(end),
            _ => None,
        })
        .collect();
    assert_eq!((starts, ends.len()), (1, 1));
    let told: Vec<(u8, u16)> = ends[0].goals.iter().map(|g| (g.side, g.player)).collect();
    assert_eq!(told, goals);
    let mut substitutions = Vec::new();
    if let Some(Moment::Start(start)) = seen.iter().find(|m| matches!(m, Moment::Start(_))) {
        let ids = |side: usize, range: std::ops::Range<usize>| {
            start.sides[side].squad[range]
                .iter()
                .flatten()
                .map(|p| p.id)
                .collect::<Vec<_>>()
        };
        let mut on: Vec<u16> = [ids(0, 0..11), ids(1, 0..11)].concat();
        let bench: Vec<u16> = [ids(0, 11..20), ids(1, 11..20)].concat();
        for moment in seen {
            // the announcement's first man goes off, its second comes on
            if let Moment::Seen(Seen::Mark(mark)) = moment {
                if mark["kind"] == "replacement_announcement" {
                    let player = |key: &str| mark[key].as_u64().unwrap() as u16;
                    let (off, comes) = (player("first_player"), player("second_player"));
                    let at = on.iter().position(|&p| p == off).expect("he is on");
                    assert!(bench.contains(&comes) && !on.contains(&comes));
                    on[at] = comes;
                    substitutions.push((off, comes));
                }
            }
        }
    }
    assert_eq!(substitutions, subs);
    let mut marks = std::collections::BTreeMap::new();
    let (mut passes, mut full, mut turns) = (0, 0, Vec::new());
    for moment in seen {
        match moment {
            Moment::Seen(Seen::Turn { slot, .. }) => turns.push(*slot),
            Moment::Seen(Seen::Tick { .. }) => {
                passes += 1;
                full += usize::from(turns.len() == 22);
                let mut distinct = turns.clone();
                distinct.sort_unstable();
                distinct.dedup();
                assert_eq!(distinct.len(), turns.len(), "one turn a player in a pass");
                turns.clear();
            }
            Moment::Seen(Seen::Officials { mark, .. }) => {
                *marks.entry((mark[4], mark[5])).or_insert(0) += 1;
            }
            Moment::Seen(Seen::Event { code, .. }) if [50, 51].contains(code) => {
                *marks.entry((0, *code)).or_insert(0) += 1;
            }
            _ => {}
        }
    }
    // the score is told where the original draws it again, and the last of those is the match's
    let drawn: Vec<String> = seen
        .iter()
        .filter_map(|m| match m {
            Moment::Seen(Seen::Mark(mark)) if mark["kind"] == "score" => {
                Some(mark["score"].to_string())
            }
            _ => None,
        })
        .collect();
    let score = ends[0].score;
    if score != [0, 0] {
        assert_eq!(drawn.last(), Some(&format!("[{},{}]", score[0], score[1])));
        assert!(drawn.len() >= goals.len());
    }
    // the statistics at half time and at the end carry the screen's cells: the bookings and red cards among the nine
    // numbers are those the match queued
    let statistics: Vec<String> = seen
        .iter()
        .filter_map(|m| match m {
            Moment::Seen(Seen::Mark(mark)) if mark["kind"] == "statistics" => {
                let column = |k: usize| {
                    (0..2)
                        .map(|side| mark["numbers"][side][k].as_u64().expect("a number"))
                        .sum::<u64>()
                };
                Some(format!("{} {}", column(7), column(8)))
            }
            _ => None,
        })
        .collect();
    assert_eq!(statistics.len(), 2);
    let queued = |code: u8| {
        seen.iter()
            .filter(|m| matches!(m, Moment::Seen(Seen::Event { code: c, .. }) if *c == code))
            .count()
    };
    assert_eq!(statistics[1], format!("{} {}", queued(50), queued(51)));
    assert!(passes > 3000 && full == passes, "22 turns in every pass");
    // the mark's character and colour (F638 §6.4): a card (FEh) yellow or red exactly when a man is booked or sent off
    assert_eq!(
        marks.contains_key(&(0xFE, 0x0E)),
        marks.contains_key(&(0, 50))
    );
    assert_eq!(
        marks.contains_key(&(0xFE, 0x0C)),
        marks.contains_key(&(0, 51))
    );
    // and a linesman's flag, to one side or the other
    assert!(marks.contains_key(&(0xAE, 0x0E)) && marks.contains_key(&(0xAF, 0x0E)));
    for end in ends {
        for side in 0..2u8 {
            let listed = end.goals.iter().filter(|g| g.side == side).count();
            assert_eq!(listed, usize::from(end.score[usize::from(side)]).min(11));
        }
        for goal in &end.goals {
            assert!(goal.player != 0 && !m.world.league().surname(goal.player).is_empty());
        }
    }
}

/// [confirmed: archaeology `runs/T638/run-C-r0001.json` at 24d57ba4] the shipped save's week 24 watched, after 23 weeks
/// with Watch off: a goal that does not count is in no list, and an own goal is listed for the other side with the flag.
#[test]
fn an_own_goal_is_told_by_the_goal_list_and_its_flag() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    let mut rng = guest_rng();
    m.world.set_u8(Region::State, 0xF2, 0); // Watch match off
    for _ in 1..=23 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut m.world);
    }
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    rng.attach_trace();
    watch(
        move |moment| log.lock().unwrap().push(moment),
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    assert_eq!(rng.take_trace().unwrap().len(), 196_275);
    menu::return_to_menu(&mut m.world);
    let head: String = Sha256::digest(m.world.to_save_bytes())
        .iter()
        .take(4)
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(head, "449276b3");
    let seen = seen.lock().unwrap();
    let Some(Moment::End(end)) = seen.iter().find(|m| matches!(m, Moment::End(_))) else {
        panic!("no end")
    };
    let told: Vec<(u8, u16, bool)> = end
        .goals
        .iter()
        .map(|g| (g.side, g.player, g.flagged))
        .collect();
    assert_eq!(end.score, [2, 0]);
    assert_eq!(told, [(0, 1962, true), (0, 2593, false)]);
}

/// [confirmed: archaeology `runs/T656/run-r0001.json` at 4cb94cf8, F651] the shipped save's week 18 watched, after 17
/// weeks with Watch off, from the loaded save: 1-1 after extra time, then 103 (side 1) through 2-0 on penalties. The
/// match's score and the goal list are told apart from the shoot-out's tally, and the score at each goal.
#[test]
fn a_shoot_outs_tally_is_told_apart_from_the_matchs_score_and_goals() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe.clone(), league.clone(), save).unwrap();
    let mut rng = guest_rng();
    m.world.set_u8(Region::State, 0xF2, 0); // Watch match off
    for _ in 1..=17 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut m.world);
    }
    let mut m = Machine::load(exe, league, m.world.to_save_bytes()).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let mut rng = guest_rng();
    rng.attach_trace();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    watch(
        move |moment| log.lock().unwrap().push(moment),
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    assert_eq!(rng.take_trace().unwrap().len(), 234_993);
    menu::return_to_menu(&mut m.world);
    let head: String = Sha256::digest(m.world.to_save_bytes())
        .iter()
        .take(4)
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(head, "583f37f2");
    let seen = seen.lock().unwrap();
    let Some(Moment::End(end)) = seen.iter().find(|m| matches!(m, Moment::End(_))) else {
        panic!("no end")
    };
    assert_eq!((end.match_score, end.score), ([1, 1], [0, 2]));
    let told: Vec<(u8, u16)> = end.goals.iter().map(|g| (g.side, g.player)).collect();
    assert_eq!(told, [(0, 2589), (1, 2048)]);
    // the score drawn before the shoot-out begins is the match's
    let before = seen
        .iter()
        .take_while(|m| **m != Moment::Part(Entry::ShootOut))
        .filter_map(|m| match m {
            Moment::Seen(Seen::Mark(mark)) if mark["kind"] == "score" => {
                Some(mark["score"].to_string())
            }
            _ => None,
        })
        .last();
    assert_eq!(before.as_deref(), Some("[1,1]"));
}
