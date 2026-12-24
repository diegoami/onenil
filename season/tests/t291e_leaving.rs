//! A human manager leaves their club (`01EF:291E`, F280, F255, F331), on a synthetic world and synthetic tables.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::ask::{self, Question};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::leave::leaving;
use std::sync::{Arc, Mutex};

/// Level 0: squad size 18, the role row 1 ... 13 (keeper first), the extra slots' offsets 2; the pool of staff kind 0 from
/// entry 1; the players' tables (ages, rating bases, terms).
fn exe() -> Exe {
    let row: Vec<u8> = (0..14u8).map(|i| if i <= 1 { 0 } else { 3 }).collect();
    Exe::synthetic(&[
        (0x93F7, &[4]),
        (0x9404, &row),
        (0xA262, &[18]),
        (0x0D84 + 14, &[2; 7]),
        (0x0272, &[1, 0, 201, 0, 145, 1, 89, 2, 33, 3]),
        (0x1312, &[18, 18]),
        (0x12CE, &[22, 27]),
        (0x1313, &[13, 23, 33, 43, 53]),
        (0x12E3, &[1; 21]),
    ])
}

/// Manager 1 (staff entry 5) holds club 1 with three players in the squad and one in the second list.
fn world() -> GuestWorld {
    let mut w = blank_world().with_exe(Arc::new(exe()));
    w.set_u8(Region::State, 3, 1);
    w.set_u16(Region::State, 5, 5);
    w.set_u8(Region::HumanClubs, 0, 1);
    for (k, id) in [1u16, 2, 3].into_iter().enumerate() {
        w.set_u16(Region::Clubs62, 2 * k, id);
    }
    w.set_u16(Region::State, 0x28 + 0x30, 4);
    w.set_u8(Region::Clubs62, 0x32, 4);
    w.set_u8(Region::Clubs62, 0x3A, 1);
    for j in 0..3 {
        w.set_u8(Region::Clubs62, 0x3B + j, 10 + j as u8);
    }
    for id in 1..=4usize {
        w.set_u8(Region::Players8, 8 * id, 1);
        w.set_u8(Region::Players8, 8 * id + 1, 25);
        w.set_u8(Region::Players8, 8 * id + 7, if id == 1 { 0 } else { 3 });
        w.set_u8(Region::Players15, 15 * id + 0xC, 20);
        w.set_u8(Region::Players15, 15 * id + 0xD, 2);
    }
    w.set_u8(Region::Dcc8, 4 * 5, 1);
    w
}

/// [confirmed: F280 item 4, F255 item 7, F331] the squad is filled to the level's size (the second list's player moved in, the
/// listed marks cleared), the manager is sacked and another entry hired, and nobody holds the club.
#[test]
fn the_manager_leaves_and_the_club_is_rebuilt() {
    let mut w = world();
    leaving(&mut w, &mut guest_rng(), 1).unwrap();
    assert_eq!(w.u8(Region::HumanClubs, 0), 0);
    assert_eq!(w.u8(Region::Clubs62, 0x3A), 0);
    assert_eq!(w.u8(Region::Clubs62, 0x39), 4);
    assert_eq!(w.u8(Region::Clubs62, 0x32), 18);
    let squad: Vec<u16> = (0..20).map(|k| w.u16(Region::Clubs62, 2 * k)).collect();
    assert!(squad[..18].iter().all(|&id| id != 0), "{squad:?}");
    assert!(squad.contains(&4), "the second list's player joins");
    assert_eq!(w.u16(Region::State, 0x28 + 0x30), 0);
    assert!(squad[..18]
        .iter()
        .all(|&id| w.u8(Region::Players15, 15 * usize::from(id) + 0xD) != 2));
    // the sacked manager's entry is out of the club, another holds it
    assert_eq!(w.u8(Region::Dcc8, 4 * 5), 0);
    let held = usize::from(w.u16(Region::Clubs62, 0x28));
    assert!(held != 5 && held != 0, "{held}");
    assert_eq!(w.u8(Region::Dcc8, 4 * held), 1);
}

/// [confirmed: F625] the leaving screen is a stop, shown before anything changes.
#[test]
fn the_leaving_screen_stops_the_week_first() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    let mut w = world();
    ask::with(
        move |question, world| {
            let club = world.u8(Region::HumanClubs, 0);
            log.lock().unwrap().push((question.clone(), club));
            question.headless()
        },
        || leaving(&mut w, &mut guest_rng(), 1),
    )
    .unwrap();
    assert_eq!(
        *asked.lock().unwrap(),
        [(Question::Dismissed { manager: 1 }, 1)]
    );
}
