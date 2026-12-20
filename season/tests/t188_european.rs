//! T188: the European knockout rounds (F197, F198): the advance test (aggregate, away goals, the status nibble 8), the round with its payments, draw,
//! second legs and the human prize, the group table's sort with its quicksort residue, on synthetic worlds (no original byte); the corpus test
//! reads the player's own saves and skips without them (rule 14).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::european::{run, sort_groups, European};
use onenil_season::{guest_rng, Inputs, Unported};

/// [designed: T237] The data-segment bytes these scenarios read, stated here (the venue nibbles of a pair and the prize of
/// kind 8); the original's tables are not copied.
fn exe() -> onenil_campaign::exe::Exe {
    onenil_campaign::exe::Exe::synthetic(&[
        (0x113C, &[1, 2]),
        (0x113E, &[0, 2]),
        (0x108A + 16, &75u16.to_le_bytes()),
    ])
}

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(std::sync::Arc::new(exe()));
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
    }
    w
}

fn eu<'a>(w: &'a mut GuestWorld, rng: &'a mut onenil_season::GameRng) -> European<'a> {
    European::new(w, rng).unwrap()
}

fn cal(w: &GuestWorld, club: u8, week: u8) -> [u8; 3] {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    [
        w.u8(Region::Clubs174, at),
        w.u8(Region::Clubs174, at + 1),
        w.u8(Region::Clubs174, at + 2),
    ]
}

/// A played tie of `kind`: `a` hosts the first leg (week `w1`: `a` scores `x1`, `b` `y1`), `b` hosts the second (`w2`: `b` scores `x2`, `a` `y2`).
#[allow(clippy::too_many_arguments)]
fn tie(
    w: &mut GuestWorld,
    kind: u8,
    w1: u8,
    w2: u8,
    a: u8,
    b: u8,
    (x1, y1): (u8, u8),
    (x2, y2): (u8, u8),
) {
    for (club, opp, week, venue, gf, ga) in [
        (a, b, w1, 1u8, x1, y1),
        (b, a, w1, 0, y1, x1),
        (b, a, w2, 1, x2, y2),
        (a, b, w2, 0, y2, x2),
    ] {
        let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
        w.set_u8(Region::Clubs174, at, kind);
        w.set_u8(Region::Clubs174, at + 1, opp);
        w.set_u8(Region::Clubs174, at + 2, 0x40 | venue);
        w.set_u8(
            Region::Clubs58,
            58 * (usize::from(club) - 1) + usize::from(week) - 1,
            gf | ga << 4,
        );
    }
}

/// An independent copy of the game's generator (F175).
struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

#[test]
fn the_aggregate_decides_first() {
    let mut w = world();
    tie(&mut w, 7, 10, 12, 1, 2, (2, 0), (1, 2)); // aggregate 1: 2 + 2 = 4 against 0 + 1 = 1
    let mut rng = guest_rng();
    let e = eu(&mut w, &mut rng);
    assert!(e.advances(1, 10, 12));
    assert!(!e.advances(2, 10, 12));
}

/// F197 item 1: level on aggregate, the away goals decide (the second leg's away team scored more away).
#[test]
fn level_aggregates_go_to_the_away_goals() {
    let mut w = world();
    tie(&mut w, 7, 10, 12, 1, 2, (1, 1), (2, 2)); // 1: 1 + 2 = 3, 2: 1 + 2 = 3; away goals: club 1 scored 2 at 2's, club 2 scored 1 at 1's
    let mut rng = guest_rng();
    let e = eu(&mut w, &mut rng);
    assert!(e.advances(1, 10, 12));
    assert!(!e.advances(2, 10, 12));
    assert!(!e.full_tie(1, 10, 12));
}

/// F197 item 1: level on both counts, the second leg's status nibble 8 (the decider's mark) goes through; unmarked, neither does.
#[test]
fn a_full_tie_needs_the_mark_8() {
    let mut w = world();
    tie(&mut w, 7, 10, 12, 1, 2, (1, 1), (1, 1));
    {
        let mut rng = guest_rng();
        let e = eu(&mut w, &mut rng);
        assert!(e.full_tie(1, 10, 12));
        assert!(!e.advances(1, 10, 12) && !e.advances(2, 10, 12));
    }
    let at = 174 * 1 + 3 * 11 + 2; // club 2, week 12
    w.set_u8(Region::Clubs174, at, 0x80 | 1);
    let mut rng = guest_rng();
    let e = eu(&mut w, &mut rng);
    assert!(e.advances(2, 10, 12) && !e.advances(1, 10, 12));
}

#[test]
fn the_second_legs_week_and_the_pair_marks() {
    assert_eq!(
        [0x14, 0x1B, 0x27, 0x30].map(European::second_leg_week),
        [0x16, 0x21, 0x2B, 0x35]
    );
    let mut w = world();
    let mut rng = guest_rng();
    let mut e = eu(&mut w, &mut rng);
    e.write_pair(0, 7, 27, 3, 4); // a first leg: 3 at home (venue 1), 4 away (0), status 0
    e.write_pair(1, 7, 48, 5, 6); // the Cup Winners' Cup final: the single match: venue 2 on both, status 1
    assert_eq!(cal(&w, 3, 27), [7, 4, 1]);
    assert_eq!(cal(&w, 4, 27), [7, 3, 0]);
    assert_eq!(cal(&w, 5, 48), [7, 6, 0x12]);
    assert_eq!(cal(&w, 6, 48), [7, 5, 0x12]);
}

/// F198 item 2: `4B1C`: the survivors' `+0x34` and `+0x35` rise by 4 and the first two staff ratings by 4, clamped to 1 ..= 0xB0.
#[test]
fn a_payment_raises_the_bytes_and_the_staff_ratings() {
    let mut w = world();
    w.set_u8(Region::Clubs62, 0x34, 253);
    w.set_u8(Region::Clubs62, 0x35, 10);
    w.set_u16(Region::Clubs62, 0x28, 3);
    w.set_u16(Region::Clubs62, 0x2A, 5);
    w.set_u8(Region::Dcc8, 4 * 3 + 2, 100);
    w.set_u8(Region::Dcc8, 4 * 5 + 2, 0xAD);
    let mut rng = guest_rng();
    eu(&mut w, &mut rng).pay(1, 4);
    assert_eq!(w.u8(Region::Clubs62, 0x34), 1, "a wrapping byte");
    assert_eq!(w.u8(Region::Clubs62, 0x35), 14);
    assert_eq!(w.u8(Region::Dcc8, 4 * 3 + 2), 104);
    assert_eq!(w.u8(Region::Dcc8, 4 * 5 + 2), 0xB0, "capped at 0xB0");
}

/// The round: 8 survivors paid, 4 pairs drawn into week 27 from the stream in the listing's order, the away clubs host the second legs in week 33.
#[test]
fn a_round_pays_the_survivors_draws_and_gives_the_away_clubs_the_second_legs() {
    let mut w = world();
    // eight ties of the weeks 20 / 22: the clubs 1, 3, 5, ... win at home and away: survivors 1, 3, ..., 15 (in list order)
    for t in 0..8u8 {
        tie(&mut w, 7, 20, 22, 2 * t + 1, 2 * t + 2, (3, 0), (0, 2));
    }
    w.set_u16(Region::Seed, 0, 2026);
    let mut l = Lcg(2026);
    let mut arr: Vec<u8> = vec![0, 1, 3, 5, 7, 9, 11, 13, 15];
    let mut n = 8usize;
    let mut pairs = vec![];
    for _ in 0..4 {
        for _ in 0..2 {
            let r = l.random(n as u32) as usize;
            arr.swap(r, n);
            n -= 1;
        }
        pairs.push((arr[n + 1], arr[n + 2]));
    }
    let mut rng = guest_rng();
    eu(&mut w, &mut rng).round(7, 27).unwrap();
    for c in (1..=15u8).step_by(2) {
        assert_eq!(
            w.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x34),
            4,
            "club {c} paid 4"
        );
    }
    assert_eq!(w.u8(Region::Clubs62, 0x35), 4);
    assert_eq!(w.u8(Region::Clubs62, 62 + 0x34), 0, "a loser is not paid");
    for &(a, b) in &pairs {
        assert_eq!(cal(&w, a, 27), [7, b, 1]);
        assert_eq!(cal(&w, b, 27), [7, a, 0]);
        // the second leg: the away club (b) hosts it in week 33 with status 1
        assert_eq!(cal(&w, b, 33), [7, a, 0x11]);
        assert_eq!(cal(&w, a, 33), [7, b, 0x10]);
    }
    assert_eq!(w.u16(Region::Seed, 0), l.0, "only the draw draws");
    // the round is not the final: the game record's finalist bytes are untouched
    assert_eq!(w.u8(Region::State, 0x0B), 0);
}

/// F198 item 2: the last two survivors are the finalists of the game record (+0xB, +0xC for the kind 7, +0xD, +0xE for the others);
/// the kind 7's final is one match on neutral ground with no second leg, the kind 8's has two legs (weeks 48 and 53).
#[test]
fn the_finals_are_noted_and_drawn() {
    for (kind, at) in [(7u8, 0x0Bu8), (8, 0x0D)] {
        let mut w = world();
        tie(&mut w, kind, 39, 43, 1, 2, (1, 0), (0, 0));
        tie(&mut w, kind, 39, 43, 3, 4, (2, 0), (0, 1));
        let mut rng = guest_rng();
        eu(&mut w, &mut rng).round(kind, 48).unwrap();
        assert_eq!(
            (
                w.u8(Region::State, usize::from(at)),
                w.u8(Region::State, usize::from(at) + 1)
            ),
            (1, 3)
        );
        let (a, b) = (cal(&w, 1, 48), cal(&w, 3, 48));
        if kind == 7 {
            assert_eq!(
                [a[0], a[2], b[2]],
                [7, 0x12, 0x12],
                "one match on neutral ground, status 1"
            );
            assert_eq!(cal(&w, 1, 53)[0], 0, "no second leg");
        } else {
            assert_eq!(a[0], 8);
            let home = if a[2] & 15 == 1 { 1 } else { 3 };
            let away = if home == 1 { 3 } else { 1 };
            assert_eq!(
                cal(&w, away, 53),
                [8, home, 0x11],
                "the away club hosts the second leg"
            );
        }
    }
}

/// F198 item 2 / `34B1`: a human manager whose club is drawn into the round is paid the kind's prize.
#[test]
fn a_drawn_human_club_is_paid_the_prize() {
    let mut w = world();
    for t in 0..8u8 {
        tie(&mut w, 8, 20, 22, 2 * t + 1, 2 * t + 2, (3, 0), (0, 2));
    }
    w.set_u8(Region::HumanClubs, 0, 5);
    w.set_u8(Region::State, 3, 1);
    w.set_i32(Region::Managers, 0x22, 1000);
    let mut rng = guest_rng();
    eu(&mut w, &mut rng).round(8, 27).unwrap();
    assert_eq!(
        w.i32(Region::Managers, 0x22),
        1000 + 75 * 1000,
        "the kind 8's prize"
    );
    // a human club knocked out is not drawn and not paid
    let mut w = world();
    for t in 0..8u8 {
        tie(&mut w, 8, 20, 22, 2 * t + 1, 2 * t + 2, (3, 0), (0, 2));
    }
    w.set_u8(Region::HumanClubs, 0, 6);
    w.set_u8(Region::State, 3, 1);
    eu(&mut w, &mut guest_rng()).round(8, 27).unwrap();
    assert_eq!(w.i32(Region::Managers, 0x22), 0);
}

/// The routines this task does not reach stop before changing anything (and the week handler's own gates).
#[test]
fn the_unread_routines_stop_before_anything_changes() {
    for (week, routine) in [(12u8, "1B55:3D6D")] {
        let mut w = world();
        w.set_u8(Region::State, 0, week);
        let before = w.image().to_vec();
        assert_eq!(
            run(&mut w, &mut guest_rng(), &Inputs::default()),
            Err(Unported(routine))
        );
        assert_eq!(w.image(), &before[..]);
    }
    // too few survivors: the original would pay and draw stale bytes of its scratch buffer
    let mut w = world();
    tie(&mut w, 7, 20, 22, 1, 2, (3, 0), (0, 2));
    let before = w.image().to_vec();
    assert_eq!(
        eu(&mut w, &mut guest_rng()).round(7, 27),
        Err(Unported("06E8:1081"))
    );
    assert_eq!(w.image(), &before[..]);
    // kind 6 after the second round is the group draw (T189: stops unless eight clubs qualify) and no other round
    assert_eq!(
        eu(&mut w, &mut guest_rng()).round(6, 27),
        Err(Unported("06E8:120B"))
    );
    assert_eq!(
        eu(&mut w, &mut guest_rng()).round(6, 48),
        Err(Unported("06E8:1384"))
    );
}

/// The week handler's weeks 33 and 43 draw the kinds 7 and 8; other weeks do nothing.
#[test]
fn the_week_handler_draws_the_rounds_of_weeks_33_and_43() {
    let mut w = world();
    for t in 0..4u8 {
        tie(&mut w, 7, 27, 33, 2 * t + 1, 2 * t + 2, (3, 0), (0, 2));
        tie(&mut w, 8, 27, 33, 2 * t + 21, 2 * t + 22, (3, 0), (0, 2));
    }
    w.set_u8(Region::State, 0, 33);
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(
        cal(&w, 1, 39)[0] + cal(&w, 21, 39)[0],
        15,
        "kinds 7 and 8 are drawn into week 39"
    );
    let mut w = world();
    w.set_u8(Region::State, 0, 20);
    let before = w.image().to_vec();
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.image(), &before[..]);
}

/// F198 item 3: the group sort: the quicksort on points (not stable) and the insertion pass on goal difference (a signed byte) then goals for.
#[test]
fn the_group_sort_keeps_the_quicksorts_residue_and_orders_by_goal_difference() {
    // four clubs equal on points, goal difference and goals for: the quicksort's order, from the listing's swaps
    let mut w = world();
    for (i, v) in [1u8, 2, 3, 4, 5, 6, 7, 8].iter().enumerate() {
        w.set_u8(Region::Dcae, i, *v);
        w.set_u8(Region::Dcb6, 12 * i + 1, 3);
    }
    sort_groups(&mut w);
    assert_eq!(&w.region(Region::Dcae)[..8], &[3, 4, 1, 2, 7, 8, 5, 6]);
    // points first (highest first), then the goal difference
    let mut w = world();
    for (i, (pts, gf, ga)) in [
        (3u8, 4u16, 4u16),
        (6, 1, 1),
        (3, 5, 2),
        (3, 2, 1),
        (0, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
    ]
    .iter()
    .enumerate()
    {
        w.set_u8(Region::Dcae, i, i as u8 + 1);
        w.set_u8(Region::Dcb6, 12 * i + 1, *pts);
        w.set_u16(Region::Dcb6, 12 * i + 8, *gf);
        w.set_u16(Region::Dcb6, 12 * i + 10, *ga);
    }
    sort_groups(&mut w);
    // club 2 (6 points) first; then 3 (+3), 4 (+1), 1 (0): equal points ordered by the goal difference
    assert_eq!(&w.region(Region::Dcae)[..4], &[2, 3, 4, 1]);
    // the goal difference is a signed byte: -1 (255) is below 0
    let mut w = world();
    for (i, (gf, ga)) in [(0u16, 1u16), (0, 0), (0, 0), (0, 0)].iter().enumerate() {
        w.set_u8(Region::Dcae, i, i as u8 + 1);
        w.set_u8(Region::Dcb6, 12 * i + 1, 3);
        w.set_u16(Region::Dcb6, 12 * i + 8, *gf);
        w.set_u16(Region::Dcb6, 12 * i + 10, *ga);
    }
    sort_groups(&mut w);
    assert_eq!(w.u8(Region::Dcae, 3), 1, "club 1 (-1) is last of its group");
}

// --- the corpus (the player's own saves; skipped without them, rule 14) ---------------------------------

fn originals() -> Option<std::path::PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

fn corpus(root: &std::path::Path) -> Vec<(String, GuestWorld)> {
    let mut out = vec![];
    for e in std::fs::read_dir(root.join("saves")).unwrap() {
        let dir = e.unwrap().path();
        let Ok(save) = std::fs::read(dir.join("SAVE1.1-0")) else {
            continue;
        };
        let mut files: Vec<_> = std::fs::read_dir(root.join("One-Nil96"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
            .collect();
        files.sort();
        for f in files {
            let data = std::fs::read(&f).unwrap();
            if data[..3] == save[..3] {
                // rule 17: the tables are read from the player's own 1-0.EXE
                let exe = onenil_campaign::exe::Exe::load(root.join("One-Nil96").join("1-0.EXE"))
                    .unwrap();
                if let Ok(w) = GuestWorld::load(save.clone(), League::new(data).unwrap()) {
                    let w = w.with_exe(std::sync::Arc::new(exe));
                    out.push((dir.file_name().unwrap().to_string_lossy().into_owned(), w));
                }
                break;
            }
        }
    }
    out
}

/// F197 E1: in every saved game the winners of a played two-legged round (by the advance test) are exactly the clubs of the next round.
#[test]
fn the_saved_rounds_advance_the_clubs_of_the_next_round() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut rounds = 0;
    for (name, saved) in corpus(&root) {
        let mut w = saved.clone();
        let mut rng = guest_rng();
        for kind in [6u8, 7, 8] {
            for (w1, w2, next) in [(10u8, 12u8, 20u8), (20, 22, 27), (27, 33, 39), (39, 43, 48)] {
                if kind == 6 && next != 20 {
                    continue;
                }
                let played = |c: u8, week: u8| cal(&saved, c, week)[2] >> 4 >= 4;
                let entrants: Vec<u8> = (1..=176u8)
                    .filter(|&c| cal(&saved, c, w1)[0] == kind && cal(&saved, c, w1)[1] != 0)
                    .collect();
                let drawn: Vec<u8> = (1..=176u8)
                    .filter(|&c| cal(&saved, c, next)[0] == kind && cal(&saved, c, next)[1] != 0)
                    .collect();
                if entrants.is_empty()
                    || drawn.is_empty()
                    || !entrants.iter().all(|&c| played(c, w1) && played(c, w2))
                {
                    continue;
                }
                let e = eu(&mut w, &mut rng);
                let winners: Vec<u8> = entrants
                    .iter()
                    .copied()
                    .filter(|&c| e.advances(c, w1, w2))
                    .collect();
                assert_eq!(winners, drawn, "{name}: kind {kind}, weeks {w1}/{w2}");
                rounds += 1;
            }
        }
    }
    eprintln!("rounds checked: {rounds}");
    assert!(rounds > 0);
}
