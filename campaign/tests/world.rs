//! T164: the world from the player's own files (archaeology F156).
//!
//! The synthetic tests build a save and a league file at F03's offsets and
//! run everywhere. The corpus test reads the player's originals from
//! `ONENIL_ORIGINALS` (a directory holding `One-Nil96/` and `saves/`, such as
//! archaeology's `.cache`) and compares every save of archaeology's pinned
//! record (`runs/T156/world-r0001.json` at 0aa33550) with the reader; without
//! the originals it skips (rule 14: they are never in git).
use onenil_campaign::league_table::Row;
use onenil_campaign::world::{League, World, SAVE_SIZE};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const RECORD: &[u8] = include_bytes!("../fixtures/world-r0001.json");
const RECORD_SHA: &str = "66f8fac2b59fe004b639b4e53a0e7c719b35f2adfb16600a86a39fa6bd983bd3";

// --- synthetic files at F03's offsets --------------------------------------

const POOL: usize = 16_299;
const R26: usize = 3;
const R27: usize = 31_371;
const R28: usize = 90_186;
const R29: usize = 101_098;
const R30: usize = 103_210;
const R31: usize = 133_834;
const R32: usize = 144_042;
const R37: usize = 144_577;
const R40: usize = 146_351;
const R41: usize = 154_447;
const R44: usize = 159_640;
const R50: usize = 176_389;

fn put_word(b: &mut [u8], at: usize, w: u16) {
    b[at..at + 2].copy_from_slice(&w.to_le_bytes());
}

fn put_i32(b: &mut [u8], at: usize, value: i32) {
    b[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_pascal(b: &mut [u8], at: usize, text: &str) {
    b[at] = text.len() as u8;
    b[at + 1..at + 1 + text.len()].copy_from_slice(text.as_bytes());
}

fn fixture(s: &mut [u8], club: u8, week: u8, kind: u8, opponent: u8, flags: u8) {
    let at = R30 + 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    s[at..at + 3].copy_from_slice(&[kind, opponent, flags]);
}

/// A league file of 176 clubs named "C<id>" (club 130 "Blackburn R") and a
/// pool in which players 1..=6 are named; every other player has an empty
/// surname.
fn synthetic_league() -> Vec<u8> {
    let names = [
        "", "Flowers", "Shearer", "Sutton", "Ripley", "Gale", "Keeper",
    ];
    let pool: Vec<u8> = names.concat().into_bytes();
    let n = pool.len() - 1; // the pool holds N + 1 bytes
    let offsets_at = POOL + n + 1;
    let mut b = vec![0u8; offsets_at + 2 * 3922 + 3922];
    b[..3].copy_from_slice(&[9, 0xCB, 0x07]); // synthetic ENGL identity, year 1995
    put_word(&mut b, 4, n as u16);
    for (division, name) in [
        "SUPER LEAGUE",
        "PREMIER LEAGUE",
        "DIVISION ONE",
        "DIVISION TWO",
        "DIVISION THREE",
        "NON-LEAGUE",
        "EUROPEAN",
    ]
    .iter()
    .enumerate()
    {
        put_pascal(&mut b, 6 + 16 * division, name);
    }
    for club in 1..=176u16 {
        let name = if club == 130 {
            "Blackburn R".to_string()
        } else {
            format!("C{}", club)
        };
        let at = 118 + 16 * (usize::from(club) - 1);
        b[at] = name.len() as u8;
        b[at + 1..at + 1 + name.len()].copy_from_slice(name.as_bytes());
    }
    b[POOL..POOL + pool.len()].copy_from_slice(&pool);
    let mut offset = 0u16;
    for k in 0..3922usize {
        put_word(&mut b, offsets_at + 2 * k, offset);
        if k < names.len() {
            offset += names[k].len() as u16;
        }
    }
    b
}

/// Sets a player's club, group, count and initial.
fn player(s: &mut [u8], id: u16, club: u8, group: u8, count: u8, initial: u8) {
    let id = usize::from(id);
    s[R26 + 8 * id] = club;
    s[R26 + 8 * id + 7] = group;
    s[R27 + 15 * id + 5] = count;
    s[171_652 + id] = initial;
}

/// A week-9 save: club 130 (human, division 1) holds players 1..=5 and 6
/// (a goalkeeper conceding 6), listed in its squad; club 7 holds no one.
fn synthetic_save() -> Vec<u8> {
    let mut s = vec![0u8; SAVE_SIZE];
    s[..3].copy_from_slice(&[9, 0xCB, 0x07]);
    s[R32] = 9;
    s[R32 + 1] = 1; // season counter: 1994/95 in the synthetic 1995 namespace
    s[R32 + 3] = 2;
    s[R32 + 4] = 1;
    put_word(&mut s, R32 + 5, 1);
    put_word(&mut s, R32 + 7, 2);
    put_pascal(&mut s, R44 + 11, "First");
    put_pascal(&mut s, R44 + 22, "Second");
    put_i32(&mut s, R41 + 82, 123_456);
    put_i32(&mut s, R41 + 94 + 82, -20_000);
    s[R37] = 130;
    player(&mut s, 6, 130, 0, 6, b'T'); // the goalkeeper: conceded 6
    player(&mut s, 1, 130, 3, 0, b'T');
    player(&mut s, 2, 130, 12, 3, b'A');
    player(&mut s, 3, 130, 13, 3, b'C');
    player(&mut s, 4, 130, 9, 1, b'S');
    player(&mut s, 5, 130, 11, 5, b'T');
    let rec = R28 + 62 * 129;
    for (k, id) in [6u16, 1, 2, 3, 4, 5].iter().enumerate() {
        put_word(&mut s, rec + 2 * k, *id);
    }
    s[rec + 0x36] = 7;
    s[rec + 0x37] = 1;
    s[rec + 57] = 75;

    // The next fixture (week 9 means slot 10), with a distinct reciprocal flag.
    fixture(&mut s, 130, 10, 1, 17, 0x01);
    fixture(&mut s, 17, 10, 1, 130, 0x20);
    // Two played fixtures of different competitions; the first is a home league match.
    fixture(&mut s, 130, 1, 0, 1, 0x41);
    fixture(&mut s, 1, 1, 0, 130, 0x40);
    fixture(&mut s, 130, 2, 3, 2, 0x40);
    s[R31 + 58 * 129] = 0x23;

    let row = R29 + 12 * 129;
    s[row..row + 8].copy_from_slice(&[9, 17, 3, 2, 1, 0, 2, 1]);
    put_word(&mut s, row + 8, 30);
    put_word(&mut s, row + 10, 20);
    let form = R40 + 46 * 129;
    for (offset, value) in [
        (0xC, 5),
        (0xD, 4),
        (0xE, 7),
        (0xF, 6),
        (0x10, 9),
        (0x11, 8),
        (0x12, 11),
        (0x13, 10),
    ] {
        s[form + offset] = value;
    }
    for row in 1..=4usize {
        s[R32 + 0x2F + 4 + row] = 130 + row as u8;
        s[R32 + 0x43 + 4 + row] = 20 + row as u8;
    }
    s[R50] = 2;

    // the table order: club 130 first, then the others
    s[144_289] = 130;
    let mut at = 144_290;
    for club in 1..=176u8 {
        if club != 130 {
            s[at] = club;
            at += 1;
        }
    }
    s
}

fn synthetic_world() -> World {
    World::new(
        synthetic_save(),
        League::new(synthetic_league()).expect("the synthetic league reads"),
    )
    .expect("the synthetic save reads")
}

#[test]
fn a_synthetic_save_reads_back_at_f03s_offsets() {
    let w = synthetic_world();
    assert_eq!(w.week(), 9);
    assert_eq!(w.humans(), (130, 0));
    assert_eq!(w.club_name(130), "Blackburn R");
    assert_eq!(w.club_name(1), "C1");
    assert_eq!(w.division(130), 1);
    assert_eq!(w.squad_list(130)[..7], [6, 1, 2, 3, 4, 5, 0]);
    assert_eq!(w.members(130), vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(w.members(7), Vec::<u16>::new());
    assert_eq!(w.players().len(), 6);
    assert_eq!(w.group(6), 0);
    assert_eq!(w.count(6), 6);
    assert_eq!(w.label(2), "A Shearer");
    assert_eq!(w.label(6), "T Keeper");
    assert_eq!(w.surname(7), "");
    assert_eq!(w.table_order()[0], 130);
    assert_eq!(w.membership_mismatches(), Vec::<u8>::new());
}

#[test]
fn the_t165_campaign_accessors_read_the_active_manager_and_changed_values() {
    let w = synthetic_world();
    assert_eq!(w.manager_slot(), 1);
    assert_eq!(w.managed_club(), 130);
    assert_eq!(w.manager_name_id(), 1);
    assert_eq!(w.manager_name(), "First");
    assert_eq!(w.season_counter(), 1);
    assert_eq!(w.season_years(), (1994, 1995));
    assert_eq!(w.league.year(), 1995);
    assert_eq!(w.league.name(), None);
    assert_eq!(w.league.division_name(0), "SUPER LEAGUE");
    assert_eq!(w.league.division_name(1), "PREMIER LEAGUE");
    assert_eq!(w.cash(), 123_456);
    assert_eq!(w.team_instructions(130), 75);

    let mut changed = synthetic_save();
    changed[R32 + 4] = 2;
    changed[R37 + 1] = 7;
    changed[R32 + 1] = 3;
    let p = 2usize;
    changed[R26 + 8 * p + 1] = 41;
    changed[R26 + 8 * p + 6] = 4;
    changed[R27 + 15 * p + 8] = (-17i8) as u8;
    changed[R27 + 15 * p + 10] = 0xA5;
    changed[R27 + 15 * p + 11] = 0x5A;
    let w = World::new(changed, League::new(synthetic_league()).unwrap()).unwrap();
    assert_eq!(w.manager_slot(), 2);
    assert_eq!(w.managed_club(), 7);
    assert_eq!(w.manager_name_id(), 2);
    assert_eq!(w.manager_name(), "Second");
    assert_eq!(w.season_years(), (1996, 1997));
    assert_eq!(w.cash(), -20_000);
    assert_eq!(w.age(2), 41);
    assert_eq!(w.current_position(2), 4);
    assert_eq!(
        w.group(2),
        12,
        "current position does not overwrite club position"
    );
    assert_eq!(w.condition(2), -17);
    assert_eq!(w.individual_instructions(2), 0xA5);
    assert_eq!(w.status_bits(2), 0x5A);
}

#[test]
fn blank_manager_names_no_club_and_missing_fixtures_are_safe() {
    let mut blank = synthetic_save();
    put_word(&mut blank, R32 + 5, 0);
    let w = World::new(blank, League::new(synthetic_league()).unwrap()).unwrap();
    assert_eq!(w.manager_name_id(), 0);
    assert_eq!(w.manager_name(), "");

    let mut no_club = synthetic_save();
    no_club[R37] = 0;
    let w = World::new(no_club, League::new(synthetic_league()).unwrap()).unwrap();
    assert_eq!(w.managed_club(), 0);
    assert_eq!(w.next_fixture(0), None);
    assert_eq!(
        w.next_fixture(7),
        None,
        "an empty calendar row has no opponent"
    );
    assert_eq!(w.next_fixture(177), None);

    let mut no_opponent = synthetic_save();
    fixture(&mut no_opponent, 130, 10, 1, 0, 0);
    let w = World::new(no_opponent, League::new(synthetic_league()).unwrap()).unwrap();
    assert_eq!(w.next_fixture(130), None);

    let mut exhausted = synthetic_save();
    exhausted[R32] = 58;
    let w = World::new(exhausted, League::new(synthetic_league()).unwrap()).unwrap();
    assert_eq!(w.next_fixture(130), None);
}

#[test]
fn the_next_fixture_and_league_records_retain_their_saved_representation() {
    let w = synthetic_world();
    assert_eq!(w.next_fixture(130), Some((10, 1, 17, 0x01, 0x20)));
    assert_eq!(w.calendar_entry(130, 10), Some((1, 17, 1, 0)));
    assert_eq!(w.calendar_entry(130, 1), Some((0, 1, 1, 4)));
    assert_eq!(w.calendar_entry(130, 2), Some((3, 2, 0, 4)));
    assert_eq!(w.calendar_entry(0, 1), None);
    assert_eq!(w.calendar_entry(130, 0), None);
    assert_eq!(w.calendar_entry(130, 59), None);
    assert_eq!(w.score(130, 1), Some(0x23));
    assert_eq!(w.score(130, 0), None);
    assert_eq!(w.position(130), 7);
    assert_eq!(w.points_per_win(), 2);
    assert_eq!(w.played_fixture_count(130), 2, "the cup counts toward F133");
    assert_eq!(w.played_fixture_count(7), 0);
    assert_eq!(w.played_fixture_count(0), 0);
    assert_eq!(
        w.league_row(130),
        Row {
            played: 9,
            points: 17,
            home: [3, 1, 2],
            away: [2, 0, 1],
            goals_for: 30,
            goals_against: 20,
        }
    );
    assert_eq!(w.form_counters(130), [4, 6, 8, 10]);
    assert_eq!(w.form_bests(130), [5, 7, 9, 11]);
    assert_eq!(w.form_rows(1), [(131, 21), (132, 22), (133, 23), (134, 24)]);
}

#[test]
fn path_loading_retains_save_bytes_digests_and_a_non_engl_namespace() {
    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory =
        std::env::temp_dir().join(format!("onenil-world-test-{}-{serial}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let save_path = directory.join("SAVE2.1-0");
    let league_path = directory.join("SCOT-94.DAT");
    let mut save = synthetic_save();
    let mut league = synthetic_league();
    save[..3].copy_from_slice(&[25, 0xCA, 0x07]);
    league[..3].copy_from_slice(&[25, 0xCA, 0x07]);
    std::fs::write(&save_path, &save).unwrap();
    std::fs::write(&league_path, &league).unwrap();

    let w = World::load(&save_path, &league_path).unwrap();
    assert_eq!(w.save_bytes(), save);
    assert_eq!(w.save_sha256(), sha(&save));
    assert_eq!(w.league_sha256(), sha(&league));
    assert_eq!(w.league.bytes(), league);
    assert_eq!(w.league.sha256(), sha(&league));
    assert_eq!(w.league.year(), 1994);
    assert_eq!(w.league.name(), Some("SCOT-94.DAT"));
    assert_eq!(w.season_years(), (1993, 1994));
    let cloned = w.clone();
    assert_eq!(cloned, w);
    assert!(format!("{w:?}").contains("World"));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_member_missing_from_its_squad_list_is_a_mismatch() {
    let mut s = synthetic_save();
    player(&mut s, 7, 130, 5, 0, b'X'); // byte 0 says Blackburn R; the list does not
    let w = World::new(s, League::new(synthetic_league()).unwrap()).unwrap();
    assert_eq!(w.membership_mismatches(), vec![130]);
}

#[test]
fn a_save_of_another_size_or_another_league_is_refused() {
    let mut short = synthetic_save();
    short.pop();
    assert!(World::new(short, League::new(synthetic_league()).unwrap()).is_err());
    let mut other = synthetic_league();
    other[0] ^= 0xFF;
    assert!(World::new(synthetic_save(), League::new(other).unwrap()).is_err());
}

#[test]
fn the_top_scorers_sort_excludes_goalkeepers_and_places_ties_as_sub_455d() {
    // the block's outfield counts in list order: 0, 3, 3, 1, 5 (ids 1..=5);
    // sub_455D (Hoare, middle pivot, descending, strict) leaves 5, 3, 3, 1, 0
    // with the tied pair as its swaps place it: id 3 before id 2.
    let w = synthetic_world();
    let (division, ids) = w.top_scorers(1);
    assert_eq!(division, 1);
    assert_eq!(ids, vec![5, 3, 2, 4, 1]);
    assert!(!ids.contains(&6), "a goalkeeper is never a scorer row");
}

// --- the corpus against archaeology's record -------------------------------

fn originals() -> Option<PathBuf> {
    // ONENIL_ORIGINALS, else the repository's own .cache (a cloud session's
    // tools/cloud-setup.sh restores it there; docs/artifacts.md)
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir())
}

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

fn league_for(root: &Path, save: &[u8]) -> League {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root.join("One-Nil96"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
        .collect();
    files.sort();
    for path in files {
        let data = std::fs::read(&path).unwrap();
        if data[..3] == save[..3] {
            return League::new(data).unwrap();
        }
    }
    panic!("no league file carries the save's header");
}

#[test]
fn every_recorded_save_gives_the_records_values() {
    assert_eq!(sha(RECORD), RECORD_SHA, "the pinned record differs");
    let Some(root) = originals() else {
        eprintln!("skipped: ONENIL_ORIGINALS names no directory holding One-Nil96/");
        return;
    };
    let record: Value = serde_json::from_slice(RECORD).unwrap();
    let mut read = 0;
    for (path, want) in record["saves"].as_object().unwrap() {
        let Ok(save) = std::fs::read(root.join(path)) else {
            continue;
        };
        assert_eq!(sha(&save), want["sha256"], "{path}: not the recorded save");
        let league = league_for(&root, &save);
        assert_eq!(sha(league.bytes()), want["league_sha256"], "{path}");
        let w = World::new(save, league).unwrap();
        let players = w.players();
        let keepers: Vec<u16> = players
            .iter()
            .copied()
            .filter(|&p| w.group(p) == 0)
            .collect();
        let sum = |gk: bool| -> u64 {
            players
                .iter()
                .filter(|&&p| (w.group(p) == 0) == gk)
                .map(|&p| u64::from(w.count(p)))
                .sum()
        };
        let mut clubs: Vec<u8> = players.iter().map(|&p| w.club_of(p)).collect();
        clubs.sort_unstable();
        clubs.dedup();
        assert_eq!(u64::from(w.week()), want["week"], "{path}: week");
        assert_eq!(players.len() as u64, want["players"], "{path}: players");
        assert_eq!(
            clubs.len() as u64,
            want["clubs_with_members"],
            "{path}: clubs"
        );
        assert_eq!(
            keepers.len() as u64,
            want["goalkeepers"],
            "{path}: goalkeepers"
        );
        assert_eq!(
            sum(false),
            want["count_sum_outfield"],
            "{path}: outfield sum"
        );
        assert_eq!(
            sum(true),
            want["count_sum_goalkeepers"],
            "{path}: keepers' sum"
        );
        assert!(w.membership_mismatches().is_empty(), "{path}: membership");
        assert!(
            players.iter().all(|&p| !w.surname(p).is_empty()),
            "{path}: unnamed"
        );
        read += 1;
    }
    assert!(
        read > 0,
        "ONENIL_ORIGINALS holds none of the recorded saves"
    );
    eprintln!(
        "{read} of {} recorded saves read",
        record["saves"].as_object().unwrap().len()
    );
}

#[test]
fn the_t54_save_gives_the_records_top_scorers_and_blackburn_counts() {
    let Some(root) = originals() else {
        eprintln!("skipped: ONENIL_ORIGINALS names no directory holding One-Nil96/");
        return;
    };
    let record: Value = serde_json::from_slice(RECORD).unwrap();
    let t54 = &record["t54"];
    let path = record["saves"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, v)| v["sha256"] == t54["save_sha256"])
        .map(|(k, _)| k.clone())
        .expect("the record names the T54 save");
    let Ok(save) = std::fs::read(root.join(&path)) else {
        eprintln!("skipped: {path} is not under ONENIL_ORIGINALS");
        return;
    };
    let league = league_for(&root, &save);
    let w = World::new(save, league).unwrap();
    let block = t54["top_scorers"]["block_start"].as_u64().unwrap() as usize;
    let (division, ids) = w.top_scorers(block);
    assert_eq!(u64::from(division), t54["top_scorers"]["division"]);
    assert_eq!(ids.len() as u64, t54["top_scorers"]["rows"]);
    // Blackburn R's members and their counts, by label
    let human = w.humans().0;
    assert_eq!(w.club_name(human), t54["human_club"]["club"]);
    let want = t54["human_club"]["players"].as_object().unwrap();
    let got: Vec<(String, u8)> = w
        .members(human)
        .iter()
        .map(|&p| (w.label(p), w.count(p)))
        .collect();
    assert_eq!(got.len(), want.len(), "Blackburn R's members");
    for (label, count) in got {
        assert_eq!(u64::from(count), want[&label][0], "{label}");
    }
    // every Premier club's outfield sum (the departed Sutton's two Blackburn
    // goals added to the human club, as the record does)
    let departed: u64 = t54["human_club"]["departed"]
        .as_object()
        .unwrap()
        .values()
        .map(|v| v["witnessed_for_club"].as_u64().unwrap())
        .sum();
    for (club_name, sums) in t54["club_sums"].as_object().unwrap() {
        let club = (1..=176u8).find(|&c| w.club_name(c) == *club_name).unwrap();
        let mut total: u64 = w
            .members(club)
            .iter()
            .filter(|&&p| w.group(p) != 0)
            .map(|&p| u64::from(w.count(p)))
            .sum();
        if club == human {
            total += departed;
        }
        assert_eq!(total, sums[0], "{club_name}'s members' sum");
    }
}
