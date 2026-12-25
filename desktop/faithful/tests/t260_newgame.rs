//! [designed:T260] The new game's prompts against the original's own run from its entry (`tools/t260_newgame_record.py`,
//! `records/T260/newgame-r0001.json`): the whole screen at every key, on the player's own league files. Skipped without
//! them.
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    application::Application, controller::Key, new_game::Stage, original_screen::character,
};
use sha2::{Digest, Sha256};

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

#[test]
fn the_new_games_prompts_are_the_originals_screens_at_every_key() {
    let Some(exe) = Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/newgame-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let dir = std::env::temp_dir().join(format!("onenil-desktop-t260-ng-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), false).unwrap();
    // the harness's fixed time, read at the program's start and at the builder's seeding
    app.start_new_game(&exe, exe.parent().unwrap(), ((12, 30), (12, 30)));
    let visit = &record["visits"]["prompts"];
    let mut wrong = Vec::new();
    for (i, (code, want)) in visit["keys"]
        .as_array()
        .unwrap()
        .iter()
        .zip(visit["screens"].as_array().unwrap())
        .enumerate()
    {
        if code.as_u64() == Some(4) {
            continue;
        }
        let game = app.controller.new_game.as_ref().expect("the prompts");
        let page = game.page().expect("a page");
        let mut cells: Vec<u8> = page.0.iter().flat_map(|&(c, at)| [c, at]).collect();
        // the name editors' cursor blinks (`232A:09BF`), which the harness stands in for: its one cell is left out
        let editing = match &game.stage {
            Stage::GameName(_) => Some((25, 36)),
            Stage::ManagerName { .. } => Some((23, 4)),
            _ => None,
        };
        if let Some((row, from)) = editing {
            let lit: Vec<usize> = (from..=from + 20)
                .filter(|&column| page.at(row, column).1 == 0x0F)
                .collect();
            if let [column] = lit[..] {
                cells[2 * ((row - 1) * 80 + column - 1) + 1] = 0x06;
            }
        }
        let got: String = Sha256::digest(&cells)[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if got != want.as_str().unwrap() {
            if let Some(to) = std::env::var_os("ONENIL_T260_SHOW") {
                let file = std::path::Path::new(&to).join("mine-newgame");
                std::fs::write(file, cells).unwrap();
            }
            let rows: Vec<String> = (1..=25)
                .map(|row| (1..=80).map(|c| character(page.at(row, c).0)).collect())
                .collect();
            wrong.push(format!(
                "at {i} before key {code}: {}\n{}",
                game.message,
                rows.join("\n")
            ));
            break;
        }
        app.key(key(code.as_u64().unwrap()));
    }
    std::fs::remove_dir_all(dir).unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
