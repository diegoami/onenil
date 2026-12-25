//! T201: the cup screens (`01EF:48DB`; archaeology F644, F256-F259, F216). With `ONENIL_RESEARCH` (the archaeology
//! checkout) every cell the original's routines printed on rows 1 to 24 of the made-up seasons of `runs/T649`'s eleven
//! pages is the same here; the clubs, the order, the ties and the groups are those of `runs/T649/states.py`, rebuilt from
//! each record's own `inputs`, and the pages are reached by the record's keys.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World, SAVE_SIZE},
};
use onenil_desktop::cups::{draw_screen, next_page, page, second_page, week_screens, Drawn};
use sha2::Digest;
use std::path::PathBuf;

fn league() -> League {
    let pool = b"\0Player";
    let offsets_at = 16_299 + pool.len();
    let mut bytes = vec![0; 45_000];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    bytes[4..6].copy_from_slice(&((pool.len() - 1) as u16).to_le_bytes());
    for club in 1..=176usize {
        let name = format!("CLUB {club:03}");
        let at = 118 + 16 * (club - 1);
        bytes[at] = name.len() as u8;
        bytes[at + 1..at + 1 + name.len()].copy_from_slice(name.as_bytes());
    }
    bytes[16_299..16_299 + pool.len()].copy_from_slice(pool);
    for index in 0..3922usize {
        let offset: u16 = match index {
            0 => 0,
            1 => 1,
            _ => 7,
        };
        bytes[offsets_at + 2 * index..offsets_at + 2 * index + 2]
            .copy_from_slice(&offset.to_le_bytes());
    }
    League::new(bytes).unwrap()
}

/// `states.world` and `states.tie`: the order `1 + (37 k) mod 176`, and each tie's calendar entries and scores.
fn world(inputs: &serde_json::Value) -> World {
    let ties = inputs["ties"].as_array().cloned().unwrap_or_default();
    let mut save = vec![0u8; SAVE_SIZE];
    save[..3].copy_from_slice(b"\x19\xcb\x07");
    save[Region::State.offset() + 3] = 1;
    save[Region::State.offset() + 4] = 1;
    for k in 1..=176usize {
        save[Region::TableOrder.offset() + k - 1] = (1 + (k * 37) % 176) as u8;
    }
    save[Region::State.offset()] = inputs["week"].as_u64().unwrap_or(0) as u8;
    // the two groups' clubs, the table's order and the records of `states.world`
    for (k, club) in inputs["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let k = k + 1;
        save[Region::Dca6.offset() + k - 1] = club.as_u64().unwrap() as u8;
        save[Region::Dcae.offset() + k - 1] = k as u8;
        let (p, w) = (6i32, 6 - ((k as i32 - 1) % 4) - 1);
        let d = i32::from(k % 3 == 0);
        let row = &mut save[Region::Dcb6.offset() + 12 * (k - 1)..Region::Dcb6.offset() + 12 * k];
        row[0] = p as u8;
        row[1] = (2 * w + d).max(0) as u8;
        row[2] = (w / 2) as u8;
        row[4] = d as u8;
        row[6] = ((p - w - d) / 2) as u8;
        row[3] = (w - w / 2) as u8;
        row[7] = (p - w - d - (p - w - d) / 2) as u8;
        row[8..10].copy_from_slice(&((3 * w + 2) as u16).to_le_bytes());
        row[10..12].copy_from_slice(&((2 * k) as u16).to_le_bytes());
    }
    let number = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as u8;
    for tie in ties {
        let [kind, week, home, away, second] = [0, 1, 2, 3, 4].map(|i| number(&tie[i]));
        let goals =
            |v: &serde_json::Value| v.as_array().map(|g| number(&g[0]) + 16 * number(&g[1]));
        let (first, back) = (goals(&tie[5]), goals(&tie[6]));
        let neutral = tie[7].as_bool().unwrap_or(false);
        let mark = number(&tie[8]);
        let state = |goals: Option<u8>, marked: bool| {
            if marked {
                0x80
            } else if goals.is_some() {
                0x20
            } else {
                0x10
            }
        };
        let mut entry = |club: u8, week: u8, opponent: u8, venue: u8| {
            let at = Region::Clubs174.offset()
                + 174 * (usize::from(club) - 1)
                + 3 * (usize::from(week) - 1);
            save[at..at + 3].copy_from_slice(&[kind, opponent, venue]);
        };
        let venue = |home: bool| if neutral { 2 } else { u8::from(home) };
        entry(
            home,
            week,
            away,
            state(first, mark == 1 && second == 0) | venue(true),
        );
        entry(
            away,
            week,
            home,
            state(first, mark == 2 && second == 0) | venue(false),
        );
        if second != 0 {
            entry(away, second, home, state(back, mark == 2) | 1);
            entry(home, second, away, state(back, mark == 1));
        }
        let mut score = |club: u8, week: u8, goals: u8| {
            let at =
                Region::Clubs58.offset() + 58 * (usize::from(club) - 1) + usize::from(week) - 1;
            save[at] = goals;
        };
        if let Some(goals) = first {
            score(home, week, goals);
            score(away, week, goals);
        }
        if let (true, Some(goals)) = (second != 0, back) {
            score(away, second, goals);
            score(home, second, goals);
        }
    }
    World::new(save, league()).unwrap()
}

#[test]
fn every_printed_cell_of_the_pages_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let whole: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T201/cups-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    let mut compared = 0;
    let mut pages = std::collections::BTreeSet::new();
    for screen in [
        "league-first",
        "fa-first",
        "uefa-first",
        "cwc-first",
        "european-first",
        "league-second",
        "fa-second",
        "uefa-second",
        "cwc-second",
        "european-second",
        "tables",
    ] {
        let path = root.join(format!("runs/T649/{screen}-r0001.json"));
        let record: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let mut shown = None;
        let mut at = 1;
        let mut number = 0;
        for state in record["states"].as_array().unwrap() {
            // a state's inputs stand on its first screen, which is page 1; the keys lead on from there
            if state["capture"] == 0 {
                shown = Some(world(&state["inputs"]));
                at = 1;
            }
            let world = shown.as_ref().unwrap();
            let drawn = page(&exe, world, at).unwrap();
            // the whole screen, stored cells and blanks included (`records/T201/cups-r0001.json`)
            let cells: Vec<u8> = drawn.0.iter().flat_map(|c| [c.0, c.1]).collect();
            if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("{screen}-{number}.bin")),
                    &cells,
                )
                .unwrap();
            }
            let digest: String = sha2::Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if Some(digest.as_str()) != whole["screens"][screen][number].as_str() {
                differ.push(format!("{screen}-{number}"));
            }
            number += 1;
            for cell in state["cells"].as_array().unwrap() {
                let [row, column, code, attribute] =
                    [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
                if row == 25 {
                    continue;
                }
                assert_eq!(
                    drawn.at(row, column),
                    (code as u8, attribute as u8),
                    "{screen}: {} page {at} at {row},{column}",
                    state["name"]
                );
                compared += 1;
            }
            pages.insert(at);
            let key = state["key"].as_u64().unwrap() as u8;
            if let Some(next) = next_page(&exe, at, key, world.week()) {
                at = next;
            }
        }
    }
    assert_eq!(pages.len(), 11, "{pages:?}");
    assert!(differ.is_empty(), "{}: {differ:?}", differ.len());
    assert!(compared > 40_000, "{compared} cells");
}

/// [confirmed: F258 items 2 and 3] with no originals: the League Cup's second page shows a round from its week, and a tie
/// on a neutral ground, which both clubs' entries hold, is listed once. The executable's bytes are made up.
#[test]
fn a_neutral_tie_is_listed_once_and_a_round_shows_from_its_week() {
    let mut dashes = vec![15u8];
    dashes.extend([b'-'; 15]);
    let exe = Exe::synthetic(&[
        (0x033C, &[14, 18, 25, 31, 37]),
        (0x0348, &[2, 2, 13, 21, 21]),
        (0x034E, &[19, 59, 59, 19, 59]),
        (0x0F10, &dashes),
        (0x0F60, &[3, b'C', b'U', b'P']),
        (0xA23C, &[14]),
    ]);
    // kind 3, both neutral (venue 2): the round of week 14, and the next of week 18
    let tie = |week: u8, home: u8, away: u8| {
        serde_json::json!([3, week, home, away, 0, null, null, true, 0])
    };
    let inputs =
        |week: u8| serde_json::json!({"week": week, "ties": [tie(14, 38, 74), tie(18, 75, 111)]});
    let text = |shown: &onenil_desktop::original_screen::Page| {
        (1..=24)
            .flat_map(|row| (1..=80).map(move |column| (row, column)))
            .map(|(row, column)| char::from(shown.at(row, column).0))
            .collect::<String>()
    };
    for (week, second_round) in [(8, 0), (14, 1), (18, 1)] {
        let shown = text(&second_page(&exe, &world(&inputs(week)), 2).unwrap());
        assert_eq!(shown.matches("CLUB 038").count(), 1, "week {week}");
        assert_eq!(shown.matches("CLUB 074").count(), 1, "week {week}");
        assert_eq!(
            shown.matches("CLUB 075").count(),
            second_round,
            "week {week}"
        );
    }
}

/// [confirmed: F644 §4] with `ONENIL_RESEARCH`: the screens at a draw, rows 1 to 24, against `runs/T649`'s records.
#[test]
fn every_printed_cell_of_the_draw_screens_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let whole: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T201/cups-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    let mut compared = 0;
    for (screen, drawn) in [
        ("league-draw", Drawn::Round { kind: 3, week: 8 }),
        ("uefa-draw", Drawn::First { kind: 8 }),
        ("round-draw", Drawn::Rounds { page: 2 }),
        ("tables-draw", Drawn::Tables),
    ] {
        let path = root.join(format!("runs/T649/{screen}-r0001.json"));
        let record: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let mut shown = None;
        let mut drawn = drawn;
        for (number, state) in record["states"].as_array().unwrap().iter().enumerate() {
            if state["capture"] == 0 {
                shown = Some(world(&state["inputs"]));
                // [confirmed: F644 §4] with `DS:02D6` set the page asks as a draw: the week's own `Drawn` page
                if screen == "round-draw" {
                    drawn = if state["inputs"]["draw"] == 1 {
                        Drawn::Drawn { page: 2 }
                    } else {
                        Drawn::Rounds { page: 2 }
                    };
                }
            }
            let page = draw_screen(&exe, shown.as_ref().unwrap(), drawn).unwrap();
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("{screen}-{number}.bin")),
                    &cells,
                )
                .unwrap();
            }
            let digest: String = sha2::Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if Some(digest.as_str()) != whole["screens"][screen][number].as_str() {
                differ.push(format!("{screen}-{number}"));
            }
            for cell in state["cells"].as_array().unwrap() {
                let [row, column, code, attribute] =
                    [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
                if row == 25 {
                    continue;
                }
                assert_eq!(
                    page.at(row, column),
                    (code as u8, attribute as u8),
                    "{screen}: {} at {row},{column}",
                    state["name"]
                );
                compared += 1;
            }
        }
    }
    assert!(differ.is_empty(), "{}: {differ:?}", differ.len());
    assert!(compared > 5_000, "{compared} cells");
}

/// [confirmed: F475 item 4] which screens a cup week shows, in order, and which keys leave them.
#[test]
fn a_cup_week_shows_the_screens_of_its_class_and_week() {
    let rounds = |page| Drawn::Rounds { page };
    assert_eq!(
        week_screens(8, 3, false),
        [Drawn::Round { kind: 3, week: 8 }]
    );
    assert_eq!(week_screens(14, 3, false), [rounds(2)]);
    assert_eq!(
        week_screens(23, 4, false),
        [Drawn::Round { kind: 4, week: 23 }]
    );
    assert_eq!(week_screens(29, 4, false), [rounds(4)]);
    assert_eq!(
        week_screens(10, 5, false),
        [6, 7, 8].map(|kind| Drawn::First { kind })
    );
    assert_eq!(
        week_screens(27, 5, true),
        [rounds(10), Drawn::Tables, rounds(8), rounds(6)]
    );
    assert_eq!(week_screens(0x35, 5, false), [rounds(10), rounds(6)]);
    assert_eq!(week_screens(0x39, 5, false), [rounds(10)]);
    assert_eq!(week_screens(9, 0, false), []);
    assert!(Drawn::Round { kind: 3, week: 8 }.ends(true));
    assert!(!rounds(2).ends(true));
    assert!(rounds(2).ends(false));
}
