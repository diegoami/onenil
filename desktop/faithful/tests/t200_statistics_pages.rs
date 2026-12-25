//! [designed:T200] The statistics pages against the original's own routine (`tools/t200_statistics_record.py`,
//! `records/T200/statistics-r0001.json`): every cell of the screen, five divisions under two made-up seasons.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::World,
    Campaign,
};
use onenil_desktop::{
    controller::{Controller, Key, Screen},
    original_screen::Page,
    statistics,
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

/// The same made-up season as the recorder's.
fn season(world: &mut GuestWorld, seed: usize, week: u8) {
    let order = world.region(Region::TableOrder).to_vec();
    for p in 1..3921 {
        world.set_u8(Region::Players15, 15 * p + 5, ((p * 7 + seed) % 23) as u8);
    }
    for c in 1..81 {
        let at = 12 * (c - 1);
        world.set_u8(Region::Clubs12, at + 2, ((c * 5 + seed) % 11) as u8);
        world.set_u8(Region::Clubs12, at + 3, ((c * 3 + seed) % 9) as u8);
        world.set_u8(Region::Clubs12, at + 6, ((c * 7 + seed) % 8) as u8);
        world.set_u8(Region::Clubs12, at + 7, ((c * 11 + seed) % 10) as u8);
        let goals = ((c * 13 + seed) % 60) as u16;
        let against = ((c * 17 + seed) % 55) as u16;
        for (i, byte) in goals
            .to_le_bytes()
            .into_iter()
            .chain(against.to_le_bytes())
            .enumerate()
        {
            world.set_u8(Region::Clubs12, at + 8 + i, byte);
        }
    }
    world.set_u8(Region::State, 0, week);
    for d in 0..5 {
        for row in 1..5 {
            let club = if (d + row + seed) % 7 == 0 {
                0
            } else {
                order[16 * d + (row * seed) % 16]
            };
            world.set_u8(Region::State, 0x2F + 4 * d + row, club);
            world.set_u8(
                Region::State,
                0x43 + 4 * d + row,
                (row + d + seed % 9) as u8,
            );
        }
    }
}

fn digest(page: &Page) -> String {
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    Sha256::digest(cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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
        ("clubs12", world.region(Region::Clubs12)),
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
fn the_pages_are_the_originals_cell_for_cell() {
    let Some((exe, world, guest)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T200/statistics-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    for case in record["cases"].as_array().unwrap() {
        let mut guest = guest.clone();
        season(
            &mut guest,
            case["seed"].as_u64().unwrap() as usize,
            case["week"].as_u64().unwrap() as u8,
        );
        let made = World::new(guest.to_save_bytes(), world.league.clone()).unwrap();
        let division = case["division"].as_u64().unwrap() as usize;
        let page = if division == 0 {
            assert!(statistics::locked(&made));
            let mut page = Page::default();
            onenil_desktop::original_screen::message_over(
                &mut page,
                &statistics::notice(&exe).unwrap(),
            );
            page
        } else {
            assert!(!statistics::locked(&made));
            statistics::page(&exe, &made, division).unwrap()
        };
        if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            let name = format!(
                "{}-{}.bin",
                case["case"].as_str().unwrap().replace(' ', "-"),
                case["seed"]
            );
            std::fs::write(std::path::Path::new(&dir).join(name), cells).unwrap();
        }
        if digest(&page) != case["screen"].as_str().unwrap() {
            differ.push(format!("{} seed {}", case["case"], case["seed"]));
        }
    }
    assert!(differ.is_empty(), "{differ:?}");
}

#[test]
fn the_window_opens_the_originals_page_and_steps_the_divisions() {
    let Some((_, world, guest)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let window = |week: u8| {
        let mut guest = guest.clone();
        season(&mut guest, 3, week);
        let made = World::new(guest.to_save_bytes(), world.league.clone()).unwrap();
        let mut c = Controller::default();
        c.editor.campaign = Campaign::from_world(made).unwrap();
        c.original = onenil_desktop::week::cached_original();
        c.screen = Screen::Main;
        c.menu = 11;
        c.key(Key::Enter);
        c
    };
    // before the fourth league match: the row 25, and any key goes back
    let mut c = window(8);
    assert!(c.screen == Screen::Statistics && c.statistics_locked);
    c.key(Key::Char('x'));
    assert_eq!(c.screen, Screen::Main);
    // it opens on the manager's division and its keys wrap
    let mut c = window(20);
    let own = c.statistics_division;
    assert!(c.screen == Screen::Statistics && !c.statistics_locked);
    assert_eq!(own, statistics::opening(c.editor.campaign.world().unwrap()));
    for (key, expected) in [
        (Key::End, 5),
        (Key::Enter, 1),
        (Key::Up, 5),
        (Key::Right, 1),
        (Key::Left, 5),
        (Key::Home, 1),
        (Key::PageDown, 5),
        (Key::PageUp, 1),
        (Key::Char('x'), 1),
    ] {
        c.key(key);
        assert_eq!(c.statistics_division, expected, "{key:?}");
        assert_eq!(c.screen, Screen::Statistics);
    }
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}
