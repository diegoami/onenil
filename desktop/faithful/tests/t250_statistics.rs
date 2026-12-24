//! T250: the statistics screens of half time and full time (`1998:045C`, archaeology F635 §4). With `ONENIL_RESEARCH`
//! every cell the original's routine printed in the made-up matches of `runs/T640/table-r0001.json` is the same here; the
//! names are those of `runs/T629/states.py`. The stored screens and tables are read from the player's own `1-0.EXE`.
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    match_view::{statistics, View},
    watched::{Match, Playback, Shown, Statistics, Step},
};
use onenil_season::watch::{MatchPlayer, MatchSide, MatchStart};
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
    let mut compared = 0;
    for state in record["states"].as_array().unwrap() {
        let page = statistics(&exe, &view, &table(state), Some([0, 0]), &start).unwrap();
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
