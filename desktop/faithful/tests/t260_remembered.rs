//! [designed:T260] What the screens remember between two visits (archaeology F700), through the window's keys: each cell
//! starts at the program's value, is changed on one visit and stands on the next. Skipped without the player's own files.
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    player_panel::View,
};
use std::path::PathBuf;

fn open(tag: &str) -> Option<(Application, PathBuf)> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    let dir = std::env::temp_dir().join(format!(
        "onenil-desktop-t260-cells-{tag}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).ok()?;
    }
    let app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    Some((app, dir))
}

/// The row of the main menu chosen, then the keys.
fn visit(app: &mut Application, row: usize, keys: &[Key]) {
    app.controller.menu = row;
    app.key(Key::Enter);
    for &key in keys {
        app.key(key);
    }
}

macro_rules! start {
    ($tag:expr) => {
        match open($tag) {
            Some(opened) => opened,
            None => {
                eprintln!("skipped: no originals");
                return;
            }
        }
    };
}

#[test]
fn the_cells_start_at_the_programs_values() {
    let (app, dir) = start!("start");
    let cells = app.controller.remembered;
    assert_eq!((cells.club_view, cells.panel), (3, View::Skills));
    assert_eq!((cells.squad_bar, cells.tactics_row), (1, 1));
    assert_eq!((cells.staff_at.0, cells.configuration_menu), (1, 0));
    assert_eq!((cells.squad_items, cells.youth), ((1, 1), (1, 1)));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_middle_box_stands_from_the_main_menu_to_the_browsers() {
    let (mut app, dir) = start!("view");
    app.key(Key::Insert);
    assert_eq!(app.controller.remembered.club_view, 1);
    visit(&mut app, 14, &[]);
    assert_eq!(app.controller.teams_screen.as_ref().unwrap().view, 1);
    app.key(Key::Insert);
    app.key(Key::Escape);
    visit(&mut app, 10, &[]);
    assert_eq!(app.controller.teams_screen.as_ref().unwrap().view, 2);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_panels_page_and_the_squads_bar_stand() {
    let (mut app, dir) = start!("panel");
    // another club's squad: the bar down twice, the panel turned
    visit(
        &mut app,
        14,
        &[Key::Right, Key::Space, Key::Down, Key::Down, Key::Insert],
    );
    for key in [Key::Escape, Key::Escape] {
        app.key(key);
    }
    let cells = app.controller.remembered;
    assert_eq!((cells.squad_bar, cells.panel), (3, View::Details));
    visit(&mut app, 14, &[Key::Space]);
    let teams = app.controller.teams_screen.as_ref().unwrap();
    assert_eq!((teams.cursor, teams.panel), (3, View::Details));
    for key in [Key::Escape, Key::Escape] {
        app.key(key);
    }
    // the market and the Players screen read the same page
    visit(&mut app, 3, &[]);
    assert_eq!(
        app.controller.market_screen.as_ref().unwrap().view,
        View::Details
    );
    app.key(Key::Insert);
    app.key(Key::Escape);
    visit(&mut app, 1, &[]);
    assert_eq!(
        app.controller.squad_screen.as_ref().unwrap().view,
        View::Skills
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_staff_lists_role_and_bar_stand() {
    let (mut app, dir) = start!("staff");
    visit(
        &mut app,
        5,
        &[Key::Right, Key::Down, Key::Down, Key::Escape],
    );
    let left = app.controller.remembered.staff_at;
    assert_eq!(left.0, 2);
    visit(&mut app, 5, &[]);
    let staff = app.controller.staff_screen.as_ref().unwrap();
    assert_eq!((staff.role, staff.place), left);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_tactics_the_configuration_and_the_youth_rows_stand() {
    let (mut app, dir) = start!("rows");
    app.key(Key::T);
    for key in [Key::Down, Key::Down, Key::Escape] {
        app.key(key);
    }
    // opening the tactics sets the middle box to the team
    assert_eq!(app.controller.remembered.club_view, 3);
    app.key(Key::T);
    assert_eq!(app.controller.squad_screen.as_ref().unwrap().cursor, 3);
    app.key(Key::Escape);
    visit(&mut app, 15, &[Key::Down, Key::Escape]);
    visit(&mut app, 15, &[]);
    assert_eq!(app.controller.screen, Screen::Configuration);
    assert_eq!(app.controller.remembered.configuration_menu, 1);
    app.key(Key::Escape);
    visit(
        &mut app,
        1,
        &[Key::Char('h'), Key::Down, Key::Down, Key::Escape],
    );
    app.key(Key::Escape);
    visit(&mut app, 1, &[Key::Char('h')]);
    assert_eq!(app.controller.squad_screen.as_ref().unwrap().youth_line, 3);
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F700, the run on `DS:037E`] the squad's bar is one cell: the own list on 5, another club's squad three
/// rows on to 8, and the own list opens on 8.
#[test]
fn one_bar_serves_every_clubs_squad() {
    let (mut app, dir) = start!("onebar");
    visit(
        &mut app,
        1,
        &[Key::Down, Key::Down, Key::Down, Key::Down, Key::Escape],
    );
    assert_eq!(app.controller.remembered.squad_bar, 5);
    visit(
        &mut app,
        14,
        &[Key::Right, Key::Space, Key::Down, Key::Down, Key::Down],
    );
    assert_eq!(app.controller.teams_screen.as_ref().unwrap().cursor, 8);
    for key in [Key::Escape, Key::Escape] {
        app.key(key);
    }
    visit(&mut app, 1, &[]);
    assert_eq!(app.controller.squad_screen.as_ref().unwrap().cursor, 8);
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: the runs] the staff's bar stands through a change of role and a second visit; `Space` sets the main menu's
/// row to Players; a week leaves the row where it stood.
#[test]
fn the_staffs_bar_survives_the_role_and_the_menus_row_a_week() {
    let (mut app, dir) = start!("staffbar");
    visit(
        &mut app,
        5,
        &[Key::Down, Key::Down, Key::Down, Key::Right, Key::Escape],
    );
    visit(&mut app, 5, &[]);
    let staff = app.controller.staff_screen.as_ref().unwrap();
    assert_eq!((staff.role, staff.place.row), (2, 4));
    app.key(Key::Escape);
    app.key(Key::Space);
    assert_eq!(app.controller.menu, 1);
    app.key(Key::Escape);
    // Watch match off, then a week
    visit(&mut app, 15, &[Key::Enter, Key::Escape]);
    app.controller.menu = 0;
    app.key(Key::Enter);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while app.week_playing() {
        assert!(std::time::Instant::now() < end);
        std::thread::sleep(std::time::Duration::from_millis(1));
        app.update();
        match app.controller.screen {
            Screen::TeamScreen => app.key(Key::Enter),
            Screen::Asked
            | Screen::CupDraw
            | Screen::WeekNews
            | Screen::FriendlyNotice
            | Screen::Honours
            | Screen::Promoted
            | Screen::Relegated => app.key(Key::Escape),
            _ => {}
        }
    }
    app.update();
    assert_eq!(app.controller.menu, 0, "the row the week was begun from");
    let cells = app.controller.remembered;
    assert_eq!((cells.staff_at.0, cells.staff_at.1.row), (2, 4));
    assert_eq!(cells.configuration_menu, 0);
    std::fs::remove_dir_all(dir).unwrap();
}

/// The cells away from their starts.
fn moved(app: &mut Application) {
    app.key(Key::Insert);
    visit(app, 1, &[Key::Down, Key::Down, Key::Insert, Key::Escape]);
    visit(app, 5, &[Key::Right, Key::Down, Key::Escape]);
    assert_ne!(app.controller.remembered, Default::default());
}

#[test]
fn a_loaded_game_begins_every_cell_again() {
    let (mut app, dir) = start!("load");
    moved(&mut app);
    app.key(Key::F9);
    assert_eq!(
        app.controller.screen,
        Screen::Main,
        "{}",
        app.controller.message
    );
    assert_eq!(app.controller.remembered, Default::default());
    assert_eq!(app.controller.menu, 0);
    // and the screen opened next starts there, not from the machine of before the load
    visit(&mut app, 1, &[]);
    let squad = app.controller.squad_screen.as_ref().unwrap();
    assert_eq!((squad.cursor, squad.view), (1, View::Skills));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_game_begins_every_cell_again() {
    let (mut app, dir) = start!("new");
    moved(&mut app);
    let exe = Exe::find_cached().unwrap();
    app.start_new_game(&exe, exe.parent().unwrap(), ((12, 29), (10, 0)));
    assert!(
        app.controller.new_game.is_some(),
        "{}",
        app.controller.message
    );
    assert_eq!(app.controller.remembered, Default::default());
    std::fs::remove_dir_all(dir).unwrap();
}
