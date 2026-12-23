//! T200: the weekly statement (`1B55:38EF`, archaeology F643). With `ONENIL_RESEARCH` (the archaeology checkout) every
//! cell the original's routine printed for the made-up records of `runs/T648/screens-r0001.json` is the same here; the
//! records are those of `runs/T648/states.py`. After its first week the shipped game shows the original's captured screen
//! (`runs/T49/session-r0002/step-0013.json`, by digest).
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_desktop::original_screen::{character, statement, statement_page, Page, Statement};
use onenil_season::{guest_rng, machine::Machine, Inputs};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

/// The printed rows in the screen's order, then the funds: `states.ORDINARY`.
const ORDINARY: [i32; 18] = [
    184250, 12000, 10000, 1000, 250000, 38000, 5000, 500250, 55670, 11134, 9500, 4200, 370000,
    37000, 3, 1234, 488741, 382027,
];
/// `states.PRINTED_FIELDS` is this order; `states.widths` gives each the next of these.
const WIDTHS: [i32; 10] = [
    7, 42, 999, 1000, 54321, 100000, 1234567, 10000000, 987654321, 2000000000,
];

/// The staff salaries are a word, read unsigned.
fn shown(values: [i32; 18]) -> Statement {
    let mut rows = [0; 17];
    rows.copy_from_slice(&values[..17]);
    rows[10] = i32::from(rows[10] as u16);
    Statement {
        club: b"INVENTED TOWN".to_vec(),
        rows,
        funds: values[17],
        // [the states' defaults] `35F5`: half of 0xB1 - 100 + 0x10 - 60 + 50, times twenty thousand
        overdraft: 41 * 20000,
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
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("runs/T648/screens-r0001.json")).unwrap())
            .unwrap();
    let widths = |sign: i32| std::array::from_fn(|k| sign * WIDTHS[k % WIDTHS.len()]);
    let cases: [(&str, [i32; 18]); 7] = [
        ("the ordinary statement", ORDINARY),
        ("every number 0", [0; 18]),
        ("every number -1", [-1; 18]),
        ("one number of each width", widths(1)),
        ("one negative number of each width", widths(-1)),
        ("every number at the top of 32 bits", [i32::MAX; 18]),
        ("every number at the bottom of 32 bits", [i32::MIN; 18]),
    ];
    let mut compared = 0;
    for (name, values) in cases {
        let state = &record["states"][name];
        let screen = state["reads"][0]["screen"].as_u64().unwrap() as usize;
        let page = statement_page(&exe, &shown(values)).unwrap();
        for cell in record["screens"][screen]["cells"].as_array().unwrap() {
            let [row, column, code, attribute] =
                [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
            assert_eq!(
                page.at(row, column),
                (code as u8, attribute as u8),
                "{name} at {row},{column}"
            );
            compared += 1;
        }
    }
    assert!(compared > 700, "{compared} cells");
}

fn text(page: &Page) -> String {
    (1..=25)
        .map(|row| {
            (1..=80)
                .map(|c| match page.at(row, c).0 {
                    0 => ' ',
                    code => character(code),
                })
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn week_one_is_the_captured_statement() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let exe = std::sync::Arc::new(Exe::load(&path).unwrap());
    let mut machine = Machine::load(exe.clone(), league.clone(), save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    machine
        .advance(&mut guest_rng(), &Inputs::default())
        .unwrap();
    onenil_season::week::menu::return_to_menu(&mut machine.world);
    let world = World::new(machine.world.to_save_bytes(), league).unwrap();
    let shown = text(&statement(&exe, &world).unwrap());
    assert_eq!(
        format!("{:x}", Sha256::digest(shown.as_bytes())),
        "83b30b9289596c42a732898e0be722261b8184527575becdea4be52bfc300ced",
        "{shown}"
    );
}
