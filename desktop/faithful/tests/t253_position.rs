//! [confirmed: the listings `CBF0`, `CE64`, `CE8F`; `docs/season/T252.md`] In a match the squad list takes `r` and `R`,
//! from the window: the symbol of the player's position in the list steps and steps back, and the match goes on. The
//! screen is reached at week 8's substitution notice, by T252's script up to it. A natural goalkeeper is refused.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use onenil_season::watch::At;
use onenil_season::{guest_rng, machine::Machine, week::menu, Inputs};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_players_position_is_stepped_in_the_match_from_the_window() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"));
    let game = root.join("One-Nil96");
    if Exe::find_cached().is_none() || !game.join("SAVE1.1-0").is_file() {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    }
    let folder = Folder(std::env::temp_dir().join(format!("t253pos-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("SAVE1.1-0");
    // week 8 from seven weeks unwatched, Watch match on
    let mut machine = Machine::load(
        Arc::new(Exe::load(game.join("1-0.EXE")).unwrap()),
        League::load(game.join("ENGL-95.DAT")).unwrap(),
        std::fs::read(game.join("SAVE1.1-0")).unwrap(),
    )
    .unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for _ in 0..7 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    machine.world.set_u8(Region::State, 0xF2, 1);
    std::fs::write(&save, machine.world.to_save_bytes()).unwrap();
    std::fs::copy(game.join("ENGL-95.DAT"), folder.0.join("ENGL-95.DAT")).unwrap();
    let mut app = Application::new_with_league(
        folder.0.clone(),
        save,
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    app.controller.speed = 24;
    app.controller.skip_team_screen = true;
    app.key(Key::Enter);
    // the script's keys at the team screen's waits up to the notice
    let mut script = VecDeque::from([
        Key::Down,
        Key::Enter,
        Key::Enter,
        Key::Escape,
        Key::Up,
        Key::Space,
        Key::Enter,
        Key::Escape,
        Key::Enter,
    ]);
    // after the notice's Return: the squad; `r` on the goalkeeper at the first place and the key its line waits for; down
    // to the tenth place, `r` and back by `R`; his panel, `F` there and Return on it; back to the list and on
    let mut after = VecDeque::from([Key::Space, Key::R, Key::Enter]);
    after.extend([Key::Down; 9]);
    after.extend([
        Key::R,
        Key::ShiftR,
        Key::Space,
        Key::F,
        Key::Enter,
        Key::Escape,
        Key::Escape,
        Key::Enter,
    ]);
    let (mut held, mut seen, mut noticed) = (false, 0, false);
    // after the notice: each key with the page it was pressed on
    let mut pressed: Vec<(Key, Vec<u8>)> = Vec::new();
    let end = Instant::now() + Duration::from_secs(90);
    while app.week_playing() || app.controller.screen != Screen::Main {
        app.update();
        app.controller.tick();
        assert!(Instant::now() < end, "the week does not end");
        if app.controller.screen == Screen::Asked {
            app.key(Key::Escape);
            continue;
        }
        let Some(shown) = app.controller.watched.as_ref() else {
            if !app.week_playing() && app.controller.screen != Screen::Main {
                app.key(Key::Enter);
            }
            continue;
        };
        if !held {
            if let Some(feed) = shown.feed() {
                let mut goal = false;
                feed.hold_when(Box::new(move |point| {
                    let first = !goal && point.poll.score[0] + point.poll.score[1] > 0;
                    goal |= first;
                    first
                }));
                held = true;
            }
        }
        if let Some((at, page, count)) = shown.waits() {
            if count == seen {
                continue;
            }
            seen = count;
            let key = match at {
                At::Play => Key::Escape,
                At::Notice => {
                    noticed = true;
                    Key::Enter
                }
                At::Screen | At::Interval if noticed => {
                    let next = after.pop_front().unwrap_or(Key::Enter);
                    pressed.push((next, page));
                    next
                }
                At::Result => Key::Escape,
                _ => script.pop_front().unwrap_or(Key::Enter),
            };
            app.key(key);
        } else if !matches!(shown.shown, onenil_desktop::watched::Shown::Play)
            || (!app.week_playing() && shown.ended())
        {
            app.key(Key::Enter);
        }
    }
    assert!(after.is_empty(), "keys never asked for: {after:?}");
    // the page after the key number `k` is the one the next key is pressed on
    let seen = |k: usize| &pressed[k].1;
    let index = |key: Key| {
        pressed
            .iter()
            .position(|(pressed, _)| *pressed == key)
            .unwrap()
    };
    // [confirmed: the listing `0AB9:ABD9`] a natural goalkeeper is refused
    let line: Vec<u8> = seen(index(Key::R) + 1)[3840..4000]
        .iter()
        .step_by(2)
        .copied()
        .collect();
    assert_eq!(
        String::from_utf8_lossy(&line).trim(),
        "Goalkeepers cannot be repositioned : hit any key"
    );
    // the tenth place's row: its position's symbol of the game's font, before `r`, before `R` and after it
    let symbol = |k: usize| seen(k)[2 * (80 * 10 + 73)];
    let back = index(Key::ShiftR);
    assert_ne!(symbol(back - 1), symbol(back), "`r` steps the position");
    assert_eq!(symbol(back - 1), symbol(back + 1), "`R` steps it back");
    // [confirmed: F693, the listing `0AB9:C6C9`] in a match `F` moves the panel's highlight to its item, on row 18,
    // and Return does nothing there
    let f = index(Key::F);
    let lit = |k: usize| {
        (0..80)
            .filter(|column| seen(k)[2 * (80 * 17 + column) + 1] == 0x70)
            .count()
    };
    assert_eq!(lit(f), 0, "row 18 before `F`");
    assert!(lit(f + 1) > 0, "row 18 after `F`");
    assert!(seen(f + 1) == seen(f + 2), "Return changes nothing");
    assert!(app.controller.message.starts_with("Week played"));
}
