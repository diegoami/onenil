//! T164: the world from the player's own files (archaeology F156).
//!
//! The synthetic tests build a save and a league file at F03's offsets and
//! run everywhere. The corpus test reads the player's originals from
//! `ONENIL_ORIGINALS` (a directory holding `One-Nil96/` and `saves/`, such as
//! archaeology's `.cache`) and compares every save of archaeology's pinned
//! record (`runs/T156/world-r0001.json` at 0aa33550) with the reader; without
//! the originals it skips (rule 14: they are never in git).
use onenil_campaign::world::{League, World, SAVE_SIZE};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const RECORD: &[u8] = include_bytes!("../fixtures/world-r0001.json");
const RECORD_SHA: &str = "66f8fac2b59fe004b639b4e53a0e7c719b35f2adfb16600a86a39fa6bd983bd3";

// --- synthetic files at F03's offsets --------------------------------------

const POOL: usize = 16_299;

fn put_word(b: &mut [u8], at: usize, w: u16) {
    b[at..at + 2].copy_from_slice(&w.to_le_bytes());
}

/// A league file of 176 clubs named "C<id>" (club 130 "Blackburn R") and a
/// pool in which players 1..=6 are named; every other player has an empty
/// surname.
fn synthetic_league() -> Vec<u8> {
    let names = ["", "Flowers", "Shearer", "Sutton", "Ripley", "Gale", "Keeper"];
    let pool: Vec<u8> = names.concat().into_bytes();
    let n = pool.len() - 1; // the pool holds N + 1 bytes
    let offsets_at = POOL + n + 1;
    let mut b = vec![0u8; offsets_at + 2 * 3922 + 3922];
    b[..3].copy_from_slice(b"\x31\x95\x07");
    put_word(&mut b, 4, n as u16);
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
    s[3 + 8 * id] = club;
    s[3 + 8 * id + 7] = group;
    s[31_371 + 15 * id + 5] = count;
    s[171_652 + id] = initial;
}

/// A week-9 save: club 130 (human, division 1) holds players 1..=5 and 6
/// (a goalkeeper conceding 6), listed in its squad; club 7 holds no one.
fn synthetic_save() -> Vec<u8> {
    let mut s = vec![0u8; SAVE_SIZE];
    s[..3].copy_from_slice(b"\x31\x95\x07");
    s[144_042] = 9;
    s[144_577] = 130;
    player(&mut s, 6, 130, 0, 6, b'T'); // the goalkeeper: conceded 6
    player(&mut s, 1, 130, 3, 0, b'T');
    player(&mut s, 2, 130, 12, 3, b'A');
    player(&mut s, 3, 130, 13, 3, b'C');
    player(&mut s, 4, 130, 9, 1, b'S');
    player(&mut s, 5, 130, 11, 5, b'T');
    let rec = 90_186 + 62 * 129;
    for (k, id) in [6u16, 1, 2, 3, 4, 5].iter().enumerate() {
        put_word(&mut s, rec + 2 * k, *id);
    }
    s[rec + 0x37] = 1;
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
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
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
        let keepers: Vec<u16> = players.iter().copied().filter(|&p| w.group(p) == 0).collect();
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
        assert_eq!(clubs.len() as u64, want["clubs_with_members"], "{path}: clubs");
        assert_eq!(keepers.len() as u64, want["goalkeepers"], "{path}: goalkeepers");
        assert_eq!(sum(false), want["count_sum_outfield"], "{path}: outfield sum");
        assert_eq!(sum(true), want["count_sum_goalkeepers"], "{path}: keepers' sum");
        assert!(w.membership_mismatches().is_empty(), "{path}: membership");
        assert!(players.iter().all(|&p| !w.surname(p).is_empty()), "{path}: unnamed");
        read += 1;
    }
    assert!(read > 0, "ONENIL_ORIGINALS holds none of the recorded saves");
    eprintln!("{read} of {} recorded saves read", record["saves"].as_object().unwrap().len());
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
    let got: Vec<(String, u8)> = w.members(human).iter().map(|&p| (w.label(p), w.count(p))).collect();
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
