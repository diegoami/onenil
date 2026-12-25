//! [designed:T260] The Game configuration box against the original's own routine (`tools/t260_config_record.py`,
//! `records/T260/config-r0001.json`): the whole screen at every key, and the settings in the world.
use onenil_campaign::{exe::Exe, guest::Region, world::World, Campaign};
use onenil_desktop::{
    controller::{Controller, Key, Screen},
    original_screen::{configuration, Page},
};
use sha2::{Digest, Sha256};

const SETTINGS: usize = 0xF2;

fn shipped() -> Option<(Exe, World)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    Some((Exe::load(&path).ok()?, world))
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
        14 | 15 => Key::Delete,
        32 => Key::Space,
        121 => Key::Char('y'),
        other => panic!("{other}"),
    }
}

fn cells(page: &Page) -> Vec<u8> {
    page.0.iter().flat_map(|&(code, at)| [code, at]).collect()
}

#[test]
fn the_configuration_box_is_the_originals_screen_at_every_key() {
    let Some((exe, world)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/config-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let mut bytes = world.save_bytes().to_vec();
        for (i, value) in visit["settings"].as_array().unwrap().iter().enumerate() {
            bytes[Region::State.offset() + SETTINGS + i] = value.as_u64().unwrap() as u8;
        }
        let mut controller = Controller::default();
        controller.editor.campaign =
            Campaign::from_world(World::new(bytes, world.league.clone()).unwrap()).unwrap();
        controller.original = onenil_desktop::week::cached_original();
        controller.screen = Screen::Configuration;
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            let mut page = Page::default();
            let world = controller.editor.campaign.world().unwrap();
            configuration(
                &mut page,
                &exe,
                world,
                controller.remembered.configuration_menu + 1,
            )
            .expect("a page");
            let got: String = Sha256::digest(cells(&page))[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != want.as_str().unwrap() {
                wrong.push(format!("{name} at {i} before key {code}"));
                break;
            }
            assert_eq!(controller.screen, Screen::Configuration, "{name} at {i}");
            controller.key(key(code.as_u64().unwrap()));
        }
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(controller.screen, Screen::Main, "{name} ends");
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
