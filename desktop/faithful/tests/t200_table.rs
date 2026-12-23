//! T200: the league table (`01EF:4743`, archaeology F642). The shipped game against the original's captured pages:
//! before the first week `runs/T49/session-r0002/step-0023.json` and `step-0024.json` (browsed, the Premier League and
//! Division One), after matchdays 1 and 2 `runs/T54/session-r0001/step-0043.json` and `step-0062.json` (the Premier
//! League, rows 1 to 24: the captured screens are the one look after the results, with another bottom row), by digest.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_desktop::original_screen::{character, league_table, Page};
use onenil_season::{guest_rng, machine::Machine, Inputs};
use sha2::{Digest, Sha256};

fn digest(page: &Page, rows: usize) -> String {
    let text = (1..=rows)
        .map(|row| {
            (1..=80)
                .map(|column| match page.at(row, column).0 {
                    0 => ' ',
                    code => character(code),
                })
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

#[test]
fn the_tables_are_the_originals() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let exe = std::sync::Arc::new(Exe::load(&path).unwrap());
    let world = World::new(save.clone(), league.clone()).unwrap();
    for (page, expected) in [
        (
            2,
            "27ad63242263e03a3b34a5a30b86687465bafb23f56ee0eef45c41386348e2f6",
        ),
        (
            3,
            "6406f188a4735a7f36fd74b08ef46bb1b83a6bcba0285490c2b9d5be6ec00277",
        ),
    ] {
        let screen = league_table(&exe, &world, page).unwrap();
        assert_eq!(digest(&screen, 25), expected, "page {page}");
    }
    let mut machine = Machine::load(exe.clone(), league.clone(), save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    let mut after = Vec::new();
    while after.len() < 2 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        onenil_season::week::menu::return_to_menu(&mut machine.world);
        let world = World::new(machine.world.to_save_bytes(), league.clone()).unwrap();
        if exe.ds(0xA26A + usize::from(world.week()), 1) == Some(&[0]) {
            after.push(world);
        }
    }
    for (world, expected) in after.iter().zip([
        "34a13fa37513086208cf63983b6a4b927471393fc3100b90987a4b74aee17893",
        "8bf42c676746dad103eef8cbca734f96488087a9fa55267e8e4bb0155f7f7a4e",
    ]) {
        let screen = league_table(&exe, world, 2).unwrap();
        assert_eq!(digest(&screen, 24), expected);
    }
    // [confirmed: F642] the attributes: the title in the league's colour, a manager's club in 15, another in its own
    // league's, the numbers as the name; no capture holds them
    let managed = world.managed_club();
    let level = usize::from(world.division(managed));
    let screen = league_table(&exe, &world, level as u8 + 1).unwrap();
    let colour = |level: usize| exe.ds(0xA23C + level, 1).unwrap()[0];
    assert_eq!(screen.at(2, 7).1, colour(level));
    let place = world.table_order()[16 * level..16 * level + 16]
        .iter()
        .position(|&club| club == managed)
        .expect("the manager's club is in its own league's table");
    for row in 4..=19 {
        let expected = if row == 4 + place { 15 } else { colour(level) };
        assert_eq!(screen.at(row, 7).1, expected, "row {row}");
        assert_eq!(screen.at(row, 26).1, expected, "row {row}");
    }
}
