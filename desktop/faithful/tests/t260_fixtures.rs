//! [designed:T260] The Fixture list against the original's own routine (`tools/t260_fixtures_record.py`,
//! `records/T260/fixtures-r0001.json`): the whole screen at every key, on the shipped save and on a played state.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{application::Application, controller::Screen};
use onenil_desktop::{
    controller::Key,
    original_screen::{character, Page},
    player_panel::View,
    teams_screen::TeamsScreen,
};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// The recorder's `played`: the shipped save with twenty weeks played.
fn played(world: &World) -> Vec<u8> {
    let mut b = world.save_bytes().to_vec();
    let own = b[Region::HumanClubs.offset()];
    b[Region::State.offset()] = 20;
    for club in 1..=176usize {
        if club % 3 == 0 {
            b[Region::Clubs62.offset() + 62 * (club - 1) + 0x3A] = 1;
        }
        for week in 1..=20usize {
            let at = Region::Clubs174.offset() + 174 * (club - 1) + 3 * (week - 1);
            if b[at + 1] != 0 {
                b[at + 2] = 0x20 | (b[at + 2] & 0x0F);
                b[Region::Clubs58.offset() + 58 * (club - 1) + week - 1] =
                    ((club + week) % 5 | ((club * week) % 4) << 4) as u8;
            }
        }
    }
    for week in 1..=16usize {
        let at = Region::Dcdc.offset() + 4 * (week - 1);
        b[at..at + 4].copy_from_slice(&[(week + 9) as u8, (week * 7) as u8, 1, own]);
        if week == 3 || week == 5 {
            b[at + 232..at + 236].copy_from_slice(&[week as u8, 250, 0, own]);
        }
    }
    b
}

fn shipped() -> Option<(Arc<Exe>, World)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    Some((Arc::new(Exe::load(&path).ok()?), world))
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
fn the_fixture_list_is_the_originals_screens_at_every_key() {
    let Some((exe, world)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/fixtures-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let bytes = match visit["state"].as_str().unwrap() {
            "played" => played(&world),
            _ => world.save_bytes().to_vec(),
        };
        let machine = Machine::load(exe.clone(), world.league.clone(), bytes).unwrap();
        let mut screen = TeamsScreen::open_fixtures(machine, exe.clone(), 3, 1, View::Details);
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
                    std::fs::write(std::path::Path::new(&dir).join("mine"), cells(&page)).unwrap();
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

fn loaded(tag: &str) -> Option<(Application, std::path::PathBuf)> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    let dir = std::env::temp_dir().join(format!(
        "onenil-desktop-t260-fx-{tag}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).ok()?;
    }
    let app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    Some((app, dir))
}

/// The main menu's row opens the list; Return on another club marks it and its opponent in the world kept.
#[test]
fn the_menu_opens_the_fixture_list_and_its_mark_stays() {
    let Some((mut app, dir)) = loaded("mark") else {
        eprintln!("skipped: no originals");
        return;
    };
    let marked = |app: &Application| {
        let bytes = app.controller.editor.campaign.world().unwrap().save_bytes();
        (0..176)
            .filter(|c| bytes[Region::Clubs62.offset() + 62 * c + 0x3A] != 0)
            .count()
    };
    let before = marked(&app);
    app.controller.menu = 10;
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Teams);
    for k in [Key::Right, Key::Enter, Key::Escape] {
        app.key(k);
    }
    assert_eq!(app.controller.screen, Screen::Main);
    assert_eq!(marked(&app), before + 2);
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F679 section 3, F254] Space on a club's team histories shows its squad; Escape goes back to them.
#[test]
fn space_on_the_team_histories_shows_the_squad_and_back() {
    let Some((mut app, dir)) = loaded("history") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.controller.menu = 12;
    app.key(Key::Enter);
    app.key(Key::Enter);
    app.key(Key::Space);
    assert_eq!(app.controller.screen, Screen::Teams);
    app.key(Key::Down);
    assert_eq!(app.controller.screen, Screen::Teams);
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::TeamHistory);
    assert!(app.controller.histories.unwrap().team.is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

/// [T260 Done when 3] no row of the main menu under PLAY NEXT GAME answers that it is not there, but one: row 12,
/// Player/team history, is not opened yet (its screens are not read: F676 section 4).
#[test]
fn no_main_menu_row_is_unavailable() {
    let mut wrong = Vec::new();
    for row in (1..17).filter(|&row| row != 12) {
        let Some((mut app, dir)) = loaded(&format!("row{row}")) else {
            eprintln!("skipped: no originals");
            return;
        };
        app.controller.menu = row;
        app.key(Key::Enter);
        let message = app.controller.message.to_lowercase();
        if message.contains("unavailable") || message.contains("not in") {
            wrong.push(format!("row {row}: {message}"));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// [confirmed: F228, F252 and F653 in onenil-archaeology 88078834, #570] These are the club pairs marked by
/// the original 96 on the shipped save: the first row of each page, then the last fixture reached with End.
#[test]
fn the_weekly_fixtures_mark_the_selected_match_on_every_page() {
    let Some((mut app, dir)) = loaded("weekly-watch") else {
        eprintln!("skipped: no originals");
        return;
    };
    let marked = |app: &Application| {
        let world = app.controller.editor.campaign.world().unwrap();
        world.save_bytes()[Region::Clubs62.range()]
            .chunks_exact(62)
            .enumerate()
            .filter_map(|(club, row)| (row[0x3A] != 0).then_some(club + 1))
            .collect::<Vec<_>>()
    };
    let rows = [
        (None, 1, [15, 78]),
        (Some(Key::PageDown), 17, [35, 105]),
        (Some(Key::PageDown), 33, [151, 165]),
        (Some(Key::PageDown), 49, [116, 166]),
        (Some(Key::PageDown), 65, [66, 82]),
        (Some(Key::PageDown), 73, [7, 16]),
        (Some(Key::End), 88, [92, 94]),
    ];
    app.controller.menu = 9;
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::WeekFixtures);
    let before = marked(&app);
    let mut wrong = vec![];
    for (step, number, clubs) in rows {
        if let Some(step) = step {
            app.key(step);
        }
        app.key(Key::Enter);
        let got = marked(&app);
        let mut expected = before.clone();
        expected.extend(clubs);
        expected.sort_unstable();
        if got != expected {
            wrong.push(format!(
                "match {number}: marked {got:?}, expected {expected:?}"
            ));
        }
        app.key(Key::Enter);
        assert_eq!(marked(&app), before, "a second Return clears the new mark");
    }
    std::fs::remove_dir_all(dir).unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const NEXT_OPPONENTS: &str = include_str!("../../../records/T260/next-opponents-r0001.json");

/// [confirmed: F244, F295, F623 and the 96 replay for #571] Main menu row 4 opens browser mode 4 on the
/// next opponent. Compare the whole browser, squad and bid screens at every key, as for the other browsers.
#[test]
fn next_opponents_opens_the_original_club_browser() {
    let Some((mut app, dir)) = loaded("next-opponents") else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(NEXT_OPPONENTS).unwrap();
    app.key(Key::Down);
    app.key(Key::Down);
    for step in record["steps"].as_array().unwrap() {
        let code = step["key"].as_u64().unwrap();
        app.key(key(code));
        assert_eq!(app.controller.screen, Screen::Teams);
        let teams = app.controller.teams_screen.as_ref().unwrap();
        let screen = teams.page().expect("the original's browser or squad page");
        let cells: Vec<u8> = screen.0.iter().flat_map(|&(c, at)| [c, at]).collect();
        let digest = format!("{:x}", Sha256::digest(cells));
        assert_eq!(
            digest,
            step["screen_sha256"].as_str().unwrap(),
            "after key {code}"
        );
    }
    app.key(Key::Escape);
    assert_eq!(
        (app.controller.screen, app.controller.menu),
        (Screen::Main, 2)
    );
    app.key(Key::T);
    let squad = app.controller.squad_screen.as_ref().unwrap();
    assert_eq!(squad.mode, onenil_desktop::squad_screen::Mode::Tactics);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn next_opponents_reports_a_week_without_a_match() {
    let Some((app, dir)) = loaded("next-opponents-none") else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(NEXT_OPPONENTS).unwrap();
    let world = app.controller.editor.campaign.world().unwrap();
    let mut save = world.save_bytes().to_vec();
    let calendar = Region::Clubs174.offset() + 174 * (usize::from(world.managed_club()) - 1);
    save[calendar + 3 * usize::from(world.week()) + 1] = 0;
    let path = dir.join("SAVE1.1-0");
    std::fs::write(&path, save).unwrap();
    let mut app = Application::new(dir.clone(), path, true).unwrap();
    for key in [Key::Down, Key::Down, Key::Enter] {
        app.key(key);
    }
    assert_eq!(
        (app.controller.screen, app.controller.menu),
        (Screen::Main, 2)
    );
    let page = app.controller.main_page().unwrap();
    let row: Vec<u8> = page.0[24 * 80..]
        .iter()
        .flat_map(|&(c, at)| [c, at])
        .collect();
    assert_eq!(
        format!("{:x}", Sha256::digest(row)),
        record["no_fixture_row_sha256"].as_str().unwrap()
    );
    app.key(Key::Down);
    assert_eq!(app.controller.menu, 2, "the notice takes the dismissal key");
    assert!(app.controller.message.is_empty());
    app.key(Key::Down);
    assert_eq!(app.controller.menu, 3);
    std::fs::remove_dir_all(dir).unwrap();
}
