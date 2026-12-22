//! [designed: T169] Stub for the watched match (Watch match on): step 2's shown match calls it when Watch is on. Owner: T207. Until that task lands this
//! returns `Unported("0AB9:E1F2")`; the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T207";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E1F2";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}

/// SPIKE: the generated 7C3F over the machine.
pub fn drive(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    call(world, ds, rng, 0x7C3F)
}

pub fn call(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng, routine: u16) -> Result<(), Unported> {
    use onenil_campaign::guest::{LeagueRegion as L, Region as R};
    use onenil_engine::watched_compiled::native::{run, Block};
    let saved: [(u16, R); 18] = [
        (0xD7BA, R::Players8), (0xD7BE, R::Players15), (0xD7C2, R::Clubs62), (0xD7C6, R::Clubs12),
        (0xD7CA, R::Clubs174), (0xD7CE, R::Clubs58), (0xD7D2, R::State), (0xDCB6, R::Dcb6),
        (0xDCBC, R::Dcbc), (0xDCC0, R::Clubs46), (0xDCC4, R::Managers), (0xDCC8, R::Dcc8),
        (0xDCD4, R::Dcd4), (0xDCCC, R::Names11), (0xDCD0, R::Dcd0), (0xD7AA, R::Initials),
        (0xDCDC, R::Dcdc), (0xDCE2, R::Dce2),
    ];
    let league: [(u16, L); 4] = [
        (0xD7B2, L::ClubNames), (0xD7B6, L::ClubBlockA), (0xD7AE, L::PlayerBlockB), (0xD7A6, L::NameOffsets),
    ];
    let direct: [(usize, R); 10] = [
        (0xDCD8, R::HeaderByte), (0xDCDA, R::HeaderYear), (0xD7D6, R::TableOrder), (0xDCA6, R::Dca6),
        (0xDCAE, R::Dcae), (0xDCBA, R::HumanClubs), (0xD936, R::D936), (0xD9E6, R::D9e6),
        (0xDCE0, R::Dce0), (0xA51C, R::Seed),
    ];
    for (at, r) in direct {
        let b = world.region(r);
        ds[at..at + b.len()].copy_from_slice(b);
    }
    let mut blocks: Vec<Block> = saved.iter().map(|&(slot, r)| Block { slot, bytes: world.region(r).to_vec() }).collect();
    blocks.extend(league.iter().map(|&(slot, r)| Block { slot, bytes: world.league_region(r).to_vec() }));
    // docs/season/T240.md: the cells the boot writes and no port does
    let unported = [
        (0x0020, 0x0021), (0x00E0, 0x00E1), (0x0EC4, 0x0EC5), (0x0F20, 0x0F21), (0xA4E8, 0xA51C), (0xA51E, 0xA52A),
        (0xD08D, 0xD09E), (0xD0D0, 0xD0D2), (0xD1D4, 0xD1DB), (0xD676, 0xD698), (0xD6EC, 0xD6F0), (0xD731, 0xD74B),
        (0xD7A4, 0xD7D6), (0xDCB6, 0xDCBA), (0xDCBC, 0xDCD8), (0xDCDC, 0xDCE0), (0xDCE2, 0xDCE6), (0xDD5B, 0xDD65), (0xDE06, 0xDE45), (0xDE82, 0xDE8B), (0xDEFA, 0xDF15),
        (0xDFDC, 0xDFE0), (0xE021, 0xE025), (0xE080, 0xE084), (0xE0C5, 0xE0C9), (0xE0DA, 0xE0E4), (0xF57A, 0xF5A5),
        (0xF872, 0xF946), (0xFA26, 0xFA46), (0xFB26, 0xFB74),
    ];
    let before = rng.draw_count();
    let start = std::time::Instant::now();
    let report = run(routine, ds, &mut blocks, (0xDCC0, 0x17), &unported);
    eprintln!("SPIKE {routine:04X}: {:?} draws {}+{} in {:?}, {} run(s)", report.result, before, report.draws.len(), start.elapsed(), report.runs);
    for u in &report.unknown {
        eprintln!("SPIKE unknown byte {:05X} writing={} at {:04X}:{:04X} scratch={}", u.0, u.1, u.2, u.3, u.4);
    }
    for (b, &(_, r)) in blocks.iter().zip(&saved) {
        world.region_mut(r).copy_from_slice(&b.bytes);
    }
    for (at, r) in direct {
        let n = world.region(r).len();
        world.region_mut(r).copy_from_slice(&ds[at..at + n]);
    }
    rng.absorb(report.draws.into_iter().map(|d| (d.site, d.n, d.value, d.seed_before, d.seed_after)));
    report.result.map_err(|_| Unported("0AB9:7C3F (spike)"))
}
