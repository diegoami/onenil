//! [designed: T252] New games with Watch match on, every refusal listed:
//!
//!     newgame_sweep <league> <1-0.EXE> <first m> <last m> <weeks> [--survey] [--keeper-injuries]
//!
//! Game `m` has the clocks (12, m) and (10, m) and the club 1 + m % 176. Each plays `weeks` weeks, over as many seasons as
//! that is, or to its first refusal. With `--survey` every `1AE2` unset word is counted per caller, per 100 watched
//! matches, and a caller the game would stop at goes on (what the run computes after one is not the original's).
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_engine::watched_compiled::survey;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, watch, At, Key, Moment, Seen};
use onenil_season::week::menu;
use onenil_season::{guest_rng, new_game, Inputs};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// [designed: T252] The human of the sweep: nothing anywhere but at a team screen in play, where a refused line-up (no
/// goalkeeper after a forced change) is mended: `r` on the first place until the line goes, then `PLAY GAME`.
fn appoint_a_goalkeeper() -> impl FnMut(onenil_season::watch::KeyPoint) -> Option<Key> + Send {
    let mut queue = VecDeque::new();
    let mut waits = 0;
    move |point| {
        if point.poll.at != At::Screen {
            return None;
        }
        waits += 1;
        if waits > 400 {
            return None;
        }
        let page = onenil_season::watch::screen().unwrap_or_default();
        let footer: String = page
            .chunks(2)
            .skip(24 * 80)
            .map(|cell| char::from(cell[0]))
            .collect();
        if footer.contains("hit any key") || footer.contains("press any key") {
            return Some(Key::Return);
        }
        if let Some(key) = queue.pop_front() {
            return Some(key);
        }
        if footer.contains("INS-Change") {
            // the menu: `PLAY GAME` first, and after a refusal the squad
            if waits == 1 {
                return Some(Key::Return);
            }
            queue.extend([Key::Home, Key::SmallR, Key::Esc, Key::Return]);
            return Some(Key::Space);
        }
        Some(Key::Esc)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let league = League::load(&args[0]).expect("the league file");
    let exe = Arc::new(onenil_campaign::exe::Exe::load(&args[1]).expect("1-0.EXE"));
    let first: u16 = args[2].parse().expect("first m");
    let last: u16 = args[3].parse().expect("last m");
    let weeks: usize = args[4].parse().expect("weeks");
    let surveying = args.iter().any(|a| a == "--survey");
    let keeper_injuries = args.iter().any(|a| a == "--keeper-injuries");
    assert!(
        !(keeper_injuries && surveying),
        "keeper injury evidence requires native runs without --survey"
    );
    let injuries = Arc::new(AtomicUsize::new(0));
    let classified_injuries = Arc::new(AtomicUsize::new(0));
    let keeper_fouls = Arc::new(AtomicUsize::new(0));
    let keeper_hits = Arc::new(Mutex::new(Vec::new()));
    let next = AtomicU16::new(first);
    // what stopped or was counted: the games, and the times
    let found: Mutex<BTreeMap<String, (Vec<String>, usize)>> = Mutex::default();
    let played = Mutex::new((0usize, 0usize));
    let matches = Arc::new(AtomicUsize::new(0));
    // per caller: the games, the times, and the words the engine's stack held
    type Words = (BTreeSet<u16>, usize, BTreeSet<u16>);
    let words: Mutex<BTreeMap<u16, Words>> = Mutex::default();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let m = next.fetch_add(1, Ordering::Relaxed);
                if m > last {
                    break;
                }
                let note = |what: String, week: usize, times: usize| {
                    let mut found = found.lock().unwrap();
                    let row = found.entry(what).or_default();
                    row.0.push(format!("m{m}w{week}"));
                    row.1 += times;
                };
                let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let club = 1 + (m % 176) as u8;
                    let world = new_game::blank_world(league.clone()).expect("a whole league file");
                    let mut world = world.with_exe(exe.clone());
                    let mut rng = guest_rng();
                    let clock = m as u8;
                    let answers =
                        new_game::Answers::with_clocks((12, clock), (10, clock), vec![club]);
                    if let Err(stop) = new_game::build(&mut world, &mut rng, &answers) {
                        note(format!("build: {}", stop.0), 0, 1);
                        return;
                    }
                    menu::return_to_menu(&mut world);
                    let image = world.to_save_bytes();
                    let mut machine =
                        Machine::load(exe.clone(), league.clone(), image).expect("a machine");
                    machine.world.set_u8(Region::State, 0xF2, 1);
                    for week in 1..=weeks {
                        if surveying {
                            survey::open();
                        }
                        let watched = matches.clone();
                        let injury_count = injuries.clone();
                        let classified = classified_injuries.clone();
                        let hits = keeper_hits.clone();
                        let fouls = keeper_fouls.clone();
                        let result = watch(
                            move |moment| match moment {
                                Moment::Start(start) => {
                                    if start.sides.iter().any(|side| side.human) {
                                        watched.fetch_add(1, Ordering::Relaxed);
                                    }
                                }
                                Moment::Seen(Seen::Event { code: 52, .. }) if keeper_injuries => {
                                    injury_count.fetch_add(1, Ordering::Relaxed);
                                }
                                Moment::Seen(Seen::Mark(mark))
                                    if keeper_injuries && mark["kind"] == "keeper_foul" =>
                                {
                                    fouls.fetch_add(1, Ordering::Relaxed);
                                }
                                Moment::Seen(Seen::Mark(mark))
                                    if keeper_injuries && mark["kind"] == "injury_role" =>
                                {
                                    classified.fetch_add(1, Ordering::Relaxed);
                                    if mark["position"] == 0 {
                                        let tick = mark["tick"].as_u64().unwrap();
                                        let minute = mark["minute"].as_u64().unwrap();
                                        let player = mark["player"].as_u64().unwrap();
                                        let injured_club = mark["club"].as_u64().unwrap();
                                        hits.lock().unwrap().push((
                                            m,
                                            week,
                                            minute,
                                            tick,
                                            player,
                                            injured_club,
                                        ));
                                    }
                                }
                                _ => {}
                            },
                            || {
                                keys(appoint_a_goalkeeper(), || {
                                    machine.advance(&mut rng, &Inputs::default())
                                })
                            },
                        );
                        for ((ret, held), times) in survey::close() {
                            let mut words = words.lock().unwrap();
                            let row = words.entry(ret).or_default();
                            row.0.insert(m);
                            row.1 += times;
                            row.2.insert(held);
                        }
                        played.lock().unwrap().1 += 1;
                        if let Err(stop) = result {
                            note(stop.0.to_string(), week, 1);
                            break;
                        }
                        menu::return_to_menu(&mut machine.world);
                    }
                }));
                if run.is_err() {
                    note("PANIC".to_string(), 0, 1);
                }
                played.lock().unwrap().0 += 1;
            });
        }
    });
    let (games, total) = *played.lock().unwrap();
    let matches = matches.load(Ordering::Relaxed);
    println!("games {games}, weeks run {total}, watched matches {matches}, survey {surveying}");
    if keeper_injuries {
        assert_eq!(
            classified_injuries.load(Ordering::Relaxed),
            injuries.load(Ordering::Relaxed),
            "missing an event-time injury role"
        );
        println!(
            "native keeper foul dispatches {}",
            keeper_fouls.load(Ordering::Relaxed)
        );
        let mut hits = keeper_hits.lock().unwrap();
        hits.sort_unstable();
        println!(
            "natural injuries {}, keeper candidates {}",
            injuries.load(Ordering::Relaxed),
            hits.len()
        );
        for (m, week, minute, tick, player, club) in hits.iter() {
            println!("keeper injury candidate m{m}w{week}, minute {minute}, tick {tick}, club {club}, player {player}");
        }
    }
    for (ret, (at, times, held)) in words.lock().unwrap().iter() {
        let shown: Vec<String> = held.iter().take(6).map(|w| format!("{w:04X}")).collect();
        println!(
            "1AE2 unset, return {ret:04X}: {} games, {times} times, {:.1} per 100 watched matches; the engine holds {} values: {}",
            at.len(),
            100.0 * *times as f64 / matches.max(1) as f64,
            held.len(),
            shown.join(" ")
        );
    }
    for (what, (at, times)) in found.lock().unwrap().iter() {
        let shown: Vec<&str> = at.iter().take(8).map(String::as_str).collect();
        println!(
            "{what}: {} stops/games, {times} times; first at {}",
            at.len(),
            shown.join(" ")
        );
    }
}
