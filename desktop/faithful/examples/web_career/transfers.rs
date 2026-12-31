//! [derived: T202, T257] Use the desktop's bid and contract session for browser transfers.
use super::{
    decisions::{contract_actions, key},
    session::Interaction,
};
use onenil_campaign::{
    exe::Exe,
    world::{World, CLUBS, PLAYERS},
};
use onenil_desktop::{
    market_screen::{MarketScreen, Mode, DOMESTIC, FOREIGN, SCOUT},
    original_screen::grouped,
    player_panel::{position_name, View},
};
use onenil_season::{machine::Machine, menu::market};
use serde_json::{json, Value};
use std::sync::Arc;

pub(super) fn players(world: &World, exe: &Exe, ids: Vec<u16>) -> Vec<Value> {
    ids.into_iter()
        .filter_map(|id| {
            if !(1..PLAYERS).contains(&id) {
                return None;
            }
            let club = world.club_of(id);
            let role = world.current_position(id);
            let position = (role < 14).then(|| position_name(exe, role)).flatten();
            Some(json!({
                "id": id, "name": world.label(id),
                "club": (1..=CLUBS).contains(&club).then(|| world.club_name(club)),
                "age": world.age(id),
                "position": position.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
            }))
        })
        .collect()
}

pub(super) fn catalogue(world: &World, machine: &Machine, exe: &Exe) -> Value {
    let list = |kind| players(world, exe, market::list(&machine.world, kind));
    json!({ "domestic": list(DOMESTIC), "foreign": list(FOREIGN) })
}

const ACK: &[(&str, &str)] = &[("continue", "Continue")];
const BID: &[(&str, &str)] = &[
    ("down", "Lower bid"),
    ("up", "Raise bid"),
    ("end", "Lower by larger step"),
    ("home", "Raise by larger step"),
    ("enter", "Submit bid"),
    ("escape", "Withdraw bid"),
];

pub(super) fn bid(
    world: &World,
    machine: &Machine,
    exe: Arc<Exe>,
    interaction: &Interaction,
    kind: u8,
    id: u16,
) -> Result<Option<(World, Machine)>, String> {
    let list = match kind {
        DOMESTIC | FOREIGN => market::list(&machine.world, kind),
        SCOUT => super::directory::search(machine)?,
        _ => Vec::new(),
    };
    if !(1..PLAYERS).contains(&id) || !list.contains(&id) {
        return Err("Choose a player on the current transfer list.".into());
    }
    let mut screen = MarketScreen::bid_on(machine.clone(), exe, id, View::Details)?;
    while screen.mode != Mode::List {
        let (title, lines, actions) = match screen.mode {
            Mode::Bid => {
                let mut lines = vec![
                    world.label(id),
                    format!("Your offer {}", grouped(screen.offer().unwrap_or_default())),
                ];
                if screen.bid_refused() {
                    lines.push("The club refused this offer.".into());
                }
                ("Transfer bid", lines, BID)
            }
            Mode::Contract => {
                let dialog = screen
                    .contract_dialog()
                    .ok_or("The native contract is missing.")?;
                (
                    "Transfer contract",
                    dialog.lines(),
                    contract_actions(dialog),
                )
            }
            Mode::End { agreed } => (
                "Transfer decision",
                vec![if agreed {
                    "The player signed."
                } else {
                    "The transfer ended without a contract."
                }
                .into()],
                ACK,
            ),
            _ => ("Transfer notice", vec![screen.message.clone()], ACK),
        };
        let rows: Vec<_> = lines
            .into_iter()
            .map(|line| {
                let selected = line.starts_with('>');
                json!([line.trim_start_matches('>').trim_start(), selected])
            })
            .collect();
        let Some(choice) = interaction.ask(
            json!({
                "kind": "decision", "title": title, "rows": rows, "cancel_label": "Cancel transfer",
            }),
            actions,
        ) else {
            return Ok(None);
        };
        screen.key(key(&choice))?;
    }
    let updated = World::new(screen.machine.world.to_save_bytes(), world.league.clone())?;
    Ok(Some((updated, screen.machine)))
}
