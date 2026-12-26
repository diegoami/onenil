//! [designed] A key on the team screen before a match goes to the week, and the window's state is the menu until the
//! week answers. The team screen's page stands over it, where the menu showed for a frame or longer (Gate F review).
//! What the state and the observer say is unchanged.
use onenil_desktop::{application::Application, controller::Key, controller::Screen};
use std::time::{Duration, Instant};

#[test]
fn the_team_screen_stands_until_the_week_answers() {
    let Some(path) = onenil_campaign::exe::Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let folder = path.parent().unwrap();
    let dir = std::env::temp_dir().join(format!("onenil-team-stands-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).unwrap();
    }
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    app.key(Key::Enter);
    let end = Instant::now() + Duration::from_secs(60);
    while app.controller.screen != Screen::TeamScreen {
        assert!(Instant::now() < end, "no team screen");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
    let before = app.controller.team.clone();
    assert!(app.controller.standing_team().is_none());
    app.key(Key::Down);
    // the week has not answered: the state is the menu, and the team screen is what is drawn
    assert_eq!(app.controller.screen, Screen::Main);
    assert_eq!(app.snapshot()["screen"], "Main");
    assert!(app.snapshot()["team"].is_null());
    assert_eq!(app.controller.standing_team(), before.as_ref());
    while app.controller.screen != Screen::TeamScreen {
        assert!(Instant::now() < end, "the week does not answer");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
    assert!(app.controller.standing_team().is_none());
    assert_ne!(app.controller.team, before);
    std::fs::remove_dir_all(dir).unwrap();
}
