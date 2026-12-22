//! T180: new and replacement players (F187, F188, F189, F172). Synthetic worlds and tables: no original byte.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::new_players::{
    contract_term, diff_tables, free_id, leave, rating_after_age, refill, refill_records, Tables,
};
use std::sync::Arc;

fn club_rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

/// a club 1 of level 0 with `size` players, ids 1..=size, three id blocks 1, 2, 3 (ids 1-60)
fn world(size: usize) -> GuestWorld {
    let mut w = blank_world();
    for (i, b) in [1u8, 2, 3].iter().enumerate() {
        w.set_u8(Region::Clubs62, club_rec(1, 0x3B + i), *b);
    }
    w.set_u8(Region::Clubs62, club_rec(1, 0x32), size as u8);
    w.set_u8(Region::Clubs62, club_rec(1, 0x33), 40); // the rank
    for k in 0..size {
        let id = k + 1;
        w.set_u16(Region::Clubs62, club_rec(1, 2 * k), id as u16);
        w.set_u8(Region::Players8, 8 * id, 1);
        // slot 1 a goalkeeper (byte +7 = 0), the others outfield
        let pos = if k == 0 { 0 } else { 1 + (k % 5) as u8 };
        w.set_u8(Region::Players8, 8 * id + 6, pos);
        w.set_u8(Region::Players8, 8 * id + 7, pos);
    }
    w
}

fn words(w: &GuestWorld) -> Vec<u16> {
    (0..20)
        .map(|k| w.u16(Region::Clubs62, club_rec(1, 2 * k)))
        .collect()
}

/// [confirmed: F188 item 1] the first empty id of the three blocks, in block order.
#[test]
fn the_first_empty_id_of_the_club_blocks() {
    let mut w = world(20);
    let mut rng = guest_rng();
    assert_eq!(
        free_id(&mut w, &mut rng, 1),
        21,
        "block 1 is full, block 2 starts at 21"
    );
    w.set_u8(Region::Players8, 8 * 21, 7);
    w.set_u8(Region::Players8, 8 * 22, 7);
    assert_eq!(free_id(&mut w, &mut rng, 1), 23);
    // a hole in block 1 comes first
    w.set_u8(Region::Players8, 8 * 5, 0);
    assert_eq!(free_id(&mut w, &mut rng, 1), 5);
}

/// [confirmed: F188 item 1] all 60 used: `random(0xDC0) - 1`, then upwards past used records, wrapping above 0xDC0
/// to 1; a draw of 1 gives the sentinel id 0.
#[test]
fn a_full_set_of_blocks_falls_back_to_a_random_scan() {
    for seed in [1u16, 2, 3, 99, 1234, 40000] {
        let mut w = world(20);
        for id in 1..=0xDC0usize {
            w.set_u8(Region::Players8, 8 * id, 1);
        }
        w.set_u8(Region::Players8, 8 * 100, 0); // the only empty record
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        let mut probe = w.clone();
        let draw = guest_rng().draw(probe.image_mut(), 0xDC0, "t") as usize - 1;
        let id = free_id(&mut w, &mut rng, 1);
        if draw == 0 {
            assert_eq!(
                id, 0,
                "a draw of 1: the sentinel record is empty, the scan stops at id 0"
            );
        } else {
            assert_eq!(
                id, 100,
                "seed {seed}: the scan from {draw} finds the only empty record"
            );
        }
    }
}

/// [confirmed: F188 items 2-6] a goalkeeper refill: the slot, the records and the windows.
#[test]
fn a_goalkeeper_refill_fills_the_leavers_slot() {
    let t = diff_tables();
    for seed in 0..40u16 {
        let mut w = world(15);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        w.set_u16(Region::Clubs62, club_rec(1, 0), 0); // slot 1 empty: the leaver went
        let id = refill_records(&mut w, &mut rng, &t, 1, 1, 0);
        assert_eq!(id, 16, "the first empty id of the blocks");
        assert_eq!(w.u16(Region::Clubs62, club_rec(1, 0)), 16);
        let p8 = |f: usize| w.u8(Region::Players8, 8 * id + f);
        let p15 = |f: usize| w.u8(Region::Players15, 15 * id + f);
        assert_eq!((p8(0), p8(6), p8(7)), (1, 0, 0), "club, position copies");
        // the age is 23 + random(2) - random(3) over the goalkeeper base: 21..=25 for this table's 23? base 23
        assert!((21..=25).contains(&p8(1)), "age {}", p8(1));
        let age = p8(1);
        assert!(
            p8(2) >= age.saturating_sub(6),
            "the rating byte is at least age - 6"
        );
        assert!((28..=32).contains(&p8(2)) || p8(2) == age.saturating_sub(6));
        assert_eq!(
            p8(3),
            0x100u16.wrapping_sub(40) as u8,
            "the base is 0x100 - rank"
        );
        assert_eq!(p8(4), rating_after_age(age, p8(2), p8(3)));
        assert_eq!(p15(9), p8(4));
        assert_eq!(p15(0xD), 0);
        assert_eq!(p15(0xB) & 1, u8::from(p8(4) > 0xB4));
        assert!((1..=16).contains(&p8(5)));
        assert!((8 + 1..=8 + 16).contains(&p15(7)) && p15(7) == p15(8));
        assert!((1..=32).contains(&p15(6)));
        assert!(
            [65, 66, 67, 68, 69].contains(&w.u8(Region::Initials, id)),
            "a name class"
        );
        assert!(t.term.contains(&p15(0xC)), "a contract term, not reduced");
    }
}

/// [confirmed: F189 item 2, F188, F359 item 2] a squad under 14 is refilled (the refill ends with `53FB`, which reads `4E0C`); at 14 an outfield leaver is not
/// replaced and the squad closes.
#[test]
fn a_small_squad_refills_and_a_full_one_closes_up() {
    let t = diff_tables();
    let mut w = world(13);
    let mut rng = guest_rng();
    leave(&mut w, &mut rng, &t, 1, 13).unwrap();
    let id = w.u16(Region::Clubs62, club_rec(1, 2 * 12));
    assert!(
        id != 0 && id != 13,
        "a new player in the leaver's slot, {id}"
    );
    assert_eq!(
        w.u8(Region::Clubs62, club_rec(1, 0x32)),
        13,
        "the size is unchanged"
    );
    assert_eq!(
        w.u8(Region::Players8, 8 * usize::from(id) + 6),
        1 + (12 % 5),
        "the leaver's position"
    );
    assert!(refill(&mut w, &mut rng, &t, 1, 13, 1).is_ok());
    // 16 players, an outfield leaver in slot 14: the later words move down, the size falls by one
    let mut w = world(16);
    leave(&mut w, &mut rng, &t, 1, 14).unwrap();
    assert_eq!(w.u8(Region::Clubs62, club_rec(1, 0x32)), 15);
    let mut expected: Vec<u16> = (1..=16).filter(|&i| i != 14).collect();
    expected.resize(20, 0);
    assert_eq!(words(&w), expected);
}

/// [confirmed: F189 items 2-3, F188] a goalkeeper leaving a club whose quota (level 0: two in this table) is not met is replaced by a new goalkeeper.
#[test]
fn a_goalkeeper_is_replaced_when_the_quota_is_short() {
    let t = diff_tables();
    let mut w = world(16);
    leave(&mut w, &mut guest_rng(), &t, 1, 1).unwrap();
    let id = usize::from(w.u16(Region::Clubs62, club_rec(1, 0)));
    assert!(id > 16, "a new player in slot 1, {id}");
    assert_eq!(w.u8(Region::Players8, 8 * id + 7), 0, "a goalkeeper");
    assert_eq!(w.u8(Region::Clubs62, club_rec(1, 0x32)), 16);
}

/// [confirmed: F189 item 4, F200 item 6, F391 item 2] a starter's closing: `DS:D076` holds the last bench slot of each group, `9882` picks by the leaver's row,
/// and with no pick the last filled slot from 12 up is taken; the substitute takes the leaver's byte `+6`.
#[test]
fn a_starter_closing_takes_the_picker_or_the_last_reserve() {
    let t = diff_tables();
    // the row of the leaver's position (byte +6 = 5) asks for group 2; the style string is empty; a row of no groups for the fallback
    for (row, substitute) in [([1u8, 2], 12u16), ([0, 0], 16)] {
        let mut w = world(16).with_exe(Arc::new(Exe::synthetic(&[
            (0x0BF6 + 8 * 5, &row),
            (0x0D9A, &[0]),
        ])));
        let p6 = w.u8(Region::Players8, 8 * 5 + 6);
        assert_eq!(p6, 5);
        leave(&mut w, &mut guest_rng(), &t, 1, 5).unwrap();
        assert_eq!(
            w.u16(Region::Clubs62, club_rec(1, 2 * 4)),
            substitute,
            "the substitute stands in the slot"
        );
        assert_eq!(w.u8(Region::Players8, 8 * usize::from(substitute) + 6), p6);
        assert_eq!(w.u8(Region::Clubs62, club_rec(1, 0x32)), 15);
        assert!(!words(&w).contains(&5));
    }
}

/// [confirmed: F187 item 2.9, F172 item 2] the contract terms by age, and the penalty on the rating.
#[test]
fn the_contract_term_and_the_age_penalty() {
    let t: Tables = diff_tables();
    let mut w = world(1);
    let mut rng = guest_rng();
    // age > r + 2: the fixed second term, no draw
    let before = rng.draw_count();
    let term = contract_term(&mut rng, w.image_mut(), &t, 30, 20);
    assert_eq!((term, rng.draw_count()), (t.term[1], before));
    // age under 22: T[random(2) + 2] (index 3 or 4)
    for _ in 0..30 {
        let v = contract_term(&mut rng, w.image_mut(), &t, 20, 25);
        assert!(v == t.term[3] || v == t.term[4]);
    }
    // the prime window keeps the base; outside it each year costs 1/16
    assert_eq!(rating_after_age(25, 25, 160), 160);
    assert_eq!(rating_after_age(28, 25, 160), 160);
    assert_eq!(rating_after_age(29, 25, 160), 150);
    assert_eq!(rating_after_age(21, 25, 160), 140);
}

/// [designed: T237, rule 17] the tables come from the player's own `1-0.EXE` through `GuestWorld::ds`; the shapes
/// the rules rely on hold (no table value is pinned here).
#[test]
fn the_tables_read_from_the_players_executable() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"));
    let exe = root.join("One-Nil96/1-0.EXE");
    if !exe.is_file() {
        eprintln!("skipped: no One-Nil96/1-0.EXE");
        return;
    }
    let w = blank_world().with_exe(std::sync::Arc::new(
        onenil_campaign::exe::Exe::load(exe).unwrap(),
    ));
    let t = Tables::from_world(&w).unwrap();
    assert!(t.term.windows(2).all(|p| p[0] < p[1]), "the terms ascend");
    assert!(
        usize::from(t.names[0]) < t.names.len(),
        "the name count fits its table"
    );
    assert!(
        t.position_divisor[1..].iter().all(|&d| d > 0),
        "no divisor is zero"
    );
    assert_eq!(t.rows.len(), 14 * 41);
}

/// [confirmed: F451 item 2 (T456), `1B55:535B`] the rating byte is stored first (`& 0xFF`) and only then raised to `age - 6`: a base plus the second draw less the first that goes
/// below 0 wraps to 254 or 255 and the loop does nothing (the unmasked reading raised it to `age - 6`).
#[test]
fn the_rating_byte_is_masked_before_the_age_loop() {
    let mut t = diff_tables();
    t.rating_base = [0, 0];
    let mut wrapped = false;
    for seed in 0..120u16 {
        let mut w = world(15);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        w.set_u16(Region::Clubs62, club_rec(1, 0), 0);
        let id = refill_records(&mut w, &mut rng, &t, 1, 1, 0);
        let (age, r) = (
            w.u8(Region::Players8, 8 * id + 1),
            w.u8(Region::Players8, 8 * id + 2),
        );
        assert!(
            r >= 254 || r >= age.saturating_sub(6),
            "age {age}, rating byte {r}"
        );
        wrapped |= r >= 254;
    }
    assert!(wrapped, "a draw difference below the base wraps the byte");
}

/// [confirmed: the listing, `seg_1B55_*.asm`: each label is the return address of the draw's call] the trace labels of the refill and of the contract term,
/// as the original's trace names them.
#[test]
fn the_draw_labels_are_the_listings_return_addresses() {
    let t = diff_tables();
    let mut w = world(15);
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), 7);
    w.set_u16(Region::Clubs62, club_rec(1, 0), 0);
    rng.attach_trace();
    refill_records(&mut w, &mut rng, &t, 1, 1, 0);
    let sites: Vec<String> = rng
        .take_trace()
        .unwrap()
        .into_iter()
        .map(|d| d.site)
        .collect();
    assert_eq!(
        sites[..8],
        [
            "1B55:5E6B",
            "1B55:6203",
            "1B55:6211",
            "1B55:6219",
            "1B55:5378",
            "1B55:5380",
            "1B55:5C4A",
            "1B55:5C58"
        ]
    );
    // the four branches of `6557` by age against r
    for (age, r, site) in [
        (20u8, 30u8, "1B55:65C4"),
        (23, 30, "1B55:65FF"),
        (30, 40, "1B55:664E"),
        (30, 28, "1B55:667D"),
    ] {
        let mut rng = guest_rng();
        rng.attach_trace();
        contract_term(&mut rng, w.image_mut(), &t, age, r);
        let trace = rng.take_trace().unwrap();
        assert_eq!(
            trace.first().map(|d| d.site.as_str()),
            Some(site),
            "age {age}, r {r}"
        );
    }
}
