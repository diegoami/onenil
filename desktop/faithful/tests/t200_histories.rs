//! [designed:T200] The player history list and the team histories against the original's own routine
//! (`tools/t200_histories_record.py`, `records/T200/histories-r0001.json`): every cell at the last key.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::World,
    Campaign,
};
use onenil_desktop::{
    controller::{Controller, Key, Screen},
    original_screen::Page,
    team_history::{Histories, Turned},
};
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn shipped() -> Option<(Arc<Exe>, World, GuestWorld)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .ok()?
        .with_exe(exe.clone());
    Some((exe, world, guest))
}

/// The same made-up log, records and squads as the recorder's.
fn season(world: &mut GuestWorld, seed: usize, entries: usize, club: bool) {
    let slot = usize::from(world.u8(Region::State, 4)).clamp(1, 2);
    if !club {
        world.set_u8(Region::HumanClubs, slot - 1, 0);
    }
    let base = 9018 * (slot - 1);
    for i in 1..=500usize {
        for k in 0..18 {
            world.set_u8(Region::Dce2, base + 18 * i + k, 0);
        }
    }
    for i in 1..=entries {
        let at = base + 18 * i;
        let n = i + seed;
        let age = if i % 13 == 5 { 14 } else { 17 + n % 18 };
        let position = if n % 5 == 0 { 0 } else { 1 + n % 13 };
        let fee = if n % 11 == 10 {
            0
        } else {
            25_000 * (1 + n * n % 90)
        };
        let mut e = vec![b'A' + (n % 26) as u8];
        e.extend(((1 + 7 * n % 1000) as u16).to_le_bytes());
        e.extend([
            (n % 2) as u8,
            (1 + (13 * n + 2) % 80) as u8,
            age as u8,
            position as u8,
        ]);
        e.extend((fee as u32).to_le_bytes());
        e.extend(((3 * n % 200) as u16).to_le_bytes());
        e.extend(((n % 40) as u16).to_le_bytes());
        e.extend(((1 + i / 20) as u16).to_le_bytes());
        e.push((1 + n % 50) as u8);
        for (k, byte) in e.into_iter().enumerate() {
            world.set_u8(Region::Dce2, at + k, byte);
        }
    }
    for c in 1..=80usize {
        let at = 46 * (c - 1);
        let mut r = [0u8; 46];
        for (k, byte) in r.iter_mut().enumerate().take(0x14) {
            *byte = ((c * (k + 3) + seed) % 90) as u8;
        }
        for (start, skip, step) in [(0x14, 3, 7), (0x18, 4, 11)] {
            if (c + seed) % skip != 0 {
                r[start] = (1 + (c * step) % 80) as u8;
                r[start + 1] = (c % 5) as u8;
                r[start + 2] = ((c * 5 + seed + start) % 256) as u8;
            }
        }
        for (k, start) in [0x1C, 0x22, 0x28].into_iter().enumerate() {
            if (c + k + seed) % 2 == 0 {
                let id = ((c * 3 + k) as u16).to_le_bytes();
                let value = (((c * (k + 1)) % 25) as u16).to_le_bytes();
                r[start..start + 6].copy_from_slice(&[
                    id[0],
                    id[1],
                    value[0],
                    value[1],
                    b'A' + (c % 26) as u8,
                    ((c + k) % 14) as u8,
                ]);
            }
        }
        for (k, byte) in r.into_iter().enumerate() {
            world.set_u8(Region::Clubs46, at + k, byte);
        }
    }
    for p in 1..3921usize {
        for (k, byte) in (((p * 3 + seed) % 300) as u16)
            .to_le_bytes()
            .into_iter()
            .chain((((p * 11 + seed) % 200) as u16).to_le_bytes())
            .enumerate()
        {
            world.set_u8(Region::Players15, 15 * p + k, byte);
        }
        world.set_u8(Region::Players15, 15 * p + 5, ((p + seed) % 30) as u8);
    }
}

/// A foreign club at the eightieth place, as the recorder puts one there.
fn foreign(guest: &mut GuestWorld, world: &World) {
    let countries = guest.league_region(LeagueRegion::ClubBlockA).to_vec();
    let home = world.save_bytes()[Region::HeaderByte.offset()];
    let order = guest.region(Region::TableOrder).to_vec();
    let j = (80..176)
        .find(|&j| countries[usize::from(order[j]) - 1] != home)
        .unwrap();
    guest.set_u8(Region::TableOrder, 79, order[j]);
    guest.set_u8(Region::TableOrder, j, order[79]);
}

fn digest(page: &Page) -> String {
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    Sha256::digest(cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn key(code: u64) -> Key {
    match code {
        2 => Key::Enter,
        5 => Key::Up,
        6 => Key::Down,
        7 => Key::Left,
        8 => Key::Right,
        9 => Key::Home,
        10 => Key::End,
        11 => Key::PageUp,
        12 => Key::PageDown,
        other => panic!("{other}"),
    }
}

/// The dump the recorder runs the original on; written only when asked for.
#[test]
fn dump() {
    let (Some(dir), Some((_, _, world))) = (std::env::var_os("ONENIL_T200_DUMP"), shipped()) else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    for (name, bytes) in [
        ("state", world.region(Region::State)),
        ("tableorder", world.region(Region::TableOrder)),
        ("year", world.region(Region::HeaderYear)),
        ("home", world.region(Region::HeaderByte)),
        (
            "countries",
            world.league_region(LeagueRegion::ClubBlockA),
        ),
        ("log", world.region(Region::Dce2)),
        ("clubs46", world.region(Region::Clubs46)),
        ("clubs62", world.region(Region::Clubs62)),
        ("players8", world.region(Region::Players8)),
        ("players15", world.region(Region::Players15)),
        ("initials", world.region(Region::Initials)),
        ("humans", &world.region(Region::HumanClubs)[..2]),
        ("names", world.league_region(LeagueRegion::NamePool)),
        ("offsets", world.league_region(LeagueRegion::NameOffsets)),
        ("clubnames", world.league_region(LeagueRegion::ClubNames)),
        (
            "divisions",
            world.league_region(LeagueRegion::DivisionNames),
        ),
    ] {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}

#[test]
fn the_screens_are_the_originals_cell_for_cell() {
    let Some((exe, world, guest)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T200/histories-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let last = usize::from(exe.ds(2, 1).unwrap()[0]);
    let mut differ = Vec::new();
    for case in record["cases"].as_array().unwrap() {
        let mut guest = guest.clone();
        season(
            &mut guest,
            case["seed"].as_u64().unwrap() as usize,
            case["entries"].as_u64().unwrap() as usize,
            case["club"].as_bool().unwrap(),
        );
        if case["foreign"].as_bool().unwrap() {
            foreign(&mut guest, &world);
        }
        let made = World::new(guest.to_save_bytes(), world.league.clone()).unwrap();
        let mut screens = Histories::default();
        for code in case["keys"].as_array().unwrap() {
            assert_eq!(
                screens.key(&made, last, key(code.as_u64().unwrap())),
                Turned::Stays
            );
        }
        let page = screens.page(&exe, &made).unwrap();
        if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{}.bin", case["case"].as_str().unwrap())),
                cells,
            )
            .unwrap();
        }
        if digest(&page) != case["screen"].as_str().unwrap() {
            differ.push(case["case"].as_str().unwrap().to_string());
        }
    }
    assert!(differ.is_empty(), "{differ:?}");
}

#[test]
fn the_window_goes_from_the_menu_to_the_list_the_team_page_and_back() {
    let Some((_, world, guest)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let mut guest = guest.clone();
    season(&mut guest, 1, 40, true);
    let made = World::new(guest.to_save_bytes(), world.league.clone()).unwrap();
    let mut c = Controller::default();
    c.editor.campaign = Campaign::from_world(made).unwrap();
    c.original = onenil_desktop::week::cached_original();
    c.screen = Screen::Main;
    c.menu = 12;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::TeamHistory);
    assert_eq!(c.histories, Some(Histories::default()));
    c.key(Key::PageDown);
    assert_eq!(c.histories.unwrap().top, 8);
    c.key(Key::Enter);
    assert!(c.histories.unwrap().team.is_some());
    c.key(Key::Space);
    // [confirmed: F679 section 3] the club's squad is asked for; the application, which holds the game, opens it
    assert!(c.squad_of.take().is_some());
    c.key(Key::Enter);
    assert_eq!(c.histories.unwrap().team, None);
    assert_eq!(c.histories.unwrap().top, 8);
    c.key(Key::Enter);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}
