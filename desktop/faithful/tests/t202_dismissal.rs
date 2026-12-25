//! [designed:T202] The dismissal's screen against the original's own routine (`01EF:291E`, F625), run as machine code by
//! `tools/t202_dismissal_record.py`: the whole screen.
use onenil_campaign::exe::Exe;
use onenil_desktop::asking::dismissed_page;
use sha2::{Digest, Sha256};

#[test]
fn the_screen_is_the_originals_cell_for_cell() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let page = dismissed_page(&Exe::load(&path).unwrap()).unwrap();
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    let digest: String = Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/dismissal-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(digest, record["screen"].as_str().unwrap());
}
