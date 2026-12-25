//! [designed:T200] The league table, the league results and the weekly fixtures against the original's own routines
//! (`tools/t200_league_record.py`, `records/T200/league-r0001.json`): the whole screen, on the shipped game played on,
//! browsed from the menu and as the week shows them.
use onenil_campaign::{
    exe::Exe,
    guest::{LeagueRegion, Region},
    world::{League, World},
};
use onenil_desktop::{
    cups::{draw_screen, Drawn},
    original_screen::{fixtures, league_results, league_table, navigate, Page, Step},
};
use onenil_season::{guest_rng, machine::Machine, Inputs};
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// How many weeks of the shipped game are played.
const WEEKS: usize = 14;

/// The world after each week played, and the shipped one before it.
fn weeks() -> Option<(Arc<Exe>, Vec<World>)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let save = std::fs::read(folder.join("SAVE1.1-0")).ok()?;
    let league = League::load(folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let mut machine = Machine::load(exe.clone(), league.clone(), save.clone()).ok()?;
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    let mut all = vec![World::new(save, league.clone()).ok()?];
    for _ in 0..WEEKS {
        machine.advance(&mut rng, &Inputs::default()).ok()?;
        onenil_season::week::menu::return_to_menu(&mut machine.world);
        all.push(World::new(machine.world.to_save_bytes(), league.clone()).ok()?);
    }
    Some((exe, all))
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
    let (Some(dir), Some((_, all))) = (std::env::var_os("ONENIL_T200_DUMP"), weeks()) else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    for (number, world) in all.iter().enumerate() {
        let guest = onenil_campaign::guest::GuestWorld::load(
            world.save_bytes().to_vec(),
            world.league.clone(),
        )
        .unwrap();
        let into = dir.join(format!("w{number:02}"));
        std::fs::create_dir_all(&into).unwrap();
        for (name, bytes) in [
            ("state", guest.region(Region::State)),
            ("tableorder", guest.region(Region::TableOrder)),
            ("year", guest.region(Region::HeaderYear)),
            ("home", guest.region(Region::HeaderByte)),
            ("players8", guest.region(Region::Players8)),
            ("players15", guest.region(Region::Players15)),
            ("clubs62", guest.region(Region::Clubs62)),
            ("clubs12", guest.region(Region::Clubs12)),
            ("clubs174", guest.region(Region::Clubs174)),
            ("clubs58", guest.region(Region::Clubs58)),
            ("initials", guest.region(Region::Initials)),
            ("humans", &guest.region(Region::HumanClubs)[..2]),
            ("names", guest.league_region(LeagueRegion::NamePool)),
            ("offsets", guest.league_region(LeagueRegion::NameOffsets)),
            ("clubnames", guest.league_region(LeagueRegion::ClubNames)),
            ("countries", guest.league_region(LeagueRegion::ClubBlockA)),
            (
                "divisions",
                guest.league_region(LeagueRegion::DivisionNames),
            ),
        ] {
            std::fs::write(into.join(name), bytes).unwrap();
        }
    }
}

/// Every third club of the five leagues ticked to be watched (`+0x3A`), as the recorder ticks them.
fn with_ticks(world: &World) -> World {
    let mut guest =
        onenil_campaign::guest::GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
            .unwrap();
    for club in (1..81).step_by(3) {
        guest.set_u8(Region::Clubs62, 62 * (club - 1) + 0x3A, 1);
    }
    World::new(guest.to_save_bytes(), world.league.clone()).unwrap()
}

/// The page one case shows.
fn shown(exe: &Exe, world: &World, case: &serde_json::Value) -> Option<Page> {
    let page = case["page"].as_u64().unwrap() as usize;
    match case["screen"].as_str().unwrap() {
        "table" => league_table(exe, world, page as u8),
        "table of the week" => draw_screen(exe, world, Drawn::Table { league: page as u8 }),
        "results" => league_results(exe, world, world.week(), page as u8),
        "results of the week" => draw_screen(
            exe,
            world,
            Drawn::Results {
                week: world.week(),
                league: page as u8,
            },
        ),
        "fixtures" => {
            let week = world.week() + 1;
            let count = onenil_desktop::original_screen::fixture_count(exe, world, week)?;
            let (mut cursor, mut top) = (1, 1);
            for key in case["keys"].as_array().unwrap() {
                let step = match key.as_u64().unwrap() {
                    5 => Step::Up,
                    6 => Step::Down,
                    9 => Step::Home,
                    10 => Step::End,
                    11 => Step::PageUp,
                    12 => Step::PageDown,
                    other => panic!("{other}"),
                };
                navigate(&mut cursor, &mut top, step, 16, count);
            }
            fixtures(exe, world, week, top, cursor)
        }
        other => panic!("{other}"),
    }
}

#[test]
fn the_pages_are_the_originals_cell_for_cell() {
    let Some((exe, all)) = weeks() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let read = |name: &str| -> serde_json::Value {
        let path = format!("{}/../../records/T200/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    };
    // the second record: the fixtures with every third club ticked to be watched
    let (plain, ticks) = (read("league-r0001.json"), read("ticks-r0001.json"));
    let cases = plain["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| (case, false))
        .chain(
            ticks["cases"]
                .as_array()
                .unwrap()
                .iter()
                .map(|case| (case, true)),
        );
    let mut differ = Vec::new();
    for (number, (case, ticked)) in cases.enumerate() {
        let mut world = all[case["after"].as_u64().unwrap() as usize].clone();
        if ticked {
            world = with_ticks(&world);
        }
        let page = shown(&exe, &world, case);
        if let (Some(dir), Some(page)) = (std::env::var_os("ONENIL_T200_PAGES"), page.as_ref()) {
            let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{number}.bin")),
                cells,
            )
            .unwrap();
        }
        if page.map(|p| digest(&p)).as_deref() != case["digest"].as_str() {
            differ.push(format!(
                "{number}: {} {} after week {} {}",
                case["screen"], case["page"], case["after"], case["keys"]
            ));
        }
    }
    assert!(differ.is_empty(), "{}: {differ:#?}", differ.len());
}
