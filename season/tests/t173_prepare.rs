//! T173: `0AB9:E5EF`, the preparation of a listed fixture (F161 item 1, F156 item 4), on the machine. Synthetic worlds: no original
//! byte (the data segment is a synthetic one: the cells E5EF writes are the machine's own).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::matchday::Fixture;
use onenil_season::week::prepare::{prepare, run, CLUB, D086, GATE, HOME, OPPONENT};
use onenil_season::{guest_rng, Inputs, Unported};
use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    Machine::load(
        Arc::new(Exe::synthetic(&[])),
        League::new(data).unwrap(),
        save,
    )
    .unwrap()
}

fn fixture(club: u8, opponent: u8, week: u8) -> Fixture {
    Fixture {
        index: 1,
        club,
        opponent,
        week,
    }
}

fn set_entry(m: &mut Machine, club: u8, week: u8, entry: [u8; 3]) {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    for (k, v) in entry.into_iter().enumerate() {
        m.world.set_u8(Region::Clubs174, at + k, v);
    }
}

#[test]
fn the_gate_is_closed_for_friendlies_and_the_testimonial_and_open_otherwise() {
    for (kind, gate) in [
        (0u8, 1u8),
        (1, 0),
        (2, 0),
        (3, 1),
        (4, 1),
        (6, 1),
        (8, 1),
        (9, 0),
        (10, 1),
    ] {
        let mut m = machine();
        set_entry(&mut m, 7, 12, [kind, 9, 1]);
        let p = prepare(&mut m, &fixture(7, 9, 12), true);
        assert_eq!((p.gate, m.u8(GATE)), (gate, gate), "kind {kind}");
    }
}

#[test]
fn the_preparation_leaves_the_club_the_opponent_the_venue_and_clears_d086() {
    let mut m = machine();
    m.set_u16(D086, 0xBEEF);
    set_entry(&mut m, 130, 5, [0, 44, 0x11]);
    prepare(&mut m, &fixture(130, 44, 5), false);
    assert_eq!(
        (m.u16(D086), m.u16(CLUB), m.u16(OPPONENT), m.u8(HOME)),
        (0, 130, 44, 1)
    );
    // the venue nibble: only 1 is home; the status nibble does not count
    for (venue, home) in [(0u8, 0u8), (1, 1), (2, 0), (0x10, 0), (0x21, 1), (0xF1, 1)] {
        set_entry(&mut m, 130, 5, [0, 44, venue]);
        prepare(&mut m, &fixture(130, 44, 5), false);
        assert_eq!(m.u8(HOME), home, "byte {venue:#x}");
    }
}

#[test]
fn the_caller_frame_byte_is_the_shown_flag() {
    let mut m = machine();
    set_entry(&mut m, 1, 1, [0, 2, 1]);
    assert_eq!(prepare(&mut m, &fixture(1, 2, 1), true).shown, 1);
    assert_eq!(prepare(&mut m, &fixture(1, 2, 1), false).shown, 0);
}

#[test]
fn the_pipeline_step_by_itself_still_stops_at_the_routine() {
    let mut w = machine().world;
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("0AB9:E5EF"))
    );
}

/// With the machine's hooks the week gets past `E5EF`: the shipped save's week 1 now runs the shown match's prologue (T174) and stops at `0AB9:D5D6`, the first callee of `164F` no finding reads whole.
/// Reads the player's own files from `.cache` and skips without them (rule 14).
#[test]
fn the_machines_week_one_gets_past_the_preparation() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache/One-Nil96");
    let (Ok(save), Ok(exe)) = (
        std::fs::read(root.join("SAVE1.1-0")),
        Exe::load(root.join("1-0.EXE")),
    ) else {
        eprintln!("skipped: no originals under .cache (rule 14)");
        return;
    };
    let mut files: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
        .collect();
    files.sort();
    let league = files
        .iter()
        .map(|f| std::fs::read(f).unwrap())
        .find(|d| d[..3] == save[..3])
        .expect("the league file the save names");
    let mut m = Machine::load(Arc::new(exe), League::new(league).unwrap(), save).unwrap();
    assert_eq!(
        m.advance(&mut guest_rng(), &Inputs::default()),
        Err(Unported("0AB9:D5D6"))
    );
    assert_eq!(m.u8(GATE), 0, "week 1 is a friendly: the gate is closed");
}
