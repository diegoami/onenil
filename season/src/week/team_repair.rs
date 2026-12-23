//! [designed: owner O8, 2026-12-20; T241] The human club's team repair, `first-eligible-remaining-v2`: the rule a headless native week applies when the
//! original would refuse the human's first team ("has an ineligible player in the first team"). It is a declared input, not the original's code: the
//! original refuses and waits for the human. The rule is archaeology's `runtime/emul/team_selection.py` (`POLICY_V2`, `choose`/`plan` with
//! `fill_empty=True`); the eligibility is the original's `1B55:4F89` (`eligibility::cannot_play`); each exchange is the original's Players screen
//! (archaeology F335, F380, F28): the two words swapped, then `0AB9:164F` puts the first eleven back in order (the pre-match screen, `DS:0D91` = 1),
//! and on leaving the screen `+0x32` is recounted and the manager's second list sorted with `1B55:7777`.
use super::computer_team::{self, TeamError};
use super::eligibility::cannot_play;
use crate::Unported;
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T241";

/// The starting places; the bench is the rest of the twenty words.
const STARTERS: usize = 11;
const WORDS: usize = 20;
const RECORD: usize = 62;
const COUNT: usize = 0x32;

/// v2 has no legal choice: no eligible player is left in slots 11 ..= 19 (0-based).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoEligible;

/// The next exchange `(outgoing slot, incoming slot)`, 0-based: the first occupied ineligible starter, else the first empty starter, against the first
/// occupied eligible player of the bench. `Ok(None)` when the first eleven is occupied and eligible.
pub fn choose(
    slots: &[u16; WORDS],
    eligible: &dyn Fn(u16) -> bool,
) -> Result<Option<(usize, usize)>, NoEligible> {
    let out = (0..STARTERS)
        .find(|&o| slots[o] != 0 && !eligible(slots[o]))
        .or_else(|| (0..STARTERS).find(|&o| slots[o] == 0));
    let Some(out) = out else {
        return Ok(None);
    };
    (STARTERS..WORDS)
        .find(|&i| slots[i] != 0 && eligible(slots[i]))
        .map(|i| Some((out, i)))
        .ok_or(NoEligible)
}

/// What the rule leaves: the twenty words, the count of the club record's `+0x32` and the exchanges made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub slots: [u16; WORDS],
    pub count: u8,
    pub exchanges: Vec<(usize, usize)>,
}

/// The pure rule (`plan` with `fill_empty=True`): every exchange applied to the words, without the screen's reorder. `count` is the number of occupied words.
pub fn plan(slots: &[u16; WORDS], eligible: &dyn Fn(u16) -> bool) -> Result<Plan, NoEligible> {
    let mut slots = *slots;
    let mut exchanges = Vec::new();
    while let Some((o, i)) = choose(&slots, eligible)? {
        slots.swap(o, i);
        exchanges.push((o, i));
    }
    Ok(Plan {
        slots,
        count: slots.iter().filter(|&&id| id != 0).count() as u8,
        exchanges,
    })
}

fn words(world: &GuestWorld, club: u8) -> [u16; WORDS] {
    let base = RECORD * (usize::from(club) - 1);
    std::array::from_fn(|k| world.u16(Region::Clubs62, base + 2 * k))
}

/// True for a word that names a player of the table (a synthetic world's squad words may not).
fn a_player(world: &GuestWorld, id: u16) -> bool {
    15 * (usize::from(id) + 1) <= world.region(Region::Players15).len()
}

/// True when the original would refuse this club's team: an occupied starting place holds a player who cannot play
/// ("has an ineligible player in the first team"), or a starting place is empty ("has insufficient players", as after
/// a season's departures).
pub fn refused(world: &GuestWorld, club: u8) -> bool {
    let words = words(world, club);
    // a squad with a word that names no player is not a squad of the game (a synthetic world): nothing is judged
    words.iter().all(|&id| a_player(world, id))
        && words[..STARTERS]
            .iter()
            .any(|&id| id == 0 || cannot_play(world, id))
}

/// The repair of a refused team, as the original's screen would leave it: the first eleven in `0AB9:164F`'s order before the
/// first exchange and after each one, then the recount of
/// `+0x32`. Nothing happens to a team the original accepts. A team v2 cannot repair leaves the world as it was. Returns whether anything changed.
pub fn repair_club(world: &mut GuestWorld, club: u8) -> Result<bool, Unported> {
    if !refused(world, club) {
        return Ok(false);
    }
    let backup = world.clone();
    let base = RECORD * (usize::from(club) - 1);
    let restore = |world: &mut GuestWorld, stop: Unported| {
        *world = backup.clone();
        Err(stop)
    };
    // [confirmed: F335 item 6, F380, F28] the screen is the pre-match one (`DS:0D91` is 1), where the order is kept by
    // `0AB9:164F`: before the first exchange and after each one
    line_up_order(world, club);
    loop {
        let slots = words(world, club);
        let step = match choose(&slots, &|id| {
            !a_player(world, id) || !cannot_play(world, id)
        }) {
            Ok(step) => step,
            Err(NoEligible) => {
                return restore(world, Unported("O8 (no eligible player in slots 11-19)"))
            }
        };
        let Some((o, i)) = step else { break };
        world.set_u16(Region::Clubs62, base + 2 * o, slots[i]);
        world.set_u16(Region::Clubs62, base + 2 * i, slots[o]);
        line_up_order(world, club);
    }
    if let Err(stop) = leave_screen(world, club) {
        return restore(world, stop);
    }
    Ok(true)
}

/// [designed: owner O15] One exchange a player makes at the squad screen, declared by a native test run where
/// `0AB9:D29E` still refuses the line-up O8 left: the two places (1 to 20) swapped, then what the screen does around an
/// exchange, as [`repair_club`] does it: `0AB9:164F`'s order and the recount on leaving. It is no rule of the game.
pub fn declared_exchange(
    world: &mut GuestWorld,
    club: u8,
    a: usize,
    b: usize,
) -> Result<(), Unported> {
    if !(1..=WORDS).contains(&a) || !(1..=WORDS).contains(&b) {
        return Err(Unported("O15 (a place beyond the squad)"));
    }
    let base = RECORD * (usize::from(club) - 1);
    line_up_order(world, club);
    let slots = words(world, club);
    world.set_u16(Region::Clubs62, base + 2 * (a - 1), slots[b - 1]);
    world.set_u16(Region::Clubs62, base + 2 * (b - 1), slots[a - 1]);
    line_up_order(world, club);
    leave_screen(world, club)
}

/// The order `0AB9:164F` gives the first eleven (F386 item 3): the key is the position byte `+6`, 14 for a player who
/// cannot play or an empty place, and for each `i`, each later `j` with a smaller key swaps with `i`. Not stable.
fn line_up_order(world: &mut GuestWorld, club: u8) {
    let base = RECORD * (usize::from(club) - 1);
    let mut slots = words(world, club);
    let mut keys: [u8; STARTERS] = std::array::from_fn(|k| {
        let id = slots[k];
        if id == 0 || !a_player(world, id) || cannot_play(world, id) {
            14
        } else {
            world.u8(Region::Players8, 8 * usize::from(id) + 6)
        }
    });
    for i in 0..STARTERS - 1 {
        for j in i + 1..STARTERS {
            if keys[j] < keys[i] {
                keys.swap(i, j);
                slots.swap(i, j);
            }
        }
    }
    for (k, &id) in slots.iter().take(STARTERS).enumerate() {
        world.set_u16(Region::Clubs62, base + 2 * k, id);
    }
}

/// The manager's second list: twenty words at the game record's `+0x28 m + 0x30`.
const SECOND_LIST: usize = 0x30;
const MANAGER_RECORD: usize = 0x28;

/// [confirmed: `0AB9:D128`-`D1D4`, F169, F170 item 2] what every exit of the squad screen does: `+0x32` becomes the
/// count of the occupied words of the squad and of the manager's second list, then `1B55:7777` sorts that second list
/// with the human club. An empty slot writes its sort key 14 into player record 0, so an empty list leaves 14 there.
pub(crate) fn leave_screen(world: &mut GuestWorld, club: u8) -> Result<(), Unported> {
    let base = RECORD * (usize::from(club) - 1);
    let mut count = words(world, club).iter().filter(|&&id| id != 0).count();
    let Some(m) = (0..2).find(|&m| world.u8(Region::HumanClubs, m) == club) else {
        world.set_u8(Region::Clubs62, base + COUNT, count as u8);
        return Ok(());
    };
    let at = MANAGER_RECORD * (m + 1) + SECOND_LIST;
    let second: [u16; WORDS] = std::array::from_fn(|k| world.u16(Region::State, at + 2 * k));
    count += second.iter().filter(|&&id| id != 0).count();
    world.set_u8(Region::Clubs62, base + COUNT, count as u8);
    if !second.iter().all(|&id| a_player(world, id)) {
        return Ok(());
    }
    let mut squad = computer_team::load_squad(world, club).map_err(stop_of)?;
    squad.slots = second;
    for &id in second.iter().filter(|&&id| id != 0) {
        let record = std::array::from_fn(|i| world.u8(Region::Players8, 8 * usize::from(id) + i));
        squad.p8.insert(id, record);
    }
    squad.sort_first_eleven(true);
    for (k, &id) in squad.slots.iter().enumerate() {
        world.set_u16(Region::State, at + 2 * k, id);
    }
    for id in second.into_iter().chain([0]) {
        let key = squad.p8(id)[6];
        world.set_u8(Region::Players8, 8 * usize::from(id) + 6, key);
    }
    Ok(())
}

fn stop_of(e: TeamError) -> Unported {
    match e {
        TeamError::Unported(at) => Unported(at),
        TeamError::Formation(_) => Unported("1998:0C7A"),
    }
}

/// The rule differential's entry (`tools/diff_rules.py`; `tools/diff/T241.py`): `plan id1 .. id20 fitness1 status1 .. fitness20 status20` (the bytes of the
/// player in each word); the answer is `refuse`, or the exchanges `o:i` then the twenty words.
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    if it.next()? != "plan" {
        return None;
    }
    let v: Vec<u16> = it.map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if v.len() != WORDS * 3 {
        return None;
    }
    let slots: [u16; WORDS] = std::array::from_fn(|k| v[k]);
    let mut world = super::blank_world();
    for k in 0..WORDS {
        let id = usize::from(slots[k]);
        if id != 0 {
            world.set_u8(Region::Players15, 15 * id + 8, v[WORDS + 2 * k] as u8);
            world.set_u8(Region::Players15, 15 * id + 0xB, v[WORDS + 2 * k + 1] as u8);
        }
    }
    Some(match plan(&slots, &|id| !cannot_play(&world, id)) {
        Err(NoEligible) => "refuse".into(),
        Ok(p) => {
            let mut out: Vec<String> = p
                .exchanges
                .iter()
                .map(|(o, i)| format!("{o}:{i}"))
                .collect();
            out.extend(p.slots.iter().map(u16::to_string));
            out.join(" ")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [designed: O15] the declared exchange swaps the two places, keeps the eleven in `164F`'s order and recounts.
    #[test]
    fn a_declared_exchange_brings_the_bench_goalkeeper_into_the_eleven() {
        let mut world = crate::week::blank_world();
        // eleven outfield players of classes 1 to 11, and a goalkeeper (class 0) on the bench in place 12
        for k in 1..=12usize {
            world.set_u16(Region::Clubs62, 2 * (k - 1), k as u16);
            world.set_u8(Region::Players8, 8 * k + 6, (k % 12) as u8);
            world.set_u8(Region::Players15, 15 * k + 8, 100);
        }
        declared_exchange(&mut world, 1, 5, 12).unwrap();
        let slots = words(&world, 1);
        assert_eq!(slots[0], 12, "the goalkeeper leads the eleven");
        assert_eq!(slots[11], 5);
        assert_eq!(world.u8(Region::Clubs62, COUNT), 12);
        assert!(declared_exchange(&mut world, 1, 0, 21).is_err());
    }
}
