//! [designed:T200] The transfer news page against the original's own routine (`tools/t200_news_record.py`,
//! `records/T200/news-r0001.json`): the whole screen, for made-up lines on the shipped save.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::original_screen::transfer_news;
use onenil_season::{week::market::row_colour, TransferNews};
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[test]
fn the_page_is_the_originals_cell_for_cell() {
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
    for p in 1..3921usize {
        match p % 5 {
            0 => guest.set_u8(Region::Players15, 15 * p + 8, 0),
            1 | 2 => {
                guest.set_u8(Region::Players15, 15 * p + 8, 50);
                let flags = if p % 5 == 1 { 0x80 } else { 2 };
                guest.set_u8(Region::Players15, 15 * p + 0xB, flags);
            }
            _ => (),
        }
    }
    let marked = World::new(guest.to_save_bytes(), world.league.clone()).unwrap();
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T200/news-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    for case in record["cases"].as_array().unwrap() {
        let count = case["lines"].as_u64().unwrap() as usize;
        let step = case["step"].as_u64().unwrap() as usize;
        let news: Vec<TransferNews> = (0..count)
            .map(|i| {
                let player = 1 + (step * (i + 1) * 37) % 3900;
                TransferNews {
                    player: player as u16,
                    seller: ((step * (i + 1)) % 81) as u8,
                    buyer: ((step * (i + 2) * 3) % 81) as u8,
                    colour: row_colour(&guest, player),
                }
            })
            .collect();
        let page = transfer_news(&exe, &marked, &news).unwrap();
        let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
        if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{count}.bin")),
                &cells,
            )
            .unwrap();
        }
        let digest: String = Sha256::digest(&cells)[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if Some(digest.as_str()) != case["digest"].as_str() {
            differ.push(count);
        }
    }
    assert!(differ.is_empty(), "{differ:?}");
}
