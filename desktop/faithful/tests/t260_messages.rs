//! [designed:T260] The words of two refusals name a player by his surname alone (`1B55:44DC`, at most ten letters), and
//! the line after a week says nothing of answers the player gave himself. Skipped without the player's own files.
use onenil_campaign::{exe::Exe, guest::Region};
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use std::path::PathBuf;

fn folder(tag: &str) -> Option<PathBuf> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    let dir = std::env::temp_dir().join(format!(
        "onenil-desktop-t260-words-{tag}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).ok()?;
    }
    Some(dir)
}

fn open(dir: &std::path::Path) -> Application {
    let mut app = Application::new(dir.to_owned(), dir.join("SAVE1.1-0"), true).unwrap();
    // Watch match off
    app.controller.menu = 15;
    for key in [Key::Enter, Key::Enter, Key::Escape] {
        app.key(key);
    }
    app
}

fn said(app: &Application) -> (usize, String, String) {
    let s = app.controller.squad_screen.as_ref().unwrap();
    let id = s.player_at(1);
    let world = app.controller.editor.campaign.world().unwrap();
    let surname: String = world.league.surname(id as u16).chars().take(10).collect();
    (id, surname, s.message.clone())
}

#[test]
fn a_youth_under_18_is_named_by_his_surname_alone() {
    let Some(dir) = folder("young") else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut app = open(&dir);
    app.controller.menu = 1;
    app.key(Key::Enter);
    // a youth hired into the own list, then a new contract asked for him
    for key in [
        Key::Char('h'),
        Key::Down,
        Key::Enter,
        Key::Enter,
        Key::Char('n'),
    ] {
        app.key(key);
    }
    let (_, surname, message) = said(&app);
    assert_eq!(message, format!("{surname} is not 18 yet : hit any key"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_player_above_his_club_is_named_by_his_surname_alone() {
    let Some(dir) = folder("leave") else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut app = open(&dir);
    app.controller.menu = 1;
    app.key(Key::Enter);
    let id = app.controller.squad_screen.as_ref().unwrap().player_at(1);
    let mut save = app
        .controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec();
    // [declared] his level far above what the club's gate lets sign again (`BAF6`, `7B19`)
    save[Region::Players8.offset() + 8 * id + 4] = 250;
    std::fs::write(dir.join("SAVE1.1-0"), save).unwrap();
    let mut app = open(&dir);
    app.controller.menu = 1;
    app.key(Key::Enter);
    app.key(Key::Char('n'));
    for _ in 0..8 {
        app.key(Key::Enter);
        if said(&app).2.starts_with("REJECTED") {
            break;
        }
    }
    let (_, surname, message) = said(&app);
    assert_eq!(
        message,
        format!("REJECTED: {surname} wants to leave : hit any key")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_line_after_a_week_says_nothing_of_answers() {
    let Some(dir) = folder("week") else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut app = open(&dir);
    app.controller.menu = 0;
    app.key(Key::Enter);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while app.week_playing() {
        assert!(
            std::time::Instant::now() < end,
            "{:?}",
            app.controller.screen
        );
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
    assert!(
        app.controller
            .message
            .starts_with("Week played, now week 1.")
            && !app.controller.message.contains("answered"),
        "{}",
        app.controller.message
    );
    std::fs::remove_dir_all(dir).unwrap();
}
