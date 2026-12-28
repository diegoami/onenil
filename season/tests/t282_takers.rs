//! [designed: T282] Scratch: auto player select off.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::watch::{keys, screen, timed_wait, At, Key};
use onenil_season::{guest_rng, new_game, Inputs};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[test]
fn scratch() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache/One-Nil96");
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let world = new_game::blank_world(league.clone()).unwrap();
    let mut world = world.with_exe(exe.clone());
    let mut rng = guest_rng();
    let answers = new_game::Answers::with_clocks((12, 1), (10, 1), vec![2]);
    new_game::build(&mut world, &mut rng, &answers).unwrap();
    menu::return_to_menu(&mut world);
    let mut machine = Machine::load(exe, league, world.to_save_bytes()).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 1);
    machine.world.set_u8(Region::State, 0xF6, 0);
    let n = Arc::new(Mutex::new(0));
    let c = n.clone();
    let week = keys(
        move |p| {
            if p.poll.at == At::Play { return None; }
            let mut n = c.lock().unwrap();
            *n += 1;
            if *n < 30 {
                eprintln!("{} {:?} timed {}", p.n, p.poll.at, timed_wait());
                if let Some(s) = screen() {
                    for row in s.chunks(160) {
                        eprintln!("|{}", row.chunks(2).map(|c| if c[0] < 32 || c[0] > 126 { '.' } else { c[0] as char }).collect::<String>());
                    }
                }
            }
            if *n > 200 { panic!("many waits") }
            Some(Key::Return)
        },
        || machine.advance(&mut rng, &Inputs::default()),
    );
    eprintln!("waits {} {:?}", n.lock().unwrap(), week.err().map(|e| e.0));
}
