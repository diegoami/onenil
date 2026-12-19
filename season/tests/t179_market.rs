//! T179: the computer clubs' market (F190, F191, F192). Synthetic worlds and tables: no original byte.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::market::{
    arrive, attempts, best_records, buyer, diff_tables, displace, run, sell, transfer, LeagueBytes,
};
use onenil_season::week::new_players::diff_tables as player_tables;
use onenil_season::{Inputs, Unported};

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

fn league() -> LeagueBytes {
    LeagueBytes {
        country: vec![1; 176],
        nationality: vec![1; 3921],
        formation: vec![1; 176],
    }
}

/// the player 1 of club 1, a position-5 outfield player rated 100; every other club has rank 100 (the window centre 0xB1 - 100 + 0x50 = 157: rating 157)
fn world() -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::HumanClubs, 0, 2);
    w.set_u8(Region::Players8, 8, 1);
    w.set_u8(Region::Players8, 8 + 4, 157);
    w.set_u8(Region::Players8, 8 + 7, 5);
    for c in 1..=176usize {
        w.set_u8(Region::Clubs62, rec(c, 0x37), 1);
        w.set_u8(Region::Clubs62, rec(c, 0x32), 15);
        w.set_u8(Region::Clubs62, rec(c, 0x33), 100);
    }
    w
}

/// the candidate club of the first draw of a seed
fn candidate(seed: u16) -> usize {
    let mut w = world();
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    usize::from(rng.draw(w.image_mut(), 0xB0, "t"))
}

fn try_buy(w: &mut GuestWorld, l: &LeagueBytes, seed: u16) -> usize {
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    buyer(w, &mut rng, &diff_tables(), &player_tables(), l, 1)
}

/// find a seed whose candidate is a club that is neither the player's (1) nor the human one (2)
fn seed_for_candidate() -> (u16, usize) {
    (0..200u16)
        .map(|s| (s, candidate(s)))
        .find(|&(_, c)| c > 2)
        .unwrap()
}

/// [confirmed: F190 item 2] a candidate that is the player's own club or the human club is no buyer.
#[test]
fn the_own_club_and_the_human_club_never_buy() {
    let l = league();
    for seed in 0..200u16 {
        let c = candidate(seed);
        if c <= 2 {
            assert_eq!(try_buy(&mut world(), &l, seed), 0, "candidate {c}");
        }
    }
}

/// [confirmed: F190 items 3-7, runs/T193 B1-B4] each of the five tests refuses: room (`>=`), rating window, formation row, quota.
#[test]
fn the_buyer_tests_refuse_each_in_turn() {
    let l = league();
    let (seed, c) = seed_for_candidate();
    assert_eq!(try_buy(&mut world(), &l, seed), c, "all five pass");
    // B1 the room: capacity of level 1 is 17: a squad of 17 still buys, 18 does not
    let mut w = world();
    w.set_u8(Region::Clubs62, rec(c, 0x32), 17);
    assert_eq!(
        try_buy(&mut w, &l, seed),
        c,
        "a club at capacity still buys"
    );
    w.set_u8(Region::Clubs62, rec(c, 0x32), 18);
    assert_eq!(try_buy(&mut w, &l, seed), 0);
    // B2 the window: |0xB1 - rank - (rating - 0x50)| < 12
    for (rating, buys) in [
        (157u8, true),
        (168, true),
        (169, false),
        (146, true),
        (145, false),
    ] {
        let mut w = world();
        w.set_u8(Region::Players8, 8 + 4, rating);
        assert_eq!(try_buy(&mut w, &l, seed) != 0, buys, "rating {rating}");
    }
    // B3 the position must be in the buyer's formation row (13 bytes)
    let mut w = world();
    w.set_u8(Region::Players8, 8 + 7, 99);
    assert_eq!(try_buy(&mut w, &l, seed), 0);
    // B4 the position quota: strict
    let t = diff_tables();
    let quota = usize::from(t.quota[5]);
    let mut w = world();
    for k in 0..quota {
        let id = 500 + k;
        w.set_u16(Region::Clubs62, rec(c, 2 * k), id as u16);
        w.set_u8(Region::Players8, 8 * id + 7, 5);
    }
    w.set_u8(Region::Clubs62, rec(c, 0x32), quota as u8);
    assert_eq!(try_buy(&mut w, &l, seed), 0, "the quota is met");
    w.set_u8(Region::Clubs62, rec(c, 0x32), (quota - 1) as u8);
    assert_eq!(try_buy(&mut w, &l, seed), c, "one below the quota");
}

/// [confirmed: F190 item 5] the country test passes by the clubs' country, the nationality, or one draw in ten.
#[test]
fn the_country_test() {
    let (seed, c) = seed_for_candidate();
    let mut l = league();
    for k in 1..176 {
        l.country[k] = 2; // every buyer's country differs from the seller's (club 1)
    }
    let _ = c;
    l.nationality[1] = 2; // but the player's nationality is the buyer's
    assert_eq!(try_buy(&mut world(), &l, seed), c);
    l.nationality[1] = 3; // now neither: only the 1-in-10 draw
    let hits = (0..2000u16)
        .filter(|&s| try_buy(&mut world(), &l, s) != 0)
        .count();
    assert!(
        hits > 0 && hits < 2000 / 4,
        "about one in ten of the candidates that pass the rest: {hits}"
    );
}

/// [confirmed: F190 item 1] the attempts: nine for the human club's player, one, or two in the weeks below 5.
#[test]
fn the_attempts() {
    let t = diff_tables();
    assert_eq!(
        (
            attempts(&t, true, 20),
            attempts(&t, false, 20),
            attempts(&t, false, 3),
            attempts(&t, false, 4)
        ),
        (9, 1, 2, 2)
    );
    assert_eq!(attempts(&t, false, 5), 1);
}

/// [confirmed: F191 item 1] the three best-player records rise strictly; a goalkeeper takes only the games.
#[test]
fn the_best_player_records_rise_strictly() {
    let mut w = world();
    let base = 0;
    w.set_u16(Region::Players15, 15 * 3, 40); // games
    w.set_u16(Region::Players15, 15 * 3 + 2, 7);
    w.set_u8(Region::Players8, 8 * 3 + 5, 9);
    w.set_u8(Region::Players8, 8 * 3 + 7, 5);
    best_records(&mut w, 3, 1);
    let at = |w: &GuestWorld, e: usize| {
        (
            w.u16(Region::Clubs46, base + e),
            w.u16(Region::Clubs46, base + e + 2),
        )
    };
    assert_eq!(
        (at(&w, 0x28), at(&w, 0x1C), at(&w, 0x22)),
        ((3, 40), (3, 9), (3, 7))
    );
    // an equal value does not replace; a goalkeeper (position 0) leaves the +0x1C and +0x22 entries alone
    w.set_u16(Region::Players15, 15 * 4, 40);
    w.set_u16(Region::Players15, 15 * 4 + 2, 70);
    w.set_u8(Region::Players8, 8 * 4 + 5, 99);
    best_records(&mut w, 4, 1);
    assert_eq!(
        (at(&w, 0x28), at(&w, 0x1C), at(&w, 0x22)),
        ((3, 40), (3, 9), (3, 7))
    );
    w.set_u16(Region::Players15, 15 * 5, 41);
    w.set_u16(Region::Players15, 15 * 5 + 2, 70);
    best_records(&mut w, 5, 1);
    assert_eq!(
        (at(&w, 0x28), at(&w, 0x1C), at(&w, 0x22)),
        ((5, 41), (3, 9), (3, 7)),
        "a goalkeeper: games only"
    );
}

/// [confirmed: F192 items 3, 5] the arrival takes the slot after the last, zeroes the value words; the displaced teammate is marked.
#[test]
fn the_arrival_and_the_displaced_teammate() {
    let mut w = world();
    for k in 0..3 {
        let id = 600 + k;
        w.set_u16(Region::Clubs62, rec(7, 2 * k), id as u16);
        w.set_u8(Region::Players8, 8 * id + 7, [5, 3, 5][k]);
    }
    w.set_u8(Region::Clubs62, rec(7, 0x32), 3);
    w.set_u16(Region::Players15, 15, 99);
    arrive(&mut w, 1, 7);
    assert_eq!(w.u16(Region::Clubs62, rec(7, 6)), 1);
    assert_eq!(w.u8(Region::Clubs62, rec(7, 0x32)), 4);
    assert_eq!(
        (w.u8(Region::Players8, 8), w.u16(Region::Players15, 15)),
        (7, 0)
    );
    // from the last slot down: the first of position 5 other than the arrival is 602
    assert_eq!(displace(&mut w, 1, 7), Some(602));
    assert_eq!(w.u8(Region::Players15, 15 * 602 + 0xD), 2);
    assert_eq!(w.u8(Region::Players15, 15 * 600 + 0xD), 0);
}

/// [confirmed: F190 item 8] a transfer whose seller refill stops (`4E0C`, A12) leaves the world as it was.
#[test]
fn a_transfer_that_stops_leaves_the_world_as_it_was() {
    let mut w = world();
    for k in 0..13 {
        w.set_u16(Region::Clubs62, rec(1, 2 * k), (k + 1) as u16);
    }
    w.set_u8(Region::Clubs62, rec(1, 0x32), 13); // under 14: the seller refills, which stops
    let before = w.clone();
    let r = transfer(&mut w, &mut guest_rng(), &player_tables(), 1, 7);
    assert_eq!(r, Err(Unported("1B55:4E0C")));
    assert_eq!(w, before);
    // a human seller's player goes to the human offer (not ported)
    let mut w = world();
    w.set_u8(Region::HumanClubs, 0, 1);
    let l = league();
    let mut stops = 0;
    for seed in 0..300u16 {
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        if sell(
            &mut w.clone(),
            &mut rng,
            &diff_tables(),
            &player_tables(),
            &l,
            1,
        ) == Err(Unported("06E8:36EA"))
        {
            stops += 1;
        }
    }
    assert!(stops > 0, "nine attempts find a buyer for some seeds");
}

/// [designed: T179] the step needs the executable's tables.
#[test]
fn the_step_needs_the_tables() {
    assert_eq!(
        run(&mut world(), &mut guest_rng(), &Inputs::default()),
        Err(Unported("DS:1313 (no 1-0.EXE attached)"))
    );
}
