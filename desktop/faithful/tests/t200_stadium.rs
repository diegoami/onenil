//! T200: the stadium work and the purchase on the cash-flow screen (`1B55:2DB9`, `2B43`; archaeology F643). With
//! `ONENIL_RESEARCH` every cell the original printed at every key of the made-up records of
//! `runs/T648/screens-r0001.json` (F5's print question aside, not built) is the same here; the worlds are those of
//! `runs/T648/states.py`, and what is left in the record and the ground too.
use onenil_campaign::{exe::Exe, guest::GuestWorld, guest::Region};
use onenil_desktop::cashflow::{self, Row};
use onenil_desktop::original_screen::{statement_page, Statement};
use onenil_season::week::{blank_world, finance::overdraft_facility};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Arc};

/// `states.FIELDS`: the finance record's fields, name, offset, whether a word.
const FIELDS: [(&str, usize, bool); 25] = [
    ("seats", 0x00, true),
    ("work", 0x02, true),
    ("staff", 0x04, true),
    ("tv", 0x06, false),
    ("radio", 0x0A, false),
    ("sponsor", 0x0E, false),
    ("handout", 0x12, false),
    ("sundries", 0x16, false),
    ("gate_new", 0x1A, false),
    ("gate", 0x1E, false),
    ("prize_new", 0x22, false),
    ("prize", 0x26, false),
    ("sold_new", 0x2A, false),
    ("sold", 0x2E, false),
    ("bought_new", 0x32, false),
    ("bought", 0x36, false),
    ("contracts_new", 0x3A, false),
    ("contracts", 0x3E, false),
    ("interest", 0x42, false),
    ("ground", 0x46, false),
    ("salaries", 0x4A, false),
    ("bonuses", 0x4E, false),
    ("funds", 0x52, false),
    ("total_in", 0x56, false),
    ("total_out", 0x5A, false),
];
/// `states.ORDINARY`.
const ORDINARY: [(&str, i64); 18] = [
    ("gate", 184250),
    ("prize", 12000),
    ("tv", 10000),
    ("radio", 1000),
    ("sold", 250000),
    ("sponsor", 38000),
    ("handout", 5000),
    ("total_in", 500250),
    ("salaries", 55670),
    ("bonuses", 11134),
    ("staff", 9500),
    ("ground", 4200),
    ("bought", 370000),
    ("contracts", 37000),
    ("interest", 3),
    ("sundries", 1234),
    ("total_out", 488741),
    ("funds", 382027),
];
/// The statement's printed rows in the screen's order.
const ROWS: [&str; 17] = [
    "gate",
    "prize",
    "tv",
    "radio",
    "sold",
    "sponsor",
    "handout",
    "total_in",
    "salaries",
    "bonuses",
    "staff",
    "ground",
    "bought",
    "contracts",
    "interest",
    "sundries",
    "total_out",
];

fn at(name: &str) -> (usize, bool) {
    let (_, offset, word) = FIELDS.iter().find(|f| f.0 == name).unwrap();
    (*offset, *word)
}

fn read(world: &GuestWorld, name: &str) -> i64 {
    match at(name) {
        (offset, true) => i64::from(world.u16(Region::Managers, offset)),
        (offset, false) => i64::from(world.i32(Region::Managers, offset)),
    }
}

fn write(world: &mut GuestWorld, name: &str, value: i64) {
    match at(name) {
        (offset, true) => world.set_u16(Region::Managers, offset, value as u16),
        (offset, false) => world.set_i32(Region::Managers, offset, value as i32),
    }
}

/// `states.world` for manager 1 of club 3.
fn world(exe: &Arc<Exe>, spec: &serde_json::Value) -> GuestWorld {
    let byte = |key: &str, default: u64| spec[key].as_u64().unwrap_or(default) as u8;
    let mut w = blank_world().with_exe(exe.clone());
    w.set_u8(Region::HumanClubs, 0, 3);
    w.set_u8(Region::State, 4, 1);
    w.set_u16(Region::Clubs62, 62 * 2, 3);
    w.set_u16(Region::Clubs62, 62 * 2 + 0x30, 2);
    w.set_u8(Region::Clubs62, 62 * 2 + 0x33, byte("standing", 100));
    w.set_u8(Region::Clubs62, 62 * 2 + 0x36, byte("youth", 0));
    w.set_u8(Region::Clubs62, 62 * 2 + 0x37, byte("level", 2));
    w.set_u8(Region::Players8, 8 * 3 + 5, byte("default_youth", 60));
    w.set_u8(Region::D9e6, 2, byte("capacity", 40));
    w.set_u8(Region::Dcc8, 4 * 2 + 2, byte("staff_byte", 50));
    match spec["fields"].as_object() {
        Some(fields) => {
            for (name, value) in fields {
                write(&mut w, name, value.as_i64().unwrap());
            }
        }
        None => {
            for (name, value) in ORDINARY {
                write(&mut w, name, value);
            }
        }
    }
    w
}

#[test]
fn every_printed_cell_and_every_byte_left_are_the_originals() {
    let (Some(path), Some(root)) = (
        Exe::find_cached(),
        std::env::var_os("ONENIL_RESEARCH").map(PathBuf::from),
    ) else {
        eprintln!("skipped: no 1-0.EXE or no ONENIL_RESEARCH");
        return;
    };
    let exe = Arc::new(Exe::load(&path).unwrap());
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("runs/T648/screens-r0001.json")).unwrap())
            .unwrap();
    let whole: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T200/statement-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let (mut states, mut compared) = (0, 0);
    for (name, state) in record["states"].as_object().unwrap() {
        let spec = &state["world"];
        let keys: Vec<u8> = state["keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k.as_u64().unwrap() as u8)
            .collect();
        // manager 1 with a club; F5 (CDh) asks to print, which is not built
        let ours = spec["manager"].as_u64().unwrap_or(1) == 1
            && spec["club"].as_u64().unwrap_or(3) == 3
            && spec["name"].as_str().is_none()
            && !keys.contains(&0xCD);
        if !ours {
            continue;
        }
        let mut w = world(&exe, spec);
        let mut rows = [0; 17];
        for (row, field) in rows.iter_mut().zip(ROWS) {
            *row = read(&w, field) as i32;
        }
        let statement = statement_page(
            &exe,
            &Statement {
                club: b"INVENTED TOWN".to_vec(),
                rows,
                funds: read(&w, "funds") as i32,
                overdraft: overdraft_facility(&w, 3),
            },
        )
        .unwrap();
        let mut reads = 0;
        let mut row: Option<Row> = None;
        let mut leftscreen = false;
        for read_ in state["reads"].as_array().unwrap() {
            assert!(
                !leftscreen,
                "{name}: a key is read after the screen is left"
            );
            let mut page = statement.clone();
            if let Some(row) = row {
                cashflow::draw(&mut page, &exe, row, (b'J', b"JO INVENT")).unwrap();
            }
            // the whole screen, stored cells and blanks included (`records/T200/statement-r0001.json`)
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            let digest: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(
                Some(digest.as_str()),
                whole["states"][name.as_str()][reads].as_str(),
                "{name}: the whole screen at read {reads}"
            );
            reads += 1;
            let screen = read_["screen"].as_u64().unwrap() as usize;
            for cell in record["screens"][screen]["cells"].as_array().unwrap() {
                let [r, c, code, attribute] =
                    [0, 1, 2, 3].map(|i| cell[i].as_u64().unwrap() as usize);
                assert_eq!(
                    page.at(r, c),
                    (code as u8, attribute as u8),
                    "{name}, before key {} at {r},{c}",
                    read_["key"]
                );
                compared += 1;
            }
            let Some(key) = read_["key"].as_u64() else {
                break;
            };
            let key = key as u8;
            row = match row {
                None => cashflow::left(&mut w, 1, key),
                Some(row) => cashflow::key(&mut w, 1, row, key),
            };
            leftscreen = row.is_none();
        }
        assert_eq!(
            leftscreen,
            state["returned"].as_bool().unwrap(),
            "{name}: left"
        );
        for (field, value) in state["left"]["fields"].as_object().unwrap() {
            assert_eq!(read(&w, field), value.as_i64().unwrap(), "{name}: {field}");
        }
        assert_eq!(
            u64::from(w.u8(Region::D9e6, 2)),
            state["left"]["capacity"].as_u64().unwrap(),
            "{name}: the ground"
        );
        states += 1;
    }
    assert!(states >= 50 && compared > 12_000, "{states} {compared}");
}
