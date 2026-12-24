//! [designed: T253] A week that stops while its match is being played ends in its message on the menu, with the save
//! as it was before it, and the game goes on. The stop is made by a fault at a poll in play.
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_week_that_stops_in_its_match_leaves_the_save_and_says_so() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"));
    let game = root.join("One-Nil96");
    if Exe::find_cached().is_none() || !game.join("SAVE1.1-0").is_file() {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    }
    let folder = Folder(std::env::temp_dir().join(format!("t253stop-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("SAVE1.1-0");
    std::fs::copy(game.join("SAVE1.1-0"), &save).unwrap();
    std::fs::copy(game.join("ENGL-95.DAT"), folder.0.join("ENGL-95.DAT")).unwrap();
    let before = std::fs::read(&save).unwrap();
    let mut app = Application::new_with_league(
        folder.0.clone(),
        save.clone(),
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    app.controller.speed = 24;
    app.key(Key::Enter);
    let mut faulted = false;
    let end = Instant::now() + Duration::from_secs(90);
    while app.week_playing() || !faulted {
        app.update();
        if app.controller.screen == Screen::TeamScreen {
            app.key(Key::Enter);
        }
        app.controller.tick();
        if let Some(feed) = app.controller.watched.as_ref().and_then(|w| w.feed()) {
            if !faulted {
                faulted = true;
                feed.hold_when(Box::new(|point| {
                    assert!(point.n < 2000, "a fault made by the test");
                    false
                }));
            }
        }
        assert!(Instant::now() < end, "the week does not stop");
    }
    app.update();
    assert_eq!(app.controller.screen, Screen::Main);
    assert!(app.controller.watched.is_none());
    assert_eq!(
        app.controller.message,
        "The week failed inside the game's code; nothing changed."
    );
    assert_eq!(std::fs::read(&save).unwrap(), before);
    // the game goes on: the same week can be played again
    app.key(Key::Enter);
    assert!(app.week_playing());
}
