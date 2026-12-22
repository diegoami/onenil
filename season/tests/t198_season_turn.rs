//! [designed: season end in the pipeline] Week 58 leads into week 0 of the next season (F523 item 8.7: the board, then `25FD`
//! and `2CD1`), on a synthetic world with no-op match hooks.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::matchday::{Fixture, Hooks};
use onenil_season::week::{advance_with, SCHEDULE_AT};
use onenil_season::{guest_rng, GameRng, Inputs, Unported};

struct NoMatches;
impl Hooks for NoMatches {
    fn prepare(&mut self, _: &mut GuestWorld, _: &Fixture, _: bool) -> Result<u8, Unported> {
        Ok(0)
    }
    fn selection(&mut self, _: &mut GuestWorld, _: u8) -> Result<(), Unported> {
        Ok(())
    }
    fn shown_match(
        &mut self,
        _: &mut GuestWorld,
        _: &mut GameRng,
        _: &Fixture,
    ) -> Result<(), Unported> {
        Ok(())
    }
    fn headless_match(
        &mut self,
        _: &mut GuestWorld,
        _: &mut GameRng,
        _: &Fixture,
    ) -> Result<(), Unported> {
        Ok(())
    }
    fn result(&mut self, _: &mut GuestWorld, _: &mut GameRng, _: &Fixture) -> Result<(), Unported> {
        Ok(())
    }
    fn league_events(&mut self, _: &mut GuestWorld, _: &mut GameRng) -> Result<(), Unported> {
        Ok(())
    }
    fn squad_pass(
        &mut self,
        _: &mut GuestWorld,
        _: &mut GameRng,
        _: u8,
        _: u8,
        _: u8,
        _: u8,
    ) -> Result<(), Unported> {
        Ok(())
    }
    fn cup_tail(
        &mut self,
        _: &mut GuestWorld,
        _: &mut GameRng,
        _: &[u8],
        _: u8,
    ) -> Result<(), Unported> {
        Ok(())
    }
}

/// [designed: T237] A synthetic data segment for the calendar scenarios, built by code from F181's rule: the 16 x 16 round
/// matrix of a sixteen-club double round robin (the circle method: club pair `{i, j}` meets in round `r`, the home leg in `r`,
/// the away leg in `r + 15`, so 30 rounds, one match per club per round), the eleven groups' offsets (16 apart), the weeks of
/// the 30 league rounds (5 ..= 34), four friendly rounds, and the block-swap starts of `1B55:3C82` (blocks of eight,
/// 16 apart). Made up, not the original's numbers: the rule is what the scenarios test.
fn synthetic_exe() -> std::sync::Arc<onenil_campaign::exe::Exe> {
    let round = |i: usize, j: usize| -> u8 {
        // 0-based clubs; the unordered round 1 ..= 15
        let r = if i == 15 {
            (2 * j) % 15
        } else if j == 15 {
            (2 * i) % 15
        } else {
            (i + j) % 15
        } as u8
            + 1;
        if i < j {
            r
        } else {
            r + 15
        }
    };
    let mut matrix = vec![0u8; 256];
    for i in 0..16 {
        for j in 0..16 {
            if i != j {
                matrix[16 * i + j] = round(i, j);
            }
        }
    }
    let offsets: Vec<u8> = (0..=11).map(|g| 16 * g.max(1) as u8 - 16).collect();
    let weeks: Vec<u8> = (0..32)
        .map(|r| if r == 0 { 0 } else { r as u8 + 4 })
        .collect();
    // the block-swap starts: x = 1 + 16 (k - 1), y = x + 8, for each of the three draws a (6 per draw)
    let xs: Vec<u8> = (0..18).map(|n| 1 + 16 * (n % 6) as u8).collect();
    let ys: Vec<u8> = xs.iter().map(|x| x + 8).collect();
    std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[
        (0x1140, &xs),
        (0x1152, &ys),
        (0x1164, &matrix),
        (0x1263, &offsets),
        (0x126F + 1, &[6, 7, 8, 9]),
        (0x89FD, &weeks),
        // the venue nibbles of a pair (F197 item 4), read by `write_pair`
        (0x113C, &[1, 2]),
        (0x113E, &[0, 2]),
        (SCHEDULE_AT + 58, &[10]),
        // the record's division starts and level codes, and the players' tables (ages, rating bases, contract terms)
        (0x035A, &[1, 17, 33, 49, 65]),
        (0xA23C, &[14, 3, 2, 12, 6, 5, 4, 0]),
        (0x1312, &[18, 18]),
        (0x12CE, &[22, 27]),
        (0x1313, &[13, 23, 33, 43, 53]),
        // the season end's ratings tables (as T195's scenarios state them)
        (0x0221, &[3; 16]),
        (0x0232, &[0; 32]),
        (0x0252, &[0; 32]),
        (0x0E69 + 9, &[100]),
        (0x021A, &[220, 200, 185, 180, 178, 178, 200]),
        (0x1088, &[40, 12, 8]),
        (0x02D8, &[32, 48, 64]),
        (0x0360, &[3, 253]),
    ]))
}

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    for c in 0..176 {
        data[2_934 + c] = if c >= 80 { 1 + (c % 25) as u8 } else { 9 };
    }
    let mut w = GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(synthetic_exe());
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
        w.set_u8(Region::Clubs62, 62 * i + 0x33, i as u8 + 1);
        w.set_u8(Region::Clubs62, 62 * i + 0x38, 10);
        for j in 0..3 {
            w.set_u8(Region::Clubs62, 62 * i + 0x3B + j, 1 + (i / 20) as u8);
        }
    }
    w.set_u8(Region::State, 0, 0x39);
    w.set_u8(Region::State, 1, 1);
    w
}

#[test]
fn week_58_leads_into_week_0_of_the_next_season() {
    let mut w = world();
    let report = advance_with(&mut w, &mut guest_rng(), &Inputs::default(), &mut NoMatches)
        .expect("week 58 runs through");
    assert_eq!(report.week, 0x3A);
    assert_eq!((w.u8(Region::State, 0), w.u8(Region::State, 1)), (0, 2));
    // the first rounds of the domestic cups are drawn for the new season
    let drawn = |week: usize, kind: u8| {
        (0..176)
            .filter(|&c| {
                let at = 174 * c + 3 * (week - 1);
                w.u8(Region::Clubs174, at) == kind && w.u8(Region::Clubs174, at + 1) != 0
            })
            .count()
    };
    assert_eq!((drawn(8, 3), drawn(23, 4)), (64, 64));
    // the next week is 1: the season goes on
    let next = advance_with(&mut w, &mut guest_rng(), &Inputs::default(), &mut NoMatches);
    assert_eq!(next.map(|r| r.week), Ok(1));
}
