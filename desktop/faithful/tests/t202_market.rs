//! [designed:T202] The transfer market's list and bid against the original's own routines
//! (`tools/t202_market_record.py`, `records/T202/market-r0001.json`): the whole screen at every key.
use onenil_campaign::{exe::Exe, world::World};
use onenil_desktop::{
    controller::Key,
    market_screen::{MarketScreen, Mode},
    original_screen::{character, Page},
    player_panel::View,
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn shipped() -> Option<MarketScreen> {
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
    MarketScreen::open(machine, exe, View::Details)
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
        other => panic!("{other}"),
    }
}

/// The page without the cells the screen under it would keep: compared from a blank screen, as the harness draws.
fn hex(page: &Page) -> String {
    let cells: Vec<u8> = page.0.iter().flat_map(|&(code, at)| [code, at]).collect();
    Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn show(page: &Page) {
    if std::env::var_os("ONENIL_T202_SHOW").is_some() {
        for row in 1..=25 {
            let line: String = (1..=80).map(|c| character(page.at(row, c).0)).collect();
            println!("{line}|");
        }
    }
}

fn record() -> serde_json::Value {
    serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/market-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn the_market_list_is_the_originals_screen_at_every_key() {
    let Some(mut screen) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record = record();
    assert_eq!(
        screen.players.len() as u64,
        record["count"].as_u64().unwrap()
    );
    let walk = &record["walk"];
    for (i, (code, want)) in walk["keys"]
        .as_array()
        .unwrap()
        .iter()
        .zip(walk["screens"].as_array().unwrap())
        .enumerate()
    {
        let page = screen.page().expect("a page");
        if hex(&page) != want.as_str().unwrap() {
            show(&page);
            panic!("key {i} ({code}): {:?}", screen.place);
        }
        let left = screen.key(key(code.as_u64().unwrap())).unwrap();
        assert_eq!(left, i + 1 == walk["keys"].as_array().unwrap().len());
    }
}

#[test]
fn the_bid_screen_is_the_originals_at_every_key() {
    if shipped().is_none() {
        eprintln!("skipped: no originals");
        return;
    }
    for bid in record()["bids"].as_array().unwrap() {
        let mut screen = shipped().unwrap();
        for _ in 1..bid["place"].as_u64().unwrap() {
            screen.key(Key::Down).unwrap();
        }
        assert_eq!(screen.under() as u64, bid["player"].as_u64().unwrap());
        screen.key(Key::Enter).unwrap();
        for (i, (code, want)) in bid["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(bid["screens"].as_array().unwrap())
            .enumerate()
        {
            // the harness draws the bid on a blank screen: the list behind it is left out
            let mut page = Page::default();
            screen.bid_alone(&mut page).expect("a page");
            if hex(&page) != want.as_str().unwrap() {
                show(&page);
                panic!(
                    "player {} key {i} ({code}): {:?} {:?}",
                    bid["player"],
                    screen.mode,
                    screen.offer()
                );
            }
            screen.key(key(code.as_u64().unwrap())).unwrap();
        }
        assert_eq!(screen.mode, Mode::List);
    }
}
