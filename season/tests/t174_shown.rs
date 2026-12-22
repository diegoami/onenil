//! T174: the prologue of `0AB9:E1F2` (F347, F02 item 6, F276 item 2) on synthetic machines (no original byte): the cells, the match seed and its 255 draws
//! (replayed with an independent copy of the game's generator, F175), the kit colours, the two fills and the stops at the first callee no finding reads.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::matchday::Fixture;
use onenil_season::week::shown::{play, ROUTINE};
use onenil_season::{guest_rng, Unported};
use std::sync::Arc;

/// The bytes `9CAC` reads (T172's tables: style, divisor, hand rows by F200's prose, hand row by id mod 3; the rest of its tables read as 0xEE).
fn exe() -> Exe {
    let mut spans: Vec<(usize, Vec<u8>)> = vec![
        (0x0D9A, vec![6, 3, 7, 10, 4, 8, 11]),
        (0x1287, vec![16]),
        (0x12BA, vec![0, 1, 0]),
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

struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

fn entry(m: &mut Machine, club: u8, week: u8, e: [u8; 3]) {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    for (k, v) in e.into_iter().enumerate() {
        m.world.set_u8(Region::Clubs174, at + k, v);
    }
}

fn fixture() -> Fixture {
    Fixture {
        index: 1,
        club: 130,
        opponent: 44,
        week: 4,
    }
}

/// Club 130 (human) meets club 44 in week 4 (status nibble 1, venue 1); the game's week is 4, season 2.
fn world(second_human: u8) -> Machine {
    let mut m = machine();
    entry(&mut m, 130, 4, [1, 44, 0x11]);
    m.world.set_u8(Region::State, 0, 4);
    m.world.set_u8(Region::State, 1, 2);
    m.world.set_u8(Region::State, 0xF2, 1); // not the hold: `E1F2` goes on to `E008`
    m.world.set_u8(Region::HumanClubs, 0, 130);
    m.world.set_u8(Region::HumanClubs, 1, second_human);
    // both clubs have a squad whose players belong to them (`8599` reads the club of each player)
    for (club, first) in [(130u8, 500u16), (44, 600)] {
        for k in 0..11u16 {
            m.world.set_u16(
                Region::Clubs62,
                62 * (usize::from(club) - 1) + 2 * usize::from(k),
                first + k,
            );
            m.world
                .set_u8(Region::Players8, 8 * usize::from(first + k), club);
            // a line-up `D29E` accepts: one goalkeeper (class 0), at most three of any other class, everyone fit
            let class = if k == 0 { 0 } else { 1 + (k - 1) as u8 % 4 };
            m.world
                .set_u8(Region::Players8, 8 * usize::from(first + k) + 6, class);
            m.world
                .set_u8(Region::Players15, 15 * usize::from(first + k) + 8, 100);
        }
    }
    // the kit block: club 130 and 44 (three bytes a club at DS:DA93)
    for (club, kit) in [(130usize, [1u8, 2, 3]), (44, [1, 5, 6])] {
        for (k, b) in kit.into_iter().enumerate() {
            m.set_u8(0xDA93 + 3 * club + k, b);
        }
    }
    m
}

fn run(m: &mut Machine) -> (Result<(), Unported>, Vec<u8>) {
    let mut ds = m.ds_image();
    // the executable's slot-base table `DS:0D56` (the synthetic one holds only the bytes the tests name)
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    ds[0x0D90] = 3; // the panel view (the third, `1B55:3323`)
    let mut rng = guest_rng();
    let r = play(&mut m.world, &mut ds, &mut rng, &fixture());
    (r, ds)
}

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at], ds[at + 1]])
}

#[test]
fn the_prologue_sets_the_cells_seeds_the_match_and_fills_255_bytes() {
    let mut m = world(44);
    let (r, ds) = run(&mut m);
    // both clubs are human: the loop passes; `86E9` runs as far as its callees are read and stops at `0AB9:7A02`
    assert_eq!(r, Err(Unported("0AB9:7A02")));
    assert_eq!(
        (word(&ds, 0xD6E6), word(&ds, 0xD6E4), ds[0x0D2A], ds[0x0D29]),
        (130, 44, 1, 1)
    );
    // the seed: b0 + 58 b1 = 4 + 58 * 2, then 255 draws of random(16) - 1 into DS:CF72
    let mut l = Lcg(4 + 58 * 2);
    let fill: Vec<u8> = (0..255).map(|_| (l.random(16) - 1) as u8).collect();
    assert_eq!(&ds[0xCF72..0xCF72 + 255], &fill[..]);
    l.random(2); // `86E9`'s coin comes after the 255 draws
                 // `284E` (F205): two supports (`random(999)` each), then the home stadium's cap (the synthetic league has no stadium: a cap of 0 is below the attendance) `random(50)`
    l.random(999);
    l.random(999);
    l.random(50);
    assert_eq!(m.world.u16(Region::Seed, 0), l.0);
    assert_eq!(word(&ds, 0xD072), 130);
    assert_eq!(
        &ds[0xD1D0..0xD1D4],
        &[0xE0, 0xCB, 0x00, 0xF0],
        "the saved interrupt vector"
    );
    // the other writes: the two words, the kit colours, the two fills
    assert_eq!((word(&ds, 0xD0C4), word(&ds, 0xD0C6)), (0, 0xFFFF));
    // the kick-off event (`0F94`) adds its weight to one score word of the 80 bytes
    assert!(
        ds[0xD148..0xD198]
            .chunks(2)
            .filter(|w| *w != [0x37, 0])
            .count()
            <= 1
    );
    assert!(ds[0xD198..0xD1C0].iter().all(|&b| b == 0));
    // `88DA`'s home is `DS:D6E4`, the calendar's opponent (club 44: kit 1, 5, 6), its away `D6E6`, the club (130: kit 1, 2, 3): the first colours clash (1 = 1):
    // the home takes its second colour 5
    assert_eq!(&ds[0xD0C8..0xD0CC], &[5, 1, 6, 3]);
}

#[test]
fn a_status_nibble_other_than_1_and_a_venue_other_than_1_clear_the_flags() {
    let mut m = world(44);
    entry(&mut m, 130, 4, [1, 44, 0x20]);
    let (_, ds) = run(&mut m);
    assert_eq!((ds[0x0D2A], ds[0x0D29]), (0, 0));
}

/// A computer club 44 with a squad: ids 4401 ..= 4411, groups 1, the classes `class[k]` (p8[6]), age 25 (so `4E0C` = p8[5] - (p8[3] & 1) = 70 - 0).
fn computer_squad(m: &mut Machine, classes: [u8; 11]) {
    for (k, &class) in classes.iter().enumerate() {
        let id = 4401 - 4401 + 100 + k as u16;
        m.world.set_u16(Region::Clubs62, 62 * 43 + 2 * k, id);
        for (i, v) in [44u8, 25, 25, 0, 70, 70, class, 1].iter().enumerate() {
            m.world
                .set_u8(Region::Players8, 8 * usize::from(id) + i, *v);
        }
        m.world
            .set_u8(Region::Players15, 15 * usize::from(id) + 0xA, 0xFF); // stale: the reset clears it
        m.world
            .set_u8(Region::Players15, 15 * usize::from(id) + 8, 100);
    }
    m.world.set_u8(Region::Clubs62, 62 * 43 + 0x32, 11);
}

#[test]
fn a_computer_club_is_selected_reset_and_strategised_then_the_match_starts_with_its_coin() {
    // club 44 is a computer club (the other manager's club is 0): `9CAC`, `9EF3` (F375), `A23C` (F338), `86E9`'s coin
    let mut m = world(0);
    computer_squad(&mut m, [0, 1, 2, 2, 3, 3, 4, 3, 3, 3, 3]);
    let (r, ds) = run(&mut m);
    // `86E9` then reaches `164F` and the match as far as `0AB9:7A02` (Watch match on in the synthetic state)
    assert_eq!(r, Err(Unported("0AB9:7A02")));
    // `9EF3` cleared byte +0xA, then `53FB` set its bits by the class: 0, 1, 3, 4: 0x10 + 0x01; 2: 0x10 + 0x20 + 0x02 (hardness 70: no 0x80)
    let bits = |k: u16| {
        m.world
            .u8(Region::Players15, 15 * usize::from(100 + k) + 0xA)
    };
    assert_eq!(
        [bits(0), bits(1), bits(2), bits(6)],
        [0x11, 0x11, 0x32, 0x11]
    );
    // `86E9`: the five fills and the coin (one `random(2)` after the 255 draws of `19CA`); the kick-off event then is record 1 of the queue (`DS:0380` = 1)
    assert_eq!((word(&ds, 0x0380), ds[0xA530]), (1, 0x3B));
    assert!(ds[0xA537..0xA530 + 0x27D8].iter().all(|&b| b == 0xFF));
    let mut l = Lcg(4 + 58 * 2);
    for _ in 0..255 {
        l.random(16);
    }
    let coin = l.random(2) == 1;
    assert_eq!(ds[0xD0AD], u8::from(coin));
    // `284E`: two supports and the cap draw
    l.random(999);
    l.random(999);
    l.random(50);
    assert_eq!(m.world.u16(Region::Seed, 0), l.0);
    assert_eq!(&ds[0xD0CC..0xD0D0], &[0, 0, 0, 0]);
}

#[test]
fn the_step_by_itself_still_stops_at_the_routine() {
    let mut w = machine().world;
    assert_eq!(
        onenil_season::week::shown::run(
            &mut w,
            &mut guest_rng(),
            &onenil_season::Inputs::default()
        ),
        Err(Unported(ROUTINE))
    );
}

#[test]
fn the_tail_of_86e9_clears_the_cells_and_flags_a_human_club() {
    // `86E9`'s last statements (F321 item 3), after `164F` (which stops at `10B9` for now): the tail is exercised by itself
    use onenil_season::week::shown::start_tail;
    let mut m = world(0);
    let mut ds = m.ds_image();
    for a in [
        0xD6E2usize,
        0xD0B0,
        0xD0B2,
        0xD0B4,
        0xD0B8,
        0xD0B7,
        0xD0BB,
        0xD0BC,
    ] {
        ds[a] = 0xAA;
    }
    ds[0xD6E4..0xD6E8].copy_from_slice(&[44, 0, 130, 0]);
    ds[0xD1CB] = 0xFF;
    start_tail(&m.world, &mut ds);
    assert_eq!(word(&ds, 0xD0BE), 0x64);
    assert_eq!(
        [
            ds[0xD6E2], ds[0xD0B0], ds[0xD0B2], ds[0xD0B4], ds[0xD0B8], ds[0xD0B7], ds[0xD0BB],
            ds[0xD0BC]
        ],
        [0; 8]
    );
    assert_eq!(ds[0xD1CB], 1); // club 130 is a human manager's
    m.world.set_u8(Region::HumanClubs, 0, 0);
    start_tail(&m.world, &mut ds);
    assert_eq!(ds[0xD1CB], 0);
}

#[test]
fn both_settings_of_watch_match_reach_the_match_and_only_watch_off_runs_the_hold() {
    // `+0xF2` of the game state is Watch match (F05): 0 runs `DB68`'s hold (F380 item 6) with the line-up screen's own writes (F383), 1 goes straight to `E008`
    for watch in [0u8, 1] {
        let mut m = world(44);
        m.world.set_u8(Region::State, 0xF2, watch);
        let (r, ds) = run(&mut m);
        // after the substitution pass and `1D3A`, `7C3F` with `D074` set runs the minute loop to the half and plays both halves; the leg is drawn (status nibble 1), so `D904` asks the two-legged test `1A1C` (not on this branch); with it clear, `1C7E(1)` and `75E5`, then the loop's `7A02`
        let stop = if watch == 0 { "1B55:1A1C" } else { "0AB9:7A02" };
        assert_eq!(r, Err(Unported(stop)), "watch {watch}");
        if watch == 1 {
            // `1C7E(1)`: the 22 records' byte `+0x13` (F260 item 8)
            assert!((1..=22).all(|i| ds[0xCD02 + 25 * i] == 1));
            // `75E5`: each line record stands at eight times its side's direction, the third one at (1, 0)
            for side in 0..2 {
                // the direction is one of the two entries of `DS:A338`
                let byte = ds[0xCF2E + 7 * side];
                assert!([ds[0xA338], ds[0xA339]]
                    .map(|d| d.wrapping_mul(8))
                    .contains(&byte));
                assert_eq!(ds[0xCF2E + 7 * side + 1], 0);
            }
            assert_eq!((ds[0xCF3C], ds[0xCF3E], ds[0xCF43]), (1, 1, 1));
        }
        let held = (ds[0xD074], ds[0xD075], ds[0xDD64]) == (1, 1, 4);
        assert_eq!(held, watch == 0, "watch {watch}");
    }
}

#[test]
fn an_undrawn_shown_match_is_played_to_the_end_and_leaves_its_score() {
    let mut m = world(44);
    entry(&mut m, 130, 4, [1, 44, 0x01]); // the status nibble 0: no leg to decide
    m.world.set_u8(Region::State, 0xF2, 0);
    let (r, ds) = run(&mut m);
    assert_eq!(r, Ok(()));
    // `E008`'s result: `D086` is `D0C4` swapped, and the week's score byte of the club holds both
    assert_eq!((ds[0xD086], ds[0xD087]), (ds[0xD0C5], ds[0xD0C4]));
    let score = m.world.u8(Region::Clubs58, 58 * 129 + 3);
    assert_eq!(score, (ds[0xD087] << 4) | ds[0xD086]);
}
