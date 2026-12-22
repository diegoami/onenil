//! T179: the computer clubs' market (F190, F191, F192). Synthetic worlds and tables: no original byte.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::market::{
    arrive, attempts, best_records, buyer, diff_tables, displace, run, sell, transfer, LeagueBytes,
};
use onenil_season::week::new_players::diff_tables as player_tables;
use onenil_season::{Inputs, Unported};
use std::sync::Arc;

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

/// the formation rows as the real table has them: Pascal strings of 13 bytes (F400: `0BFE` is `Pos`, the string's own length byte decides)
fn formation_tables() -> onenil_season::week::new_players::Tables {
    let mut nt = player_tables();
    for row in 0..41 {
        nt.rows[14 * row] = 13;
    }
    nt
}

fn try_buy(w: &mut GuestWorld, l: &LeagueBytes, seed: u16) -> usize {
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    buyer(w, &mut rng, &diff_tables(), &formation_tables(), l, 1).unwrap()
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
    w.set_u8(Region::Players15, 15 * 3 + 5, 9);
    w.set_u8(Region::Players8, 8 * 3 + 5, 200); // the 8-byte record's +5 is not what `6447` reads (F355)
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
    w.set_u8(Region::Players15, 15 * 4 + 5, 99);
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

/// [confirmed: F190 item 8, F189 item 2] a transfer whose seller is left short refills the seller's slot; a human seller's player goes to the offer (`36EA`).
#[test]
fn a_transfer_refills_a_short_seller_and_a_human_one_is_asked() {
    let mut w = world();
    for k in 0..13 {
        w.set_u16(Region::Clubs62, rec(1, 2 * k), (k + 1) as u16);
    }
    w.set_u8(Region::Clubs62, rec(1, 0x32), 13); // under 14: the seller refills
    for (k, b) in [1u8, 2, 3].iter().enumerate() {
        w.set_u8(Region::Clubs62, rec(1, 0x3B + k), *b);
    }
    transfer(&mut w, &mut guest_rng(), &player_tables(), 1, 7).unwrap();
    assert_ne!(w.u16(Region::Clubs62, rec(1, 2 * 0)), 0);
    assert_eq!(w.u8(Region::Clubs62, rec(1, 0x32)), 13);
    // a human seller's player goes to the offer: the headless N keeps one with a contract, one without is sold (O11, F208 item 4)
    let row = row_with_five(13, 1);
    let mut w = world().with_exe(Arc::new(Exe::synthetic(&[
        (0x9404 + 14, &row),
        (0xA262, &[20; 8]),
        (0x37A, &[110, 100, 90]),
    ])));
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u16(Region::Clubs62, rec(1, 0), 1);
    let l = league();
    let sold = |contract: u8| {
        let mut w = w.clone();
        w.set_u8(Region::Players15, 15 + 0xC, contract);
        (0..300u16)
            .filter(|&seed| {
                let mut w = w.clone();
                let mut rng = guest_rng();
                rng.set_seed(w.image_mut(), seed);
                let nt = formation_tables();
                sell(&mut w, &mut rng, &diff_tables(), &nt, &l, 1)
                    .unwrap()
                    .is_some()
            })
            .count()
    };
    assert_eq!(sold(2), 0);
    assert!(sold(0) > 0, "nine attempts find a buyer for some seeds");
}

/// [designed: T179] the step needs the executable's tables.
#[test]
fn the_step_needs_the_tables() {
    assert_eq!(
        run(&mut world(), &mut guest_rng(), &Inputs::default()),
        Err(Unported("DS:1313 (no 1-0.EXE attached)"))
    );
}

// ---- the F451/F400 corrections of the buyer search (`2BA1`) ------------------------------------------------------------------------------------

/// the formation row 1 (`DS:9404 + 14`) and what follows it, and the capacity byte below `DS:A262`, as a synthetic executable
fn exe_with(row: &[u8], below_capacity: u8) -> Arc<Exe> {
    Arc::new(Exe::synthetic(&[
        (0x9404 + 14, row),
        (0xA261, &[below_capacity]),
    ]))
}

/// a row with `len` as its length byte, then 13 bytes of 9s with the position 5 at `at` (1-based in the string), then 14 bytes of 9s for the next row
fn row_with_five(len: u8, at: usize) -> Vec<u8> {
    let mut r = vec![len];
    r.extend(std::iter::repeat(9).take(27));
    r[at] = 5;
    r
}

fn seed_c() -> (u16, usize) {
    seed_for_candidate()
}

/// [confirmed: F451 item 1.3 (T456)] the room test reads `ds[0xA262 + level]` with the level byte sign-extended (`cbw`): a level of 0xFF is `DS:A261`, not an unsigned
/// level clamped to 7.
#[test]
fn the_room_test_sign_extends_the_level() {
    let l = league();
    let (seed, c) = seed_c();
    let row = row_with_five(13, 1);
    for (capacity, buys) in [(20u8, true), (14, false)] {
        let mut w = world().with_exe(exe_with(&row, capacity));
        for club in 1..=176usize {
            w.set_u8(Region::Clubs62, rec(club, 0x37), 0xFF);
        }
        // the squad is 15: capacity 20 passes, 14 does not (the clamped 7 would read the table's own entry)
        assert_eq!(
            try_buy(&mut w, &l, seed) != 0,
            buys,
            "capacity {capacity} for level -1 (club {c})"
        );
    }
}

/// [confirmed: F451 item 1.5 (T456)] the country test compares `g(P[0])` with `g(c)` for every player: a player of club 0 reads the byte before the country block, which the league
/// file does not hold, so the answer is `Unported` unless his nationality is the buyer's country (the answer then does not depend on it); a stop leaves the world as it was.
#[test]
fn a_player_of_club_zero_reads_the_byte_before_the_country_block() {
    let mut l = league();
    l.country = vec![2; 176];
    let (seed, c) = seed_c();
    let row = row_with_five(13, 1);
    let mut w = world().with_exe(exe_with(&row, 20));
    w.set_u8(Region::Players8, 8, 0); // the player has no club
    l.nationality[1] = 2; // the buyer's country: the answer does not depend on g(0)
    assert_eq!(try_buy(&mut w.clone(), &l, seed), c);
    l.nationality[1] = 3; // neither: g(0) decides, and it is not held
    let before = w.clone();
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    let stop = buyer(&mut w, &mut rng, &diff_tables(), &player_tables(), &l, 1).unwrap_err();
    assert!(stop.0.contains("06E8:2C45"), "{}", stop.0);
    // `sell` puts the world back (the candidate's draw included)
    let mut w = before.clone();
    w.set_u8(Region::State, 0, 10);
    let backup = w.clone();
    rng.set_seed(w.image_mut(), seed);
    let backup_seeded = {
        let mut b = backup.clone();
        rng.set_seed(b.image_mut(), seed);
        b
    };
    let stop = sell(&mut w, &mut rng, &diff_tables(), &player_tables(), &l, 1).unwrap_err();
    assert!(stop.0.contains("06E8:2C45"), "{}", stop.0);
    assert!(w == backup_seeded, "the world is as it was");
}

/// [confirmed: F400 (`0BFE` is `Pos`), F451 item 1.6] the position is searched in the formation Pascal string by its own length byte: a position past the length is not
/// found, one inside is, and a length above 13 reads on into the next row.
#[test]
fn the_formation_string_is_read_by_its_own_length_byte() {
    let l = league();
    let (seed, c) = seed_c();
    for (len, at, buys) in [
        (13u8, 7usize, true),
        (6, 7, false),
        (7, 7, true),
        (20, 16, true),
        (20, 22, false),
    ] {
        let row = row_with_five(len, at);
        let mut w = world().with_exe(exe_with(&row, 20));
        assert_eq!(
            try_buy(&mut w, &l, seed) != 0,
            buys,
            "length {len}, the position at {at} (club {c})"
        );
    }
}

/// [confirmed: F193, F207] the pipeline's market step runs the human managers' branch `01EF:0000` (`human_contracts::human_branch`): the contract counter of a
/// player of the human's club goes down by one. It failed before with `Unported("01EF:0000")`, whenever there was a human manager.
#[test]
fn the_market_step_runs_the_human_managers_branch() {
    let mut w = blank_world().with_exe(Arc::new(Exe::synthetic(&[])));
    w.set_u8(Region::State, 3, 1); // one manager
    w.set_u8(Region::HumanClubs, 0, 2);
    w.set_u16(Region::Clubs62, rec(2, 0), 7);
    w.set_u8(Region::Players15, 15 * 7 + 0xC, 40); // the contract counter
    onenil_season::week::market::run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(
        w.u8(Region::Players15, 15 * 7 + 0xC),
        39,
        "one week off the contract"
    );
}

/// [confirmed: the listing `seg_06E8_04.asm`: return addresses of the calls at 2BBF and 2C9F] the buyer search's trace labels.
#[test]
fn the_buyer_draws_carry_the_listings_labels() {
    let mut l = league();
    for k in 1..176 {
        l.country[k] = 2;
    }
    l.nationality[1] = 3; // neither: the third path draws the one in ten
    let (seed, _) = seed_for_candidate();
    let mut w = world();
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    rng.attach_trace();
    let _ = buyer(&mut w, &mut rng, &diff_tables(), &formation_tables(), &l, 1);
    let sites: Vec<String> = rng
        .take_trace()
        .unwrap()
        .into_iter()
        .map(|d| d.site)
        .collect();
    assert_eq!(sites, ["06E8:2BC4", "06E8:2CA4"]);
}

/// [confirmed: F326 items 3-4 (T331), `01EF:0000` run as machine code] a human club's player marked for sale is appended to the week's list on the weeks whose
/// parity is that of `p8[5]`, when `p15[8]` is above 0; an empty word before him does not end the walk; he is listed with no contract weeks left too.
#[test]
fn a_marked_human_player_is_listed_on_his_weeks() {
    use onenil_season::week::contracts::weekly_pass;
    use onenil_season::week::finance::WageTables;
    use onenil_season::week::human_contracts::human_branch;
    let base = blank_world().with_exe(Arc::new(Exe::synthetic(&[])));
    let wages = WageTables::from_world(&base).unwrap();
    let list = |week: u8, byte5: u8, mark: u8, fitness: u8| {
        let mut w = base.clone();
        w.set_u8(Region::State, 0, week);
        w.set_u8(Region::State, 3, 1);
        w.set_u8(Region::HumanClubs, 0, 2);
        w.set_u16(Region::Clubs62, rec(2, 2), 7); // the first word is empty
        w.set_u8(Region::Players8, 8 * 7 + 5, byte5);
        w.set_u8(Region::Players15, 15 * 7 + 0xD, mark);
        w.set_u8(Region::Players15, 15 * 7 + 8, fitness);
        weekly_pass(
            &mut w,
            &mut guest_rng(),
            &onenil_season::week::new_players::Tables::from_world(&base).unwrap(),
            &mut |w, r, m, list| human_branch(w, r, &wages, m, list, [0, 0]),
        )
        .unwrap()
    };
    assert_eq!(list(2, 4, 2, 20), [7], "even week, even byte");
    assert_eq!(list(3, 5, 2, 20), [7], "odd week, odd byte");
    assert!(list(3, 4, 2, 20).is_empty(), "the other parity");
    assert!(list(2, 4, 1, 20).is_empty(), "only the mark 2");
    assert!(list(2, 4, 2, 0).is_empty(), "p15[8] above 0 only");
    assert!(list(2, 4, 2, 0xF0).is_empty(), "p15[8] as a signed byte");
}
