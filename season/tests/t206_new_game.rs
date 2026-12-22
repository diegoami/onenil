//! T206: the new game's world, milestone 1: the staff table (`01EF:3CB1`, F183). Synthetic images only.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::{guest_rng, new_game};

fn world(ranks: impl Fn(usize) -> u8) -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).unwrap()).unwrap();
    for club in 0..176 {
        w.set_u8(Region::Clubs62, 62 * club + 0x33, ranks(club));
    }
    w
}

/// Five staff kinds of 200: kind and club, the clubs' staff words, the ratings in their windows, 1,880 draws.
#[test]
fn the_staff_table_has_five_kinds_of_200_entries() {
    let mut w = world(|c| (c % 176 + 1) as u8);
    let mut rng = guest_rng();
    new_game::staff_table(&mut w, &mut rng);
    assert_eq!(rng.draw_count(), 5 * (176 * 2 + 24));
    for kind in 0..5usize {
        for n in 1..=200usize {
            let i = 200 * kind + n;
            let e = w.region(Region::Dcc8)[4 * i..4 * i + 4].to_vec();
            assert_eq!(usize::from(e[3]), kind, "kind of {i}");
            if n <= 176 {
                assert_eq!(usize::from(e[0]), n, "club of {i}");
                let word = w.u16(Region::Clubs62, 62 * (n - 1) + 0x28 + 2 * kind);
                assert_eq!(usize::from(word), i, "staff word of club {n}, kind {kind}");
                let rank = n as i32; // the rank the world gave club n
                let base = 177 - rank - if kind == 1 { 32 } else { 0 };
                let (lo, hi) = ((base - 31).clamp(1, 176), (base + 31).clamp(1, 176));
                assert!(
                    (lo..=hi).contains(&i32::from(e[2])),
                    "rating {} of {i} outside {lo}..={hi}",
                    e[2]
                );
            } else {
                assert_eq!(e[0], 0, "free entry {i}");
                assert!((1..=44).contains(&e[2]), "free rating {} of {i}", e[2]);
            }
        }
    }
}

/// The draws are in table order, so a replay of the same seed gives the same table; another seed another.
#[test]
fn the_ratings_follow_the_draws() {
    let run = |seed: u16| {
        let mut w = world(|c| (c % 176 + 1) as u8);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        new_game::staff_table(&mut w, &mut rng);
        w.region(Region::Dcc8).to_vec()
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7), run(8));
}

/// Kind 1 is 32 lower: with every rank equal and the draws replayed, only the stated offset differs.
#[test]
fn the_kind_one_ratings_are_32_lower() {
    let mut w = world(|_| 100);
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), 1234);
    new_game::staff_table(&mut w, &mut rng);
    // 177 - 100 = 77 for the other kinds, 45 for kind 1; both windows are +-31 around the base
    for n in 1..=176usize {
        let r1 = i32::from(w.region(Region::Dcc8)[4 * (200 + n) + 2]);
        assert!((14..=76).contains(&r1), "kind 1 rating {r1}");
        let r0 = i32::from(w.region(Region::Dcc8)[4 * n + 2]);
        assert!((46..=108).contains(&r0), "kind 0 rating {r0}");
    }
}

/// A synthetic executable with the tables a new game's players read: no original byte, values of the test's own.
fn exe() -> onenil_campaign::exe::Exe {
    let rows: Vec<u8> = (0..14 * 32).map(|i| (i % 14) as u8).collect();
    let slots: Vec<u8> = (0..21).map(|i| (i % 13 + 1) as u8).collect();
    onenil_campaign::exe::Exe::synthetic(&[
        (0xA262, &[17, 16, 15, 14, 13, 12, 16]),
        (0x9404, &rows),
        (0x0D84, &slots),
        (0x0DA4, &[1]),
        (0x12CE, &[22, 23]),
        (0x12CF, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]),
        (0x12DE, &[20, 21]),
        (0x12E3, &[1; 21]),
        (0x1312, &[20, 1, 2, 3, 4, 5]),
    ])
}

fn world_with_exe(level: u8) -> GuestWorld {
    let mut w = world(|c| (c % 176 + 1) as u8).with_exe(std::sync::Arc::new(exe()));
    for club in 0..176 {
        w.set_u8(Region::Clubs62, 62 * club + 0x37, level);
    }
    for id in 1..=3520usize {
        w.set_u8(Region::Players8, 8 * id + 1, 24);
        w.set_u8(Region::Players8, 8 * id + 3, 120);
    }
    w
}

/// The ids are 20 (c - 1) + k, the squad size follows the club's level, each player knows his club, and the seed is the
/// last player's id until his words are drawn.
#[test]
fn a_new_games_players_have_ids_by_club_and_slot() {
    let mut w = world_with_exe(3);
    let mut rng = guest_rng();
    new_game::players(&mut w, &mut rng).unwrap();
    for club in 1..=176usize {
        assert_eq!(w.u8(Region::Clubs62, 62 * (club - 1) + 0x32), 14);
        for k in 1..=14usize {
            let id = 20 * (club - 1) + k;
            assert_eq!(
                usize::from(w.u16(Region::Clubs62, 62 * (club - 1) + 2 * (k - 1))),
                id
            );
            assert_eq!(usize::from(w.u8(Region::Players8, 8 * id)), club);
        }
        assert_eq!(
            w.u16(Region::Clubs62, 62 * (club - 1) + 2 * 16),
            0,
            "no seventeenth word"
        );
    }
}

/// The base rating is read from the world; with none and `DS:0DA4` clear the original reads `[DS:D78F]`, which nothing
/// here writes: the build stops there instead of inventing it.
#[test]
fn a_player_without_a_base_rating_stops_at_the_unwritten_byte() {
    let mut w = world_with_exe(0);
    w.set_u8(Region::Players8, 8 + 3, 0);
    let flag_clear = onenil_campaign::exe::Exe::synthetic(&[
        (0xA262, &[17, 16, 15, 14, 13, 12, 16]),
        (0x9404, &vec![0u8; 14 * 32]),
        (0x0D84, &[1u8; 21]),
        (0x0DA4, &[0]),
        (0x12CE, &[22, 23]),
        (0x12CF, &[1; 14]),
        (0x12DE, &[20, 21]),
        (0x12E3, &[1; 21]),
        (0x1312, &[20, 1, 2, 3, 4, 5]),
    ]);
    let mut w = w.with_exe(std::sync::Arc::new(flag_clear));
    let stop = new_game::players(&mut w, &mut guest_rng());
    assert_eq!(stop, Err(onenil_season::Unported("DS:D78F")));
}

/// The builder's own writes: the human clubs cleared, the state's bytes, the places' bytes from the executable's tables and
/// the 0x25-byte block copied from +0xA8 to +0xCD.
#[test]
fn the_builders_own_writes() {
    let mut spans: Vec<(usize, Vec<u8>)> = vec![(0x2A1 + 0x11, vec![71, 72, 73, 74])];
    spans.push((0x93F7, (0..40).map(|i| 100 + i as u8).collect()));
    let refs: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    let mut w = world(|_| 1).with_exe(std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(
        &refs,
    )));
    for i in 0..176usize {
        w.set_u8(Region::TableOrder, i, (176 - i) as u8);
    }
    w.set_u8(Region::HumanClubs, 0, 9);
    w.set_u8(Region::State, 0xA8 + 3, 55);
    new_game::builder_writes(&mut w).unwrap();
    assert_eq!(w.u8(Region::HumanClubs, 0), 0);
    assert_eq!(w.u8(Region::State, 4), 1);
    assert_eq!(w.u8(Region::State, 2), 7);
    // place 0x11 holds club 176 - 16 = 160
    assert_eq!(w.u8(Region::Clubs62, 62 * 159 + 0x38), 71);
    assert_eq!(w.u8(Region::Clubs62, 62 * 156 + 0x38), 74);
    assert_eq!(
        w.u8(Region::Clubs62, 62 * 175 + 0x39),
        100,
        "formation byte 0 of the empty league block"
    );
    for k in [0x18usize, 0x19, 0x15, 0x04, 0x1D, 0x24] {
        assert_eq!(w.u8(Region::State, 0xA8 + k), 1);
        assert_eq!(w.u8(Region::State, 0xCD + k), 1, "copied to +0xCD");
    }
    assert_eq!(w.u8(Region::State, 0xCD + 3), 55);
}

/// Every unread step of the build stops, naming itself.
#[test]
fn every_unread_step_stops_naming_it() {
    use onenil_season::new_game::{build, managers, Answers};
    use onenil_season::Unported;
    let mut w = world(|_| 1);
    let mut rng = guest_rng();
    assert_eq!(
        build(&mut w, &mut rng, &Answers::default()),
        Err(Unported("start seed (A11)"))
    );
    let start = Answers {
        start_seed: Some(1),
        ..Answers::default()
    };
    assert_eq!(build(&mut w, &mut rng, &start), Err(Unported("26C9:181A")));
    // the manager loop: no club answered, club 0, then a club (the staff word goes to the state, 0006:0AA0 stops)
    w.set_u8(Region::State, 3, 1);
    assert_eq!(
        managers(&mut w, &Answers::default()),
        Err(Unported("0006:07A1"))
    );
    let zero = Answers {
        clubs: vec![0],
        ..Answers::default()
    };
    assert_eq!(managers(&mut w, &zero), Err(Unported("26C9:0116")));
    w.set_u16(Region::Clubs62, 62 * 4 + 0x28, 0x1234);
    let five = Answers {
        clubs: vec![5],
        ..Answers::default()
    };
    assert_eq!(managers(&mut w, &five), Err(Unported("0006:0AA0")));
    assert_eq!(w.u8(Region::HumanClubs, 0), 5);
    assert_eq!(w.u16(Region::State, 5), 0x1234);
    assert_eq!(w.u8(Region::State, 4), 1);
}

/// F399: the seed at a clock is `hour << 8 | minute` (the seconds are never read); the title state's seed is 12:29.
#[test]
fn the_seed_is_the_clocks_hour_and_minute() {
    use onenil_season::new_game::{clock_seed, Answers, TITLE_STATE_SEED};
    assert_eq!(clock_seed(10, 0), 2_560);
    assert_eq!(clock_seed(10, 1), 2_561);
    assert_eq!(clock_seed(11, 0), 2_816);
    assert_eq!(TITLE_STATE_SEED, 3_101);
    let a = Answers::with_clocks((12, 29), (10, 0), vec![5]);
    assert_eq!((a.start_seed, a.randomize_seed), (Some(3_101), Some(2_560)));
}

/// F351, F399, F411: the loader's pairs: player `k`'s age is the league file's R20 byte `2k - 2`, his base rating `2k - 1`; no other
/// byte of the records changes. R20 is the last 7,840 bytes of the file, so a longer pool moves it with it.
#[test]
fn the_loader_puts_the_league_files_pairs_in_the_records() {
    for n in [40usize, 70] {
        let len = 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 176 + 3_920 * 2;
        let mut data = vec![0u8; len];
        data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
        for (i, b) in data[len - 7_840..].iter_mut().enumerate() {
            *b = (i % 253) as u8 + 1;
        }
        let pairs = data[len - 7_840..].to_vec();
        let mut save = vec![0u8; SAVE_SIZE];
        save[..3].copy_from_slice(&data[..3]);
        let mut w = GuestWorld::load(save, League::new(data).unwrap()).unwrap();
        let before = w.region(Region::Players8).to_vec();
        new_game::load_pairs(&mut w);
        let after = w.region(Region::Players8).to_vec();
        for k in 1..=3_920usize {
            assert_eq!(after[8 * k + 1], pairs[2 * k - 2], "age of {k}, n = {n}");
            assert_eq!(after[8 * k + 3], pairs[2 * k - 1], "base of {k}, n = {n}");
        }
        let changed: Vec<usize> = (0..before.len())
            .filter(|&i| before[i] != after[i])
            .collect();
        assert!(
            changed.iter().all(|i| matches!(i % 8, 1 | 3) && *i >= 8),
            "only bytes +1 and +3 of players 1 ..= 3920"
        );
    }
}
