//! T250: the window's match view against a run of the original (archaeology F641, `runs/T646`): the shipped game's week 1
//! watched, at the recorded passes, turn by turn. With `ONENIL_RESEARCH`. A recorded cell is the background's, a stored
//! screen's (not compared) or a printed character and attribute. The original's outfield players are the running figure
//! (the save's style 0) where the window draws numbers [designed: owner], so for those the place and the colour are
//! compared, not the character.
use onenil_campaign::{
    exe::Exe,
    world::{League, World},
};
use onenil_desktop::{
    match_view::{draw, View},
    watched::{competition, Match},
    week::{play_world_week_watching, with_watch_match},
};
use std::path::PathBuf;

/// What a recorded cell says: the background's, a cell not to be compared, or a character and attribute.
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Background,
    Stored,
    Printed(u8, u8),
}

fn apply(screen: &mut [Cell], cells: &serde_json::Value) {
    for entry in cells.as_array().into_iter().flatten() {
        let at = entry[0].as_u64().unwrap() as usize;
        screen[at] = match (entry.get(1), entry.get(2)) {
            (None, _) => Cell::Background,
            (Some(_), None) => Cell::Stored,
            (Some(c), Some(a)) => {
                Cell::Printed(c.as_u64().unwrap() as u8, a.as_u64().unwrap() as u8)
            }
        };
    }
}

#[test]
fn the_window_draws_what_the_originals_run_drew() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let before = with_watch_match(&World::new(save, league).unwrap(), true).unwrap();
    let (_, machine, _, matches) =
        play_world_week_watching(&before, Some(Exe::load(&path).unwrap()), None).unwrap();
    let exe = Exe::load(&path).unwrap();
    let shown: &Match = &matches[0];
    let attendance = (u32::from(machine.u16(0xD6E8)) | u32::from(machine.u16(0xD6EA)) << 16) as i32;
    let label = competition(&exe, &before, shown.start.sides[1].club);

    let mut differences = std::collections::BTreeMap::<String, (usize, String)>::new();
    let mut compared = 0;
    for name in [
        "kick-off",
        "commentary",
        "loose",
        "clock",
        "keeper",
        "ball-in-air",
        "goal",
        "after-goal",
        "flag",
        "half-time",
        "second-half",
        "added",
        "full-time",
    ] {
        let file = root.join(format!("runs/T646/window-{name}-r0002.json"));
        let window: serde_json::Value =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let mut screen = vec![Cell::Background; 2000];
        apply(&mut screen, &window["screen"]);
        let mut turns = std::collections::BTreeMap::<usize, usize>::new();
        for call in window["calls"].as_array().unwrap() {
            apply(&mut screen, &call["between"]);
            if call["f"] != "DA41" {
                apply(&mut screen, &call["diff"]);
            }
            // the end of a player's turn: row 25's number
            if call["f"] != "78B7" {
                continue;
            }
            let tick = call["tick"].as_u64().unwrap() as usize;
            let turn = turns.entry(tick).or_default();
            let at = shown
                .steps
                .iter()
                .enumerate()
                .filter(|(_, step)| step.tick == tick && step.slot.is_some())
                .map(|(at, _)| at)
                .nth(*turn);
            *turn += 1;
            let Some(at) = at else {
                differences
                    .entry(format!("{name}: no step"))
                    .or_insert((0, format!("tick {tick} turn {turn}")))
                    .0 += 1;
                continue;
            };
            let view = shown.view(at, &label, attendance, 7);
            let page = draw(&exe, &view).unwrap();
            let background = draw(
                &exe,
                &View {
                    figures: Vec::new(),
                    ball: None,
                    ..view
                },
            )
            .unwrap();
            for (index, &cell) in screen.iter().enumerate() {
                let (row, column) = (index / 80 + 1, index % 80 + 1);
                let mine = page.at(row, column);
                let figure = |code: u8| (b'0'..=b'9').contains(&code);
                let same = match cell {
                    Cell::Stored => continue,
                    Cell::Background => mine == background.at(row, column),
                    Cell::Printed(code, attribute) => {
                        mine == (code, attribute)
                            || (row >= 6
                                && row < 25
                                && figure(mine.0)
                                && mine.1 == attribute
                                && code >= 0x80)
                    }
                };
                compared += 1;
                if !same {
                    let kind = match cell {
                        Cell::Background => format!("{name}: something on a background cell"),
                        _ => format!(
                            "{name}: a printed cell, row {}",
                            if row <= 6 || row == 25 { row } else { 0 }
                        ),
                    };
                    differences
                        .entry(kind)
                        .or_insert((
                            0,
                            format!(
                                "tick {tick} turn {turn} at {row},{column}: window {mine:?}, original {}",
                                match cell {
                                    Cell::Printed(c, a) => format!("({c}, {a})"),
                                    _ => format!("background {:?}", background.at(row, column)),
                                }
                            ),
                        ))
                        .0 += 1;
                }
            }
        }
    }
    for (kind, (count, first)) in &differences {
        eprintln!("{kind}: {count} cells, first {first}");
    }
    eprintln!(
        "{compared} cells compared, {} kinds of difference",
        differences.len()
    );
    assert!(differences.is_empty(), "{differences:?}");
}
