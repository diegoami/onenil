//! [derived: T257, T260] Browser edits through the native club and settings menus.
use super::club;
use onenil_campaign::{
    guest::Region,
    world::{World, PLAYERS},
};
use onenil_season::menu::squad::OWN;
use onenil_season::{machine::Machine, menu, Unported};
use serde::Deserialize;
use serde_json::{json, Value};

const SETTINGS: &[u8] = &[2, 4, 5];

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Edit {
    Team { item: u8 },
    Individual { slot: usize, item: u8 },
    Role { slot: usize, direction: Direction },
    Setting { item: u8 },
    Listing { slot: usize, listed: bool },
    Staff { role: usize, id: u16, hire: bool },
    Trial { line: u8, period: u8 },
    Scout { item: usize },
}

pub(super) fn player_at(world: &World, slot: usize) -> Option<u16> {
    let club = world.managed_club();
    if club == 0 {
        return None;
    }
    match slot {
        1..=20 => Some(world.squad_list(club)[slot - 1]),
        _ if (OWN + 1..=OWN + 20).contains(&slot) => {
            Some(world.human_list(usize::from(world.manager_slot()) - 1)[slot - OWN - 1])
        }
        _ => None,
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Direction {
    Previous,
    Next,
    Natural,
}

pub(super) fn values(world: &World, machine: &Machine) -> Value {
    let club = world.managed_club();
    json!({
        "team": (club != 0).then(|| world.team_instructions(club)),
        "settings": SETTINGS.iter().map(|&item| {
            (item, machine.world.u8(Region::State, 0xF1 + usize::from(item)) != 0)
        }).collect::<Vec<_>>(),
    })
}

pub(super) fn apply(
    world: &World,
    machine: &Machine,
    edit: Edit,
) -> Result<(World, Machine), String> {
    let mut next = machine.clone();
    let occupied = |slot| player_at(world, slot).is_some_and(|id| (1..PLAYERS).contains(&id));
    let changed = match edit {
        Edit::Team { item } => menu::player::team_tactic(&mut next.world, item),
        Edit::Individual { slot, item } if occupied(slot) => {
            menu::player::own_tactic(&mut next.world, slot, item)
        }
        Edit::Role { slot, direction } if occupied(slot) => {
            let changed = match direction {
                Direction::Previous => menu::player::reposition(&mut next.world, slot, false),
                Direction::Next => menu::player::reposition(&mut next.world, slot, true),
                Direction::Natural => menu::player::club_position(&mut next.world, slot),
            };
            if changed {
                menu::squad::leave(&mut next.world).map_err(|Unported(stop)| {
                    format!("The native squad menu stopped at {stop}.")
                })?;
            }
            changed
        }
        Edit::Setting { item } if SETTINGS.contains(&item) => {
            menu::settings::toggle(&mut next.world, item);
            true
        }
        Edit::Listing { slot, listed: true } if occupied(slot) => {
            menu::player::sell(&mut next.world, slot) == menu::player::Sell::Listed
        }
        Edit::Listing {
            slot,
            listed: false,
        } if occupied(slot) => match menu::player::off_market(&mut next.world, slot) {
            menu::player::OffMarket::Off => true,
            menu::player::OffMarket::Refused => {
                return Err("The chairman refused to remove the listing.".into())
            }
            menu::player::OffMarket::Contract => {
                return Err(
                    "This player needs a new contract before the listing can be removed.".into(),
                )
            }
            menu::player::OffMarket::Nothing => false,
        },
        Edit::Staff { role, id, hire } => {
            club::edit_staff(&mut next, role, id, hire)?;
            true
        }
        Edit::Trial { line, period } => {
            club::trial(&mut next, line, period)?;
            true
        }
        Edit::Scout { item }
            if (1..=37).contains(&item) && item != 29 && menu::scout::open(&mut next.world) =>
        {
            menu::scout::toggle(&mut next.world, item)
                .map_err(|Unported(place)| format!("The native scout menu stopped at {place}."))?;
            true
        }
        _ => false,
    };
    if !changed {
        return Err("That change is unavailable for the current squad or setting.".into());
    }
    let updated = World::new(next.world.to_save_bytes(), world.league.clone())?;
    Ok((updated, next))
}
