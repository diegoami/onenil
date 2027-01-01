//! [designed: T296, T311] The native career command loop for desktop and WebAssembly hosts.
use onenil_campaign::guest::Region;
use onenil_campaign::{
    exe::Exe,
    world::{League, World, CLUBS, PLAYERS},
};
use onenil_desktop::{
    player_panel::position_name,
    week::{play_browser_week, MatchPresentation},
};
use onenil_season::{
    machine::Machine, menu, week::eligibility::cannot_play, SubstitutionRules, Unported,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::{
    io::{self, Write},
    path::PathBuf,
};

#[path = "web_career/club.rs"]
mod club;
#[path = "web_career/decisions.rs"]
mod decisions;
#[path = "web_career/directory.rs"]
mod directory;
#[path = "web_career/management.rs"]
mod management;
#[path = "web_career/overview.rs"]
mod overview;
#[path = "web_career/session.rs"]
mod session;
#[path = "web_career/setup.rs"]
mod setup;
#[path = "web_career/squad_actions.rs"]
mod squad_actions;
#[path = "web_career/transfers.rs"]
mod transfers;
#[path = "web_career/viewer.rs"]
mod viewer;
use session::{Interaction, Watched};
#[cfg(target_arch = "wasm32")]
#[path = "web_career/wasm.rs"]
mod wasm;
#[cfg(target_arch = "wasm32")]
use wasm::{read_command, reply};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Command {
    Play {
        #[serde(default)]
        decisions: bool,
    },
    Watch {
        #[serde(default)]
        decisions: bool,
    },
    Respond {
        choice: String,
    },
    Swap {
        from: usize,
        to: usize,
    },
    Create {
        club: u8,
        manager: String,
        nationality: u8,
    },
    Manage {
        edit: management::Edit,
    },
    SquadAction {
        slot: usize,
        operation: squad_actions::Action,
    },
    Market,
    Recruitment,
    ScoutSearch,
    Jobs,
    ApplyJob {
        club: u8,
    },
    Bid {
        kind: u8,
        player: u16,
    },
}

#[cfg(not(target_arch = "wasm32"))]
fn read_command() -> Result<Option<Command>, String> {
    let mut line = String::new();
    if io::stdin()
        .read_line(&mut line)
        .map_err(|error| error.to_string())?
        == 0
    {
        return Ok(None);
    }
    serde_json::from_str(&line)
        .map(Some)
        .map_err(|_| "Unsupported career command.".into())
}

fn dashboard(world: &World, machine: &Machine, exe: &Exe) -> Value {
    let club = world.managed_club();
    let next = world.next_fixture(club).map(
        |(slot, _, opponent, ..)| json!({"week": slot, "opponent": world.club_name(opponent)}),
    );
    let describe =
        |ids: Vec<u16>| {
            ids.into_iter().map(|id| {
                if !(1..PLAYERS).contains(&id) {
                    return Value::Null;
                }
                let position = world.current_position(id);
                let name = (position < 14).then(|| position_name(exe, position)).flatten();
                let contract = machine.world.u8(Region::Players15, 15 * usize::from(id) + 13);
                json!({
                    "name": world.label(id),
                    "position": name.map(|bytes| String::from_utf8_lossy(&bytes).trim().to_owned()),
                    "available": !cannot_play(&machine.world, id),
                    "instructions": world.individual_instructions(id),
                    "listed": contract == 2,
                    "trial": contract == 3,
                })
            })
            .collect::<Vec<_>>()
        };
    let squad = (club != 0).then(|| describe(world.squad_list(club)));
    let reserves =
        (club != 0).then(|| describe(world.human_list(usize::from(world.manager_slot()) - 1)));
    json!({
        "club": (club != 0).then(|| world.club_name(club)),
        "manager": world.manager_name(),
        "season": world.season_years(),
        "week": world.week(),
        "cash": world.cash(),
        "next": next,
        "squad": squad,
        "reserves": reserves,
        "overview": overview::season(world, exe),
        "management": management::values(world, machine),
        "scout_conditions": directory::conditions(machine, exe),
    })
}

// [derived: T257] Apply the main-menu squad action and its leave step to a
// candidate. The one-based places refer to the current saved squad ordering.
fn exchange(
    world: &World,
    machine: &Machine,
    from: usize,
    to: usize,
) -> Result<(World, Machine), String> {
    if from == to || management::player_at(world, to).is_none() {
        return Err("Choose two different places in your squad.".into());
    }
    if !management::player_at(world, from).is_some_and(|id| (1..PLAYERS).contains(&id)) {
        return Err("Choose an occupied place to move a player.".into());
    }
    let mut next = machine.clone();
    let report = |Unported(stop)| format!("The native squad exchange stopped at {stop}.");
    if !menu::player::exchange(&mut next.world, from, to).map_err(report)? {
        return Err("The player could not be moved.".into());
    }
    menu::squad::leave(&mut next.world).map_err(report)?;
    let updated = World::new(next.world.to_save_bytes(), world.league.clone())?;
    Ok((updated, next))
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

#[cfg(not(target_arch = "wasm32"))]
fn reply(value: &Value) -> Result<(), String> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value).map_err(|error| error.to_string())?;
    writeln!(out)
        .and_then(|_| out.flush())
        .map_err(|error| error.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Load,
    New,
    Archive,
}

fn run(
    exe: Arc<Exe>,
    league: League,
    save: Vec<u8>,
    substitutions: SubstitutionRules,
    mode: Mode,
    clocks: [(u8, u8); 2],
    commit: impl Fn(&World) -> Result<(), String>,
) -> Result<(), String> {
    if mode == Mode::Archive {
        let archived = World::new(save, league)?;
        return reply(&json!({"history": viewer::archive(&archived, &exe)?}));
    }
    let mut world = if mode == Mode::New {
        let Some(world) = setup::create(league, Arc::clone(&exe), clocks)? else {
            return Ok(());
        };
        commit(&world)?;
        world
    } else {
        World::new(save, league)?
    };
    let (first, second) = world.humans();
    if !matches!(world.manager_slot(), 1 | 2) || (first != 0 && second != 0) {
        return Err("Choose a single-manager One-Nil 96 save.".into());
    }
    if world.managed_club() > CLUBS {
        return Err("The save has an invalid club number.".into());
    }
    // Validate the week inputs before reporting that the file is open.
    let mut machine = Machine::load(
        Arc::clone(&exe),
        world.league.clone(),
        world.save_bytes().to_vec(),
    )?;
    let mut result = None;
    reply(&json!({"state": dashboard(&world, &machine, &exe), "result": result}))?;
    loop {
        let command = match read_command() {
            Ok(Some(command)) => command,
            Ok(None) => break,
            Err(error) => {
                reply(&json!({"error": error}))?;
                continue;
            }
        };
        let completed_week = matches!(command, Command::Play { .. } | Command::Watch { .. });
        let change = match command {
            Command::Play { decisions } | Command::Watch { decisions } => {
                let interaction = Arc::new(Interaction::default());
                let presenter = matches!(command, Command::Watch { .. }).then(|| {
                    Arc::new(Watched {
                        interaction: Arc::clone(&interaction),
                        exe: Arc::clone(&exe),
                        recorder: Default::default(),
                    }) as Arc<dyn MatchPresentation>
                });
                let answerer = decisions
                    .then(|| decisions::answerer(Arc::clone(&exe), Arc::clone(&interaction)));
                let played = play_browser_week(
                    &world,
                    Arc::clone(&exe),
                    &machine,
                    substitutions,
                    presenter,
                    answerer,
                );
                if interaction.cancelled() {
                    reply(&json!({"cancelled": true}))?;
                    continue;
                }
                played
            }
            Command::Respond { .. } => Err("There is no active week.".into()),
            Command::Create { .. } => Err("There is no active setup.".into()),
            Command::Market => {
                reply(&json!({"market": transfers::catalogue(&world, &machine, &exe)}))?;
                continue;
            }
            Command::Recruitment => {
                match club::recruitment(&world, &machine, &exe) {
                    Ok(catalogue) => reply(&json!({"recruitment": catalogue}))?,
                    Err(error) => reply(&json!({"error": error}))?,
                }
                continue;
            }
            Command::ScoutSearch => {
                match directory::search(&machine) {
                    Ok(ids) => {
                        reply(&json!({"scout_search": transfers::players(&world, &exe, ids)}))?
                    }
                    Err(error) => reply(&json!({"error": error}))?,
                }
                continue;
            }
            Command::Jobs => {
                reply(&json!({"jobs": directory::clubs(&world)}))?;
                continue;
            }
            Command::ApplyJob { club } => {
                let interaction = Interaction::default();
                match directory::apply(&world, &machine, &interaction, club) {
                    Ok(Some((next, candidate))) => Ok((next, candidate, None)),
                    Ok(None) => {
                        reply(&json!({"cancelled": true}))?;
                        continue;
                    }
                    Err(error) => Err(error),
                }
            }
            Command::Bid { kind, player } => {
                let interaction = Interaction::default();
                match transfers::bid(
                    &world,
                    &machine,
                    Arc::clone(&exe),
                    &interaction,
                    kind,
                    player,
                ) {
                    Ok(Some((next, candidate))) => Ok((next, candidate, None)),
                    Ok(None) => {
                        reply(&json!({"cancelled": true}))?;
                        continue;
                    }
                    Err(error) => Err(error),
                }
            }
            Command::Manage { edit } => management::apply(&world, &machine, edit)
                .map(|(next, candidate)| (next, candidate, None)),
            Command::SquadAction { slot, operation } => {
                let interaction = Interaction::default();
                match squad_actions::run(
                    &world,
                    &machine,
                    Arc::clone(&exe),
                    &interaction,
                    slot,
                    operation,
                ) {
                    Ok(Some((next, candidate))) => Ok((next, candidate, None)),
                    Ok(None) => {
                        reply(&json!({"cancelled": true}))?;
                        continue;
                    }
                    Err(error) => Err(error),
                }
            }
            Command::Swap { from, to } => exchange(&world, &machine, from, to)
                .map(|(next, candidate)| (next, candidate, None)),
        };
        match change.and_then(|(next, candidate, season)| {
            commit(&next)?;
            Ok((next, candidate, season))
        }) {
            Ok((next, candidate, season)) => {
                if completed_week {
                    result = last_result(&world, &next);
                }
                world = next;
                machine = candidate;
                let mut snapshot =
                    json!({"state": dashboard(&world, &machine, &exe), "result": result});
                if let Some(season) = season {
                    snapshot["archive"] = json!({"name": season.name, "bytes": season.bytes});
                }
                reply(&snapshot)?;
            }
            Err(error) => {
                let error = if error.contains("0AB9:D29E (a refused line-up asks the player)")
                    || error.contains("O8 (no eligible player in slots 11-19)")
                {
                    "The starting lineup was refused. Adjust the squad and try again.".into()
                } else {
                    error
                };
                // A failed week after a prompt ends only the candidate.
                reply(&json!({"failed": error}))?;
            }
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (root, rules, mode) = match args.as_slice() {
        [root, rules] => (root, rules, Mode::Load),
        [root, rules, mode] if mode == "new" => (root, rules, Mode::New),
        [root, rules, mode] if mode == "archive" => (root, rules, Mode::Archive),
        _ => return Err("Expected a career directory and substitution rules.".into()),
    };
    let substitutions = match rules.to_str() {
        Some("expanded") => SubstitutionRules::Expanded,
        Some("original") => SubstitutionRules::Original,
        _ => return Err("Unknown substitution rules.".into()),
    };
    let root = PathBuf::from(root);
    let save_path = root.join("career.1-0");
    let start = || {
        let exe = Arc::new(Exe::load(root.join("1-0.EXE"))?);
        let league = League::load(root.join("league.dat"))?;
        let save = if mode == Mode::New {
            Vec::new()
        } else {
            std::fs::read(&save_path).map_err(|error| error.to_string())?
        };
        let (start, new_game) = onenil_desktop::new_game::clocks();
        run(
            exe,
            league,
            save,
            substitutions,
            mode,
            [start, new_game],
            |world| onenil_desktop::week::write_world_save(world, &save_path),
        )
    };
    if let Err(error) = start() {
        reply(&json!({"error": error}))?;
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
