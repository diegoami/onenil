//! T213: the kit colours `0AB9:88DA` (F276 item 2): the three clash branches and their order, on synthetic machines (no original byte).
use onenil_campaign::exe::Exe;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::kit_colours::{kit_colours, AWAY, COLOURS, HOME, TABLE};
use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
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

/// Home club 5 with kit bytes `h`, away club 9 with `a`; the answer is `D0C8 ..= D0CB`.
fn colours(h: [u8; 3], a: [u8; 3]) -> [u8; 4] {
    let mut m = machine();
    m.set_u16(HOME, 5);
    m.set_u16(AWAY, 9);
    for (club, kit) in [(5usize, h), (9, a)] {
        for (k, b) in kit.into_iter().enumerate() {
            m.set_u8(TABLE + 3 * club + k, b);
        }
    }
    kit_colours(&mut m);
    std::array::from_fn(|k| m.u8(COLOURS + k))
}

#[test]
fn clubs_with_different_colours_keep_their_first_and_third_bytes() {
    // D0C8 := home 0, D0C9 := away 0, D0CA := home 2, D0CB := away 2
    assert_eq!(colours([1, 7, 2], [3, 8, 4]), [1, 3, 2, 4]);
}

#[test]
fn the_away_first_colour_equal_to_the_homes_gives_the_home_its_second_colour() {
    assert_eq!(colours([1, 7, 2], [1, 8, 4]), [7, 1, 2, 4]);
}

#[test]
fn else_the_away_first_colour_equal_to_the_homes_third_gives_that_its_second_colour() {
    assert_eq!(colours([1, 7, 2], [2, 8, 4]), [1, 2, 7, 4]);
    // the second test is the `else` of the first: when the first fires the third is left alone
    assert_eq!(colours([1, 7, 1], [1, 8, 4]), [7, 1, 1, 4]);
}

#[test]
fn the_third_test_runs_on_the_values_just_written() {
    // the home first colour (after the first test) equals the away second... D0CB: away byte 2 equal to D0C8 gives the away its second colour
    assert_eq!(colours([4, 7, 2], [3, 8, 4]), [4, 3, 2, 8]);
    // a clash made by the first test: home 0 = away 0, then the new D0C8 = home 1 equals away 2
    assert_eq!(colours([1, 6, 2], [1, 8, 6]), [6, 1, 2, 8]);
}
