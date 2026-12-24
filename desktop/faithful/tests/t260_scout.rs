//! [designed:T260] The scout's screens against the original's own routine (`tools/t260_scout_record.py`,
//! `records/T260/scout-r0001.json`): the whole screen at every key, on declared changes of the shipped save.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{
    controller::Key,
    market_screen::MarketScreen,
    original_screen::{character, Page},
    player_panel::View,
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn shipped() -> Option<(Arc<Exe>, Machine)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let machine = Machine::load(
        exe.clone(),
        world.league.clone(),
        world.save_bytes().to_vec(),
    )
    .ok()?;
    Some((exe, machine))
}

fn key(code: u64) -> Key {
    match code {
        1 => Key::Escape,
        2 => Key::Enter,
        5 => Key::Up,
        6 => Key::Down,
        7 => Key::Left,
        8 => Key::Right,
        9 => Key::Home,
        10 => Key::End,
        11 => Key::PageUp,
        12 => Key::PageDown,
        13 => Key::Insert,
        32 => Key::Space,
        other => panic!("{other}"),
    }
}

fn hex(page: &Page) -> String {
    let cells: Vec<u8> = page.0.iter().flat_map(|&(code, at)| [code, at]).collect();
    Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn the_scout_is_the_originals_screen_at_every_key() {
    let Some((exe, machine)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/scout-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let mut machine = machine.clone();
        for patch in visit["patch"].as_array().unwrap() {
            let region = match patch[0].as_str().unwrap() {
                "state" => Region::State,
                "players15" => Region::Players15,
                other => panic!("{other}"),
            };
            machine.world.set_u8(
                region,
                patch[1].as_u64().unwrap() as usize,
                patch[2].as_u64().unwrap() as u8,
            );
        }
        let mut screen = MarketScreen::scout(machine, exe.clone(), View::Details).unwrap();
        let keys = visit["keys"].as_array().unwrap();
        for (i, (code, want)) in keys
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            let page = screen.page().expect("a page");
            if hex(&page) != want.as_str().unwrap() {
                if wrong.is_empty() && std::env::var_os("ONENIL_T260_SHOW").is_some() {
                    for row in 1..=25 {
                        let line: String = (1..=80).map(|c| character(page.at(row, c).0)).collect();
                        println!("{line}|");
                    }
                }
                wrong.push(format!("{name} key {i} ({code}): {:?}", screen.mode));
                break;
            }
            let left = screen.key(key(code.as_u64().unwrap())).unwrap();
            assert_eq!(left, i + 1 == keys.len(), "{name} key {i}");
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
