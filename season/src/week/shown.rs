//! [confirmed: archaeology F347 (`1998:00BA`, `232A:026C`), F02 item 6 (`0AB9:19CA`), F276 item 2 (`88DA`); the listing `seg_0AB9_21.asm` E1F2-E2D4] `0AB9:E1F2(week,
//! club)`: the shown match, its prologue as far as findings read it, in the listing's order:
//! 1. `E1F6` `1998:00BA`: the old interrupt-0x1C vector is saved in `DS:D1D0..D3` (and the timer programmed: no data-segment effect);
//! 2. `E217-E249`: `DS:D6E6` := the club, `D6E4` := the calendar entry's opponent, `0D2A` := 1 when the entry's status nibble is 1, `0D29` := 1 when its venue nibble is 1;
//! 3. `E24C` `19CA`: `RandSeed`'s low word `DS:A51C` := `b0 + 58 b1` of the record at `[DS:D7D2]` (the week and season bytes), then `DS:CF72 ..= D070` := 255 draws
//!    `random(16) - 1`; `D072` := `D6E6`;
//! 4. `E24F-E254`: `D0C4` := 0, `D0C6` := 0xFFFF; `E25A` `88DA` (the kit colours, T213);
//! 5. `E266` `232A:026C`: `DS:D148 ..` 0x28 words of 0x0037; `E274` `24BC:0222`: `DS:D198 ..` 0x28 zero bytes;
//! 6. `E28E-E2B9`: for the opponent and then the club (`DS:D6E4 + 2 i`): a computer club (`1B55:0E7A` false) gets `9CAC` (T172) and `9EF3` (no finding reads it:
//!    `Unported("0AB9:9EF3")`), then `A23C`.
//!
//! [designed: T174] `D1D0..D3` hold the platform's interrupt vector, which this rebuild does not model: they are written with the value the week oracle's harness answers (`F000:CBE0`). A shown match that reaches a
//! callee no finding reads stops there with `Unported(addr)`: `9EF3` (and the rest of `9CAC`'s caller `0AB9:9EF3`, T380) for a computer club; after
//! the loop `86E9`, `1B55:284E` and the match proper `E008` are not ported yet.
use crate::week::computer_team;
use crate::week::kit_colours::kit_colours_ds;
use crate::week::matchday::Fixture;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E1F2";
/// The first routine no finding reads that a computer club's preparation calls.
pub const UNREAD_PREPARATION: &str = "0AB9:9EF3";

const SAVED_VECTOR: usize = 0xD1D0;
/// [designed] The interrupt-0x1C vector the DOS get-vector call answers in the week oracle's harness (`F000:CBE0`, a BIOS default): the platform's, not the game's.
/// `DS:D1D0..D3` are not among `tools/diff/machine_regions.json`'s differing regions (zero in the start state), and the oracle's value after `00BA` is this one.
const PLATFORM_VECTOR: [u8; 4] = [0xE0, 0xCB, 0x00, 0xF0];
const D6E4: usize = 0xD6E4;
const D6E6: usize = 0xD6E6;
const D2A: usize = 0x0D2A;
const D29: usize = 0x0D29;
const SEED_WORD: usize = 0xA51C;
const FILL_255: usize = 0xCF72;
const D072: usize = 0xD072;
const D0C4: usize = 0xD0C4;
const D0C6: usize = 0xD0C6;
const WORDS_D148: usize = 0xD148;
const BYTES_D198: usize = 0xD198;

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    ds[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at], ds[at + 1]])
}

/// `0AB9:19CA()` (F02 item 6): seed the match from the game record, then fill the 255 bytes.
fn seed_match(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) {
    let (b0, b1) = (
        u16::from(world.u8(Region::State, 0)),
        u16::from(world.u8(Region::State, 1)),
    );
    let seed = b0.wrapping_add(b1.wrapping_mul(0x3A));
    set_word(ds, SEED_WORD, seed);
    world.set_u16(Region::Seed, 0, seed);
    for i in 1..=255usize {
        let v = rng.draw(world.image_mut(), 16, "0AB9:1A01");
        ds[FILL_255 + i - 1] = (v - 1) as u8;
    }
    let club = word(ds, D6E6);
    set_word(ds, D072, club);
}

/// The prologue of `0AB9:E1F2(week, club)` on the machine's data segment, up to the first callee no finding reads.
pub fn play(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    fixture: &Fixture,
) -> Result<(), Unported> {
    let (club, week) = (fixture.club, fixture.week);
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    let (opponent, third) = (
        world.u8(Region::Clubs174, at + 1),
        world.u8(Region::Clubs174, at + 2),
    );
    ds[SAVED_VECTOR..SAVED_VECTOR + 4].copy_from_slice(&PLATFORM_VECTOR);
    set_word(ds, D6E6, u16::from(club));
    set_word(ds, D6E4, u16::from(opponent));
    ds[D2A] = u8::from(third >> 4 == 1);
    ds[D29] = u8::from(third & 0xF == 1);
    // the seed is the world's (the guest generator draws through the image); keep the segment's copy equal
    seed_match(world, ds, rng);
    set_word(ds, D0C4, 0);
    set_word(ds, D0C6, 0xFFFF);
    kit_colours_ds(ds);
    for k in 0..0x28 {
        set_word(ds, WORDS_D148 + 2 * k, 0x37);
    }
    ds[BYTES_D198..BYTES_D198 + 0x28].fill(0);
    for i in 0..2usize {
        let c = word(ds, D6E4 + 2 * i) as u8;
        let human = c == world.u8(Region::HumanClubs, 0) || c == world.u8(Region::HumanClubs, 1);
        if !human {
            // a club byte or a squad word beyond the files is no state the original plays: refuse before reading it
            let words = |w: &GuestWorld| {
                (0..20).all(|k| {
                    usize::from(w.u16(Region::Clubs62, 62 * (usize::from(c) - 1) + 2 * k)) <= 3920
                })
            };
            if !(1..=176).contains(&c) || !words(world) {
                return Err(Unported("0AB9:9CAC"));
            }
            computer_team::select_club(world, c).map_err(Unported::from)?;
            return Err(Unported(UNREAD_PREPARATION));
        }
    }
    Err(Unported("0AB9:86E9"))
}

/// The pipeline's step by itself: the shown match is played through the machine's hooks.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): none yet (the prologue's pieces are read by findings that carry their own oracles).
pub fn diff(_input: &str) -> Option<String> {
    None
}
