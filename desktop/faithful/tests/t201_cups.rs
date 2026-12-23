//! T201: the cup screens' first pages (`06E8:14E6`, `15E2`, `1615`; archaeology F644, F257, F216). With
//! `ONENIL_RESEARCH` (the archaeology checkout) every cell the original's routines printed on rows 1 to 24 of the made-up
//! seasons of `runs/T649/{league,fa,uefa,cwc,european}-first-r0001.json` is the same here; the clubs, the order and the
//! ties are those of `runs/T649/states.py`, rebuilt from each record's own `inputs`.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World, SAVE_SIZE},
};
use onenil_desktop::cups::first_page;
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
fn world(ties: &[serde_json::Value]) -> World {
    let mut save = vec![0u8; SAVE_SIZE];
    save[..3].copy_from_slice(b"\x19\xcb\x07");
    save[Region::State.offset() + 3] = 1;
    save[Region::State.offset() + 4] = 1;
    for k in 1..=176usize {
        save[Region::TableOrder.offset() + k - 1] = (1 + (k * 37) % 176) as u8;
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
fn every_printed_cell_of_the_first_pages_is_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let mut compared = 0;
    for (screen, page) in [
        ("league", 1),
        ("fa", 3),
        ("uefa", 5),
        ("cwc", 7),
        ("european", 9),
    ] {
        let path = root.join(format!("runs/T649/{screen}-first-r0001.json"));
        let record: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let mut ties = Vec::new();
        for state in record["states"].as_array().unwrap() {
            // a state's inputs stand on its first screen, which is page 1; a letter's page is the one after it
            if state["capture"] == 0 {
                ties = state["inputs"]["ties"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
            }
            if state["capture"] != u64::from(page != 1) {
                continue;
            }
            let drawn = first_page(&exe, &world(&ties), page).unwrap();
            for cell in state["cells"].as_array().unwrap() {
                let [row, column, code, attribute] =
                    [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
                if row == 25 {
                    continue;
                }
                assert_eq!(
                    drawn.at(row, column),
                    (code as u8, attribute as u8),
                    "{screen}: {} at {row},{column}",
                    state["name"]
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 10_000, "{compared} cells");
}
