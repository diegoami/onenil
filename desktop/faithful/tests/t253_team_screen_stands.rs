//! [designed] A key on the team screen before a match goes to the week, and the window's state is the menu until the
//! week answers. The team screen's page stands over it, where the menu showed for a frame or longer (Gate F review).
//! What the state and the observer say is unchanged.
use onenil_desktop::{
    application::Application, controller::Key, controller::Screen, watched::Shown,
};
use onenil_season::watch::At;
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

/// The page stands for the one wait alone: once the week has answered with the match or a box, the menu between is the
/// menu, not the team screen of before the match.
#[test]
fn the_team_screen_does_not_come_back_after_the_week_has_answered() {
    let Some(path) = onenil_campaign::exe::Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let folder = path.parent().unwrap();
    let dir = std::env::temp_dir().join(format!("onenil-team-stale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).unwrap();
    }
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    app.controller.speed = 24;
    app.key(Key::Enter);
    let end = Instant::now() + Duration::from_secs(120);
    let (mut sent, mut answered, mut skipped) = (false, false, false);
    while app.week_playing() {
        assert!(
            Instant::now() < end,
            "the week does not end: {:?} {:?}",
            app.controller.screen,
            app.controller
                .watched
                .as_ref()
                .map(|w| (w.shown, w.at, w.waits().map(|x| x.0)))
        );
        std::thread::sleep(Duration::from_millis(1));
        app.update();
        match app.controller.screen {
            Screen::TeamScreen => {
                sent = true;
                app.key(Key::Enter);
            }
            Screen::Watched => {
                answered = true;
                // a key only where the match or the window waits for one; `End` asks for the result
                let shown = app.controller.watched.as_ref().unwrap();
                let (what, at) = (shown.shown, shown.waits().map(|w| w.0));
                match (what, at) {
                    (_, Some(At::Result)) => app.key(Key::Escape),
                    (_, Some(_)) => app.key(Key::Enter),
                    (Shown::Play, None) if !skipped => {
                        skipped = true;
                        app.key(Key::End);
                    }
                    (Shown::Statistics(_) | Shown::Result, None) => app.key(Key::Enter),
                    _ => {}
                }
            }
            Screen::Asked => app.key(Key::Escape),
            Screen::Main if answered => assert!(app.controller.standing_team().is_none()),
            Screen::Main => {}
            _ => app.key(Key::Enter),
        }
    }
    assert!(sent && answered);
    std::fs::remove_dir_all(dir).unwrap();
}
