//! T165: an original world replaces the seed and remains its own authority.
use onenil_campaign::{
    world::{League, World, SAVE_SIZE},
    Campaign,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const LEAGUE_RECORD: &[u8] = include_bytes!("../fixtures/league-r0001.json");
const LEAGUE_RECORD_SHA: &str = "25a990605cae164e8d59face9db01814353a514ec26b00acfeb1702b46cba463";

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "onenil-original-world-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn word(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn league() -> Vec<u8> {
    let names = ["", "One", "Two"];
    let pool = names.concat().into_bytes();
    let offsets_at = 16_299 + pool.len();
    let mut bytes = vec![0; offsets_at + 2 * 3922 + 3921 + 3921];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    word(&mut bytes, 4, (pool.len() - 1) as u16);
    for club in 1..=176u16 {
        let name = match club {
            7 => "Managed".to_owned(),
            130 => "Opponent".to_owned(),
            _ => format!("C{club}"),
        };
        let at = 118 + 16 * (usize::from(club) - 1);
        bytes[at] = name.len() as u8;
        bytes[at + 1..at + 1 + name.len()].copy_from_slice(name.as_bytes());
    }
    for division in 0..7usize {
        let name = format!("DIV{division}");
        bytes[6 + 16 * division] = name.len() as u8;
        bytes[7 + 16 * division..7 + 16 * division + name.len()].copy_from_slice(name.as_bytes());
    }
    bytes[16_299..16_299 + pool.len()].copy_from_slice(&pool);
    let mut offset = 0u16;
    for index in 0..3922usize {
        word(&mut bytes, offsets_at + 2 * index, offset);
        if index < names.len() {
            offset += names[index].len() as u16;
        }
    }
    bytes
}

fn save(manager: u8) -> Vec<u8> {
    let mut bytes = vec![0; SAVE_SIZE];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    bytes[144_042] = 9; // week
    bytes[144_043] = 1; // season counter: 1994/95
    bytes[144_046] = manager;
    word(&mut bytes, 144_042 + 2 * usize::from(manager) + 3, 1);
    bytes[144_577..144_579].copy_from_slice(&[130, 7]);
    let manager_name = 159_640 + 11;
    bytes[manager_name] = 4;
    bytes[manager_name + 1..manager_name + 5].copy_from_slice(b"Boss");
    let cash = 154_447 + 94 + 82;
    bytes[cash..cash + 4].copy_from_slice(&(-480i32).to_le_bytes());
    for (id, club, initial) in [(1u16, 7u8, b'A'), (2, 7, b'B')] {
        let id = usize::from(id);
        bytes[3 + 8 * id] = club;
        bytes[3 + 8 * id + 1] = 20 + id as u8;
        bytes[3 + 8 * id + 6] = id as u8;
        bytes[3 + 8 * id + 7] = id as u8;
        bytes[31_371 + 15 * id + 8] = 30;
        bytes[31_371 + 15 * id + 10] = 17;
        bytes[171_652 + id] = initial;
    }
    let club = 90_186 + 62 * 6;
    word(&mut bytes, club, 1);
    word(&mut bytes, club + 2, 2);
    bytes[club + 57] = 75;
    bytes[club + 0x37] = 2;
    word(&mut bytes, 144_042 + 0x80, 2);
    // Week 10: Managed at home to Opponent; the reciprocal row is away.
    let fixture = 103_210 + 174 * 6 + 3 * 9;
    bytes[fixture..fixture + 3].copy_from_slice(&[0, 130, 1]);
    let reverse = 103_210 + 174 * 129 + 3 * 9;
    bytes[reverse..reverse + 3].copy_from_slice(&[0, 7, 0]);
    bytes
}

fn campaign(manager: u8) -> (Fixture, Campaign) {
    let fixture = Fixture::new();
    let league_path = fixture.0.join("SCOT-95.DAT");
    let save_path = fixture.0.join("SAVE1.1-0");
    std::fs::write(&league_path, league()).unwrap();
    std::fs::write(&save_path, save(manager)).unwrap();
    let world = World::load(&save_path, &league_path).unwrap();
    let campaign = Campaign::from_world(world).unwrap();
    (fixture, campaign)
}

#[test]
fn the_world_replaces_the_seed_and_refuses_projection_drift_or_export() {
    let (_fixture, mut campaign) = campaign(2);
    assert!(campaign.is_original_world());
    assert_eq!(campaign.namespace.league, "SCOT-95.DAT");
    assert_eq!(campaign.manager.name, "Boss");
    assert_eq!(campaign.club.name, "Managed");
    assert_eq!(campaign.cash, -480);
    assert_eq!(campaign.week_index, 9);
    assert_eq!(
        (campaign.season.start_year, campaign.season.end_year),
        (1994, 1995)
    );
    assert_eq!(
        campaign
            .players
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["A One", "B Two"]
    );
    assert_eq!(campaign.club.reserves[0], Some(2));
    assert_eq!(campaign.next_fixture.slot, 10);
    assert_eq!(campaign.next_fixture.opponent_name, "Opponent");
    assert_eq!(campaign.next_fixture.venue_code, 1);
    assert!(campaign
        .encode()
        .unwrap_err()
        .contains("no native JSON export"));
    assert!(campaign
        .set_position(1, 3)
        .unwrap_err()
        .contains("read-only"));
    campaign.cash += 1;
    assert!(campaign
        .validate()
        .unwrap_err()
        .contains("projection differs"));
}

#[test]
fn no_active_club_and_no_fixture_are_valid_loaded_states() {
    let (_fixture, campaign) = campaign(0);
    assert_eq!(campaign.manager.slot, 0);
    assert_eq!(campaign.club.id, 0);
    assert_eq!(campaign.club.name, "");
    assert!(campaign.players.is_empty());
    assert_eq!(campaign.cash, 0);
    assert_eq!(campaign.next_fixture.opponent, 0);
    assert_eq!(campaign.next_fixture.opponent_name, "");
    campaign.validate().unwrap();
}

#[test]
fn path_loaded_league_identity_is_the_real_file() {
    let fixture = Fixture::new();
    let path = fixture.0.join("SCOT-95.DAT");
    std::fs::write(&path, league()).unwrap();
    let league = League::load(path).unwrap();
    assert_eq!(league.name(), Some("SCOT-95.DAT"));
    assert_eq!(league.year(), 1995);
}

fn originals() -> Option<PathBuf> {
    // ONENIL_ORIGINALS, else the repository's own .cache (a cloud session's
    // tools/cloud-setup.sh restores it there; docs/artifacts.md)
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|path| path.join("One-Nil96").is_dir())
}

fn matching_league(root: &Path, save: &[u8]) -> League {
    let mut paths: Vec<_> = std::fs::read_dir(root.join("One-Nil96"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("dat"))
        })
        .collect();
    paths.sort();
    let matching: Vec<_> = paths
        .into_iter()
        .filter(|path| std::fs::read(path).unwrap()[..3] == save[..3])
        .collect();
    assert_eq!(matching.len(), 1, "the save must name one league");
    League::load(&matching[0]).unwrap()
}

fn latest_league_round(world: &World) -> Option<u8> {
    (1..=world.week()).rev().find(|&week| {
        (1..=176u8).any(|club| {
            matches!(world.calendar_entry(club, week), Some((0, opponent, 1, 4)) if opponent != 0)
        })
    })
}

#[test]
fn every_available_t159_save_reprojects_as_a_campaign() {
    assert_eq!(
        format!("{:x}", Sha256::digest(LEAGUE_RECORD)),
        LEAGUE_RECORD_SHA
    );
    let Some(root) = originals() else {
        eprintln!("skipped: ONENIL_ORIGINALS names no One-Nil96 directory");
        return;
    };
    let record: Value = serde_json::from_slice(LEAGUE_RECORD).unwrap();
    let mut read = 0;
    for (name, expected) in record["saves"].as_object().unwrap() {
        let Ok(save) = std::fs::read(root.join(name)) else {
            continue;
        };
        assert_eq!(
            format!("{:x}", Sha256::digest(&save)),
            expected["sha256"],
            "{name}"
        );
        let league = matching_league(&root, &save);
        assert_eq!(league.sha256(), expected["league_sha256"], "{name}");
        let world = World::new(save, league).unwrap();
        assert_eq!(u64::from(world.week()), expected["week"], "{name}");
        assert_eq!(
            u64::from(world.points_per_win()),
            expected["points_per_win"],
            "{name}"
        );
        let league_clubs = (1..=176u8)
            .filter(|&club| {
                (1..=58).any(|week| {
                    matches!(world.calendar_entry(club, week), Some((0, opponent, _, _)) if opponent != 0)
                })
            })
            .count();
        assert_eq!(league_clubs as u64, expected["league_clubs"], "{name}");
        let rows = (1..=176u8)
            .filter(|&club| world.league_row(club).played != 0)
            .count();
        assert_eq!(rows as u64, expected["rows_with_matches"], "{name}");
        let form_nonzero = (1..=176u8)
            .filter(|&club| {
                world
                    .form_counters(club)
                    .into_iter()
                    .chain(world.form_bests(club))
                    .any(|value| value != 0)
            })
            .count();
        if let Some(value) = expected.get("form_bytes_nonzero_clubs") {
            assert_eq!(form_nonzero as u64, *value, "{name}");
        }
        assert_eq!(
            latest_league_round(&world).map(u64::from),
            expected["last_round"].as_u64(),
            "{name}"
        );
        Campaign::from_world(world).unwrap_or_else(|error| panic!("{name}: {error}"));
        read += 1;
    }
    assert!(read > 0, "none of the recorded saves is available");
    eprintln!("{read} T159 saves reprojected as campaigns");
}

#[test]
fn the_shipped_save_equals_t65_and_t54s_form_rows_are_direct_saved_values() {
    let Some(root) = originals() else {
        eprintln!("skipped: ONENIL_ORIGINALS names no One-Nil96 directory");
        return;
    };
    let save = std::fs::read(root.join("One-Nil96/SAVE1.1-0")).unwrap();
    let world = World::new(
        save,
        matching_league(
            &root,
            &std::fs::read(root.join("One-Nil96/SAVE1.1-0")).unwrap(),
        ),
    )
    .unwrap();
    let loaded = Campaign::from_world(world).unwrap();
    let seed: Value =
        serde_json::from_slice(include_bytes!("../fixtures/research-seed.json")).unwrap();
    assert_eq!(loaded.source_projection().unwrap(), seed["initial"]);
    assert_eq!(
        loaded.source_projection().unwrap(),
        Campaign::initial().unwrap().source_projection().unwrap()
    );

    let record: Value = serde_json::from_slice(LEAGUE_RECORD).unwrap();
    let digest = record["t54"]["save_sha256"].as_str().unwrap();
    let (name, _) = record["saves"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, value)| value["sha256"] == digest)
        .unwrap();
    let save = std::fs::read(root.join(name)).unwrap();
    let world = World::new(
        save,
        matching_league(&root, &std::fs::read(root.join(name)).unwrap()),
    )
    .unwrap();
    let names = [
        "Consecutive wins",
        "Consecutive defeats",
        "Games without a win",
        "Games without defeat",
    ];
    let rows: Vec<_> = world
        .form_rows(1)
        .into_iter()
        .zip(names)
        .map(|((club, count), name)| serde_json::json!([name, world.club_name(club), count]))
        .collect();
    assert_eq!(Value::Array(rows), record["t54"]["form_rows"]);
}
