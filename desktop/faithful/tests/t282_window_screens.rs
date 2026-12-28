//! T282: the window screens of the Gate F audit (`docs/season/screen-audit.md`). Skipped without the player's files.
use onenil_campaign::exe::Exe;
use onenil_desktop::{application::Application, controller::Key, controller::Screen, new_game, original_screen};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A folder of its own with the league file and the shipped save under each of `saves`.
fn folder(saves: &[&str]) -> Option<PathBuf> {
    let path = Exe::find_cached()?;
    let originals = path.parent()?;
    let dir = std::env::temp_dir().join(format!(
        "onenil-t282-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(originals.join("ENGL-95.DAT"), dir.join("ENGL-95.DAT")).ok()?;
    for name in saves {
        std::fs::copy(originals.join("SAVE1.1-0"), dir.join(name)).ok()?;
    }
    Some(dir)
}

fn start(dir: &std::path::Path, save: &str) -> Application {
    let mut app = Application::new(dir.to_owned(), dir.join(save), false).unwrap();
    app.startup();
    app
}

/// Row `row` of the page the window has, as text.
fn row(page: &onenil_desktop::original_screen::Page, row: usize) -> String {
    (1..=80).map(|c| char::from(page.at(row, c).0)).collect()
}

/// [confirmed: F236 items 4-5] Escape at the opening question is No.
#[test]
fn escape_at_the_opening_question_is_no() {
    let Some(dir) = folder(&["SAVE1.1-0"]) else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut app = start(&dir, "SAVE1.1-0");
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::NewGame);
    std::fs::remove_dir_all(dir).unwrap();
}

/// [designed: O5] Two players are refused, and the window says so on row 25.
#[test]
fn the_refusal_of_two_players_is_drawn() {
    let Some(dir) = folder(&[]) else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut app = start(&dir, "SAVE1.1-0");
    app.key(Key::N);
    app.key(Key::Enter);
    app.key(Key::Enter);
    let players = |app: &Application| app.controller.new_game.as_ref().unwrap().page().unwrap();
    app.key(Key::Right);
    app.key(Key::Enter);
    assert!(
        row(&players(&app), 25).contains("choose ONE"),
        "{}",
        row(&players(&app), 25)
    );
    app.key(Key::Right);
    assert!(!row(&players(&app), 25).contains("choose ONE"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F238 items 3 and 5] The list's screens and its bar, as archaeology's T241 models them from `1B55:03A5`
/// (`tools/t282_list_record.py`, `records/T282/list-r0001.json`).
#[test]
fn the_saved_game_list_is_the_originals_at_every_key() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T282/list-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    for case in record["cases"].as_array().unwrap() {
        let names: Vec<String> = serde_json::from_value(case["games"].clone()).unwrap();
        let (mut top, mut bar) = (1, 1);
        let keys = case["keys"].as_array().unwrap();
        for (i, want) in case["screens"].as_array().unwrap().iter().enumerate() {
            let page = original_screen::saved_games(&exe, &names, (top, bar)).unwrap();
            let text: Vec<Vec<u8>> = (0..25)
                .map(|r| {
                    let mut line: Vec<u8> = page.0[r * 80..r * 80 + 80]
                        .iter()
                        .map(|&(c, _)| if c == 0 { b' ' } else { c })
                        .collect();
                    while matches!(line.last(), Some(b' ' | 0xFF)) {
                        line.pop();
                    }
                    line
                })
                .collect();
            let got: String = Sha256::digest(text.join(&b'\n'))[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let at = format!("{} at {i}", case["name"]);
            assert_eq!(got, want[0].as_str().unwrap(), "{at}");
            let row = want[1].as_u64().unwrap() as usize;
            for r in 15..=23 {
                for c in 27..=44 {
                    assert_eq!(page.at(r, c).1 == 0x70, r == row, "{at}: {r},{c}");
                }
            }
            if let Some(code) = keys.get(i) {
                let key = match code.as_u64().unwrap() {
                    1 => Key::Escape,
                    5 => Key::Up,
                    6 => Key::Down,
                    9 => Key::Home,
                    10 => Key::End,
                    11 => Key::PageUp,
                    12 => Key::PageDown,
                    other => panic!("code {other}"),
                };
                new_game::list_key(key, names.len(), &mut top, &mut bar);
            }
        }
    }
}

/// [confirmed: F236, F238] Y with several games in the folder lists them; Escape does nothing there; Down and Return
/// load the second; with one game Y loads it.
#[test]
fn yes_lists_several_saved_games_and_loads_one() {
    let Some(dir) = folder(&["SAVE1.1-0", "MANUAL.1-0"]) else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut app = start(&dir, "SAVE1.1-0");
    app.key(Key::Y);
    assert_eq!(app.controller.screen, Screen::SavedGames);
    assert_eq!(app.controller.load_entries, ["MANUAL", "SAVE1"]);
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::SavedGames);
    app.key(Key::Down);
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Main, "{}", app.controller.message);
    assert_eq!(app.save_path, dir.join("SAVE1.1-0"));
    std::fs::remove_dir_all(&dir).unwrap();

    let dir = folder(&["MANUAL.1-0"]).unwrap();
    let mut app = start(&dir, "SAVE1.1-0");
    app.key(Key::Y);
    assert_eq!(app.controller.screen, Screen::Main, "{}", app.controller.message);
    assert_eq!(app.save_path, dir.join("MANUAL.1-0"));
    std::fs::remove_dir_all(&dir).unwrap();

    let dir = folder(&[]).unwrap();
    let mut app = start(&dir, "SAVE1.1-0");
    app.key(Key::Y);
    assert_eq!(app.controller.screen, Screen::Startup);
    assert_eq!(app.controller.message, "Cannot find any saved games");
    std::fs::remove_dir_all(dir).unwrap();
}
