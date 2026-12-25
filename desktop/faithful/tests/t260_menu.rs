//! [designed:T260] The main menu with each of its middle views, and Game configuration over it, against the original's
//! own routine (`tools/t260_menu_record.py`, `records/T260/menu-r0001.json`): the whole screen at every key. The later
//! state is the game after 30 weeks, played here; `sacked` and `offered` are a manager without a club. Skipped without the player's own files.
use onenil_campaign::{exe::Exe, world::World, Campaign};
use onenil_desktop::{
    application::Application,
    controller::{Controller, Key, Screen},
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};

/// The shipped world, and the game after 30 weeks with Watch match off: the original's week-30 image (`records/T193`).
fn worlds() -> Option<[(&'static str, World); 4]> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = std::sync::Arc::new(Exe::load(&path).ok()?);
    let mut bytes = world.save_bytes().to_vec();
    bytes[onenil_campaign::guest::Region::State.offset() + 0xF2] = 0;
    let mut machine = Machine::load(exe, world.league.clone(), bytes).ok()?;
    let mut later = None;
    for week in 1..=30 {
        let start = World::new(
            machine.world.to_save_bytes(),
            machine.world.league().clone(),
        )
        .ok()?;
        let (next, after, _) =
            onenil_desktop::week::play_world_week(&start, Exe::load(&path).ok(), Some(&machine))
                .ok()?;
        machine = after;
        if week == 30 {
            later = Some(next);
        }
    }
    let later = later?;
    let got: String = Sha256::digest(later.save_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(got.starts_with("a32cbb3786374296"), "week 30 is {got}");
    // the recorder's declared changes: a manager without a club, without and with a job offered
    let clubless = |offer: u8| {
        use onenil_campaign::guest::Region;
        let mut bytes = world.save_bytes().to_vec();
        bytes[Region::HumanClubs.offset()] = 0;
        bytes[Region::State.offset() + 0x19] = offer;
        World::new(bytes, world.league.clone()).ok()
    };
    let (sacked, offered) = (clubless(0)?, clubless(30)?);
    Some([
        ("shipped", world),
        ("later", later),
        ("sacked", sacked),
        ("offered", offered),
    ])
}

fn key(code: u64) -> Key {
    match code {
        1 => Key::Escape,
        2 => Key::Enter,
        5 => Key::Up,
        6 => Key::Down,
        13 => Key::Insert,
        9 => Key::Home,
        10 => Key::End,
        11 => Key::PageUp,
        12 => Key::PageDown,
        116 => Key::T,
        other => panic!("{other}"),
    }
}

#[test]
fn the_main_menu_is_the_originals_screen_at_every_key() {
    let Some(states) = worlds() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/menu-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        if name.ends_with("tactics") || name.ends_with("fixtures") {
            continue;
        }
        let state = visit["state"].as_str().unwrap();
        let world = &states.iter().find(|(n, _)| *n == state).unwrap().1;
        let mut c = Controller::default();
        c.editor.campaign = Campaign::from_world(world.clone()).unwrap();
        c.original = onenil_desktop::week::cached_original();
        // the harness has no game name to print
        c.game_name.clear();
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            // the key that passes over the second manager's row: the window's one key did the whole move
            if visit["passing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p.as_u64() == Some(i as u64))
            {
                continue;
            }
            let page = c.main_page().expect("a page");
            let cells: Vec<u8> = page.0.iter().flat_map(|&(c, at)| [c, at]).collect();
            let got: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != want.as_str().unwrap() {
                if let Some(dir) = std::env::var_os("ONENIL_T260_SHOW") {
                    let file = std::path::Path::new(&dir).join(format!("mine-{name}"));
                    std::fs::write(file, cells).unwrap();
                }
                wrong.push(format!("{name} at {i} before key {code}"));
                break;
            }
            c.key(key(code.as_u64().unwrap()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The team tactics over the menu and the Weekly fixtures with their watch tick, through the window's own keys.
#[test]
fn the_tactics_and_the_weekly_fixtures_are_the_originals_screens_at_every_key() {
    let Some(states) = worlds() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/menu-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let folder = Exe::find_cached().unwrap().parent().unwrap().to_owned();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        if !name.ends_with("tactics") && !name.ends_with("fixtures") {
            continue;
        }
        let state = visit["state"].as_str().unwrap();
        let world = &states.iter().find(|(n, _)| *n == state).unwrap().1;
        let dir = std::env::temp_dir().join(format!(
            "onenil-desktop-t260-menu-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SAVE1.1-0"), world.save_bytes()).unwrap();
        std::fs::copy(folder.join("ENGL-95.DAT"), dir.join("ENGL-95.DAT")).unwrap();
        let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            if visit["passing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p.as_u64() == Some(i as u64))
            {
                continue;
            }
            let c = &mut app.controller;
            c.game_name.clear();
            let page = match c.screen {
                Screen::Squad => c.squad_screen.as_ref().and_then(|s| s.page()),
                Screen::WeekFixtures => c.fixtures_page(),
                _ => c.main_page(),
            }
            .expect("a page");
            let cells: Vec<u8> = page.0.iter().flat_map(|&(c, at)| [c, at]).collect();
            let got: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != want.as_str().unwrap() {
                if let Some(to) = std::env::var_os("ONENIL_T260_SHOW") {
                    let file = std::path::Path::new(&to).join(format!("mine-{name}"));
                    std::fs::write(file, cells).unwrap();
                }
                wrong.push(format!("{name} at {i} before key {code} on {:?}", c.screen));
                break;
            }
            app.key(key(code.as_u64().unwrap()));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
