//! [designed:T202] The window's market: the recorded visits of archaeology `runs/T663/endings-r0001.json` as keys change
//! the original's bytes and no other. Skipped without the player's own files (rule 14).
use onenil_campaign::{exe::Exe, guest::Region};
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};

fn shipped(tag: &str) -> Option<(Application, std::path::PathBuf)> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    let dir =
        std::env::temp_dir().join(format!("onenil-desktop-t202m-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).ok()?;
    }
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    app.controller.menu = 15;
    for key in [Key::Enter, Key::Enter, Key::Escape] {
        app.key(key);
    }
    app.controller.menu = 3;
    Some((app, dir))
}

/// The data segment's cell that points at a block, as the records name it.
fn offset(name: &str) -> usize {
    match name {
        "[DS:D7BA]" => Region::Players8,
        "[DS:D7BE]" => Region::Players15,
        "[DS:D7C2]" => Region::Clubs62,
        "[DS:D7D2]" => Region::State,
        "[DS:DE84]" => Region::Seed,
        "[DS:DCC4]" => Region::Managers,
        "[DS:DCC0]" => Region::Clubs46,
        "[DS:DCC8]" => Region::Dcc8,
        "[DS:DCE2]" => Region::Dce2,
        "[DS:D7AA]" => Region::Initials,
        "[DS:D7CA]" => Region::Clubs174,
        "[DS:D7CE]" => Region::Clubs58,
        "[DS:D7C6]" => Region::Clubs12,
        "DS:D936" => Region::D936,
        other => panic!("{other}"),
    }
    .offset()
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
        other => panic!("{other}"),
    }
}

#[test]
fn the_recorded_market_visits_change_the_originals_bytes() {
    let record = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../records/T202/market-visits-r0001.json"
    );
    let record: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(record).unwrap()).unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let Some((mut app, dir)) = shipped(name) else {
            eprintln!("skipped: no originals");
            return;
        };
        let before = app
            .controller
            .editor
            .campaign
            .world()
            .unwrap()
            .save_bytes()
            .to_vec();
        for k in visit["keys"].as_array().unwrap() {
            app.key(key(k.as_str().unwrap()));
            if app.controller.screen == Screen::Market {
                assert!(app
                    .controller
                    .market_screen
                    .as_ref()
                    .unwrap()
                    .page()
                    .is_some());
            }
        }
        // two visits end with the bid still up: the game is then the screen's own
        let after = match &app.controller.market_screen {
            Some(market) => market.machine.world.to_save_bytes(),
            None => app
                .controller
                .editor
                .campaign
                .world()
                .unwrap()
                .save_bytes()
                .to_vec(),
        };
        let mut want = before.clone();
        for change in visit["changes"].as_array().unwrap() {
            let at = offset(change[0].as_str().unwrap()) + change[1].as_u64().unwrap() as usize;
            assert_eq!(
                u64::from(want[at]),
                change[2].as_u64().unwrap(),
                "{name} {change}"
            );
            want[at] = change[3].as_u64().unwrap() as u8;
        }
        let differ: Vec<_> = (0..after.len())
            .filter(|&i| after[i] != want[i])
            .map(|i| (i, want[i], after[i]))
            .collect();
        let open = match &app.controller.market_screen {
            Some(market) => format!("{:?} {}", market.mode, market.message),
            None => format!("{:?}", app.controller.screen),
        };
        let ends = match name.as_str() {
            "bid-at-limit" => open.starts_with("Contract"),
            "bid-over-limit" => open.contains("chairman won't release"),
            _ => open == "Main",
        };
        if !differ.is_empty() || !ends {
            wrong.push(format!(
                "{name}: {} bytes {:?} {open} {}",
                differ.len(),
                &differ[..differ.len().min(6)],
                app.controller.message
            ));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
