//! [confirmed: archaeology F161 item 1, F156 item 4; the listing `seg_0AB9_21.asm` E5EF-E676] `0AB9:E5EF(frame, shown)`: the
//! preparation of a listed fixture. It reads the calendar entry of the listed club for the week (`DS:D7CA` + 174 per club + 3
//! per week) and leaves, in the data segment:
//! - `DS:D6DD`: the match gate, 0 for the kinds 1, 2 and 9 (friendlies, testimonial), else 1 (F161 item 1);
//! - `DS:D086` (a word) := 0, `DS:D6E6` (a word) := the club, `DS:D6E4` (a word) := the entry's opponent (byte +1),
//!   `DS:0D29` := 1 when the entry's venue nibble (byte +2, low) is 1, else 0;
//! - the caller's frame byte `[frame - 7]` := `shown`, returned here as `Prepared::shown` (the matchday walks use it to test
//!   whether the shown match runs).
//!
//! [designed: T173] The preparation is written on the machine (`season::machine::Machine`): the cells are the original's own
//! data-segment addresses, and none of them is in a region the machine lacks a writer for (`tools/diff/machine_regions.json`).
//! What the quick and watched setups read beyond these cells is T174's and T171's.
use crate::machine::Machine;
use crate::week::matchday::Fixture;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T173";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E5EF";

/// `DS:D6DD`, `D086`, `D6E6`, `D6E4`, `0D29`.
pub const GATE: usize = 0xD6DD;
pub const D086: usize = 0xD086;
pub const CLUB: usize = 0xD6E6;
pub const OPPONENT: usize = 0xD6E4;
pub const HOME: usize = 0x0D29;

/// What `E5EF` hands back: the gate and the caller's frame byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prepared {
    pub gate: u8,
    pub shown: u8,
}

/// The calendar entry `(kind, opponent, status/venue byte)` of `club` in `week`.
fn entry(world: &GuestWorld, club: u8, week: u8) -> [u8; 3] {
    let at = 174 * usize::from(club.wrapping_sub(1)) + 3 * usize::from(week.wrapping_sub(1));
    std::array::from_fn(|k| world.u8(Region::Clubs174, at + k))
}

/// The cells `E5EF` writes, computed from the world's calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cells {
    pub gate: u8,
    pub club: u8,
    pub opponent: u8,
    pub home: u8,
    pub shown: u8,
}

impl Cells {
    /// Write them on a data segment held as bytes (`GATE`, `D086`, `CLUB`, `OPPONENT`, `HOME`).
    pub fn write(&self, ds: &mut [u8]) {
        ds[GATE] = self.gate;
        ds[D086..D086 + 2].copy_from_slice(&0u16.to_le_bytes());
        ds[CLUB..CLUB + 2].copy_from_slice(&u16::from(self.club).to_le_bytes());
        ds[OPPONENT..OPPONENT + 2].copy_from_slice(&u16::from(self.opponent).to_le_bytes());
        ds[HOME] = self.home;
    }
}

/// `0AB9:E5EF(frame, shown)`'s effect for one listed fixture, from the world's calendar.
pub fn cells(world: &GuestWorld, fixture: &Fixture, shown: bool) -> Cells {
    let [kind, opponent, venue] = entry(world, fixture.club, fixture.week);
    Cells {
        gate: u8::from(!matches!(kind, 1 | 2 | 9)),
        club: fixture.club,
        opponent,
        home: u8::from(venue & 0xF == 1),
        shown: u8::from(shown),
    }
}

/// `0AB9:E5EF(frame, shown)` for one listed fixture, on the machine.
pub fn prepare(machine: &mut Machine, fixture: &Fixture, shown: bool) -> Prepared {
    let c = cells(&machine.world, fixture, shown);
    machine.set_u8(GATE, c.gate);
    machine.set_u16(D086, 0);
    machine.set_u16(CLUB, u16::from(c.club));
    machine.set_u16(OPPONENT, u16::from(c.opponent));
    machine.set_u8(HOME, c.home);
    Prepared {
        gate: c.gate,
        shown: c.shown,
    }
}

/// The pipeline's step: the matchday walk calls `prepare` per fixture; the step by itself is not callable on a bare world.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T173.py`): `prep shown index club week kind
/// opponent venue` -> `gate d086 club opponent home shown`.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "prep" {
        return None;
    }
    let v: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if v.len() != 7 {
        return None;
    }
    let (shown, index, club, week, kind, opponent, venue) = (
        v[0] != 0,
        v[1] as usize,
        v[2] as u8,
        v[3] as u8,
        v[4] as u8,
        v[5] as u8,
        v[6] as u8,
    );
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::for_differential()?);
    let mut machine = Machine::load(exe, League::new(data).ok()?, save).ok()?;
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    machine.world.set_u8(Region::Clubs174, at, kind);
    machine.world.set_u8(Region::Clubs174, at + 1, opponent);
    machine.world.set_u8(Region::Clubs174, at + 2, venue);
    let fixture = Fixture {
        index,
        club,
        opponent,
        week,
    };
    let p = prepare(&mut machine, &fixture, shown);
    Some(format!(
        "{} {} {} {} {} {}",
        p.gate,
        machine.u16(D086),
        machine.u16(CLUB),
        machine.u16(OPPONENT),
        machine.u8(HOME),
        p.shown
    ))
}
