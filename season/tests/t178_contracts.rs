//! T178: the computer clubs' contracts and the week's sale list (F193). Synthetic squads and tables: no original byte.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::contracts::{listed_this_week, run, too_good, weekly_pass, LIST_MAX};
use onenil_season::week::new_players::diff_tables;
use onenil_season::{Inputs, Unported};

/// club 1 (computer), `n` players with ids 1..=n, in the table order's first place
fn world(n: usize, week: u8) -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 0, week);
    w.set_u8(Region::TableOrder, 0, 1);
    w.set_u8(Region::Clubs62, 0x32, 17);
    w.set_u8(Region::Clubs62, 0x33, 100);
    for k in 0..n {
        let id = k + 1;
        w.set_u16(Region::Clubs62, 2 * k, id as u16);
        w.set_u8(Region::Players8, 8 * id + 1, 30); // age
        w.set_u8(Region::Players8, 8 * id + 2, 25); // r
        w.set_u8(Region::Players8, 8 * id + 4, 100); // rating: not too good at rank 100
        w.set_u8(Region::Players15, 15 * id + 0xC, 10);
        w.set_u8(Region::Players15, 15 * id + 8, 20);
    }
    w
}

fn pass(w: &mut GuestWorld) -> Vec<u16> {
    weekly_pass(
        w,
        &mut guest_rng(),
        &diff_tables(),
        &mut |_, _, _, _| Ok(()),
    )
    .unwrap()
}

fn c(w: &GuestWorld, id: usize) -> u8 {
    w.u8(Region::Players15, 15 * id + 0xC)
}

/// [confirmed: F193 item 3] a contract above 0 falls by one a week; 0 stays 0.
#[test]
fn the_contracts_fall_by_one_and_zero_stays() {
    let mut w = world(3, 7);
    w.set_u8(Region::Players15, 15 * 2 + 0xC, 0);
    w.set_u8(Region::Players15, 15 * 3 + 0xC, 255);
    pass(&mut w);
    assert_eq!((c(&w, 1), c(&w, 2), c(&w, 3)), (9, 0, 254));
}

/// [confirmed: F193 item 3] a marked player is listed in the weeks whose parity is that of his byte +5 (and only with fitness above 0).
#[test]
fn a_marked_player_is_listed_on_alternate_weeks() {
    for (week, byte5, listed) in [(5u8, 3u8, true), (5, 4, false), (6, 4, true), (6, 3, false)] {
        let mut w = world(2, week);
        w.set_u8(Region::Players15, 15 + 0xD, 2);
        w.set_u8(Region::Players8, 8 + 5, byte5);
        assert_eq!(
            pass(&mut w).contains(&1),
            listed,
            "week {week} byte5 {byte5}"
        );
        // never an unmarked one
        assert!(!pass(&mut w).contains(&2));
    }
    assert!(!listed_this_week(5, 3, 2, 0), "fitness 0 is not listed");
    assert!(
        !listed_this_week(5, 3, 2, 0xF0),
        "fitness is signed: -16 is not listed"
    );
    assert!(!listed_this_week(5, 3, 1, 20), "only the mark 2");
}

/// [confirmed: F193 item 3] the list is capped at 400.
#[test]
fn the_list_holds_at_most_400() {
    let mut w = world(20, 5);
    for club in 2..=30usize {
        w.set_u8(Region::TableOrder, club - 1, club as u8);
        for k in 0..20 {
            let id = 20 * (club - 1) + k + 1;
            w.set_u16(Region::Clubs62, 62 * (club - 1) + 2 * k, id as u16);
            w.set_u8(Region::Players15, 15 * id + 0xD, 2);
            w.set_u8(Region::Players15, 15 * id + 8, 20);
            w.set_u8(Region::Players8, 8 * id + 5, 1);
            w.set_u8(Region::Players15, 15 * id + 0xC, 50);
        }
    }
    for id in 1..=20usize {
        w.set_u8(Region::Players15, 15 * id + 0xD, 2);
        w.set_u8(Region::Players8, 8 * id + 5, 1);
    }
    let list = pass(&mut w);
    assert_eq!(list.len(), LIST_MAX);
}

/// [confirmed: F193 item 3-4] a contract that ends: a player too good for the club is marked and keeps contract 0.
#[test]
fn a_contract_that_ends_marks_a_player_too_good_for_the_club() {
    assert!(too_good(174, 100));
    assert!(!too_good(173, 100));
    let mut w = world(1, 7);
    w.set_u8(Region::Players15, 15 + 0xC, 1);
    w.set_u8(Region::Players8, 8 + 4, 174);
    pass(&mut w);
    assert_eq!((c(&w, 1), w.u8(Region::Players15, 15 + 0xD)), (0, 2));
}

/// [confirmed: F193 item 3, F187 item 9] otherwise the contract is renewed by `6557`: a new term, no mark, the rating copied.
/// With a draw that is not 1 in 17 the player stays; over many seeds both outcomes occur, the rate near 1 in 17.
#[test]
fn a_contract_that_ends_is_renewed_or_the_draw_marks_him() {
    let t = diff_tables();
    let (mut marked, mut renewed) = (0, 0);
    for seed in 0..1700u16 {
        let mut w = world(1, 7);
        w.set_u8(Region::Players15, 15 + 0xC, 1);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        weekly_pass(&mut w, &mut rng, &t, &mut |_, _, _, _| Ok(())).unwrap();
        if w.u8(Region::Players15, 15 + 0xD) == 2 {
            marked += 1;
            assert_eq!(c(&w, 1), 0);
        } else {
            renewed += 1;
            // age 30 > r + 2 = 27: the fixed second term, no further draw; the rating copied to p15[9]
            assert_eq!(c(&w, 1), t.term[1]);
            assert_eq!(w.u8(Region::Players15, 15 + 9), 100);
        }
    }
    assert_eq!(marked + renewed, 1700);
    assert!((60..=140).contains(&marked), "about 1 in 17: {marked}");
}

/// [confirmed: F193 item 1-2] a human manager's club is skipped; his branch is the hook (T191).
#[test]
fn a_human_club_is_skipped_and_its_branch_is_the_hook() {
    let mut w = world(2, 7);
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    let mut called = Vec::new();
    weekly_pass(
        &mut w,
        &mut guest_rng(),
        &diff_tables(),
        &mut |_, _, m, _| {
            called.push(m);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(called, vec![1]);
    assert_eq!(
        c(&w, 1),
        10,
        "the human club's contracts are not counted down here"
    );
}

/// [designed: T178] the step stops at the human branch (T191) until it is wired, and at the tables without an executable.
#[test]
fn the_step_stops_at_the_human_branch_and_the_tables() {
    let mut w = world(1, 7);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("DS:1313 (no 1-0.EXE attached)"))
    );
}
