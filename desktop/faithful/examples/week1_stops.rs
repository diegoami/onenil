//! The new games that stop in week 1 with Watch match on (`0AB9:7C3F`). Game `m` of 0 .. 40: ENGL-95, the program's
//! start clock 12:m, `Randomize` at 10:m, the club `1 + m`; its first week is played with Watch match on and off.
//! Needs the player's own files. `cargo run --release --locked --example week1_stops`
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_season::{guest_rng, new_game, week::menu};

fn main() {
    let path = Exe::find_cached().expect("1-0.EXE");
    let league = std::fs::read(path.with_file_name("ENGL-95.DAT")).expect("ENGL-95.DAT");
    let league = League::new(league).expect("a league file");
    let exe = std::sync::Arc::new(Exe::load(&path).expect("1-0.EXE"));
    let (mut built, mut on, mut off) = (0, 0, 0);
    for m in 0..40u8 {
        let mut game = new_game::blank_world(league.clone())
            .expect("a new game's blocks")
            .with_exe(exe.clone());
        let answers = new_game::Answers::with_clocks((12, m), (10, m), vec![1 + m]);
        if let Err(stop) = new_game::build(&mut game, &mut guest_rng(), &answers) {
            println!("m={m}: the build stops at {}", stop.0);
            continue;
        }
        menu::return_to_menu(&mut game);
        built += 1;
        for watch in [1u8, 0] {
            let mut bytes = game.to_save_bytes();
            bytes[Region::State.offset() + 0xF2] = watch;
            let world = World::new(bytes, league.clone()).expect("the built game");
            let week = onenil_desktop::week::play_world_week(&world, Exe::load(&path).ok(), None);
            if let Err(stop) = week {
                println!("m={m} club={} watch={watch}: {stop}", 1 + m);
                *if watch == 1 { &mut on } else { &mut off } += 1;
            }
        }
    }
    println!("built {built}; week 1 stops with Watch on {on}, off {off}");
}
