//! T250: the statistics screens of half time and full time (`1998:045C`, archaeology F635 §4). With `ONENIL_RESEARCH`
//! every cell the original's routine printed in the made-up matches of `runs/T640/table-r0001.json` is the same here; the
//! names are those of `runs/T629/states.py`. The stored screens and tables are read from the player's own `1-0.EXE`.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{
    match_view::{statistics, View},
    watched::{Match, Playback, Shown, Statistics, Step},
};
use onenil_season::watch::{MatchPlayer, MatchSide, MatchStart};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Arc};

/// The made-up sides: side 0 the rivals (ids from 21), side 1 the managed club (ids from 1).
fn start(exe: &Exe) -> MatchStart {
    // [the states' positions] a position whose colour in `DS:8708` is the recorded one
    let position = |colour: u8| {
        (0..16u8)
            .find(|&p| exe.ds(0x8708 + usize::from(p), 1).unwrap()[0] == colour)
            .unwrap()
    };
    let side = |club: u8, name: &str, who: &str, base: u16, colour: u8| MatchSide {
        club,
        name: name.to_owned(),
        human: false,
        kit: [0, 0],
        squad: (0..16u8)
            .map(|place| {
                Some(MatchPlayer {
                    id: base + 1 + u16::from(place),
                    initial: '\0',
                    surname: format!("{who} {}", char::from(b'A' + place)),
                    position: position(colour),
                    marked: 0,
                })
            })
            .collect(),
    };
    MatchStart {
        sides: [
            side(1, "NOWHERE CITY", "RIVAL", 20, 3),
            side(2, "MADE UP TOWN", "PLAYER", 0, 14),
        ],
        attendance: 0,
    }
}

/// The screen's data as the state's pokes set it.
fn table(state: &serde_json::Value) -> Statistics {
    let mut ds = vec![0u8; 0x10000];
    for poke in state["inputs"]["world"]["poke"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let at = poke[0].as_u64().unwrap() as usize;
        for (i, byte) in poke[1].as_array().unwrap().iter().enumerate() {
            ds[at + i] = byte.as_u64().unwrap() as u8;
        }
    }
    let word = |at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    Statistics {
        after: 1,
        numbers: [0, 1].map(|k| std::array::from_fn(|j| ds[0xD0D2 + 10 * k + j])),
        man_of_match: word(0xD142),
        scorers: [0, 1].map(|k| {
            (1..=11)
                .map(|m| 0xD0E3 + 33 * k + 3 * m)
                .filter(|&at| word(at) != 0)
                .map(|at| (word(at), ds[at + 2]))
                .collect()
        }),
        skipped: ds[0xD075] != 0,
        ..Statistics::default()
    }
}

#[test]
fn every_printed_cell_of_the_statistics_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("runs/T640/table-r0001.json")).unwrap())
            .unwrap();
    let start = start(&exe);
    let view = View {
        names: [b"NOWHERE CITY".to_vec(), b"MADE UP TOWN".to_vec()],
        ..View::default()
    };
    let whole: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T250/statistics-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    let mut compared = 0;
    for state in record["states"].as_array().unwrap() {
        let page = statistics(&exe, &view, &table(state), Some([0, 0]), &start, None).unwrap();
        // rows 6 to 25 whole, stored cells and blanks included (the rows above are the match view's)
        if state["capture"] == 0 {
            // the state of variant 1 (the screen that does not wait) keeps the match's row 25, which is not compared
            let end = if state["name"].as_str().unwrap().contains("variant 1") {
                24
            } else {
                25
            };
            let cells: Vec<u8> = page.0[5 * 80..end * 80]
                .iter()
                .flat_map(|c| [c.0, c.1])
                .collect();
            let digest: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let name = state["name"].as_str().unwrap();
            if Some(digest.as_str()) != whole["states"][name][0].as_str() {
                differ.push(name.to_string());
            }
        }
        for cell in state["cells"].as_array().unwrap() {
            let [row, column, code, attribute] =
                [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
            assert_eq!(
                page.at(row, column),
                (code as u8, attribute as u8),
                "{} at {row},{column}",
                state["name"]
            );
            compared += 1;
        }
    }
    assert!(differ.is_empty(), "{}: {differ:?}", differ.len());
    assert!(compared > 400, "{compared} cells");
}

/// Two matches of four steps, half time after the second: play stops at half time's screen, any key goes on; full time
/// shows the result, then the statistics, then the next match.
#[test]
fn half_time_and_full_time_stop_for_a_key() {
    let step = || Step {
        delta: Vec::new(),
        score: [0, 0],
        clock: None,
        said: 0,
        tick: 1,
        slot: None,
    };
    let side = |club| MatchSide {
        club,
        name: String::new(),
        human: false,
        kit: [1, 2],
        squad: Vec::new(),
    };
    let start = MatchStart {
        sides: [side(1), side(2)],
        attendance: 0,
    };
    let mut first = Match::of(start.clone(), (0..4).map(|_| step()).collect());
    first.statistics = [2, 4]
        .map(|after| Statistics {
            after,
            ..Statistics::default()
        })
        .to_vec();
    let second = Match::of(start, vec![step(), step()]);
    let matches = Arc::new(vec![first, second]);
    let mut shown = Playback::new(matches.clone(), Vec::new()).unwrap();
    shown.forward(100);
    assert_eq!((shown.at, shown.shown), (1, Shown::Statistics(0)));
    shown.forward(100);
    assert_eq!(shown.at, 1, "the screen waits");
    assert!(shown.leave());
    assert_eq!(shown.shown, Shown::Play);
    shown.forward(100);
    assert_eq!((shown.at, shown.shown), (3, Shown::Result));
    assert!(shown.leave());
    assert_eq!(shown.shown, Shown::Statistics(1));
    assert!(shown.leave());
    assert_eq!((shown.which, shown.at, shown.shown), (1, 0, Shown::Play));
    // a match that told no statistics goes from its result to the end
    assert!(shown.leave());
    assert_eq!(shown.shown, Shown::Result);
    assert!(!shown.leave());
    // Return in play goes to the result, past half time
    let mut skipped = Playback::new(matches, Vec::new()).unwrap();
    assert!(skipped.leave());
    assert_eq!((skipped.at, skipped.shown), (3, Shown::Result));
}

/// [confirmed: `records/T250/statistics-legs-r0001.json`] a second leg's interval: the first leg's score 3 to 1 on its
/// line, rows 6 to 25.
#[test]
fn a_second_legs_line_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("runs/T640/table-r0001.json")).unwrap())
            .unwrap();
    let whole: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T250/statistics-legs-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let start = start(&exe);
    let view = View {
        names: [b"NOWHERE CITY".to_vec(), b"MADE UP TOWN".to_vec()],
        ..View::default()
    };
    let name = "interval, the statistics wait for a key";
    let state = record["states"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .unwrap();
    let page = statistics(
        &exe,
        &view,
        &table(state),
        Some([0, 0]),
        &start,
        Some(0x31),
    )
    .unwrap();
    let cells: Vec<u8> = page.0[5 * 80..].iter().flat_map(|c| [c.0, c.1]).collect();
    let digest: String = Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(Some(digest.as_str()), whole["states"][name][0].as_str());
}

/// [confirmed: listings `1998:0273`, `022B`] which weeks of which cup ties have a first leg's score.
#[test]
fn only_a_second_leg_has_a_first_legs_score() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let folder = path.parent().unwrap();
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    for (week, kind, first) in [
        (12u8, 6u8, Some(10usize)),
        (22, 7, Some(20)),
        (33, 8, Some(27)),
        (53, 8, Some(48)),
        (33, 6, None),
        (12, 3, None),
        (13, 7, None),
    ] {
        let club = 3usize;
        let mut guest =
            GuestWorld::load(world.save_bytes().to_vec(), world.league.clone()).unwrap();
        guest.set_u8(Region::State, 0, week - 1);
        guest.set_u8(
            Region::Clubs174,
            174 * (club - 1) + 3 * usize::from(week - 1),
            kind,
        );
        if let Some(first) = first {
            guest.set_u8(Region::Clubs58, 58 * (club - 1) + first - 1, 0x31);
        }
        let before = World::new(guest.to_save_bytes(), world.league.clone()).unwrap();
        assert_eq!(
            onenil_desktop::watched::first_leg(&before, club as u8),
            first.map(|_| 0x31),
            "week {week}, kind {kind}"
        );
    }
}
