//! T183: the league's round end (F41, F153, F158, F159): a result's table row, counters and form rows
//! (`1B55:2301`) and the re-sort and places of the five divisions (`01EF:4450`), on synthetic worlds (no original
//! byte).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::league_round::*;
use onenil_season::{guest_rng, Inputs, Unported};

/// [rule 17] The synthetic executable of this test: the schedule bytes of the weeks it uses, as the test states them.
fn exe() -> onenil_campaign::exe::Exe {
    let kinds: [(usize, u8); 9] = [
        (2, 1),
        (5, 0),
        (6, 0),
        (7, 0),
        (8, 3),
        (9, 0),
        (10, 5),
        (27, 5),
        (37, 3),
    ];
    let spans: Vec<(usize, [u8; 1])> = kinds.iter().map(|&(w, k)| (0xA26A + w, [k])).collect();
    let spans: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, &b[..])).collect();
    onenil_campaign::exe::Exe::synthetic(&spans)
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
    w.set_u8(Region::Dce0, 0, 2); // a win is worth two points
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
    }
    w
}

/// A league fixture of `week`: `home` v `away`, the home club's score byte `goals | against << 4`.
fn fixture(w: &mut GuestWorld, week: usize, home: usize, away: usize, goals: u8, against: u8) {
    for (c, o, venue) in [(home, away, 1u8), (away, home, 0)] {
        let at = 174 * (c - 1) + 3 * (week - 1);
        w.set_u8(Region::Clubs174, at, 0);
        w.set_u8(Region::Clubs174, at + 1, o as u8);
        w.set_u8(
            Region::Clubs174,
            at + 2,
            0x40 | venue.max(1) * u8::from(c == home) | u8::from(c != home) * 0,
        );
    }
    w.set_u8(
        Region::Clubs58,
        58 * (home - 1) + week - 1,
        goals | against << 4,
    );
}

fn row(w: &GuestWorld, c: usize) -> [u16; 10] {
    let at = 12 * (c - 1);
    let b = |k: usize| u16::from(w.u8(Region::Clubs12, at + k));
    [
        b(0),
        b(1),
        b(2),
        b(3),
        b(4),
        b(5),
        b(6),
        b(7),
        w.u16(Region::Clubs12, at + 8),
        w.u16(Region::Clubs12, at + 10),
    ]
}

fn counters(w: &GuestWorld, c: usize) -> [u8; 4] {
    let at = 46 * (c - 1);
    [0xD, 0xF, 0x11, 0x13].map(|k| w.u8(Region::Clubs46, at + k))
}

#[test]
fn a_home_win_is_two_points_and_a_home_win_and_an_away_loss() {
    let mut w = world();
    fixture(&mut w, 5, 1, 2, 3, 1);
    result(&mut w, 5, 1);
    assert_eq!(row(&w, 1), [1, 2, 1, 0, 0, 0, 0, 0, 3, 1]);
    assert_eq!(row(&w, 2), [1, 0, 0, 0, 0, 0, 0, 1, 1, 3]);
    assert_eq!(w.u8(Region::Clubs62, 0x35), 2, "byte +0x35: 2 for a win");
    assert_eq!(w.u8(Region::Clubs62, 62 + 0x35), 0);
    assert_eq!(counters(&w, 1), [1, 0, 0, 1]);
    assert_eq!(counters(&w, 2), [0, 1, 1, 0]);
}

#[test]
fn an_away_win_and_a_draw() {
    let mut w = world();
    fixture(&mut w, 5, 3, 4, 0, 2);
    result(&mut w, 5, 3);
    assert_eq!(
        row(&w, 4)[1..4],
        [2, 0, 1],
        "the winner's away win is column +3"
    );
    assert_eq!(row(&w, 3)[6], 1, "the loser's home loss is column +6");
    let mut w = world();
    fixture(&mut w, 5, 5, 6, 1, 1);
    result(&mut w, 5, 5);
    assert_eq!(row(&w, 5), [1, 1, 0, 0, 1, 0, 0, 0, 1, 1]);
    assert_eq!(row(&w, 6), [1, 1, 0, 0, 0, 1, 0, 0, 1, 1]);
    assert_eq!(
        (
            w.u8(Region::Clubs62, 62 * 4 + 0x35),
            w.u8(Region::Clubs62, 62 * 5 + 0x35)
        ),
        (1, 1)
    );
    assert_eq!(counters(&w, 5), [0, 0, 1, 1]);
    assert_eq!(counters(&w, 6), [0, 0, 1, 1]);
}

#[test]
fn the_counters_run_and_reset_and_the_best_follows() {
    let mut w = world();
    for (week, gf, ga) in [(5, 2, 0), (6, 1, 0), (7, 0, 1), (9, 3, 3)] {
        fixture(&mut w, week, 1, 2, gf, ga);
        result(&mut w, week as u8, 1);
    }
    assert_eq!(
        counters(&w, 1),
        [0, 0, 2, 1],
        "a defeat then a draw: two games without a win, one without defeat"
    );
    assert_eq!(w.u8(Region::Clubs46, 0xC), 2, "the best run of wins");
    assert_eq!(
        w.u8(Region::Clubs46, 0x12),
        2,
        "the best run without defeat: the two wins"
    );
    assert_eq!(
        w.u8(Region::Clubs46, 0xE),
        1,
        "the best run of defeats: the one defeat"
    );
}

#[test]
fn a_form_row_goes_to_the_first_club_to_reach_a_count_and_a_tie_keeps_it() {
    let mut w = world();
    for c in [1, 3] {
        w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x37, 2); // division 2
    }
    fixture(&mut w, 5, 1, 2, 1, 0);
    result(&mut w, 5, 1);
    fixture(&mut w, 5, 3, 4, 1, 0);
    result(&mut w, 5, 3);
    // division 2's row 1 (consecutive wins): club 1 reached 1 first; club 3 only equals it
    assert_eq!(
        (
            w.u8(Region::State, 0x2F + 4 * 2 + 1),
            w.u8(Region::State, 0x43 + 4 * 2 + 1)
        ),
        (1, 1)
    );
    fixture(&mut w, 6, 3, 4, 1, 0);
    result(&mut w, 6, 3);
    assert_eq!(
        (
            w.u8(Region::State, 0x2F + 4 * 2 + 1),
            w.u8(Region::State, 0x43 + 4 * 2 + 1)
        ),
        (3, 2)
    );
}

fn set_row(w: &mut GuestWorld, c: usize, pts: u8, gf: u16, ga: u16) {
    w.set_u8(Region::Clubs12, 12 * (c - 1) + 1, pts);
    w.set_u16(Region::Clubs12, 12 * (c - 1) + 8, gf);
    w.set_u16(Region::Clubs12, 12 * (c - 1) + 10, ga);
}

fn division(w: &GuestWorld, g: usize) -> Vec<u8> {
    (16 * g..16 * g + 16)
        .map(|i| w.u8(Region::TableOrder, i))
        .collect()
}

#[test]
fn the_table_is_points_then_the_signed_low_byte_of_the_goal_difference_then_goals_for() {
    let mut w = world();
    // clubs 1 ..= 6 level on 10 points
    set_row(&mut w, 1, 10, 20, 10); // +10
    set_row(&mut w, 2, 10, 140, 10); // +130 -> low byte -126
    set_row(&mut w, 3, 10, 30, 20); // +10, more goals for than club 1
    set_row(&mut w, 4, 12, 5, 9); // more points, a worse difference
    set_row(&mut w, 5, 10, 11, 20); // -9
    set_row(&mut w, 6, 8, 50, 0);
    resort(&mut w);
    assert_eq!(&division(&w, 0)[..6], [4, 3, 1, 5, 2, 6]);
}

#[test]
fn the_places_are_written_for_each_of_the_five_divisions() {
    let mut w = world();
    for c in 1..=80usize {
        set_row(&mut w, c, (c % 7) as u8, c as u16, 0);
    }
    resort(&mut w);
    for g in 0..5usize {
        let d = division(&w, g);
        for (place, &c) in d.iter().enumerate() {
            assert_eq!(
                w.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x36),
                place as u8 + 1
            );
            assert_eq!(
                (usize::from(c) - 1) / 16,
                g,
                "a club stays in its division's slice"
            );
        }
        let pts: Vec<u8> = d
            .iter()
            .map(|&c| w.u8(Region::Clubs12, 12 * (usize::from(c) - 1) + 1))
            .collect();
        assert!(pts.windows(2).all(|p| p[0] >= p[1]));
    }
}

#[test]
fn the_round_end_runs_on_a_league_week_and_stops_at_the_cup_and_european_routines() {
    let mut w = world();
    set_row(&mut w, 2, 4, 0, 0);
    w.set_u8(Region::State, 0, 5); // a league week
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.u8(Region::TableOrder, 0), 2);
    let stop = |week: u8| {
        let mut w = world();
        w.set_u8(Region::State, 0, week);
        run(&mut w, &mut guest_rng(), &Inputs::default())
    };
    assert_eq!(stop(2), Ok(()), "a friendly calls nothing here");
    assert_eq!(stop(8), Err(Unported("06E8:15E2")));
    assert_eq!(stop(37), Err(Unported("06E8:1B31")));
    assert_eq!(stop(10), Err(Unported("06E8:1615")));
    assert_eq!(
        stop(27),
        Err(Unported("01EF:41EC")),
        "a European week from 23 to 56 starts with 41EC"
    );
}

#[test]
fn the_active_manager_is_the_last_human_slot() {
    let mut w = world();
    w.set_u8(Region::State, 0, 5);
    w.set_u8(Region::State, 3, 2);
    w.set_u8(Region::HumanClubs, 0, 130);
    w.set_u8(Region::HumanClubs, 1, 20);
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.u8(Region::State, 4), 2);
}

// --- the corpus (the player's own saves; skipped without them, rule 14) ---------------------------------

fn originals() -> Option<std::path::PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

fn corpus(root: &std::path::Path) -> Vec<GuestWorld> {
    let mut out = vec![];
    let mut paths = vec![root.join("One-Nil96/SAVE1.1-0")];
    for e in std::fs::read_dir(root.join("saves")).unwrap() {
        paths.push(e.unwrap().path().join("SAVE1.1-0"));
    }
    for path in paths {
        let Ok(save) = std::fs::read(&path) else {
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
                if let Ok(w) = GuestWorld::load(save.clone(), League::new(data).unwrap()) {
                    out.push(w);
                }
                break;
            }
        }
    }
    out
}

/// F159: every league club's table row and form counters of a saved game are the replay of its played league matches
/// from the calendar and the score bytes; and the table order re-sorts to the saved order's keys.
#[test]
fn the_saved_tables_counters_and_order_re_derive_from_the_results() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let (mut games, mut rows, mut clubs_with_matches) = (0, 0, 0);
    for saved in corpus(&root) {
        let mut w = saved.clone();
        let weeks = 58usize;
        let entry = |w: &GuestWorld, c: usize, k: usize| {
            w.region(Region::Clubs174)[174 * (c - 1) + 3 * (k - 1)..][..3].to_vec()
        };
        let league: Vec<usize> = (1..=176)
            .filter(|&c| (1..=weeks).any(|k| entry(&w, c, k)[0] == 0 && entry(&w, c, k)[1] != 0))
            .collect();
        if league.is_empty() {
            continue;
        }
        // clear the rows and the counters of the league clubs, then replay every played home fixture, week by week
        for &c in &league {
            for i in 0..12 {
                w.set_u8(Region::Clubs12, 12 * (c - 1) + i, 0);
            }
            for i in 0xC..0x14 {
                w.set_u8(Region::Clubs46, 46 * (c - 1) + i, 0);
            }
        }
        let mut rounds = false;
        for k in 1..=weeks {
            for &c in &league {
                let e = entry(&w, c, k);
                if e[0] == 0 && e[1] != 0 && e[2] >> 4 == 4 && e[2] & 0x0F == 1 {
                    result(&mut w, k as u8, c as u8);
                    rounds = true;
                }
            }
        }
        for &c in &league {
            for i in 0..12 {
                assert_eq!(
                    w.u8(Region::Clubs12, 12 * (c - 1) + i),
                    saved.u8(Region::Clubs12, 12 * (c - 1) + i),
                    "club {c}: table row byte {i}"
                );
            }
            // before the season's first league round the counters are what the last season left (F159)
            for i in (0xC..0x14).filter(|_| rounds) {
                assert_eq!(
                    w.u8(Region::Clubs46, 46 * (c - 1) + i),
                    saved.u8(Region::Clubs46, 46 * (c - 1) + i),
                    "club {c}: form counter byte {i:#x}"
                );
            }
            rows += 1;
            clubs_with_matches += usize::from(saved.u8(Region::Clubs12, 12 * (c - 1)) > 0);
        }
        // the order: the saved order's (points, goal difference low byte, goals for) keys come back from a re-sort
        let key = |w: &GuestWorld, c: u8| {
            let b = 12 * (usize::from(c) - 1);
            let (gf, ga) = (
                w.u16(Region::Clubs12, b + 8),
                w.u16(Region::Clubs12, b + 10),
            );
            (
                w.u8(Region::Clubs12, b + 1),
                gf.wrapping_sub(ga) as u8 as i8,
                gf,
            )
        };
        let before: Vec<_> = saved.region(Region::TableOrder)[..80]
            .iter()
            .map(|&c| key(&saved, c))
            .collect();
        let mut r = saved.clone();
        resort(&mut r);
        let after: Vec<_> = r.region(Region::TableOrder)[..80]
            .iter()
            .map(|&c| key(&r, c))
            .collect();
        assert_eq!(before, after, "the saved order's keys");
        games += 1;
    }
    assert!(
        games >= 1 && rows >= 80 && clubs_with_matches >= 1,
        "games {games} rows {rows}"
    );
}
