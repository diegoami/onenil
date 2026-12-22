//! T166: the guest world, a save and its league as one mutable image, written
//! back byte for byte (archaeology F03 R24-R51, F160 §1).
//!
//! The synthetic tests build the save and the league by code, with no
//! original byte, and run everywhere. The corpus test reads the player's own
//! saves from `ONENIL_ORIGINALS` (else `.cache`) and skips without them.
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region, ORDER};
use onenil_campaign::world::{League, World, SAVE_SIZE};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const RECORD: &[u8] = include_bytes!("../fixtures/world-r0001.json");

/// F03's save table: (region, offset, size), written out here independently of
/// the module's own table so that the two are checked against each other.
const F03: [(Region, usize, usize); 28] = [
    (Region::HeaderByte, 0, 1),
    (Region::HeaderYear, 1, 2),
    (Region::Players8, 3, 31_368),
    (Region::Players15, 31_371, 58_815),
    (Region::Clubs62, 90_186, 10_912),
    (Region::Clubs12, 101_098, 2_112),
    (Region::Clubs174, 103_210, 30_624),
    (Region::Clubs58, 133_834, 10_208),
    (Region::State, 144_042, 247),
    (Region::TableOrder, 144_289, 176),
    (Region::Dca6, 144_465, 8),
    (Region::Dcae, 144_473, 8),
    (Region::Dcb6, 144_481, 96),
    (Region::HumanClubs, 144_577, 2),
    (Region::Seed, 144_579, 2),
    (Region::Dcbc, 144_581, 1_770),
    (Region::Clubs46, 146_351, 8_096),
    (Region::Managers, 154_447, 188),
    (Region::Dcc8, 154_635, 4_004),
    (Region::Dcd4, 158_639, 1_001),
    (Region::Names11, 159_640, 11_011),
    (Region::Dcd0, 170_651, 1_001),
    (Region::Initials, 171_652, 3_921),
    (Region::D936, 175_573, 176),
    (Region::D9e6, 175_749, 176),
    (Region::Dcdc, 175_925, 464),
    (Region::Dce0, 176_389, 1),
    (Region::Dce2, 176_390, 18_036),
];

/// A save whose every byte is a function of its position, so that a block
/// written in the wrong place cannot go unseen.
fn synthetic_save() -> Vec<u8> {
    let mut s: Vec<u8> = (0..SAVE_SIZE)
        .map(|i| (i.wrapping_mul(31) ^ (i >> 8)) as u8)
        .collect();
    s[0] = 9;
    s[1..3].copy_from_slice(&1995u16.to_le_bytes());
    s
}

fn synthetic_league(save: &[u8]) -> League {
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    for (i, b) in data.iter_mut().enumerate().skip(6) {
        *b = (i % 251) as u8;
    }
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    League::new(data).unwrap()
}

fn world() -> GuestWorld {
    let save = synthetic_save();
    let league = synthetic_league(&save);
    GuestWorld::load(save, league).unwrap()
}

#[test]
fn the_region_table_is_f03s() {
    assert_eq!(ORDER.len(), 28);
    let mut end = 0;
    for (i, &(region, at, size)) in F03.iter().enumerate() {
        assert_eq!(ORDER[i], region, "write order, block {i}");
        assert_eq!(region.offset(), at, "{}", region.label());
        assert_eq!(region.size(), size, "{}", region.label());
        assert_eq!(at, end, "{} is contiguous", region.label());
        end = at + size;
    }
    assert_eq!(end, SAVE_SIZE);
}

#[test]
fn a_synthetic_save_round_trips_identical() {
    let save = synthetic_save();
    let g = world();
    assert_eq!(g.to_save_bytes(), save);
    assert_eq!(g.image(), &save[..]);
}

#[test]
fn a_writer_with_two_blocks_swapped_fails() {
    let save = synthetic_save();
    let g = world();
    let mut order = ORDER;
    order.swap(3, 4); // R27 and R28
    let swapped = g.to_save_bytes_in(&order);
    assert_eq!(swapped.len(), SAVE_SIZE);
    assert_ne!(swapped, save);
}

#[test]
fn a_write_lands_in_its_block_and_nowhere_else() {
    let save = synthetic_save();
    let mut g = world();
    g.set_u16(Region::State, 0x58, 0xBEEF);
    g.set_i16(Region::Clubs62, 62, -2);
    g.set_i32(Region::Managers, 82, -123_456);
    g.add_u8(Region::State, 0, 255); // wraps
    assert_eq!(g.u16(Region::State, 0x58), 0xBEEF);
    assert_eq!(g.i16(Region::Clubs62, 62), -2);
    assert_eq!(g.i32(Region::Managers, 82), -123_456);
    assert_eq!(g.u8(Region::State, 0), save[144_042].wrapping_add(255));
    let out = g.to_save_bytes();
    let changed: Vec<usize> = (0..SAVE_SIZE).filter(|&i| out[i] != save[i]).collect();
    // the u16 (2), the i16 (2), the i32 (4) and the wrapped byte (1), at most
    assert!(changed.len() <= 9, "{} bytes changed", changed.len());
    assert!(changed.iter().all(|&i| {
        [Region::State, Region::Clubs62, Region::Managers]
            .iter()
            .any(|r| r.range().contains(&i))
    }));
    assert_eq!(&out[144_042 + 0x58..144_042 + 0x5A], &[0xEF, 0xBE]);
}

#[test]
fn league_only_blocks_are_the_league_files_and_never_written_back() {
    let save = synthetic_save();
    let g = world();
    let n = 40;
    assert_eq!(
        g.league_region(LeagueRegion::PoolSize),
        &g.league().bytes()[4..6]
    );
    assert_eq!(g.league_region(LeagueRegion::ClubNames).len(), 2_816);
    assert_eq!(g.league_region(LeagueRegion::NamePool).len(), n + 1);
    assert_eq!(g.league_region(LeagueRegion::NameOffsets).len(), 7_844);
    assert_eq!(g.league_region(LeagueRegion::PlayerBlockB).len(), 3_921);
    assert_eq!(g.league_region(LeagueRegion::ClubBlockC).len(), 176);
    assert_eq!(g.league_region(LeagueRegion::ClubBlock528).len(), 528);
    assert_eq!(
        g.league_region(LeagueRegion::PlayerBlockB),
        &g.league().bytes()[16_299 + n + 1 + 7_844 + 3_921..][..3_921]
    );
    assert_eq!(g.to_save_bytes(), save);
}

#[test]
fn a_save_of_another_size_or_another_league_is_refused() {
    let save = synthetic_save();
    let league = synthetic_league(&save);
    let mut short = save.clone();
    short.pop();
    assert!(GuestWorld::load(short, league.clone()).is_err());
    let mut other = save.clone();
    other[0] = 25;
    assert!(GuestWorld::load(other, league).is_err());
}

#[test]
fn the_world_is_a_read_view_over_the_image() {
    let save = synthetic_save();
    let league = synthetic_league(&save);
    let w = World::new(save.clone(), league).unwrap();
    assert_eq!(w.save_bytes(), &save[..]);
    assert_eq!(w.week(), save[144_042]);
}

// --- the corpus -------------------------------------------------------------

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir())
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
fn every_corpus_save_round_trips_sha256_identical() {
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
        let league = league_for(&root, &save);
        let g = GuestWorld::load(save.clone(), league).unwrap();
        let out = g.to_save_bytes();
        let sha = |b: &[u8]| format!("{:x}", Sha256::digest(b));
        assert_eq!(sha(&out), sha(&save), "{path}: round trip");
        assert_eq!(sha(&out), want["sha256"], "{path}: the recorded save");
        read += 1;
    }
    assert!(
        read > 0,
        "ONENIL_ORIGINALS holds none of the recorded saves"
    );
    eprintln!("{read} corpus saves round-tripped sha256-identical");
}

/// R20 (the league file's pairs, F351/F411) is the file's last 7,840 bytes, wherever the pool ends: the offset follows the pool size
/// (ENGL-94 59,084; ENGL-95, 30 bytes more pool, 59,114).
#[test]
fn the_player_pairs_are_the_last_7840_bytes_whatever_the_pool() {
    for n in [40usize, 70] {
        let len = 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 176 + 3_920 * 2;
        let mut data = vec![0u8; len];
        data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
        for (i, b) in data[len - 7_840..].iter_mut().enumerate() {
            *b = (i % 251) as u8 + 1;
        }
        let mut save = vec![0u8; SAVE_SIZE];
        save[..3].copy_from_slice(&data[..3]);
        let g = GuestWorld::load(save, League::new(data.clone()).unwrap()).unwrap();
        let pairs = g.league_region(LeagueRegion::PlayerPairs);
        assert_eq!(pairs.len(), 7_840);
        assert_eq!(pairs, &data[len - 7_840..], "n = {n}");
    }
}

/// With the player's own league files: R20 is the last 7,840 bytes of each (ENGL-94 at 59,084, ENGL-95 at 59,114: F411), by the pool size.
/// Skips without originals; holds only offsets and lengths.
#[test]
fn every_league_files_pairs_end_the_file() {
    let Some(root) = originals() else {
        eprintln!("skipped: no originals");
        return;
    };
    let mut seen = 0;
    for name in ["ENGL-94.DAT", "ENGL-95.DAT", "ITAL-94.DAT", "SCOT-94.DAT"] {
        let Ok(data) = std::fs::read(root.join("One-Nil96").join(name)) else {
            continue;
        };
        let mut save = vec![0u8; SAVE_SIZE];
        save[..3].copy_from_slice(&data[..3]);
        let g = GuestWorld::load(save, League::new(data.clone()).unwrap()).unwrap();
        let pairs = g.league_region(LeagueRegion::PlayerPairs);
        assert_eq!(pairs, &data[data.len() - 7_840..], "{name}");
        match name {
            "ENGL-94.DAT" => assert_eq!(data.len() - 7_840, 59_084),
            "ENGL-95.DAT" => assert_eq!(data.len() - 7_840, 59_114),
            _ => {}
        }
        seen += 1;
    }
    assert!(seen > 0, "originals present but no league file read");
}
