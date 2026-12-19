//! [designed: T168] The native week, for `tools/compare_week.py`.
//!
//!     week <save> <league> [--weeks N] [--image-out DIR]
//!
//! Runs `advance` on the save N times (default 1) with a draw trace and prints, per week, `W <n>`,
//! one `D <index> <bound> <value> <site>` per draw, then `S <routine>` where the week stopped
//! (`Unported`) or `OK`. The image after each week goes to `DIR/week-<n>.1-0`.
use onenil_campaign::guest::GuestWorld;
use onenil_campaign::world::League;
use onenil_season::{advance, guest_rng, Inputs};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let save = std::fs::read(&args[0]).expect("the save");
    let league = League::load(&args[1]).expect("the league file");
    let mut weeks = 1;
    let mut out = None;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--weeks" => weeks = args[i + 1].parse().unwrap(),
            "--image-out" => out = Some(args[i + 1].clone()),
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    let exe = onenil_campaign::exe::Exe::find_beside(&args[0])
        .expect("the player's 1-0.EXE beside the save");
    let exe = onenil_campaign::exe::Exe::load(exe).expect("an unpacked 1-0.EXE");
    let mut world = GuestWorld::load(save, league)
        .expect("a world")
        .with_exe(std::sync::Arc::new(exe));
    let mut rng = guest_rng();
    rng.attach_trace();
    for n in 1..=weeks {
        println!("W {n}");
        let result = advance(&mut world, &mut rng, &Inputs::default());
        for d in rng.take_trace().unwrap_or_default() {
            println!("D {} {} {} {}", d.index, d.n, d.value, d.site);
        }
        rng.attach_trace();
        if let Some(dir) = &out {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(format!("{dir}/week-{n}.1-0"), world.to_save_bytes()).unwrap();
        }
        match result {
            Ok(_) => println!("OK"),
            Err(stop) => {
                println!("S {}", stop.0);
                break;
            }
        }
    }
}
