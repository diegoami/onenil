//! [confirmed: archaeology F347 (`1998:00BA`, `232A:026C`), F02 item 6 (`0AB9:19CA`), F276 item 2 (`88DA`); the listing `seg_0AB9_21.asm` E1F2-E2D4] `0AB9:E1F2(week,
//! club)`: the shown match, its prologue as far as findings read it, in the listing's order:
//! 1. `E1F6` `1998:00BA`: the old interrupt-0x1C vector is saved in `DS:D1D0..D3` (and the timer programmed: no data-segment effect);
//! 2. `E217-E249`: `DS:D6E6` := the club, `D6E4` := the calendar entry's opponent, `0D2A` := 1 when the entry's status nibble is 1, `0D29` := 1 when its venue nibble is 1;
//! 3. `E24C` `19CA`: `RandSeed`'s low word `DS:A51C` := `b0 + 58 b1` of the record at `[DS:D7D2]` (the week and season bytes), then `DS:CF72 ..= D070` := 255 draws
//!    `random(16) - 1`; `D072` := `D6E6`;
//! 4. `E24F-E254`: `D0C4` := 0, `D0C6` := 0xFFFF; `E25A` `88DA` (the kit colours, T213);
//! 5. `E266` `232A:026C`: `DS:D148 ..` 0x28 words of 0x0037; `E274` `24BC:0222`: `DS:D198 ..` 0x28 zero bytes;
//! 6. `E28E-E2B9`: for the opponent and then the club (`DS:D6E4 + 2 i`): a computer club (`1B55:0E7A` false) gets `9CAC` (T172; its prologue clears `DS:D076..D083`, F375), `9EF3`
//!    (F375: the club reset, with `53FB`) and `A23C(i)` (F338: the strategy flags);
//! 7. `E2C2-E2CC`: `D142`, `D0CC`, `D0CE` := 0; `E2D1` `0AB9:86E9` (F321 item 3), as far as its callees are read: `D0C0`/`D0C2` the pointer 0x17 on, `0380` := 0, the five fills
//!    (`A530` 0x27D8 bytes 0xFF, `D0D2`, `D0E6`, `D1C0`, `D1C4`), the coin `24BC:0D3F` (`DS:D0AD`, one `random(2)` at `0AB9:8750`), `D0A0`, `D0A1`, `D1C8`, `D1CA` := 0; then
//!    `1998:09E9` and `0987` (F261 item 3: the entities' initial words at `CF46`, `CF3C`, `CF56`), then the 22 calls of `0AB9:8663` (F365), the cells and the per-side loop (F321 item 3), `164F` (F386, `lineup_sort`: `10B9`, `03BB`, `1539`, `3155`, `21D7`) and the tail `start_tail`; then `284E` (T177's `income::post_match`, F205), `DA41` (F349: no data effect), the cells `0D91`, `CF5E ..`, `D1CC`, `D074`, `D075` (F380 item 4) and `Unported("0AB9:D5D6")`.
//!
//! [confirmed: archaeology F380 (T385)] `E1F2` has no managed-side and no home/away branch: side 1 is the listed club and side 0 its calendar opponent, whichever plays at home (the venue nibble only sets `DS:0D29`), and each side is told by `0E7A` alone; so a human club away is side 0 and is treated like a human at home. This port has no refusal for it.
//!
//! [designed: T174] `D1D0..D3` hold the platform's interrupt vector, which this rebuild does not model: they are written with the value the week oracle's harness answers (`F000:CBE0`). A shown match that reaches a
//! callee no finding reads stops there with `Unported(addr)`: here `0AB9:D5D6` (the editor, F22 only names it); `1B55:284E` and the match proper `E008` follow.
use crate::week::computer_team;
use crate::week::eligibility::cannot_play;
use crate::week::fulltime;
use crate::week::generated::{self, Entry};
use crate::week::income;
use crate::week::kit_colours::kit_colours_ds;
use crate::week::lineup_sort::lineup_sort;
use crate::week::match_play::end_and_play;
use crate::week::matchday::Fixture;
use crate::week::pause::pause_prompt;
use crate::week::scene_fill::entry_setup;
use crate::week::staff_ratings;
use crate::week::team_screen::team_screen;
use crate::{GameRng, Inputs, SubstitutionRules, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E1F2";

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
const COMPETITIVE_BENCH: usize = 0x0D59;
const COMPETITIVE_SUBSTITUTIONS: u8 = 5;
const COMPETITIVE_RESERVE_PLACES: u8 = 6;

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
    play_with_substitution_rules(world, ds, rng, fixture, SubstitutionRules::Original)
}

pub(crate) fn play_with_substitution_rules(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    fixture: &Fixture,
    rules: SubstitutionRules,
) -> Result<(), Unported> {
    // [designed: T292] The original table stores one fewer than the number of competitive
    // reserve places (F673). Give each team six places for its five changes, for this match only.
    let bench = (rules == SubstitutionRules::Expanded && ds[0xD6DD] == 1)
        .then(|| std::mem::replace(&mut ds[COMPETITIVE_BENCH], COMPETITIVE_RESERVE_PLACES - 1));
    let result = play_match(world, ds, rng, fixture, rules);
    if let Some(original) = bench {
        ds[COMPETITIVE_BENCH] = original;
    }
    result
}

fn play_match(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    fixture: &Fixture,
    rules: SubstitutionRules,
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
            ds[0xD076..0xD084].fill(0); // `9CAC`'s prologue (F375): the 14 bytes `D076 ..= D083`
            computer_team::select_club(world, c).map_err(Unported::from)?;
            computer_team::reset_club(world, c).map_err(Unported::from)?;
            strategy(world, ds, rng, i)?;
        }
    }
    set_word(ds, 0xD142, 0);
    set_word(ds, 0xD0CC, 0);
    set_word(ds, 0xD0CE, 0);
    match_start(world, ds, rng)?;
    if rules == SubstitutionRules::Expanded && ds[0xD6DD] != 0 {
        // [designed: T292] The keeper uses the same quota as the other players. Mark the
        // legacy bonus slot spent so both substitution paths decrement the common counter.
        ds[0xD6DE..0xD6E0].fill(1);
    }
    // `E2D4` `1B55:284E()` (F205, T177): the attendance (`DS:D6E8:D6EA`, a long) and the gate posted to the human clubs
    let tables = income::Tables::from_world(world)
        .ok_or(Unported("DS tables of 1B55:284E (no 1-0.EXE attached)"))?;
    let (away, home) = (usize::from(word(ds, D6E4)), usize::from(word(ds, D6E6)));
    if !(1..=176).contains(&away) || !(1..=176).contains(&home) {
        return Err(Unported("1B55:284E (club out of range)"));
    }
    let attendance = income::post_match(world, rng, &tables, away, home, ds[0xD6DD] != 0);
    ds[0xD6E8..0xD6EC].copy_from_slice(&attendance.to_le_bytes());
    // `E2D9` `0AB9:DA41()` (F349, F638 §1): it writes no data byte; the screen is the shell's, but the pitch is drawn anew
    onenil_engine::watched_compiled::native::fresh_pitch(ds);
    // [confirmed: F380 item 4] then `DS:0D91` := 1; `DS:CF5E ..` 0x14 bytes := 0; `DS:D1CC`, `D074`, `D075` := 0
    ds[0x0D91] = 1;
    ds[0xCF5E..0xCF5E + 0x14].fill(0);
    ds[0xD1CC] = 0;
    ds[0xD074] = 0;
    ds[0xD075] = 0;
    // `0AB9:D5D6(1)`: the human's own where they opened it, else O10's path (F285, F494)
    if crate::watch::opens_before_match() {
        generated::run(world, ds, rng, Entry::PreMatch)?;
        // [confirmed: the listing `E303`-`E326`] then the pitch's page is copied back over the screen; what `DA41` drew
        // is not drawn here, so it is the fresh page again
        onenil_engine::watched_compiled::native::fresh_pitch(ds);
    } else {
        team_screen(world, ds)?;
    }
    // F380 item 5: each side's squad bytes `DS:D197 + 20 side + place` := `p15[6]` of the players; the substitutes beyond the eleven who cannot play lower `DS:D6E0 + side`
    for side in 0..2usize {
        let club = usize::from(word(ds, D6E4 + 2 * side) as u8);
        if !(1..=176).contains(&club) {
            return Err(Unported("0AB9:E1F2 (no club)"));
        }
        let squad =
            |w: &GuestWorld, k: usize| w.u16(Region::Clubs62, 62 * (club - 1) + 2 * (k - 1));
        for k in 1..=20usize {
            let id = squad(world, k);
            if id != 0 {
                ds[0xD197 + 20 * side + k] = world.u8(Region::Players15, 15 * usize::from(id) + 6);
            }
        }
        match rules {
            SubstitutionRules::Original => {
                let n = usize::from(ds[0xD6E0 + side]);
                for k in 12..=n + 11 {
                    if k <= 20 && cannot_play(world, squad(world, k)) {
                        ds[0xD6E0 + side] = ds[0xD6E0 + side].wrapping_sub(1);
                    }
                }
            }
            SubstitutionRules::Expanded => {
                let last = usize::from(crate::week::pause::substitutions(ds)).min(20);
                let available = (12..=last)
                    .filter(|&k| !cannot_play(world, squad(world, k)))
                    .count() as u8;
                // [designed: T292] A friendly's counter measures eligible reserves. Once
                // brought on, each reserve is replaced by a player who cannot come back.
                ds[0xD6E0 + side] = if ds[0xD6DD] == 0 {
                    available
                } else {
                    available.min(COMPETITIVE_SUBSTITUTIONS)
                };
            }
        }
    }
    // F380 item 6: with the byte `+0xF2` of `DS:D7D2`'s record 0, the hold and `DB68`
    if world.u8(Region::State, 0xF2) == 0 {
        ds[0xD0B8] = 1;
        pause_prompt(ds)?;
    }
    end_and_play(world, ds, rng, club, week)?;
    // `E1F2` after `E008` (F380 item 6)
    fulltime::tail(world, ds)
}

/// `0AB9:A23C(side)` (F338): one side's strategy flags.
pub(crate) fn strategy(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    side: usize,
) -> Result<(), Unported> {
    let club = word(ds, D6E4 + 2 * side) as u8;
    let other = word(ds, D6E4 + 2 * (1 - side)) as u8;
    let flags = 62 * (usize::from(club) - 1) + 0x39;
    let tables = computer_team::Tables::read(world)?;
    let baseline = tables.formation_byte(computer_team::formation_index(world, club));
    computer_team::set_strategy_byte(world, club, baseline).map_err(Unported::from)?;
    if side == 1 {
        let b = world.u8(Region::Clubs62, flags) | 1;
        world.set_u8(Region::Clubs62, flags, b);
        let b = world.u8(Region::Clubs62, flags);
        computer_team::set_strategy_byte(world, club, b).map_err(Unported::from)?;
    }
    let o = staff_ratings::value(world, other);
    let limit = i16::from(
        world
            .ds(0x0C66 + side, 1)
            .ok_or(Unported("DS:0C66 (no 1-0.EXE attached)"))?[0],
    );
    let w = staff_ratings::value(world, club);
    if w.wrapping_sub(limit) > o {
        for _ in 0..2 {
            let n = rng.draw(world.image_mut(), 6, "0AB9:A305");
            let b = world.u8(Region::Clubs62, flags) | (1 << ((n - 1) & 7));
            world.set_u8(Region::Clubs62, flags, b);
        }
        let b = world.u8(Region::Clubs62, flags);
        computer_team::set_strategy_byte(world, club, b).map_err(Unported::from)?;
    }
    ds[0xD0CC + side] = 0;
    ds[0xD0CE + side] = 0;
    Ok(())
}

/// `0AB9:86E9()` (F321 item 3): the match's state at its start, as far as its callees are read.
fn match_start(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    // `D0C0/D0C2` := the far pointer `[DS:DCC0]` + 0x17 (the heap address is not kept: offset 0x17, segment 0)
    let (lo, hi) = (word(ds, 0xDCC0), word(ds, 0xDCC2));
    set_word(ds, 0xD0C0, lo.wrapping_add(0x17));
    set_word(ds, 0xD0C2, hi);
    set_word(ds, 0x0380, 0);
    ds[0xA530..0xA530 + 0x27D8].fill(0xFF);
    ds[0xD0D2..0xD0D2 + 0x14].fill(0);
    ds[0xD0E6..0xD0E6 + 0x42].fill(0);
    ds[0xD1C0..0xD1C4].fill(0);
    ds[0xD1C4..0xD1C8].fill(0);
    // the coin `24BC:0D3F`: `Random(2) = 1`
    ds[0xD0AD] = u8::from(rng.draw(world.image_mut(), 2, "0AB9:8750") == 1);
    ds[0xD0A0] = 0;
    ds[0xD0A1] = 0;
    ds[0xD1C8] = 0;
    ds[0xD1CA] = 0;
    entity_words_09e9(ds, 0xCF46);
    entity_words_0987(ds, 0xCF3C);
    entity_words_0987(ds, 0xCF56);
    // the 22 calls `8663(i, CCEF + 0x19 i)` (F365)
    for i in 1..=22usize {
        entry_setup(world, ds, i as u8, 0xCCEF + 0x19 * i)?;
    }
    ds[0x0D18] = 0;
    ds[0xD0B9] = 0;
    ds[0xD0BA] = 1;
    ds[0xDD56] = 0;
    set_word(ds, 0xD0AE, 0x5B);
    ds[0xD0AC] = 0x2D;
    let human = |world: &GuestWorld, club: u16| {
        club as u8 == world.u8(Region::HumanClubs, 0)
            || club as u8 == world.u8(Region::HumanClubs, 1)
    };
    for k in 0..2usize {
        ds[0xD128 + k] = 0;
        entity_words_0987(ds, 0xCF2E + 7 * k);
        ds[0xD6E0 + k] = ds[(0x0D58isize + isize::from(ds[0xD6DD] as i8)) as usize & 0xFFFF];
        ds[0xD6DE + k] = 0;
        let club = word(ds, D6E4 + 2 * k);
        let other = word(ds, D6E4 + 2 * (1 - k));
        let level = if (1..=176).contains(&club) {
            world.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x37)
        } else {
            return Err(Unported("0AB9:86E9 (club out of range)"));
        };
        ds[0xD1CE + k] = u8::from(human(world, club) || level != 0 || !human(world, other));
    }
    lineup_sort(world, ds)?;
    start_tail(world, ds);
    Ok(())
}

/// `86E9`'s last statements (F321 item 3), after `164F`: `D6E2` := 0; the words `D0B0`, `D0B2`, `D0B4` := 0; `D0B8`, `D0B7`, `D0BB`, `D0BC` := 0; the word `D0BE` := 0x64; `D1CB` := 1 when `0E7A(D6E6)` or `0E7A(D6E4)`.
pub fn start_tail(world: &GuestWorld, ds: &mut [u8]) {
    ds[0xD6E2] = 0;
    for a in [0xD0B0, 0xD0B2, 0xD0B4] {
        set_word(ds, a, 0);
    }
    for a in [0xD0B8, 0xD0B7, 0xD0BB, 0xD0BC] {
        ds[a] = 0;
    }
    set_word(ds, 0xD0BE, 0x64);
    let human = |club: u16| {
        club as u8 == world.u8(Region::HumanClubs, 0)
            || club as u8 == world.u8(Region::HumanClubs, 1)
    };
    ds[0xD1CB] = u8::from(human(word(ds, D6E6)) || human(word(ds, D6E4)));
}

/// `1998:0987(rec)` (F261 item 3): word `+0` := the word `DS:0D32`, word `+2` := word `+0`, byte `+6` := 0.
fn entity_words_0987(ds: &mut [u8], rec: usize) {
    let w = word(ds, 0x0D32);
    set_word(ds, rec, w);
    set_word(ds, rec + 2, w);
    ds[rec + 6] = 0;
}

/// `1998:09E9(rec)` (F261 item 3): word `+0xB` := 0, word `+4` := 0x0F07 (the tile), bytes `+0xD`, `+0xE` := 0, word `+0` := the word `DS:0D2E`, word `+2` := word `+0`.
fn entity_words_09e9(ds: &mut [u8], rec: usize) {
    set_word(ds, rec + 0xB, 0);
    set_word(ds, rec + 4, 0x0F07);
    ds[rec + 0xD] = 0;
    ds[rec + 0xE] = 0;
    let w = word(ds, 0x0D2E);
    set_word(ds, rec, w);
    set_word(ds, rec + 2, w);
}

/// The pipeline's step by itself: the shown match is played through the machine's hooks.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_match_start.py`): `start seed humanA humanB`, 22 ids (club 3's squad slots 1 ..= 11, then club 9's), 22 players
/// (8 + 15 bytes), 4 staff bytes, the two clubs' level bytes, `D6DD`, the mode byte of `03BB` (block `DCC0`'s byte 0x17), `0D32`, `0D2E`, `0D2C` (2 each) and the filler of the scene entries (25 x 23), `CF2E` (72) and `D090` (320);
/// `86E9` runs to its end, and the answer is the cells as hex, the sum of the `A530` block and the two squads.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "start" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 3 + 22 + 22 * 23 + 4 + 2 + 1 + 1 + 6 + 25 * 23 + 72 + 320 {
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
    m.set_u16(0xA51C, n[0] as u16);
    m.world.set_u8(Region::HumanClubs, 0, n[1] as u8);
    m.world.set_u8(Region::HumanClubs, 1, n[2] as u8);
    let ids = &n[3..25];
    for (k, &id) in ids.iter().enumerate() {
        let rec = &n[25 + 23 * k..25 + 23 * k + 23];
        for (i, &b) in rec[..8].iter().enumerate() {
            m.world
                .set_u8(Region::Players8, 8 * id as usize + i, b as u8);
        }
        for (i, &b) in rec[8..].iter().enumerate() {
            m.world
                .set_u8(Region::Players15, 15 * id as usize + i, b as u8);
        }
    }
    let rest = &n[25 + 22 * 23..];
    for (club, first, entries, level) in [
        (3usize, 0usize, (5u16, 6u16), rest[4]),
        (9, 11, (7, 8), rest[5]),
    ] {
        let at = 62 * (club - 1);
        for k in 0..11 {
            m.world
                .set_u16(Region::Clubs62, at + 2 * k, ids[first + k] as u16);
        }
        m.world.set_u16(Region::Clubs62, at + 0x28, entries.0);
        m.world.set_u16(Region::Clubs62, at + 0x2A, entries.1);
        m.world.set_u8(Region::Clubs62, at + 0x37, level as u8);
    }
    for (e, b2) in [5usize, 6, 7, 8].into_iter().zip(&rest[..4]) {
        m.world.set_u8(Region::Dcc8, 4 * e + 2, *b2 as u8);
    }
    let mut ds = m.ds_image();
    ds[D6E4..D6E4 + 4].copy_from_slice(&[3, 0, 9, 0]);
    ds[0xD6DD] = rest[6] as u8;
    ds[0xDCC0..0xDCC4].copy_from_slice(&[0, 0, 0, 0xB0]);
    m.world.set_u8(Region::Clubs46, 0x17, rest[7] as u8);
    for (k, at) in [0x0D32usize, 0x0D2E, 0x0D2C].into_iter().enumerate() {
        ds[at] = rest[8 + 2 * k] as u8;
        ds[at + 1] = rest[9 + 2 * k] as u8;
    }
    let mut at = 14;
    for (lo, len) in [(0xCCEFusize, 25 * 23), (0xCF2E, 72), (0xD090, 320)] {
        for k in 0..len {
            ds[lo + k] = rest[at + k] as u8;
        }
        at += len;
    }
    let mut rng = crate::guest_rng();
    match match_start(&mut m.world, &mut ds, &mut rng) {
        Ok(()) => {}
        Err(_) => return Some("unported".into()),
    }
    let mut out: Vec<String> = Vec::new();
    for (lo, len) in [
        (0xCCEFusize, 25 * 23),
        (0xCF2E, 72),
        (0xD090, 320),
        (0xD6DE, 8),
        (0x0D18, 1),
        (0xDD56, 1),
        (0x0380, 2),
    ] {
        out.push(
            ds[lo..lo + len]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        );
    }
    out.push(
        m.world
            .u16(Region::Seed, 0)
            .to_le_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    );
    out.push(
        ds[0xA530..0xA530 + 0x27D8]
            .iter()
            .map(|&b| u32::from(b))
            .sum::<u32>()
            .to_string(),
    );
    for club in [3usize, 9] {
        out.push(
            (0..11)
                .map(|k| {
                    m.world
                        .u16(Region::Clubs62, 62 * (club - 1) + 2 * k)
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    Some(out.join(" "))
}
