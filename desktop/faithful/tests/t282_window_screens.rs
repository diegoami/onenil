//! T282: the window screens of the Gate F audit (`docs/season/screen-audit.md`). Skipped without the player's files.
use onenil_campaign::exe::Exe;
use onenil_desktop::{application::Application, controller::Key, controller::Screen};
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
