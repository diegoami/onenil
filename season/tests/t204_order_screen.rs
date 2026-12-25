//! [designed:T204] The kick order's screen before a shoot-out, against the original's own routine (`0AB9:7EF0`), run by
//! `tools/t204_order_record.py` on the memory of this very match: the whole screen at every wait, the keys
//! `Down, Return, Up, Return`, then Return to the last kicker.
use onenil_campaign::{exe::Exe, guest::Region, world::League};
use onenil_season::{
    guest_rng,
    machine::Machine,
    watch::{keys, screen, At, Key},
    week::menu,
    Inputs,
};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[test]
fn the_kick_orders_screen_is_the_originals_at_every_wait() {
    let Some(dir) = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .map(|root| root.join("One-Nil96"))
    else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe.clone(), league.clone(), save).unwrap();
    let mut rng = guest_rng();
    m.world.set_u8(Region::State, 0xF2, 0);
    for _ in 1..=40 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut m.world);
    }
    m.world.set_u8(Region::State, 0xF2, 1);
    // the recorder's keys: the second of the list, then the first, then the rest as it stands (no key is Return)
    let order = [Key::Down, Key::Return, Key::Up, Key::Return]
        .into_iter()
        .chain([Key::Return; 7]);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let mut given = order;
    keys(
        move |point| {
            if point.poll.at != At::Order {
                return None;
            }
            let cells = screen().expect("the screen at the wait");
            let digest: String = Sha256::digest(&cells)[..8]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            log.lock().unwrap().push(digest);
            if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
                let n = log.lock().unwrap().len() - 1;
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("order-{n}.bin")),
                    &cells,
                )
                .unwrap();
            }
            given.next()
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    let ours = seen.lock().unwrap().clone();
    // written after the run, so that the recorder can ask for the machine's memory before there is a record
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../records/T204/order-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let theirs: Vec<&str> = record["screens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d.as_str().unwrap())
        .collect();
    assert_eq!(ours, theirs);
}
