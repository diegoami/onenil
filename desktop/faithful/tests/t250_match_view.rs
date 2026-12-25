//! T250: the match view (`0AB9:DA41`, archaeology F638). With `ONENIL_RESEARCH` (the archaeology checkout) every cell the
//! original's routines printed in the made-up matches of `runs/T643/{board,score,clock,talk,line}-r0001.json` is the same
//! here; the names and numbers are those of `runs/T643/states.py`. The commentary's templates and the stored screens are
//! read from the player's own `1-0.EXE`.
use onenil_campaign::exe::Exe;
use onenil_desktop::controller::Key;
use onenil_desktop::match_view::{draw, events, Figure, Line, View};
use onenil_desktop::watched::Scroll;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

/// The record's players are squad places of the event's side: side 1 is the managed club, side 0 the rivals.
fn name(place: u64, side: u8) -> Vec<u8> {
    if place == 0 {
        return Vec::new();
    }
    let letter = char::from(b'A' + place as u8 - 1);
    let who = if side == 1 { "PLAYER" } else { "RIVAL" };
    format!("{who} {letter}").into_bytes()
}

/// [the states' defaults] the opponent is side 0; a cup match is kind 4 (the label is the executable's).
fn base() -> View {
    View {
        names: [b"NOWHERE CITY".to_vec(), b"MADE UP TOWN".to_vec()],
        colours: [0x4F, 0x1F],
        attendance: 23456,
        ..View::default()
    }
}

#[test]
fn every_printed_cell_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let record = |screen: &str| -> serde_json::Value {
        let path = root.join(format!("runs/T643/{screen}-r0001.json"));
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    };
    let mut compared = 0;
    let mut check = |view: &View, state: &serde_json::Value, skip: &[usize]| {
        let page = draw(&exe, view).unwrap();
        for cell in state["cells"].as_array().unwrap() {
            let [row, column, code, attribute] =
                [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
            if skip.contains(&row) {
                continue;
            }
            assert_eq!(
                page.at(row, column),
                (code as u8, attribute as u8),
                "{} step {} at {row},{column}",
                state["name"],
                state["step"]
            );
            compared += 1;
        }
    };
    // the built view: the label is row 1 from column 42, taken from the record's own cells
    let label = |state: &serde_json::Value| -> Vec<u8> {
        let mut cells: Vec<(u64, u8)> = state["cells"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c[0] == 1 && c[1].as_u64() >= Some(42))
            .map(|c| (c[1].as_u64().unwrap(), c[2].as_u64().unwrap() as u8))
            .collect();
        cells.sort_unstable();
        cells.into_iter().map(|c| c.1).collect()
    };
    let board = record("board");
    let built = &board["states"][0];
    let mut view = base();
    view.competition = label(built);
    check(&view, built, &[25]);
    let cup = &board["states"][1];
    view.competition = label(cup);
    view.score = [2, 13];
    view.attendance = 1_234_567;
    // the clashing kits of this state give side 0 its spare (`88DA`): the colours are the record's
    view.colours = [cup_colour(cup, 4).unwrap(), cup_colour(cup, 2).unwrap()];
    check(&view, cup, &[25]);
    for state in record("clock")["states"].as_array().unwrap() {
        let mut view = base();
        view.competition = label(built);
        view.clock = Some(match state["name"].as_str().unwrap() {
            "a value of three digits" => 100,
            value => value.parse().unwrap(),
        });
        check(&view, state, &[25]);
    }
    let talk: &[(&str, &[(u8, u64, u64, u8)])] = &[
        (
            "three lines, then a fourth",
            &[(59, 0, 0, 1), (49, 9, 0, 1), (2, 9, 0, 1), (8, 8, 7, 1)],
        ),
        (
            "a goal, both sides and the second name",
            &[(10, 3, 4, 0), (17, 4, 0, 0), (38, 4, 0, 0)],
        ),
        ("half time", &[(48, 2, 0, 1), (64, 0, 0, 1)]),
    ];
    for state in record("talk")["states"].as_array().unwrap() {
        let Some((_, said)) = talk.iter().find(|t| state["name"] == t.0) else {
            continue;
        };
        let step = state["step"].as_u64().unwrap() as usize;
        let mut view = base();
        view.competition = label(built);
        // a state's step is the number of the action it was taken after
        view.lines = said[..=step]
            .iter()
            .map(|&(code, first, second, side)| Line {
                code,
                first: name(first, side),
                second: name(second, side),
                side,
            })
            .collect();
        check(&view, state, &[25]);
    }
    for state in record("line")["states"].as_array().unwrap() {
        let Some(number) = state["name"].as_str().unwrap().strip_prefix("number ") else {
            continue;
        };
        let mut view = base();
        view.competition = label(built);
        view.speed = number.parse().unwrap();
        check(&view, state, &[]);
    }
    assert!(compared > 1000, "{compared} cells");
}

/// [confirmed: `records/T250/view-r0001.json`, `tools/t250_view_record.py`] the whole screens, stored cells and blanks
/// included, and the result screen's; the views are built as above, the competition label from archaeology's record.
#[test]
fn the_whole_screens_are_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let read = |path: PathBuf| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    };
    let board = read(root.join("runs/T643/board-r0001.json"));
    let ours = read(PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../records/T250/view-r0001.json"
    )));
    let mut differ = Vec::new();
    let mut compared = 0;
    for (number, case) in ours["cases"].as_array().unwrap().iter().enumerate() {
        let (screen, name) = (
            case["screen"].as_str().unwrap(),
            case["name"].as_str().unwrap(),
        );
        let step = case["step"].as_u64().unwrap() as usize;
        let Some(view) = view_of(&board, screen, name, step) else {
            continue;
        };
        let page = match screen {
            "result" => onenil_desktop::match_view::result(&exe, &view),
            _ => draw(&exe, &view),
        }
        .unwrap();
        let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
        if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{number}.bin")),
                &cells,
            )
            .unwrap();
        }
        let digest: String = Sha256::digest(&cells)[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        compared += 1;
        if Some(digest.as_str()) != case["digest"].as_str() {
            differ.push(format!("{number}: {screen} {name} {step}"));
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
    assert!(compared >= 28, "{compared}");
}

/// The view a case of the record stands for, when this test builds it.
fn view_of(board: &serde_json::Value, screen: &str, name: &str, step: usize) -> Option<View> {
    let label = |state: &serde_json::Value| -> Vec<u8> {
        let mut cells: Vec<(u64, u8)> = state["cells"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c[0] == 1 && c[1].as_u64() >= Some(42))
            .map(|c| (c[1].as_u64().unwrap(), c[2].as_u64().unwrap() as u8))
            .collect();
        cells.sort_unstable();
        cells.into_iter().map(|c| c.1).collect()
    };
    let states = &board["states"];
    let mut view = base();
    view.competition = label(&states[0]);
    match screen {
        "board" | "result" if name == "kick-off" => (),
        "board" | "result" => {
            let cup = &states[1];
            view.competition = label(cup);
            view.score = [2, 13];
            view.attendance = 1_234_567;
            view.colours = [cup_colour(cup, 4)?, cup_colour(cup, 2)?];
        }
        "clock" => {
            view.clock = Some(match name {
                "a value of three digits" => 100,
                value => value.parse().ok()?,
            })
        }
        "talk" => {
            let said: &[(u8, u64, u64, u8)] = match name {
                "three lines, then a fourth" => {
                    &[(59, 0, 0, 1), (49, 9, 0, 1), (2, 9, 0, 1), (8, 8, 7, 1)]
                }
                "a goal, both sides and the second name" => {
                    &[(10, 3, 4, 0), (17, 4, 0, 0), (38, 4, 0, 0)]
                }
                "half time" => &[(48, 2, 0, 1), (64, 0, 0, 1)],
                _ => return None,
            };
            view.lines = said[..=step]
                .iter()
                .map(|&(code, first, second, side)| Line {
                    code,
                    first: self::name(first, side),
                    second: self::name(second, side),
                    side,
                })
                .collect();
        }
        "line" => view.speed = name.strip_prefix("number ")?.parse().ok()?,
        _ => return None,
    }
    Some(view)
}

/// The attribute the record prints a name in (row 4 is side 0's, row 2 side 1's).
fn cup_colour(state: &serde_json::Value, row: u64) -> Option<u8> {
    state["cells"]
        .as_array()?
        .iter()
        .find(|c| c[0] == row && c[1] == 2)
        .and_then(|c| c[3].as_u64())
        .map(|a| a as u8)
}

/// [confirmed: `0AB9:0B53`, `09BD`; `records/T250/events-r0001.json`, `tools/t250_events_record.py`] the list of the
/// match's events over the result: Space opens it, the keys scroll it and Esc closes it, every screen whole. The book
/// is the recorder's made-up one; the keys are the window's own.
#[test]
fn the_list_of_events_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let read = |path: PathBuf| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    };
    let board = read(root.join("runs/T643/board-r0001.json"));
    let ours = read(PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../records/T250/events-r0001.json"
    )));
    let view = view_of(&board, "result", "kick-off", 0).unwrap();
    let rivals = ours["rivals"].as_u64().unwrap();
    let cases = ours["cases"].as_array().unwrap();
    assert!(cases.len() >= 7);
    for case in cases {
        let count = case["events"].as_u64().unwrap();
        let book: Vec<Line> = (1..=count)
            .map(|i| {
                let codes = [25, 17, 29, 8, 21, 11, 3, 10, 38, 48];
                Line {
                    code: codes[i as usize % codes.len()],
                    first: name(1 + i % 11, 1),
                    second: name(1 + i % 9, 0),
                    side: (i % 2) as u8,
                }
            })
            .collect();
        assert_eq!(rivals, 20, "the second name is a rival's");
        let ball = case["ball"].as_i64().unwrap() as i8;
        let mut shown = Scroll::default();
        for (at, key) in case["keys"].as_array().unwrap().iter().enumerate() {
            // the screen as this key is asked for, then the key
            let mut page = onenil_desktop::match_view::result(&exe, &view).unwrap();
            if let Some(newest) = shown.newest {
                let under = View {
                    ball: (ball < 0).then_some(Figure {
                        row: 0,
                        column: ball,
                        code: 0,
                        attribute: 0,
                        slot: 0,
                    }),
                    ..view.clone()
                };
                page = events(&exe, &under, page, &book, newest, shown.least).unwrap();
            }
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
                let file = format!("{}-{at}.bin", case["name"].as_str().unwrap());
                std::fs::write(std::path::Path::new(&dir).join(file), &cells).unwrap();
            }
            let digest: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(
                Some(digest.as_str()),
                case["digests"][at].as_str(),
                "{} before key {at}",
                case["name"]
            );
            shown.key(
                match key.as_u64().unwrap() {
                    0x20 => Key::Space,
                    1 => Key::Escape,
                    5 => Key::Up,
                    6 => Key::Down,
                    9 => Key::Home,
                    10 => Key::End,
                    11 => Key::PageUp,
                    12 => Key::PageDown,
                    other => panic!("key {other}"),
                },
                count as usize,
            );
        }
    }
}
