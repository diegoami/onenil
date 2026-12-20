//! T196: the new season's head (F171, F179, F181, F184, F185, F186): the calendar (a sixteen-club division's 30 league rounds and the friendlies), the continental cups' entrants and
//! the head's order and stops, on synthetic worlds (no original byte); the corpus test compares with the player's own week-0 save and skips without it (rule 14).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::season_end::head::{run, Head};
use onenil_season::{guest_rng, Inputs, Unported};

/// A world whose league file gives club `c` the country `country(c)`; the game's country is 9; the list is `1 ..= 176`; ranks follow the list.
/// [designed: T237, CLAUDE.md rule 17] The head reads the round matrix, the group offsets, the league weeks and the schedule
/// from the player's own `1-0.EXE`: these scenarios need it whole (a made-up round-robin would not test F181), so they read
/// it from `.cache` (`ONENIL_ORIGINALS` overrides) and skip without it (rule 14: no byte of it is kept here).
fn real_exe() -> Option<std::sync::Arc<onenil_campaign::exe::Exe>> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"));
    let path = root.join("One-Nil96").join("1-0.EXE");
    if !path.exists() {
        eprintln!("skipped: no 1-0.EXE under .cache (rule 14)");
        return None;
    }
    onenil_campaign::exe::Exe::load(path)
        .ok()
        .map(std::sync::Arc::new)
}

/// [designed: T237] A synthetic data segment for the calendar scenarios, built by code from F181's rule: the 16 x 16 round
/// matrix of a sixteen-club double round robin (the circle method: club pair `{i, j}` meets in round `r`, the home leg in `r`,
/// the away leg in `r + 15`, so 30 rounds, one match per club per round), the eleven groups' offsets (16 apart), the weeks of
/// the 30 league rounds (5 ..= 34), four friendly rounds, and the block-swap starts of `1B55:3C82` (blocks of eight,
/// 16 apart). Made up, not the original's numbers: the rule is what the scenarios test.
fn synthetic_exe() -> std::sync::Arc<onenil_campaign::exe::Exe> {
    let round = |i: usize, j: usize| -> u8 {
        // 0-based clubs; the unordered round 1 ..= 15
        let r = if i == 15 {
            (2 * j) % 15
        } else if j == 15 {
            (2 * i) % 15
        } else {
            (i + j) % 15
        } as u8
            + 1;
        if i < j {
            r
        } else {
            r + 15
        }
    };
    let mut matrix = vec![0u8; 256];
    for i in 0..16 {
        for j in 0..16 {
            if i != j {
                matrix[16 * i + j] = round(i, j);
            }
        }
    }
    let offsets: Vec<u8> = (0..=11).map(|g| 16 * g.max(1) as u8 - 16).collect();
    let weeks: Vec<u8> = (0..32)
        .map(|r| if r == 0 { 0 } else { r as u8 + 4 })
        .collect();
    // the block-swap starts: x = 1 + 16 (k - 1), y = x + 8, for each of the three draws a (6 per draw)
    let xs: Vec<u8> = (0..18).map(|n| 1 + 16 * (n % 6) as u8).collect();
    let ys: Vec<u8> = xs.iter().map(|x| x + 8).collect();
    std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[
        (0x1140, &xs),
        (0x1152, &ys),
        (0x1164, &matrix),
        (0x1263, &offsets),
        (0x126F + 1, &[6, 7, 8, 9]),
        (0x89FD, &weeks),
        // the venue nibbles of a pair (F197 item 4), read by `write_pair`
        (0x113C, &[1, 2]),
        (0x113E, &[0, 2]),
    ]))
}

fn world(country: impl Fn(usize) -> u8) -> Option<GuestWorld> {
    world_with(real_exe()?, country)
}

fn world_with(
    exe: std::sync::Arc<onenil_campaign::exe::Exe>,
    country: impl Fn(usize) -> u8,
) -> Option<GuestWorld> {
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
        .with_exe(exe);
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
        w.set_u8(Region::Clubs62, 62 * i + 0x33, i as u8 + 1);
        w.set_u8(Region::Clubs62, 62 * i + 0x38, 10);
    }
    w.set_u8(Region::State, 1, 1);
    Some(w)
}

fn cal(w: &GuestWorld, club: usize, week: usize) -> [u8; 3] {
    let at = 174 * (club - 1) + 3 * (week - 1);
    [
        w.u8(Region::Clubs174, at),
        w.u8(Region::Clubs174, at + 1),
        w.u8(Region::Clubs174, at + 2),
    ]
}

/// An independent copy of the game's generator (F175).
struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

/// F181 item 3: every club of the first five groups of sixteen (positions 1 ..= 80) plays 30 league rounds, 15 at home and 15 away, every other club of its group twice (home and away),
/// at the week of its round; a club below position 80 has no league entry.
fn a_sixteen_club_division_has_thirty_league_rounds_case(mut w: GuestWorld) {
    w.set_u16(Region::Seed, 0, 5);
    Head::new(&mut w, &mut guest_rng()).unwrap().calendar();
    // the week of league round r: DS:89FD + r, read from the executable
    let league_weeks: Vec<usize> = w
        .ds(0x89FD + 1, 30)
        .unwrap()
        .iter()
        .map(|&k| usize::from(k))
        .collect();
    for group in 0..5usize {
        for c in 1..=16usize {
            let club = 16 * group + c;
            let mut opponents = vec![];
            let (mut home, mut away) = (0, 0);
            for &week in &league_weeks {
                let e = cal(&w, club, week);
                assert_eq!(
                    e[0], 0,
                    "club {club} week {week}: a league match (kind 0) with an opponent"
                );
                assert!(e[1] != 0, "club {club} plays in week {week}");
                assert!((16 * group + 1..=16 * group + 16).contains(&usize::from(e[1])));
                assert_eq!(
                    cal(&w, usize::from(e[1]), week)[1],
                    club as u8,
                    "the pair is mutual"
                );
                match e[2] {
                    1 => home += 1,
                    0 => away += 1,
                    v => panic!("venue {v}"),
                }
                opponents.push(e[1]);
            }
            assert_eq!((home, away), (15, 15));
            opponents.sort_unstable();
            let mut expected: Vec<u8> = (16 * group + 1..=16 * group + 16)
                .filter(|&o| o != club)
                .flat_map(|o| [o as u8, o as u8])
                .collect();
            expected.sort_unstable();
            assert_eq!(
                opponents, expected,
                "every other club of the division twice"
            );
        }
    }
    assert!(
        (5..=56).all(|week| cal(&w, 81, week)[1] == 0),
        "a club below position 80 has no league entry"
    );
}

/// F181 item 2: the friendlies of the weeks 1-4: every club has a kind 1 entry in each of them (176 x 4), the list is unchanged afterwards, one draw `random(3)`.
fn the_friendlies_fill_the_first_four_weeks_and_leave_the_list_case(mut w: GuestWorld) {
    w.set_u16(Region::Seed, 0, 99);
    let mut l = Lcg(99);
    l.random(3);
    Head::new(&mut w, &mut guest_rng()).unwrap().calendar();
    for club in 1..=176usize {
        for week in 1..=4usize {
            let e = cal(&w, club, week);
            assert_eq!(e[0], 1, "club {club} week {week}");
            assert!(e[1] != 0 && usize::from(e[1]) != club);
            assert_eq!(cal(&w, usize::from(e[1]), week)[1], club as u8);
        }
    }
    assert_eq!(
        (0..176)
            .map(|i| w.u8(Region::TableOrder, i))
            .collect::<Vec<_>>(),
        (1..=176).collect::<Vec<u8>>()
    );
    assert_eq!(w.u16(Region::Seed, 0), l.0);
}

fn the_human_clubs_are_marked_case(mut w: GuestWorld) {
    w.set_u8(Region::HumanClubs, 0, 7);
    Head::new(&mut w, &mut guest_rng()).unwrap().calendar();
    assert_eq!(w.u8(Region::Clubs62, 62 * 6 + 0x3A), 1);
    assert_eq!(w.u8(Region::Clubs62, 62 * 8 + 0x3A), 0);
}

fn foreign_pool(c: usize) -> u8 {
    if c > 80 {
        1 + (c % 25) as u8
    } else {
        9
    }
}

/// F184: the three continental cups of 32: the seeds (the list's 1-4 and 17 for kind 6, 5-8 for kind 7, 9-16 and 18 for kind 8), the qualified clubs, the pool of other countries under the
/// quota, paired for week 10 with the second legs in week 12; the calendar's default kinds written, the old tables cleared.
#[test]
fn the_continental_cups_are_filled_and_drawn() {
    let Some(mut w) = world(foreign_pool) else {
        return;
    };
    w.set_u8(Region::State, 1, 1);
    w.set_u16(Region::Seed, 0, 321);
    w.set_u8(Region::Clubs62, 62 * 5 + 0x38, 6); // club 6 has qualified for the European Cup (kind 6) ...
    w.region_mut(Region::Clubs58).fill(7);
    w.region_mut(Region::Dcb6).fill(7);
    Head::new(&mut w, &mut guest_rng())
        .unwrap()
        .entrants()
        .unwrap();
    assert!(
        w.region(Region::Clubs58).iter().all(|&b| b == 0)
            && w.region(Region::Dcb6).iter().all(|&b| b == 0),
        "the tables are cleared"
    );
    // the default kinds of the calendar (the schedule): kind 5 in the weeks 10 and 12 for a club that is not in a cup
    assert_eq!(cal(&w, 150, 30)[0], 0);
    assert_eq!(cal(&w, 150, 3)[0], 1);
    for kind in [6u8, 7, 8] {
        let entrants: Vec<usize> = (1..=176)
            .filter(|&c| cal(&w, c, 10)[0] == kind && cal(&w, c, 10)[1] != 0)
            .collect();
        assert_eq!(entrants.len(), 32, "kind {kind}: 32 entrants in week 10");
        for &c in &entrants {
            let e = cal(&w, c, 10);
            assert_eq!(e[2] >> 4, 0, "status 0: a first leg");
            assert_eq!(cal(&w, usize::from(e[1]), 10)[1], c as u8);
            if e[2] & 15 == 0 {
                assert_eq!(
                    cal(&w, c, 12),
                    [kind, e[1], 0x11],
                    "the away club hosts the second leg"
                );
            }
        }
    }
    // the seeds are in: the list's positions 1-4 and 17 for the European Cup, 5-8 for the Cup Winners' Cup, 9-16 and 18 for the UEFA Cup
    for c in [1usize, 2, 3, 4, 17] {
        assert_eq!(cal(&w, c, 10)[0], 6);
    }
    for c in [5usize, 7, 8] {
        assert_eq!(cal(&w, c, 10)[0], 7);
    }
    assert_eq!(cal(&w, 18, 10)[0], 8);
    assert_eq!(
        cal(&w, 6, 10)[0],
        6,
        "a qualified club enters its cup (club 6 is of the home country, not drawn from the pool)"
    );
}

/// F184: the home-country clubs are never drawn from the pool; with too few foreign clubs the original pairs stale bytes: stops.
#[test]
fn a_pool_without_enough_foreign_clubs_stops() {
    let Some(mut w) = world(|_| 9) else {
        return;
    };
    w.set_u8(Region::State, 1, 1);
    assert_eq!(
        Head::new(&mut w, &mut guest_rng()).unwrap().entrants(),
        Err(Unported("06E8:0DCC"))
    );
}

/// The head's stops: the first season (the new game's players, T206) before anything changes.
#[test]
fn the_first_season_stops_before_anything_changes() {
    let Some(mut w) = world(foreign_pool) else {
        return;
    };
    w.set_u8(Region::State, 1, 0);
    let before = w.image().to_vec();
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("1B55:6284"))
    );
    assert_eq!(w.image(), &before[..]);
}

/// The head's order, on a world that has played one season: week 0, season 2, the history record (year 1997), the entrants, the calendar, the levels, the cups' first rounds, `+0x38` = 10,
/// the ratings; a human manager whose club is below the fifth level stops it (`01EF:291E`).
#[test]
fn a_new_season_runs_the_head_in_order() {
    let Some(mut w) = world(foreign_pool) else {
        return;
    };
    w.set_u8(Region::State, 0, 0x3A);
    w.set_u8(Region::State, 1, 1);
    w.set_u8(Region::State, 3, 0);
    for i in 0..176 {
        w.set_u8(Region::Clubs62, 62 * i + 0x37, 0);
    }
    for c in 1..=176usize {
        for j in 0..3 {
            w.set_u8(
                Region::Clubs62,
                62 * (c - 1) + 0x3B + j,
                1 + ((c - 1) / 20) as u8 + 0,
            );
        }
    }
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!((w.u8(Region::State, 0), w.u8(Region::State, 1)), (0, 2));
    assert_eq!(w.u16(Region::Dcbc, 0x27), 1997);
    // levels follow the list: position 20 is level 1, place 4
    let c20 = usize::from(w.u8(Region::TableOrder, 19));
    assert_eq!(
        (
            w.u8(Region::Clubs62, 62 * (c20 - 1) + 0x37),
            w.u8(Region::Clubs62, 62 * (c20 - 1) + 0x36)
        ),
        (1, 4)
    );
    assert!((1..=176usize).all(|c| w.u8(Region::Clubs62, 62 * (c - 1) + 0x38) == 10));
    // the League Cup's first round is drawn into week 8, the FA Cup's into week 23
    assert_eq!(
        (1..=176usize)
            .filter(|&c| cal(&w, c, 8)[0] == 3 && cal(&w, c, 8)[1] != 0)
            .count(),
        64
    );
    assert_eq!(
        (1..=176usize)
            .filter(|&c| cal(&w, c, 23)[0] == 4 && cal(&w, c, 23)[1] != 0)
            .count(),
        64
    );
    // a human manager at a club below the fifth level
    let Some(mut w2) = world(foreign_pool) else {
        return;
    };
    w2.set_u8(Region::State, 1, 1);
    w2.set_u8(Region::State, 3, 1);
    w2.set_u8(Region::HumanClubs, 0, 170);
    for c in 1..=176usize {
        for j in 0..3 {
            w2.set_u8(
                Region::Clubs62,
                62 * (c - 1) + 0x3B + j,
                1 + ((c - 1) / 20) as u8,
            );
        }
    }
    assert_eq!(
        run(&mut w2, &mut guest_rng(), &Inputs::default()),
        Err(Unported("01EF:291E"))
    );
}

// --- the corpus (the player's own saves; skipped without them, rule 14) ---------------------------------

fn originals() -> Option<std::path::PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

fn load(root: &std::path::Path, save: &std::path::Path) -> Option<GuestWorld> {
    let save = std::fs::read(save).ok()?;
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
            let exe =
                onenil_campaign::exe::Exe::load(root.join("One-Nil96").join("1-0.EXE")).ok()?;
            return GuestWorld::load(save, League::new(data).unwrap())
                .ok()
                .map(|w| w.with_exe(std::sync::Arc::new(exe)));
        }
    }
    None
}

/// F181 against the original's week-0 game: its calendar's friendlies (weeks 1-4) and league rounds are the port's, from the game's own list and ranks, with the draw `random(3)` = 3.
#[test]
fn the_original_week_zero_calendar_is_the_ports() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let Some(after) = load(&root, &root.join("saves/new-season/SAVE1.1-0")) else {
        eprintln!("skipped: the week-0 game is not in .cache");
        return;
    };
    // a seed whose first `random(3)` is 3
    let seed = (0..=u16::MAX).find(|&s| Lcg(s).random(3) == 3).unwrap();
    let mut w = after.clone();
    w.region_mut(Region::Clubs174).fill(0);
    w.set_u16(Region::Seed, 0, seed);
    Head::new(&mut w, &mut guest_rng()).unwrap().calendar();
    let league_weeks: Vec<usize> = w
        .ds(0x89FD + 1, 30)
        .unwrap()
        .iter()
        .map(|&k| usize::from(k))
        .collect();
    let (mut friendlies, mut league) = (0, 0);
    for club in 1..=176usize {
        for week in (1..=4usize).chain(league_weeks.iter().copied()) {
            let (mine, theirs) = (cal(&w, club, week), cal(&after, club, week));
            if mine[0] == 0 && mine[1] == 0 {
                continue; // a club below position 80 has no league entry
            }
            assert_eq!(mine, theirs, "club {club} week {week}");
            if week <= 4 {
                friendlies += 1
            } else {
                league += 1
            }
        }
    }
    eprintln!("compared: {friendlies} friendlies, {league} league entries");
    assert!(friendlies == 704 && league == 2400);
}

#[test]
fn a_sixteen_club_division_has_thirty_league_rounds_on_a_synthetic_round_robin() {
    a_sixteen_club_division_has_thirty_league_rounds_case(
        world_with(synthetic_exe(), |_| 9).unwrap(),
    );
}

#[test]
fn a_sixteen_club_division_has_thirty_league_rounds_on_the_players_exe() {
    if let Some(w) = world(|_| 9) {
        a_sixteen_club_division_has_thirty_league_rounds_case(w);
    }
}

#[test]
fn the_friendlies_fill_the_first_four_weeks_and_leave_the_list_on_a_synthetic_round_robin() {
    the_friendlies_fill_the_first_four_weeks_and_leave_the_list_case(
        world_with(synthetic_exe(), |_| 9).unwrap(),
    );
}

#[test]
fn the_friendlies_fill_the_first_four_weeks_and_leave_the_list_on_the_players_exe() {
    if let Some(w) = world(|_| 9) {
        the_friendlies_fill_the_first_four_weeks_and_leave_the_list_case(w);
    }
}

#[test]
fn the_human_clubs_are_marked_on_a_synthetic_round_robin() {
    the_human_clubs_are_marked_case(world_with(synthetic_exe(), |_| 9).unwrap());
}

#[test]
fn the_human_clubs_are_marked_on_the_players_exe() {
    if let Some(w) = world(|_| 9) {
        the_human_clubs_are_marked_case(w);
    }
}
