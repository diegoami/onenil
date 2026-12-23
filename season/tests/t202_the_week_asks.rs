//! [designed: T202] "The week asks": the shipped game's first offer for a human's player (week 6, player 2590, O11). Asked
//! and answered as the owner's decision says, a week is the headless one in draws and image; accepted, it sells him once.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::ask::{self, Question};
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, GameRng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// One week asked of an answerer that says `key` to every question; the questions, the draws and the image.
fn week(machine: &Machine, rng: &GameRng, key: u8) -> (Vec<Question>, usize, Vec<u8>) {
    let (mut machine, mut rng) = (machine.clone(), rng.clone());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    rng.attach_trace();
    ask::with(
        move |question, _| {
            log.lock().unwrap().push(*question);
            key
        },
        || machine.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    menu::return_to_menu(&mut machine.world);
    let draws = rng.take_trace().unwrap().len();
    let asked = asked.lock().unwrap().clone();
    (asked, draws, machine.world.to_save_bytes())
}

#[test]
fn an_offer_is_asked_and_its_yes_sells_the_player_once() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut machine = Machine::load(exe, league, save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for _ in 1..=5 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    // headless, with nobody asked
    let (mut plain, mut plain_rng) = (machine.clone(), rng.clone());
    plain_rng.attach_trace();
    plain.advance(&mut plain_rng, &Inputs::default()).unwrap();
    menu::return_to_menu(&mut plain.world);
    let draws = plain_rng.take_trace().unwrap().len();

    let (asked, said_no_draws, said_no) = week(&machine, &rng, ask::NO);
    let offer = asked
        .iter()
        .find(|q| matches!(q, Question::Offer { player: 2590, .. }))
        .copied()
        .unwrap_or_else(|| panic!("week 6 offers for 2590: {asked:?}"));
    assert_eq!(said_no_draws, draws);
    assert!(
        said_no == plain.world.to_save_bytes(),
        "the answered week differs"
    );

    let (asked, _, sold) = week(&machine, &rng, b'y');
    let offers = asked
        .iter()
        .filter(|q| matches!(q, Question::Offer { player: 2590, .. }))
        .count();
    assert_eq!(offers, 1);
    assert!(sold != said_no);
    let Question::Offer { buyer, amount, .. } = offer else {
        unreachable!()
    };
    // he is at the buyer's, and the offer stands once in the manager's players-sold row (moved by the statement or still
    // pending)
    let after = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        sold,
    )
    .unwrap();
    assert_eq!(after.world.u8(Region::Players8, 8 * 2590), buyer);
    let row =
        |world: &onenil_campaign::guest::GuestWorld, at: usize| world.i32(Region::Managers, at);
    let kept = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        said_no,
    )
    .unwrap();
    let money = |world| row(world, 0x2A) + row(world, 0x2E);
    assert_eq!(money(&after.world) - money(&kept.world), amount);
}
