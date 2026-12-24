//! T174: the substitution pass `6B2F` (F344) and the move to an available actor `1D3A` (F284 item 4).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::substitutions::{available_actor, pass};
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

/// Side 0 is slot 11 ff., side 1 slot 0 ff.; club 44 is side 1's and club 130 side 0's; the clock is 10 and every score word 0.
fn setup(m: &mut Machine) -> Vec<u8> {
    let mut ds = m.ds_image();
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    ds[0xD6E4..0xD6E8].copy_from_slice(&[130, 0, 44, 0]);
    ds[0xD6E0..0xD6E3].copy_from_slice(&[1, 1, 0]);
    ds[0xD6DD] = 0;
    ds[0x0380..0x0382].fill(0); // the event queue is empty
    ds[0x0D58] = 5; // five reserves: `0B76` counts to 16
    for (club, first) in [(130usize, 12usize), (44, 1)] {
        for k in 1..=11usize {
            m.world.set_u16(
                Region::Clubs62,
                62 * (club - 1) + 2 * (k - 1),
                (first + k - 1) as u16,
            );
        }
        m.world.set_u16(Region::Clubs62, 62 * (club - 1) + 22, 23);
    }
    m.world.set_u8(Region::Players15, 15 * 23 + 8, 100);
    // `164F` (after the substitute comes on) reads each player's club
    for (club, ids) in [(130u8, 12..=22usize), (44, 1..=11)] {
        for id in ids {
            m.world.set_u8(Region::Players8, 8 * id, club);
        }
    }
    m.world.set_u8(Region::Players8, 8 * 23, 130);
    ds[0xD6DE..0xD6E0].copy_from_slice(&[0, 0]);
    ds[0xD0AE..0xD0B0].copy_from_slice(&[10, 0]);
    ds[0xD146..0xD146 + 80].fill(0);
    for index in 1..=22usize {
        ds[0xCCEF + 25 * index + 0xE..0xCCEF + 25 * index + 0x10]
            .copy_from_slice(&(index as u16).to_le_bytes());
        ds[0xCCEF + 25 * index + 7] = index as u8;
        m.world.set_u8(Region::Players15, 15 * index + 8, 100);
        m.world.set_u8(Region::Players15, 15 * index + 0xB, 0);
    }
    m.world.set_u8(Region::HumanClubs, 0, 0);
    m.world.set_u8(Region::HumanClubs, 1, 0);
    ds
}

#[test]
fn a_computer_side_substitutes_only_inside_the_clock_window_and_with_a_substitution_left() {
    let mut m = machine();
    let mut ds = setup(&mut m);
    // a computer side substitutes: the substitute is chosen and comes on (`AEB8`), and one substitution is used
    let before = ds[0xD6E1];
    assert_eq!(pass(&mut m.world, &mut ds), Ok(()));
    assert!(ds[0xD6E1] < before, "a substitution of side 1 is used");
    for clock in [0u8, 1, 0x23] {
        ds[0xD0AE] = clock;
        assert_eq!(pass(&mut m.world, &mut ds), Ok(()), "clock {clock}");
    }
    ds[0xD0AE] = 10;
    ds[0xD6E0..0xD6E2].copy_from_slice(&[0, 0]);
    assert_eq!(pass(&mut m.world, &mut ds), Ok(()), "none left");
}

#[test]
fn a_human_side_opens_the_notice_only_with_offers_open() {
    let mut m = machine();
    let mut ds = setup(&mut m);
    m.world.set_u8(Region::HumanClubs, 0, 130);
    m.world.set_u8(Region::HumanClubs, 1, 44);
    assert_eq!(pass(&mut m.world, &mut ds), Ok(()));
    ds[0xD6E2] = 1;
    ds[0xDE8A] = 0;
    // both sides' players can play: the notice passes (`DE8A` := 1, no key waiting) and no team screen opens
    assert_eq!(pass(&mut m.world, &mut ds), Ok(()));
    assert_eq!((ds[0xDE8A], ds[0xD0BA]), (1, 0));
    // the player the notice asks about cannot play: `D5D6(1)` opens (this world shows no third panel view, so it stops there)
    m.world.set_u8(Region::Players15, 15 * 12 + 8, 0);
    assert_eq!(
        pass(&mut m.world, &mut ds),
        Err(onenil_season::Unported("1B55:345A (no panel view)"))
    );
}

#[test]
fn an_unavailable_actor_gives_way_to_the_next_of_its_side_in_a_circle() {
    let mut m = machine();
    let mut ds = setup(&mut m);
    // the actor 11 is below 12: side 1 (`1CD6`), base 0, places 2 ..= 11: past 11 comes 2, which cannot play either
    ds[0xD09F] = 11;
    for index in [11usize, 2] {
        m.world.set_u8(Region::Players15, 15 * index + 8, 0);
    }
    assert_eq!(available_actor(&m.world, &mut ds), Ok(()));
    assert_eq!(ds[0xD09F], 3);
}
