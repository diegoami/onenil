//! [designed:T260] The main menu with each of its middle views, and Game configuration over it, against the original's
//! own routine (`tools/t260_menu_record.py`, `records/T260/menu-r0001.json`): the whole screen at every key. The later
//! state is the game after 30 weeks, played here; skipped without the player's own files.
use onenil_campaign::{exe::Exe, world::World, Campaign};
use onenil_desktop::controller::{Controller, Key};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};

/// The shipped world, and the game after 30 weeks with Watch match off: the original's week-30 image (`records/T193`).
fn worlds() -> Option<[(&'static str, World); 2]> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = std::sync::Arc::new(Exe::load(&path).ok()?);
    let mut bytes = world.save_bytes().to_vec();
    bytes[onenil_campaign::guest::Region::State.offset() + 0xF2] = 0;
    let mut machine = Machine::load(exe, world.league.clone(), bytes).ok()?;
    let mut later = None;
    for week in 1..=30 {
        let start = World::new(machine.world.to_save_bytes(), machine.world.league().clone()).ok()?;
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
    Some([("shipped", world), ("later", later)])
}

fn key(code: u64) -> Key {
    match code {
        1 => Key::Escape,
        2 => Key::Enter,
        5 => Key::Up,
        6 => Key::Down,
        13 => Key::Insert,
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
