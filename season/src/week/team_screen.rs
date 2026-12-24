//! [confirmed: archaeology F285 (`0AB9:D5D6`, T290), F494 (its net writes, week 1), F225 (`1B55:345A`, `3323`, `311E`, `321F`), F457 (`0AB9:D29E`, T462), F380 item 5; [designed, O10, `docs/playable-season.md`] the human
//! answers the team screen 'play without changes': one Return with `PLAY GAME` highlighted] The managed club's team screen `D5D6` and the steps of `E1F2` after it.
//! `D5D6(arg)`: (with `arg` non-zero a screen copy, not modelled) `164F()`; the menu: the side is that of `D6E6` when it is a human's club, else that of `D6E4`, else side 1; `9702(club, 0)` draws the club's panel, the third view of
//! `345A`, whose state writes are the four averages `DS:D1D4 .. D1DA` (`311E`) and the ratings `DS:D676 + 4 k` (`321F`, `50EB(club, 1, 0)`, the outfield ratings shifted by 2 and each capped at 0x100); Return with the selection 3 leaves;
//! `D29E()` must accept the two human line-ups; `DS:D18` := 1; `164F()` again (a pick that must be renewed is then chosen by `B6BD`, `team_setup`).
//! Any other key path and a refused line-up stop with `Unported`: they need the player.
use crate::week::computer_team::hardness;
use crate::week::eligibility::cannot_play;
use crate::week::headless::rate_side;
use crate::week::lineup_sort::lineup_sort;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:D5D6";

const D6E4: usize = 0xD6E4;
const D6E6: usize = 0xD6E6;

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    ds[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at], ds[at + 1]])
}

fn is_human(world: &GuestWorld, club: u8) -> bool {
    club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1)
}

fn squad_word(world: &GuestWorld, club: usize, k: usize) -> u16 {
    world.u16(Region::Clubs62, 62 * (club - 1) + 2 * (k - 1))
}

/// `1B55:311E(club)` (F225 item 6): the four averages of the available of the first eleven, each over 11.
fn averages(world: &GuestWorld, ds: &mut [u8], club: usize) {
    let mut sums = [0u16; 4];
    for k in 1..=11 {
        let id = squad_word(world, club, k);
        if cannot_play(world, id) {
            continue;
        }
        let p15 = |i: usize| world.u8(Region::Players15, 15 * usize::from(id) + i) as i8;
        sums[0] = sums[0].wrapping_add(i16::from(p15(6)).min(32) as u16);
        if p15(8) > 0 {
            sums[1] = sums[1].wrapping_add(i16::from(p15(7)) as u16);
        }
        sums[2] = sums[2].wrapping_add(i16::from(p15(8)) as u16);
        sums[3] = sums[3].wrapping_add(u16::from(hardness(world, id)));
    }
    for (i, sum) in sums.into_iter().enumerate() {
        let mut v = sum / 11;
        if i == 0 {
            v = v.max(1);
        }
        set_word(ds, 0xD1D4 + 2 * i, v);
    }
}

/// `1B55:321F(club)` (F225 item 8, the listing 322B-3279): `50EB(club, 1, 0)`, the three outfield ratings shifted right by 2, each of the four capped at 0x100.
fn ratings(world: &GuestWorld, ds: &mut [u8], club: u8) -> Result<(), Unported> {
    rate_side(world, ds, club, 1, false)?;
    for k in 0..4usize {
        let at = 0xD676 + 4 * k;
        let mut v = word(ds, at);
        if k > 0 {
            v >>= 2;
        }
        set_word(ds, at, v.min(0x100));
    }
    Ok(())
}

/// [designed: T200] What the main screen's team panel (`1B55:3323`) computes of a club's first eleven, for the window to draw:
/// the four averages (`311E`: confidence, fitness, energy, hardness) and the four bar lengths (`321F`: the ratings, the three
/// outfield ones shifted right by 2, each at most 0x100). `ds` is a copy of the data segment to compute in; nothing of the
/// world is written and nothing is drawn from the generator.
pub fn panel_values(
    world: &GuestWorld,
    ds: &mut [u8],
    club: u8,
) -> Result<([u16; 4], [u16; 4]), Unported> {
    averages(world, ds, usize::from(club));
    ratings(world, ds, club)?;
    Ok((
        std::array::from_fn(|i| word(ds, 0xD1D4 + 2 * i)),
        std::array::from_fn(|i| word(ds, 0xD676 + 4 * i)),
    ))
}

/// `0AB9:D29E()` (F457): both clubs' line-ups. A human club's eleven must have exactly one goalkeeper and no more than three of any other class, and no player who cannot play, nor an empty place (`4F89(0)`, `D359`-`D39E`), while `DS:D18` is 0.
fn lineups_accepted(world: &GuestWorld, ds: &[u8]) -> bool {
    (0..2usize).all(|i| {
        let club = word(ds, D6E4 + 2 * i);
        if !is_human(world, club as u8) {
            return true;
        }
        let club = usize::from(club as u8);
        let mut counters = [0u16; 16];
        let mut ok = true;
        for k in 1..=11 {
            let id = squad_word(world, club, k);
            if id == 0 {
                counters[14] += 1;
            } else if !cannot_play(world, id) {
                let class = usize::from(world.u8(Region::Players8, 8 * usize::from(id) + 6));
                if let Some(c) = counters.get_mut(class) {
                    *c += 1;
                }
            }
            if ds[0x0D18] == 0 && cannot_play(world, id) {
                ok = false;
            }
        }
        ok && counters[0] == 1 && (1..=0xDusize).all(|j| counters[j] <= 3)
    })
}

/// `0AB9:D5D6(arg)` on O10's path.
pub fn team_screen(world: &mut GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    lineup_sort(world, ds)?;
    let side = if is_human(world, ds[D6E6]) {
        1
    } else if is_human(world, ds[D6E4]) {
        0
    } else {
        1
    };
    let club = ds[D6E4 + 2 * side];
    if club == 0 || club > 176 {
        return Err(Unported("0AB9:D5D6 (no club)"));
    }
    // [confirmed: the listing `1B55:345A`: the view `DS:0D90` picks the panel; F225] only the third, the team's, computes
    // the averages and ratings; the player's and the staff's (left so by a change of information) only draw
    match ds[0x0D90] {
        1 | 2 => {}
        3 => {
            averages(world, ds, usize::from(club));
            ratings(world, ds, club)?;
        }
        // no screen of the original sets another view
        _ => return Err(Unported("1B55:345A (no panel view)")),
    }
    if !lineups_accepted(world, ds) {
        return Err(Unported("0AB9:D29E (a refused line-up asks the player)"));
    }
    ds[0x0D18] = 1;
    lineup_sort(world, ds)
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_team_screen.py`): `screen d18`, 31 players (8 + 15 bytes, ids 1 ..= 31), the 20 squad words of clubs 3 and 9, 4 staff bytes (the entries 5 ..= 8), the level bytes of the two
/// clubs (`+0x37`); both clubs are the humans'. The answer: `311E(3)`'s four words, `321F(3)`'s four ratings, and `D29E`'s answer.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "screen" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 1 + 31 * 23 + 40 + 4 + 2 {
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
    m.world.set_u8(Region::HumanClubs, 0, 3);
    m.world.set_u8(Region::HumanClubs, 1, 9);
    for id in 1..=31usize {
        let rec = &n[1 + 23 * (id - 1)..1 + 23 * id];
        for (i, &b) in rec[..8].iter().enumerate() {
            m.world.set_u8(Region::Players8, 8 * id + i, b as u8);
        }
        for (i, &b) in rec[8..].iter().enumerate() {
            m.world.set_u8(Region::Players15, 15 * id + i, b as u8);
        }
    }
    let squads = &n[1 + 31 * 23..1 + 31 * 23 + 40];
    let rest = &n[1 + 31 * 23 + 40..];
    for (c, club) in [3usize, 9].into_iter().enumerate() {
        for k in 0..20 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * k,
                squads[20 * c + k] as u16,
            );
        }
        let at = 62 * (club - 1);
        m.world
            .set_u16(Region::Clubs62, at + 0x28, 5 + 2 * c as u16);
        m.world
            .set_u16(Region::Clubs62, at + 0x2A, 6 + 2 * c as u16);
        m.world
            .set_u8(Region::Clubs62, at + 0x37, rest[4 + c] as u8);
    }
    for (e, b2) in [5usize, 6, 7, 8].into_iter().zip(&rest[..4]) {
        m.world.set_u8(Region::Dcc8, 4 * e + 2, *b2 as u8);
    }
    let mut ds = m.ds_image();
    ds[0x0D18] = n[0] as u8;
    set_word(&mut ds, D6E4, 3);
    set_word(&mut ds, D6E6, 9);
    let accepted = lineups_accepted(&m.world, &ds);
    averages(&m.world, &mut ds, 3);
    ratings(&m.world, &mut ds, 3).ok()?;
    let mut out: Vec<u16> = (0..4).map(|i| word(&ds, 0xD1D4 + 2 * i)).collect();
    out.extend((0..4).map(|k| word(&ds, 0xD676 + 4 * k)));
    out.push(u16::from(accepted));
    Some(out.iter().map(u16::to_string).collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Machine;
    use onenil_campaign::exe::Exe;
    use onenil_campaign::world::{League, SAVE_SIZE};

    /// [confirmed: F457 item 3, `D359`-`D39E`] an empty place refuses the line-up while `DS:D18` is 0, and not after.
    #[test]
    fn an_empty_place_is_refused_until_the_match_has_started() {
        let mut save = vec![0u8; SAVE_SIZE];
        save[1..3].copy_from_slice(&1995u16.to_le_bytes());
        let n = 40usize;
        let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
        data[..3].copy_from_slice(&save[..3]);
        data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
        let mut m = Machine::load(
            std::sync::Arc::new(Exe::synthetic(&[])),
            League::new(data).unwrap(),
            save,
        )
        .unwrap();
        m.world.set_u8(Region::HumanClubs, 0, 3);
        // ten players: a goalkeeper, then three of each of the classes 1 to 3; the eleventh place is empty
        for k in 0..10usize {
            let id = k + 1;
            m.world.set_u16(Region::Clubs62, 62 * 2 + 2 * k, id as u16);
            let class = if k == 0 { 0 } else { 1 + (k - 1) / 3 };
            m.world.set_u8(Region::Players8, 8 * id + 6, class as u8);
            m.world.set_u8(Region::Players15, 15 * id + 8, 100);
        }
        let mut ds = m.ds_image();
        set_word(&mut ds, D6E4, 3);
        set_word(&mut ds, D6E6, 9);
        ds[0x0D18] = 0;
        assert!(!lineups_accepted(&m.world, &ds));
        ds[0x0D18] = 1;
        assert!(lineups_accepted(&m.world, &ds));
    }
}
