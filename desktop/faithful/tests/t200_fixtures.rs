//! T200: the weekly fixtures page (`1B55:42D7`, archaeology F228) and its navigator (`232A:0FD7`, F558). After its first
//! week the shipped game lists week 2 as the original's captured screens do (`runs/T49/session-r0002/step-0036.json` from
//! the first entry, `step-0037.json` from the second), rows 1 to 23 by digest.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_desktop::original_screen::{character, fixtures, navigate, Page, Step};
use onenil_season::{guest_rng, machine::Machine, Inputs};
use sha2::{Digest, Sha256};

fn rows(page: &Page) -> String {
    (1..=23)
        .map(|row| {
            (1..=80)
                .map(|c| match page.at(row, c).0 {
                    0 => ' ',
                    code => character(code),
                })
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn week_two_is_the_captured_screens() {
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
    machine.advance(&mut rng, &Inputs::default()).unwrap();
    onenil_season::week::menu::return_to_menu(&mut machine.world);
    let world = World::new(machine.world.to_save_bytes(), league.clone()).unwrap();
    for (top, digest) in [
        (
            1,
            "6189f4856c5c00d90bcfe05220e2d4c148e8449ef7d9cd995850e3785e61662f",
        ),
        (
            2,
            "2474d71dcd1c608a0b6f66c7350f1ae73ab70039c3b3334d0915949570a62425",
        ),
    ] {
        let text = rows(&fixtures(&exe, &world, 2, top, 1).unwrap());
        assert_eq!(
            format!("{:x}", Sha256::digest(text.as_bytes())),
            digest,
            "from the entry {top}:\n{text}"
        );
    }
}

/// [confirmed: F558 item 1] a line, a page, the first and the last of a list of forty on a window of sixteen.
#[test]
fn the_navigator_moves_the_cursor_and_the_window() {
    let mut at = (1, 1);
    let mut go = |step, at: &mut (usize, usize)| {
        navigate(&mut at.0, &mut at.1, step, 16, 40);
        *at
    };
    assert_eq!(go(Step::Up, &mut at), (1, 1));
    assert_eq!(go(Step::Down, &mut at), (2, 1));
    assert_eq!(go(Step::PageDown, &mut at), (2, 17));
    assert_eq!(go(Step::PageDown, &mut at), (2, 25));
    assert_eq!(go(Step::PageDown, &mut at), (16, 25));
    assert_eq!(go(Step::Down, &mut at), (16, 25));
    assert_eq!(go(Step::PageUp, &mut at), (16, 9));
    assert_eq!(go(Step::Home, &mut at), (1, 1));
    assert_eq!(go(Step::End, &mut at), (16, 25));
    let mut short = (1, 1);
    navigate(&mut short.0, &mut short.1, Step::PageDown, 16, 3);
    assert_eq!(short, (3, 1));
    navigate(&mut short.0, &mut short.1, Step::Down, 16, 3);
    assert_eq!(short, (3, 1));
}
