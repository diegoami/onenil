//! [designed: T212] A native new game with declared answers, then its first weeks, for `tools/newgame_check.py`:
//!
//!     new_game <league> <1-0.EXE> <out-dir> <club name> <nationality name | -> [--weeks N] [--name TYPED]
//!
//! Prints `D <bound> <seed> <value> <site>` per draw of the build, then per week `W <n>`, the draws and `OK`/`S <stop>`; writes
//! `week-<n>.1-0` (original bytes: the caller keeps them under `.cache`, never git). The clocks are archaeology's (F318, F399):
//! the program's start seed of the title state, and `Randomize` at 10:00. Weeks are played with Watch match 0.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, new_game, Inputs};
use std::sync::Arc;

/// The 128 country names of the nationality list, 16 bytes each at `DS:9A2C + 16 code` (F237).
const COUNTRIES: usize = 0x9A2C;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let league = League::load(&args[0]).expect("the league file");
    let exe = Arc::new(Exe::load(&args[1]).expect("an unpacked 1-0.EXE"));
    let out = &args[2];
    let option = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        Some(args.get(at + 1).expect("an option's value").clone())
    };
    let weeks: usize = option("--weeks").map_or(0, |w| w.parse().expect("a number of weeks"));
    let club = (1..=176u8)
        .find(|&c| {
            let at = 118 + 16 * (usize::from(c) - 1);
            let n = usize::from(league.bytes()[at]);
            &league.bytes()[at + 1..at + 1 + n] == args[3].as_bytes()
        })
        .expect("a club of the league file");
    let nationality = match args[4].as_str() {
        "-" => 0,
        name => (1..=128u8)
            .find(|&c| {
                let at = COUNTRIES + 16 * usize::from(c);
                let n = usize::from(exe.ds(at, 1).expect("the country names")[0]);
                exe.ds(at + 1, n).expect("a country name") == name.as_bytes()
            })
            .expect("a country of the list"),
    };
    let world = new_game::blank_world(league.clone()).expect("a whole league file");
    let mut world = world.with_exe(exe.clone());
    let mut rng = guest_rng();
    rng.attach_trace();
    let mut answers = new_game::Answers::with_clocks((12, 29), (10, 0), vec![club]);
    answers.nationalities = vec![nationality];
    answers.names = vec![option("--name")];
    let built = new_game::build(&mut world, &mut rng, &answers);
    for d in rng.take_trace().unwrap_or_default() {
        println!("D {} {} {} {}", d.n, d.seed_before, d.value, d.site);
    }
    // [confirmed: F224] the original's image is taken at the menu, which has drawn its next-match panel
    if built.is_ok() {
        menu::return_to_menu(&mut world);
    }
    std::fs::create_dir_all(out).expect("the output folder");
    let image = world.to_save_bytes();
    std::fs::write(format!("{out}/week-0.1-0"), &image).expect("the week-0 image");
    if let Err(stop) = built {
        println!("S {}", stop.0);
        return;
    }
    println!("OK");
    let mut machine = Machine::load(exe, league, image).expect("a machine");
    machine.world.set_u8(Region::State, 0xF2, 0);
    let inputs = Inputs::default();
    // the generator goes on from the seed the build left
    rng.attach_trace();
    for n in 1..=weeks {
        println!("W {n}");
        let result = machine.advance(&mut rng, &inputs);
        for d in rng.take_trace().unwrap_or_default() {
            println!("D {} {} {} {}", d.n, d.seed_before, d.value, d.site);
        }
        rng.attach_trace();
        if result.is_ok() {
            menu::return_to_menu(&mut machine.world);
        }
        std::fs::write(format!("{out}/week-{n}.1-0"), machine.world.to_save_bytes())
            .expect("a week image");
        match result {
            Ok(_) => println!("OK"),
            Err(stop) => {
                println!("S {}", stop.0);
                break;
            }
        }
    }
}
