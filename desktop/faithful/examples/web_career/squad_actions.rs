//! [derived: T260] Drive the desktop's squad dialogs from the browser.
use super::{
    decisions::{contract_actions, key, lines_to_rows},
    management::player_at,
    session::Interaction,
};
use onenil_campaign::{
    exe::Exe,
    world::{World, PLAYERS},
};
use onenil_desktop::{
    controller::Key,
    squad_screen::{List, Mode, SquadScreen},
};
use onenil_season::{machine::Machine, menu::squad::OWN};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Action {
    Renew,
    Release,
}

const ACK: &[(&str, &str)] = &[("continue", "Continue")];
const CONFIRM: &[(&str, &str)] = &[("yes", "Yes"), ("no", "No")];

pub(super) fn run(
    world: &World,
    machine: &Machine,
    exe: Arc<Exe>,
    interaction: &Interaction,
    slot: usize,
    action: Action,
) -> Result<Option<(World, Machine)>, String> {
    let id = player_at(world, slot)
        .filter(|id| (1..PLAYERS).contains(id))
        .ok_or("Choose a player in the current squad.")?;
    let mut squad = SquadScreen::open(machine.clone(), exe)?;
    squad.list = if slot > OWN { List::Own } else { List::Club };
    // [derived: F462] Opening the native screen orders the first eleven. Find
    // the player again so the browser's selection survives that ordering.
    squad.cursor = (1..=20)
        .find(|&row| squad.player_at(row) == usize::from(id))
        .ok_or("The selected player is no longer in this list.")?;
    let (label, cancel, command) = match action {
        Action::Renew => ("Squad contract", "Cancel negotiation", 'n'),
        Action::Release => ("Squad release", "Cancel release", 'f'),
    };
    squad.key(Key::Char(command))?;
    while squad.mode != Mode::List {
        let (lines, actions) = match squad.mode {
            Mode::Contract => {
                let dialog = &squad
                    .contract
                    .as_ref()
                    .ok_or("The native contract is missing.")?
                    .dialog;
                (dialog.lines(), contract_actions(dialog))
            }
            Mode::Release(_) | Mode::PayOff(_) => (vec![squad.message.clone()], CONFIRM),
            Mode::End { agreed } => (
                vec![if agreed {
                    "The player signed the new contract."
                } else {
                    "The negotiations ended without agreement."
                }
                .into()],
                ACK,
            ),
            Mode::Notice | Mode::Answered { .. } => (vec![squad.message.clone()], ACK),
            _ => return Err("The native squad dialog reached a different menu.".into()),
        };
        let Some(choice) = interaction.ask(json!({
            "kind": "decision", "title": label, "rows": lines_to_rows(lines), "cancel_label": cancel,
        }), actions) else {
            return Ok(None);
        };
        if choice == "no" {
            return Ok(None);
        }
        squad.key(key(&choice))?;
    }
    if matches!(action, Action::Release) && squad.player_at(squad.cursor) == usize::from(id) {
        return Ok(None);
    }
    squad.key(Key::Escape)?;
    let updated = World::new(squad.machine.world.to_save_bytes(), world.league.clone())?;
    Ok(Some((updated, squad.machine)))
}
