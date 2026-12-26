//! [designed: #548] How far the week's match runs ahead of the picture of it: what a key read by the match (`R`, `H`,
//! the orders) acts on is that much later than what was on the screen when it was pressed. It is one tick's turns and one
//! pass, the pass whose score is read at its end.
use onenil_desktop::{application::Application, controller::Key, watched::Shown};
use std::time::{Duration, Instant};

/// A pass of the match loop: the turns of the twenty-two.
const PASS: usize = 22;

#[test]
fn the_match_runs_a_tick_and_a_pass_ahead_of_the_picture() {
    let Some(path) = onenil_campaign::exe::Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let folder = path.parent().unwrap();
    for speed in [1u8, 23, 24] {
        let dir = std::env::temp_dir().join(format!("onenil-lead-{speed}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
            std::fs::copy(folder.join(name), dir.join(name)).unwrap();
        }
        let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
        app.controller.skip_team_screen = true;
        app.controller.speed = speed;
        app.key(Key::Enter);
        let end = Instant::now() + Duration::from_secs(60);
        let (mut samples, mut most) = (0, 0);
        while samples < 120 {
            assert!(Instant::now() < end, "speed {speed}: no match to measure");
            std::thread::sleep(Duration::from_millis(17));
            app.update();
            let Some(shown) = app.controller.watched.as_ref() else {
                continue;
            };
            assert_eq!(shown.shown, Shown::Play);
            let lead = shown.with(|m| m.steps.len()) - 1 - shown.at;
            most = most.max(lead);
            samples += 1;
        }
        // the engine waits at a poll of its own, a step or two past what it was let run to
        let bound = usize::from(speed) + PASS + 2;
        assert!(
            most <= bound,
            "speed {speed}: {most} turns ahead, not {bound}"
        );
        assert!(app.controller.watched.as_ref().unwrap().at > 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
