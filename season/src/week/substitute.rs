//! [confirmed: archaeology F346 (`0AB9:A94B`), F373 (`AEB8`, T378), F365 (`A8A0`, `8663`), F200 items 6 and 9 (`9882`, `1B55:500B`), F324 (`1998:0B76`), F279 item 7 and F268 (`A837`, `A5BE`, `A613`, `A741`, `A7BB`)]
//! The substitution `0AB9:A94B(flag, side, index)`: the replacement for the scene record `index`, chosen from the reserves; the two places of the club row, of the scores `D146` and of the flags `D197` are swapped.
use crate::week::computer_team::{self, GROUPS};
use crate::week::eligibility::cannot_play;
use crate::week::goal::move_form;
use crate::week::lineup_sort::lineup_sort;
use crate::week::match_play::event;
use crate::week::pause::substitutions;
use crate::week::scene_fill::entry_setup;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:A94B";

const D076: usize = 0xD076;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

/// The offset of the word `k` (1 ..= 20) of the club row of `club`.
fn place_at(club: u8, k: usize) -> usize {
    (62 * usize::from(club) + 2 * k).wrapping_sub(64) & 0xFFFF
}

fn place(world: &GuestWorld, club: u8, k: usize) -> u16 {
    world.u16(Region::Clubs62, place_at(club, k))
}

fn kind(world: &GuestWorld, id: u16) -> u8 {
    world.u8(Region::Players8, 8 * usize::from(id) + 6)
}

fn set_kind(world: &mut GuestWorld, id: u16, v: u8) {
    world.set_u8(Region::Players8, 8 * usize::from(id) + 6, v);
}

/// `0AB9:A837`: no replacement: the eleven's kinds close up by the kind of the man who goes, then `164F`.
fn close_up(world: &mut GuestWorld, ds: &mut [u8], club: u8, gone: u8) -> Result<(), Unported> {
    let fit = |world: &GuestWorld, k: usize| {
        let id = place(world, club, k);
        (!cannot_play(world, id)).then_some(id)
    };
    match gone {
        // `A5BE`
        0 => {
            if let Some(id) = (2..=11).find_map(|k| fit(world, k)) {
                set_kind(world, id, 0);
            }
        }
        // `A613(kind)`
        1 | 2 => {
            let mut counts = [0u8; 256];
            for k in 1..=11 {
                if let Some(id) = fit(world, k) {
                    let at = usize::from(kind(world, id));
                    counts[at] = counts[at].wrapping_add(1);
                }
            }
            let first = 1 + usize::from(gone == 2);
            let from = (first..=5)
                .map(|j| (ds[0x0C67 + j], ds[0x0C6D + j]))
                .find(|&(role, least)| counts[usize::from(role)] > least)
                .map_or(0, |(role, _)| role);
            if from != 0 {
                let found =
                    (1..=11).find_map(|k| fit(world, k).filter(|&id| kind(world, id) == from));
                if let Some(id) = found {
                    set_kind(world, id, gone);
                }
            }
        }
        // `A741`
        3 | 4 => {
            for k in 1..=11 {
                if let Some(id) = fit(world, k) {
                    if (3..=4).contains(&kind(world, id)) {
                        set_kind(world, id, 2);
                    }
                }
            }
        }
        // `A7BB`
        0xC | 0xD => {
            let found = (1..=11)
                .find_map(|k| fit(world, k).filter(|&id| (9..=0xB).contains(&kind(world, id))));
            if let Some(id) = found {
                set_kind(world, id, 0xD);
            }
        }
        _ => {}
    }
    lineup_sort(world, ds)
}

/// `0AB9:A837(a, b, index)` alone, for the rule differential: the record `index` (its side told by the slot bases) goes without a replacement.
pub(crate) fn close(world: &mut GuestWorld, ds: &mut [u8], index: usize) -> Result<(), Unported> {
    let side =
        usize::from(index <= usize::from(ds[0x0D56]) || index > usize::from(ds[0x0D56]) + 11);
    let gone = kind(world, word(ds, 0xCCEF + 25 * index + 0xE));
    close_up(world, ds, ds[0xD6E4 + 2 * side], gone)
}

/// `0AB9:A94B(flag, side, index, list)`, the list being the side's club row.
pub fn substitute(
    world: &mut GuestWorld,
    ds: &mut [u8],
    flag: bool,
    side: usize,
    index: usize,
) -> Result<(), Unported> {
    let club = ds[0xD6E4 + 2 * side];
    let who = word(ds, 0xCCEF + 25 * index + 0xE);
    let base = usize::from(ds[0x0D56 + side]);
    // a record of a match is its own number (byte +7), one of its side's eleven places after the base
    let slot = index.wrapping_sub(base);
    if !(1..=11).contains(&slot) {
        return Err(Unported("0AB9:A94B (a record outside its side's places)"));
    }
    let marked = u16::from(ds[0xD6DD] != 0 && kind(world, who) == 0 && ds[0xD6DE + side] == 0);
    let allowance = u16::from(ds[0xD6E0 + side]) + marked;
    if allowance == 0 {
        let id = place(world, club, slot);
        if (world.u8(Region::Players15, 15 * usize::from(id) + 8) as i8) < 1 {
            return close_up(world, ds, club, kind(world, who));
        }
        return Ok(());
    }
    ds[D076..D076 + 14].fill(0);
    // `A8A0`: the last available reserve of each position; its `cell` is the player of the record `index - base` (F365)
    let count = substitutions(ds);
    if count > 20 {
        return Err(Unported("0AB9:A8A0 (a count past the club row)"));
    }
    if count >= 0xC {
        let cell = word(ds, (0xCCFD + 25 * slot) & 0xFFFF);
        for i in 0xC..=usize::from(count) {
            let entry = place(world, club, i);
            if entry != cell && !cannot_play(world, entry) {
                let position = usize::from(world.u8(Region::Players8, 8 * usize::from(entry) + 7));
                ds[(D076 + position) & 0xFFFF] = i as u8;
            }
        }
    }
    let mut squad = computer_team::load_squad(world, club).map_err(Unported::from)?;
    let (mut a, mut b) = ([0u8; 8], [0u8; 15]);
    for (i, v) in a.iter_mut().enumerate() {
        *v = world.u8(Region::Players8, 8 * usize::from(who) + i);
    }
    for (i, v) in b.iter_mut().enumerate() {
        *v = world.u8(Region::Players15, 15 * usize::from(who) + i);
    }
    squad.attach(who, a, b);
    let mut list = [0u16; 21];
    for k in 1..=20 {
        list[k] = place(world, club, k);
    }
    let mut reserves = [0usize; GROUPS];
    for (g, r) in reserves.iter_mut().enumerate() {
        *r = usize::from(ds[D076 + g]);
    }
    let mut r = squad.find(&reserves, &list, who);
    if r == 0 && (flag || (kind(world, who) == 0 && ds[0xD6E0 + side] > 0)) {
        r = squad.fallback_among(&list, kind(world, who), usize::from(substitutions(ds)));
    }
    if r == 0 {
        if kind(world, who) == 0 {
            return close_up(world, ds, club, 0);
        }
        return Ok(());
    }
    let on = place(world, club, r);
    let gone = kind(world, who);
    set_kind(world, on, gone);
    // the club row's two words
    let (a, b) = (place(world, club, r), place(world, club, slot));
    world.set_u16(Region::Clubs62, place_at(club, r), b);
    world.set_u16(Region::Clubs62, place_at(club, slot), a);
    for k in 0..2 {
        ds.swap(
            0xD146 + 40 * side + 2 * slot + k,
            0xD146 + 40 * side + 2 * r + k,
        );
    }
    ds.swap(0xD197 + 20 * side + slot, 0xD197 + 20 * side + r);
    come_on(world, ds, side, index, r as u16)
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

fn is_human(world: &GuestWorld, club: u8) -> bool {
    club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1)
}

/// `0AB9:AEB8(side, cell, x)` (F373), also the rule differential's entry: the scene record `cell`, whose club word has just changed, is set up for the man who comes on.
///
/// Not reproduced (screens): `232A:022E` and `0AB9:ADD0`'s two names.
pub(crate) fn come_on(
    world: &mut GuestWorld,
    ds: &mut [u8],
    side: usize,
    cell: usize,
    x: u16,
) -> Result<(), Unported> {
    let rec = 0xCCEF + 25 * cell;
    let off = word(ds, rec + 0xE);
    // the man who goes is marked off (`232A:00D5(3)`, the status byte)
    let status = 15 * usize::from(off) + 0xB;
    let bits = world.u8(Region::Players15, status) | 4;
    world.set_u8(Region::Players15, status, bits);
    let club = ds[0xD6E4 + 2 * side];
    let human = is_human(world, club);
    let index = cell.wrapping_sub(usize::from(ds[0x0D56 + side]));
    if !human {
        event(world, ds, side, index as u16, x, 0);
    }
    let kept = if word(ds, rec + 2) == word(ds, 0x0D2E) {
        word(ds, 0x0D32)
    } else {
        word(ds, rec + 2)
    };
    entry_setup(world, ds, cell as u8, rec)?;
    move_form(world, ds, rec, true, 1);
    let on = word(ds, rec + 0xE);
    if !human {
        world.set_u8(Region::Players15, 15 * usize::from(on) + 0xA, 0);
        computer_team::bits_53fb(world, on);
        set_word(ds, 0xD146 + 40 * side + 2 * index, 0x2747);
    }
    // `1998:186C`
    if ds[0xD6DD] != 0 {
        let at = 15 * usize::from(on);
        let n = world.u8(Region::Players15, at + 4).wrapping_add(1);
        world.set_u8(Region::Players15, at + 4, n);
        let n = world.u16(Region::Players15, at).wrapping_add(1);
        world.set_u16(Region::Players15, at, n);
    }
    if world.u8(Region::Players8, 8 * usize::from(on) + 7) == 0
        && ds[0xD6DD] != 0
        && ds[0xD6DE + side] == 0
    {
        ds[0xD6DE + side] = 1;
    } else {
        ds[0xD6E0 + side] = ds[0xD6E0 + side].wrapping_sub(1);
    }
    set_word(ds, rec + 2, kept);
    // a human side's pick that can no longer play is the keeper's word while the line-ups are sorted, then none
    let mut marked = [false; 2];
    for (s, mark) in marked.iter_mut().enumerate() {
        let club = ds[0xD6E4 + 2 * s];
        if is_human(world, club) && cannot_play(world, word(ds, 0xCF5E + 10 * s)) {
            let keeper = place(world, club, 1);
            set_word(ds, 0xCF5E + 10 * s, keeper);
            *mark = true;
        }
    }
    lineup_sort(world, ds)?;
    for (s, &mark) in marked.iter().enumerate() {
        if mark {
            set_word(ds, 0xCF5E + 10 * s, 0);
        }
    }
    Ok(())
}
