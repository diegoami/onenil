//! [derived: F158, F216, F642] Present the saved calendar scores and standings.
use onenil_campaign::{
    exe::Exe,
    world::{World, CLUBS},
};
use onenil_desktop::original_screen::{character, competition};
use serde_json::{json, Value};

pub(super) fn tables(world: &World) -> Vec<Value> {
    let managed = world.managed_club();
    world
        .table_order()
        .chunks_exact(16)
        .take(5)
        .enumerate()
        .filter_map(|(index, order)| {
            let division = index as u8 + 1;
            let first = *order.iter().find(|&&club| (1..=CLUBS).contains(&club))?;
            let rows: Vec<_> = order
                .iter()
                .enumerate()
                .filter(|&(_, &club)| (1..=CLUBS).contains(&club))
                .map(|(position, &club)| {
                    let row = world.league_row(club);
                    let totals: [u16; 3] =
                        std::array::from_fn(|k| u16::from(row.home[k]) + u16::from(row.away[k]));
                    json!({
                        "position": position + 1,
                        "club": world.club_name(club),
                        "managed": club == managed,
                        "played": row.played,
                        "totals": totals,
                        "scored": row.goals_for,
                        "conceded": row.goals_against,
                        "points": row.points,
                    })
                })
                .collect();
            Some(json!({
                "division": division,
                "name": world.league.division_name(world.division(first)),
                "rows": rows,
            }))
        })
        .collect()
}

pub(super) fn calendar(world: &World, exe: &Exe, club: u8) -> Vec<Value> {
    (1..=57)
        .filter_map(|week| {
            let (kind, opponent, venue, status) = world.calendar_entry(club, week)?;
            if !(1..=CLUBS).contains(&opponent) {
                return None;
            }
            let score = (status > 1)
                .then(|| world.score(club, week))
                .flatten()
                .map(|packed| [packed & 15, packed >> 4]);
            let advanced = if status == 8 {
                Some(true)
            } else if world
                .calendar_entry(opponent, week)
                .is_some_and(|(_, against, _, status)| against == club && status == 8)
            {
                Some(false)
            } else {
                None
            };
            let competition = competition(exe, kind, week).map(|label| {
                label
                    .into_iter()
                    .map(character)
                    .collect::<String>()
                    .trim()
                    .to_owned()
            });
            let venue = match venue {
                0 => "Away",
                1 => "Home",
                2 => "Neutral",
                _ => "—",
            };
            Some(json!({
                "week": week,
                "opponent": world.club_name(opponent),
                "opponent_id": opponent,
                "kind": kind,
                "venue": venue,
                "competition": competition,
                "score": score,
                "advanced": advanced,
            }))
        })
        .collect()
}

pub(super) fn season(world: &World, exe: &Exe) -> Value {
    let managed = world.managed_club();
    json!({
        "division": (managed != 0).then(|| world.division(managed)),
        "tables": tables(world),
        "calendar": calendar(world, exe, managed),
    })
}
