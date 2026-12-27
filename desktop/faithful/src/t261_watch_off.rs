//! [confirmed: F673] Drive the original's allowance cases through the application's live-week key route.
#[path = "../../../season/tests/support/t678.rs"]
mod bench;

use super::Application;
use crate::controller::{Key, Screen};
use crate::watched::{short_board, Feed};
use onenil_campaign::world::World;
use onenil_season::watch::{self, At};
use onenil_season::{guest_rng, Inputs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn watch_off_window_matches_the_t678_substitution_bench() {
    bench::each_case(|machine, case| {
        let before = World::new(
            machine.world.to_save_bytes(),
            machine.world.league().clone(),
        )
        .unwrap();
        let exe = machine.world.exe().unwrap().clone();
        let feed = Arc::new(Feed::unwatched());
        // The T678 cases use the headless repair before kick-off, then take control at half time.
        feed.show_before_match(false);
        let mut app = Application::new(Default::default(), Default::default(), false).unwrap();
        app.live = Some((feed.clone(), before.clone()));
        let exhausted = Arc::new(AtomicBool::new(false));
        let source = exhausted.clone();
        let boards = feed.clone();
        let keys = feed.clone();
        app.week_job = Some(std::thread::spawn(move || {
            bench::verify(case, machine, |machine| {
                watch::short_boards(
                    move |kind, board| {
                        let page = short_board(&exe, &before, &board).unwrap();
                        boards.show_short_board(kind, page);
                    },
                    || {
                        watch::keys(
                            move |point| {
                                if source.load(Ordering::Acquire) {
                                    return None;
                                }
                                if point.poll.at == At::Notice {
                                    watch::take_injury_board();
                                    return None;
                                }
                                keys.key_point(point, watch::screen())
                            },
                            || {
                                machine
                                    .advance(&mut guest_rng(), &Inputs::default())
                                    .map(drop)
                            },
                        )
                    },
                )
            });
            Err("end of allowance check".into())
        }));

        let mut keys = case.keys.chars();
        let mut interval = false;
        let deadline = Instant::now() + Duration::from_secs(30);
        while !app.week_job.as_ref().unwrap().is_finished() {
            assert!(
                Instant::now() < deadline,
                "{}: the week is stuck",
                case.name
            );
            app.show_match();
            match app.controller.screen {
                Screen::MatchBoard => {
                    if feed.waits().is_some_and(|(at, _, _)| at == At::Interval) {
                        assert!(!interval, "{}: repeated half-time board", case.name);
                        interval = true;
                    }
                    app.key(Key::Space);
                }
                Screen::TeamScreen => {
                    assert!(interval, "{}: team screen before half time", case.name);
                    let key = match keys.next() {
                        Some('S') => Key::Space,
                        Some('D') => Key::Down,
                        Some('R') => Key::Enter,
                        Some('E') => Key::Escape,
                        Some(key) => panic!("unknown bench key {key}"),
                        // The original still wants a key. Release this test's input source and
                        // verify that the routine had not returned from the interval.
                        None => {
                            exhausted.store(true, Ordering::Release);
                            Key::F9
                        }
                    };
                    app.key(key);
                }
                _ => std::thread::sleep(Duration::from_millis(1)),
            }
        }
        app.week_job.take().unwrap().join().unwrap().unwrap_err();
        assert!(
            interval && keys.next().is_none(),
            "{}: unplayed keys",
            case.name
        );
    });
}
