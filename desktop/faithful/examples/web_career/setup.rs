//! [derived: T206, T209] Offer the native builder's pre-selection world, then
//! introduce the manager in that same world once the browser confirms.
use super::{read_command, reply, Command};
use onenil_campaign::{
    exe::Exe,
    world::{League, World, CLUBS},
};
use onenil_desktop::{
    new_game::{clocks, default_manager, nationality_name},
    original_screen::character,
};
use onenil_season::{
    guest_rng,
    new_game::{self, Answers},
    week::menu,
    Unported,
};
use serde_json::json;
use std::{path::Path, sync::Arc};

pub(super) fn create(root: &Path, exe: Arc<Exe>) -> Result<Option<World>, String> {
    let league = League::load(root.join("league.dat"))?;
    let mut guest = new_game::blank_world(league.clone())?.with_exe(Arc::clone(&exe));
    let (start, new_game) = clocks();
    let mut answers = Answers::with_clocks(start, new_game, Vec::new());
    let stopped = |Unported(place)| format!("The native new-game setup stopped at {place}.");
    new_game::build_before_managers(&mut guest, &mut guest_rng(), &answers).map_err(stopped)?;

    let preview = World::new(guest.to_save_bytes(), league.clone())?;
    // [derived: T209] The desktop's club browser shows five domestic tables.
    let clubs: Vec<_> = preview
        .table_order()
        .iter()
        .copied()
        .take(80)
        .filter(|id| (1..=CLUBS).contains(id))
        .collect();
    let choices: Vec<_> = clubs
        .iter()
        .map(|&id| {
            json!({
                "id": id, "name": preview.club_name(id),
                "division": league.division_name(preview.division(id)),
                "manager": default_manager(&preview, id),
            })
        })
        .collect();
    let countries: Vec<_> = (1..=128)
        .filter_map(|id| {
            let name: String = nationality_name(&exe, id)?
                .into_iter()
                .map(character)
                .collect();
            (!name.trim().is_empty()).then_some((id, name))
        })
        .collect();
    reply(&json!({"setup": {
        "clubs": choices, "nationalities": countries,
        "country": league.bytes()[0], "season": preview.season_years(),
    }}))?;

    loop {
        match read_command() {
            Ok(Some(Command::Create {
                club,
                manager,
                nationality,
            })) if clubs.contains(&club)
                && (nationality == 0 || countries.iter().any(|entry| entry.0 == nationality))
                && manager.len() <= 12
                && manager.bytes().all(|byte| (32..=126).contains(&byte)) =>
            {
                answers.clubs = vec![club];
                answers.names = vec![(!manager.trim().is_empty()).then_some(manager)];
                answers.nationalities = vec![nationality];
                let mut candidate = guest.clone();
                match new_game::managers(&mut candidate, &answers) {
                    Ok(()) => {
                        menu::return_to_menu(&mut candidate);
                        return World::new(candidate.to_save_bytes(), league).map(Some);
                    }
                    Err(error) => reply(&json!({"error": stopped(error)}))?,
                }
            }
            Ok(None) => return Ok(None),
            _ => reply(
                &json!({"error": "Choose a listed club and nationality and enter a manager name up to 12 characters."}),
            )?,
        }
    }
}
