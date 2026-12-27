//! [confirmed: archaeology F327 (`0AB9:E008`, T332), F195 (`1998:186C`), F334 (`7D86`, T339), F287 items 1-5 (`0D7E`, `0E45`, `0F42`, `0F94`; T292), F364 (`7C3F`, T369); the listings `seg_0AB9_02.asm`, `_13.asm`, `_21.asm`]
//! The match of a shown match, as far as its callees are ported.
//! `E008(week, club)`: for the clubs `DS:D6E4` then `DS:D6E6` their first eleven squad words go to `186C` (one more appearance when `DS:D6DD`); then `7D86()`: `DS:D09F` := `DS:0D56[D0AD] + 10`, `side` = `1CD6` (`D09F` < 12),
//! `0F94(side, 577F(side, 1), 0, 0x3B)` (the kick-off event), then the match driver `7C3F` (F364): `D0BA`, `D0A1` := 0, `6B2F`, `1D3A` (`substitutions`), when `DS:D074` is 0 `1C7E(1)` (not ported), `CF53` := 0, and the loop, which with `D074` set calls `DD02` and `7B7B` (`short_step`) until the half ends; `7D86` then copies `D0C4` to `D0C6`, and the half-time and second half follow (`fulltime`).
//! `0F94(side, w8, w6, code)`: the score word `DS:D146 + 40 side + 2 w8` += the signed byte `DS:097A + code`; then `0E45`: unless the record `n` = `DS:0380` already is this event (code, the team words of `w8`, `w6`, the side), the word `DS:D1C0 + 2 side` += 1, `n` := the circular next of
//! 1 ..= 0x6A4, the record `A52A + 6 n` := code, the two team words, side, and the byte after it := 0xFF; an appended event draws the last records (`09BD`, a display) and copies the far pointer `DS:D08A` to `D09A`.
use crate::week::fulltime;
use crate::week::generated::{self, Entry};
use crate::week::headless::needs_decider;
use crate::week::short_step;
use crate::week::squad_pass::Squads;
use crate::week::substitutions;
use crate::week::team_setup::first_index;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:E008";

const D6E4: usize = 0xD6E4;
const COUNT: usize = 0x0380;
const RECORDS: usize = 0xA52A;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

fn squad_word(world: &GuestWorld, ds: &[u8], side: usize, w: u16) -> u16 {
    let club = usize::from(ds[D6E4 + 2 * side]);
    if w == 0 || club == 0 || club > 176 {
        return 0;
    }
    world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (usize::from(w) - 1))
}

/// `0AB9:0F94(side, w8, w6, code)` (F287 items 3-5).
pub fn event(world: &GuestWorld, ds: &mut [u8], side: usize, w8: u16, w6: u16, code: u8) {
    let weight = i16::from(ds[0x097A + usize::from(code)] as i8) as u16;
    let at = 0xD146 + 40 * side + 2 * usize::from(w8);
    let v = word(ds, at).wrapping_add(weight);
    set_word(ds, at, v);
    let (a, b) = (
        squad_word(world, ds, side, w8),
        squad_word(world, ds, side, w6),
    );
    let n = usize::from(word(ds, COUNT));
    let rec = RECORDS + 6 * n;
    if n != 0
        && ds[rec] == code
        && word(ds, rec + 1) == a
        && word(ds, rec + 3) == b
        && ds[rec + 5] == side as u8
    {
        return;
    }
    let c = word(ds, 0xD1C0 + 2 * side).wrapping_add(1);
    set_word(ds, 0xD1C0 + 2 * side, c);
    let next = if n >= 0x6A4 { 1 } else { n + 1 };
    set_word(ds, COUNT, next as u16);
    let rec = RECORDS + 6 * next;
    ds[rec] = code;
    set_word(ds, rec + 1, a);
    set_word(ds, rec + 3, b);
    ds[rec + 5] = side as u8;
    ds[rec + 6] = 0xFF;
    ds.copy_within(0xD08A..0xD08E, 0xD09A);
}

/// `0AB9:E008` as far as ported.
pub fn end_and_play(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    club: u8,
    week: u8,
) -> Result<(), Unported> {
    let gate = ds[0xD6DD];
    let mut players = Vec::new();
    for side in 0..2usize {
        let club = usize::from(ds[D6E4 + 2 * side]);
        if club == 0 || club > 176 {
            return Err(Unported("0AB9:E008 (no club)"));
        }
        for k in 0..11usize {
            players.push(world.u16(Region::Clubs62, 62 * (club - 1) + 2 * k));
        }
    }
    let mut squads = Squads::new(world, rng)?;
    for id in players {
        squads.appearance(id, gate);
    }
    // `7D86`
    ds[0xD09F] =
        ds[(0x0D56isize + isize::from(ds[0xD0AD] as i8)) as usize & 0xFFFF].wrapping_add(10);
    let side = usize::from(ds[0xD09F] < 12);
    let first = first_index(world, ds, side, 1);
    if ds[0xD074] == 0 {
        crate::watch::kick_off();
        crate::watch::start(world, ds);
    }
    event(world, ds, side, first, 0, 0x3B);
    if ds[0xD074] == 0 {
        crate::watch::queued(ds);
    }
    drive(world, ds, rng)?;
    let score = word(ds, 0xD0C4);
    set_word(ds, 0xD0C6, score);
    fulltime::half_time(world, ds, rng)?;
    fulltime::second_half(world, ds, rng, club, week, needs_decider)
}

/// Whether the match runs from the generated code: it is watched, or it started so (`R` sets `D074` in a watched match,
/// and the driver goes on polling with it set).
pub fn whole(world: &GuestWorld, ds: &[u8]) -> bool {
    ds[0xD074] == 0 || world.u8(Region::State, 0xF2) != 0
}

/// `0AB9:7C3F` (F364): the match driver, to the half's end. The watched form (`DS:D074` clear, Watch match on) runs
/// from the engine's generated code (`generated`); the short form is the ports here.
pub fn drive(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    drive_as(world, ds, rng, Entry::Half)
}

/// [`drive`] for the second half, which the watched form runs from its own depth of the stack.
pub fn drive_second(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
) -> Result<(), Unported> {
    drive_as(world, ds, rng, Entry::SecondHalf)
}

fn drive_as(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    half: Entry,
) -> Result<(), Unported> {
    if whole(world, ds) {
        return generated::run(world, ds, rng, half);
    }
    ds[0xD0BA] = 0;
    ds[0xD0A1] = 0;
    substitutions::pass_live(world, ds, rng)?;
    substitutions::available_actor(world, ds)?;
    ds[0xCF53] = 0;
    loop {
        short_step::step(world, ds, rng)?;
        if short_step::clock(world, ds) {
            break;
        }
    }
    ds[0xD0B8] = 0;
    Ok(())
}

/// The cells an extra time's start writes, and the differential's screen count.
const EXTRA_CELLS: [(usize, usize); 7] = [
    (0xD0AC, 1),
    (0xD0AE, 6),
    (0xD0B9, 1),
    (0xD09F, 1),
    (0xD0BA, 1),
    (0xD0AD, 1),
    (0xE900, 1),
];

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_event.py`): `event side w8 w6 code n`, the bytes `D146 ..` (80), `D1C0 ..` (4), the records `A530 ..` (6 x 8), `D08A ..` (4), `097A ..` (64) and the two clubs' squads (20 words
/// each); the answer is the cells after `0F94`.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    // `extra1` / `extra2`: the extra time's starts (`tools/diff/T174_extra.py`): the event payload, then `D0AD`, `D1CB`
    let op = words.next()?;
    let extra = usize::from(op != "event") * 2;
    if !["event", "extra1", "extra2"].contains(&op) {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 5 + 80 + 4 + 48 + 4 + 64 + 40 + extra {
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
    let (side, w8, w6, code) = (n[0] as usize, n[1] as u16, n[2] as u16, n[3] as u8);
    let squads = &n[5 + 80 + 4 + 48 + 4 + 64..];
    for (c, club) in [3usize, 9].into_iter().enumerate() {
        for k in 0..20 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * k,
                squads[20 * c + k] as u16,
            );
        }
    }
    let mut ds = m.ds_image();
    set_word(&mut ds, D6E4, 3);
    set_word(&mut ds, D6E4 + 2, 9);
    set_word(&mut ds, COUNT, n[4] as u16);
    let mut at = 5;
    for (lo, len) in [
        (0xD146usize, 80),
        (0xD1C0, 4),
        (0xA530, 48),
        (0xD08A, 4),
        (0x097A, 64),
    ] {
        for k in 0..len {
            ds[lo + k] = n[at + k] as u8;
        }
        at += len;
    }
    if op == "event" {
        event(&m.world, &mut ds, side, w8, w6, code);
    } else {
        // the team screen and the driver are their own rules: the differential counts the screen
        ds[0xD0AD] = n[n.len() - 2] as u8;
        ds[0xD1CB] = n[n.len() - 1] as u8;
        ds[0xE900] = 0;
        let mut rng = crate::guest_rng();
        crate::week::fulltime::extra_start(
            &mut m.world,
            &mut ds,
            &mut rng,
            op == "extra1",
            |_, d| {
                d[0xE900] += 1;
                Ok(())
            },
            |_, _, _| Ok(()),
        )
        .ok()?;
    }
    let mut line = String::new();
    for (lo, len) in [
        (0xD146usize, 80),
        (0xD1C0, 4),
        (0x0380, 2),
        (0xA530, 56),
        (0xD09A, 4),
    ] {
        for b in &ds[lo..lo + len] {
            line.push_str(&format!("{b:02x}"));
        }
        line.push(' ');
    }
    if op != "event" {
        for (lo, len) in EXTRA_CELLS {
            for b in &ds[lo..lo + len] {
                line.push_str(&format!("{b:02x}"));
            }
        }
    }
    Some(line.trim_end().to_string())
}
