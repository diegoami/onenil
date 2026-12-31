//! [designed:T296] Loopback browser career worker. The host owns the input
//! directory, and the worker only writes the last committed save there.
use onenil_campaign::{exe::Exe, world::World};
use onenil_desktop::week::{play_quick_browser_week, write_world_save};
use onenil_season::SubstitutionRules;
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

fn dashboard(world: &World) -> Value {
    let club = world.managed_club();
    let next = world.next_fixture(club).map(
        |(slot, _, opponent, ..)| json!({"week": slot, "opponent": world.club_name(opponent)}),
    );
    json!({
        "club": (club != 0).then(|| world.club_name(club)),
        "season": world.season_years(),
        "week": world.week(),
        "cash": world.cash(),
        "next": next,
    })
}

fn last_result(before: &World, after: &World) -> Option<Value> {
    let club = before.managed_club();
    let (slot, _, opponent, ..) = before.next_fixture(club)?;
    let (_, played_against, _, status) = after.calendar_entry(club, slot)?;
    if before.season_counter() != after.season_counter()
        || played_against != opponent
        || !matches!(status, 4 | 8)
    {
        return None;
    }
    // [confirmed: F196 item 4] Each club has its own mirrored score byte.
    let score = after.score(club, slot)?;
    Some(json!({
        "club": before.club_name(club),
        "opponent": before.club_name(opponent),
        "score": [score & 15, score >> 4],
    }))
}

fn reply(value: &Value) -> Result<(), String> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value).map_err(|error| error.to_string())?;
    writeln!(out)
        .and_then(|_| out.flush())
        .map_err(|error| error.to_string())
}

fn run(root: &Path, substitutions: SubstitutionRules) -> Result<(), String> {
    let save = root.join("career.1-0");
    let mut world = World::load(&save, root.join("league.dat"))?;
    let exe = Arc::new(Exe::load(root.join("1-0.EXE"))?);
    let (first, second) = world.humans();
    if !matches!(world.manager_slot(), 1 | 2) || (first != 0 && second != 0) {
        return Err("Choose a single-manager One-Nil 96 save.".into());
    }
    // Validate the week inputs before reporting that the file is open.
    let mut carried = Some(onenil_season::machine::Machine::load(
        Arc::clone(&exe),
        world.league.clone(),
        world.save_bytes().to_vec(),
    )?);
    reply(&json!({"state": dashboard(&world), "result": null}))?;
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|error| error.to_string())?;
        if line != "play" {
            reply(&json!({"error": "Unsupported career command."}))?;
            continue;
        }
        match play_quick_browser_week(&world, Arc::clone(&exe), carried.as_ref(), substitutions) {
            Ok((next, machine)) => match write_world_save(&next, &save) {
                Ok(()) => {
                    let result = last_result(&world, &next);
                    world = next;
                    carried = Some(machine);
                    reply(&json!({"state": dashboard(&world), "result": result}))?;
                }
                Err(error) => reply(&json!({"error": error}))?,
            },
            Err(error) => reply(&json!({"error": error}))?,
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [root, rules] = args.as_slice() else {
        return Err("Expected a career directory and substitution rules.".into());
    };
    let substitutions = match rules.to_str() {
        Some("expanded") => SubstitutionRules::Expanded,
        Some("original") => SubstitutionRules::Original,
        _ => return Err("Unknown substitution rules.".into()),
    };
    if let Err(error) = run(&PathBuf::from(root), substitutions) {
        reply(&json!({"error": error}))?;
    }
    Ok(())
}
