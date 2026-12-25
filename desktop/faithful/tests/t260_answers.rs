//! [designed:T260] The Players screen's answers of yes and its refusals against the original's own routine
//! (`tools/t260_answers_record.py`, `records/T260/answers-r0001.json`): the whole screen at every key, on the shipped
//! save and after 30 weeks. Skipped without the player's own files.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{controller::Key, squad_screen::SquadScreen};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// The shipped save, and the game after 30 weeks with Watch match off (`records/T193`, week 30).
fn states(exe: &std::path::Path) -> (World, World) {
    let folder = exe.parent().unwrap();
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    let mut bytes = world.save_bytes().to_vec();
    bytes[Region::State.offset() + 0xF2] = 0;
    let loaded = Arc::new(Exe::load(exe).unwrap());
    let mut machine = Machine::load(loaded, world.league.clone(), bytes).unwrap();
    let mut later = None;
    for _ in 1..=30 {
        let start = World::new(
            machine.world.to_save_bytes(),
            machine.world.league().clone(),
        )
        .unwrap();
        let (next, after, _) =
            onenil_desktop::week::play_world_week(&start, Exe::load(exe).ok(), Some(&machine))
                .unwrap();
        machine = after;
        later = Some(next);
    }
    let later = later.unwrap();
    let got: String = Sha256::digest(later.save_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(got.starts_with("a32cbb3786374296"), "week 30 is {got}");
    (world, later)
}

/// The recorder's `changed`.
fn changed(world: &World, change: &str) -> Vec<u8> {
    let mut b = world.save_bytes().to_vec();
    let own = usize::from(b[Region::HumanClubs.offset()]);
    let base = Region::Clubs62.offset() + 62 * (own - 1);
    let squad: Vec<usize> = (0..20)
        .map(|k| usize::from(u16::from_le_bytes([b[base + 2 * k], b[base + 2 * k + 1]])))
        .filter(|&p| p != 0)
        .collect();
    let status = |p: usize| Region::Players15.offset() + 15 * p + 0x0D;
    if change == "poor" || change == "listed" {
        let at = Region::Managers.offset() + 0x52;
        b[at..at + 4].copy_from_slice(&(-5_000_000_i32).to_le_bytes());
    }
    match change {
        "listed" => squad.iter().for_each(|&p| b[status(p)] = 2),
        "trialists" => squad.iter().take(11).for_each(|&p| b[status(p)] = 3),
        "full" => {
            let first = (squad[0] as u16).to_le_bytes();
            let list = Region::State.offset() + 0x28 + 0x30;
            for k in 0..20 {
                if b[base + 2 * k..base + 2 * k + 2] == [0, 0] {
                    b[base + 2 * k..base + 2 * k + 2].copy_from_slice(&first);
                }
                b[list + 2 * k..list + 2 * k + 2].copy_from_slice(&first);
            }
        }
        _ => {}
    }
    b
}

fn key(code: u64) -> Key {
    match code {
        1 => Key::Escape,
        2 => Key::Enter,
        6 => Key::Down,
        32 => Key::Space,
        other => Key::Char(char::from(other as u8)),
    }
}

#[test]
fn the_answers_and_refusals_are_the_originals_screens_at_every_key() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let exe = Arc::new(Exe::load(&path).unwrap());
    let (shipped, later) = states(&path);
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/answers-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for (name, visit) in record["visits"].as_object().unwrap() {
        let world = match visit["state"].as_str().unwrap() {
            "later" => &later,
            _ => &shipped,
        };
        let bytes = changed(world, visit["change"].as_str().unwrap());
        let machine = Machine::load(exe.clone(), world.league.clone(), bytes).unwrap();
        let mut screen = SquadScreen::open(machine, exe.clone()).unwrap();
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            let page = screen.page().expect("a page");
            let cells: Vec<u8> = page.0.iter().flat_map(|&(c, at)| [c, at]).collect();
            let got: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != want.as_str().unwrap() {
                if let Some(dir) = std::env::var_os("ONENIL_T260_SHOW") {
                    let file = std::path::Path::new(&dir).join(format!("mine-{name}"));
                    std::fs::write(file, cells).unwrap();
                }
                wrong.push(format!(
                    "{name} at {i} before key {code}: {}",
                    screen.message
                ));
                break;
            }
            screen.key(key(code.as_u64().unwrap())).unwrap();
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
