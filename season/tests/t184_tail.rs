//! T184: the league week's random events (`0AB9:9840`, F199, F317) and the staff ratings of a result (`1998:1126`, F223).
//! Synthetic images only: no original byte.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::guest_rng;
use onenil_season::week::{league_tail, staff_ratings};
use std::sync::Arc;

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    // the level offsets `DS:0BEF[1..5]`: a test's own values (levels of 16 places)
    let exe = Exe::synthetic(&[(0xBEF, &[0, 0, 16, 32, 48, 64][..])]);
    let mut w = GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(Arc::new(exe));
    w.set_u8(Region::State, 0, 5);
    for i in 0..176usize {
        w.set_u8(Region::TableOrder, i, (i + 1) as u8);
    }
    for c in 0..176usize {
        for k in 0..11usize {
            w.set_u16(Region::Clubs62, 62 * c + 2 * k, (20 * c + k + 1) as u16);
        }
    }
    for id in 1..=3520usize {
        w.set_u8(Region::Players8, 8 * id + 1, 24);
        w.set_u8(Region::Players8, 8 * id + 5, 9);
    }
    w
}

/// F199 and F317: per league week up to 20 bookings and 10 sendings-off, so at most 30 players carry a yellow or a suspension
/// afterwards and at most 5 are injured; the booked and sent-off bits are always cleared by the card pass.
#[test]
fn a_league_weeks_events_stay_inside_the_bounds() {
    let mut w = world();
    let mut rng = guest_rng();
    league_tail::events(&mut w, &mut rng).unwrap();
    let (mut cards, mut injured) = (0, 0);
    for id in 1..=3520usize {
        let b = w.u8(Region::Players15, 15 * id + 0xB);
        assert_eq!(b & 0x30, 0, "booked and sent-off bits are cleared");
        if b & 0x88 != 0 {
            cards += 1;
        }
        if w.u8(Region::Players15, 15 * id + 0xE) != 0 {
            injured += 1;
        }
    }
    assert!((1..=30).contains(&cards), "{cards} cards");
    assert!((1..=5).contains(&injured), "{injured} injuries");
    // 35 calls of the chooser: `random(16)` each, `random(10)` for a victim, one `random(20 - hardness)` per injury
    assert!(
        (70..=75).contains(&rng.draw_count()),
        "{}",
        rng.draw_count()
    );
}

/// A club whose match is the human's (byte `+0x3A` of either record) has no victim: the chooser stops after `random(16)`.
#[test]
fn a_flagged_clubs_players_are_never_chosen() {
    let mut w = world();
    for c in 0..176usize {
        w.set_u8(Region::Clubs62, 62 * c + 0x3A, 1);
    }
    let mut rng = guest_rng();
    league_tail::events(&mut w, &mut rng).unwrap();
    assert_eq!(rng.draw_count(), 35);
    for id in 1..=3520usize {
        assert_eq!(w.u8(Region::Players15, 15 * id + 0xB), 0);
    }
}

fn staff_world(rating: u8) -> GuestWorld {
    let mut w = world();
    for c in 0..176usize {
        w.set_u8(Region::Clubs62, 62 * c + 0x33, (c + 1) as u8);
        w.set_u8(Region::Clubs62, 62 * c + 0x36, 10);
        w.set_u16(Region::Clubs62, 62 * c + 0x28, (2 * c + 1) as u16);
        w.set_u16(Region::Clubs62, 62 * c + 0x2A, (2 * c + 2) as u16);
    }
    for e in 1..=352usize {
        w.set_u8(Region::Dcc8, 4 * e + 2, rating);
    }
    w
}

fn rating(w: &GuestWorld, club: usize, k: usize) -> u8 {
    w.u8(Region::Dcc8, 4 * (2 * (club - 1) + 1 + k) + 2)
}

/// F223: the two clubs' first two staff entries move by the margin (home win: +m, away -m), clamped to 1 ..= 0xB0;
/// a draw of evenly matched clubs, or a gate of 0 (a friendly), moves nothing.
#[test]
fn a_result_moves_the_staff_and_the_clamp_holds() {
    let mut w = staff_world(100);
    staff_ratings::moves(&mut w, 40, 40 + 1, 3, 1, 1); // home wins by 2, rank 41 vs 40 (a gap of 1: no value term)
    assert_eq!((rating(&w, 40, 0), rating(&w, 40, 1)), (102, 102));
    assert_eq!((rating(&w, 41, 0), rating(&w, 41, 1)), (98, 98));
    let mut w = staff_world(100);
    staff_ratings::moves(&mut w, 40, 41, 2, 2, 1);
    assert_eq!(
        rating(&w, 40, 0),
        100,
        "a draw between neighbours moves nothing"
    );
    staff_ratings::moves(&mut w, 40, 41, 9, 0, 0);
    assert_eq!(rating(&w, 40, 0), 100, "a friendly (gate 0) moves nothing");
    let mut w = staff_world(0xB0);
    staff_ratings::moves(&mut w, 40, 41, 9, 0, 1);
    assert_eq!(rating(&w, 40, 0), 0xB0, "clamped above");
    assert_eq!(rating(&w, 41, 0), 0xB0 - 9);
    let mut w = staff_world(2);
    staff_ratings::moves(&mut w, 40, 41, 0, 9, 1);
    assert_eq!(rating(&w, 40, 0), 1, "clamped below");
}

/// F223: the value term is `trunc((v(opponent) - v(own)) / 32)`: a club 33 values below its opponent gains one more.
#[test]
fn the_value_gap_is_truncated_toward_zero_over_32() {
    let mut w = staff_world(100);
    // club 1 has rank 1, club 90 has rank 90: a gap of 89 values -> a term of 2
    staff_ratings::moves(&mut w, 90, 1, 0, 0, 1);
    assert_eq!(rating(&w, 90, 0), 100 + 2, "the weaker club gains the term");
    assert_eq!(rating(&w, 1, 0), 100 - 2);
}

/// F296: the player side. In a flagged match (`10CA`) a player's rating byte `+6` moves by the class of his offered value plus the
/// step of `0DD5`; in an ordinary one (`0F06`) by two draws and the step. Both clamp to 1 ..= 32.
#[test]
fn the_player_side_steps_the_rating_bytes() {
    use onenil_season::week::staff_ratings::MatchCells;
    let mut w = staff_world(100);
    for id in 1..=3520usize {
        w.set_u8(Region::Players15, 15 * id + 6, 12); // a step of +1 (below 0x10)
        w.set_u8(Region::Players8, 8 * id, 99); // a team that is neither side of the cells
        w.set_u8(Region::Players8, 8 * id + 7, 1);
    }
    // the home club 40 and the away club 41 hold ids 20 (c - 1) + 1 ..= 11 in their slots 1 ..= 11 (the world's own)
    w.set_u8(Region::Clubs62, 62 * 39 + 0x3A, 1); // a flagged match: 10CA
    let mut cells = MatchCells::default();
    cells.teams = [7, 8];
    // the 'other' team 99 is side 0: scores[position]; class of 80 + 0x37 - 0x37 = 80 is +1
    for position in 1..=20 {
        cells.scores[position] = 80 + 0x37;
    }
    let mut rng = guest_rng();
    staff_ratings::result(&mut w, &mut rng, &cells, 40, 41, (1, 0), 1);
    assert_eq!(rng.draw_count(), 0, "10CA draws nothing");
    let home_first = 20 * 39 + 1;
    assert_eq!(
        w.u8(Region::Players15, 15 * home_first + 6),
        12 + 1 + 1,
        "class +1, step +1"
    );
    // an ordinary match (0F06): draws, two per player of the first eleven of each club
    let mut w = staff_world(100);
    for id in 1..=3520usize {
        w.set_u8(Region::Players15, 15 * id + 6, 30);
    }
    let mut rng = guest_rng();
    staff_ratings::result(&mut w, &mut rng, &MatchCells::default(), 40, 41, (0, 0), 1);
    assert_eq!(rng.draw_count(), 2 * 2 * 11);
    for id in 20 * 39 + 1..=20 * 39 + 11 {
        let r = w.u8(Region::Players15, 15 * id + 6);
        assert!((1..=32).contains(&r), "rating {r} clamped");
    }
}

/// The cup tail `0AB9:E87A` stays `Unported` (F317 item 1): it walks the list `DS:D4FC + i` of `DS:D686` entries, runtime cells of the
/// data segment that the save does not hold; it writes no byte itself, so the stop changes nothing.
#[test]
fn the_cup_tail_stays_unported_and_changes_nothing() {
    use onenil_season::{Inputs, Unported};
    let mut w = world();
    let before = w.image().to_vec();
    let mut rng = guest_rng();
    assert_eq!(
        league_tail::run(&mut w, &mut rng, &Inputs::default()),
        Err(Unported("0AB9:E87A"))
    );
    assert_eq!(w.image(), &before[..]);
    assert_eq!(rng.draw_count(), 0);
}
