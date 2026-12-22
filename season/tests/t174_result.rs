//! T174: `0AB9:E679`, the result of a fixture (F196 item 4, F268 items 9-10, F223/F296 through T184's `1126`, T175's `1897`, T183's `2301`), on synthetic
//! machines (no original byte).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::guest_rng;
use onenil_season::machine::Machine;
use onenil_season::week::matchday::Fixture;
use onenil_season::week::result::{post, run, GATE, GOALS};
use onenil_season::{Inputs, Unported};
use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    // the squad pass's few tables (caps by `age > rating + 3`); the rest reads 0xEE
    Machine::load(
        Arc::new(Exe::synthetic(&[(0x0D72, &[32, 25])])),
        League::new(data).unwrap(),
        save,
    )
    .unwrap()
}

fn set_entry(m: &mut Machine, club: u8, week: u8, entry: [u8; 3]) {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    for (k, v) in entry.into_iter().enumerate() {
        m.world.set_u8(Region::Clubs174, at + k, v);
    }
}

fn fixture(club: u8, week: u8) -> Fixture {
    Fixture {
        index: 1,
        club,
        opponent: 0,
        week,
    }
}

/// Post the result of club 3 against 9 in week 7 with the goals `d086`, `d087`, the gate and the shown flag.
fn played(m: &mut Machine, d086: u8, d087: u8, gate: u8, shown: bool) -> Result<(), Unported> {
    let mut ds = m.ds_image();
    ds[GOALS] = d086;
    ds[GOALS + 1] = d087;
    ds[GATE] = gate;
    let r = post(
        &mut m.world,
        &mut guest_rng(),
        &mut ds,
        &fixture(3, 7),
        shown,
    );
    for at in GOALS..GOALS + 2 {
        m.set_u8(at, ds[at]);
    }
    r
}

/// Give a club a place (`+0x36`), a rank byte (`+0x33`) and two staff entries with ratings.
fn club(m: &mut Machine, c: u8, place: u8, rank: u8, staff: [u16; 2], ratings: [u8; 2]) {
    let at = 62 * (usize::from(c) - 1);
    m.world.set_u8(Region::Clubs62, at + 0x36, place);
    m.world.set_u8(Region::Clubs62, at + 0x33, rank);
    for k in 0..2 {
        m.world
            .set_u16(Region::Clubs62, at + 0x28 + 2 * k, staff[k]);
        m.world
            .set_u8(Region::Dcc8, 4 * usize::from(staff[k]) + 2, ratings[k]);
    }
}

fn rating(m: &Machine, staff: u16) -> u8 {
    m.world.u8(Region::Dcc8, 4 * usize::from(staff) + 2)
}

/// Club `c` gets fifteen players `100 c + 1 ..` (age 25, group 1, position 1, fitness 20): the squad pass's scorers need outfield players.
fn squad(m: &mut Machine, c: u8) {
    for k in 0..15usize {
        let id = 100 * u16::from(c) + k as u16 + 1;
        m.world
            .set_u16(Region::Clubs62, 62 * (usize::from(c) - 1) + 2 * k, id);
        for (i, v) in [c, 25, 25, 70, 70, 0, 1, 1].iter().enumerate() {
            m.world
                .set_u8(Region::Players8, 8 * usize::from(id) + i, *v);
        }
        m.world
            .set_u8(Region::Players15, 15 * usize::from(id) + 8, 20);
    }
}

fn world(kind: u8) -> Machine {
    let mut m = machine();
    squad(&mut m, 3);
    squad(&mut m, 9);
    set_entry(&mut m, 3, 7, [kind, 9, 0x11]);
    set_entry(&mut m, 9, 7, [kind, 3, 0x20]);
    club(&mut m, 3, 5, 10, [1, 2], [50, 60]);
    club(&mut m, 9, 6, 11, [3, 4], [70, 80]);
    m
}

#[test]
fn both_clubs_hold_a_score_byte_and_both_entries_are_marked_played() {
    let mut m = world(1);
    played(&mut m, 3, 1, 0, false).unwrap();
    // the listed club's byte: its goals low, the opponent's high; the opponent's byte is the mirror
    assert_eq!(m.world.u8(Region::Clubs58, 58 * 2 + 6), 0x13);
    assert_eq!(m.world.u8(Region::Clubs58, 58 * 8 + 6), 0x31);
    assert_eq!(m.world.u8(Region::Clubs174, 174 * 2 + 3 * 6 + 2), 0x41);
    assert_eq!(m.world.u8(Region::Clubs174, 174 * 8 + 3 * 6 + 2), 0x40);
}

#[test]
fn a_closed_gate_moves_no_staff_and_keeps_no_record() {
    let mut m = world(1);
    played(&mut m, 4, 0, 0, false).unwrap();
    assert_eq!(
        [rating(&m, 1), rating(&m, 2), rating(&m, 3), rating(&m, 4)],
        [50, 60, 70, 80]
    );
    assert_eq!(m.world.u8(Region::Clubs46, 46 * 3 - 0x1A + 2), 0);
}

#[test]
fn the_staff_move_is_the_value_gap_over_32_plus_the_result_terms() {
    // values: 265B = 0xB1 - rank + 0x10 - place. Home: 177 - 10 + 16 - 5 = 178. Away: 177 - 11 + 16 - 6 = 176 (gap 2: term 0).
    let mut m = world(0);
    played(&mut m, 3, 1, 1, false).unwrap();
    // a home win by 2: home +2, away -2
    assert_eq!([rating(&m, 1), rating(&m, 2)], [52, 62]);
    assert_eq!([rating(&m, 3), rating(&m, 4)], [68, 78]);
    let mut m = world(0);
    played(&mut m, 0, 1, 1, false).unwrap();
    // a home defeat by 1: home -2, away +2
    assert_eq!([rating(&m, 1), rating(&m, 2)], [48, 58]);
    assert_eq!([rating(&m, 3), rating(&m, 4)], [72, 82]);
}

#[test]
fn the_best_win_is_recorded_when_the_gate_is_open_for_both_clubs() {
    let mut m = world(1);
    m.world.set_u8(Region::Clubs62, 62 * 8 + 0x37, 4); // club 9's level
    played(&mut m, 4, 1, 1, false).unwrap();
    // club 3's record at DCC0 + 0x2E 3 - 0x1A: opponent, its level, goals packed D086 + 16 D087
    let at = 46 * 3 - 0x1A;
    assert_eq!(
        [
            m.world.u8(Region::Clubs46, at),
            m.world.u8(Region::Clubs46, at + 1),
            m.world.u8(Region::Clubs46, at + 2)
        ],
        [9, 4, 4 + 16]
    );
    // club 9's worst defeat (record -0x16): its opponent 3, the goals as the swapped bytes saw them (1 + 16 * 4)
    let at = 46 * 9 - 0x16;
    assert_eq!(
        [
            m.world.u8(Region::Clubs46, at),
            m.world.u8(Region::Clubs46, at + 2)
        ],
        [3, 1 + 16 * 4]
    );
}

#[test]
fn a_league_fixture_reaches_the_league_result_and_a_shown_match_the_squad_passes_with_255_goals() {
    // kind 0: `1B55:2301(week, club)` (T183) adds a played match to both clubs' league rows (`Region::Dcc0`'s 12-byte rows of `D7C6`)
    let mut m = world(0);
    let before = m.world.image().to_vec();
    played(&mut m, 2, 0, 1, true).unwrap();
    assert!(
        m.world.image() != &before[..],
        "the result changed the world"
    );
    // a kind-1 friendly does not reach the league tables: the same goals change fewer bytes
    let mut f = world(1);
    let before_f = f.world.image().to_vec();
    played(&mut f, 2, 0, 1, true).unwrap();
    let changed = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(x, y)| x != y).count();
    assert!(changed(m.world.image(), &before) > changed(f.world.image(), &before_f));
}

#[test]
fn the_step_by_itself_still_stops_at_the_routine() {
    let mut m = world(0);
    assert_eq!(
        run(&mut m.world, &mut guest_rng(), &Inputs::default()),
        Err(Unported("0AB9:E679"))
    );
}
