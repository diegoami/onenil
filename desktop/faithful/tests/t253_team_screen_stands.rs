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

/// Watch off has boards and team screens of its own between the halves: each stands until the week answers its key, and
/// none comes back after a box or a page of the week's.
#[test]
fn with_watch_off_each_board_stands_and_none_comes_back() {
    let Some(path) = onenil_campaign::exe::Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let folder = path.parent().unwrap();
    let dir = std::env::temp_dir().join(format!("onenil-team-off-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    save[onenil_campaign::guest::Region::State.offset() + 0xF2] = 0;
    std::fs::write(dir.join("SAVE1.1-0"), save).unwrap();
    std::fs::copy(folder.join("ENGL-95.DAT"), dir.join("ENGL-95.DAT")).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    let end = Instant::now() + Duration::from_secs(60);
    let mut boards = 0;
    for _week in 0..3 {
        app.controller.screen = Screen::Main;
        app.controller.menu = 0;
        app.key(Key::Enter);
        // the screen the last key was given on, until a box or a page of the week's comes
        let mut answered = false;
        while app.week_playing() {
            assert!(Instant::now() < end, "{:?}", app.controller.screen);
            std::thread::sleep(Duration::from_millis(1));
            app.update();
            match app.controller.screen {
                Screen::TeamScreen | Screen::MatchBoard | Screen::MatchNotice => {
                    if app.controller.screen == Screen::MatchBoard {
                        boards += 1;
                    }
                    answered = false;
                    let page = app.controller.team.clone();
                    app.key(Key::Enter);
                    if app.controller.screen == Screen::Main {
                        assert_eq!(app.controller.standing_team(), page.as_ref());
                    }
                }
                Screen::Main => {
                    if answered {
                        assert!(app.controller.standing_team().is_none());
                    }
                }
                _ => {
                    answered = true;
                    app.key(if app.controller.screen == Screen::Asked {
                        Key::Escape
                    } else {
                        Key::Enter
                    });
                }
            }
        }
    }
    assert!(boards > 0, "a short match shows its boards");
    std::fs::remove_dir_all(dir).unwrap();
}
