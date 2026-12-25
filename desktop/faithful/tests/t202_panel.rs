//! [designed:T202] The player's panel against the original's own routines (`tools/t202_panel_record.py`,
//! `records/T202/panel-r0001.json`): every cell of the columns 1 to 54, both views.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::World,
};
use onenil_desktop::{
    original_screen::{character, Page},
    player_panel::{self, View},
    player_screen, youth_screen,
};
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn shipped() -> Option<(Arc<Exe>, GuestWorld)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .ok()?
        .with_exe(exe.clone());
    Some((exe, guest))
}

fn region(name: &str) -> Region {
    match name {
        "players8" => Region::Players8,
        "players15" => Region::Players15,
        other => panic!("{other}"),
    }
}

/// The world with a case's declared changes.
fn patched(world: &GuestWorld, case: &serde_json::Value) -> GuestWorld {
    let mut world = world.clone();
    for patch in case["patch"].as_array().unwrap() {
        let at = patch[1].as_u64().unwrap() as usize;
        world.set_u8(
            region(patch[0].as_str().unwrap()),
            at,
            patch[2].as_u64().unwrap() as u8,
        );
    }
    world
}

fn hex(cells: &[u8]) -> String {
    Sha256::digest(cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The dump the recorder runs the original on; written only when asked for.
#[test]
fn dump() {
    let (Some(dir), Some((_, world))) = (std::env::var_os("ONENIL_T202_DUMP"), shipped()) else {
        return;
    };
    // [designed:T260] a later state is dumped from the save `ONENIL_T202_SAVE` names, under the same league
    let world = match std::env::var_os("ONENIL_T202_SAVE") {
        Some(save) => {
            let exe = Exe::find_cached().unwrap();
            let league = exe.parent().unwrap().join("ENGL-95.DAT");
            let later = World::load(save, league).unwrap();
            GuestWorld::load(later.save_bytes().to_vec(), later.league.clone()).unwrap()
        }
        None => world,
    };
    let dir = std::path::PathBuf::from(dir);
    for (name, bytes) in [
        ("state", world.region(Region::State)),
        ("tableorder", world.region(Region::TableOrder)),
        ("header", world.region(Region::HeaderByte)),
        ("year", world.region(Region::HeaderYear)),
        ("staff", world.region(Region::Dcc8)),
        ("staffnames", world.region(Region::Names11)),
        ("dcd0", world.region(Region::Dcd0)),
        ("dcd4", world.region(Region::Dcd4)),
        (
            "divisions",
            world.league_region(LeagueRegion::DivisionNames),
        ),
        ("clubs58", world.region(Region::Clubs58)),
        ("clubs174", world.region(Region::Clubs174)),
        ("clubs12", world.region(Region::Clubs12)),
        ("clubs46", world.region(Region::Clubs46)),
        ("dcdc", world.region(Region::Dcdc)),
        ("money", world.region(Region::Managers)),
        ("seed", world.region(Region::Seed)),
        ("blockA", world.league_region(LeagueRegion::ClubBlockA)),
        ("d936", world.region(Region::D936)),
        ("d9e6", world.region(Region::D9e6)),
        ("block528", world.league_region(LeagueRegion::ClubBlock528)),
        ("blockC", world.league_region(LeagueRegion::ClubBlockC)),
        ("players8", world.region(Region::Players8)),
        ("players15", world.region(Region::Players15)),
        ("clubs62", world.region(Region::Clubs62)),
        ("initials", world.region(Region::Initials)),
        ("humans", &world.region(Region::HumanClubs)[..2]),
        ("countries", world.league_region(LeagueRegion::PlayerBlockB)),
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
fn the_panel_is_the_originals_cell_for_cell() {
    let Some((exe, world)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/panel-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    let cases = record["cases"].as_array().unwrap();
    for case in cases {
        let player = case["player"].as_u64().unwrap() as usize;
        let world = patched(&world, case);
        for (view, key) in [(View::Details, "details"), (View::Skills, "skills")] {
            let mut page = Page::default();
            player_panel::draw(&mut page, &exe, &world, player, view).expect("a panel");
            let mut cells = Vec::new();
            for row in 1..=24 {
                for column in 1..=54 {
                    let (code, attribute) = page.at(row, column);
                    cells.extend([code, attribute]);
                }
            }
            let got = hex(&cells);
            if got != case[key].as_str().unwrap() {
                if wrong.is_empty() && std::env::var_os("ONENIL_T202_SHOW").is_some() {
                    for row in 1..=24 {
                        let line: String = (1..=54).map(|c| character(page.at(row, c).0)).collect();
                        println!("{line}");
                    }
                }
                wrong.push(format!("{player} {key} {}", case["patch"]));
            }
        }
    }
    for case in cases {
        let player = case["player"].as_u64().unwrap() as usize;
        // the screen of no player is never opened
        if player == 0 {
            continue;
        }
        let world = patched(&world, case);
        let item = case["item"].as_u64().unwrap() as usize;
        let mut page = Page::default();
        player_screen::draw(&mut page, &exe, &world, player, View::Details, item)
            .expect("a screen");
        let cells: Vec<u8> = page.0.iter().flat_map(|&(code, at)| [code, at]).collect();
        if hex(&cells) != case["screen"].as_str().unwrap() {
            if wrong.is_empty() && std::env::var_os("ONENIL_T202_SHOW").is_some() {
                for row in 1..=25 {
                    let line: String = (1..=80).map(|c| character(page.at(row, c).0)).collect();
                    println!("{line}|");
                }
            }
            wrong.push(format!("{player} screen {item} {}", case["patch"]));
        }
    }
    for case in record["boxes"].as_array().unwrap() {
        let item = case["item"].as_u64().unwrap() as usize;
        let mut page = Page::default();
        match case["box"].as_str().unwrap() {
            "positions" => youth_screen::positions(&mut page, &exe, item),
            _ => {
                let player = case["player"].as_u64().unwrap() as usize;
                youth_screen::length(&mut page, &exe, &world, player, View::Details, item)
            }
        }
        .expect("a box");
        let cells: Vec<u8> = page.0.iter().flat_map(|&(code, at)| [code, at]).collect();
        if hex(&cells) != case["screen"].as_str().unwrap() {
            wrong.push(format!("{} {item}", case["box"]));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ, first: {:?}",
        wrong.len(),
        2 * cases.len(),
        &wrong[..wrong.len().min(3)]
    );
}

/// [designed:T260] The same cases over the whole screen (`records/T260/panel-r0001.json`): the columns 55 to 80 too.
#[test]
fn the_panel_is_the_originals_over_the_whole_screen() {
    let Some((exe, world)) = shipped() else {
        eprintln!("skipped: no originals");
        return;
    };
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T260/panel-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut wrong = Vec::new();
    for case in record["cases"].as_array().unwrap() {
        let player = case["player"].as_u64().unwrap() as usize;
        let world = patched(&world, case);
        for (view, key) in [(View::Details, "details"), (View::Skills, "skills")] {
            let mut page = Page::default();
            player_panel::draw(&mut page, &exe, &world, player, view).expect("a panel");
            let cells: Vec<u8> = page.0.iter().flat_map(|&(code, at)| [code, at]).collect();
            if hex(&cells) != case[key].as_str().unwrap() {
                wrong.push(format!("{player} {key} {}", case["patch"]));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ, first: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(3)]
    );
}
