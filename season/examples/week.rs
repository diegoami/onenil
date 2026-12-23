//! [designed: T168] The native week, for `tools/compare_week.py`.
//!
//!     week <save> <league> [--weeks N] [--image-out DIR] [--watch 0|1] [--pick WEEK:CLUB:PLACE:PLACE]
//!
//! Runs `advance` on the save N times (default 1) with a draw trace and prints, per week, `W <n>`,
//! one `D <index> <bound> <value> <site>` per draw, then `S <routine>` where the week stopped
//! (`Unported`) or `OK`. The image after each week goes to `DIR/week-<n>.1-0`.
//! `--pick` (owner O15, repeatable) declares one exchange at the squad screen before the `WEEK`-th week of the run: O8's repair
//! runs first, then the two places of the club are swapped.
//! `--watch` is the declared Watch match setting, the byte `+0xF2` of the game record (`[DS:D7D2]`, F05) set before the first
//! week, as the oracle sets it through the original's menu; without it the save's own byte stands.
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::{menu, team_repair};
use onenil_season::{guest_rng, Inputs};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let save = std::fs::read(&args[0]).expect("the save");
    let league = League::load(&args[1]).expect("the league file");
    let mut weeks: u32 = 1;
    let mut out = None;
    let mut watch: Option<u8> = None;
    let mut picks: Vec<(u32, u8, usize, usize)> = Vec::new();
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--weeks" => weeks = args[i + 1].parse().unwrap(),
            "--image-out" => out = Some(args[i + 1].clone()),
            "--pick" => {
                let v: Vec<u32> = args[i + 1].split(':').map(|x| x.parse().unwrap()).collect();
                picks.push((v[0], v[1] as u8, v[2] as usize, v[3] as usize));
            }
            "--watch" => {
                watch = Some(match args[i + 1].as_str() {
                    "0" => 0,
                    "1" => 1,
                    other => panic!("--watch takes 0 or 1, not {other}"),
                })
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    let exe = onenil_campaign::exe::Exe::find_beside(&args[0])
        .expect("the player's 1-0.EXE beside the save");
    let exe = onenil_campaign::exe::Exe::load(exe).expect("an unpacked 1-0.EXE");
    // [designed: T173] the machine carries the data segment's own cells from week to week; its hooks are lane M's
    let mut machine = Machine::load(std::sync::Arc::new(exe), league, save).expect("a machine");
    // [confirmed: F05] Watch match is the game record's byte +0xF2
    if let Some(v) = watch {
        machine.world.set_u8(Region::State, 0xF2, v);
    }
    let inputs = Inputs {
        watch_match: watch == Some(1),
        ..Inputs::default()
    };
    let mut rng = guest_rng();
    rng.attach_trace();
    for n in 1..=weeks {
        println!("W {n}");
        for &(_, club, a, b) in picks.iter().filter(|p| p.0 == n) {
            team_repair::repair_club(&mut machine.world, club).unwrap();
            team_repair::declared_exchange(&mut machine.world, club, a, b).unwrap();
        }
        let result = machine.advance(&mut rng, &inputs);
        for d in rng.take_trace().unwrap_or_default() {
            println!("D {} {} {} {}", d.index, d.n, d.value, d.site);
        }
        rng.attach_trace();
        // [confirmed: F224 item 8] the original's image is taken at the menu, which has drawn its panel
        if result.is_ok() {
            menu::return_to_menu(&mut machine.world);
        }
        if let Some(dir) = &out {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(format!("{dir}/week-{n}.1-0"), machine.world.to_save_bytes()).unwrap();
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
