//! T192: the human's transfers (F208, F209). Synthetic worlds and tables; the Gould purchase reads the player's own executable.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::transfers::{
    accepts, answer, asking_price, default_bid, diff_tables, purchase, sale, squad_is_full,
    step_bid, transfer_value, value, Tables, BID_MAX, ENTRY,
};
use onenil_season::week::blank_world;
use onenil_season::week::finance::WageTables;
use onenil_season::week::human_contracts::{new_offer, sign};
use onenil_season::week::new_players::diff_tables as player_tables;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

/// the human manager 1 of club 1 (33 players, 14 ids 1..=14); the seller club 2 holds player 50 (a goalkeeper of age 26, code 141)
fn world() -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::State, 4, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    for k in 0..14 {
        w.set_u16(Region::Clubs62, rec(1, 2 * k), (k + 1) as u16);
    }
    w.set_u8(Region::Clubs62, rec(1, 0x32), 14);
    w.set_u8(Region::Clubs62, rec(1, 0x36), 11); // the human club's place
    w.set_u8(Region::Clubs62, rec(2, 0x32), 16);
    for k in 0..16 {
        w.set_u16(Region::Clubs62, rec(2, 2 * k), (50 + k) as u16);
        w.set_u8(Region::Players8, 8 * (50 + k), 2);
        w.set_u8(
            Region::Players8,
            8 * (50 + k) + 7,
            if k == 0 || k == 1 { 0 } else { 3 },
        );
    }
    // Gould is player 62, in the seller's slot 13: a goalkeeper (byte +7 = 0) beside two others (50 and 51)
    w.set_u8(Region::Players8, 8 * 62 + 7, 0);
    w.set_u8(Region::Players8, 8 * 62 + 1, 26);
    w.set_u8(Region::Players8, 8 * 62 + 2, 25);
    w.set_u8(Region::Players8, 8 * 62 + 4, 141);
    w
}

/// [confirmed: F208 item 1] the value: a full factor up to the age limit, one less a year over, the base's level adjustment, the index capped at 256.
#[test]
fn the_transfer_value() {
    let t = diff_tables();
    let word = |i: usize| i32::from(t.words[i]) * 1000;
    assert_eq!(
        value(&t, 100, 0, 20, 25, false, 0),
        word(95),
        "level 0 adjusts by -5 here; the full factor at 20"
    );
    assert_eq!(
        value(&t, 100, 0, 27, 25, false, 0),
        word(95),
        "27 is the outfield limit of this table"
    );
    assert_eq!(
        value(&t, 100, 0, 28, 25, false, 0),
        word(95 * 15 / 16),
        "one year over: 15/16"
    );
    assert_eq!(
        value(&t, 100, 0, 30, 25, true, 0),
        word(95),
        "a goalkeeper's limit is 30"
    );
    assert_eq!(
        value(&t, 255, 15, 20, 25, false, 0),
        word(256),
        "the index is capped at 256"
    );
    assert_eq!(
        value(&t, 100, 0, 60, 25, false, 0),
        word(0),
        "the factor stops at 0"
    );
    // an outfield player of age at most the rating byte + 2 adds a tenth of word 2
    assert_eq!(
        value(&t, 100, 0, 26, 25, false, 200),
        word((95 + 20) * 16 / 16)
    );
}

/// [confirmed: F208 item 2] the default bid is `485D` as the player stands; the keys step it within 0 ... 99,999,999; a bid at the price is accepted.
#[test]
fn the_bid_screen() {
    let t = diff_tables();
    let w = world();
    let bid = default_bid(&w, &t, 62);
    assert_eq!(bid, transfer_value(&w, &t, 62, 141));
    assert_eq!(step_bid(&t, bid, 5), bid + 7);
    assert_eq!(step_bid(&t, 5, 6), 0, "kept at 0 or above");
    assert_eq!(step_bid(&t, BID_MAX - 3, 5), BID_MAX, "kept at 99,999,999");
    assert!(accepts(100, 100) && accepts(101, 100) && !accepts(99, 100));
}

/// [confirmed: F208 item 2] the asking price draws `random(6)` twice (the code, plus the first less the second, within 4 ... 255) and a mark-0 player costs four thirds.
#[test]
fn the_asking_price_and_the_mark() {
    let t = diff_tables();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60u16 {
        let mut w = world();
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        rng.attach_trace();
        let p0 = asking_price(&mut w, &mut rng, &t, 1, 62);
        assert_eq!(rng.take_trace().unwrap().len(), 2, "two draws");
        w.set_u8(Region::Players15, 15 * 62 + 0xD, 2);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        let p2 = asking_price(&mut w, &mut rng, &t, 1, 62);
        assert_eq!(p0, p2 * 4 / 3, "mark 0: four thirds, the mark 2 the price");
        seen.insert(p2);
    }
    assert!(seen.len() > 3, "the draws move the price");
}

/// [confirmed: F209 item 2] a push moves every entry one place down (the oldest falls out), writes the newest at entry 1 and stores the amount.
#[test]
fn the_log_is_a_queue_of_499() {
    let t = player_tables();
    let mut w = world();
    w.set_u16(Region::State, 1, 2);
    w.set_u8(Region::State, 0, 17);
    w.set_u8(Region::Initials, 62, 71);
    w.set_u16(Region::Players15, 15 * 62, 111);
    w.set_u16(Region::Players15, 15 * 62 + 2, 14);
    w.set_u8(Region::Players15, 15 * 62 + 0xD, 2);
    purchase(&mut w, &mut guest_rng(), &t, 1, 62, 370_000).unwrap();
    let e = |i: usize| w.region(Region::Dce2)[ENTRY + i];
    // the purchase of a player from club 2 by manager 1 (club 1): the flag is 0 (the manager is not the seller), `other` the seller's club
    assert_eq!((e(0), e(3), e(4), e(5)), (71, 0, 2, 26));
    assert_eq!(w.i32(Region::Dce2, ENTRY + 7), 370_000);
    assert_eq!(
        (
            w.u16(Region::Dce2, ENTRY + 0xF),
            w.u8(Region::Dce2, ENTRY + 0x11)
        ),
        (2, 17)
    );
    assert_eq!(
        (
            w.u16(Region::Dce2, ENTRY + 0xB),
            w.u16(Region::Dce2, ENTRY + 0xD)
        ),
        (111, 14),
        "the value words"
    );
}

/// [confirmed: F208 item 3, F209 items 3 and 5] a purchase from a squad of 16 (no refill needed): the pending purchases gain the bid, the arrival takes the first free slot of the club's list,
/// the seller's slot closes, the log gets the entry.
#[test]
fn a_purchase_posts_and_moves_the_player() {
    let t = player_tables();
    let mut w = world();
    w.set_u16(Region::State, 1, 2);
    w.set_u8(Region::State, 0, 17);
    purchase(&mut w, &mut guest_rng(), &t, 1, 62, 370_000).unwrap();
    assert_eq!(
        w.i32(Region::Managers, 0x32),
        370_000,
        "the pending purchases"
    );
    assert_eq!(w.u8(Region::Players8, 8 * 62), 1, "the club byte");
    assert_eq!(
        w.u16(Region::Clubs62, rec(1, 2 * 14)),
        62,
        "the first free slot"
    );
    assert_eq!(w.u8(Region::Clubs62, rec(1, 0x32)), 15);
    assert_eq!(
        w.u8(Region::Clubs62, rec(2, 0x32)),
        15,
        "the seller's squad closes"
    );
    assert!((0..20).all(|k| w.u16(Region::Clubs62, rec(2, 2 * k)) != 62));
    assert_eq!(w.u16(Region::Dce2, ENTRY + 1), 62);
    assert_eq!(
        w.u8(Region::Dce2, ENTRY + 3),
        0,
        "the flag: the manager is not the seller"
    );
    assert_eq!(
        w.u8(Region::Dce2, ENTRY + 4),
        2,
        "`other`: the seller's club"
    );
    assert_eq!(w.i32(Region::Dce2, ENTRY + 7), 370_000, "the amount");
    // a second purchase pushes the first one down
    purchase(&mut w, &mut guest_rng(), &t, 1, 63, 100).unwrap();
    assert_eq!(w.u16(Region::Dce2, ENTRY + 1), 63);
    assert_eq!(w.u16(Region::Dce2, 2 * ENTRY + 1), 62);
}

/// [confirmed: F209 item 5] a full club list sends the arrival to the manager's own list; both full is a full squad.
#[test]
fn the_arrival_overflows_into_the_managers_own_list() {
    let t = player_tables();
    let mut w = world();
    for k in 14..20 {
        w.set_u16(Region::Clubs62, rec(1, 2 * k), (200 + k) as u16);
    }
    assert!(!squad_is_full(&w, 1));
    purchase(&mut w, &mut guest_rng(), &t, 1, 62, 1).unwrap();
    assert_eq!(
        w.u16(Region::State, 0x28 + 0x30),
        62,
        "the first slot of the own list"
    );
    for s in 1..=20 {
        w.set_u16(Region::State, 0x28 + 0x30 + 2 * (s - 1), 300 + s as u16);
    }
    assert!(squad_is_full(&w, 1));
}

/// Player 3 of the human's club 1, with `contract` years left, and the percentages `DS:037A ..` (110, 100, 90).
fn sale_world(contract: u8) -> GuestWorld {
    let mut w = world().with_exe(Arc::new(Exe::synthetic(&[(0x37A, &[110, 100, 90])])));
    w.set_u8(Region::Players8, 8 * 3, 1);
    w.set_u8(Region::Players8, 8 * 3 + 4, 120);
    w.set_u8(Region::Players8, 8 * 3 + 7, 3);
    w.set_u8(Region::Players15, 15 * 3 + 0xC, contract);
    w.set_u8(Region::Players15, 15 * 3 + 0xD, 2);
    w
}

fn sell_3(w: &mut GuestWorld) -> (bool, Vec<String>) {
    let mut rng = guest_rng();
    rng.attach_trace();
    let sold = sale(w, &mut rng, &diff_tables(), &player_tables(), 3, 2).unwrap();
    let sites = rng.take_trace().unwrap().into_iter().map(|r| r.site);
    (sold, sites.collect())
}

/// [confirmed: F208 item 4] [designed: owner O11] with a contract left the headless N keeps the player: the price's two draws and
/// nothing else changes.
#[test]
fn a_computer_clubs_offer_is_refused_while_the_contract_runs() {
    let mut w = sale_world(2);
    let before = w.clone();
    let (sold, sites) = sell_3(&mut w);
    assert!(!sold);
    assert_eq!(sites, ["1B55:49F4", "1B55:49FC"]);
    w.set_u16(Region::Seed, 0, before.u16(Region::Seed, 0));
    assert_eq!(w, before);
}

/// [confirmed: F208 item 4, F209 item 6] with no contract left the sale goes ahead at 110, 100 or 90 %; with one, the chairman overrules a debt
/// over the facility. The player moves to the buyer, his word is zeroed, the count falls, the offer is posted and logged.
#[test]
fn a_sale_moves_the_player_and_posts_the_offer() {
    for (contract, debt) in [(0u8, false), (2, true)] {
        let mut w = sale_world(contract);
        if debt {
            w.set_i32(Region::Managers, 0x52, -2_000_000_000);
        }
        let (sold, sites) = sell_3(&mut w);
        assert!(sold);
        assert_eq!(sites.contains(&"06E8:3649".to_string()), contract == 0);
        assert_eq!(w.u8(Region::Players8, 8 * 3), 2);
        assert_eq!(w.u16(Region::Clubs62, rec(1, 4)), 0);
        assert_eq!(w.u8(Region::Clubs62, rec(1, 0x32)), 13);
        assert_eq!(w.u8(Region::Clubs62, rec(2, 0x32)), 17);
        assert_eq!(w.u8(Region::Players8, 8 * 3 + 6), 3);
        let posted = w.i32(Region::Managers, 0x2A);
        assert!(posted > 0);
        assert_eq!(w.i32(Region::Dce2, ENTRY + 7), posted);
        assert_eq!(w.u8(Region::Dce2, ENTRY + 4), 2, "the buyer");
    }
}

#[test]
fn a_bid_on_the_other_managers_player_stops() {
    let t = player_tables();
    let mut w = world();
    w.set_u8(Region::HumanClubs, 1, 2);
    let before = w.clone();
    assert!(purchase(&mut w, &mut guest_rng(), &t, 1, 62, 1).is_err());
    assert_eq!(w, before);
}

fn exe() -> Option<Exe> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"));
    let p = root.join("One-Nil96/1-0.EXE");
    p.is_file().then(|| Exe::load(p).unwrap())
}

/// [confirmed: F125, F208, `runs/T211`] the witnessed Gould purchase: J Gould (age 26, goalkeeper, wage 740 = 2 W[141]): the default bid is
/// `W[141] x 1000` = 370,000; the contract's signing fee is `100 x W[141]` = 37,000 and its wage 740; the bid of 70,000 is refused (below every price the rule
/// asks of him). The postings are re-derived from the rule. The club's acceptance of 370,000 is
/// `the_witnessed_gould_price_is_a_draw_of_350000_and_360000` (F407: the price I had read as 825,000 took the branch `070C` that this state does not take).
#[test]
fn the_witnessed_gould_purchase() {
    let Some(exe) = exe() else {
        eprintln!("skipped: no One-Nil96/1-0.EXE");
        return;
    };
    let mut w = world().with_exe(Arc::new(exe));
    let t = Tables::from_world(&w).unwrap();
    let wages = WageTables::from_world(&w).unwrap();
    assert_eq!(default_bid(&w, &t, 62), 370_000, "W[141] x 1000");
    assert_eq!(wages.wage(141), 740, "his wage");
    // the refused 70,000: below the price for every draw and both marks
    for seed in 0..200u16 {
        for mark in [0u8, 2] {
            let mut x = w.clone();
            x.set_u8(Region::Players15, 15 * 62 + 0xD, mark);
            let mut rng = guest_rng();
            rng.set_seed(x.image_mut(), seed);
            let price = asking_price(&mut x, &mut rng, &t, 1, 62);
            assert!(!accepts(70_000, price), "70,000 is refused (price {price})");
        }
    }
    // the contract: the signing fee 37,000 posted to the pending contracts, the code 141
    w.set_u8(Region::Players8, 8 * 62 + 4, 141);
    w.set_u8(Region::Players15, 15 * 62 + 0xC, 0);
    let offer = new_offer(&mut w, &mut guest_rng(), &wages, 62, false);
    assert_eq!(offer.fee, 37_000);
    let mut signed = offer.clone();
    signed.offered = 141;
    signed.length = 1;
    sign(&mut w, 1, 62, &signed);
    assert_eq!(w.i32(Region::Managers, 0x3A), 37_000, "Contracts 37,000");
    assert_eq!(w.u8(Region::Players15, 15 * 62 + 9), 141);
    purchase(&mut w, &mut guest_rng(), &player_tables(), 1, 62, 370_000).unwrap();
    assert_eq!(
        w.i32(Region::Managers, 0x32),
        370_000,
        "Players bought 370,000"
    );
}

/// [confirmed: F208 item 3, F407] the club's answer is `bid >= price` with the price drawn each time: two draws of `random(6)` (the branch `070C` is not taken for a
/// place above the player's code less 0x50), a different price on another opening, and nothing written.
#[test]
fn the_clubs_answer_is_the_drawn_price() {
    let t = diff_tables();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..80u16 {
        let mut w = world();
        w.set_u8(Region::Clubs62, rec(1, 0x36), 100); // the place: 141 - 0x50 < 100, the plain branch
        w.set_u8(Region::Players15, 15 * 62 + 0xD, 2);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        let mut priced = w.clone();
        let mut same = guest_rng();
        same.set_seed(priced.image_mut(), seed);
        let price = asking_price(&mut priced, &mut same, &t, 1, 62);
        rng.attach_trace();
        let before = w.region(Region::Players8).to_vec();
        assert_eq!(
            answer(&mut w, &mut rng, &t, 1, 62, price),
            true,
            "at the price"
        );
        assert_eq!(rng.take_trace().unwrap().len(), 2, "49D7: two draws");
        assert_eq!(w.region(Region::Players8), &before[..], "nothing written");
        let mut w2 = priced.clone();
        let mut rng2 = guest_rng();
        rng2.set_seed(w2.image_mut(), seed);
        assert!(
            !answer(&mut w2, &mut rng2, &t, 1, 62, price - 1),
            "a bid below the price is refused"
        );
        seen.insert(price);
    }
    assert!(
        seen.len() > 3,
        "the price is a draw, re-rolled each opening: {seen:?}"
    );
}

/// [confirmed: F407 (T412), `runs/T412/gould-r0001.json`] the witnessed Gould state: the branch `070C` is not taken (`265B` of the human club is above 141 - 0x50) and the
/// mark is not 0 (`342F` leaves the price as it is); the bid screen's price is a draw, **360,000 the first time and 350,000 the second** in the replay, the default bid
/// 370,000 is accepted (`bid >= price`) and 70,000 is refused. The draw itself is the machine's: the test shows that the rule reaches those two prices, in that order from one
/// running stream, and that every price it can ask is above 70,000 and no more than 440,000.
#[test]
fn the_witnessed_gould_price_is_a_draw_of_350000_and_360000() {
    let Some(exe) = exe() else {
        eprintln!("skipped: no One-Nil96/1-0.EXE");
        return;
    };
    let mut w = world().with_exe(Arc::new(exe));
    let t = Tables::from_world(&w).unwrap();
    w.set_u8(Region::Clubs62, rec(1, 0x33), 100); // with the place 11: 265B = 0xB1 - 100 + 0x10 - 11 = 82, above 141 - 0x50 = 61
    w.set_u8(Region::Players15, 15 * 62 + 0xD, 2);
    assert_eq!(default_bid(&w, &t, 62), 370_000);
    let mut sequence = None;
    let mut prices = std::collections::BTreeSet::new();
    for seed in 0..4000u16 {
        let mut x = w.clone();
        let mut rng = guest_rng();
        rng.set_seed(x.image_mut(), seed);
        let first = asking_price(&mut x, &mut rng, &t, 1, 62);
        let second = asking_price(&mut x, &mut rng, &t, 1, 62);
        prices.insert(first);
        prices.insert(second);
        if (first, second) == (360_000, 350_000) && sequence.is_none() {
            sequence = Some(seed);
        }
    }
    let seed = sequence.expect("a running stream gives 360,000 then 350,000, as in the replay");
    assert!(
        prices.iter().all(|&p| p > 70_000 && p <= 440_000),
        "{prices:?}"
    );
    let mut x = w.clone();
    let mut rng = guest_rng();
    rng.set_seed(x.image_mut(), seed);
    assert!(
        answer(&mut x, &mut rng, &t, 1, 62, 370_000),
        "370,000 against 360,000"
    );
    assert!(
        !answer(&mut x, &mut rng, &t, 1, 62, 70_000),
        "70,000 against 350,000"
    );
    let mut y = w.clone();
    let mut rng = guest_rng();
    rng.set_seed(y.image_mut(), seed);
    assert_eq!(asking_price(&mut y, &mut rng, &t, 1, 62), 360_000);
    assert!(
        answer(&mut y, &mut rng, &t, 1, 62, 370_000),
        "370,000 against 350,000"
    );
}

/// [confirmed: F208 item 2, F204 items 1-2, F407] the `place` in the price rule is `265B(club)` = `0xB1 - rank + 0x10 - place`, not the place byte: a club of rank 100 at
/// place 11 has 82, above 141 - 0x50 = 61, so the price is the plain draw on the code (the place byte 11 would take the club formula `070C`).
#[test]
fn the_price_branch_compares_with_265b() {
    let t = diff_tables();
    for seed in 0..40u16 {
        let mut w = world();
        w.set_u8(Region::Clubs62, rec(1, 0x33), 100);
        w.set_u8(Region::Players15, 15 * 62 + 0xD, 2);
        let mut draws = w.clone();
        let mut rng = guest_rng();
        rng.set_seed(draws.image_mut(), seed);
        let r1 = i32::from(rng.draw(draws.image_mut(), 6, "r1"));
        let r2 = i32::from(rng.draw(draws.image_mut(), 6, "r2"));
        let plain = transfer_value(&w, &t, 62, (141 + r1 - r2).clamp(4, 255));
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        assert_eq!(
            asking_price(&mut w, &mut rng, &t, 1, 62),
            plain,
            "seed {seed}"
        );
    }
}
