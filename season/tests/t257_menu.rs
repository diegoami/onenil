//! T257: the menu's actions as calls on the world (`docs/season/T257.md`). Made-up worlds, no original byte; the rules are
//! compared with the original's routines by `tools/diff/T257.py`.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
};
use onenil_season::menu::{self, squad, squad::Release, staff};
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
