//! [confirmed: the listing `01EF:4E75`-`4EAD`] In week 58 the seasonal file is asked for and saved before the board's look
//! at the managers (`29CE`), so it holds the game as it stood then.
//!
//! The start is declared, not a game's own: the shipped save with its week set to 57 and the manager's expectation set so
//! that the board dismisses him. No run of the original covers it.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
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
