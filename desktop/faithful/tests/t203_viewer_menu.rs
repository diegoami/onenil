//! [designed:T203] The past season's viewer menu against the original's own loop (`tools/t203_viewer_record.py`,
//! `records/T203/viewer-r0001.json`): the whole screen at every key, with a club and without.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::original_screen::viewer_menu;
use sha2::{Digest, Sha256};

#[test]
fn the_menu_is_the_originals_screen_at_every_key() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let folder = path.parent().unwrap();
    let shipped = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    let exe = Exe::load(&path).unwrap();
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T203/viewer-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    for (name, screens) in record["states"].as_object().unwrap() {
        let mut guest =
            GuestWorld::load(shipped.save_bytes().to_vec(), shipped.league.clone()).unwrap();
        if name != "club" {
            guest.set_u8(Region::HumanClubs, 0, 0);
            guest.set_u8(Region::State, 0x19, if name == "no club" { 0 } else { 40 });
        }
        let world = World::new(guest.to_save_bytes(), shipped.league.clone()).unwrap();
        let mut cursor = 1;
        let keys = record["keys"].as_array().unwrap();
        for (i, want) in screens.as_array().unwrap().iter().enumerate() {
            // The T203 grid record opens on the club-information panel.
            let page = viewer_menu(&exe, &world, "SAVE1", cursor, 1).unwrap();
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
                let file = format!("{}-{i}.bin", name.replace(' ', "-").replace(',', ""));
                std::fs::write(std::path::Path::new(&dir).join(file), &cells).unwrap();
            }
            let digest: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if Some(digest.as_str()) != want.as_str() {
                differ.push(format!("{name} before key {i}, row {cursor}"));
            }
            match keys.get(i).and_then(serde_json::Value::as_u64) {
                Some(5) => cursor = (cursor + 5) % 7 + 1,
                Some(6) => cursor = cursor % 7 + 1,
                Some(9) => cursor = 1,
                Some(10) => cursor = 7,
                _ => (),
            }
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
}
