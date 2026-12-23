//! T240: the machine, the data segment after boot and load (archaeology F160 §1, F03, F167).
//! Synthetic images only; the comparison with the original is `tools/machine_check.py`.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{LeagueRegion, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::{Machine, DS_INIT, DS_SIZE, SEED_AT};
use onenil_season::{guest_rng, Inputs};
use std::sync::Arc;

fn files() -> (Arc<Exe>, League, Vec<u8>) {
    // a synthetic executable: its initialised segment is a pattern, with the cells a test reads
    let exe = Exe::synthetic(&[(0x1234, &[7, 8]), (0x0020, &[1]), (0xA51C, &[0xEE, 0xEE])]);
    let mut save: Vec<u8> = (0..SAVE_SIZE).map(|i| (i % 253) as u8 ^ 0x66).collect();
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data: Vec<u8> = (0..16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2)
        .map(|i| (i % 251) as u8 ^ 0x55)
        .collect();
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    (Arc::new(exe), League::new(data).unwrap(), save)
}

fn machine() -> Machine {
    let (exe, league, save) = files();
    Machine::load(exe, league, save).unwrap()
}

#[test]
fn the_segment_is_the_exe_then_the_league_then_the_save() {
    let m = machine();
    // 1. the executable's initialised data
    assert_eq!(m.u8(0x1234), 7);
    assert_eq!(m.u16(0x1234), 0x0807);
    assert_eq!(m.u8(0x0020), 1);
    // beyond the initialised part nothing is written by the boot path (it is listed, not ported)
    assert_eq!(m.u8(DS_INIT + 0x100), 0);
    // 2. the league blocks that live in the segment
    for (at, block) in [
        (0xD790, LeagueRegion::PoolSize),
        (0xDCE6, LeagueRegion::DivisionNames),
        (0xD886, LeagueRegion::ClubBlockC),
        (0xDA96, LeagueRegion::ClubBlock528),
    ] {
        let want = m.world.league_region(block);
        let got: Vec<u8> = (0..want.len()).map(|i| m.u8(at + i)).collect();
        assert_eq!(&got[..], want, "league block at DS:{at:04X}");
    }
    // 3. the save overlays what the league holds in the same place: R33 (the league's R08 is the 0x55 pattern)
    let table = m.world.region(Region::TableOrder).to_vec();
    let got: Vec<u8> = (0..176).map(|i| m.u8(0xD7D6 + i)).collect();
    assert_eq!(got, table);
    assert_ne!(
        got[..],
        m.world.league().bytes()[3110..3110 + 176],
        "the save's R33 wins over the league's R08"
    );
    // the other direct blocks, read through
    assert_eq!(m.u8(0xDCD8), 9);
    assert_eq!(m.u16(0xDCDA), 1995);
    assert_eq!(m.u8(0xDCBA), m.world.u8(Region::HumanClubs, 0));
    assert_eq!(m.u8(0xDCE0), m.world.u8(Region::Dce0, 0));
    // the RNG seed word is the save's R38, not the executable's 0xEEEE
    assert_eq!(m.u16(SEED_AT), m.world.u16(Region::Seed, 0));
    assert_ne!(m.u16(SEED_AT), 0xEEEE);
}

#[test]
fn a_league_file_cut_short_is_refused_not_a_panic() {
    let (exe, league, save) = files();
    // cut inside R16, a block the load copies into the segment
    let n = 40usize;
    let cut = league.bytes()[..16_299 + n + 1 + 7_844 + 3_921 * 2 + 100].to_vec();
    let refused = Machine::load(exe, League::new(cut).unwrap(), save);
    assert_eq!(refused.unwrap_err(), "the league file is cut short");
}

#[test]
fn a_block_of_the_segment_is_read_and_written_through_the_world() {
    let mut m = machine();
    m.set_u8(0xDCD8, 25);
    m.set_u16(SEED_AT, 0xABCD);
    m.set_u8(0xD7D6 + 5, 77);
    assert_eq!(m.world.u8(Region::HeaderByte, 0), 25);
    assert_eq!(m.world.u16(Region::Seed, 0), 0xABCD);
    assert_eq!(m.world.u8(Region::TableOrder, 5), 77);
    // so the save the world writes carries them: the world stays the one authority
    let out = m.world.to_save_bytes();
    assert_eq!(out[0], 25);
    assert_eq!(
        &out[Region::Seed.offset()..Region::Seed.offset() + 2],
        &0xABCDu16.to_le_bytes()
    );
    // a cell outside the blocks is the machine's own
    m.set_u16(0xE000, 0x1234);
    assert_eq!(m.u16(0xE000), 0x1234);
    assert_eq!(
        m.world.to_save_bytes(),
        out,
        "a cell of the segment is not part of the save"
    );
}

#[test]
fn the_whole_segment_composes_64k() {
    let m = machine();
    let image = m.ds_image();
    assert_eq!(image.len(), DS_SIZE);
    assert_eq!(image[0x1234], 7);
    assert_eq!(image[0xDCD8], 9);
    assert_eq!(image[0xFFFF], 0);
}

#[test]
fn the_machine_is_carried_across_two_weeks() {
    let (exe, league, save) = files();
    let mut m = Machine::load(exe, league, save).unwrap();
    m.set_u8(0x0020, 6); // a cell of the segment a week leaves for the next
    m.set_u8(0xDCD8, 9);
    let week0 = m.world.u8(Region::State, 0);
    let mut rng = guest_rng();
    // the pipeline stops at the first step not ported yet, after step 1 has run (the schedule is not in the
    // synthetic executable: 0xEE is no league week, so step 1 does not clear)
    for _ in 0..2 {
        let _ = m.advance(&mut rng, &Inputs::default());
    }
    assert_eq!(
        m.world.u8(Region::State, 0),
        week0.wrapping_add(2),
        "two weeks' step 1"
    );
    assert_eq!(m.u8(0x0020), 6, "the segment is carried");
    assert_eq!(m.u8(0xDCD8), 9);
}

#[test]
fn an_executable_without_the_initialised_segment_is_refused() {
    let (_, league, save) = files();
    let short = Arc::new(Exe::from_image(vec![0; 100]));
    assert!(Machine::load(short, league, save).is_err());
}
