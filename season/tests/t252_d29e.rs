//! [confirmed: the listing `0AB9:D29E` (`D3F0`-`D58A`), `1B55:4F89`; archaeology's reading, T704] The five lines
//! `D29E` refuses a line-up with before a match, the first that applies: players missing; an ineligible player
//! (fitness below 1, or 80h, 20h, 02h or 04h of `+0x0B`); more than one goalkeeper; no goalkeeper; more than three at
//! one position of 1 to 13, the lowest first. The lines are compared with each other: no game text is held here.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, At, Key};
use onenil_season::{guest_rng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("ONENIL_ORIGINALS")?);
    root.join("One-Nil96/1-0.EXE").exists().then_some(root)
}

/// The eleven's ids by place, for a change to the game before the week.
type Change = fn(&mut GuestWorld, usize, &[usize]);

/// The bottom row after `PLAY GAME` on the screen before week 1's match, with `change` made to the shipped game.
fn refused(dir: &Path, change: Change) -> Vec<u8> {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    let base = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let eleven: Vec<usize> = (0..11)
        .map(|k| usize::from(m.world.u16(Region::Clubs62, base + 2 * k)))
        .collect();
    change(&mut m.world, base, &eleven);
    let row = Arc::new(Mutex::new(None));
    let seen = row.clone();
    let mut waits = 0;
    let mut rng = guest_rng();
    // the screen is not left: the week ends at the wait after the line
    let stopped = keys(
        move |point| match point.poll.at {
            At::PreMatch => Some(Key::F9),
            At::Screen => {
                waits += 1;
                if waits == 2 {
                    let page = onenil_season::watch::screen().unwrap();
                    *seen.lock().unwrap() = Some(page[160 * 24..].to_vec());
                }
                (waits == 1).then_some(Key::Return)
            }
            _ => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    );
    assert!(stopped.is_err(), "the screen waits on");
    let row = row.lock().unwrap().take().expect("a line");
    row.iter().step_by(2).copied().collect()
}

fn position(world: &mut GuestWorld, player: usize, position: u8) {
    world.set_u8(Region::Players8, 8 * player + 6, position);
}

/// Places 2 to 11 at positions 1, 2, 2, 2, 3, 4, 5, 6, 9, 12: nothing is over-full until a test makes it so.
fn legal(world: &mut GuestWorld, eleven: &[usize]) {
    position(world, eleven[0], 0);
    for (&p, at) in eleven[1..].iter().zip([1, 2, 2, 2, 3, 4, 5, 6, 9, 12]) {
        position(world, p, at);
    }
}

fn missing(w: &mut GuestWorld, base: usize, e: &[usize]) {
    legal(w, e);
    w.set_u16(Region::Clubs62, base + 2, 0);
}
fn missing_and_unfit(w: &mut GuestWorld, base: usize, e: &[usize]) {
    missing(w, base, e);
    w.set_u8(Region::Players15, 15 * e[3] + 8, 0);
}
fn unfit(w: &mut GuestWorld, _: usize, e: &[usize]) {
    legal(w, e);
    w.set_u8(Region::Players15, 15 * e[3] + 8, 0);
}
fn unfit_and_two_keepers(w: &mut GuestWorld, base: usize, e: &[usize]) {
    unfit(w, base, e);
    position(w, e[1], 0);
}
fn flag(w: &mut GuestWorld, e: &[usize], bit: u8) {
    legal(w, e);
    let at = 15 * e[3] + 0xB;
    let was = w.u8(Region::Players15, at);
    w.set_u8(Region::Players15, at, was | bit);
}
fn keepers(w: &mut GuestWorld, _: usize, e: &[usize]) {
    legal(w, e);
    position(w, e[1], 0);
}
fn keepers_and_four(w: &mut GuestWorld, base: usize, e: &[usize]) {
    keepers(w, base, e);
    position(w, e[5], 2);
}
fn no_keeper(w: &mut GuestWorld, _: usize, e: &[usize]) {
    legal(w, e);
    position(w, e[0], 1);
}
fn no_keeper_and_four(w: &mut GuestWorld, base: usize, e: &[usize]) {
    no_keeper(w, base, e);
    position(w, e[5], 2);
}
fn four_at_two(w: &mut GuestWorld, _: usize, e: &[usize]) {
    legal(w, e);
    position(w, e[5], 2);
}
fn four_at_six(w: &mut GuestWorld, _: usize, e: &[usize]) {
    legal(w, e);
    for k in [5, 6, 7] {
        position(w, e[k], 6);
    }
}
fn four_at_two_and_six(w: &mut GuestWorld, _: usize, e: &[usize]) {
    four_at_two(w, 0, e);
    for k in [6, 7, 9] {
        position(w, e[k], 6);
    }
}

#[test]
fn each_line_of_d29e_and_their_order() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let line = |change: Change| refused(&dir, change);
    let five = [
        line(missing),
        line(unfit),
        line(keepers),
        line(no_keeper),
        line(four_at_two),
    ];
    for (i, a) in five.iter().enumerate() {
        for b in &five[i + 1..] {
            assert_ne!(a, b, "five different lines");
        }
    }
    // the first that applies
    assert_eq!(line(missing_and_unfit), five[0]);
    assert_eq!(line(unfit_and_two_keepers), five[1]);
    assert_eq!(line(keepers_and_four), five[2]);
    assert_eq!(line(no_keeper_and_four), five[3]);
    // the lowest over-full position names the line
    let six = line(four_at_six);
    assert_ne!(six, five[4]);
    assert_eq!(line(four_at_two_and_six), five[4]);
    // each barring bit
    let barred: [Change; 4] = [
        |w, _, e| flag(w, e, 0x80),
        |w, _, e| flag(w, e, 0x20),
        |w, _, e| flag(w, e, 0x02),
        |w, _, e| flag(w, e, 0x04),
    ];
    for change in barred {
        assert_eq!(line(change), five[1]);
    }
}
