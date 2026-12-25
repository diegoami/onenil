//! [designed:T201] After a week the window shows the week handler's screens, each until a key: a league week's results
//! and table, a cup week's ties and then the page of the round it drew.
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    cups::Drawn,
    watched::Shown,
};
use onenil_season::{ask::Question, watch::At};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_weeks_screens_follow_the_week() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"));
    let game = root.join("One-Nil96");
    if Exe::find_cached().is_none() || !game.join("SAVE1.1-0").is_file() {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    }
    let folder = Folder(std::env::temp_dir().join(format!("t201lw-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("SAVE1.1-0");
    std::fs::copy(game.join("SAVE1.1-0"), &save).unwrap();
    std::fs::copy(game.join("ENGL-95.DAT"), folder.0.join("ENGL-95.DAT")).unwrap();
    let mut app = Application::new_with_league(
        folder.0.clone(),
        save,
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    app.controller.speed = 24;
    // [designed] the elevens of these weeks are put right without the screen before the match
    app.controller.skip_team_screen = true;
    // weeks 1 to 4 are friendlies', 5 to 7 league weeks, week 8 the League Cup's
    for week in 1..=8 {
        app.key(Key::Enter);
        let end = Instant::now() + Duration::from_secs(120);
        let mut shown = Vec::new();
        while app.week_playing() || app.controller.screen != Screen::Main {
            app.update();
            app.controller.tick();
            assert!(
                Instant::now() < end,
                "week {week} does not end: {:?} {:?}",
                app.controller.screen,
                app.controller.asked.as_ref().map(|d| d.lines())
            );
            match app.controller.screen {
                Screen::Asked => {
                    // the contract screen is confirmed field by field, the other boxes closed or answered no
                    let question = &app.controller.asked.as_ref().unwrap().asked.question;
                    let key = match question {
                        Question::Contract { .. } => Key::Enter,
                        Question::Offer { .. }
                        | Question::TenWeeks { .. }
                        | Question::Job { .. }
                        | Question::KeepYouth { .. }
                        | Question::SaveSeason => Key::N,
                        _ => Key::Escape,
                    };
                    app.key(key);
                }
                Screen::CupDraw => {
                    let drawn = app.controller.draws[0];
                    shown.push(drawn);
                    // [confirmed: F644 §4] the first round's screen ends at any key, `INS` too; the others `INS` draws
                    // again
                    app.key(Key::Insert);
                    if !matches!(drawn, Drawn::Round { .. }) {
                        assert_eq!(app.controller.draws.first(), Some(&drawn));
                        app.key(Key::Space);
                    }
                }
                Screen::Watched => {
                    // [confirmed: F636, F672 §4] a screen of the match is left by its first item, the result screen by
                    // any other key than Return; in play, `End` asks for the result
                    let shown = app.controller.watched.as_ref().unwrap();
                    let key = match shown.waits().map(|w| w.0) {
                        Some(At::Result) => Key::Escape,
                        Some(_) => Key::Enter,
                        None if shown.shown == Shown::Play => Key::End,
                        None => Key::Escape,
                    };
                    app.key(key);
                }
                _ if !app.week_playing() => app.key(Key::Enter),
                _ => {}
            }
        }
        if week < 5 {
            assert!(shown.is_empty(), "week {week}: {shown:?}");
        } else if week < 8 {
            assert!(
                matches!(
                    shown[..],
                    [
                        Drawn::Results { week: of, league: a },
                        Drawn::Table { league: b }
                    ] if of == week && a == b
                ),
                "week {week}: {shown:?}"
            );
        } else {
            // [confirmed: F475 item 4, F186 item 1] the League Cup's first round, then the page of the round just drawn
            assert_eq!(
                shown,
                [Drawn::Round { kind: 3, week: 8 }, Drawn::Drawn { page: 2 }]
            );
        }
    }
}
