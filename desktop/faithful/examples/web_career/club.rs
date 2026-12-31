//! [derived: T257, T260] Staff recruitment and youth trials through the native menus.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{World, CLUBS},
};
use onenil_desktop::{
    player_panel::position_name,
    staff_screen::{member_name, member_terms},
};
use onenil_season::{
    guest_rng,
    machine::Machine,
    menu::{staff, youth},
    week::finance::WageTables,
    Unported,
};
use serde_json::{json, Value};

pub(super) fn recruitment(world: &World, machine: &Machine, exe: &Exe) -> Result<Value, String> {
    let guest = &machine.world;
    let wages = WageTables::from_world(guest).ok_or("The native wage tables are missing.")?;
    let mut staff_choices = Vec::new();
    for role in 1..=3 {
        let players = staff::list(guest, role).ok_or("The native staff list is missing.")?;
        let entries = players
            .into_iter()
            .filter(|id| (1..=1_000).contains(id))
            .map(|id| {
                let at = usize::from(id);
                let club = guest.u8(Region::Dcc8, 4 * at);
                let (wage, fee) = member_terms(guest, at, &wages);
                let own = staff::is_own(guest, at);
                json!({
                    "id": id, "name": member_name(guest, at), "own": own,
                    "available": !own && staff::would_join(guest, at),
                    "club": (1..=CLUBS).contains(&club).then(|| world.club_name(club)),
                    "wage": wage, "fee": fee,
                })
            })
            .collect::<Vec<_>>();
        staff_choices.push(entries);
    }
    let youth_roles = (0..youth::LINES)
        .filter_map(|line| {
            let label = position_name(exe, line)?;
            Some((line, String::from_utf8_lossy(&label).trim().to_owned()))
        })
        .collect::<Vec<_>>();
    Ok(json!({"staff": staff_choices, "youth_roles": youth_roles}))
}

pub(super) fn edit_staff(
    machine: &mut Machine,
    role: usize,
    id: u16,
    hire: bool,
) -> Result<(), String> {
    if !(1..=3).contains(&role)
        || !(1..=1_000).contains(&id)
        || !staff::list(&machine.world, role).is_some_and(|list| list.contains(&id))
    {
        return Err("Choose a member of staff from the current list.".into());
    }
    let id = usize::from(id);
    let status = if hire {
        let wages =
            WageTables::from_world(&machine.world).ok_or("The native wage tables are missing.")?;
        staff::hire(&mut machine.world, &mut guest_rng(), &wages, id)
            .ok_or("The native staff tables are missing.")?
    } else {
        staff::sack(&mut machine.world, id)
    };
    match status {
        staff::Staff::Hired | staff::Staff::Sacked => Ok(()),
        staff::Staff::NotInterested => {
            Err("This member of staff is not interested in joining.".into())
        }
        staff::Staff::Nobody => Err("That staff change is unavailable.".into()),
    }
}

pub(super) fn trial(machine: &mut Machine, line: u8, period: u8) -> Result<(), String> {
    let tables =
        youth::Tables::from_world(&machine.world).ok_or("The native youth tables are missing.")?;
    match youth::hire(&mut machine.world, &mut guest_rng(), &tables, line, period)
        .map_err(|Unported(place)| format!("The native youth trial stopped at {place}."))?
    {
        youth::Youth::Hired(_) => Ok(()),
        youth::Youth::FullSquad => Err("The squad is full.".into()),
        youth::Youth::TooMany => Err("The chairman refused another trialist.".into()),
        youth::Youth::Nothing => Err("Choose a position and a trial of one to four weeks.".into()),
    }
}
