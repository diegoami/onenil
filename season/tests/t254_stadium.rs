//! T254: the stadium work (`2DB9`) and the purchase (`2B43`), archaeology F490 and F643. Made-up worlds, no original byte;
//! the rule itself is compared with the original's routines by `tools/diff/T254.py`.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::week::{
    blank_world, finance,
    stadium::{self, Left, Offer},
};

const CLUB: usize = 7;

/// One manager at `CLUB`, a ground of `ground` thousand seats, `funds` in the bank and no overdraft facility.
fn world(ground: u8, funds: i32) -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::State, 4, 1);
    w.set_u8(Region::HumanClubs, 0, CLUB as u8);
    w.set_u8(Region::D9e6, CLUB - 1, ground);
    w.set_i32(Region::Managers, 0x52, funds);
    w
}

fn weeks(w: &GuestWorld) -> u16 {
    w.u16(Region::Managers, 2)
}

#[test]
fn a_purchase_writes_the_record_and_is_counted_down_to_the_seats() {
    let mut w = world(40, 5_000_000);
    let Offer::Buy { most } = stadium::offer(&w, 1) else {
        panic!("{:?}", stadium::offer(&w, 1));
    };
    assert!(most >= 3, "{most}");
    assert!(!stadium::buy(&mut w, 1, 0));
    assert!(!stadium::buy(&mut w, 1, most + 1));
    assert!(stadium::buy(&mut w, 1, 3));
    let long = |at| w.i32(Region::Managers, at);
    assert_eq!(w.u16(Region::Managers, 0), 3);
    assert_eq!(weeks(&w), stadium::WEEKS);
    assert_eq!(long(0x52), 3_500_000);
    assert_eq!((long(0x46), long(0x5A)), (1_500_000, 1_500_000));
    assert!(!stadium::buy(&mut w, 1, 1), "one work at a time");
    for left in (1..stadium::WEEKS).rev() {
        assert_eq!(stadium::leave(&mut w, 1), Left::Running(left));
        assert_eq!(w.u8(Region::D9e6, CLUB - 1), 40);
    }
    assert_eq!(stadium::leave(&mut w, 1), Left::Finished);
    assert_eq!(w.u8(Region::D9e6, CLUB - 1), 43);
    assert_eq!((w.u16(Region::Managers, 0), weeks(&w)), (0, 0));
    assert_eq!(stadium::leave(&mut w, 1), Left::Idle);
}

#[test]
fn the_offers_refusals_and_a_manager_without_a_club() {
    assert_eq!(stadium::offer(&world(150, 90_000_000), 1), Offer::Full);
    let poor = world(40, stadium::PRICE);
    let facility = finance::overdraft_facility(&poor, CLUB);
    let at_the_limit = world(40, stadium::PRICE - facility);
    assert_eq!(stadium::offer(&at_the_limit, 1), Offer::NoMoney);
    let above = world(40, stadium::PRICE - facility + 1);
    assert_eq!(stadium::offer(&above, 1), Offer::Buy { most: 1 });
    let mut none = world(40, 90_000_000);
    none.set_u8(Region::HumanClubs, 0, 0);
    none.set_u16(Region::Managers, 2, 5);
    assert_eq!(stadium::offer(&none, 1), Offer::NoClub);
    assert_eq!(stadium::leave(&mut none, 1), Left::NoClub);
    assert_eq!(weeks(&none), 5);
}

/// The weekly finance pass shows each manager's statement, so it counts a week off (`06E8:0891`).
#[test]
fn the_weekly_statement_counts_the_work_down() {
    let mut w = world(40, 5_000_000);
    w.set_u16(Region::Managers, 0, 20);
    w.set_u16(Region::Managers, 2, 2);
    let tables = finance::diff_tables();
    let mut rng = onenil_season::guest_rng();
    for (left, ground) in [(1, 40), (0, 60), (0, 60)] {
        finance::run_with(&mut w, &mut rng, &tables, &mut |_, _, _| Ok(())).unwrap();
        assert_eq!((weeks(&w), w.u8(Region::D9e6, CLUB - 1)), (left, ground));
    }
}
