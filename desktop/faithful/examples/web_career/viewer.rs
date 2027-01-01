//! [derived: F156, F216, F232, F240–F242, F244] Read the outgoing season as its own world.
use super::overview;
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{World, CLUBS, PLAYERS},
};
use onenil_desktop::player_panel::position_name;
use serde_json::{json, Value};

pub(super) fn archive(world: &World, exe: &Exe) -> Result<Value, String> {
    if world.week() != 57 {
        return Err("Choose a completed One-Nil 96 season archive and its league file.".into());
    }
    let table_order = world.table_order();
    if table_order[..80]
        .iter()
        .any(|club| !(1..=CLUBS).contains(club))
        || (1..=CLUBS).any(|club| world.squad_list(club).into_iter().any(|id| id >= PLAYERS))
        || (0..=1).any(|manager| {
            world
                .human_list(manager)
                .into_iter()
                .any(|id| id >= PLAYERS)
        })
    {
        return Err("The season archive contains an invalid club or player.".into());
    }

    let clubs: Vec<_> = (1..=CLUBS)
        .map(|club| {
            let at = Region::Clubs46.offset() + (usize::from(club) - 1) * 46;
            let record = &world.save_bytes()[at..at + 46];
            let squad = world
                .squad_list(club)
                .into_iter()
                .filter(|&id| id != 0)
                .map(|id| {
                    let position = world.current_position(id);
                    json!([
                        world.label(id),
                        (position < 14)
                            .then(|| position_name(exe, position))
                            .flatten()
                            .map(|name| String::from_utf8_lossy(&name).trim().to_owned())
                    ])
                })
                .collect::<Vec<_>>();
            json!({
                "id": club,
                "name": world.club_name(club),
                "calendar": overview::calendar(world, exe, club),
                "squad": squad,
                "record": {
                    "titles": record[..5],
                    // F232: domestic and European rows store runners-up, then wins.
                    "domestic_cups": [record[6], record[5]],
                    "european_cups": [record[8], record[7]],
                    "points": record[9],
                    "goals": u16::from_le_bytes([record[10], record[11]]),
                    "form": world.form_bests(club),
                    "record_win": record_result(world, record, 0x14),
                    "record_defeat": record_result(world, record, 0x18),
                },
            })
        })
        .collect();

    let scorers: Vec<_> = (0..5)
        .map(|division| {
            let (_, players) = world.top_scorers(1 + division * 16);
            players
                .into_iter()
                .map(|id| {
                    json!([
                        world.label(id),
                        world.club_name(world.club_of(id)),
                        world.count(id)
                    ])
                })
                .collect::<Vec<_>>()
        })
        .collect();
    Ok(json!({
        "season": world.season_years(),
        "managed": world.managed_club(),
        "tables": overview::tables(world),
        "clubs": clubs,
        "scorers": scorers,
    }))
}

fn record_result(world: &World, record: &[u8], at: usize) -> Value {
    let opponent = record[at];
    if !(1..=CLUBS).contains(&opponent) {
        return Value::Null;
    }
    let score = record[at + 2];
    json!([world.club_name(opponent), score & 15, score >> 4])
}
