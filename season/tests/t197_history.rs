//! T197: the season end's history record (F182, F247, F191), the season-end question and the seasonal save (F240) and the autosave (F248, F250), on synthetic
//! worlds (no original byte); the corpus test reads the player's own saves and skips without them (rule 14).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::season_end::history::{
    advances, autosave, history_record, run, seasonal_name, seasonal_save, wants_seasonal_save, won,
};
use onenil_season::{guest_rng, Inputs};

/// [designed: T237] The data-segment bytes the record reads, stated here: the five divisions' first list
/// positions (F182 item 3) and the level codes of a club (F182 item 5); the original is not copied.
fn exe() -> onenil_campaign::exe::Exe {
    onenil_campaign::exe::Exe::synthetic(&[
        (0x035A, &[1, 17, 33, 49, 65]),
        (0xA23C, &[14, 3, 2, 12, 6, 5, 4, 0]),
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
    w.set_u8(Region::State, 1, 2); // the new season's counter
    w
}

fn block(w: &GuestWorld, record: usize, k: usize) -> u8 {
    w.u8(Region::Dcbc, 59 * record + k)
}

fn rec46(w: &GuestWorld, club: usize, k: usize) -> u8 {
    w.u8(Region::Clubs46, 46 * (club - 1) + k)
}

/// A played single match of the club in `week`: it scored `gf`, its opponent `ga`.
fn single(w: &mut GuestWorld, club: u8, week: u8, gf: u8, ga: u8) {
    w.set_u8(
        Region::Clubs58,
        58 * (usize::from(club) - 1) + usize::from(week) - 1,
        gf | ga << 4,
    );
}

/// F247: the first 29 records move one place on, the thirtieth is dropped, the new record is first.
#[test]
fn the_thirtieth_record_is_dropped_and_the_newest_is_first() {
    let mut w = world();
    for r in 0..30 {
        for k in 0..59 {
            w.set_u8(Region::Dcbc, 59 * r + k, (r + 1) as u8);
        }
    }
    history_record(&mut w).unwrap();
    for r in 1..30 {
        assert!(
            (0..59).all(|k| block(&w, r, k) == r as u8),
            "record {r} is the old {}",
            r - 1 + 1
        );
    }
    assert_eq!(
        w.u16(Region::Dcbc, 0x27),
        2 + 1995,
        "the year is the season counter plus the save's year"
    );
    assert!(
        block(&w, 0, 0) != 30 && block(&w, 29, 0) == 29,
        "the old thirtieth is gone"
    );
    assert_eq!(block(&w, 0, 1), 0, "the new record starts cleared");
}

/// F182 item 3: the first three clubs of each division; the champion's title count in its division's byte.
#[test]
fn the_champions_are_the_first_three_of_each_division() {
    let mut w = world();
    history_record(&mut w).unwrap();
    for (k, first) in [1u8, 17, 33, 49, 65].into_iter().enumerate() {
        assert_eq!(
            (0..3)
                .map(|j| block(&w, 0, 0x18 + 3 * k + j))
                .collect::<Vec<_>>(),
            vec![first, first + 1, first + 2]
        );
        assert_eq!(
            rec46(&w, usize::from(first), k),
            1,
            "the champion of division {k} gains a title"
        );
        assert_eq!(rec46(&w, usize::from(first) + 1, k), 0);
    }
}

/// F182 item 4: a club's best points and goals rise to the league row's, never fall.
#[test]
fn the_clubs_best_points_and_goals_only_rise() {
    let mut w = world();
    w.set_u8(Region::Clubs12, 1, 70); // club 1: 70 points, 90 goals
    w.set_u16(Region::Clubs12, 8, 90);
    w.set_u8(Region::Clubs46, 9, 60);
    w.set_u16(Region::Clubs46, 10, 100);
    w.set_u8(Region::Clubs12, 12 + 1, 10); // club 2: fewer than its best
    w.set_u8(Region::Clubs46, 46 + 9, 50);
    history_record(&mut w).unwrap();
    assert_eq!((rec46(&w, 1, 9), w.u16(Region::Clubs46, 10)), (70, 100));
    assert_eq!(rec46(&w, 2, 9), 50);
}

/// F182 item 5: the cups' finalists: the winner and the runner-up by the single match's score or the decider's mark 8 (which of the two bytes is which is
/// F246's open point: the test pins the bytes, not their names), their levels' codes and the clubs' cup counts.
#[test]
fn the_cup_finalists_their_level_codes_and_cup_counts() {
    let mut w = world();
    // kind 3 (the final in week 0x25): clubs 5 (level 1) and 100 (level 6); club 5 scored more
    w.set_u8(Region::State, 0x0F, 5);
    w.set_u8(Region::State, 0x10, 100);
    single(&mut w, 5, 0x25, 2, 1);
    single(&mut w, 100, 0x25, 1, 2);
    w.set_u8(Region::Clubs62, 62 * 4 + 0x37, 1);
    w.set_u8(Region::Clubs62, 62 * 99 + 0x37, 6);
    // kind 4 (week 0x33): level 0 clubs 7 and 8, equal score: the decider's mark (venue nibble 8) makes club 8 the winner
    w.set_u8(Region::State, 0x11, 7);
    w.set_u8(Region::State, 0x12, 8);
    single(&mut w, 7, 0x33, 1, 1);
    single(&mut w, 8, 0x33, 1, 1);
    w.set_u8(Region::Clubs174, 174 * 7 + 3 * 0x32 + 2, 0x82);
    // the kind 8's final: club 9 goes through the two legs of the weeks 48 and 53, club 10 does not
    w.set_u8(Region::State, 0x0D, 9);
    w.set_u8(Region::State, 0x0E, 10);
    single(&mut w, 9, 0x30, 2, 0);
    single(&mut w, 9, 0x35, 0, 0);
    single(&mut w, 10, 0x30, 0, 2);
    single(&mut w, 10, 0x35, 0, 0);
    history_record(&mut w).unwrap();
    assert!(won(&w, 5, 0x25) && !won(&w, 100, 0x25) && won(&w, 8, 0x33) && !won(&w, 7, 0x33));
    assert!(advances(&w, 9, 0x30, 0x35) && !advances(&w, 10, 0x30, 0x35));
    // the winner goes to the byte `base + 1`, the runner-up to `base`
    assert_eq!((block(&w, 0, 0), block(&w, 0, 1)), (100, 5));
    assert_eq!((block(&w, 0, 2), block(&w, 0, 3)), (7, 8));
    assert_eq!((block(&w, 0, 10), block(&w, 0, 11)), (10, 9));
    // the codes of the levels (14, 3, 2, 12, 6, 5, 4, 0): bytes 12 ..
    assert_eq!(
        (block(&w, 0, 12), block(&w, 0, 13)),
        (4, 3),
        "the codes of the levels 6 and 1"
    );
    assert_eq!((block(&w, 0, 14), block(&w, 0, 15)), (14, 14), "level 0");
    // the clubs' cup bytes: +5 + j for the kinds 3 and 4, +7 + j for the others
    assert_eq!((rec46(&w, 100, 5), rec46(&w, 5, 6)), (1, 1));
    assert_eq!(
        (rec46(&w, 7, 5), rec46(&w, 8, 6)),
        (1, 1),
        "the kind 4's pair is counted at +5+j too: 7 at +5 (j = 0), 8 at +6 (j = 1)"
    );
}

/// F182 item 6: the human manager's entry: the club's level and place, its number and its weeks of each competition.
#[test]
fn a_human_managers_entry_counts_the_weeks_of_each_competition() {
    let mut w = world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 4);
    w.set_u8(Region::Clubs62, 62 * 3 + 0x37, 2);
    w.set_u8(Region::Clubs62, 62 * 3 + 0x36, 9);
    for (week, kind, opp) in [
        (8u8, 3u8, 7u8),
        (14, 3, 9),
        (23, 4, 2),
        (10, 6, 3),
        (12, 6, 3),
        (20, 6, 0),
        (58, 7, 5),
    ] {
        let at = 174 * 3 + 3 * (usize::from(week) - 1);
        w.set_u8(Region::Clubs174, at, kind);
        w.set_u8(Region::Clubs174, at + 1, opp);
    }
    history_record(&mut w).unwrap();
    // +0x20 + 9 m with m = 1: level, place, club, then the counts of the kinds 3, 4, (5 unused), 6, 7, 8
    let e = |k: usize| block(&w, 0, 0x29 + k);
    assert_eq!((e(0), e(1), e(2)), (2, 9, 4));
    assert_eq!(
        (e(3), e(4), e(6), e(7), e(8)),
        (2, 1, 2, 1, 0),
        "a week with no opponent is not counted; week 58 (0x3A) is"
    );
}

/// F191: the three best-player entries of a club rise strictly; a goalkeeper has no second and third.
#[test]
fn the_best_player_entries_only_rise_and_skip_goalkeepers() {
    let mut w = world();
    // club 3's squad: player 4 (position 5) with the words 300 (+0) and 70 (+2) and the byte 9 (+5); player 6 a goalkeeper with a bigger first word
    w.set_u16(Region::Clubs62, 62 * 2, 4);
    w.set_u16(Region::Clubs62, 62 * 2 + 2, 6);
    w.set_u8(Region::Players8, 8 * 4 + 7, 5);
    w.set_u16(Region::Players15, 15 * 4, 300);
    w.set_u16(Region::Players15, 15 * 4 + 2, 70);
    w.set_u8(Region::Players15, 15 * 4 + 5, 9);
    w.set_u8(Region::Initials, 4, 70);
    w.set_u8(Region::Players8, 8 * 6 + 7, 0);
    w.set_u16(Region::Players15, 15 * 6, 200);
    w.set_u16(Region::Players15, 15 * 6 + 2, 999);
    w.set_u16(Region::Clubs46, 46 * 2 + 0x24, 70); // an equal value: not rewritten
    history_record(&mut w).unwrap();
    let e = |k: usize| w.u16(Region::Clubs46, 46 * 2 + k);
    assert_eq!(
        (e(0x28), e(0x2A)),
        (4, 300),
        "the games entry: id and value"
    );
    assert_eq!(
        w.u8(Region::Clubs46, 46 * 2 + 0x28 + 4),
        70,
        "the name class"
    );
    assert_eq!(
        w.u8(Region::Clubs46, 46 * 2 + 0x28 + 5),
        5,
        "the position byte"
    );
    assert_eq!((e(0x1C), e(0x1E)), (4, 9));
    assert_eq!(e(0x22), 0, "equal to the record: strict compare");
    // the goalkeeper (position 0) writes nothing but the first entry, which is not above 300
    assert_eq!(e(0x28), 4);
}

/// F182 item 7: the human manager's own second squad is recorded for the club of the manager whose turn it is (`State +4`).
#[test]
fn the_second_squad_is_recorded_for_the_manager_of_the_turn() {
    let mut w = world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::State, 4, 1);
    w.set_u8(Region::HumanClubs, 0, 9);
    w.set_u16(Region::State, 0x30 + 0x28, 12);
    w.set_u8(Region::Players8, 8 * 12 + 7, 3);
    w.set_u16(Region::Players15, 15 * 12, 77);
    history_record(&mut w).unwrap();
    assert_eq!(w.u16(Region::Clubs46, 46 * 8 + 0x28), 12);
    assert_eq!(w.u16(Region::Clubs46, 46 * 8 + 0x2A), 77);
}

#[test]
fn run_is_the_record() {
    let mut w = world();
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.u16(Region::Dcbc, 0x27), 1997);
}

// --- the saves -----------------------------------------------------------------------------------

fn answer(key: u8) -> Inputs {
    Inputs {
        watch_match: false,
        answers: vec![key],
    }
}

/// F240 item 2: `Y` and `y` say yes; `n`, `N`, Escape and no answer say no.
#[test]
fn only_y_answers_the_question_yes() {
    assert!(wants_seasonal_save(&answer(b'y')) && wants_seasonal_save(&answer(b'Y')));
    for k in [b'n', b'N', 0x1B, b' '] {
        assert!(!wants_seasonal_save(&answer(k)));
    }
    assert!(!wants_seasonal_save(&Inputs::default()));
}

/// F240 item 3: `SAVE1.1-0` of 1995 gives `SAVE1.95`; the first 15 characters before the first point, the cut to 12, a one-digit year gets a 0.
#[test]
fn the_seasonal_file_is_named_from_the_game_and_the_year() {
    let mut w = world();
    w.set_u8(Region::State, 1, 1); // the first season: the year of the save, 1995
    assert_eq!(seasonal_name(&w, "SAVE1.1-0"), "SAVE1.95");
    assert_eq!(seasonal_name(&w, "NODOT"), "NODOT.95");
    assert_eq!(
        seasonal_name(&w, "ABCDEFGHIJKLMNOPQRST.1-0"),
        "ABCDEFGHIJKL"
    );
    assert_eq!(seasonal_name(&w, "A.B.C"), "A.95");
    w.set_u16(Region::HeaderYear, 0, 2005);
    assert_eq!(seasonal_name(&w, "SAVE1.1-0"), "SAVE1.05");
    w.set_u8(Region::State, 1, 2);
    assert_eq!(seasonal_name(&w, "SAVE1.1-0"), "SAVE1.06");
}

/// F240 item 3: the file holds the week one lower (0x39); the week byte is the constant 0x3A afterwards; no answer yes, no file and no change.
#[test]
fn the_seasonal_save_has_the_week_one_lower_and_leaves_the_constant() {
    let mut w = world();
    w.set_u8(Region::State, 0, LAST);
    w.set_u8(Region::State, 1, 1);
    let before = w.to_save_bytes();
    assert_eq!(seasonal_save(&mut w, "SAVE1.1-0", &answer(b'n')), None);
    assert_eq!(w.to_save_bytes(), before);
    let file = seasonal_save(&mut w, "SAVE1.1-0", &answer(b'y')).unwrap();
    assert_eq!(file.name, "SAVE1.95");
    assert_eq!(file.bytes.len(), before.len());
    let mut expected = w.clone();
    expected.set_u8(Region::State, 0, 0x39);
    assert_eq!(
        file.bytes,
        expected.to_save_bytes(),
        "the file is the game with the week 0x39"
    );
    assert_eq!(
        w.u8(Region::State, 0),
        0x3A,
        "the week byte is the constant afterwards"
    );
}

const LAST: u8 = 0x3A;

/// F248: the autosave writes the game under its own name when `Auto save game` (`State +0xF4`) is on, and only then.
#[test]
fn the_autosave_follows_the_setting() {
    let mut w = world();
    assert_eq!(autosave(&w, "SAVE1.1-0"), None);
    w.set_u8(Region::State, 0xF4, 1);
    let file = autosave(&w, "SAVE1.1-0").unwrap();
    assert_eq!(file.name, "SAVE1.1-0");
    assert_eq!(file.bytes, w.to_save_bytes());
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

/// F182, F247 against the original pair: from the week-56 game the record is the week-0 game's first record, the old block moves one place on, and the clubs' title,
/// cup and best-points bytes (`+0 ..= +11` of the 46-byte records) are the week-0 game's.
#[test]
fn the_original_pair_has_the_same_record() {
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
    );
    history_record(&mut w).unwrap();
    // the week-56 game has not played the European Cup's final (week 57): its two bytes (6, 7) and level codes (18, 19) are not comparable
    let skip = [6usize, 7, 18, 19];
    for k in (0..59).filter(|k| !skip.contains(k)) {
        assert_eq!(
            block(&w, 0, k),
            block(&after, 0, k),
            "F182: the new record, byte {k}"
        );
    }
    assert_eq!(
        &w.region(Region::Dcbc)[59..],
        &after.region(Region::Dcbc)[59..],
        "F247: the old records one place on"
    );
    let finalists = [after.u8(Region::Dcbc, 6), after.u8(Region::Dcbc, 7)];
    for c in 1..=176usize {
        for k in 0..12 {
            if k >= 7 && finalists.contains(&(c as u8)) {
                continue;
            }
            assert_eq!(rec46(&w, c, k), rec46(&after, c, k), "club {c} byte {k}");
        }
    }
}
