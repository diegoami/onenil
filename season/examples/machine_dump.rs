//! [designed: T240] The native machine's data segment, for `tools/machine_check.py`:
//!
//!     machine_dump <save> <league> <out.bin> [far-dir]
//!
//! Loads the player's save, league file and the `1-0.EXE` beside the save into a `Machine` and writes its
//! 64 K data segment to `out.bin` (original bytes: the caller keeps it under `.cache`, never git). With `far-dir`, also
//! each far block as `far-XXXX.bin`, XXXX the `[DS:XXXX]` cell that points at it in the original.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{LeagueRegion, Region};
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use std::sync::Arc;

/// [confirmed: archaeology F03 R06-R15, R26-R51] the far blocks the save holds, by the cell that points at each.
const SAVE_FAR: [(u16, Region); 18] = [
    (0xD7BA, Region::Players8),
    (0xD7BE, Region::Players15),
    (0xD7C2, Region::Clubs62),
    (0xD7C6, Region::Clubs12),
    (0xD7CA, Region::Clubs174),
    (0xD7CE, Region::Clubs58),
    (0xD7D2, Region::State),
    (0xDCB6, Region::Dcb6),
    (0xDCBC, Region::Dcbc),
    (0xDCC0, Region::Clubs46),
    (0xDCC4, Region::Managers),
    (0xDCC8, Region::Dcc8),
    (0xDCD4, Region::Dcd4),
    (0xDCCC, Region::Names11),
    (0xDCD0, Region::Dcd0),
    (0xD7AA, Region::Initials),
    (0xDCDC, Region::Dcdc),
    (0xDCE2, Region::Dce2),
];

/// The far blocks only the league file holds.
const LEAGUE_FAR: [(u16, LeagueRegion); 4] = [
    (0xD7B2, LeagueRegion::ClubNames),
    (0xD7B6, LeagueRegion::ClubBlockA),
    (0xD7AE, LeagueRegion::PlayerBlockB),
    (0xD7A6, LeagueRegion::NameOffsets),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let save = std::fs::read(&args[0]).expect("the save");
    let league = League::load(&args[1]).expect("the league file");
    let exe = Exe::find_beside(&args[0]).expect("the player's 1-0.EXE beside the save");
    let exe = Exe::load(exe).expect("an unpacked 1-0.EXE");
    let machine = Machine::load(Arc::new(exe), league, save).expect("a machine");
    std::fs::write(&args[2], machine.ds_image()).expect("the output file");
    let Some(dir) = args.get(3) else { return };
    let write = |cell: u16, bytes: &[u8]| {
        std::fs::write(format!("{dir}/far-{cell:04X}.bin"), bytes).expect("a far block");
    };
    for (cell, region) in SAVE_FAR {
        write(cell, machine.world.region(region));
    }
    for (cell, block) in LEAGUE_FAR {
        write(cell, machine.world.league_region(block));
    }
}
