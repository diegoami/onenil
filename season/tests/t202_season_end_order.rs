//! [confirmed: the listing `01EF:4E75`-`4EAD`] In week 58 the seasonal file is asked for and saved before the board's look
//! at the managers (`29CE`), so it holds the game as it stood then.
//!
//! The first start is declared, not a game's own: the shipped save with its week set to 57 and the manager's expectation
//! set so that the board dismisses the manager; no run of the original covers it. The second is a game's own week 58, and
//! the original has run it both ways.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use std::path::PathBuf;
use std::sync::Arc;

fn originals() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("ONENIL_ORIGINALS")?);
    root.join("One-Nil96/1-0.EXE").exists().then_some(root)
}

#[test]
fn the_seasonal_file_holds_the_game_before_the_board() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(onenil_campaign::exe::Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league.clone(), save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 0);
    m.world.set_u8(Region::State, 0, 57);
    // the board acts: it is switched on, has watched long enough, and holds an expectation the club has missed
    m.world.set_u8(Region::State, 0xF3, 1);
    m.world.set_u8(Region::State, 0x1B, 0x7F);
    m.world.set_u8(Region::State, 0x1C, 0x14);
    m.world.set_u8(Region::State, 0x1D, 0);
    let club = m.world.u8(Region::HumanClubs, 0);
    // the club's placing: the board spares the first three
    m.world
        .set_u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x36, 20);
    let mut rng = guest_rng();
    let inputs = Inputs {
        answers: vec![b'y'],
        ..Inputs::default()
    };
    let report = m.advance(&mut rng, &inputs).unwrap();
    assert_eq!(m.world.u8(Region::HumanClubs, 0), 0, "dismissed");
    let seasonal = GuestWorld::load(report.seasonal.expect("asked for"), league).unwrap();
    assert_eq!(
        seasonal.u8(Region::HumanClubs, 0),
        club,
        "the file is from before the board"
    );
}

/// [confirmed: archaeology `runs/T619/season/call-02-r0001.json`] A game's own week 58 in which the board dismisses the
/// manager. With N the week is the original's (10,733 draws, image `8a08d8fb`). With Y the seasonal file holds the game
/// from before the dismissal. [confirmed: archaeology's run, T692 / F687] A second run of the original answered Y: the question at draw 126, the same week, and a
/// seasonal file of 194,426 bytes equal to the engine's, whose digest was committed before it was read. The start is the
/// player's own file (`oracle/T619/`, rule 14), and the test is skipped without it.
#[test]
fn a_games_own_week_58_saves_the_file_before_the_dismissal() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let Ok(start) = std::fs::read(root.join("oracle/T619/career-call-057.1-0")) else {
        eprintln!("skipped: no week-57 image (oracle/T619)");
        return;
    };
    let digest = |b: &[u8]| format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(b));
    assert_eq!(&digest(&start)[..8], "fede5bad", "the start");
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(onenil_campaign::exe::Exe::load(dir.join("1-0.EXE")).unwrap());
    for answers in [Vec::new(), vec![b'y']] {
        let mut m = Machine::load(exe.clone(), league.clone(), start.clone()).unwrap();
        m.world.set_u8(Region::State, 0xF2, 0);
        let club = m.world.u8(Region::HumanClubs, 0);
        let mut rng = guest_rng();
        rng.attach_trace();
        let inputs = Inputs {
            answers: answers.clone(),
            ..Inputs::default()
        };
        let report = m.advance(&mut rng, &inputs).unwrap();
        menu::return_to_menu(&mut m.world);
        assert_eq!(rng.take_trace().unwrap().len(), 10_733);
        assert_eq!(&digest(&m.world.to_save_bytes())[..8], "8a08d8fb");
        assert_eq!(m.world.u8(Region::HumanClubs, 0), 0, "dismissed");
        assert_eq!(report.seasonal.is_some(), !answers.is_empty());
        if let Some(file) = report.seasonal {
            assert_eq!(file.len(), 194_426);
            assert_eq!(
                digest(&file),
                "7a72fc1575a3ff42d5b0533cc3ee1c514304687d363d182cac44f8f2d4307c58"
            );
            let file = GuestWorld::load(file, league.clone()).unwrap();
            assert_eq!(file.u8(Region::HumanClubs, 0), club, "before the board");
        }
    }
}
