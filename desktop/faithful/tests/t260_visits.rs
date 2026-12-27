//! T260 (Done when 1 and 2, the scout and the market): archaeology's recorded visits of `runs/T658` and `runs/T663` given
//! as the window's keys, then PLAY NEXT GAME, end in the originals' images. Skipped without the player's own files.
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn shipped(tag: &str) -> Option<(Application, PathBuf)> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    let dir =
        std::env::temp_dir().join(format!("onenil-desktop-t260-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).ok()?;
    }
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    // Watch match off, as the visits' start image
    app.controller.menu = 15;
    for key in [Key::Enter, Key::Enter, Key::Escape] {
        app.key(key);
    }
    Some((app, dir))
}

fn key(name: &str) -> Key {
    match name {
        "Return" => Key::Enter,
        "Escape" => Key::Escape,
        "space" => Key::Space,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" | "PgUp" => Key::PageUp,
        "PageDown" | "PgDn" => Key::PageDown,
        "Insert" => Key::Insert,
        "y" => Key::Char('y'),
        "n" => Key::Char('n'),
        other => panic!("{other}"),
    }
}

fn week(app: &mut Application) {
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
}

#[test]
fn the_recorded_visits_and_their_week_end_in_the_originals_images() {
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/visits-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let Some(want) = visit["week"].as_str() else {
            continue;
        };
        let Some((mut app, dir)) = shipped(name) else {
            eprintln!("skipped: no originals");
            return;
        };
        app.controller.menu = visit["menu"].as_u64().unwrap() as usize;
        for k in visit["keys"].as_array().unwrap() {
            app.key(key(k.as_str().unwrap()));
        }
        assert_eq!(app.controller.screen, Screen::Main, "{name}");
        week(&mut app);
        app.key(Key::F7);
        let got: String = Sha256::digest(std::fs::read(dir.join("SAVE1.1-0")).unwrap())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if got != want {
            wrong.push(format!(
                "{name}: {} {want:.8} {}",
                &got[..8],
                app.controller.message
            ));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `runs/T662/staff-r0001.json`: each staff visit's keys give its image, and the week after its image.
#[test]
fn the_recorded_staff_visits_and_their_week_end_in_the_originals_images() {
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/staff-visits-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let digest = |bytes: &[u8]| -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let Some((mut app, dir)) = shipped(&format!("staff-{name}")) else {
            eprintln!("skipped: no originals");
            return;
        };
        app.controller.menu = 5;
        app.key(Key::Enter);
        assert_eq!(app.controller.screen, Screen::Hiring, "{name}");
        for code in visit["keys"].as_array().unwrap() {
            app.key(match code.as_u64().unwrap() {
                1 => Key::Escape,
                2 => Key::Enter,
                6 => Key::Down,
                8 => Key::Right,
                121 => Key::Char('y'),
                other => panic!("{other}"),
            });
        }
        assert_eq!(app.controller.screen, Screen::Main, "{name}");
        let after = digest(app.controller.editor.campaign.world().unwrap().save_bytes());
        week(&mut app);
        app.key(Key::F7);
        let played = digest(&std::fs::read(dir.join("SAVE1.1-0")).unwrap());
        if after != visit["image"].as_str().unwrap() || played != visit["week"].as_str().unwrap() {
            wrong.push(format!(
                "{name}: {after:.8} {played:.8} {}",
                app.controller.message
            ));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
