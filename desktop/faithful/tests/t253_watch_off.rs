//! [confirmed: `season/tests/t252_keys.rs`; archaeology `runs/T660` `team_selections`] With Watch match off too the
//! screen before the match is the way out of a refused eleven: its squad list takes the exchange and the week is played.
//! The window repairs nothing by itself; the headless week's repair (O8) makes the same exchange, so the images agree.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use onenil_season::{guest_rng, machine::Machine, week::menu, Inputs};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_refused_eleven_is_put_right_by_hand_with_watch_match_off() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"));
    let game = root.join("One-Nil96");
    if Exe::find_cached().is_none() || !game.join("SAVE1.1-0").is_file() {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    }
    // week 41 from forty weeks unwatched; its eleven has a suspended player in the tenth place
    let mut machine = Machine::load(
        Arc::new(Exe::load(game.join("1-0.EXE")).unwrap()),
        League::load(game.join("ENGL-95.DAT")).unwrap(),
        std::fs::read(game.join("SAVE1.1-0")).unwrap(),
    )
    .unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for _ in 0..40 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    let folder = Folder(std::env::temp_dir().join(format!("t253off-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("SAVE1.1-0");
    std::fs::write(&save, machine.world.to_save_bytes()).unwrap();
    std::fs::copy(game.join("ENGL-95.DAT"), folder.0.join("ENGL-95.DAT")).unwrap();
    let mut app = Application::new_with_league(
        folder.0.clone(),
        save.clone(),
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    // PLAY GAME, refused; Players; down to the tenth row's place; pick it; down to the next; place it; back; PLAY GAME
    let mut keys = VecDeque::from([Key::Enter, Key::Space]);
    keys.extend([Key::Down; 10]);
    keys.extend([Key::Enter, Key::Down, Key::Enter, Key::Escape]);
    let mut refusals = 0;
    app.key(Key::Enter);
    let end = Instant::now() + Duration::from_secs(120);
    while app.week_playing() || app.controller.screen != Screen::Main {
        app.update();
        app.controller.tick();
        assert!(
            Instant::now() < end,
            "the week does not end: {:?} left {}",
            app.controller.screen,
            keys.len()
        );
        match app.controller.screen {
            Screen::TeamScreen => {
                let refused = app.controller.team.as_ref().is_some_and(|page| {
                    let text: Vec<u8> = page.iter().step_by(2).copied().collect();
                    text.windows(10).any(|w| w == b"ineligible")
                });
                if refused {
                    refusals += 1;
                    app.key(Key::Enter);
                } else {
                    app.key(keys.pop_front().unwrap_or(Key::Enter));
                }
            }
            // The headless week lets a timed injury offer pass without taking a replacement.
            Screen::Asked | Screen::FriendlyNotice | Screen::MatchNotice => app.key(Key::Escape),
            Screen::Main => {}
            _ => app.key(Key::Enter),
        }
    }
    assert_eq!(refusals, 1, "Return on the refused eleven shows the line");
    assert!(keys.is_empty(), "keys never asked for: {keys:?}");
    assert!(
        app.controller.message.starts_with("Week played"),
        "{}",
        app.controller.message
    );
    // the headless week's own repair makes the same exchange
    machine.advance(&mut rng, &Inputs::default()).unwrap();
    menu::return_to_menu(&mut machine.world);
    app.key(Key::F7);
    assert!(
        std::fs::read(&save).unwrap() == machine.world.to_save_bytes(),
        "the week played by hand is not the headless week"
    );
}
