//! [derived: T257] Scout conditions and the club directory use the saved world.
use super::session::Interaction;
use onenil_campaign::{
    exe::Exe,
    world::{World, CLUBS},
};
use onenil_desktop::{original_screen::grouped, player_panel::position_name};
use onenil_season::{
    guest_rng,
    machine::Machine,
    menu::{job, scout},
    transfers::Tables,
    Unported,
};
use serde_json::{json, Value};

pub(super) fn conditions(machine: &Machine, exe: &Exe) -> Option<Value> {
    let flags = scout::conditions(&machine.world)?;
    let long = |at| Some(i32::from_le_bytes(exe.ds(at, 4)?.try_into().ok()?));
    let price = |k: usize| {
        let start = long(0x1E8 + 4 * (k + 1))?;
        let limit = long(0x1E8 + 4 * (k + 2))?;
        Some(format!(
            "{}–{}",
            grouped(start),
            grouped(limit.saturating_sub(1))
        ))
    };
    let ages = exe.ds(0x1E4, 8)?;
    let pairs = [
        "Soft",
        "Hard",
        "Low confidence",
        "High confidence",
        "Unfit",
        "Fit",
        "Domestic nationality",
        "Foreign nationality",
    ];
    let groups = [
        ("Price", (0..8).map(price).collect::<Option<Vec<_>>>()?, 1),
        (
            "Position",
            (0..14)
                .map(|k| {
                    position_name(exe, k)
                        .map(|label| String::from_utf8_lossy(&label).trim().to_owned())
                })
                .collect::<Option<Vec<_>>>()?,
            9,
        ),
        (
            "Age",
            ages.windows(2)
                .take(6)
                .map(|pair| format!("{}–{}", pair[0], pair[1].saturating_sub(1)))
                .collect(),
            23,
        ),
        ("Characteristics", pairs.map(str::to_owned).to_vec(), 30),
    ];
    Some(json!(groups
        .into_iter()
        .map(|(name, labels, first)| {
            let entries = labels
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    let item = first + i;
                    (item, label, flags[item - 1] != 0)
                })
                .collect::<Vec<_>>();
            (name, entries)
        })
        .collect::<Vec<_>>()))
}

pub(super) fn search(machine: &Machine) -> Result<Vec<u16>, String> {
    let mut guest = machine.world.clone();
    if !scout::open(&mut guest) {
        return Err("The club does not have a scout.".into());
    }
    let prices = Tables::from_world(&guest).ok_or("The native scout tables are missing.")?;
    Ok(scout::search(&guest, &prices)
        .map_err(stopped)?
        .unwrap_or_default())
}

pub(super) fn clubs(world: &World) -> Vec<Value> {
    world
        .table_order()
        .iter()
        .copied()
        .filter(|id| (1..=CLUBS).contains(id) && *id != world.managed_club())
        .map(|club| {
            let level = world.division(club);
            let division = if level <= 5 {
                world.league.division_name(level)
            } else {
                "Foreign clubs".into()
            };
            json!({"id": club, "name": world.club_name(club), "division": division})
        })
        .collect()
}

fn stopped(Unported(place): Unported) -> String {
    format!("The native club menu stopped at {place}.")
}

pub(super) fn apply(
    world: &World,
    machine: &Machine,
    interaction: &Interaction,
    club: u8,
) -> Result<Option<(World, Machine)>, String> {
    if !(1..=CLUBS).contains(&club)
        || club == world.managed_club()
        || !world.table_order().contains(&club)
    {
        return Err("Choose another club from the directory.".into());
    }
    let interested = job::interested(&machine.world, club).map_err(stopped)?;
    let name = world.club_name(club);
    let actions: &[(&str, &str)] = if interested {
        &[("accept", "Accept job"), ("decline", "Decline")]
    } else {
        &[("continue", "Continue")]
    };
    let message = if interested {
        format!("{name} are offering you the manager’s job.")
    } else {
        format!("{name} are not interested.")
    };
    let choice = interaction.ask(
        json!({
            "kind": "decision", "title": "Job application", "cancel_label": "Cancel application",
            "rows": [[message, false]],
        }),
        actions,
    );
    if choice.as_deref() != Some("accept") {
        return Ok(None);
    }
    let mut candidate = machine.clone();
    match job::apply(&mut candidate.world, &mut guest_rng(), club, true).map_err(stopped)? {
        job::Application::Taken => {
            let updated = World::new(candidate.world.to_save_bytes(), world.league.clone())?;
            Ok(Some((updated, candidate)))
        }
        _ => Err("The club withdrew its offer.".into()),
    }
}
