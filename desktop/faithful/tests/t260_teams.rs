//! [designed:T260] The other teams against the original's own routine (`tools/t260_teams_record.py`,
//! `records/T260/teams-r0001.json`): the whole screen at every key.
use onenil_campaign::{exe::Exe, world::World};
use onenil_desktop::{
    controller::Key,
    original_screen::{character, Page},
    player_panel::View,
    teams_screen::TeamsScreen,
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
        14 => Key::Delete,
        15 => Key::Delete,
        32 => Key::Space,
        121 => Key::Char('y'),
        110 => Key::Char('n'),
        other => panic!("{other}"),
    }
}

fn cells(page: &Page) -> Vec<u8> {
    page.0.iter().flat_map(|&(code, at)| [code, at]).collect()
}

#[test]
fn the_other_teams_are_the_originals_screens_at_every_key() {
    let Some((exe, machine)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/teams-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let mut screen = TeamsScreen::open(machine.clone(), exe.clone(), 3, 1, View::Details);
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            let page = screen.page().expect("a page");
            let got: String = Sha256::digest(cells(&page))[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != want.as_str().unwrap() {
                if let Some(path) =
                    std::env::var_os("ONENIL_T260_DUMP").filter(|_| wrong.is_empty())
                {
                    std::fs::write(path, cells(&page)).unwrap();
                    for row in 1..=25 {
                        let line: String = (1..=80).map(|c| character(page.at(row, c).0)).collect();
                        println!("{line}|");
                    }
                }
                wrong.push(format!(
                    "{name} key {i} ({code}): {} {} {}",
                    screen.top, screen.row, screen.message
                ));
                break;
            }
            screen.key(key(code.as_u64().unwrap())).unwrap();
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
