//! [designed: T257] What the main menu's screens do to the world, as calls (`docs/season/T257.md`). The screens themselves,
//! their questions and their keys, are the window's.
pub mod player;
pub mod squad;
pub mod staff;

use onenil_campaign::guest::{GuestWorld, Region};

/// The manager whose turn it is (`game[4]`, 1 or 2) and his or her club; `None` without a club, when the original's rows
/// that need one do nothing (F623).
pub fn turn(world: &GuestWorld) -> Option<(usize, u8)> {
    let m = usize::from(world.u8(Region::State, 4));
    if !(1..=2).contains(&m) {
        return None;
    }
    let club = world.u8(Region::HumanClubs, m - 1);
    (club != 0).then_some((m, club))
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The rule differential's entry (`tools/diff_rules.py`, `tools/diff/T257.py`, which says what the payloads hold). The
/// answer is the action's outcome, a checksum of each block it may write and the seed.
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace().map(|t| t.parse::<i64>().ok());
    let mut next = || it.next().flatten();
    // the squad sort reads no table, but its squad loader wants an executable's data segment
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[]));
    let mut w = crate::week::blank_world().with_exe(exe);
    let mut rng = crate::guest_rng();
    let kind = next()?;
    let (m, club, other) = (next()? as usize, next()? as u8, next()? as u8);
    w.set_u8(Region::State, 3, 2);
    w.set_u8(Region::State, 4, m as u8);
    w.set_u8(Region::HumanClubs, m - 1, club);
    w.set_u8(Region::HumanClubs, 2 - m, other);
    let regions = [
        Region::State,
        Region::Players8,
        Region::Players15,
        Region::Clubs62,
        Region::Managers,
        Region::Clubs46,
        Region::Dcc8,
        Region::Initials,
    ];
    for _ in 0..next()? {
        let (region, at, value) = (next()? as usize, next()? as usize, next()? as u8);
        w.set_u8(regions[region], at, value);
    }
    let outcome = match kind {
        // release: the row and the paying club's facility
        0 => {
            let (row, facility) = (next()? as usize, next()? as i32);
            let t = crate::week::finance::diff_tables();
            match squad::release_with(&mut w, &t, row, Some(facility)) {
                squad::Release::Nobody => 0,
                squad::Release::Trialist => 1,
                squad::Release::Refused => 2,
                squad::Release::Released(_) => 3,
                squad::Release::Costs(_) => return None,
            }
        }
        // the staff: the member, the two clubs' ranks (`265B`), the pool's first entries, the seed
        1 => {
            let id = next()? as usize;
            let (own, theirs) = (next()? as i16, next()? as i16);
            let mut pool = crate::week::awards::Tables {
                slot_base: [0; 4],
                windows: [0; 5],
            };
            for window in pool.windows.iter_mut() {
                *window = next()? as u16;
            }
            rng.set_seed(w.image_mut(), next()? as u16);
            let t = crate::week::finance::diff_tables();
            if staff::is_own(&w, id) {
                staff::sack(&mut w, id);
                4
            } else {
                let join = staff::would_join_by(&w, id, |c| if c == club { own } else { theirs });
                match staff::hire_with(&mut w, &mut rng, &t, &pool, id, join) {
                    staff::Staff::Nobody => 0,
                    staff::Staff::NotInterested => 1,
                    staff::Staff::Hired => 3,
                    staff::Staff::Sacked => return None,
                }
            }
        }
        // the squad screen, opened and left
        2 => {
            squad::enter(&mut w).ok()?;
            squad::leave(&mut w).ok()?;
            5
        }
        // the squad screen with one action: the action, two numbers
        3 => {
            let (action, a, b) = (next()?, next()? as usize, next()? as usize);
            squad::enter(&mut w).ok()?;
            let _done: bool = match action {
                0 => player::exchange(&mut w, a, b).ok()?,
                1 => player::reposition(&mut w, a, b != 0),
                2 => player::club_position(&mut w, a),
                3 => player::sell(&mut w, a) == player::Sell::Listed,
                4 => {
                    // `1B55:36B5` (checked by T181) with the facility given
                    let balance = i64::from(crate::week::managers::balance(&w, m));
                    let in_debt = balance < 0 && -balance > b as i64;
                    let off = player::off_market_with(&mut w, a, in_debt);
                    // the contract screen it opens draws as it opens; the script leaves it at once
                    if off == player::OffMarket::Contract {
                        let t = crate::week::finance::diff_tables();
                        player::contract(&mut w, &mut rng, &t, a, &mut |_| None).ok()?;
                    }
                    off == player::OffMarket::Off
                }
                5 => player::own_tactic(&mut w, a, b as u8),
                _ => return None,
            };
            squad::leave(&mut w).ok()?;
            6
        }
        // the team's tactics from the main menu: the row
        4 => {
            player::team_tactic(&mut w, next()? as u8);
            7
        }
        // the staff list: the kind and the entry before its group
        5 => {
            let (kind, base) = (next()? as usize, next()? as u16);
            let list = staff::list_with(&w, kind, base);
            let bytes: Vec<u8> = list.iter().flat_map(|w| w.to_le_bytes()).collect();
            return Some(format!("8 {} {}", list.len(), fnv(&bytes)));
        }
        // the contract screen: the player, what is added to the wage offered, whether it is left at once, the seed
        6 => {
            let (id, step) = (next()? as usize, next()? as u8);
            let leave = next()? != 0;
            rng.set_seed(w.image_mut(), next()? as u16);
            let t = crate::week::finance::diff_tables();
            let done = player::contract_of(&mut w, &mut rng, &t, id, &mut |offer| {
                (!leave).then(|| {
                    let mut answer = offer.clone();
                    answer.offered = offer.offered.wrapping_add(step);
                    answer
                })
            })
            .ok()?;
            match done {
                player::Contract::Nothing => 0,
                player::Contract::Youth => 9,
                player::Contract::Signed => 10,
                player::Contract::Unsigned => 11,
            }
        }
        _ => return None,
    };
    let sums: Vec<String> = regions[..7]
        .iter()
        .map(|&r| fnv(w.region(r)).to_string())
        .collect();
    let seed = rng.seed(w.image());
    Some(format!("{outcome} {} {seed}", sums.join(" ")))
}
