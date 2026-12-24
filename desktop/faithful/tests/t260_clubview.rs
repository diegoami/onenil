//! [designed:T260] The club view of every club against the original's own routine (`tools/t260_clubview_record.py`,
//! `records/T260/clubview-r0001.json`): the whole screen with the bar on each.
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_desktop::{controller::Key, player_panel::View, teams_screen::TeamsScreen};
use onenil_season::machine::Machine;
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[test]
fn the_club_view_of_every_club_is_the_originals() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals");
        return;
    };
    let folder = path.parent().unwrap();
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    let mut bytes = world.save_bytes().to_vec();
    bytes[Region::State.offset() + 0x19] = 5;
    bytes[Region::State.offset() + 0x1A] = 100;
    let exe = Arc::new(Exe::load(&path).unwrap());
    let machine = Machine::load(exe.clone(), world.league.clone(), bytes).unwrap();
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/clubview-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut screen = TeamsScreen::open(machine, exe, 1, 1, View::Details);
    let mut wrong = Vec::new();
    let keys = record["keys"].as_array().unwrap();
    for (i, (code, want)) in keys
        .iter()
        .zip(record["screens"].as_array().unwrap())
        .enumerate()
    {
        let page = screen.page().expect("a page");
        let cells: Vec<u8> = page.0.iter().flat_map(|&(c, at)| [c, at]).collect();
        let got: String = Sha256::digest(cells)[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if got != want.as_str().unwrap() {
            wrong.push((i, screen.club()));
        }
        let key = match code.as_u64().unwrap() {
            1 => Key::Escape,
            6 => Key::Down,
            8 => Key::Right,
            9 => Key::Home,
            other => panic!("{other}"),
        };
        screen.key(key).unwrap();
    }
    assert!(
        wrong.is_empty(),
        "{} differ: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
}
