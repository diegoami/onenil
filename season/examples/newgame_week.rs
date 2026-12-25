//! [designed: T252] One week with Watch match on, for comparing with the original's:
//!
//!     cargo run --release --example newgame_week -- <originals dir> <m>          week 1 of new game m
//!     cargo run --release --example newgame_week -- <originals dir> save <file>  the next week of a saved game
//!
//! Game `m` has the clocks (12, m) and (10, m) and the club 1 + m % 176. An unchecked `1AE2` word is let pass (the
//! survey), so what follows one is not the original's. Prints the draws, the saved image's digest and the score byte.
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_engine::watched_compiled::survey;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, new_game, Inputs};
use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(&args[0]).join("One-Nil96");
    let league = League::load(root.join("ENGL-95.DAT")).expect("the league file");
    let exe = Arc::new(onenil_campaign::exe::Exe::load(root.join("1-0.EXE")).expect("1-0.EXE"));
    let mut rng = guest_rng();
    let image = if args[1] == "save" {
        std::fs::read(&args[2]).expect("the save")
    } else {
        let m: u16 = args[1].parse().expect("m");
        let clock = m as u8;
        let club = 1 + (m % 176) as u8;
        let world = new_game::blank_world(league.clone()).expect("a whole league file");
        let mut world = world.with_exe(exe.clone());
        let answers = new_game::Answers::with_clocks((12, clock), (10, clock), vec![club]);
        new_game::build(&mut world, &mut rng, &answers).expect("a new game");
        menu::return_to_menu(&mut world);
        world.to_save_bytes()
    };
    let mut machine = Machine::load(exe, league, image).expect("a machine");
    machine.world.set_u8(Region::State, 0xF2, 1);
    rng.attach_trace();
    survey::open();
    let result = machine
        .advance(&mut rng, &Inputs::default())
        .map(|_| ())
        .map_err(|stop| stop.0);
    survey::close();
    let draws = rng.take_trace().expect("a trace").len();
    menu::return_to_menu(&mut machine.world);
    let club = usize::from(machine.world.u8(Region::HumanClubs, 0));
    let score = machine.world.u8(Region::Clubs58, 58 * (club - 1));
    let digest = <sha2::Sha256 as sha2::Digest>::digest(machine.world.to_save_bytes());
    println!("{result:?} draws {draws} image {digest:x} score byte {score:02x}");
}
