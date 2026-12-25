//! [designed:T260] The contract's pages against the original's own routines (`tools/t260_contract_record.py`,
//! `records/T260/contract-r0001.json`), from the Players screen and from the market's bid: the whole screen at every key.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{
    controller::Key,
    market_screen::MarketScreen,
    original_screen::{character, Page},
    player_panel::View,
    squad_screen::{self, SquadScreen},
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// The recorder's `young`: the manager's players, or the market's first, are 17.
fn changed(world: &World, group: &str, name: &str, player: usize) -> Vec<u8> {
    let mut b = world.save_bytes().to_vec();
    if name != "young" {
        return b;
    }
    let own = usize::from(b[Region::HumanClubs.offset()]);
    let at = Region::Clubs62.offset() + 62 * (own - 1);
    let players: Vec<usize> = match group {
        "squad" => (0..20)
            .map(|k| usize::from(u16::from_le_bytes([b[at + 2 * k], b[at + 2 * k + 1]])))
            .filter(|&p| p != 0)
            .collect(),
        _ => vec![player],
    };
    for p in players {
        b[Region::Players8.offset() + 8 * p + 1] = 17;
    }
    b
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
        13 => Key::Insert,
        32 => Key::Space,
        other => Key::Char(char::from(other as u8)),
    }
}

enum Screen {
    Squad(Box<SquadScreen>),
    Market(Box<MarketScreen>),
}

impl Screen {
    fn page(&self) -> Option<Page> {
        match self {
            Screen::Squad(s) => s.page(),
            Screen::Market(m) => m.page(),
        }
    }
    /// The Players screen's message and end screen are not yet held still as the market's are: `squad_screen.rs` is
    /// another lane's until its bar (`DS:037E`) is on `main`. Those reads are not compared until then.
    fn waits(&self) -> bool {
        matches!(self, Screen::Squad(s) if matches!(
            s.mode,
            squad_screen::Mode::Answered { .. } | squad_screen::Mode::End { .. }
        ))
    }
    fn key(&mut self, key: Key) {
        match self {
            Screen::Squad(s) => s.key(key).map(drop),
            Screen::Market(m) => m.key(key).map(drop),
        }
        .unwrap();
    }
}

#[test]
fn the_contract_pages_are_the_originals_at_every_key() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let folder = path.parent().unwrap();
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(&path).unwrap());
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/contract-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let player = record["player"].as_u64().unwrap() as usize;
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let (group, what) = name.split_once('-').unwrap();
        let bytes = changed(&world, group, what, player);
        let machine = Machine::load(exe.clone(), world.league.clone(), bytes).unwrap();
        let mut screen = match group {
            "squad" => Screen::Squad(Box::new(SquadScreen::open(machine, exe.clone()).unwrap())),
            _ => Screen::Market(Box::new(
                MarketScreen::open(machine, exe.clone(), View::Details).unwrap(),
            )),
        };
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            if screen.waits() {
                screen.key(key(code.as_u64().unwrap()));
                continue;
            }
            let page = screen.page().expect("a page");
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
                let row: String = (1..=80).map(|c| character(page.at(25, c).0)).collect();
                wrong.push(format!("{name} at {i} before key {code}: {row}"));
                break;
            }
            screen.key(key(code.as_u64().unwrap()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
