//! T174: the per-team set-up loop `0AB9:1539` (F328, F374, F370) on a synthetic machine: the leadership word (`4EBF`, F212), a human club whose pick cannot play is renewed by `B6BD` (F357), and
//! the leadership bonus added to the eleven entries' byte `+0x12`.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::team_setup::{leadership, setup};
use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    Machine::load(
        Arc::new(Exe::synthetic(&[])),
        League::new(data).unwrap(),
        save,
    )
    .unwrap()
}

#[test]
fn leadership_is_the_remainder_by_eight_halved_below_the_age_21() {
    let mut m = machine();
    // p8[3] = 16, p8[5] = 0: remainder 0; p8[3] = 13, p8[5] = 0: remainder 5, halved (age 20) = 2, not halved (age 21) = 5; a negative remainder is a large word
    for (id, a3, a5, age) in [
        (1u16, 16u8, 0u8, 20u8),
        (2, 13, 0, 20),
        (3, 13, 0, 21),
        (4, 10, 13, 21),
    ] {
        m.world
            .set_u8(Region::Players8, 8 * usize::from(id) + 3, a3);
        m.world
            .set_u8(Region::Players8, 8 * usize::from(id) + 5, a5);
        m.world
            .set_u8(Region::Players8, 8 * usize::from(id) + 1, age);
    }
    assert_eq!(leadership(&m.world, 1), 0);
    assert_eq!(leadership(&m.world, 2), 2);
    assert_eq!(leadership(&m.world, 3), 5);
    assert_eq!(leadership(&m.world, 4), 0xFFFD);
}

#[test]
fn a_human_pick_that_cannot_play_is_renewed_by_the_club_picker() {
    // F357: `B6BD(t, 1)` with no key pending: the pick (id 0) cannot play, so `13B8` gives the best available, who is in the eleven, and the answer is his squad word
    let mut m = machine();
    m.world.set_u8(Region::HumanClubs, 0, 3);
    for (club, id) in [(3usize, 5u16), (9, 6)] {
        m.world.set_u16(Region::Clubs62, 62 * (club - 1), id);
        m.world
            .set_u8(Region::Players15, 15 * usize::from(id) + 8, 100);
        m.world
            .set_u8(Region::Players8, 8 * usize::from(id) + 1, 25);
    }
    let mut ds = m.ds_image();
    ds[0xD6E4] = 3;
    ds[0xD6E6] = 9;
    ds[0x0D18] = 1;
    setup(&m.world, &mut ds).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(u16::from_le_bytes([ds[0xCF5E], ds[0xCF5F]]), 5);
}

#[test]
fn the_leadership_bonus_goes_to_the_eleven_entries() {
    let mut m = machine();
    m.world.set_u8(Region::HumanClubs, 0, 3);
    m.world.set_u8(Region::HumanClubs, 1, 9);
    // the pick: id 5 (available: fitness 100), leadership 5 -> +10 on byte +0x12
    m.world.set_u8(Region::Players15, 15 * 5 + 8, 100);
    m.world.set_u8(Region::Players8, 8 * 5 + 3, 13);
    m.world.set_u8(Region::Players8, 8 * 5 + 1, 25);
    let mut ds = m.ds_image();
    ds[0xD6E4] = 3;
    ds[0xD6E6] = 9;
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    ds[0x0D18] = 0;
    ds[0xCF5E] = 5;
    ds[0xCF68] = 5;
    for i in 1..=22usize {
        ds[0xCCEF + 25 * i + 0x12] = 1;
    }
    setup(&m.world, &mut ds).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(ds[0xCCEF + 25 * 12 + 0x12], 11);
    assert_eq!(ds[0xCCEF + 25 + 0x12], 11);
}
