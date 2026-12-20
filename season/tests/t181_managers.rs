//! T181: the debt test (`1B55:36B5`, F204, F208). Synthetic funds and overdrafts: no original byte.
//! The board (`01EF:29CE`), the job offers (`01EF:3A66`) and the forced sale (`1B55:378A`) have no finding: they stay unported.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::finance::overdraft_facility;
use onenil_season::week::managers::{balance, over_the_facility, run};
use onenil_season::{Inputs, Unported};

/// club 1's value: the chairman's rating 100, rank 100, place 10: x = 0xB1 - 100 + 0x10 - 10 = 83, (100 + 83) / 2 = 91, x 10,000
/// = 910,000, so the overdraft facility is 1,820,000.
fn world() -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u16(Region::Clubs62, 0x30, 1);
    w.set_u8(Region::Dcc8, 4 + 2, 100);
    w.set_u8(Region::Clubs62, 0x33, 100);
    w.set_u8(Region::Clubs62, 0x36, 10);
    w
}

fn funds(w: &mut GuestWorld, v: i32) {
    w.set_i32(Region::Managers, 0x52, v);
}

#[test]
fn the_facility_is_twice_the_club_value() {
    assert_eq!(overdraft_facility(&world(), 1), 1_820_000);
}

/// [confirmed: F204] the debt is over the limit when it is negative and its size is above the facility; equal is not over.
#[test]
fn the_debt_test_on_funds_and_the_facility() {
    for (v, over) in [
        (452_000, false),
        (0, false),
        (-1, false),
        (-1_820_000, false),
        (-1_820_001, true),
        (-5_000_000, true),
        (i32::MIN, true),
    ] {
        let mut w = world();
        funds(&mut w, v);
        assert_eq!(over_the_facility(&w, 1), over, "funds {v}");
    }
}

/// [confirmed: F208 item 4, `1B55:3673`] the balance counts the pending purchases and contracts against, the pending sales for.
#[test]
fn the_balance_counts_the_pending_postings() {
    let mut w = world();
    funds(&mut w, -1_000_000);
    w.set_i32(Region::Managers, 0x32, 500_000); // pending bought
    w.set_i32(Region::Managers, 0x3A, 400_000); // pending contracts
    w.set_i32(Region::Managers, 0x2A, 50_000); // pending sold
    assert_eq!(balance(&w, 1), -1_850_000);
    assert!(over_the_facility(&w, 1));
    w.set_i32(Region::Managers, 0x2A, 80_000);
    assert_eq!(balance(&w, 1), -1_820_000);
    assert!(!over_the_facility(&w, 1));
}

/// [confirmed: F208 item 4] a manager without a club is never over.
#[test]
fn a_manager_without_a_club_is_not_in_debt() {
    let mut w = world();
    funds(&mut w, -9_000_000);
    w.set_u8(Region::HumanClubs, 0, 0);
    assert!(!over_the_facility(&w, 1));
}

/// [confirmed: week.md item 8] the step asks it per human manager; over the limit the forced sale (unread: A3) is where it stops.
#[test]
fn the_step_stops_at_the_forced_sale() {
    let mut w = world();
    funds(&mut w, 452_000);
    assert_eq!(run(&mut w, &mut guest_rng(), &Inputs::default()), Ok(()));
    funds(&mut w, -3_000_000);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("1B55:378A"))
    );
    w.set_u8(Region::State, 3, 0);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Ok(()),
        "no managers, no test"
    );
}
