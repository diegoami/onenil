//! T253 (Done when 1): T252's two key scripts given as keys in the window end in the original's images (archaeology F655,
//! F656; `records/T252/original-r0001.json`). The window is the player: it presses each key at the point the script
//! names, in the screens the match shows, and at the polls in play the match is held for.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    watched::Shown,
};
use onenil_season::watch::{At, KeyPoint};
use onenil_season::{guest_rng, machine::Machine, week::menu, Inputs};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn key(name: &str) -> Key {
    match name {
        "Esc" => Key::Escape,
        "Return" => Key::Enter,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Home" => Key::Home,
        "space" => Key::Space,
        "t" => Key::T,
        "R" => Key::R,
        other => panic!("unknown key {other}"),
    }
}

/// The script's entries not yet given, and the points the match has passed.
#[derive(Default)]
struct Script {
    left: Vec<(Value, String)>,
    goals: u64,
    last: u8,
    /// The key of the point the match is held at.
    due: Option<String>,
}

impl Script {
    fn take(&mut self, due: impl Fn(&Value) -> bool) -> Option<String> {
        let at = self.left.iter().position(|(point, _)| due(point))?;
        Some(self.left.remove(at).1)
    }
    /// Whether the match is to be held at this poll in play.
    fn hold(&mut self, point: &KeyPoint) -> bool {
        let goals = point.poll.score[0] + point.poll.score[1];
        self.goals += u64::from(goals.saturating_sub(self.last));
        self.last = goals;
        let (n, goals) = (point.n as u64, self.goals);
        let minute = u64::from(90u16.saturating_sub(point.poll.remaining));
        let number = |v: &Value| v.as_u64().unwrap_or(u64::MAX);
        self.due = self.take(|at| {
            at.get("poll").is_some_and(|v| number(v) <= n)
                || at.get("after_goal").is_some_and(|v| number(v) <= goals)
                || at.get("minute").is_some_and(|v| number(v) <= minute)
        });
        self.due.is_some()
    }
}

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The image of the shipped game after `weeks` weeks with Watch match as given, then with it on, as a save.
fn start(root: &Path, weeks: usize, watch: u8) -> Vec<u8> {
    let dir = root.join("One-Nil96");
    let mut machine = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        std::fs::read(dir.join("SAVE1.1-0")).unwrap(),
    )
    .unwrap();
    machine.world.set_u8(Region::State, 0xF2, watch);
    let mut rng = guest_rng();
    for _ in 0..weeks {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    machine.world.set_u8(Region::State, 0xF2, 1);
    machine.world.to_save_bytes()
}

/// One folder for each window session of this run.
static FOLDERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The week after `weeks` weeks, with `script`'s keys in the match and `before`'s at the screen before it; `watched`
/// when the weeks before were watched too.
fn play(script: &str, weeks: usize, watched: bool, before: &[Key]) -> Option<String> {
    play_with(script, weeks, watched, before, &[], &[])
}

/// As [`play`], with entries more for the script, and keys for the result screen and the team screen it opens.
fn play_with(
    script: &str,
    weeks: usize,
    watched: bool,
    before: &[Key],
    more: &[(Value, &str)],
    result: &[Key],
) -> Option<String> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"));
    Exe::find_cached()?;
    std::fs::metadata(root.join("One-Nil96/SAVE1.1-0")).ok()?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../records/T252");
    let entries: Value = match script {
        "" => Value::Array(Vec::new()),
        name => serde_json::from_slice(&std::fs::read(path.join(name)).unwrap()).unwrap(),
    };
    let script = Arc::new(Mutex::new(Script {
        left: entries
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["at"].clone(), e["key"].as_str().unwrap().to_owned()))
            .chain(more.iter().map(|(at, k)| (at.clone(), (*k).to_owned())))
            .collect(),
        ..Script::default()
    }));
    let folder = Folder(std::env::temp_dir().join(format!(
        "t253s-{}-{}",
        FOLDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        std::process::id()
    )));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("SAVE1.1-0");
    std::fs::write(&save, start(&root, weeks, u8::from(watched))).unwrap();
    std::fs::copy(
        root.join("One-Nil96/ENGL-95.DAT"),
        folder.0.join("ENGL-95.DAT"),
    )
    .unwrap();
    let mut app = Application::new_with_league(
        folder.0.clone(),
        save.clone(),
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    app.controller.speed = 24;
    // [designed] with no keys for it, the screen before the match is passed over
    app.controller.skip_team_screen = before.is_empty();
    let mut before: std::collections::VecDeque<Key> = before.iter().copied().collect();
    app.key(Key::Enter);
    let mut result: std::collections::VecDeque<Key> = result.iter().copied().collect();
    let mut at_result = false;
    // [confirmed: F672 §1] after `R` the result screen is not entered
    // (a shoot-out after it is watched again, F694: its result screen is entered)
    let stopped = more.iter().any(|p| p.1 == "R") && weeks != 40;
    let (mut held, mut seen) = (false, 0);
    let (mut team, mut order, mut notice) = (0u64, 0u64, 0u64);
    // the script counts half time as one wait of the team screen, whose key opens it: what its first screen is given
    let (mut at_half, mut opening): (bool, Option<Option<String>>) = (false, None);
    let end = Instant::now() + Duration::from_secs(90);
    while app.week_playing() || app.controller.screen != Screen::Main {
        app.update();
        // [F624 §2.3] the team screen before the match: its keys, then left by its first item
        if app.controller.screen == Screen::TeamScreen {
            // a refused eleven's line, where the screen draws it, waits for a key of its own
            let refused = app.controller.team.as_ref().is_some_and(|page| {
                let text: Vec<u8> = page.iter().step_by(2).copied().collect();
                text.windows(10).any(|w| w == b"ineligible")
            });
            app.key(if refused {
                Key::Enter
            } else {
                before.pop_front().unwrap_or(Key::Enter)
            });
        }
        app.controller.tick();
        assert!(
            !stopped
                || app
                    .controller
                    .watched
                    .as_ref()
                    .is_none_or(|w| w.shown != Shown::Result),
            "the result screen after R"
        );
        assert!(
            Instant::now() < end,
            "the week does not end: {:?} {:?} team {team} left {:?}",
            app.controller.screen,
            app.controller.watched.as_ref().map(|w| (
                w.shown,
                w.at,
                w.with(|m| (m.steps.len(), m.end.is_some(), m.statistics.len())),
                w.waits().map(|x| (x.0, x.2)),
                w.feed().and_then(|f| f.waits()).map(|x| (x.0, x.2))
            )),
            script.lock().unwrap().left.len()
        );
        if app.controller.screen == Screen::Asked {
            app.key(Key::Escape);
            continue;
        }
        let Some(shown) = app.controller.watched.as_ref() else {
            if app.controller.week_page.is_some() {
                app.key(Key::Escape);
            }
            continue;
        };
        if !held {
            if let Some(feed) = shown.feed() {
                let script = script.clone();
                feed.hold_when(Box::new(move |point| script.lock().unwrap().hold(point)));
                held = true;
            }
        }
        if let Some((at, page, count)) = shown.waits() {
            if count == seen {
                continue;
            }
            seen = count;
            // [confirmed: F672 §4] the result screen and what it opens: their keys are given apart from the script's
            if at == At::Result || at_result {
                at_result = true;
                let left = if at == At::Result {
                    Key::Escape
                } else {
                    Key::Enter
                };
                app.key(result.pop_front().unwrap_or(left));
                // [confirmed: `0AB9:0B53`] the list of events takes its keys until it is closed, and the match waits
                let listed = app.controller.watched.as_ref().is_some_and(|w| w.listing());
                while app.controller.watched.as_ref().is_some_and(|w| w.listing()) {
                    app.key(result.pop_front().expect("a key that closes the list"));
                }
                if listed {
                    app.key(result.pop_front().unwrap_or(left));
                }
                continue;
            }
            let mut script = script.lock().unwrap();
            let number = |v: &Value| v.as_u64().unwrap_or(u64::MAX);
            let named = match at {
                At::Play => script.due.take(),
                At::PreMatch => unreachable!("answered at once"),
                At::Screen | At::Interval => {
                    assert_eq!(page.len(), 4000, "a screen with no page");
                    opening.take().unwrap_or_else(|| {
                        team += 1;
                        script.take(|e| e["screen"] == "team" && number(&e["n"]) == team)
                    })
                }
                At::Order => {
                    order += 1;
                    script.take(|e| e["screen"] == "order" && number(&e["n"]) == order)
                }
                At::Notice => {
                    notice += 1;
                    script.take(|e| e.get("notice").is_some_and(|v| number(v) == notice))
                }
                At::Result => unreachable!("answered above"),
                At::Selection => unreachable!("automatic selection is on for this script"),
            };
            drop(script);
            // a wait with no entry is answered as a week without a script answers it; at a notice, by letting it pass
            let pressed = named.as_deref().map(key).unwrap_or(match at {
                At::Notice => Key::Escape,
                _ => Key::Enter,
            });
            app.key(pressed);
        } else if shown.shown == Shown::Statistics(0) && !at_half {
            at_half = true;
            team += 1;
            let number = |v: &Value| v.as_u64().unwrap_or(u64::MAX);
            opening = Some(
                script
                    .lock()
                    .unwrap()
                    .take(|e| e["screen"] == "team" && number(&e["n"]) == team),
            );
            app.key(Key::Enter);
        } else if shown.shown != Shown::Play {
            app.key(Key::Enter);
        } else if !app.week_playing() && shown.ended() {
            app.key(Key::Enter);
        }
    }
    let script = script.lock().unwrap();
    assert!(script.left.is_empty(), "never reached: {:?}", script.left);
    assert!(result.is_empty(), "keys never asked for: {result:?}");
    app.key(Key::F7);
    Some(format!(
        "{:x}",
        Sha256::digest(std::fs::read(&save).unwrap())
    ))
}

#[test]
fn a_tactic_after_a_goal_a_substitution_and_a_view_from_the_windows_keys() {
    let Some(image) = play("after-goal-sub-view-script.json", 7, false, &[]) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    assert_eq!(
        image,
        "3ffdfd2ffb0b5273c43d82a56cd1eec4093cdb6e9861376a3d4b5d08805a3a16"
    );
}

#[test]
fn a_half_time_tactic_and_a_kick_order_from_the_windows_keys() {
    let Some(image) = play("order-and-own-tactic-script.json", 40, false, &[]) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    assert_eq!(
        image,
        "a1a849c96a88ea5ae006123da4235715c3eeff2d3d13009caf9a4623f5ca8fe1"
    );
}

/// [confirmed: archaeology runs/T660 `team_selections`] Week 41's eleven is refused at the screen before the match:
/// the suspended tenth man is exchanged for the first eligible one through the screen's own player list, and the match
/// is then the original's.
#[test]
fn a_refused_eleven_put_right_at_the_screen_before_the_match() {
    // PLAY GAME, refused; Players; down to the tenth row; pick it; down to the next; place it; back; PLAY GAME
    let mut keys = vec![Key::Enter, Key::Space];
    keys.extend([Key::Down; 10]);
    keys.extend([Key::Enter, Key::Down, Key::Enter, Key::Escape]);
    let Some(image) = play("order-and-own-tactic-script.json", 40, false, &keys) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    assert_eq!(
        image,
        "a1a849c96a88ea5ae006123da4235715c3eeff2d3d13009caf9a4623f5ca8fe1"
    );
}

/// [confirmed: `records/T210/career-r0004.jsonl`, row 26] Week 26 of the watched career, through the window, with no
/// pick. The refused eleven this week once had came from the players of the match carried in `DS:D144` (T699).
#[test]
fn week_26_of_the_watched_career_from_the_window() {
    let Some(image) = play("", 25, true, &[]) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    assert_eq!(
        image,
        "721d4f03b72e4bde0e089c94858b7e2d98d6f770e52eb2da4a5d8d798487fdbc"
    );
}

/// [confirmed: F672 §4; `season/tests/t677_screens.rs`, archaeology `runs/T677`] The result screen's keys from the
/// window: the team screen opened from it and left is not neutral with a player of the eleven injured; the list of
/// events is.
#[test]
fn the_result_screens_keys_from_the_window() {
    for (keys, expected) in [
        (&[Key::Enter, Key::Enter][..], "e5ab9f4c"),
        // [confirmed: `0AB9:0B53`] Esc closes the list Space opens; the next one leaves the screen
        (&[Key::Space, Key::Escape, Key::Escape][..], "3ffdfd2f"),
    ] {
        let Some(image) = play_with("after-goal-sub-view-script.json", 7, false, &[], &[], keys)
        else {
            eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
            return;
        };
        assert_eq!(&image[..8], expected, "{keys:?}");
    }
}

/// [confirmed: F672 §1; `records/T252/r-runs.json`] `R` given in play, with the clock running and stopped: the rest of
/// the match without ticks ends in the original's images.
#[test]
fn stop_watching_from_the_window() {
    for (poll, expected) in [(20_307, "f8929027"), (60_783, "e8f56b77")] {
        let Some(image) = play_with(
            "after-goal-sub-view-script.json",
            7,
            false,
            &[],
            &[(serde_json::json!({ "poll": poll }), "R")],
            &[],
        ) else {
            eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
            return;
        };
        assert_eq!(&image[..8], expected, "R at {poll}");
    }
}

/// [confirmed: F672 §3; `season/tests/t677_screens.rs`, archaeology `runs/T677`] Each half of extra time opens the team
/// screen: a tactic changed there from the window ends in the original's images. Its waits are numbered on from the
/// shoot-out script's eight; `Up` then puts the cursor back on `PLAY GAME`, which the window's Return takes.
#[test]
fn a_tactic_at_either_half_of_extra_time_from_the_window() {
    let cup: Vec<Value> = serde_json::from_slice(
        &std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../records/T252/order-and-own-tactic-script.json"),
        )
        .unwrap(),
    )
    .unwrap();
    // [confirmed: F672 §3] the first run's match ends in extra time, so no kick order is asked for
    for (first, shootout, expected) in [(9, false, "ca44593b"), (10, true, "a5c4b0b9")] {
        let extra: Vec<(Value, &str)> = cup
            .iter()
            .filter(|e| shootout || e["at"]["screen"] != "order")
            .map(|e| (e["at"].clone(), e["key"].as_str().unwrap()))
            .chain(
                ["Down", "Return", "Home", "Return", "Esc", "Up"]
                    .into_iter()
                    .zip(first..)
                    .map(|(key, n)| (serde_json::json!({"screen": "team", "n": n}), key)),
            )
            .collect();
        let Some(image) = play_with("", 40, false, &[], &extra, &[]) else {
            eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
            return;
        };
        assert_eq!(&image[..8], expected, "from wait {first}");
    }
}

/// [confirmed: the listing `CBF0`; `season/tests/t252_keys.rs`] `S` in the squad list of the screen before the match asks
/// for the sale, from the window: `N` leaves the week as the screen opened and left does, `Y` lists the player.
#[test]
fn a_sale_asked_at_the_screen_before_the_match_is_answered_from_the_window() {
    let run = |keys: &[Key]| play("", 0, false, keys);
    let Some(left) = run(&[Key::Space, Key::Escape, Key::Enter]) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let declined = run(&[Key::Space, Key::S, Key::N, Key::Escape, Key::Enter]).unwrap();
    assert_eq!(declined, left, "a sale declined changes nothing");
    let listed = run(&[
        Key::Space,
        Key::S,
        Key::Y,
        Key::Space,
        Key::Escape,
        Key::Enter,
    ])
    .unwrap();
    assert_ne!(listed, left, "a sale accepted lists the player");
}

/// [confirmed: archaeology T694; F672 §1] `R` in extra time: the rest is not watched, but the shoot-out is again, and the
/// human's kick order is asked for before it: the window shows it and takes the script's keys.
#[test]
fn a_shoot_out_after_r_in_extra_time_is_watched_in_the_window() {
    let Some(image) = play_with(
        "order-and-own-tactic-script.json",
        40,
        false,
        &[],
        &[(serde_json::json!({ "poll": 87_306 }), "R")],
        &[],
    ) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    assert_eq!(&image[..8], "4074a863");
}
