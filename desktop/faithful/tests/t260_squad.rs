//! [designed:T260] The Players screen against the original's own routine (`tools/t260_squad_record.py`,
//! `records/T260/squad-r0001.json`): the whole screen at every key, on the shipped save with a player of the squad in each
//! state that marks him.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{
    controller::Key,
    original_screen::{character, Page},
    squad_screen::SquadScreen,
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// The recorder's `MARKS`: the squad's word, the table, the byte and the value.
const MARKS: [(usize, bool, usize, u8); 11] = [
    (1, false, 8, 0),
    (2, false, 0x0B, 0x80),
    (3, false, 0x0B, 0x20),
    (4, false, 0x0B, 0x10),
    (5, false, 0x0B, 0x08),
    (6, false, 0x0B, 0x04),
    (7, false, 0x0B, 0x02),
    (8, false, 0x0D, 1),
    (9, false, 0x0D, 2),
    (10, false, 0x0D, 3),
    (11, true, 1, 17),
];

fn marked() -> Option<(Arc<Exe>, Machine)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let mut b = world.save_bytes().to_vec();
    let club = usize::from(b[Region::HumanClubs.offset()]);
    for (word, ages, offset, value) in MARKS {
        let at = Region::Clubs62.offset() + 62 * (club - 1) + 2 * word;
        let player = usize::from(u16::from_le_bytes([b[at], b[at + 1]]));
        let at = if ages {
            Region::Players8.offset() + 8 * player
        } else {
            Region::Players15.offset() + 15 * player
        };
        b[at + offset] = value;
    }
    let exe = Arc::new(Exe::load(&path).ok()?);
    let machine = Machine::load(exe.clone(), world.league.clone(), b).ok()?;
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
        other => Key::Char(char::from(other as u8)),
    }
}

fn cells(page: &Page) -> Vec<u8> {
    page.0.iter().flat_map(|&(code, at)| [code, at]).collect()
}

#[test]
fn the_players_screen_is_the_originals_at_every_key() {
    let Some((exe, machine)) = marked() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/squad-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let mut screen = SquadScreen::open(machine.clone(), exe.clone()).unwrap();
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
                if let Some(dir) = std::env::var_os("ONENIL_T260_SHOW") {
                    let file = std::path::Path::new(&dir).join(format!("mine-{name}"));
                    std::fs::write(file, cells(&page)).unwrap();
                }
                let text: String = page.0.iter().map(|&(c, _)| character(c)).collect();
                let rows: Vec<String> = text
                    .chars()
                    .collect::<Vec<_>>()
                    .chunks(80)
                    .map(|r| r.iter().collect())
                    .collect();
                wrong.push(format!(
                    "{name} at {i} before key {code}\n{}",
                    rows.join("\n")
                ));
                break;
            }
            screen.key(key(code.as_u64().unwrap())).unwrap();
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
