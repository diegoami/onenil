//! [designed: T257] What the main menu's screens do to the world, as calls (`docs/season/T257.md`). The screens themselves,
//! their questions and their keys, are the window's.
pub mod bid;
pub mod job;
pub mod market;
pub mod player;
pub mod scout;
pub mod settings;
pub mod squad;
pub mod staff;
pub mod watch;
pub mod youth;

use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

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

/// The differential's made-up tables: offset, length, and `(i * step + i / 7) % modulus + plus`.
const DIFF_SPANS: [(usize, usize, usize, usize, usize); 12] = [
    // the smallest squad a club of a level sells from
    (0xA262, 16, 3, 20, 0),
    // the board's expectation by level
    (0x101C, 8, 3, 7, 1),
    // the name classes, a count first (21 in the original)
    (0x12E2, 1, 1, 1, 21),
    (0x0D9A, 1, 1, 1, 4),
    (0x0D9B, 4, 3, 13, 1),
    (0x0DA6, 196, 5, 17, 3),
    (0x130A, 8, 3, 5, 1),
    (0x12BA, 3, 1, 3, 0),
    (0x129E, 42, 1, 2, 0),
    (0x12CE, 2, 3, 40, 20),
    (0x12E3, 21, 11, 200, 0),
    (0x1312, 7, 5, 30, 10),
];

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
    // the squad sort reads no table, but its squad loader wants an executable's data segment; the youth hire reads these,
    // made up here and in `tools/diff/T257.py` alike
    let spans: Vec<(usize, Vec<u8>)> = DIFF_SPANS
        .iter()
        .map(|&(at, len, step, modulus, plus)| {
            let bytes = (0..len)
                .map(|i| ((i * step + i / 7) % modulus + plus) as u8)
                .collect();
            (at, bytes)
        })
        .collect();
    let mut spans: Vec<(usize, &[u8])> = spans.iter().map(|(at, b)| (*at, b.as_slice())).collect();
    // the scout's tables, made up here and in `tools/diff/T257.py` alike: the age bands, the price rows (their last long
    // shares its bytes with the other manager's numbers) and the pair's steps
    spans.push((0x1E4, &[18, 21, 24, 27, 30, 33, 255, 0]));
    let prices: Vec<u8> = [
        0i32,
        1_000,
        10_000,
        50_000,
        200_000,
        1_000_000,
        5_000_000,
        10_000_000,
        100_000_000,
        0x1005_0102,
    ]
    .iter()
    .flat_map(|v| v.to_le_bytes())
    .collect();
    spans.push((0x1EC, &prices));
    spans.push((0xA338, &[2, 0xFE]));
    // the staff pool's windows (`DS:0272`), for the job's replacement draw
    let windows: Vec<u8> = [1u16, 201, 401, 601, 801]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    spans.push((0x0272, &windows));
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&spans));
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
        Region::D936,
        Region::Clubs174,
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
            // the keys step the code once: a later round starts with the terms as left (F582)
            let mut step = Some(step);
            let done = player::contract_of(&mut w, &mut rng, &t, id, &mut |offer| {
                (!leave).then(|| {
                    let mut answer = offer.clone();
                    answer.offered = offer.offered.wrapping_add(step.take().unwrap_or(0));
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
        // the youth hire: the game's country, the screen's line, the trial period, the seed
        7 => {
            let game = next()? as u8;
            let (line, period) = (next()? as u8, next()? as u8);
            rng.set_seed(w.image_mut(), next()? as u16);
            w.set_u8(Region::HeaderByte, 0, game);
            let t = youth::Tables::from_world(&w)?;
            let outcome = match youth::hire(&mut w, &mut rng, &t, line, period).ok()? {
                youth::Youth::Nothing => 20,
                youth::Youth::FullSquad => 21,
                youth::Youth::TooMany => 22,
                youth::Youth::Hired(_) => 23,
            };
            let sums: Vec<String> = regions
                .iter()
                .take(8)
                .map(|&r| fnv(w.region(r)).to_string())
                .collect();
            let seed = rng.seed(w.image());
            let nationality = fnv(w.league_region(LeagueRegion::PlayerBlockB));
            return Some(format!("{outcome} {} {seed} {nationality}", sums.join(" ")));
        }
        // the job application: the club, the answer, the seed
        8 => {
            let (target, accept) = (next()? as u8, next()? != 0);
            rng.set_seed(w.image_mut(), next()? as u16);
            let outcome = match job::apply_with(&mut w, &mut rng, target, accept, false).ok()? {
                job::Application::NotInterested => 30,
                job::Application::Declined => 31,
                job::Application::Taken => 32,
            };
            let sums: Vec<String> = regions
                .iter()
                .take(9)
                .map(|&r| fnv(w.region(r)).to_string())
                .collect();
            let clubs = w.region(Region::HumanClubs);
            let seed = rng.seed(w.image());
            return Some(format!(
                "{outcome} {} {} {} {seed}",
                sums.join(" "),
                clubs[0],
                clubs[1]
            ));
        }
        // the watch mark: the club; the answer is the clubs' checksum
        9 => {
            watch::toggle(&mut w, next()? as u8);
            return Some(fnv(w.region(Region::Clubs62)).to_string());
        }
        // the configuration box: the row
        10 => {
            settings::toggle(&mut w, next()? as u8);
            return Some(fnv(w.region(Region::State)).to_string());
        }
        // the bid: the player, the keys that move the bid, the seed; then the gates, the price's draws and Return
        11 => {
            let pid = next()? as usize;
            let keys = (0..next()?)
                .map(|_| next().map(|k| k as usize))
                .collect::<Option<Vec<_>>>()?;
            rng.set_seed(w.image_mut(), next()? as u16);
            if let Some(gate) = bid::gate(&w, pid).ok()? {
                return Some(format!("{} {}", 40 + gate as u8, rng.seed(w.image())));
            }
            let t = crate::transfers::diff_tables();
            let wt = crate::week::finance::diff_tables();
            let words = (0..257u32)
                .map(|i| (i + i * i / 7).min(19_000) as u16)
                .collect();
            let t = crate::transfers::Tables { words, ..t };
            let screen = bid::open(&mut w, &mut rng, &t, pid)?;
            let offered = keys
                .iter()
                .fold(screen.bid, |b, &k| crate::transfers::step_bid(&t, b, k));
            let seed = rng.seed(w.image());
            let nt = crate::week::new_players::Tables {
                term: [0; 5],
                age_base: [0; 2],
                rating_base: [0; 2],
                zero_age_base: [0; 2],
                position_divisor: [0; 14],
                names: [0; 22],
                quota: [0; 8],
                rows: vec![],
                slot_column: [0; 21],
            };
            // the contract screen is left at once: only whether it opened is compared
            let outcome = bid::confirm(
                &mut w,
                &mut rng,
                &wt,
                &nt,
                pid,
                screen,
                offered,
                &mut |_| None,
            )
            .ok()?;
            return Some(match outcome {
                bid::Bid::Overruled => format!("1 {seed}"),
                bid::Bid::Refused => format!("2 {seed}"),
                _ => format!("3 {offered} {seed}"),
            });
        }
        // the scout's walk: the table order (`DS:D7D5`), the countries, then the list
        12 => {
            for place in 0..176 {
                w.set_u8(Region::TableOrder, place, next()? as u8);
            }
            w.set_u8(Region::HeaderByte, 0, next()? as u8);
            for _ in 0..next()? {
                let id = next()? as usize;
                w.set_nationality(id, next()? as u8);
            }
            let t = crate::transfers::diff_tables();
            let words = (0..257u32)
                .map(|i| (i + i * i / 7).min(19_000) as u16)
                .collect();
            let t = crate::transfers::Tables { words, ..t };
            let list = scout::search(&w, &t).ok()?.unwrap_or_default();
            let bytes: Vec<u8> = list.iter().flat_map(|id| id.to_le_bytes()).collect();
            return Some(format!("{} {}", list.len(), fnv(&bytes)));
        }
        // the conditions screen: Return on the cell
        13 => {
            let cell = next()? as usize;
            if scout::open(&mut w) {
                scout::toggle(&mut w, cell).ok()?;
            }
            return Some(fnv(w.region(Region::State)).to_string());
        }
        // the market's list of one half: the table order, then the list
        14 => {
            for place in 0..176 {
                w.set_u8(Region::TableOrder, place, next()? as u8);
            }
            let list = market::list(&w, next()? as u8);
            let bytes: Vec<u8> = list.iter().flat_map(|id| id.to_le_bytes()).collect();
            return Some(format!("{} {}", list.len(), fnv(&bytes)));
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
