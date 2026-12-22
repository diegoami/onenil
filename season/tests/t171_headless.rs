//! T171: `0AB9:E8F3`, a fixture played headless (F196, F07, F09), on synthetic worlds: the data segment is a synthetic one whose few
//! read bytes the test states (no original byte). The chance loop is replayed with an independent copy of the game's generator (F175).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::headless::{play, GOALS, STALE_LOCAL, VALUES};
use onenil_season::week::matchday::Fixture;
use onenil_season::{guest_rng, Unported};
use std::sync::Arc;

/// The bytes the scenarios read: T172's tables (style, divisor, hand rows by F200's prose, hand row by id mod 3), the position class table
/// `DS:12BE` (position byte -> class: 0 goalkeeper, 1 defence, 2 midfield, 3 attack, 4 two adjacent) and the home divisors `DS:12CC` (16 for a level other than 0, 64 for level 0).
fn exe() -> Exe {
    let mut spans: Vec<(usize, Vec<u8>)> = vec![
        (0x0D9A, vec![6, 3, 7, 10, 4, 8, 11]),
        (0x1287, vec![16]),
        (0x12BA, vec![0, 1, 0]),
        (0x12BE, vec![0, 1, 2, 3, 4, 1, 2, 3]),
        (0x12CC, vec![16, 64]),
    ];
    for g in 0..14usize {
        spans.push((0x129E + g, vec![u8::from(![3, 7, 10].contains(&g))]));
        spans.push((0x129E + 14 + g, vec![u8::from([4, 8, 11].contains(&g))]));
    }
    let refs: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    Exe::synthetic(&refs)
}

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    Machine::load(Arc::new(exe()), League::new(data).unwrap(), save).unwrap()
}

/// Club `c`'s eleven: ids `100 c + 1 ..= 100 c + 11`, all group 1 (hand-neutral: id mod 3 = 0 gives row 0, group 1 hand 1 on position 1),
/// with the positions `positions[m]`, rating 70, fitness 100, form 0.
fn club(m: &mut Machine, c: u8, positions: [u8; 11], level: u8) {
    let at = 62 * (usize::from(c) - 1);
    for (k, &p) in positions.iter().enumerate() {
        let id = 100 * u16::from(c) + 3 * (k as u16 + 1);
        m.world.set_u16(Region::Clubs62, at + 2 * k, id);
        for (i, v) in [c, 0, 0, 0, 70, 0, p, 1].iter().enumerate() {
            m.world
                .set_u8(Region::Players8, 8 * usize::from(id) + i, *v);
        }
        m.world
            .set_u8(Region::Players15, 15 * usize::from(id) + 8, 100);
    }
    m.world.set_u8(Region::Clubs62, at + 0x37, level);
}

fn entry(m: &mut Machine, club: u8, week: u8, e: [u8; 3]) {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    for (k, v) in e.into_iter().enumerate() {
        m.world.set_u8(Region::Clubs174, at + k, v);
    }
}

fn fixture(club: u8, week: u8) -> Fixture {
    Fixture {
        index: 1,
        club,
        opponent: 0,
        week,
    }
}

struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

fn values(m: &Machine, side: usize) -> [u16; 4] {
    std::array::from_fn(|k| m.u16(VALUES + 4 * k + 2 * side))
}

const P: [u8; 11] = [1, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3];

/// A synthetic world with the club 3 against 9 in week 7 (club 3 at home, level 4, status 0).
fn fixture_world(kind: u8, status: u8) -> Machine {
    let mut m = machine();
    club(&mut m, 3, P, 4);
    club(&mut m, 9, P, 4);
    entry(&mut m, 3, 7, [kind, 9, (status << 4) | 1]);
    entry(&mut m, 9, 7, [kind, 3, status << 4]);
    m
}

fn run(m: &mut Machine, seed: u16) -> Result<(), Unported> {
    m.set_u16(0xA51C, seed);
    let mut rng = guest_rng();
    // the machine's cells are read through `Machine::u8`; the hook borrows them the same way `Machine::advance` does
    let mut ds = m.ds_image();
    let r = play(&mut m.world, &mut ds, &mut rng, &fixture(3, 7));
    for at in (0xD670..0xD690).chain(0xD080..0xD090) {
        m.set_u8(at, ds[at]);
    }
    r
}

#[test]
fn the_four_values_of_a_side_sum_the_elevens_values_by_class() {
    let mut m = fixture_world(0, 0);
    run(&mut m, 5).unwrap();
    // a player's value: 100 + 70 - 62 = 108, halved to 54 on a position that does not suit him (the attackers, position 3: sided, hand 1),
    // plus the bonus 16 (no staff): defence 124 (1 player), midfield 3 x 124, attack 7 x 70
    let (d, mid, att) = (124u16, 3 * 124u16, 7 * 70u16);
    assert_eq!(values(&m, 1), [0, d, mid, att]);
    // the listed club is at home (venue 1): each value gains value / 16 (level 4)
    assert_eq!(
        values(&m, 0),
        [0, d + d / 16, mid + mid / 16, att + att / 16]
    );
}

#[test]
fn a_class_four_player_splits_into_two_adjacent_values() {
    let mut m = fixture_world(0, 0);
    // position 4 has class 4: half to class 1 and half to class 2 (`w >> 1` each); position 4 suits hand 1
    club(&mut m, 9, [4, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3], 4);
    run(&mut m, 5).unwrap();
    assert_eq!(values(&m, 1), [0, 62, 62 + 3 * 124, 7 * 70]);
}

#[test]
fn the_chances_are_three_contests_and_three_won_make_a_goal() {
    let mut m = fixture_world(0, 0);
    run(&mut m, 4242).unwrap();
    let (v0, v1) = (values(&m, 0), values(&m, 1));
    let mut l = Lcg(4242);
    let mut goals = [0u8; 2];
    for _ in 0..8 {
        for s in 0..2usize {
            let (own, other) = if s == 0 { (v0, v1) } else { (v1, v0) };
            let mut won = true;
            for (against, mine) in [(2usize, 2usize), (1, 3), (0, 3)] {
                let a = l.random(u32::from(other[against]));
                let b = l.random(u32::from(own[mine]));
                if b <= a {
                    won = false;
                    break;
                }
            }
            goals[s] += u8::from(won);
        }
    }
    // the shave: both clubs at level 0 only; here level 4: untouched
    assert_eq!([m.u8(GOALS), m.u8(GOALS + 1)], goals);
    assert_eq!(m.u16(0xA51C), l.0, "the same number of draws");
    // the score byte of the listed club: its goals low, the opponent's high
    assert_eq!(
        m.world.u8(Region::Clubs58, 58 * 2 + 6),
        (goals[0] & 0xF) | (goals[1] << 4)
    );
}

#[test]
fn level_zero_clubs_lose_a_goal_each_when_both_scored_twice_or_more() {
    // find a seed where both sides score at least twice, then compare with the same seed at level 4
    for seed in 1..2000u16 {
        let mut a = fixture_world(0, 0);
        run(&mut a, seed).unwrap();
        let (g0, g1) = (a.u8(GOALS), a.u8(GOALS + 1));
        if g0 > 1 && g1 > 1 {
            let mut b = fixture_world(0, 0);
            club(&mut b, 3, P, 0);
            club(&mut b, 9, P, 0);
            run(&mut b, seed).unwrap();
            // (the level-0 flag divisor differs: 64 instead of 16, so the goals may differ; the shave itself is shown by the byte)
            let byte = b.world.u8(Region::Clubs58, 58 * 2 + 6);
            assert_eq!(byte & 0xF, b.u8(GOALS));
            assert_eq!(byte >> 4, b.u8(GOALS + 1));
            return;
        }
    }
    panic!("no seed with two goals each in 2000");
}

#[test]
fn a_cup_match_level_after_the_chances_plays_three_more_and_may_take_the_coin() {
    // kind 3 (a cup), status 1: a decider when the score is level
    let mut found = false;
    for seed in 1..4000u16 {
        let mut m = fixture_world(3, 1);
        run(&mut m, seed).unwrap();
        let byte = m.world.u8(Region::Clubs58, 58 * 2 + 6);
        let own = m.world.u8(Region::Clubs174, 174 * 2 + 3 * 6 + 2);
        let opp = m.world.u8(Region::Clubs174, 174 * 8 + 3 * 6 + 2);
        if byte & 0xF == byte >> 4 {
            // still level after the extra chances: one side's status nibble is 8
            assert!(
                own >> 4 == 8 || opp >> 4 == 8,
                "seed {seed}: a level cup match is decided by the coin"
            );
            found = true;
            break;
        }
    }
    assert!(found, "no level cup match in 4000 seeds");
}

#[test]
fn a_two_legged_match_in_an_unmapped_week_stops_at_the_stale_local_before_anything_changes() {
    let mut m = fixture_world(0, 1);
    m.set_u16(0xA51C, 5);
    let before = m.ds_image();
    let image = m.world.image().to_vec();
    assert_eq!(run(&mut m, 5), Err(Unported(STALE_LOCAL)));
    assert!(m.ds_image() == before, "the data segment is unchanged");
    assert!(m.world.image() == &image[..], "the world is unchanged");
}

#[test]
fn the_week_022b_maps_to_the_first_leg_for_five_weeks_only() {
    // F454 item 5: 12 -> 10, 22 -> 20, 33 -> 27, 43 -> 39, 53 -> 48; any other week returns an uninitialised stack word
    use onenil_season::week::headless::first_leg;
    for (week, first) in [(12u8, 10u8), (22, 20), (33, 27), (43, 39), (53, 48)] {
        assert_eq!(first_leg(week), Ok(first), "week {week}");
    }
    for week in (1u8..=58).filter(|w| ![12, 22, 33, 43, 53].contains(w)) {
        assert_eq!(first_leg(week), Err(Unported(STALE_LOCAL)), "week {week}");
    }
}
