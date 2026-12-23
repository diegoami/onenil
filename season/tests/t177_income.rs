//! T177: match income (F202, F205, F206). Synthetic worlds and tables carry no original byte; the witnessed week
//! reads the player's own files (`ONENIL_ORIGINALS` or `.cache`, rule 17).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::blank_world;
use onenil_season::week::income::{cup_appearance, diff_tables, post_match, rows_with, Tables};
use onenil_season::{guest_rng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn entry(w: &mut GuestWorld, club: usize, week: usize, kind: u8, opponent: u8, flags: u8) {
    let at = (club - 1) * 174 + 3 * week - 3;
    w.set_u8(Region::Clubs174, at, kind);
    w.set_u8(Region::Clubs174, at + 1, opponent);
    w.set_u8(Region::Clubs174, at + 2, flags);
}

fn world(week: u8) -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 0, week);
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u8(Region::Clubs62, 0x37, 1); // division 1
    w.set_u8(Region::Clubs62, 0x36, 5); // place 5
    w
}

fn dword(w: &GuestWorld, field: usize) -> i32 {
    w.i32(Region::Managers, field)
}

fn rows(w: &mut GuestWorld, seed: u16) {
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    rows_with(w, &mut rng, &diff_tables(), 1);
}

/// [confirmed: F202 item 1] a cup fixture pays TV and radio without a draw; a friendly or a free week pays nothing.
#[test]
fn a_cup_fixture_pays_tv_and_radio_without_a_draw() {
    let mut w = world(8);
    entry(&mut w, 1, 8, 3, 2, 1);
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), 77);
    let before = rng.draw_count();
    rows_with(&mut w, &mut rng, &diff_tables(), 1);
    assert_eq!((dword(&w, 0x06), dword(&w, 0x0A)), (10_000, 1_000));
    assert_eq!(rng.draw_count(), before, "no draw");
    for (kind, opp) in [(1, 2), (2, 2), (0, 0), (3, 0)] {
        let mut w = world(8);
        entry(&mut w, 1, 8, kind, opp, 1);
        rows(&mut w, 5);
        assert_eq!(
            (dword(&w, 0x06), dword(&w, 0x0A)),
            (0, 0),
            "kind {kind} opponent {opp}"
        );
    }
}

/// [confirmed: F202 item 1] a league fixture draws once (TV hit) or twice (TV miss, then radio); TV is never paid without the radio.
#[test]
fn a_league_fixture_draws_for_tv_then_radio() {
    let mut pairs = std::collections::BTreeSet::new();
    for seed in 0..3000u16 {
        let mut w = world(9);
        entry(&mut w, 1, 9, 0, 2, 1);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        rng.attach_trace();
        rows_with(&mut w, &mut rng, &diff_tables(), 1);
        let (tv, radio) = (dword(&w, 0x06), dword(&w, 0x0A));
        let draws = rng.take_trace().unwrap();
        assert_eq!(draws.len(), if tv > 0 { 1 } else { 2 });
        assert_eq!(draws[0].n, 7, "the synthetic table's division 1 chance");
        if tv > 0 {
            assert_eq!(radio, 1_000, "TV is never paid alone");
        } else {
            assert_eq!(draws[1].n, 3);
        }
        pairs.insert((tv, radio));
    }
    assert_eq!(
        pairs.into_iter().collect::<Vec<_>>(),
        vec![(0, 0), (0, 1_000), (10_000, 1_000)]
    );
}

/// [confirmed: F202 items 2-3] sponsorship every sixth week from the division and place; ground maintenance a quarter of the stadium.
#[test]
fn sponsorship_comes_every_sixth_week_and_the_ground_is_a_quarter_of_the_stadium() {
    let t = diff_tables();
    for (week, paid) in [(5u8, false), (6, true), (7, false), (12, true)] {
        let mut w = world(week);
        rows(&mut w, 1);
        let expect = i32::from(t.sponsor[1]) * 1000 + (17 - 5) * 1000;
        assert_eq!(
            dword(&w, 0x0E),
            if paid { expect } else { 0 },
            "week {week}"
        );
    }
    let mut w = world(3);
    w.set_u8(Region::D9e6, 0, 31);
    rows(&mut w, 1);
    assert_eq!(dword(&w, 0x46), 7_750, "31 thousand / 4");
}

/// [confirmed: F202 item 4] the prize of the places 0 to 3 of a division, in the week 58 only; it adds to the pending prize.
#[test]
fn the_top_places_are_paid_in_the_last_week_only() {
    let t = diff_tables();
    for place in 0..=5u8 {
        let mut w = world(58);
        w.set_u8(Region::Clubs62, 0x36, place);
        w.set_i32(Region::Managers, 0x22, 7);
        rows(&mut w, 1);
        let expect = if place <= 3 {
            7 + i32::from(t.prize[3 + usize::from(place)]) * 1000
        } else {
            7
        };
        assert_eq!(dword(&w, 0x22), expect, "place {place}");
    }
    let mut w = world(57);
    w.set_u8(Region::Clubs62, 0x36, 1);
    rows(&mut w, 1);
    assert_eq!(dword(&w, 0x22), 0);
}

fn match_world(kind: u8, home_flags: u8, fans: u8, stadium: u8) -> GuestWorld {
    let mut w = world(4);
    entry(&mut w, 1, 4, kind, 2, home_flags);
    entry(&mut w, 2, 4, kind, 1, 0);
    w.set_u8(Region::D936, 0, fans);
    w.set_u8(Region::D936, 1, fans);
    w.set_u8(Region::D9e6, 0, stadium);
    w.set_u8(Region::Clubs62, 62 + 0x36, 8);
    w
}

/// [confirmed: F205 item 3] a home attendance above the stadium becomes `cap + 1 - random(50)`, so 951..=1000 below a 1000 cap.
#[test]
fn a_home_attendance_is_capped_by_the_stadium() {
    let t = diff_tables();
    for seed in 0..200u16 {
        let mut w = match_world(0, 1, 250, 1);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        let a = post_match(&mut w, &mut rng, &t, 2, 1, true);
        assert!((951..=1000).contains(&a), "{a}");
    }
}

/// [confirmed: F205 item 3] away from the home rule the limit is the kind's (70 or 100 thousand here) minus `random(500)`.
#[test]
fn a_neutral_attendance_is_capped_by_the_kind_limit() {
    let t = diff_tables();
    let mut capped = 0;
    for seed in 0..100u16 {
        let mut w = match_world(3, 2, 255, 99);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        let a = post_match(&mut w, &mut rng, &t, 2, 1, true);
        assert!(a <= 100_000);
        capped += i32::from(a >= 99_500);
    }
    assert!(capped > 0, "some are at the limit");
}

/// [confirmed: F205 item 4] the gate is half the attendance times the division price plus the kind adjustment; the history takes the record.
#[test]
fn the_gate_and_the_history_record() {
    let t = diff_tables();
    for (kind, factor_num) in [(0u8, 3), (1, 3), (3, 5)] {
        // division 1: price 5; adjustments -2 (kind 1, friendly pays 1.5), -1 (league pays 2), 0 (cup kind 3 here)
        let _ = factor_num;
        let mut w = match_world(kind, 1, 120, 90);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), 4242);
        let a = post_match(&mut w, &mut rng, &t, 2, 1, kind != 1);
        let price = i32::from(t.price[1]) + i32::from(t.adjustment[usize::from(kind)]);
        assert_eq!(dword(&w, 0x1A), a * price / 2, "kind {kind}");
        let h = |i: usize| w.u8(Region::Dcdc, 4 * 3 + i);
        assert_eq!(i32::from(h(0)), a / 1000);
        assert_eq!(i32::from(h(1)) | i32::from(h(2)) << 8, a % 1000);
        assert_eq!(h(3), 1, "the manager's club");
    }
}

/// [confirmed: F206 item 1] a cup round pays the table's money when the club's entry of the week has an opponent of the kind asked.
#[test]
fn the_cup_appearance_money() {
    let t: Tables = diff_tables();
    let mut w = world(9);
    entry(&mut w, 1, 9, 3, 2, 1);
    cup_appearance(&mut w, &t, 1, 9, 3);
    assert_eq!(dword(&w, 0x22), i32::from(t.cup[3]) * 1000);
    cup_appearance(&mut w, &t, 1, 9, 4); // another kind
    cup_appearance(&mut w, &t, 1, 8, 3); // a week without an entry
    assert_eq!(dword(&w, 0x22), i32::from(t.cup[3]) * 1000);
    cup_appearance(&mut w, &t, 1, 9, 3); // posted again: two postings in one advance add up (F206 limits)
    assert_eq!(dword(&w, 0x22), 2 * i32::from(t.cup[3]) * 1000);
    let mut w = world(9);
    w.set_u8(Region::HumanClubs, 0, 0);
    cup_appearance(&mut w, &t, 1, 9, 3);
    assert_eq!(dword(&w, 0x22), 0, "no club, no posting");
}

// ---- the witnessed plain week: the shipped save, the player's own files ----

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| {
            p.join("One-Nil96/SAVE1.1-0").is_file() && p.join("One-Nil96/1-0.EXE").is_file()
        })
}

/// [confirmed: F125/T81, F205] the shipped save's first week, a friendly. Ground maintenance 7,750 is re-derived from the
/// save's own stadium byte. The gate 38,761 is **not** re-derived here (Done-when 1 is not met for it): the attendance is
/// two draws over the clubs' supports, and the draws that precede it in the week's stream arrive with the match day
/// (lane M). What this test shows is a bound: every seed's gate is `attendance x 3 / 2`, and the witnessed attendance
/// 25,841 (38,761 = 25,841 x 3 / 2) lies inside the window the seeds span.
#[test]
fn the_witnessed_friendly_week_is_inside_the_window_the_rule_spans() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 files (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let exe = Exe::load(root.join("One-Nil96/1-0.EXE")).unwrap();
    let save = std::fs::read(root.join("One-Nil96/SAVE1.1-0")).unwrap();
    let mut league = None;
    for e in std::fs::read_dir(root.join("One-Nil96")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat"))
            && std::fs::read(&p).unwrap()[..3] == save[..3]
        {
            league = Some(League::load(&p).unwrap());
        }
    }
    let mut w = GuestWorld::load(save, league.unwrap())
        .unwrap()
        .with_exe(Arc::new(exe));
    let t = Tables::from_world(&w).unwrap();
    onenil_season::week::step1_week(&mut w).unwrap();
    let human = usize::from(w.u8(Region::HumanClubs, 0));
    let flags = w.region(Region::Clubs174)[(human - 1) * 174 + 2];
    let opponent = usize::from(w.region(Region::Clubs174)[(human - 1) * 174 + 1]);
    assert_ne!(opponent, 0, "the week has a fixture");
    let (home, away) = if flags & 0xF == 1 {
        (human, opponent)
    } else {
        (opponent, human)
    };
    rows_with(&mut w, &mut guest_rng(), &t, 1);
    assert_eq!(dword(&w, 0x46), 7_750, "ground maintenance");
    let (mut lo, mut hi) = (i32::MAX, 0);
    for seed in 0..4000u16 {
        let mut x = w.clone();
        let mut rng = guest_rng();
        rng.set_seed(x.image_mut(), seed);
        let a = post_match(&mut x, &mut rng, &t, away, home, false);
        assert_eq!(
            dword(&x, 0x1A),
            a * 3 / 2,
            "friendly: a price of 1.5 a spectator"
        );
        (lo, hi) = (lo.min(a), hi.max(a));
    }
    assert!(
        lo <= 25_841 && 25_841 <= hi,
        "38,761 = 25,841 x 3 / 2 is inside the window {lo}..{hi}"
    );
}

/// [confirmed: F125/T81, F205] the gate receipts 38,761 of the shipped save's first week, re-derived by playing the
/// whole week natively: the attendance's two draws take their place in the week's own stream, after the match day's.
/// The statement has moved the pending gate to its printed row (`+0x1E`, F201 item 6).
#[test]
fn the_witnessed_gate_receipts_are_re_derived_by_the_week() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 files (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let exe = Exe::load(root.join("One-Nil96/1-0.EXE")).unwrap();
    let save = std::fs::read(root.join("One-Nil96/SAVE1.1-0")).unwrap();
    let mut league = None;
    for e in std::fs::read_dir(root.join("One-Nil96")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat"))
            && std::fs::read(&p).unwrap()[..3] == save[..3]
        {
            league = Some(League::load(&p).unwrap());
        }
    }
    let mut machine = Machine::load(Arc::new(exe), league.unwrap(), save).unwrap();
    // Watch match off (the game record's byte +0xF2, F05), as the original's witnessed run is taken
    machine.world.set_u8(Region::State, 0xF2, 0);
    machine
        .advance(&mut guest_rng(), &Inputs::default())
        .unwrap();
    let w = &machine.world;
    assert_eq!(dword(w, 0x1E), 38_761, "the gate receipts");
    // the attendance history of week 1: thousands, then the rest: 25,841, and 38,761 = 25,841 x 3 / 2
    let thousands = i32::from(w.u8(Region::Dcdc, 0));
    let rest = i32::from(w.u16(Region::Dcdc, 1));
    assert_eq!(thousands * 1000 + rest, 25_841, "the attendance");
}
