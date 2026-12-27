//! [designed: T174] The season machine handed to a generated routine of the engine
//! (`onenil_engine::watched_compiled::native`), for the parts of the match this crate has not ported: the
//! data segment, the far blocks, the seed and the draws are shared.
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion as L, Region as R};
use onenil_engine::watched_compiled::native::{self, Block, Cells, Routine};

/// The save's far blocks and their pointer cells.
const SAVED: [(u16, R); 18] = [
    (0xD7BA, R::Players8),
    (0xD7BE, R::Players15),
    (0xD7C2, R::Clubs62),
    (0xD7C6, R::Clubs12),
    (0xD7CA, R::Clubs174),
    (0xD7CE, R::Clubs58),
    (0xD7D2, R::State),
    (0xDCB6, R::Dcb6),
    (0xDCBC, R::Dcbc),
    (0xDCC0, R::Clubs46),
    (0xDCC4, R::Managers),
    (0xDCC8, R::Dcc8),
    (0xDCD4, R::Dcd4),
    (0xDCCC, R::Names11),
    (0xDCD0, R::Dcd0),
    (0xD7AA, R::Initials),
    (0xDCDC, R::Dcdc),
    (0xDCE2, R::Dce2),
];
/// The league file's far blocks (read only).
const LEAGUE: [(u16, L); 5] = [
    // [confirmed: the block table of the league file, R12] the surname pool, read by a player's panel
    (0xD7A2, L::NamePool),
    (0xD7B2, L::ClubNames),
    (0xD7B6, L::ClubBlockA),
    (0xD7AE, L::PlayerBlockB),
    (0xD7A6, L::NameOffsets),
];
/// The save's blocks that live in the data segment (the world is their authority), and the seed word.
const DIRECT: [(usize, R); 10] = [
    (0xDCD8, R::HeaderByte),
    (0xDCDA, R::HeaderYear),
    (0xD7D6, R::TableOrder),
    (0xDCA6, R::Dca6),
    (0xDCAE, R::Dcae),
    (0xDCBA, R::HumanClubs),
    (0xD936, R::D936),
    (0xD9E6, R::D9e6),
    (0xDCE0, R::Dce0),
    (0xA51C, R::Seed),
];
/// `docs/season/T240.md`: the cells the original's start writes and nothing here does (the pointer cells the
/// entry writes itself are within these ranges).
const UNKNOWN: [(usize, usize); 30] = [
    (0x0020, 0x0021),
    (0x00E0, 0x00E1),
    (0x0EC4, 0x0EC5),
    (0x0F20, 0x0F21),
    (0xA4E8, 0xA51C),
    (0xA51E, 0xA52B),
    (0xD08D, 0xD09E),
    (0xD0D0, 0xD0D2),
    (0xD1D4, 0xD1DB),
    (0xD676, 0xD698),
    (0xD6EC, 0xD6F0),
    (0xD731, 0xD74B),
    (0xD7A4, 0xD7D6),
    (0xDCB6, 0xDCBA),
    (0xDCBC, 0xDCD8),
    (0xDCDC, 0xDCE0),
    (0xDCE2, 0xDCE6),
    (0xDD5B, 0xDD65),
    (0xDE06, 0xDE45),
    (0xDE82, 0xDE8B),
    (0xDEFA, 0xDF15),
    (0xDFDC, 0xDFE0),
    (0xE021, 0xE025),
    (0xE080, 0xE084),
    (0xE0C5, 0xE0C9),
    (0xE0DA, 0xE0E4),
    (0xF57A, 0xF5A5),
    (0xF872, 0xF946),
    (0xFA26, 0xFA46),
    (0xFB26, 0xFB74),
];

pub use onenil_engine::watched_compiled::native::Routine as Entry;

/// `0AB9:DBC6` (F361): the extra event of a match step, run from the generated code.
pub fn extra_event(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
) -> Result<(), Unported> {
    run(world, ds, rng, Routine::ExtraEvent)
}

/// Where the week stops when a routine cannot run.
fn stopped(routine: Routine) -> Unported {
    match routine {
        Routine::ExtraEvent => Unported("0AB9:DBC6"),
        Routine::Half | Routine::SecondHalf => Unported("0AB9:7C3F"),
        Routine::ExtraFirst => Unported("0AB9:7E73"),
        Routine::ExtraSecond => Unported("0AB9:7EBE"),
        Routine::ShootOut => Unported("0AB9:8434"),
        Routine::Slot => Unported("0AB9:7CD4"),
        Routine::Pause => Unported("0AB9:7D53"),
        Routine::Best => Unported("0AB9:B42E"),
        Routine::TeamScreen
        | Routine::PreMatch
        | Routine::ResultScreen
        | Routine::InjuryScreen
        | Routine::ExtraTeam { .. } => Unported("0AB9:D5D6"),
        Routine::InjuryNotice { .. } => Unported("0AB9:6A7A"),
    }
}

/// One generated routine over the machine.
pub fn run(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    routine: Routine,
) -> Result<(), Unported> {
    run_at(world, ds, rng, routine, LOAD_BASE)
}

/// [designed: F544] Where archaeology's harness has the program loaded (`24BC` at 11,487, `0AB9` at 4,828,
/// `DS:D7C4` 24,776): the machine of the season takes the same.
pub(crate) const LOAD_BASE: u16 = 0x0823;

fn run_at(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    routine: Routine,
    load_base: u16,
) -> Result<(), Unported> {
    for (at, r) in DIRECT {
        let b = world.region(r);
        ds[at..at + b.len()].copy_from_slice(b);
    }
    let mut blocks: Vec<Block> = SAVED
        .iter()
        .map(|&(slot, r)| Block {
            slot,
            bytes: world.region(r).to_vec(),
        })
        .collect();
    blocks.extend(LEAGUE.iter().map(|&(slot, r)| Block {
        slot,
        bytes: world.league_region(r).to_vec(),
    }));
    let code = world
        .exe()
        .map(|e| {
            let image = e.image();
            &image[..image.len().min(16 * onenil_campaign::exe::DS_PARAGRAPH)]
        })
        .unwrap_or(&[])
        .to_vec();
    let cells = Cells {
        code: &code,
        unknown: &UNKNOWN,
        load_base,
        // [confirmed: F423] the byte `DS:D0C0` names is byte 0x17 of the block `DCC0`
        mode: (0xDCC0, 0x17),
    };
    // the watcher is told of a half, whichever it is
    crate::watch::part(match routine {
        Routine::SecondHalf => Routine::Half,
        other => other,
    });
    let observer = crate::watch::engine_observer(routine);
    let keys = crate::watch::engine_keys();
    let draws =
        native::run_observed(routine, ds, &mut blocks, &cells, observer, keys).map_err(|e| {
            // the stop names only the routine: say what refused
            eprintln!("{}: {e}", stopped(routine).0);
            if e.starts_with(native::REFUSED_UNATTENDED) {
                return Unported(native::REFUSED_UNATTENDED);
            }
            stopped(routine)
        })?;
    for (b, &(_, r)) in blocks.iter().zip(&SAVED) {
        world.region_mut(r).copy_from_slice(&b.bytes);
    }
    for (at, r) in DIRECT {
        let n = world.region(r).len();
        world.region_mut(r).copy_from_slice(&ds[at..at + n]);
    }
    rng.absorb(
        draws
            .into_iter()
            .map(|d| (d.site, d.n, d.value, d.seed_before, d.seed_after)),
    );
    Ok(())
}

/// The further cells the `dbc6` differential's payload carries, in its order.
pub(crate) const EXTRA: [(usize, usize); 6] = [
    (0xD072, 2),
    (0xCF71, 256),
    (0xA530, 56),
    (0xD1C0, 4),
    (0x0380, 2),
    (0xD0A0, 2),
];

/// The `dbc6` differential (`tools/diff/T174_dbc6.py`): the further cells, the event, then the cells it compares.
pub(crate) fn diff(
    world: &mut GuestWorld,
    ds: &mut [u8],
    best: bool,
    extra: &[u32],
    ids: &[usize],
) -> Option<String> {
    let mut at = 0;
    for (lo, len) in EXTRA {
        for k in 0..len {
            ds[lo + k] = extra[at + k] as u8;
        }
        at += len;
    }
    let mut rng = crate::guest_rng();
    // `best`: `B42E` (`tools/diff/T207.py`), the best player of a match, and the cells it writes
    if best {
        if let Err(Unported(addr)) = run(world, ds, &mut rng, Routine::Best) {
            return Some(format!("unported {addr}"));
        }
        let out: Vec<u8> = ds[0xD142..0xD142 + 84].to_vec();
        return Some(out.iter().map(|b| format!("{b:02x}")).collect());
    }
    // the differential's oracle holds the listing at its own segments
    if let Err(Unported(addr)) = run_at(world, ds, &mut rng, Routine::ExtraEvent, 0) {
        return Some(format!("unported {addr}"));
    }
    let mut out = Vec::new();
    for (lo, len) in [(0xCC00usize, 0x600usize), (0x0380, 2), (0xA530, 56)] {
        out.extend_from_slice(&ds[lo..lo + len]);
    }
    out.extend_from_slice(&world.u16(R::Seed, 0).to_le_bytes());
    for &id in ids {
        out.extend((0..8).map(|k| world.u8(R::Players8, 8 * id + k)));
        out.extend((0..15).map(|k| world.u8(R::Players15, 15 * id + k)));
    }
    for club in [3usize, 9] {
        out.extend((0..62).map(|k| world.u8(R::Clubs62, 62 * (club - 1) + k)));
    }
    Some(out.iter().map(|b| format!("{b:02x}")).collect())
}
