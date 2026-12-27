//! [confirmed: archaeology F344 (`0AB9:6B2F`, T349), F284 item 4 (`0AB9:1D3A`), with `1B55:4759` and `24BC:042B` read in `seg_1B55` and `seg_24BC`]
//! The per-side substitution pass `6B2F` and the move to an available actor `1D3A`, the first two steps of the match driver `7C3F` (F364).
//! `6B2F`, for each side `s`: `n(s)` = `1B55:4759(s)` = `DS:D6E0[s]` + `DS:D6DD` - `DS:D6DE[s]` (a word).
//! A human side: `a` = `4F89` of the player of the record after the side's first; only when `DS:D6E2` is set, and unless `a` = 0 with `DS:D0AE + DS:D0B4` = 0 or `n` = 0: `DS:D0BA` := 1 when `n`, then `232A:022E` (the speaker off), `6A7A(a, s)` (the notice; with no key waiting `DS:DE8A` := 1), `D5D6(1)` when `a` is not 0 (O10), and `DS:D0BA` := 0.
//! A computer side with `n` non-zero: for the places 11 down to 2, a player without status bit 5 (`p15[0xB]`), with signed `p15[8]` above 0, while `1 < DS:D0AE < 0x23` and the signed word `DS:D146 + 40 s + 2 place` is below `0x5A - DS:D0AE`, gets `A94B` (`substitute`).
//! `1D3A`: while the player of the actor's record (`DS:D09F`) cannot play, `D09F` takes the next place 2 ..= 11 of its side, in a circle.
use crate::week::eligibility::cannot_play;
use crate::week::generated::{self, Entry};
use crate::week::substitute::substitute;
use crate::week::team_screen::team_screen;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:6B2F";

const SCENE: usize = 0xCCEF;
const D056: usize = 0x0D56;
const ACTOR: usize = 0xD09F;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

/// The player (`+0xE`) of the scene record `index`.
fn player(ds: &[u8], index: usize) -> u16 {
    word(ds, SCENE + 25 * index + 0xE)
}

fn is_human(world: &GuestWorld, club: u8) -> bool {
    club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1)
}

/// `1B55:4759(s)`.
fn left(ds: &[u8], side: usize) -> u16 {
    (u16::from(ds[0xD6E0 + side]) + u16::from(ds[0xD6DD]))
        .wrapping_sub(u16::from(ds[0xD6DE + side]))
}

/// The team screen `D5D6(1)` as the pass calls it (the differential puts a marker here).
type Screen = fn(&mut GuestWorld, &mut [u8]) -> Result<(), Unported>;

/// `0AB9:6B2F`, as played without a key source.
pub fn pass(world: &mut GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    pass_with(world, ds, None, team_screen)
}

/// The same pass with the live match's notice and team screen available.
pub(crate) fn pass_live(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
) -> Result<(), Unported> {
    pass_with(world, ds, Some(rng), team_screen)
}

/// `0AB9:6A7A(a, s)` (F340 item 4) with no key waiting, as in a headless match: the notice is shown and restored
/// (no data) and `DS:DE8A` := 1.
fn notice(ds: &mut [u8]) {
    ds[0xDE8A] = 1;
}

fn pass_with(
    world: &mut GuestWorld,
    ds: &mut [u8],
    mut rng: Option<&mut GameRng>,
    screen: Screen,
) -> Result<(), Unported> {
    for side in 0..2usize {
        let base = usize::from(ds[D056 + side]);
        if is_human(world, ds[0xD6E4 + 2 * side]) {
            let out = cannot_play(world, player(ds, base + 1));
            if ds[0xD6E2] == 0 {
                continue;
            }
            let n = left(ds, side);
            if !out && (word(ds, 0xD0AE).wrapping_add(word(ds, 0xD0B4)) == 0 || n == 0) {
                continue;
            }
            if n != 0 {
                ds[0xD0BA] = 1;
            }
            // `232A:022E` switches the speaker off
            let mut interactive = rng
                .as_deref_mut()
                .filter(|_| crate::watch_boards::keep_injury_board(world, ds, out));
            if let Some(rng) = interactive.as_deref_mut() {
                generated::run(
                    world,
                    ds,
                    rng,
                    Entry::InjuryNotice {
                        forced: out,
                        side: side as u8,
                    },
                )?;
            } else {
                notice(ds);
            }
            // `D5D6(1)` unless `DE8A` = 1 and `a` = 0 (F344 item 1); the team screen answers as before the match (O10)
            if ds[0xDE8A] != 1 || out {
                match interactive {
                    Some(rng) => generated::run(world, ds, rng, Entry::InjuryScreen)?,
                    None => screen(world, ds)?,
                }
            }
            ds[0xD0BA] = 0;
            continue;
        }
        if left(ds, side) == 0 {
            continue;
        }
        let clock = word(ds, 0xD0AE);
        for place in (2..=11usize).rev() {
            let id = player(ds, base + place);
            let at = 15 * usize::from(id);
            if world.u8(Region::Players15, at + 0xB) & 0x20 != 0
                || world.u8(Region::Players15, at + 8) as i8 <= 0
                || clock <= 1
                || clock >= 0x23
            {
                continue;
            }
            let score = word(ds, 0xD146 + 40 * side + 2 * place) as i16;
            if i32::from(score) < 0x5A - i32::from(clock) {
                let record = usize::from(ds[SCENE + 25 * (base + place) + 7]);
                substitute(world, ds, false, side, record)?;
                if ds[0xD6E0 + side] == 0 {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// `0AB9:1D3A`. The listing loops for ever when no player of the side can play.
pub fn available_actor(world: &GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    if ds[ACTOR] == 0 {
        return Ok(());
    }
    for _ in 0..0x200 {
        let actor = u16::from(ds[ACTOR]);
        if !cannot_play(world, player(ds, usize::from(actor))) {
            return Ok(());
        }
        // `1CD6`: side 1 when the actor is below 12; `24BC:042B` moves one place on in `lo ..= hi`
        let base = u16::from(ds[D056 + usize::from(actor < 12)]);
        let (lo, hi) = (base + 2, base + 0xB);
        let next = actor + 1;
        ds[ACTOR] = if next as i16 > hi as i16 {
            (next.wrapping_sub(hi).wrapping_add(lo) - 1) as u8
        } else {
            next as u8
        };
    }
    Err(Unported("0AB9:1D3A (no player)"))
}

/// A cell no routine of the pass reads, where the differential counts the team screen's calls.
const MARKER: usize = 0xE900;

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_subs.py`, which names the payload).
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    if op != "subs" && op != "actor" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    const CELLS: [(usize, usize); 11] = [
        (0xD6E4, 4),
        (0x0D56, 2),
        (0xD6E0, 2),
        (0xD6DE, 2),
        (0xD6DD, 1),
        (0xD6E2, 1),
        (0xD0AE, 2),
        (0xD0B4, 2),
        (0xD09F, 1),
        (0xD146, 80),
        (0xCCEF, 25 * 23),
    ];
    let cells: usize = CELLS.iter().map(|&(_, len)| len).sum();
    if n.len() != 2 + cells + 31 * 23 {
        return None;
    }
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::for_differential()?);
    let mut m = Machine::load(exe, League::new(data).ok()?, save).ok()?;
    for k in 0..2 {
        m.world.set_u8(Region::HumanClubs, k, n[k] as u8);
    }
    let players = &n[2 + cells..];
    for id in 1..=31usize {
        let rec = &players[23 * (id - 1)..23 * id];
        for k in 0..8 {
            m.world.set_u8(Region::Players8, 8 * id + k, rec[k] as u8);
        }
        for k in 0..15 {
            m.world
                .set_u8(Region::Players15, 15 * id + k, rec[8 + k] as u8);
        }
    }
    let mut ds = m.ds_image();
    ds[0xD0BA] = 0;
    let mut at = 2;
    for (lo, len) in CELLS {
        for k in 0..len {
            ds[lo + k] = n[at + k] as u8;
        }
        at += len;
    }
    // the team screen is its own rule (`T174_team_screen`): the differential counts its calls
    ds[0xDE8A] = 0;
    ds[MARKER] = 0;
    let r = if op == "subs" {
        pass_with(&mut m.world, &mut ds, None, |_, d| {
            d[MARKER] = d[MARKER].wrapping_add(1);
            Ok(())
        })
    } else {
        available_actor(&m.world, &mut ds)
    };
    Some(match r {
        Err(Unported(addr)) => format!("unported {addr} {}", ds[0xD0BA]),
        Ok(()) => format!("{} {} {} {}", ds[0xD0BA], ds[ACTOR], ds[0xDE8A], ds[MARKER]),
    })
}
