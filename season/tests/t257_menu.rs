//! T257: the menu's actions as calls on the world (`docs/season/T257.md`). Made-up worlds, no original byte; the rules are
//! compared with the original's routines by `tools/diff/T257.py`.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::menu::{
    self, bid, job, player, scout, settings, squad, squad::Release, staff, watch, youth,
};
use onenil_season::week::{blank_world, finance::diff_tables};
use std::sync::Arc;

const CLUB: usize = 7;

/// One manager at `CLUB`; players 100 + k in the squad's place k, their position k, the goalkeeper in place 1.
fn world() -> GuestWorld {
    let mut w = blank_world().with_exe(Arc::new(Exe::synthetic(&[])));
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::State, 4, 1);
    w.set_u8(Region::HumanClubs, 0, CLUB as u8);
    for k in 1..=15usize {
        let id = 100 + k;
        word(&mut w, 2 * (k - 1), id as u16);
        w.set_u8(Region::Players8, 8 * id, CLUB as u8);
        w.set_u8(Region::Players8, 8 * id + 6, k.min(14) as u8);
    }
    w.set_u8(Region::Clubs62, at(0x32), 15);
    w.set_i32(Region::Managers, 0x52, 5_000_000);
    w
}
fn at(field: usize) -> usize {
    62 * (CLUB - 1) + field
}
fn word(w: &mut GuestWorld, field: usize, value: u16) {
    w.set_u16(Region::Clubs62, at(field), value);
}
fn squad_word(w: &GuestWorld, place: usize) -> u16 {
    w.u16(Region::Clubs62, at(2 * (place - 1)))
}

/// Opening the squad screen closes a hole in the eleven and writes the sentinel; leaving it recounts.
#[test]
fn a_visit_orders_the_eleven_and_recounts() {
    let mut w = world();
    word(&mut w, 2, 0); // place 2 is empty
    squad::enter(&mut w).unwrap();
    assert_eq!(squad_word(&w, 2), 103);
    assert_eq!(squad_word(&w, 11), 0, "the hole ends the eleven");
    assert_eq!(w.u8(Region::Clubs62, at(0x32)), 15, "stale until the exit");
    squad::leave(&mut w).unwrap();
    assert_eq!(w.u8(Region::Clubs62, at(0x32)), 14);
    assert_eq!(w.u8(Region::Players8, 6), 14, "record 0's byte +6");
}

#[test]
fn a_release_pays_off_and_empties_the_place() {
    let mut w = world();
    let t = diff_tables();
    let id = 115;
    w.set_u8(Region::Players15, 15 * id + 9, 100);
    w.set_u8(Region::Players15, 15 * id + 0xC, 10);
    let cost = i32::from(t.wage(100)) * 10;
    assert_eq!(squad::release_cost(&w, &t, 15), Release::Costs(cost));
    assert_eq!(squad::release(&mut w, &t, 15), Release::Released(cost));
    assert_eq!(w.i32(Region::Managers, 0x3A), cost);
    assert_eq!(squad_word(&w, 15), 0);
    assert_eq!(w.u8(Region::Players8, 8 * id), 0);
    assert_eq!(w.u8(Region::Players15, 15 * id + 0xC), 0);
    assert_eq!(w.u8(Region::Clubs62, at(0x32)), 14);
    assert_eq!(squad::release(&mut w, &t, 15), Release::Nobody);
}

#[test]
fn a_trialist_and_a_chairman_stop_a_release() {
    let mut w = world();
    let t = diff_tables();
    w.set_u8(Region::Players15, 15 * 115 + 0xD, 3);
    let before = w.clone();
    assert_eq!(squad::release(&mut w, &t, 15), Release::Trialist);
    assert_eq!(w.image(), before.image());
    w.set_u8(Region::Players15, 15 * 114 + 9, 100);
    w.set_u8(Region::Players15, 15 * 114 + 0xC, 10);
    w.set_i32(Region::Managers, 0x52, -10_000_000);
    let before = w.clone();
    assert_eq!(squad::release(&mut w, &t, 14), Release::Refused);
    assert_eq!(w.image(), before.image(), "a refusal leaves nothing behind");
}

/// A member of staff: the entry's team, previous team, level and role.
fn member(w: &mut GuestWorld, id: usize, team: u8, level: u8, role: u8) {
    for (k, v) in [team, 0, level, role].into_iter().enumerate() {
        w.set_u8(Region::Dcc8, 4 * id + k, v);
    }
}
const HELD: usize = 3 * 2 + 0x28 - 6; // the club's staff words start at +0x28; role 0's

#[test]
fn an_unemployed_hire_replaces_the_holder_for_nothing_and_a_sack_empties_the_role() {
    let mut w = world();
    let t = diff_tables();
    member(&mut w, 10, CLUB as u8, 20, 0);
    member(&mut w, 11, 0, 50, 0);
    word(&mut w, HELD, 10);
    let mut rng = onenil_season::guest_rng();
    assert!(!staff::is_own(&w, 11) && staff::is_own(&w, 10));
    assert_eq!(staff::sack(&mut w, 11), staff::Staff::Nobody);
    let seed = rng.seed(w.image());
    assert_eq!(
        staff::hire(&mut w, &mut rng, &t, 11),
        Some(staff::Staff::Hired)
    );
    assert_eq!(rng.seed(w.image()), seed, "no draw: no team lost anybody");
    assert_eq!(w.u16(Region::Clubs62, at(HELD)), 11);
    assert_eq!(
        (w.u8(Region::Dcc8, 4 * 10), w.u8(Region::Dcc8, 4 * 10 + 1)),
        (0, CLUB as u8)
    );
    assert_eq!(w.i32(Region::Managers, 0x3A), 0, "unemployed: no bonus");
    assert!(!staff::would_join(&w, 10), "not the one just sacked");
    assert_eq!(staff::sack(&mut w, 11), staff::Staff::Sacked);
    assert_eq!(w.u16(Region::Clubs62, at(HELD)), 0);
}

#[test]
fn nothing_without_a_club() {
    let mut w = world();
    w.set_u8(Region::HumanClubs, 0, 0);
    assert_eq!(menu::turn(&w), None);
    let before = w.clone();
    squad::enter(&mut w).unwrap();
    squad::leave(&mut w).unwrap();
    assert_eq!(squad::release(&mut w, &diff_tables(), 1), Release::Nobody);
    assert_eq!(w.image(), before.image());
}

/// Player 100 + k's records: age, role and the club's position.
fn role(w: &GuestWorld, id: usize) -> u8 {
    w.u8(Region::Players8, 8 * id + 6)
}

#[test]
fn exchange_reposition_and_back() {
    let mut w = world();
    squad::enter(&mut w).unwrap();
    // an empty place may be the target; the eleven is sorted again, so the hole ends it
    assert!(!player::exchange(&mut w, 18, 3).unwrap());
    assert!(player::exchange(&mut w, 3, 18).unwrap());
    assert_eq!((squad_word(&w, 18), squad_word(&w, 11)), (103, 0));
    // a role steps through 0 to 13, not a goalkeeper's
    let id = 105;
    w.set_u8(Region::Players8, 8 * id + 1, 25);
    w.set_u8(Region::Players8, 8 * id + 7, 5);
    w.set_u8(Region::Players8, 8 * id + 6, 13);
    let row = (1..=20).find(|&r| squad_word(&w, r) == id as u16).unwrap();
    assert!(player::reposition(&mut w, row, true));
    assert_eq!(role(&w, id), 0);
    assert!(player::reposition(&mut w, row, false));
    assert_eq!(role(&w, id), 13);
    assert!(player::club_position(&mut w, row));
    assert_eq!(role(&w, id), 5);
    w.set_u8(Region::Players8, 8 * id + 1, 17);
    w.set_u8(Region::Players8, 8 * id + 6, 9);
    assert!(!player::club_position(&mut w, row), "not under 18");
    assert!(!player::reposition(&mut w, 1, true), "the goalkeeper");
}

#[test]
fn the_market_mark_and_the_tactics() {
    let mut w = world();
    let id = 105;
    let row = 5;
    w.set_u8(Region::Players8, 8 * id + 1, 17);
    assert_eq!(player::sell(&mut w, row), player::Sell::Youth);
    assert_eq!(player::off_market(&mut w, row), player::OffMarket::Nothing);
    w.set_u8(Region::Players8, 8 * id + 1, 25);
    assert_eq!(player::sell(&mut w, row), player::Sell::Listed);
    assert_eq!(player::sell(&mut w, row), player::Sell::Nothing);
    assert_eq!(player::off_market(&mut w, row), player::OffMarket::Contract);
    w.set_u8(Region::Players15, 15 * id + 0xC, 2);
    assert_eq!(player::off_market(&mut w, row), player::OffMarket::Off);
    assert_eq!(w.u8(Region::Players15, 15 * id + 0xD), 0);
    // the team's tactic 2 flips; the player's own goes off, on, and back to the team's
    assert!(player::team_tactic(&mut w, 2));
    assert_eq!(w.u8(Region::Clubs62, at(0x39)), 2);
    let own = |w: &GuestWorld| w.u8(Region::Players15, 15 * id + 0xA);
    w.set_u8(Region::Players15, 15 * id + 0xA, 0b10);
    for expected in [0b10_0000, 0b10_0010, 0b10] {
        assert!(player::own_tactic(&mut w, row, 2));
        assert_eq!(own(&w), expected);
    }
    assert!(!player::own_tactic(&mut w, row, 5));
    assert!(!player::team_tactic(&mut w, 9));
}

/// Opening the contract screen draws; leaving it signs nothing; taking what stands signs or is refused for every round.
#[test]
fn a_new_contract_draws_on_opening_and_not_under_eighteen() {
    let mut w = world();
    let t = diff_tables();
    let id = 105;
    let mut rng = onenil_season::guest_rng();
    w.set_u8(Region::Players8, 8 * id + 1, 17);
    let seed = rng.seed(w.image());
    let young = player::contract(&mut w, &mut rng, &t, 5, &mut |_| unreachable!("no screen"));
    assert_eq!(young, Ok(player::Contract::Youth));
    assert_eq!(rng.seed(w.image()), seed);
    w.set_u8(Region::Players8, 8 * id + 1, 25);
    w.set_u8(Region::Players8, 8 * id + 2, 30);
    w.set_u8(Region::Players8, 8 * id + 4, 100);
    let before = w.clone();
    let left = player::contract(&mut w, &mut rng, &t, 5, &mut |_| None);
    assert_eq!(left, Ok(player::Contract::Unsigned));
    assert_ne!(rng.seed(w.image()), seed);
    assert_eq!(
        w.region(Region::Players15),
        before.region(Region::Players15)
    );
    // twice the wage demanded is accepted: the weeks, the code and the fee to the pending contracts
    let mut fee = 0;
    let signed = player::contract(&mut w, &mut rng, &t, 5, &mut |offer| {
        let mut answer = offer.clone();
        answer.offered = 200;
        answer.clause = true;
        fee = answer.fee;
        Some(answer)
    });
    assert_eq!(signed, Ok(player::Contract::Signed));
    assert_eq!(w.u8(Region::Players15, 15 * id + 9), 200);
    assert_eq!(w.i32(Region::Managers, 0x3A), fee);
}

#[test]
fn a_full_squad_and_a_crowd_of_trialists_stop_a_youth_hire() {
    let mut w = world();
    assert_eq!(youth::refused(&w), None);
    for k in 1..=11usize {
        w.set_u8(Region::Players15, 15 * (100 + k) + 0xD, 3);
    }
    assert_eq!(youth::refused(&w), Some(youth::Youth::TooMany));
    for k in 0..20usize {
        word(&mut w, 2 * k, 101);
        w.set_u16(Region::State, 0x28 + 0x30 + 2 * k, 101);
    }
    assert_eq!(youth::refused(&w), Some(youth::Youth::FullSquad));
}

/// A club above the applicant says no and nothing changes; the club that offered takes the manager without a test.
#[test]
fn an_application_is_refused_or_needs_an_answer() {
    let mut w = world();
    let mut rng = onenil_season::guest_rng();
    w.set_u16(Region::State, 3 + 2, 50);
    w.set_u8(Region::Dcc8, 4 * 50 + 2, 10);
    let before = w.clone();
    let club = 20;
    assert_eq!(
        job::apply(&mut w, &mut rng, club, true),
        Ok(job::Application::NotInterested)
    );
    assert_eq!(w.image(), before.image());
    w.set_u8(Region::State, 0x18 + 1, club);
    assert_eq!(job::interested(&w, club), Ok(true));
    assert_eq!(
        job::apply(&mut w, &mut rng, club, false),
        Ok(job::Application::Declined)
    );
    assert_eq!(w.u8(Region::HumanClubs, 0), CLUB as u8);
}

#[test]
fn the_watch_mark_toggles_both_clubs_and_not_a_humans() {
    let mut w = world();
    let (club, opponent) = (20u8, 30u8);
    let entry = 174 * (usize::from(club) - 1) + 1;
    w.set_u8(Region::Clubs174, entry, opponent);
    let mark = |w: &GuestWorld, c: u8| w.u8(Region::Clubs62, 62 * (usize::from(c) - 1) + 0x3A);
    assert!(watch::toggle(&mut w, club));
    assert_eq!((mark(&w, club), mark(&w, opponent)), (1, 1));
    assert!(watch::toggle(&mut w, club));
    assert_eq!((mark(&w, club), mark(&w, opponent)), (0, 0));
    w.set_u8(Region::Clubs174, entry, CLUB as u8);
    assert!(!watch::toggle(&mut w, club), "a human's game");
}

#[test]
fn each_setting_toggles_its_byte_and_continue_none() {
    let mut w = world();
    let bytes = |w: &GuestWorld| w.region(Region::State)[0xF2..=0xF6].to_vec();
    w.set_u8(Region::State, 0xF4, 7);
    for row in 1..=6 {
        settings::toggle(&mut w, row);
    }
    assert_eq!(bytes(&w), [1, 1, 0, 1, 1]);
}

#[test]
fn a_bid_is_gated_by_the_full_squad_the_chairman_and_a_small_club() {
    let mut w = world().with_exe(Arc::new(Exe::synthetic(&[(0xA262, &[19])])));
    let pid = 500;
    w.set_u8(Region::Players8, 8 * pid, 30);
    w.set_u8(Region::Clubs62, 62 * 29 + 0x32, 18);
    assert_eq!(bid::gate(&w, pid), Ok(Some(bid::Gate::Unwilling)));
    w.set_u8(Region::Clubs62, 62 * 29 + 0x32, 19);
    assert_eq!(bid::gate(&w, pid), Ok(None));
    for k in 16..=20usize {
        word(&mut w, 2 * (k - 1), (100 + k) as u16);
    }
    for s in 1..=2usize {
        w.set_u16(Region::State, 0x28 + 0x30 + 2 * (s - 1), 120 + s as u16);
    }
    for id in 101..=122usize {
        w.set_u8(Region::Players8, 8 * id + 1, 20);
        w.set_u8(Region::Players15, 15 * id + 0xC, 1);
    }
    // the chairman's rating 0: 22 players are enough
    assert_eq!(bid::gate(&w, pid), Ok(Some(bid::Gate::Chairman)));
    for s in 3..=20usize {
        w.set_u16(Region::State, 0x28 + 0x30 + 2 * (s - 1), 120 + s as u16);
    }
    assert_eq!(bid::gate(&w, pid), Ok(Some(bid::Gate::Full)));
}

#[test]
fn the_scout_needs_a_scout_and_a_first_flag_left_off_sets_another() {
    // made-up pair steps (`DS:A338`): odd cells step -2, even cells +2
    let mut w = world().with_exe(Arc::new(Exe::synthetic(&[(0xA338, &[0xFE, 2])])));
    assert!(!scout::open(&mut w), "no scout");
    w.set_u16(Region::Clubs62, at(0x2E), 5);
    assert!(scout::open(&mut w));
    let k = |w: &GuestWorld, cell: usize| w.u8(Region::State, 0x83 + 37 + cell - 1);
    scout::toggle(&mut w, 30).unwrap();
    assert_eq!((k(&w, 30), k(&w, 32)), (1, 0), "the first flag on: no rule");
    scout::toggle(&mut w, 30).unwrap();
    assert_eq!(
        (k(&w, 30), k(&w, 32)),
        (0, 1),
        "off: the stepped cell is set"
    );
    scout::toggle(&mut w, 1).unwrap();
    scout::toggle(&mut w, 1).unwrap();
    assert_eq!(k(&w, 1), 0, "other flags have no rule");
}
