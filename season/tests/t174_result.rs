//! T174: `0AB9:E679`, the result of a fixture (F196 item 4, F268 items 9-10, F223), as far as findings read it, on synthetic worlds (no original byte).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::week::blank_world;
use onenil_season::week::matchday::Fixture;
use onenil_season::week::result::{post, run, Played};
use onenil_season::{guest_rng, Inputs, Unported};

fn world() -> GuestWorld {
    blank_world()
}

fn set_entry(w: &mut GuestWorld, club: u8, week: u8, entry: [u8; 3]) {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    for (k, v) in entry.into_iter().enumerate() {
        w.set_u8(Region::Clubs174, at + k, v);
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

fn played(d086: u8, d087: u8, gate: u8) -> Played {
    Played {
        d086,
        d087,
        gate,
        d075: 0,
    }
}

/// Give a club a place (`+0x36`), a rank byte (`+0x33`) and two staff entries with ratings.
fn club(w: &mut GuestWorld, c: u8, place: u8, rank: u8, staff: [u16; 2], ratings: [u8; 2]) {
    let at = 62 * (usize::from(c) - 1);
    w.set_u8(Region::Clubs62, at + 0x36, place);
    w.set_u8(Region::Clubs62, at + 0x33, rank);
    for k in 0..2 {
        w.set_u16(Region::Clubs62, at + 0x28 + 2 * k, staff[k]);
        w.set_u8(Region::Dcc8, 4 * usize::from(staff[k]) + 2, ratings[k]);
    }
}

fn rating(w: &GuestWorld, staff: u16) -> u8 {
    w.u8(Region::Dcc8, 4 * usize::from(staff) + 2)
}

#[test]
fn the_score_byte_holds_the_listed_clubs_goals_low_and_the_opponents_high_and_the_fixture_is_marked(
) {
    let mut w = world();
    set_entry(&mut w, 3, 7, [0, 9, 0x11]);
    set_entry(&mut w, 9, 7, [0, 3, 0x20]);
    let r = post(&mut w, &fixture(3, 7), &played(3, 1, 0));
    assert!(r.is_err(), "the player-side update is unread");
    assert_eq!(w.u8(Region::Clubs58, 58 * 2 + 6), 0x13);
    assert_eq!(w.u8(Region::Clubs174, 174 * 2 + 3 * 6 + 2), 0x41);
    assert_eq!(w.u8(Region::Clubs174, 174 * 8 + 3 * 6 + 2), 0x40);
}

#[test]
fn a_closed_gate_moves_no_staff_and_keeps_no_record() {
    let mut w = world();
    set_entry(&mut w, 3, 7, [1, 9, 0x11]);
    club(&mut w, 3, 5, 10, [1, 2], [50, 60]);
    club(&mut w, 9, 6, 11, [3, 4], [70, 80]);
    let _ = post(&mut w, &fixture(3, 7), &played(4, 0, 0));
    assert_eq!(
        [rating(&w, 1), rating(&w, 2), rating(&w, 3), rating(&w, 4)],
        [50, 60, 70, 80]
    );
}

#[test]
fn the_staff_move_is_the_value_gap_over_32_toward_zero_plus_the_result_terms() {
    // values: 265B = 0xB1 - rank + 0x10 - place. Home: 177 - 10 + 16 - 5 = 178. Away: 177 - 11 + 16 - 6 = 176 (gap 2: term 0).
    let mut w = world();
    set_entry(&mut w, 3, 7, [0, 9, 0x11]);
    club(&mut w, 3, 5, 10, [1, 2], [50, 60]);
    club(&mut w, 9, 6, 11, [3, 4], [70, 80]);
    let _ = post(&mut w, &fixture(3, 7), &played(3, 1, 1));
    // a home win by 2: home +2, away -2 (the away club's defeat costs m)
    assert_eq!([rating(&w, 1), rating(&w, 2)], [52, 62]);
    assert_eq!([rating(&w, 3), rating(&w, 4)], [68, 78]);
    // a home defeat by 1: home -2, away +2
    let mut w = world();
    set_entry(&mut w, 3, 7, [0, 9, 0x11]);
    club(&mut w, 3, 5, 10, [1, 2], [50, 60]);
    club(&mut w, 9, 6, 11, [3, 4], [70, 80]);
    let _ = post(&mut w, &fixture(3, 7), &played(0, 1, 1));
    assert_eq!([rating(&w, 1), rating(&w, 2)], [48, 58]);
    assert_eq!([rating(&w, 3), rating(&w, 4)], [72, 82]);
}

#[test]
fn the_staff_ratings_clamp_to_1_and_0xb0_and_a_zero_staff_entry_is_skipped() {
    let mut w = world();
    set_entry(&mut w, 3, 7, [0, 9, 0x11]);
    club(&mut w, 3, 5, 10, [1, 0], [0xAF, 0]);
    club(&mut w, 9, 6, 11, [3, 4], [2, 1]);
    let _ = post(&mut w, &fixture(3, 7), &played(9, 0, 1));
    assert_eq!(rating(&w, 1), 0xB0);
    assert_eq!((rating(&w, 3), rating(&w, 4)), (1, 1));
}

#[test]
fn the_best_win_and_the_worst_defeat_are_recorded_when_the_gate_is_open() {
    let mut w = world();
    set_entry(&mut w, 3, 7, [0, 9, 0x11]);
    club(&mut w, 9, 6, 11, [3, 4], [70, 80]);
    w.set_u8(Region::Clubs62, 62 * 8 + 0x37, 4); // club 9's level
    let _ = post(&mut w, &fixture(3, 7), &played(4, 1, 1));
    // club 3's record at DCC0 + 0x2E 3 - 0x1A: opponent, its level, goals packed D086 + 16 D087
    let at = 46 * 3 - 0x1A;
    assert_eq!(
        [
            w.u8(Region::Clubs46, at),
            w.u8(Region::Clubs46, at + 1),
            w.u8(Region::Clubs46, at + 2)
        ],
        [9, 4, 4 + 16]
    );
    // a closed gate records nothing
    let mut w = world();
    set_entry(&mut w, 3, 7, [1, 9, 0x11]);
    let _ = post(&mut w, &fixture(3, 7), &played(4, 1, 0));
    assert_eq!(w.u8(Region::Clubs46, 46 * 3 - 0x1A + 2), 0);
}

#[test]
fn the_result_stops_at_the_unread_player_side() {
    let mut w = world();
    set_entry(&mut w, 3, 7, [0, 9, 0x11]);
    assert_eq!(
        post(&mut w, &fixture(3, 7), &played(1, 1, 1)),
        Err(Unported("1998:0F06"))
    );
    // a flagged club with `DS:D075` = 0 takes the other route
    w.set_u8(Region::Clubs62, 62 * 2 + 0x3A, 1);
    assert_eq!(
        post(&mut w, &fixture(3, 7), &played(1, 1, 1)),
        Err(Unported("1998:10CA"))
    );
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("0AB9:E679"))
    );
}
