//! [designed:T260] The squad behind Space in the new game's browser against the original's own routine
//! (`tools/t260_newsquad_record.py`, `records/T260/newsquad-r0001.json`): the whole screen at every key in the squad.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{original_screen::Page, player_panel::View, teams_screen::squad_view};
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn shipped() -> Option<(Arc<Exe>, GuestWorld)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .ok()?
        .with_exe(exe.clone());
    Some((exe, guest))
}

/// The squad's keys as the new game takes them (`new_game.rs`); `true` when it is left.
fn key(code: u64, cursor: &mut usize, panel: &mut View) -> bool {
    match code {
        1 | 2 => return true,
        5 | 9 | 11 => {
            *cursor = if code == 5 {
                (*cursor + 18) % 20 + 1
            } else {
                1
            }
        }
        6 => *cursor = *cursor % 20 + 1,
        10 | 12 => *cursor = 20,
        13 => *panel = panel.other(),
        _ => {}
    }
    false
}

#[test]
fn the_new_games_squad_is_the_originals_screen_at_every_key() {
    let Some((exe, world)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/newsquad-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    // the recorder goes Home and Down: the second club of the table's order
    let club = usize::from(world.region(Region::TableOrder)[1]);
    let players: Vec<usize> = (0..20)
        .map(|k| usize::from(world.u16(Region::Clubs62, 62 * (club - 1) + 2 * k)))
        .collect();
    let (mut cursor, mut panel) = (1, View::Details);
    let mut wrong = Vec::new();
    for name in ["first", "again"] {
        let visit = &record["visits"][name];
        for (i, (code, want)) in visit["keys"]
            .as_array()
            .unwrap()
            .iter()
            .zip(visit["screens"].as_array().unwrap())
            .enumerate()
        {
            let mut page = Page::default();
            squad_view(&mut page, &exe, &world, &players, (cursor, panel), false).expect("a page");
            let cells: Vec<u8> = page.0.iter().flat_map(|&(c, at)| [c, at]).collect();
            let got: String = Sha256::digest(cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != want.as_str().unwrap() {
                wrong.push(format!("{name} at {i} before key {code}"));
                break;
            }
            let code = code.as_u64().unwrap();
            let left = key(code, &mut cursor, &mut panel);
            assert_eq!(
                left,
                i + 1 == visit["keys"].as_array().unwrap().len(),
                "{name} at {i}"
            );
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
