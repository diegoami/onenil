//! T202: the week's boxes as the original draws them. With `ONENIL_RESEARCH` (the archaeology checkout) every printed cell
//! of the debt notice (`runs/T653/debt-r0001.json`) and of the assistant's line (`runs/T654/message-r0001.json`) is the
//! same here; the club names are those of the records' made-up worlds. The stored rows are read from the player's `1-0.EXE`.
use onenil_campaign::exe::Exe;
use onenil_desktop::asking::{assistant_page, debt_page, dismissed_page};
use onenil_desktop::original_screen::Page;
use std::path::PathBuf;

fn record(path: &str) -> Option<serde_json::Value> {
    let root = std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from)?;
    Some(serde_json::from_slice(&std::fs::read(root.join(path)).unwrap()).unwrap())
}

fn states(record: &serde_json::Value) -> Vec<&serde_json::Value> {
    match &record["states"] {
        serde_json::Value::Array(all) => all.iter().collect(),
        other => other.as_object().unwrap().values().collect(),
    }
}

/// The printed cells of row 25 of `state` on `page`; how many were compared.
fn row_25(page: &Page, state: &serde_json::Value) -> usize {
    let mut compared = 0;
    for cell in state["cells"].as_array().into_iter().flatten() {
        let [row, column, code, attribute] =
            [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
        if row != 25 {
            continue;
        }
        assert_eq!(
            page.at(row, column),
            (code as u8, attribute as u8),
            "{} at {row},{column}",
            state["name"]
        );
        compared += 1;
    }
    compared
}

#[test]
fn the_debt_notice_prints_the_originals_cells() {
    let (Some(path), Some(record)) = (Exe::find_cached(), record("runs/T653/debt-r0001.json"))
    else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Exe::load(&path).unwrap();
    let page = debt_page(&exe, b"MADE UP TOWN").unwrap();
    // F5's print question is not built
    let compared: usize = states(&record)
        .iter()
        .filter(|s| !s["name"].as_str().unwrap().contains("F5"))
        .map(|s| row_25(&page, s))
        .sum();
    assert!(compared >= 15, "{compared} cells");
    assert!(dismissed_page(&exe).is_some());
}

#[test]
fn the_assistants_line_prints_the_originals_cells() {
    let Some(record) = record("runs/T654/message-r0001.json") else {
        eprintln!("skipped: no ONENIL_RESEARCH");
        return;
    };
    let mut compared = 0;
    for state in states(&record) {
        // the record's own text names the two clubs
        let shown: String = state["cells"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c[0].as_u64() == Some(25))
            .map(|c| c[2].as_u64().unwrap() as u8 as char)
            .collect();
        let Some((left, rest)) = shown.trim().split_once(": your assistant has joined ") else {
            continue;
        };
        let joined = rest
            .strip_suffix(" : hit any key")
            .unwrap_or_else(|| panic!("{}: {shown:?}", state["name"]));
        compared += row_25(&assistant_page(left, joined), state);
    }
    assert!(compared >= 80 * 5, "{compared} cells");
}
