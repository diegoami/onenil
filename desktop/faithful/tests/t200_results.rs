//! T200: the league results page (`01EF:3DD9`, archaeology F219, F216, F228, F563). The shipped game, played on, against the
//! original's captured pages of the Premier League (`runs/T54/session-r0001/step-0042.json` matchday 1, `step-0061.json`
//! matchday 2, rows 1 to 23, by digest). The captured run picked its teams differently from matchday 3 on, so for matchdays
//! 3 to 20 the digest is of the pages with the scores blanked: the ties and their order are the original's.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_desktop::original_screen::{character, league_results, Page};
use onenil_season::{guest_rng, machine::Machine, Inputs};
use sha2::{Digest, Sha256};

fn rows(page: &Page) -> String {
    (1..=23)
        .map(|row| {
            let line: String = (1..=80)
                .map(|column| match page.at(row, column).0 {
                    0 => ' ',
                    code => character(code),
                })
                .collect();
            line.trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A score `<home>v<away>` written as ` v `.
fn blanked(text: &str) -> String {
    let mut c: Vec<char> = text.chars().collect();
    for i in 1..c.len().saturating_sub(1) {
        if c[i] == 'v' && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit() {
            c[i - 1] = ' ';
            c[i + 1] = ' ';
        }
    }
    c.into_iter().collect()
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

#[test]
fn the_premier_league_pages_are_the_originals() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let exe = std::sync::Arc::new(Exe::load(&path).unwrap());
    let mut machine = Machine::load(exe.clone(), league.clone(), save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    let mut pages = Vec::new();
    for _ in 1..=40 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        onenil_season::week::menu::return_to_menu(&mut machine.world);
        let world = World::new(machine.world.to_save_bytes(), league.clone()).unwrap();
        // a league week (`DS:A26A`)
        if exe.ds(0xA26A + usize::from(world.week()), 1) == Some(&[0]) {
            pages.push(rows(
                &league_results(&exe, &world, world.week(), 2).unwrap(),
            ));
        }
    }
    assert_eq!(pages.len(), 20);
    assert_eq!(
        digest(&pages[0]),
        "11c3ff2d0eed75be05aa63dea5ea8e8242c4f7be783f7545db7777aac0ec6e78",
        "{}",
        pages[0]
    );
    assert_eq!(
        digest(&pages[1]),
        "2f01317d388baf9ef566afdf44018cba7eb8d04952346faffe8cdaa7dee5b036",
        "{}",
        pages[1]
    );
    let rest: Vec<String> = pages[2..].iter().map(|p| blanked(p)).collect();
    assert_eq!(
        digest(&rest.join("\n\n")),
        "6f5e1edaac80c247ba797ccff1b77b3e29d299fd758c0d2ecd86ed18a96fc766",
        "{}",
        rest[0]
    );
}
