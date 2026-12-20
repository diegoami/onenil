//! [designed: T240] The native machine's data segment, for `tools/machine_check.py`:
//!
//!     machine_dump <save> <league> <out.bin>
//!
//! Loads the player's save, league file and the `1-0.EXE` beside the save into a `Machine` and writes its
//! 64 K data segment to `out.bin` (original bytes: the caller keeps it under `.cache`, never git).
use onenil_campaign::exe::Exe;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let save = std::fs::read(&args[0]).expect("the save");
    let league = League::load(&args[1]).expect("the league file");
    let exe = Exe::find_beside(&args[0]).expect("the player's 1-0.EXE beside the save");
    let exe = Exe::load(exe).expect("an unpacked 1-0.EXE");
    let machine = Machine::load(Arc::new(exe), league, save).expect("a machine");
    std::fs::write(&args[2], machine.ds_image()).expect("the output file");
}
