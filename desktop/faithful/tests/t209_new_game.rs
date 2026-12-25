//! T209: the new game's prompts in the window (F233-F238, F319, F646). The key rules run without the originals; the walk
//! from the opening question to the new game's main screen needs the player's own files (skipped without them, rule 14),
//! and its digest is the one of the original's run of the same keys (archaeology `runs/T673`, compared blind).
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    new_game::{country_key, list_key, season_text, Browser, Editor, Stage, ONE_PLAYER_ONLY},
};
use sha2::{Digest, Sha256};

fn typed(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        assert!(!editor.key(Key::Char(c)));
    }
}

/// F233 items 2-9.
#[test]
fn the_name_editor_replaces_on_the_first_key_and_capitalises_after_a_blank() {
    let mut e = Editor::new("Save1", 80);
    typed(&mut e, "my game");
    assert!(e.key(Key::Enter));
    assert_eq!(e.text(), "My Game");
    let mut e = Editor::new("Save1", 80);
    typed(&mut e, "ab");
    assert!(e.key(Key::Escape), "the opening name comes back");
    assert_eq!(e.text(), "Save1");
    // Left keeps the name and moves; Insert off writes over
    let mut e = Editor::new("Save1", 80);
    for key in [Key::End, Key::Backspace, Key::Home, Key::Insert, Key::Right] {
        e.key(key);
    }
    typed(&mut e, "i");
    e.key(Key::Enter);
    assert_eq!(e.text(), "Sive");
    // past a full field only the last character changes
    let mut e = Editor::new("", 4);
    typed(&mut e, "abcdef");
    assert_eq!(e.text(), "Abcf");
}

#[test]
fn the_lists_keys_are_the_originals() {
    // F234 item 6 and 7
    assert_eq!(season_text(1994), "1993/94");
    assert_eq!(season_text(2000), "1999/00");
    let (mut top, mut bar) = (1, 1);
    for _ in 0..12 {
        list_key(Key::Down, 11, &mut top, &mut bar);
    }
    assert_eq!((top, bar), (3, 9), "it stops at the last file");
    list_key(Key::Home, 11, &mut top, &mut bar);
    list_key(Key::PageDown, 11, &mut top, &mut bar);
    assert_eq!((top, bar), (3, 1));
    // F646: page 17 row 1, the pages wrap, the rows wrap within a page
    let mut b = Browser::default();
    assert_eq!((b.page, b.row, b.view), (17, 1, 3));
    for _ in 0..4 {
        b.key(Key::Right);
    }
    assert_eq!(b.page, 1);
    b.key(Key::Left);
    assert_eq!(b.page, 65);
    b.key(Key::Up);
    assert_eq!(b.place(), 80);
    b.key(Key::Insert);
    assert_eq!(b.view, 1);
    // F237: no key wraps
    let (mut start, mut row) = (1, 9);
    country_key(Key::End, &mut start, &mut row);
    country_key(Key::Down, &mut start, &mut row);
    assert_eq!((start, row), (113, 16));
    country_key(Key::Home, &mut start, &mut row);
    country_key(Key::Up, &mut start, &mut row);
    assert_eq!((start, row), (1, 1));
}

#[test]
fn the_prompts_lead_from_the_opening_question_to_a_new_games_main_screen() {
    let Some(exe) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = exe.parent().unwrap().to_owned();
    if !folder.join("ENGL-95.DAT").exists() {
        eprintln!("skipped: no league files");
        return;
    }
    let dir = std::env::temp_dir().join(format!("onenil-desktop-t209-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), false).unwrap();
    app.startup();
    // the answer N (F236); the clocks of the original's run (F399)
    app.key(Key::N);
    assert_eq!(
        app.controller.screen,
        Screen::NewGame,
        "{}",
        app.controller.message
    );
    app.start_new_game(&exe, &folder, ((12, 29), (10, 0)));
    let stage = |app: &Application| app.controller.new_game.as_ref().unwrap().stage.clone();
    let drawn = |app: &Application| {
        app.controller
            .new_game
            .as_ref()
            .unwrap()
            .page()
            .expect("a screen")
    };
    assert!(matches!(stage(&app), Stage::GameName(_)));
    drawn(&app);
    app.key(Key::Enter);
    assert!(matches!(stage(&app), Stage::Seasons { .. }));
    drawn(&app);
    app.key(Key::Down);
    app.key(Key::Enter);
    assert!(matches!(stage(&app), Stage::Players { two: false }));
    app.key(Key::Right);
    app.key(Key::Enter);
    assert!(
        matches!(stage(&app), Stage::Players { two: true }),
        "TWO is refused"
    );
    assert_eq!(app.controller.message, ONE_PLAYER_ONLY);
    drawn(&app);
    app.key(Key::Left);
    app.key(Key::Enter);
    assert!(
        matches!(stage(&app), Stage::Club(_)),
        "{}",
        app.controller.message
    );
    // [designed:T260] Space looks at the squad of the club under the bar; Return and Escape go back (F683)
    for back in [Key::Enter, Key::Escape] {
        app.key(Key::Space);
        assert!(matches!(stage(&app), Stage::Squad(_)));
        assert!(app.controller.new_game.as_ref().unwrap().page().is_some());
        app.key(Key::Down);
        app.key(back);
        assert!(matches!(stage(&app), Stage::Club(_)));
    }
    // [designed:T260] the squad's bar is the program's cell: two visits, one step each
    assert_eq!(app.controller.remembered.squad_bar, 3);
    drawn(&app);
    for _ in 0..4 {
        app.key(Key::Right);
    }
    app.key(Key::Insert);
    drawn(&app);
    app.key(Key::Enter);
    assert!(matches!(stage(&app), Stage::ManagerName { .. }));
    drawn(&app);
    app.key(Key::Enter);
    assert!(matches!(stage(&app), Stage::Nationality { .. }));
    drawn(&app);
    app.key(Key::Enter);
    assert_eq!(
        app.controller.screen,
        Screen::Main,
        "{}",
        app.controller.message
    );
    assert!(app.controller.new_game.is_none());
    let world = app
        .controller
        .editor
        .campaign
        .world()
        .expect("the new game");
    let digest: String = Sha256::digest(world.save_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(digest, "7d84653731a3fefe", "the original's week-0 image");
    assert!(app.save_path.ends_with("Save1.1-0") || app.save_path.ends_with("SAVE1.1-0"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn escape_at_the_number_of_players_ends_the_game() {
    let Some(exe) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = exe.parent().unwrap().to_owned();
    let dir = std::env::temp_dir().join(format!("onenil-desktop-t209-e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), false).unwrap();
    app.startup();
    app.start_new_game(&exe, &folder, ((12, 29), (10, 0)));
    for key in [Key::Enter, Key::Enter, Key::Escape] {
        app.key(key);
    }
    assert!(app.controller.close_requested, "{}", app.controller.message);
    std::fs::remove_dir_all(&dir).unwrap();
}
