//! [designed: #548] `R`, stop watching, never loses a goal: the match's score at its end has every goal the match had
//! when the key was read, and so has the statistics screen. Career weeks 1 and 18 of the shipped save, the second a cup
//! tie decided on penalties, with `R` given around every change of the score and after half time's statistics. A
//! shoot-out starts the score cells (`DS:D0C4`, `D0C5`) again from 0-0 to count the kicks [confirmed: F672 §3's table];
//! the match's own score is `DS:D087`, `D086`. Skipped without the originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, watch, At, Key, KeyPoint, MatchEnd, Moment, Seen};
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// What one watched week told of its match.
#[derive(Default, Clone)]
struct Run {
    /// The poll in play last read.
    n: usize,
    /// The score at each poll in play where it changed.
    polls: Vec<(usize, [u8; 2])>,
    /// The statistics screens: the poll and their goals.
    screens: Vec<(usize, [u8; 2])>,
    end: Option<MatchEnd>,
    pressed: bool,
}

fn run(exe: &Arc<Exe>, dir: &Path, image: &[u8], r_at: Option<usize>) -> Run {
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let mut machine = Machine::load(exe.clone(), league, image.to_vec()).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 1);
    let told = Arc::new(Mutex::new(Run::default()));
    let (keyed, watched) = (told.clone(), told.clone());
    let mut rng = guest_rng();
    keys(
        move |point: KeyPoint| {
            if point.poll.at != At::Play {
                return None;
            }
            let mut run = keyed.lock().unwrap();
            run.n = point.n;
            if run.polls.last().map(|p| p.1) != Some(point.poll.score) {
                run.polls.push((point.n, point.poll.score));
            }
            (r_at == Some(point.n)).then(|| {
                run.pressed = true;
                Key::R
            })
        },
        || {
            watch(
                move |moment| {
                    let mut run = watched.lock().unwrap();
                    let n = run.n;
                    match moment {
                        Moment::Seen(Seen::Mark(mark)) if mark["kind"] == "statistics" => {
                            let goals =
                                [0, 1].map(|k| mark["live_goals"][k].as_u64().unwrap() as u8);
                            run.screens.push((n, goals));
                        }
                        Moment::End(end) => run.end = Some(end),
                        _ => {}
                    }
                },
                || {
                    machine
                        .advance(&mut rng, &Inputs::default())
                        .map(|_| ())
                        .unwrap()
                },
            )
        },
    );
    let run = told.lock().unwrap().clone();
    run
}

/// The poll from which the score cells count a shoot-out's kicks: the first where a side's score goes down.
fn shootout(polls: &[(usize, [u8; 2])]) -> Option<usize> {
    polls
        .windows(2)
        .find(|w| w[1].1[0] < w[0].1[0] || w[1].1[1] < w[0].1[1])
        .map(|w| w[1].0)
}

#[test]
fn stop_watching_loses_no_goal() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    // the shipped save's week 1 and, played on with Watch match off, week 18
    let shipped = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let mut starts = vec![(1, shipped.clone())];
    let mut machine = Machine::load(exe.clone(), league, shipped).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for week in 2..=18 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
        if week == 18 {
            starts.push((week, machine.world.to_save_bytes()));
        }
    }
    let mut shootouts = 0;
    for (week, image) in &starts {
        let base = run(&exe, &dir, image, None);
        let end = base.end.clone().expect("a watched match");
        let decided_on_penalties = shootout(&base.polls).is_some();
        shootouts += usize::from(decided_on_penalties);
        assert!(end.match_score != [0, 0], "week {week}: a match with goals");
        let mut at: Vec<usize> = base
            .polls
            .iter()
            .skip(1)
            .flat_map(|&(n, _)| [n.saturating_sub(30), n, n + 1])
            .chain(base.screens.first().map(|&(n, _)| n + 3))
            .collect();
        at.sort_unstable();
        at.dedup();
        let next = AtomicUsize::new(0);
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    while let Some(&n) = at.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let stopped = run(&exe, &dir, image, Some(n));
                        if !stopped.pressed {
                            continue;
                        }
                        let kicks = shootout(&stopped.polls);
                        // the most the match had before the key was read, the kicks of a shoot-out apart
                        let had = stopped
                            .polls
                            .iter()
                            .filter(|p| p.0 <= n && kicks.is_none_or(|from| p.0 < from))
                            .fold([0, 0], |most: [u8; 2], p| {
                                [most[0].max(p.1[0]), most[1].max(p.1[1])]
                            });
                        let end = stopped.end.expect("the match ends");
                        let holds = |score: [u8; 2]| score[0] >= had[0] && score[1] >= had[1];
                        assert!(
                            holds(end.match_score),
                            "week {week}, R at poll {n}: had {had:?}, ended {:?}",
                            end.match_score
                        );
                        if kicks.is_none() {
                            let shown = stopped.screens.last().expect("statistics").1;
                            assert!(
                                holds(shown),
                                "week {week}, R at poll {n}: had {had:?}, statistics {shown:?}"
                            );
                        }
                    }
                });
            }
        });
    }
    assert_eq!(shootouts, 1, "week 18 is decided on penalties");
}
