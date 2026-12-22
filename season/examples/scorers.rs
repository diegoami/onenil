//! [designed: T207] The scorers of the human's matches, from a save: `scorers <save> <league> [--weeks N] [--watch 0|1]`, the
//! player's `1-0.EXE` beside the save. After each week it prints the draws made, the save image's sha256, and each entry
//! of the shown match's goal list (`DS:D128` and `DS:D0E3`, F325): the side, the scorer's club and whether a human manages
//! it, the scorer's id, position `p8[6]` and first position `p8[7]`.
//! Decoded values only.
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use sha2::{Digest, Sha256};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .map(|i| args[i + 1].clone())
    };
    let save = std::fs::read(&args[0]).expect("the save");
    let league = League::load(&args[1]).expect("the league file");
    let exe = onenil_campaign::exe::Exe::find_beside(&args[0]).expect("1-0.EXE beside the save");
    let exe = onenil_campaign::exe::Exe::load(exe).expect("an unpacked 1-0.EXE");
    let mut m = Machine::load(std::sync::Arc::new(exe), league, save).expect("a machine");
    let watch = flag("--watch").map(|v| v.parse::<u8>().expect("0 or 1"));
    if let Some(v) = watch {
        m.world.set_u8(Region::State, 0xF2, v);
    }
    let inputs = Inputs {
        watch_match: watch == Some(1),
        ..Inputs::default()
    };
    let mut rng = guest_rng();
    rng.attach_trace();
    for week in 1..=flag("--weeks").map_or(1, |n| n.parse().expect("a number")) {
        let result = m.advance(&mut rng, &inputs);
        let draws = rng.take_trace().map_or(0, |t| t.len());
        rng.attach_trace();
        if result.is_ok() {
            menu::return_to_menu(&mut m.world);
        }
        let image: String = Sha256::digest(m.world.to_save_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        println!("week {week} draws {draws} image {image}");
        for listed in 0..2usize {
            for n in 1..=usize::from(m.u8(0xD128 + listed)) {
                let id = usize::from(m.u16(0xD0E3 + 0x21 * listed + 3 * n));
                // the scorer's own record: the match's club cells are overwritten by the week's later fixtures
                let club = m.world.u8(Region::Players8, 8 * id);
                let human = (0..2).any(|k| m.world.u8(Region::HumanClubs, k) == club);
                println!(
                    "goal week {week} side {listed} club {club} human {} player {id} p8_6 {} p8_7 {}",
                    u8::from(human),
                    m.world.u8(Region::Players8, 8 * id + 6),
                    m.world.u8(Region::Players8, 8 * id + 7)
                );
            }
        }
        if let Err(stop) = result {
            println!("stop {}", stop.0);
            break;
        }
    }
}
