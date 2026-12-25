//! [designed:T202] The week's "stadium finished" notice, whole, against the original's own statement routine
//! (`tools/t202_stadium_ready_record.py`, `records/T202/stadium-r0001.json`).
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::asking;
use onenil_season::ask::Question;
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[test]
fn the_notice_is_the_originals_screen() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let folder = path.parent().unwrap();
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(&path).unwrap());
    let mut guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .unwrap()
        .with_exe(exe.clone());
    // the week counts the last week off before it says so: nothing left, the sums as the recorder's
    for (k, byte) in [20u8, 0, 0, 0].into_iter().enumerate() {
        guest.set_u8(Region::Managers, k, byte);
    }
    let fields = [
        0x06, 0x0A, 0x0E, 0x12, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x42, 0x46, 0x4A, 0x4E, 0x52, 0x56,
        0x5A,
    ];
    for (k, at) in fields.into_iter().enumerate() {
        let value = (k as i32 + 1) * 12345 - if k % 4 == 3 { 100_000 } else { 0 };
        for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
            guest.set_u8(Region::Managers, at + i, byte);
        }
    }
    let page = asking::page(&exe, &Question::StadiumReady { manager: 1 }, &guest).unwrap();
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
        std::fs::write(std::path::Path::new(&dir).join("stadium.bin"), &cells).unwrap();
    }
    let digest: String = Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/stadium-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(digest, record["screen"].as_str().unwrap());
}
