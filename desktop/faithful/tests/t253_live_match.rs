//! T253: the window plays the watched match as it is shown, the week waiting for it. With the player's originals and no
//! key to the match, weeks 1-4 of the shipped save give the images of the original's watched weeks, as played back from a
//! finished week before (T250); asking for the result early changes nothing; and nothing is saved until the week is in.
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    watched::Shown,
};
use onenil_season::watch::At;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::{Duration, Instant};

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn shipped(name: &str) -> Option<(Folder, Application)> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"))
        .join("One-Nil96");
    onenil_campaign::exe::Exe::find_cached()?;
    let folder = Folder(std::env::temp_dir().join(format!("t253-{name}-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    for file in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(root.join(file), folder.0.join(file)).ok()?;
    }
    let app = Application::new_with_league(
        folder.0.clone(),
        folder.0.join("SAVE1.1-0"),
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    assert!(app.controller.watch_match);
    Some((folder, app))
}

/// The window's turns until `done`.
fn run(app: &mut Application, what: &str, mut done: impl FnMut(&Application) -> bool) {
    let end = Instant::now() + Duration::from_secs(120);
    while !done(app) {
        app.update();
        if app.controller.week_page.is_some() {
            app.key(Key::Escape);
        }
        // [F624 §2.3] the team screen before the match: left by its first item
        if app.controller.screen == Screen::TeamScreen {
            app.key(Key::Enter);
        }
        // [F625, F648] the week's questions, answered No as an unasked week answers them
        if app.controller.screen == Screen::Asked {
            app.key(Key::N);
        }
        app.controller.tick();
        // [F636] a screen of the match waits: left by its first item, as the menu stands
        if app
            .controller
            .watched
            .as_ref()
            .is_some_and(|w| w.waits().is_some_and(|x| x.0 != At::Result))
        {
            app.key(Key::Enter);
        }
        assert!(
            Instant::now() < end,
            "{what}: {:?} {:?} {:?} playing {}",
            app.controller.screen,
            app.controller.asked.as_ref().map(|d| d.lines()),
            app.controller
                .watched
                .as_ref()
                .map(|w| (w.at, w.shown, w.ended())),
            app.week_playing()
        );
    }
}

fn shown(app: &Application) -> Option<Shown> {
    app.controller.watched.as_ref().map(|w| w.shown)
}

#[test]
fn four_weeks_played_live_keep_the_originals_images() {
    let Some((folder, mut app)) = shipped("weeks") else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let save = folder.0.join("SAVE1.1-0");
    app.controller.speed = 24;
    for week in 1..=4 {
        let before = std::fs::read(&save).unwrap();
        app.key(Key::Enter);
        run(&mut app, "kick-off", |app| {
            app.controller.screen == Screen::Watched
        });
        assert!(app.week_playing(), "week {week}: the match is live");
        let attendance = app.controller.watched.as_ref().unwrap().view(23).attendance;
        assert!(attendance > 0);
        if week == 2 {
            // [designed] the result asked for at the kick-off
            app.key(Key::End);
        } else {
            run(&mut app, "half time", |app| {
                matches!(shown(app), Some(Shown::Statistics(0)))
            });
            // the week waits at half time, and nothing is saved
            assert!(app.week_playing());
            assert_eq!(std::fs::read(&save).unwrap(), before);
            app.key(Key::Enter);
        }
        run(&mut app, "full time", |app| {
            shown(app) == Some(Shown::Result)
        });
        // [confirmed: F672 §4] at the result screen Return opens the team screen: any other key leaves it
        run(&mut app, "the result screen", |app| {
            app.controller
                .watched
                .as_ref()
                .is_some_and(|w| w.waits().is_some())
                || app
                    .controller
                    .watched
                    .as_ref()
                    .is_some_and(|w| !w.is_live())
        });
        app.key(Key::Escape);
        run(&mut app, "the statistics", |app| {
            shown(app) == Some(Shown::Statistics(1))
        });
        app.key(Key::Enter);
        run(&mut app, "the week", |app| !app.week_playing());
        while app.controller.screen != Screen::Main {
            app.key(Key::Enter);
        }
        assert!(app.controller.watched.is_none());
        assert!(
            app.controller.message.starts_with("Week played"),
            "{}",
            app.controller.message
        );
    }
    app.key(Key::F7);
    let image = Sha256::digest(std::fs::read(&save).unwrap());
    let head: String = image.iter().take(4).map(|b| format!("{b:02x}")).collect();
    assert_eq!(head, "7cc8b1ba");
}
