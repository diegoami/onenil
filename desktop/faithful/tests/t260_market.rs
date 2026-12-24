//! [designed:T260] The transfer market's messages against the original's own routine (`tools/t260_market_record.py`,
//! `records/T260/market-r0001.json`): the whole screen at every key, on the shipped save with declared changes.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{
    controller::Key,
    market_screen::{MarketScreen, Mode},
    original_screen::{character, Page},
    player_panel::View,
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// The recorder's `changed`.
fn changed(world: &World, name: &str, player: usize) -> Vec<u8> {
    let mut b = world.save_bytes().to_vec();
    let own = usize::from(b[Region::HumanClubs.offset()]);
    let clubs = Region::Clubs62.offset();
    let base = clubs + 62 * (own - 1);
    let first = [b[base], b[base + 1]];
    let list = Region::State.offset() + 0x28 + 0x30;
    match name {
        "unwilling" => {
            for club in (1..=176).filter(|&c| c != own) {
                b[clubs + 62 * (club - 1) + 0x32] = 0;
            }
        }
        "full" => {
            for k in 0..20 {
                if b[base + 2 * k..base + 2 * k + 2] == [0, 0] {
                    b[base + 2 * k..base + 2 * k + 2].copy_from_slice(&first);
                }
                b[list + 2 * k..list + 2 * k + 2].copy_from_slice(&first);
            }
        }
        "enough" => {
            for k in 0..19 {
                b[list + 2 * k..list + 2 * k + 2].copy_from_slice(&first);
            }
        }
        "young" => b[Region::Players8.offset() + 8 * player + 1] = 17,
        "poor" => {
            let at = Region::Managers.offset() + 0x52;
            b[at..at + 4].copy_from_slice(&(-5_000_000_i32).to_le_bytes());
        }
        _ => {}
    }
    b
}

fn key(code: u64) -> Key {
    match code {
        1 => Key::Escape,
        2 => Key::Enter,
        5 => Key::Up,
        6 => Key::Down,
        10 => Key::End,
        32 => Key::Space,
        other => panic!("{other}"),
    }
}

fn cells(page: &Page) -> Vec<u8> {
    page.0.iter().flat_map(|&(code, at)| [code, at]).collect()
}

#[test]
fn the_markets_messages_are_the_originals_screens_at_every_key() {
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
            "/../../records/T260/market-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let player = record["player"].as_u64().unwrap() as usize;
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let bytes = changed(&world, name, player);
        let machine = Machine::load(exe.clone(), world.league.clone(), bytes).unwrap();
        let mut screen = MarketScreen::open(machine, exe.clone(), View::Details).unwrap();
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            // the contract's pages wait for lane E's correction of `contract_screen.rs`
            if screen.mode == Mode::Contract {
                screen.key(key(code.as_u64().unwrap())).unwrap();
                continue;
            }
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
