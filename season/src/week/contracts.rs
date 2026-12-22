//! [designed: T178] The computer clubs' contracts and the week's sale list (`01EF:01B2`). Owner: T178.
//!
//! [confirmed: archaeology F193, `runs/T196`] each week a computer club's contracts fall by one; a contract
//! that ends is renewed (`1B55:6557`, T180) or the player is marked for sale (`p15[0xD] := 2`) when
//! `random(squad size) = 1` (`24BC:0D1C`) or he is too good for the club (`1B55:7B63`); marked players are
//! listed on alternate weeks (the parity of the week against that of `p8[5]`), at most 400 (`1B55:453D`).
//!
//! [designed] The list (`DS:D686`, `DS:D1DA`) is not in the save; [`weekly_pass`] returns it for the market
//! (T179). The human managers' branch (`01EF:0000`) is a hook, wired to `human_contracts::human_branch` (T191) in `run`.
use super::new_players::{self, Tables};
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T178";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:01B2";
/// [confirmed: F193 item 3] the list holds at most 400 players.
pub const LIST_MAX: usize = 400;

fn p8(id: usize, f: usize) -> usize {
    8 * id + f
}

fn p15(id: usize, f: usize) -> usize {
    15 * id + f
}

/// [confirmed: F193 item 4, `1B55:7B63`] the player is too good for the club: `p8[4] - 0x60 > 0xB1 - rank`.
pub fn too_good(rating: u8, rank: u8) -> bool {
    i32::from(rating) - 0x60 > 0xB1 - i32::from(rank)
}

/// [confirmed: F193 item 3, 02E4-0338] a marked player with `p15[8]` above 0 (signed) is listed in the weeks
/// whose parity is that of his byte `p8[5]`.
pub fn listed_this_week(week: u8, byte5: u8, mark: u8, fitness: u8) -> bool {
    mark == 2 && (fitness as i8) > 0 && week & 1 == byte5 & 1
}

/// [confirmed: F193 item 3, 0341-03A3] one computer club's player: the listing, then the countdown, the mark or the
/// renewal. `size` is the club's `rec[0x32]`.
fn player(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    club: usize,
    id: usize,
    list: &mut Vec<u16>,
) {
    let week = world.u8(Region::State, 0);
    let rec = 62 * (club - 1);
    let (mark, fit, b5) = (
        world.u8(Region::Players15, p15(id, 0xD)),
        world.u8(Region::Players15, p15(id, 8)),
        world.u8(Region::Players8, p8(id, 5)),
    );
    if listed_this_week(week, b5, mark, fit) && list.len() < LIST_MAX {
        list.push(id as u16);
    }
    let contract = world.u8(Region::Players15, p15(id, 0xC));
    if contract == 0 {
        return;
    }
    world.set_u8(Region::Players15, p15(id, 0xC), contract - 1);
    if contract != 1 {
        return;
    }
    let size = u16::from(world.u8(Region::Clubs62, rec + 0x32));
    let rank = world.u8(Region::Clubs62, rec + 0x33);
    let rating = world.u8(Region::Players8, p8(id, 4));
    if rng.chance(world.image_mut(), size, "01EF:0363") || too_good(rating, rank) {
        world.set_u8(Region::Players15, p15(id, 0xD), 2);
    } else {
        new_players::renew_contract(world, rng, t, id);
    }
}

/// `01EF:01B2` for the computer clubs, with the human managers' branch (`01EF:0000`, once per manager and once
/// for the manager's second squad: T191) given as `humans`. Returns the week's sale list.
pub fn weekly_pass(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    humans: &mut dyn FnMut(
        &mut GuestWorld,
        &mut GameRng,
        u8,
        &mut Vec<u16>,
    ) -> Result<(), Unported>,
) -> Result<Vec<u16>, Unported> {
    let mut list = Vec::new();
    let mut human_club = [false; 177];
    let managers = usize::from(world.u8(Region::State, 3));
    for m in 1..=managers.min(2) {
        let club = usize::from(world.u8(Region::HumanClubs, m - 1));
        if club != 0 {
            world.set_u8(Region::State, 4, m as u8);
            humans(world, rng, m as u8, &mut list)?;
        }
    }
    for k in 0..2 {
        human_club[usize::from(world.u8(Region::HumanClubs, k))] = true;
    }
    for j in 0..176 {
        let club = usize::from(world.u8(Region::TableOrder, j));
        if club == 0 || club > 176 || human_club[club] {
            continue;
        }
        for k in 0..20 {
            let id = usize::from(world.u16(Region::Clubs62, 62 * (club - 1) + 2 * k));
            if id != 0 {
                player(world, rng, t, club, id, &mut list);
            }
        }
    }
    Ok(list)
}

/// The week's step: the tables from the executable, the human branch not wired (T191).
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let t = Tables::from_world(world).ok_or(Unported("DS:1313 (no 1-0.EXE attached)"))?;
    let wages = super::finance::WageTables::from_world(world)
        .ok_or(Unported("DS:9828 (no 1-0.EXE attached)"))?;
    weekly_pass(world, rng, &t, &mut |w, r, m, list| {
        super::human_contracts::human_branch(w, r, &wages, m, list, [0, 0])
    })?;
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T178.py`): one computer club of one
/// player, `week rank size contract mark fitness byte5 rating age r seed human`; the answer
/// `contract mark listed seed_after p15[9] p15[0xB]&1`.
pub fn diff(input: &str) -> Option<String> {
    let v: Vec<i64> = input
        .split_whitespace()
        .map(|t| t.parse().ok())
        .collect::<Option<_>>()?;
    if v.len() != 12 {
        return None;
    }
    let mut w = super::blank_world();
    w.set_u8(Region::State, 0, v[0] as u8);
    w.set_u8(Region::TableOrder, 0, 1);
    w.set_u8(Region::Clubs62, 0x33, v[1] as u8);
    w.set_u8(Region::Clubs62, 0x32, v[2] as u8);
    w.set_u16(Region::Clubs62, 0, 1);
    w.set_u8(Region::Players15, p15(1, 0xC), v[3] as u8);
    w.set_u8(Region::Players15, p15(1, 0xD), v[4] as u8);
    w.set_u8(Region::Players15, p15(1, 8), v[5] as u8);
    w.set_u8(Region::Players8, p8(1, 5), v[6] as u8);
    w.set_u8(Region::Players8, p8(1, 4), v[7] as u8);
    w.set_u8(Region::Players8, p8(1, 1), v[8] as u8);
    w.set_u8(Region::Players8, p8(1, 2), v[9] as u8);
    if v[11] != 0 {
        w.set_u8(Region::State, 3, 1);
        w.set_u8(Region::HumanClubs, 0, 1);
    }
    let mut rng = crate::guest_rng();
    rng.set_seed(w.image_mut(), v[10] as u16);
    let list = weekly_pass(
        &mut w,
        &mut rng,
        &new_players::diff_tables(),
        &mut |_, _, _, _| Ok(()),
    )
    .ok()?;
    Some(format!(
        "{} {} {} {} {} {}",
        w.u8(Region::Players15, p15(1, 0xC)),
        w.u8(Region::Players15, p15(1, 0xD)),
        u8::from(list.contains(&1)),
        rng.seed(w.image()),
        w.u8(Region::Players15, p15(1, 9)),
        w.u8(Region::Players15, p15(1, 0xB)) & 1
    ))
}
