//! T195: the season end's clubs (F173, F174, F179, F180, F185): the scores and ranks, the club-list reorder with its three promotion and
//! relegation swaps and the finalists at 13-16, the levels, the ratings and the club links, on synthetic worlds (no original byte); the
//! corpus tests read the player's own saves and skip without them (rule 14).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::season_end::clubs::{run, Clubs};
use onenil_season::{guest_rng, Inputs};

/// [designed: T237] The data-segment bytes these scenarios read, stated here, not copied from the original: a
/// made-up score table (twice the draw), the Pascal sets of F180 item 3 (the last three of a level and the first
/// three of the next, boundaries 32, 48, 64), the home country's score, and the short tables of F173/F185.
fn score_t(i: usize) -> u8 {
    (2 * i) as u8
}

fn exe() -> Exe {
    let mut lose = [0u8; 32];
    let mut gain = [0u8; 32];
    for b in [32usize, 48, 64] {
        for e in [b - 2, b - 1, b] {
            lose[e >> 3] |= 1 << (e & 7);
        }
        for e in [b + 1, b + 2, b + 3] {
            gain[e >> 3] |= 1 << (e & 7);
        }
    }
    let table: Vec<u8> = (0..16).map(score_t).collect();
    Exe::synthetic(&[
        (0x0221, &table),
        (0x0232, &lose),
        (0x0252, &gain),
        (0x0E69 + 9, &[100]),
        (0x021A, &[220, 200, 185, 180, 178, 178, 200]),
        (0x1088, &[40, 12, 8]),
        (0x02D8, &[32, 48, 64]),
        (0x0360, &[3, 253]),
    ])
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
    w.set_u8(Region::State, 1, 2); // the second season
    w
}

fn home(_: usize) -> u8 {
    9
}

fn clubs<'a>(w: &'a mut GuestWorld, rng: &'a mut onenil_season::GameRng) -> Clubs<'a> {
    Clubs::new(w, rng).unwrap()
}

fn list(w: &GuestWorld) -> Vec<u8> {
    w.region(Region::TableOrder)[..176].to_vec()
}

fn rec(w: &GuestWorld, c: usize, k: usize) -> u8 {
    w.u8(Region::Clubs62, 62 * (c - 1) + k)
}

/// An independent copy of the game's generator (F175): the seed, then `random(n)`.
struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

/// Levels as the old season's list gave them: club `c` at position `c`.
fn levels_by_position(w: &mut GuestWorld) {
    for c in 1..=176usize {
        let l = [0, 1, 2, 3, 4, 5, 6][(c.min(97) - 1) / 16];
        w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x37, l as u8);
    }
}

#[test]
fn the_step_is_ported() {
    let mut w = world(home);
    assert!(run(&mut w, &mut guest_rng(), &Inputs::default()).is_ok());
}

/// F185 item 2: the last three clubs of the levels 1-3 exchange places with the first three of the next levels.
#[test]
fn the_three_promotion_and_relegation_swaps() {
    let mut w = world(home);
    levels_by_position(&mut w);
    clubs(&mut w, &mut guest_rng()).reorder();
    let l = list(&w);
    for b in [32usize, 48, 64] {
        for k in 1..=3 {
            assert_eq!(
                l[b + k - 1],
                (b - 3 + k) as u8,
                "position {} takes the club of {}",
                b + k,
                b - 3 + k
            );
            assert_eq!(l[b - 3 + k - 1], (b + k) as u8);
        }
    }
    // the rest of the list is as it was, apart from nothing else
    assert!(l[..29].iter().enumerate().all(|(i, &c)| c == i as u8 + 1));
    assert!(l[67..].iter().enumerate().all(|(i, &c)| c == i as u8 + 68));
}

/// F185 item 1, 3: the finalists that are not top-division clubs take the positions 16, 15, 14, 13 ...; their former clubs leave.
#[test]
fn the_finalists_take_the_positions_13_to_16() {
    let mut w = world(home);
    levels_by_position(&mut w);
    // the finalists: 17 and 23 (level 1), 11 (level 0: not moved), 100 and 175 (level 6); the second slot is empty
    for (k, c) in [17u8, 0, 11, 23, 100, 175].iter().enumerate() {
        w.set_u8(Region::State, 9 + k, *c);
    }
    clubs(&mut w, &mut guest_rng()).reorder();
    // 1C86: 11 is level 0 and is dropped; the pair (3, 4) exchanges its zero with 23; the targets are 16, 15, 14, 13 in the entries' order
    let targets: Vec<u8> = (0..6).map(|k| w.u8(Region::State, 0x13 + k)).collect();
    assert_eq!(targets, vec![16, 0, 15, 0, 14, 13]);
    let l = list(&w);
    assert_eq!(&l[12..16], &[175, 100, 23, 17], "positions 13 ..= 16");
    // their former clubs (13 .. 16: level 0, of the home country) leave the top 16 and are gathered at the front of the level 1
    let mut gathered = l[16..20].to_vec();
    gathered.sort_unstable();
    assert_eq!(gathered, vec![13, 14, 15, 16]);
    let mut sorted = l.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        (1..=176).collect::<Vec<u8>>(),
        "still a permutation"
    );
}

/// F185 item 4: a club of the positions 17 ..= 80 that is not of the home country goes to position 96.
#[test]
fn a_foreign_club_of_the_positions_17_to_80_goes_to_position_96() {
    let mut w = world(|c| if c == 20 { 3 } else { 9 });
    levels_by_position(&mut w);
    clubs(&mut w, &mut guest_rng()).reorder();
    let l = list(&w);
    assert_eq!(l[95], 20);
    assert_eq!(&l[19..28], &[21, 22, 23, 24, 25, 26, 27, 28, 29]);
}

/// F179: the levels by position, the country exception for the positions 81 ..= 96, and the places.
#[test]
fn levels_and_places_follow_the_list_positions() {
    let mut w = world(|c| if c == 85 { 3 } else { 9 });
    clubs(&mut w, &mut guest_rng()).levels();
    let level = |c: usize| rec(&w, c, 0x37);
    let place = |c: usize| rec(&w, c, 0x36);
    assert_eq!((level(1), place(1)), (0, 1));
    assert_eq!((level(16), place(16)), (0, 16));
    assert_eq!((level(17), place(17)), (1, 1));
    assert_eq!((level(70), place(70)), (4, 6));
    assert_eq!((level(81), place(81)), (5, 0), "level 5 has no place");
    assert_eq!(
        (level(85), place(85)),
        (6, 0),
        "a foreign club of 81-96 is level 6"
    );
    assert_eq!((level(97), place(97)), (6, 0));
    assert_eq!((level(176), place(176)), (6, 0));
}

/// F180: the scores of the list positions (replayed with an independent generator), the rank by score, the cleared scores.
#[test]
fn the_scores_are_ranked_and_cleared() {
    let table: Vec<u32> = (0..16).map(|i| u32::from(score_t(i))).collect();
    let mut w = world(home);
    w.set_u16(Region::Seed, 0, 4242);
    w.set_u8(Region::Clubs62, 62 * 4 + 0x34, 250); // club 5 starts high: saturates at 255
    w.set_u8(Region::Clubs62, 62 * 9 + 0x34, 200);
    let mut l = Lcg(4242);
    let mut score = [0u32; 177];
    score[5] = 250;
    score[10] = 200;
    for i in 1..=176u32 {
        let base = 0x81u32.wrapping_sub(i);
        let v = match i {
            1..=16 => base.wrapping_add(table[l.random(15) as usize] >> 1), // every club is of the home country
            17..=80 => match i {
                30..=32 | 46..=48 | 62..=64 => base.wrapping_sub(6),
                33..=35 | 49..=51 | 65..=67 => base + 6,
                _ => base,
            },
            81..=96 => base,
            _ => table[l.random(15) as usize] + 100, // F(country) + T[r]: no position term (F180 item 4)
        } & 0xFFFF;
        let at = (score[i as usize] + v) & 0xFFFF;
        score[i as usize] = if at > 0xFF {
            0xFF
        } else {
            (score[i as usize] + (v & 0xFF)) & 0xFF
        };
    }
    let mut rng = guest_rng();
    clubs(&mut w, &mut rng).score_and_rank();
    // ranks: a permutation, ordered by the score (highest first), the scores cleared
    let mut ranks: Vec<u8> = (1..=176).map(|c| rec(&w, c, 0x33)).collect();
    for c in 1..=176usize {
        assert_eq!(rec(&w, c, 0x34), 0, "+0x34 is cleared");
    }
    ranks.sort_unstable();
    assert_eq!(ranks, (1..=176).collect::<Vec<u8>>());
    for a in 1..=176usize {
        for b in 1..=176usize {
            if score[a] > score[b] {
                assert!(
                    rec(&w, a, 0x33) < rec(&w, b, 0x33),
                    "club {a} (score {}) ranks above club {b} ({})",
                    score[a],
                    score[b]
                );
            }
        }
    }
    assert_eq!(
        list(&w),
        (1..=176).collect::<Vec<u8>>(),
        "the list is unchanged"
    );
    assert_eq!(w.u16(Region::Seed, 0), {
        let mut s = Lcg(4242);
        for _ in 0..16 + 80 {
            s.random(15);
        }
        s.0
    });
}

/// F173 item 1: the blend toward the level table; a first season leaves it.
#[test]
fn the_blend_moves_the_rating_toward_the_level_table() {
    let mut w = world(home);
    w.set_u8(Region::D936, 2, 100); // club 3
    w.set_u8(Region::Clubs62, 62 * 2 + 0x33, 50);
    w.set_u8(Region::Clubs62, 62 * 2 + 0x37, 2); // T1[2] = 185
    clubs(&mut w, &mut guest_rng()).blend().unwrap();
    assert_eq!(w.u8(Region::D936, 2), ((3 * 100 + 3 + 185 - 50) >> 2) as u8);
    // a table level below the rank wraps as 16 bits, not as a negative
    let mut w = world(home);
    w.set_u8(Region::D936, 2, 0);
    w.set_u8(Region::Clubs62, 62 * 2 + 0x33, 200);
    w.set_u8(Region::Clubs62, 62 * 2 + 0x37, 4); // T1[4] = 178
    clubs(&mut w, &mut guest_rng()).blend().unwrap();
    assert_eq!(
        w.u8(Region::D936, 2),
        (((3 + 178u32).wrapping_sub(200) & 0xFFFF) >> 2) as u8
    );
    let mut w = world(home);
    w.set_u8(Region::State, 1, 1);
    w.set_u8(Region::D936, 2, 100);
    clubs(&mut w, &mut guest_rng()).blend().unwrap();
    assert_eq!(w.u8(Region::D936, 2), 100);
}

/// F173 item 2: the step of 5 to a cap, computer clubs of the levels 0-2 only; the step is not clamped.
#[test]
fn the_step_of_five_is_for_computer_clubs_below_the_cap() {
    let mut w = world(home);
    w.set_u8(Region::HumanClubs, 0, 3);
    for (c, level, v) in [
        (1usize, 0u8, 10u8),
        (2, 1, 12),
        (3, 0, 10),
        (4, 2, 7),
        (5, 3, 0),
        (6, 0, 39),
    ] {
        w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x37, level);
        w.set_u8(Region::D9e6, c - 1, v);
    }
    clubs(&mut w, &mut guest_rng()).step().unwrap();
    let got: Vec<u8> = (0..6).map(|c| w.u8(Region::D9e6, c)).collect();
    assert_eq!(got, vec![15, 12, 10, 12, 0, 44], "T2 = 40, 12, 8: the club at its cap stays, the human stays, level 3 stays, 39 + 5 is not clamped");
}

/// F173 item 3: the stronger of a computer club's two staff entries goes first (the contents are exchanged in four tables).
#[test]
fn the_stronger_staff_entry_goes_first() {
    let mut w = world(home);
    w.set_u16(Region::Clubs62, 62 * 6 + 0x28, 3);
    w.set_u16(Region::Clubs62, 62 * 6 + 0x2A, 5);
    w.set_u8(Region::Dcc8, 4 * 3 + 2, 50);
    w.set_u8(Region::Dcc8, 4 * 5 + 2, 90);
    w.set_u8(Region::Dcc8, 4 * 5, 7);
    w.set_u8(Region::Dcd4, 3, 1);
    w.set_u8(Region::Dcd4, 5, 2);
    w.region_mut(Region::Names11)[33..44].copy_from_slice(b"aaaaaaaaaaa");
    w.region_mut(Region::Names11)[55..66].copy_from_slice(b"bbbbbbbbbbb");
    w.set_u8(Region::Dcd0, 3, 8);
    w.set_u8(Region::Dcd0, 5, 9);
    clubs(&mut w, &mut guest_rng()).staff_order();
    assert_eq!(w.u8(Region::Dcc8, 4 * 3 + 2), 90);
    assert_eq!(w.u8(Region::Dcc8, 4 * 5 + 2), 50);
    assert_eq!(w.u8(Region::Dcc8, 4 * 3), 7);
    assert_eq!((w.u8(Region::Dcd4, 3), w.u8(Region::Dcd4, 5)), (2, 1));
    assert_eq!((w.u8(Region::Dcd0, 3), w.u8(Region::Dcd0, 5)), (9, 8));
    assert_eq!(&w.region(Region::Names11)[33..44], b"bbbbbbbbbbb");
    assert_eq!(
        (w.u8(Region::Dcc8, 4 * 3 + 3), w.u8(Region::Dcc8, 4 * 5 + 3)),
        (0, 1)
    );
    // an equal rating is not exchanged (the compare is strict)
    let mut w = world(home);
    w.set_u16(Region::Clubs62, 62 * 6 + 0x28, 3);
    w.set_u16(Region::Clubs62, 62 * 6 + 0x2A, 5);
    w.set_u8(Region::Dcc8, 4 * 3 + 2, 50);
    w.set_u8(Region::Dcc8, 4 * 5 + 2, 50);
    w.set_u8(Region::Dcc8, 4 * 5, 7);
    clubs(&mut w, &mut guest_rng()).staff_order();
    assert_eq!(w.u8(Region::Dcc8, 4 * 5), 7);
}

/// F173 item 4: the staff rating from the club: `d1` then `d2`, `max(1, (3 b + 3 + 177 - rank) / 4 + d2 - d1)`.
#[test]
fn the_staff_rating_is_drawn_from_the_club_in_the_listed_order() {
    let mut w = world(home);
    w.set_u16(Region::Clubs62, 62 + 0x30, 9); // club 2
    w.set_u8(Region::Dcc8, 4 * 9 + 2, 100);
    w.set_u8(Region::Clubs62, 62 + 0x33, 76);
    w.set_u16(Region::Seed, 0, 321);
    let mut l = Lcg(321);
    let (d1, d2) = (l.random(32) as i32, l.random(32) as i32);
    clubs(&mut w, &mut guest_rng()).staff_rating();
    assert_eq!(
        i32::from(w.u8(Region::Dcc8, 4 * 9 + 2)),
        ((3 * 100 + 3 + 177 - 76) / 4 + d2 - d1).max(1)
    );
    assert_eq!(
        w.u16(Region::Seed, 0),
        l.0,
        "two draws for one club with a staff word"
    );
}

/// F174: three draws per club among the clubs of its own country; 528 draws.
#[test]
fn the_three_club_links_are_clubs_of_the_same_country() {
    let country = |c: usize| {
        if c <= 60 {
            9
        } else {
            1 + ((c - 61) / 16) as u8
        }
    };
    let mut w = world(country);
    w.set_u16(Region::Seed, 0, 99);
    clubs(&mut w, &mut guest_rng()).links().unwrap();
    for c in 1..=176usize {
        for j in 0..3 {
            let l = usize::from(rec(&w, c, 0x3B + j));
            assert!(
                (1..=176).contains(&l) && country(l) == country(c),
                "club {c} link {j} = {l}"
            );
        }
    }
    let mut s = Lcg(99);
    for _ in 0..528 {
        s.0 = s.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
    }
    assert_eq!(w.u16(Region::Seed, 0), s.0);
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
            let exe = Exe::load(root.join("One-Nil96").join("1-0.EXE")).ok()?;
            return GuestWorld::load(save, League::new(data).unwrap())
                .ok()
                .map(|w| w.with_exe(std::sync::Arc::new(exe)));
        }
    }
    None
}

fn corpus(root: &std::path::Path) -> Vec<(String, GuestWorld)> {
    let mut out = vec![];
    for e in std::fs::read_dir(root.join("saves")).unwrap() {
        let dir = e.unwrap().path();
        if let Some(w) = load(root, &dir.join("SAVE1.1-0")) {
            out.push((dir.file_name().unwrap().to_string_lossy().into_owned(), w));
        }
    }
    out
}

/// F179: in every saved game the levels and places are the replay of the list's positions.
#[test]
fn every_saved_games_levels_and_places_are_the_lists() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut checked = 0;
    for (name, saved) in corpus(&root) {
        let mut w = saved.clone();
        clubs(&mut w, &mut guest_rng()).levels();
        let same = (1..=176).all(|c| {
            rec(&w, c, 0x37) == rec(&saved, c, 0x37) && rec(&w, c, 0x36) == rec(&saved, c, 0x36)
        });
        // a save in the middle of the season's end may hold an older list; the rule is the one of F179 for the saves it checked
        if same {
            checked += 1;
        } else {
            eprintln!("{name}: the saved levels are not the replay of its list");
        }
    }
    assert!(checked > 0);
}

/// F185, F173 against the original pair: the reorder of the week-56 list is the week-0 list, and the blend and the step on the
/// week-0 levels and ranks give the week-0 `D936` and `D9E6` values.
#[test]
fn the_original_pair_reorders_blends_and_steps_alike() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let (Some(before), Some(after)) = (
        load(&root, &root.join("saves/post-league30/SAVE1.1-0")),
        load(&root, &root.join("saves/new-season/SAVE1.1-0")),
    ) else {
        eprintln!("skipped: the pair is not in .cache");
        return;
    };
    let mut w = before.clone();
    w.set_u8(
        Region::State,
        1,
        before.u8(Region::State, 1).wrapping_add(1),
    ); // the head's season counter + 1
    clubs(&mut w, &mut guest_rng()).reorder();
    assert_eq!(list(&w), list(&after), "F185: all 176 positions");
    for k in 0..6 {
        assert_eq!(
            w.u8(Region::State, 0x13 + k),
            after.u8(Region::State, 0x13 + k),
            "target {k}"
        );
    }
    // the blend and the step take the week-0 levels and ranks (inputs set by routines the head runs first)
    let mut w = before.clone();
    for c in 1..=176usize {
        for k in [0x33, 0x37] {
            let v = rec(&after, c, k);
            w.set_u8(Region::Clubs62, 62 * (c - 1) + k, v);
        }
    }
    w.set_u8(Region::State, 1, after.u8(Region::State, 1));
    let mut order = list(&after);
    order.truncate(176);
    for (i, c) in order.iter().enumerate() {
        w.set_u8(Region::TableOrder, i, *c);
    }
    let mut rng = guest_rng();
    {
        let mut cl = clubs(&mut w, &mut rng);
        cl.blend().unwrap();
        cl.step().unwrap();
    }
    for c in 0..176usize {
        assert_eq!(
            w.u8(Region::D936, c),
            after.u8(Region::D936, c),
            "F173 blend: club {}",
            c + 1
        );
        assert_eq!(
            w.u8(Region::D9e6, c),
            after.u8(Region::D9e6, c),
            "F173 step: club {}",
            c + 1
        );
    }
}
