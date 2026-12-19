//! T189: the European Cup's groups (F197, F198): the group draw, the table rows of the matches, the order's sort, the final's draw and the group payments, on synthetic worlds
//! (no original byte); the corpus test replays the player's own saves' group results and skips without them (rule 14).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::european::European;
use onenil_season::week::european_groups::{
    final_draw, group_draw, group_result, is_group_week, run,
};
use onenil_season::{guest_rng, Inputs, Unported};

/// [designed: T237] The data-segment bytes these scenarios read, stated here: the venue nibbles and prizes `European` reads, the
/// six weeks of the group matches, and a made-up numbering of the twelve ordered pairs of a group (two matches a number, each club
/// once a number: the rule F197 item 3 states, not the original's numbers); the original's tables are not copied.
fn pair_number(i: usize, j: usize) -> u8 {
    let order = [
        (0, 1),
        (2, 3),
        (1, 0),
        (3, 2),
        (0, 2),
        (1, 3),
        (2, 0),
        (3, 1),
        (0, 3),
        (1, 2),
        (3, 0),
        (2, 1),
    ];
    order
        .iter()
        .position(|&p| p == (i, j))
        .map_or(0, |k| 1 + (k / 2) as u8)
}

fn exe() -> onenil_campaign::exe::Exe {
    let numbers: Vec<u8> = (0..4)
        .flat_map(|i| (0..4).map(move |j| pair_number(i, j)))
        .collect();
    onenil_campaign::exe::Exe::synthetic(&[
        (0x113C, &[1, 2]),
        (0x113E, &[0, 2]),
        (0x108A + 12, &[100, 0, 75, 0, 75, 0]),
        (0x032C, &numbers),
        (0xA25C, &[27, 33, 39, 43, 48, 53]),
        // the schedule's kind of the group weeks (5) and of week 22 (6)
        (onenil_season::week::SCHEDULE_AT + 27, &[5]),
        (onenil_season::week::SCHEDULE_AT + 33, &[5]),
        (onenil_season::week::SCHEDULE_AT + 39, &[5]),
        (onenil_season::week::SCHEDULE_AT + 43, &[5]),
        (onenil_season::week::SCHEDULE_AT + 48, &[5]),
        (onenil_season::week::SCHEDULE_AT + 53, &[5]),
        (onenil_season::week::SCHEDULE_AT + 20, &[6]),
        (onenil_season::week::SCHEDULE_AT + 22, &[6]),
        (onenil_season::week::SCHEDULE_AT + 57, &[0]),
        (onenil_season::week::SCHEDULE_AT + 10, &[0]),
        (onenil_season::week::SCHEDULE_AT + 5, &[0]),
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

fn cal(w: &GuestWorld, club: u8, week: u8) -> [u8; 3] {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    [
        w.u8(Region::Clubs174, at),
        w.u8(Region::Clubs174, at + 1),
        w.u8(Region::Clubs174, at + 2),
    ]
}

/// The clubs 2, 4, ... 16 win the second round's two legs (kind 6, weeks 20 and 22); the odd clubs lose.
fn second_round(w: &mut GuestWorld) {
    for t in 0..8u8 {
        let (a, b) = (2 * t + 1, 2 * t + 2);
        for (club, opp, week, venue, gf, ga) in [
            (a, b, 20u8, 1u8, 0u8, 2u8),
            (b, a, 20, 0, 2, 0),
            (b, a, 22, 1, 1, 0),
            (a, b, 22, 0, 0, 1),
        ] {
            let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
            w.set_u8(Region::Clubs174, at, 6);
            w.set_u8(Region::Clubs174, at + 1, opp);
            w.set_u8(Region::Clubs174, at + 2, 0x40 | venue);
            w.set_u8(
                Region::Clubs58,
                58 * (usize::from(club) - 1) + usize::from(week) - 1,
                gf | ga << 4,
            );
        }
    }
}

struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

/// F197 item 2, 3: the eight winners are shuffled (`random(i)` for i = 8 ..= 2) into two groups; every ordered pair once, in the weeks of `DS:0327`; each club is paid 4.
#[test]
fn the_group_draw_shuffles_the_winners_and_writes_the_twenty_four_matches() {
    let mut w = world();
    second_round(&mut w);
    w.set_u16(Region::Seed, 0, 77);
    let mut l = Lcg(77);
    let mut order = [2u8, 4, 6, 8, 10, 12, 14, 16];
    for i in (2..=8usize).rev() {
        let r = l.random(i as u32) as usize;
        order.swap(r - 1, i - 1);
    }
    group_draw(&mut European::new(&mut w, &mut guest_rng()).unwrap()).unwrap();
    assert_eq!(&w.region(Region::Dca6)[..8], &order);
    assert_eq!(&w.region(Region::Dcae)[..8], &[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(w.u16(Region::Seed, 0), l.0);
    // every ordered pair of a group meets once at the first club's home; the weeks follow DS:0327 (27 33 39 43 48 53)
    let weeks = [27u8, 33, 39, 43, 48, 53];
    for group in [&order[..4], &order[4..]] {
        for &a in group {
            for &b in group {
                if a == b {
                    continue;
                }
                let home: Vec<u8> = weeks
                    .iter()
                    .copied()
                    .filter(|&wk| cal(&w, a, wk)[1] == b && cal(&w, a, wk)[2] == 0x01)
                    .collect();
                assert_eq!(home.len(), 1, "{a} hosts {b} once");
                assert_eq!(cal(&w, a, home[0])[0], 6);
                assert_eq!(
                    cal(&w, b, home[0]),
                    [6, a, 0x00],
                    "status 0: a group match never reaches the decider"
                );
            }
        }
    }
    // the made-up numbering's first row: the first club hosts the second in match 1 (week 27), the third in match 3 (week 39), the
    // fourth in match 5 (week 48)
    assert_eq!(
        [
            cal(&w, order[0], 27)[1],
            cal(&w, order[0], 39)[1],
            cal(&w, order[0], 48)[1]
        ],
        [order[1], order[2], order[3]]
    );
    for &c in &order {
        assert_eq!(w.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x34), 4);
    }
}

#[test]
fn the_group_draw_needs_eight_winners() {
    let mut w = world();
    let before = w.image().to_vec();
    assert_eq!(
        group_draw(&mut European::new(&mut w, &mut guest_rng()).unwrap()),
        Err(Unported("06E8:120B"))
    );
    assert_eq!(w.image(), &before[..]);
}

/// F197 item 5: a home win is two points, a draw one each, the venue's counters (`24C3`).
#[test]
fn a_group_match_updates_both_rows() {
    let mut w = world();
    for (i, c) in [3u8, 4, 5, 6, 7, 8, 9, 10].into_iter().enumerate() {
        w.set_u8(Region::Dca6, i, c);
    }
    let set = |w: &mut GuestWorld, home: u8, away: u8, week: u8, gf: u8, ga: u8| {
        let at = 174 * (usize::from(home) - 1) + 3 * (usize::from(week) - 1);
        w.set_u8(Region::Clubs174, at + 1, away);
        w.set_u8(
            Region::Clubs58,
            58 * (usize::from(home) - 1) + usize::from(week) - 1,
            gf | ga << 4,
        );
    };
    let row = |w: &GuestWorld, pos: usize| w.region(Region::Dcb6)[12 * pos..12 * pos + 12].to_vec();
    set(&mut w, 3, 4, 27, 2, 1);
    group_result(&mut w, 3, 27).unwrap();
    assert_eq!(row(&w, 0), vec![1, 2, 1, 0, 0, 0, 0, 0, 2, 0, 1, 0]);
    assert_eq!(row(&w, 1), vec![1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 2, 0]);
    set(&mut w, 5, 6, 27, 1, 1);
    group_result(&mut w, 5, 27).unwrap();
    assert_eq!(
        (row(&w, 2)[1], row(&w, 2)[4], row(&w, 3)[1], row(&w, 3)[5]),
        (1, 1, 1, 1)
    );
    set(&mut w, 7, 8, 27, 0, 3);
    group_result(&mut w, 7, 27).unwrap();
    assert_eq!(
        (row(&w, 4)[1], row(&w, 4)[6], row(&w, 5)[1], row(&w, 5)[3]),
        (0, 1, 2, 1)
    );
    set(&mut w, 40, 3, 27, 0, 0);
    assert_eq!(group_result(&mut w, 40, 27), Err(Unported("1B55:24C3")));
}

/// F198 items 4, 5: the group winners meet in week 57 (one match on neutral ground, status 1, noted in the game record); each group club is paid twice its points.
#[test]
fn the_final_pairs_the_group_winners_and_pays_twice_the_points() {
    let mut w = world();
    for (i, c) in [11u8, 12, 13, 14, 15, 16, 17, 18].into_iter().enumerate() {
        w.set_u8(Region::Dca6, i, c);
        w.set_u8(Region::Dcb6, 12 * i + 1, (i as u8 + 1) * 2); // points 2, 4, ... 16
    }
    // DCAE: the order of each group's positions (best first): group 1 = 3, 1, 2, 4 ; group 2 = 6, 5, 7, 8
    for (i, p) in [3u8, 1, 2, 4, 6, 5, 7, 8].into_iter().enumerate() {
        w.set_u8(Region::Dcae, i, p);
    }
    final_draw(&mut European::new(&mut w, &mut guest_rng()).unwrap()).unwrap();
    assert_eq!((w.u8(Region::State, 9), w.u8(Region::State, 10)), (13, 16));
    assert_eq!(
        (cal(&w, 13, 57), cal(&w, 16, 57)),
        ([6, 16, 0x12], [6, 13, 0x12])
    );
    assert_eq!(
        w.u8(Region::Clubs62, 62 * 12 + 0x34),
        12,
        "club 13: 6 points, paid 12"
    );
    assert_eq!(
        w.u8(Region::Clubs62, 62 * 10 + 0x34),
        4,
        "club 11: 2 points, paid 4"
    );
    // no group table: stops before changing anything
    let mut w = world();
    let before = w.image().to_vec();
    assert_eq!(
        final_draw(&mut European::new(&mut w, &mut guest_rng()).unwrap()),
        Err(Unported("06E8:117C"))
    );
    assert_eq!(w.image(), &before[..]);
}

/// The week handler's group parts: the draw in week 22, the sort in the group weeks (kind 5 above 22, below 57), the final in week 53; `4A8F(0x1B, 1)` of T188 reaches the draw too.
#[test]
fn the_weeks_run_their_group_parts() {
    assert!([27u8, 33, 39, 43, 48, 53]
        .iter()
        .all(|&k| is_group_week(&world(), k)));
    assert!(![20u8, 22, 57, 10, 5]
        .iter()
        .any(|&k| is_group_week(&world(), k)));
    let mut w = world();
    second_round(&mut w);
    w.set_u8(Region::State, 0, 22);
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.u8(Region::Dcae, 7), 8);
    // the sort of a group week
    let mut w = world();
    w.set_u8(Region::State, 0, 27);
    for i in 0..8 {
        w.set_u8(Region::Dcae, i, i as u8 + 1);
    }
    for (i, pts) in [1u8, 5, 3, 2, 0, 0, 0, 0].into_iter().enumerate() {
        w.set_u8(Region::Dcb6, 12 * i + 1, pts);
    }
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(&w.region(Region::Dcae)[..4], &[2, 3, 4, 1]);
    // T188's week-22 round reaches the group draw, then the kinds 7 and 8
    let mut w = world();
    second_round(&mut w);
    for t in 0..4u8 {
        for k in [7u8, 8] {
            let (a, b) = (2 * t + 21 + 8 * (k - 7), 2 * t + 22 + 8 * (k - 7));
            let _ = (a, b);
        }
    }
    w.set_u8(Region::State, 0, 22);
    assert!(
        onenil_season::week::european::run(&mut w, &mut guest_rng(), &Inputs::default()).is_err(),
        "no kind 7 and 8 rounds in this world"
    );
    assert_eq!(w.u8(Region::Dcae, 7), 8, "the group draw ran first");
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

/// F197 E3, E4: in every saved game with a group stage the eight rows are the replay of the played group matches through `24C3`, and the fixtures follow the schedule.
#[test]
fn the_saved_group_rows_are_the_replay_of_their_results() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut games = 0;
    for (name, saved) in corpus(&root) {
        let clubs: Vec<u8> = saved.region(Region::Dca6)[..8].to_vec();
        if clubs.contains(&0) {
            continue;
        }
        let mut w = saved.clone();
        w.region_mut(Region::Dcb6).fill(0);
        let mut played = 0;
        for week in [27u8, 33, 39, 43, 48, 53] {
            for &c in &clubs {
                let e = cal(&saved, c, week);
                if e[0] == 6 && e[2] & 15 == 1 && e[2] >> 4 >= 4 {
                    group_result(&mut w, c, week).unwrap();
                    played += 1;
                }
            }
        }
        assert_eq!(
            w.region(Region::Dcb6),
            saved.region(Region::Dcb6),
            "{name}: the rows after {played} played matches"
        );
        games += 1;
    }
    eprintln!("saved group stages replayed: {games}");
}
