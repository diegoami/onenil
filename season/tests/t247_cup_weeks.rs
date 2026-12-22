//! T247: the cup and European weeks in the week's pipeline (`01EF:4D08`), on synthetic worlds with no-op match hooks: the
//! friendly pairing `1B55:3D6D` (F387), `4ACD`'s cup branch and the step order (F523 item 8).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::week::matchday::{Fixture, Hooks};
use onenil_season::week::{advance_with, blank_world, european::European, SCHEDULE_AT};
use onenil_season::{guest_rng, GameRng, Inputs, Unported};
use std::sync::Arc;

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

/// The tables of the pairing: swap the first two 8-club blocks six times, pair the places (1, 2) of the block at offset 0
/// whatever `random(30)` draws (row 1, columns 2 ... 31 are not used), and nothing else.
fn exe(week: u8, kind: u8, draw_value: u8) -> Exe {
    let mut pairs = [0u8; 256];
    pairs[1] = draw_value;
    let firsts = [1u8; 25];
    let seconds = [9u8; 25];
    Exe::synthetic(&[
        (SCHEDULE_AT + usize::from(week), &[kind]),
        (0x113C, &[1, 2]),
        (0x113E, &[0, 2]),
        (0x1139 + 7, &firsts[7..]),
        (0x114B + 7, &seconds[7..]),
        (0x1153 + 17, &pairs),
        (0x1264, &[0; 11]),
        (0x108A, &[0; 20]),
    ])
}

/// Every club in the list, ranked as listed, and a win for every club in the week before `week` is played.
fn world(week: u8, kind: u8, draw_value: u8) -> GuestWorld {
    let mut w = blank_world().with_exe(Arc::new(exe(week, kind, draw_value)));
    w.set_u8(Region::State, 0, week - 1);
    for c in 1..=176usize {
        w.set_u8(Region::TableOrder, c - 1, c as u8);
        w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x33, c as u8);
        w.set_u8(Region::Clubs58, 58 * (c - 1) + usize::from(week) - 1, 0x01);
        let at = 174 * (c - 1) + 3 * (usize::from(week) - 1);
        w.set_u8(Region::Clubs174, at, kind);
        w.set_u8(Region::Clubs174, at + 1, (c % 176 + 1) as u8);
    }
    w
}

/// Done-when 1: a week of each kind 3, 4 and 5, before and after its draw page changes (`4ACD`: weeks 14, 29 and 20),
/// runs all its steps.
#[test]
fn a_week_of_each_cup_kind_runs_without_a_stop() {
    for (week, kind) in [(8u8, 3u8), (14, 3), (23, 4), (35, 4), (10, 5), (27, 5)] {
        let mut w = world(week, kind, 0);
        let report = advance_with(&mut w, &mut guest_rng(), &Inputs::default(), &mut NoMatches);
        assert_eq!(report.map(|r| r.week), Ok(week), "week {week}");
    }
}

/// F523 item 8: the round's draw (and its friendlies) comes after `4ACD` and before the finance step, and a European round
/// only in a week that draws no domestic cup. Week 8 draws the League Cup round of week 14 and pairs its friendlies.
#[test]
fn week_eight_draws_the_next_round_and_the_friendlies() {
    let mut w = world(8, 3, 0);
    let mut rng = guest_rng();
    rng.attach_trace();
    advance_with(&mut w, &mut rng, &Inputs::default(), &mut NoMatches).unwrap();
    let sites: Vec<String> = rng
        .take_trace()
        .unwrap()
        .into_iter()
        .map(|r| r.site)
        .collect();
    let at = |site: &str| sites.iter().position(|s| s == site);
    let (cup, swap, pair) = (at("06E8:0934"), at("1B55:3C8D"), at("1B55:3DC4"));
    assert!(swap.is_some() && pair.is_some(), "{sites:?}");
    assert!(cup.map_or(true, |c| c < swap.unwrap()) && swap < pair);
    assert_eq!(
        w.u8(Region::Clubs174, 3 * 13),
        3,
        "the round of week 14 is drawn"
    );
}

/// [confirmed: F387 item 2] the pairing writes a friendly (kind 2) for the drawn places and restores the table order; two
/// clubs of level 5 or more, a filled week or a human's club without `+0xF5` do not meet.
#[test]
fn the_friendly_pairing_writes_the_pair_and_restores_the_order() {
    let meet = |prepare: &dyn Fn(&mut GuestWorld)| {
        // every draw value 1 ... 30 is tried by the seed loop: the pair is made when `random(30)` is 7
        (0..400u16).find_map(|seed| {
            let mut w = world(14, 3, 7);
            prepare(&mut w);
            w.set_u16(Region::Seed, 0, seed);
            let order = w.region(Region::TableOrder).to_vec();
            European::new(&mut w, &mut guest_rng())
                .unwrap()
                .friendlies(15)
                .unwrap();
            assert_eq!(w.region(Region::TableOrder), &order[..]);
            (0..176)
                .any(|c| w.u8(Region::Clubs174, 174 * c + 3 * 14) == 2)
                .then_some(seed)
        })
    };
    assert!(meet(&|_| {}).is_some());
    assert!(meet(&|w| {
        for c in 0..176 {
            w.set_u8(Region::Clubs62, 62 * c + 0x37, 5);
        }
    })
    .is_none());
    assert!(meet(&|w| {
        for c in 0..176 {
            w.set_u8(Region::Clubs174, 174 * c + 3 * 14 + 1, 1);
        }
    })
    .is_none());
}
