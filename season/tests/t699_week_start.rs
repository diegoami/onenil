//! [confirmed: the listing `0AB9:EAC1`-`EAC4`, `EAB6` called at `01EF:4D61` every week; archaeology T699] The week's
//! matchday starts by clearing `DS:D144` and `D146`, the human managers' player of the match: nothing of the week before
//! reaches the market step, which reads them.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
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
fn a_week_starts_without_the_last_weeks_players_of_the_match() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 0);
    // two of the human club's players, as a watched match the week before leaves them
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let players = [0, 1].map(|k| m.world.u16(Region::Clubs62, at + 2 * k));
    m.set_u16(0xD144, players[0]);
    m.set_u16(0xD146, players[1]);
    let mut rng = guest_rng();
    m.advance(&mut rng, &Inputs::default()).unwrap();
    assert_eq!((m.u16(0xD144), m.u16(0xD146)), (0, 0));
}

/// [confirmed: archaeology T699 at `91a2b88b`] The original's week 31 from the image of `career-r0003`'s week 30, with
/// the words a watched week leaves set as they were: 592 draws, one image. The start is the player's own file
/// (`oracle/T699/`, rule 14), and the test is skipped without it.
#[test]
fn week_31_of_the_old_career_is_the_originals_with_the_words_set() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let Ok(start) = std::fs::read(root.join("oracle/T699/career-r0003-week-30.1-0")) else {
        eprintln!("skipped: no week-30 image (oracle/T699)");
        return;
    };
    let digest = |b: &[u8]| format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(b));
    assert_eq!(&digest(&start)[..8], "8d11953d", "the start");
    let dir = root.join("One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, start).unwrap();
    m.set_u16(0xD142, 0x07EB);
    m.set_u16(0xD144, 0x0A1E);
    let mut rng = guest_rng();
    rng.attach_trace();
    m.advance(&mut rng, &Inputs::default()).unwrap();
    menu::return_to_menu(&mut m.world);
    assert_eq!(rng.take_trace().unwrap().len(), 592);
    assert_eq!(
        digest(&m.world.to_save_bytes()),
        "b2793ec731ee850886c24befa8b0a21c0ad13dcc6aff9937f204e5b4e628795a"
    );
}
