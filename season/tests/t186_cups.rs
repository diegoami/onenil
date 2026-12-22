//! T186: the domestic cups (F186): the first rounds' pools, the later rounds' survivors by the decider's test `1735`, the draw's venues, the payments (1, 2 in the final) and
//! the finalists, on synthetic worlds (no original byte); the corpus test reads the player's own saves and skips without them (rule 14).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::cups::{next_round, run, won, Cups};
use onenil_season::{guest_rng, Inputs, Unported};

/// [designed: T237] The data-segment bytes these scenarios read, stated here: the venue nibbles of a pair and the
/// prizes of the two cup kinds read by `34B1` and the schedule's cup weeks; the original's tables are not copied.
fn exe() -> onenil_campaign::exe::Exe {
    // the competition kind of the cup weeks the scenarios visit (`DS:A26A + week`); the others read as no cup
    let kinds: Vec<(usize, Vec<u8>)> = [
        (8, 3),
        (14, 3),
        (18, 3),
        (23, 4),
        (25, 3),
        (29, 4),
        (31, 3),
        (35, 4),
        (37, 3),
        (41, 4),
        (46, 4),
        (51, 4),
    ]
    .iter()
    .map(|&(week, kind)| (onenil_season::week::SCHEDULE_AT + week, vec![kind]))
    .collect();
    let mut spans: Vec<(usize, &[u8])> = vec![
        (0x113C, &[1, 2]),
        (0x113E, &[0, 2]),
        (0x108A + 6, &[25, 0, 40, 0]),
    ];
    spans.extend(kinds.iter().map(|(o, b)| (*o, b.as_slice())));
    onenil_campaign::exe::Exe::synthetic(&spans)
}

/// A world whose league file gives club `c` the country `country(c)`; the game's country is 9; the list is `1 ..= 176`.
fn world(country: impl Fn(usize) -> u8) -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    for c in 0..176 {
        data[2_934 + c] = country(c + 1);
    }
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

/// A played match of the cup `kind` in `week`: `club` scored `gf`, its opponent `ga`.
fn played(w: &mut GuestWorld, kind: u8, week: u8, club: u8, opp: u8, gf: u8, ga: u8) {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    w.set_u8(Region::Clubs174, at, kind);
    w.set_u8(Region::Clubs174, at + 1, opp);
    w.set_u8(Region::Clubs174, at + 2, 0x41);
    w.set_u8(
        Region::Clubs58,
        58 * (usize::from(club) - 1) + usize::from(week) - 1,
        gf | ga << 4,
    );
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
fn the_next_round_table() {
    assert_eq!([8, 14, 18, 25, 31].map(next_round), [14, 18, 25, 31, 37]);
    assert_eq!([23, 29, 35, 41, 46].map(next_round), [29, 35, 41, 46, 51]);
}

/// F196/F186 item 3: the decider's test: more goals, or the venue nibble 8 (the tie-break mark).
#[test]
fn a_match_is_won_by_goals_or_the_decider_mark() {
    let mut w = world(|_| 9);
    played(&mut w, 3, 8, 1, 2, 2, 1);
    played(&mut w, 3, 8, 2, 1, 1, 2);
    played(&mut w, 3, 8, 3, 4, 1, 1);
    played(&mut w, 3, 8, 4, 3, 1, 1);
    w.set_u8(Region::Clubs174, 174 * 3 + 3 * 7 + 2, 0x81);
    assert!(won(&w, 1, 8) && !won(&w, 2, 8) && !won(&w, 3, 8) && won(&w, 4, 8));
}

/// F186 item 2: the first round of the League Cup is the list's positions 17 ..= 80; the FA Cup's the first 64 home-country clubs in list order.
#[test]
fn the_first_rounds_pools_and_venues() {
    let mut w = world(|_| 9);
    w.set_u16(Region::Seed, 0, 11);
    let mut l = Lcg(11);
    let mut arr: Vec<u8> = std::iter::once(0).chain(17..=80).collect();
    let mut n = 64usize;
    let mut pairs = vec![];
    for _ in 0..32 {
        for _ in 0..2 {
            let r = l.random(n as u32) as usize;
            arr.swap(r, n);
            n -= 1;
        }
        pairs.push((arr[n + 1], arr[n + 2]));
    }
    Cups {
        world: &mut w,
        rng: &mut guest_rng(),
    }
    .round(8, 3)
    .unwrap();
    for (a, b) in pairs {
        assert_eq!(
            cal(&w, a, 8),
            [3, b, 0x11],
            "the drawn marker 1, the home venue 1"
        );
        assert_eq!(cal(&w, b, 8), [3, a, 0x10]);
    }
    assert_eq!(cal(&w, 16, 8)[0], 0, "position 16 is not in the cup");
    assert_eq!(cal(&w, 81, 8)[0], 0);
    assert_eq!(w.u16(Region::Seed, 0), l.0);
    // no payment, no finalists, no prize in the first round
    assert_eq!(w.u8(Region::Clubs62, 62 * 20 + 0x34), 0);
    // the FA Cup: clubs of the home country only, the first 64 in list order (the clubs 1, 3, 5 ... are foreign here)
    let mut w = world(|c| if c % 2 == 1 { 3 } else { 9 });
    Cups {
        world: &mut w,
        rng: &mut guest_rng(),
    }
    .round(0x17, 4)
    .unwrap();
    let drawn: Vec<u8> = (1..=176).filter(|&c| cal(&w, c, 0x17)[0] == 4).collect();
    assert_eq!(drawn, (1..=64).map(|i| 2 * i).collect::<Vec<u8>>());
}

/// F186 items 3-5: the survivors are the winners in list order, each paid 1 (2 in the final), the pairs drawn with the venues 0x11 / 0x10 (a single match 0x12 / 0x12).
#[test]
fn a_later_round_pays_the_winners_and_draws_them() {
    let mut w = world(|_| 9);
    // week 31 (kind 3, 4 survivors) from the eight clubs of week 25: the odd clubs win
    for t in 0..4u8 {
        played(&mut w, 3, 25, 2 * t + 1, 2 * t + 2, 2, 0);
        played(&mut w, 3, 25, 2 * t + 2, 2 * t + 1, 0, 2);
    }
    w.set_u16(Region::Seed, 0, 5);
    Cups {
        world: &mut w,
        rng: &mut guest_rng(),
    }
    .round(31, 3)
    .unwrap();
    for c in [1u8, 3, 5, 7] {
        assert_eq!(w.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x34), 1);
        assert_eq!(w.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x35), 1);
        assert_eq!(cal(&w, c, 31)[0], 3);
    }
    assert_eq!(w.u8(Region::Clubs62, 62 + 0x34), 0, "a loser is not paid");
    assert!([cal(&w, 1, 31)[2], cal(&w, 3, 31)[2]]
        .iter()
        .all(|v| v >> 4 == 1));
    // the final (week 37, two survivors): paid 2, noted for the game record (+0xF, +0x10), one match on neutral ground
    let mut w = world(|_| 9);
    played(&mut w, 3, 31, 5, 6, 3, 0);
    played(&mut w, 3, 31, 6, 5, 0, 3);
    played(&mut w, 3, 31, 7, 8, 1, 0);
    played(&mut w, 3, 31, 8, 7, 0, 1);
    Cups {
        world: &mut w,
        rng: &mut guest_rng(),
    }
    .round(37, 3)
    .unwrap();
    assert_eq!(
        (w.u8(Region::State, 0x0F), w.u8(Region::State, 0x10)),
        (5, 7)
    );
    assert_eq!(w.u8(Region::Clubs62, 62 * 4 + 0x34), 2);
    assert_eq!((cal(&w, 5, 37)[2], cal(&w, 7, 37)[2]), (0x12, 0x12));
}

/// F186 item 6 / `34B1`: a human manager whose club is drawn into a later round is paid the cup's prize; not in the first round.
#[test]
fn a_human_club_in_the_draw_is_paid_the_cups_prize() {
    let mut w = world(|_| 9);
    for t in 0..4u8 {
        played(&mut w, 4, 41, 2 * t + 1, 2 * t + 2, 2, 0);
        played(&mut w, 4, 41, 2 * t + 2, 2 * t + 1, 0, 2);
    }
    w.set_u8(Region::HumanClubs, 0, 3);
    w.set_u8(Region::State, 3, 1);
    Cups {
        world: &mut w,
        rng: &mut guest_rng(),
    }
    .round(46, 4)
    .unwrap();
    assert_eq!(w.i32(Region::Managers, 0x22), 40 * 1000);
}

/// The stops, before anything changes: too few winners (also in the rounds that pair friendlies), a week that is no round.
#[test]
fn the_unread_draw_screen_and_bad_pools_stop_cleanly() {
    let mut w = world(|_| 9);
    let before = w.image().to_vec();
    for (week, kind) in [(14u8, 3u8), (18, 3), (25, 3), (29, 4), (35, 4), (41, 4)] {
        assert_eq!(
            Cups {
                world: &mut w,
                rng: &mut guest_rng()
            }
            .round(week, kind),
            Err(Unported("06E8:0A44"))
        );
    }
    assert_eq!(
        Cups {
            world: &mut w,
            rng: &mut guest_rng()
        }
        .round(9, 3),
        Err(Unported("06E8:0AD1"))
    );
    assert_eq!(
        Cups {
            world: &mut w,
            rng: &mut guest_rng()
        }
        .round(31, 3),
        Err(Unported("06E8:0A44"))
    );
    assert_eq!(w.image(), &before[..]);
}

/// The week handler: a cup week that is not a final draws the next round; other weeks do nothing.
#[test]
fn the_week_handler_draws_the_next_round() {
    let mut w = world(|_| 9);
    w.set_u8(Region::State, 0, 8);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("06E8:0A44"))
    );
    for week in [37u8, 51, 5, 12] {
        let mut w = world(|_| 9);
        w.set_u8(Region::State, 0, week);
        let before = w.image().to_vec();
        run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
        assert_eq!(w.image(), &before[..], "week {week}");
    }
    let mut w = world(|_| 9);
    for t in 0..4u8 {
        played(&mut w, 3, 25, 2 * t + 1, 2 * t + 2, 2, 0);
        played(&mut w, 3, 25, 2 * t + 2, 2 * t + 1, 0, 2);
    }
    w.set_u8(Region::State, 0, 25);
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(cal(&w, 1, 31)[0], 3);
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

/// F186 R2: in every saved game the winners of a played cup round (by `1735`) are exactly the clubs drawn into the next round.
#[test]
fn the_saved_cup_rounds_advance_their_winners() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut rounds = 0;
    for (name, w) in corpus(&root) {
        for (kind, chain) in [
            (3u8, [8u8, 14, 18, 25, 31, 37]),
            (4, [23, 29, 35, 41, 46, 51]),
        ] {
            for pair in chain.windows(2) {
                let (prev, next) = (pair[0], pair[1]);
                let entrants: Vec<u8> = (1..=176u8)
                    .filter(|&c| cal(&w, c, prev)[0] == kind && cal(&w, c, prev)[1] != 0)
                    .collect();
                let drawn: Vec<u8> = (1..=176u8)
                    .filter(|&c| cal(&w, c, next)[0] == kind && cal(&w, c, next)[1] != 0)
                    .collect();
                if entrants.is_empty()
                    || drawn.is_empty()
                    || !entrants.iter().all(|&c| cal(&w, c, prev)[2] >> 4 >= 4)
                {
                    continue;
                }
                let winners: Vec<u8> = entrants.into_iter().filter(|&c| won(&w, c, prev)).collect();
                assert_eq!(winners, drawn, "{name}: kind {kind}, week {prev} -> {next}");
                rounds += 1;
            }
        }
    }
    eprintln!("rounds checked: {rounds}");
    assert!(rounds > 0);
}
