//! T181: the debt test (`1B55:36B5`, F204, F208). Synthetic funds and overdrafts: no original byte.
//! The board (`01EF:29CE`, F320) and the job offers (`01EF:3A66`, F316, F271, F255): synthetic records and tables. The forced sale (`1B55:378A`) is F322's.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::finance::overdraft_facility;
use onenil_season::week::managers::{
    balance, board, dismissal_byte, expectation, jobs, over_the_facility, run, verdict, would_take,
};
use onenil_season::Inputs;

/// club 1's value: the chairman's rating 100, rank 100, place 10: x = 0xB1 - 100 + 0x10 - 10 = 83, (100 + 83) / 2 = 91, x 10,000
/// = 910,000, so the overdraft facility is 1,820,000.
fn world() -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u16(Region::Clubs62, 0x30, 1);
    w.set_u8(Region::Dcc8, 4 + 2, 100);
    w.set_u8(Region::Clubs62, 0x33, 100);
    w.set_u8(Region::Clubs62, 0x36, 10);
    w
}

fn funds(w: &mut GuestWorld, v: i32) {
    w.set_i32(Region::Managers, 0x52, v);
}

#[test]
fn the_facility_is_twice_the_club_value() {
    assert_eq!(overdraft_facility(&world(), 1), 1_820_000);
}

/// [confirmed: F204] the debt is over the limit when it is negative and its size is above the facility; equal is not over.
#[test]
fn the_debt_test_on_funds_and_the_facility() {
    for (v, over) in [
        (452_000, false),
        (0, false),
        (-1, false),
        (-1_820_000, false),
        (-1_820_001, true),
        (-5_000_000, true),
        (i32::MIN, true),
    ] {
        let mut w = world();
        funds(&mut w, v);
        assert_eq!(over_the_facility(&w, 1), over, "funds {v}");
    }
}

/// [confirmed: F208 item 4, `1B55:3673`] the balance counts the pending purchases and contracts against, the pending sales for.
#[test]
fn the_balance_counts_the_pending_postings() {
    let mut w = world();
    funds(&mut w, -1_000_000);
    w.set_i32(Region::Managers, 0x32, 500_000); // pending bought
    w.set_i32(Region::Managers, 0x3A, 400_000); // pending contracts
    w.set_i32(Region::Managers, 0x2A, 50_000); // pending sold
    assert_eq!(balance(&w, 1), -1_850_000);
    assert!(over_the_facility(&w, 1));
    w.set_i32(Region::Managers, 0x2A, 80_000);
    assert_eq!(balance(&w, 1), -1_820_000);
    assert!(!over_the_facility(&w, 1));
}

/// [confirmed: F208 item 4] a manager without a club is never over.
#[test]
fn a_manager_without_a_club_is_not_in_debt() {
    let mut w = world();
    funds(&mut w, -9_000_000);
    w.set_u8(Region::HumanClubs, 0, 0);
    assert!(!over_the_facility(&w, 1));
}

/// [confirmed: week.md item 8, F322] under the limit nothing; over it, the players over 17 with a contract, in the squad and in the
/// second list, are marked for sale: nothing is drawn.
#[test]
fn over_the_limit_the_squads_are_transfer_listed() {
    let mut w = world();
    for (k, id) in [1u16, 0, 2, 3, 4].into_iter().enumerate() {
        w.set_u16(Region::Clubs62, 2 * k, id);
    }
    w.set_u16(Region::State, 0x28 + 0x30, 5);
    for (id, age, contract) in [
        (1usize, 30u8, 20u8),
        (2, 17, 20),
        (3, 30, 0),
        (4, 18, 1),
        (5, 25, 9),
    ] {
        w.set_u8(Region::Players8, 8 * id + 1, age);
        w.set_u8(Region::Players15, 15 * id + 0xC, contract);
    }
    let marks =
        |w: &GuestWorld| [1usize, 2, 3, 4, 5].map(|id| w.u8(Region::Players15, 15 * id + 0xD));
    funds(&mut w, 452_000);
    let mut rng = guest_rng();
    rng.attach_trace();
    run(&mut w, &mut rng, &Inputs::default()).unwrap();
    assert_eq!(marks(&w), [0; 5]);
    funds(&mut w, -3_000_000);
    run(&mut w, &mut rng, &Inputs::default()).unwrap();
    assert_eq!(marks(&w), [2, 0, 0, 2, 2]);
    assert!(rng.take_trace().unwrap().is_empty());
}

/// club 1, skill 6, level byte `x`; `DS:101C[x]` = the given byte.
fn board_world(x: u8, add: u8) -> GuestWorld {
    let at = (0x101C_i32 + i32::from(x as i8)) as usize;
    let mut w = blank_world().with_exe(std::sync::Arc::new(Exe::synthetic(&[(at, &[add])])));
    w.set_u8(Region::State, 0xF3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u8(Region::Clubs62, 0x36, 6);
    w.set_u8(Region::Clubs62, 0x37, x);
    w
}

fn entry(w: &GuestWorld) -> [u8; 3] {
    std::array::from_fn(|k| w.u8(Region::State, 0x1B + k))
}

fn set_entry(w: &mut GuestWorld, e: [u8; 3]) {
    for (k, v) in e.into_iter().enumerate() {
        w.set_u8(Region::State, 0x1B + k, v);
    }
}

/// [confirmed: F320 item 1] `0x11 - skill + table[x]`, `x` signed: 254 is -2.
#[test]
fn the_expectation_reads_the_level_byte_signed() {
    assert_eq!(expectation(&board_world(2, 5), 1), Ok(0x11 - 6 + 5));
    assert_eq!(expectation(&board_world(254, 9), 1), Ok(0x11 - 6 + 9));
}

/// [confirmed: F320 item 2] the counter up to 20; the switch and a missing club leave the entry alone.
#[test]
fn the_board_counts_the_first_twenty_weeks() {
    let mut w = board_world(2, 5);
    set_entry(&mut w, [64, 19, 1]);
    assert_eq!(verdict(&mut w, 1), Ok(false));
    assert_eq!(entry(&w), [64, 20, 1]);
    w.set_u8(Region::State, 0xF3, 0);
    set_entry(&mut w, [64, 3, 1]);
    assert_eq!(verdict(&mut w, 1), Ok(false));
    assert_eq!(entry(&w), [64, 3, 1]);
    w.set_u8(Region::State, 0xF3, 1);
    w.set_u8(Region::HumanClubs, 0, 0);
    assert_eq!(verdict(&mut w, 1), Ok(false));
    assert_eq!(entry(&w), [64, 3, 1]);
}

/// [confirmed: F320 items 2.2 and 2.3] the entry week takes the expectation; week 58 dismisses above expectation + 5 at a skill above 3.
#[test]
fn the_board_takes_the_expectation_and_judges_in_week_58() {
    let mut w = board_world(2, 5);
    w.set_u8(Region::State, 0, 30);
    set_entry(&mut w, [64, 20, 30]);
    assert_eq!(verdict(&mut w, 1), Ok(false));
    assert_eq!(entry(&w), [16, 20, 30]);
    w.set_u8(Region::State, 0, 0x3A);
    // the expectation is 16: an entry of 21 stays, 22 goes
    set_entry(&mut w, [21, 20, 30]);
    assert_eq!(verdict(&mut w, 1), Ok(false));
    set_entry(&mut w, [22, 20, 30]);
    assert_eq!(verdict(&mut w, 1), Ok(true));
    w.set_u8(Region::Clubs62, 0x36, 3);
    assert_eq!(verdict(&mut w, 1), Ok(false));
}

/// A manager (staff entry 5, rating 20), one club in the table order; club 2 takes them.
fn jobs_world() -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u16(Region::State, 5, 5);
    w.set_u8(Region::Dcc8, 4 * 5 + 1, 1);
    w.set_u8(Region::Dcc8, 4 * 5 + 2, 20);
    for k in 0..80 {
        w.set_u8(Region::TableOrder, k, 2);
    }
    w.set_u8(Region::Clubs62, 62 + 0x36, 5);
    w.set_u16(Region::Clubs62, 62 + 0x28, 9);
    w.set_u8(Region::Dcc8, 4 * 9 + 2, 10);
    w
}

/// [confirmed: F255 item 3] the four conditions of `6C6B`.
#[test]
fn a_club_takes_a_manager_only_on_all_four_conditions() {
    assert_eq!(would_take(&jobs_world(), 5, 2), Ok(true));
    let mut w = jobs_world();
    w.set_u8(Region::Dcc8, 4 * 5 + 1, 2);
    assert_eq!(would_take(&w, 5, 2), Ok(false), "their own club");
    let mut w = jobs_world();
    w.set_u8(Region::Clubs62, 62 + 0x36, 3);
    assert_eq!(would_take(&w, 5, 2), Ok(false), "skill 3");
    let mut w = jobs_world();
    w.set_u8(Region::Dcc8, 4 * 9 + 2, 32);
    assert_eq!(would_take(&w, 5, 2), Ok(false), "a manager rated 32");
    let mut w = jobs_world();
    w.set_u8(Region::HumanClubs, 1, 2);
    assert_eq!(would_take(&w, 5, 2), Ok(false), "a human club");
}

/// [confirmed: F316] up to week 6 a manager with a club draws nothing; one without draws `random(5)`; the headless week answers
/// N to a pending offer (the byte clears, nothing else moves).
#[test]
fn the_job_offers_draw_and_the_pending_offer_is_refused() {
    let mut w = jobs_world();
    w.set_u8(Region::State, 0, 6);
    w.set_u8(Region::HumanClubs, 0, 130);
    w.set_u16(Region::Seed, 0, 1234);
    let mut rng = guest_rng();
    rng.attach_trace();
    jobs(&mut w, &mut rng).unwrap();
    assert!(rng.take_trace().unwrap().is_empty());

    w.set_u8(Region::State, 0x19, 2);
    jobs(&mut w, &mut rng).unwrap();
    assert_eq!(w.u8(Region::State, 0x19), 0);
    assert!(rng.take_trace().unwrap().is_empty());

    w.set_u8(Region::HumanClubs, 0, 0);
    let sites: Vec<String> = (0..200u16)
        .flat_map(|seed| {
            w.set_u16(Region::Seed, 0, seed);
            w.set_u8(Region::State, 0x19, 0);
            jobs(&mut w, &mut rng).unwrap();
            let t = rng.take_trace().unwrap();
            if w.u8(Region::State, 0x19) != 0 {
                assert_eq!(w.u8(Region::State, 0x19), 2);
                assert_eq!(t.len(), 2, "the chance and the start");
                assert_eq!((t[1].site.as_str(), t[1].n), ("01EF:3632", 0x50));
            }
            t.into_iter().map(|r| r.site).collect::<Vec<_>>()
        })
        .collect();
    assert!(sites.contains(&"01EF:3AEA".to_string()) && sites.contains(&"01EF:3632".to_string()));
}

/// Manager 1 (person 130) holds club 1 and is to be dismissed in week 58; `DS:DD3B`, character 5 of the sixth division name
/// (`DS:DCE6 + 5 x 16 + 5`), is 76, as in the four 96 league files. No original byte: the tables are made up.
fn dismissal_world() -> GuestWorld {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let row: Vec<u8> = (0..14u8).map(|i| if i <= 1 { 0 } else { 3 }).collect();
    let exe = Exe::synthetic(&[
        (0x101C, &[0]),
        (0x93F7, &[4]),
        (0x9404, &row),
        (0xA262, &[18]),
        (0x0D84 + 14, &[2; 7]),
        (0x0272, &[1, 0, 201, 0, 145, 1, 89, 2, 33, 3]),
        (0x1312, &[18, 18]),
        (0x12CE, &[22, 27]),
        (0x1313, &[13, 23, 33, 43, 53]),
        (0x12E3, &[1; 21]),
    ]);
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    data[6 + 5 * 16 + 5] = 76;
    let mut w = GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(std::sync::Arc::new(exe));
    w.set_u8(Region::State, 0, 0x3A);
    w.set_u8(Region::State, 0xF3, 1);
    w.set_u8(Region::State, 3, 1);
    w.set_u16(Region::State, 5, 130);
    set_entry(&mut w, [90, 20, 30]);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u8(Region::Clubs62, 0x36, 6);
    for (k, id) in [1u16, 2, 3].into_iter().enumerate() {
        w.set_u16(Region::Clubs62, 2 * k, id);
    }
    w.set_u8(Region::Clubs62, 0x32, 3);
    w.set_u8(Region::Clubs62, 0x3A, 1);
    for j in 0..3 {
        w.set_u8(Region::Clubs62, 0x3B + j, 10 + j as u8);
    }
    for id in 1..=3usize {
        w.set_u8(Region::Players8, 8 * id, 1);
        w.set_u8(Region::Players8, 8 * id + 1, 25);
        w.set_u8(Region::Players8, 8 * id + 7, if id == 1 { 0 } else { 3 });
        w.set_u8(Region::Players15, 15 * id + 0xC, 20);
    }
    w.set_u8(Region::Dcc8, 4 * 130, 1);
    w.set_u8(Region::Dcc8, 4 * 130 + 2, 131);
    w.set_u8(Region::Dcc8, 4 * 76 + 2, 129);
    w
}

/// [confirmed: archaeology F629] after person 130's dismissal the rating halved is person 76's, not their own: 129 becomes 65.
#[test]
fn a_dismissal_halves_the_rating_the_byte_at_dcb9_plus_the_person_names() {
    let mut w = dismissal_world();
    board(&mut w, &mut guest_rng(), 1, 0).unwrap();
    assert_eq!(w.u8(Region::HumanClubs, 0), 0);
    assert_eq!(w.u8(Region::Dcc8, 4 * 76 + 2), 65);
    assert_eq!(w.u8(Region::Dcc8, 4 * 130 + 2), 131);
}

/// [confirmed: F629's map] the held clubs, the header, the fixed cells and the zeros by value; a named stop elsewhere.
#[test]
fn the_cells_the_person_id_reaches() {
    let mut w = dismissal_world();
    w.set_u8(Region::HumanClubs, 1, 9);
    w.set_u8(Region::HeaderByte, 0, 25);
    assert_eq!(dismissal_byte(&w, 1, 0), Ok(1));
    assert_eq!(dismissal_byte(&w, 2, 0), Ok(9));
    assert_eq!(dismissal_byte(&w, 3, 0), Ok(8));
    assert_eq!(dismissal_byte(&w, 19, 0), Ok(0));
    assert_eq!(dismissal_byte(&w, 31, 0), Ok(25));
    assert_eq!(dismissal_byte(&w, 130, 0), Ok(76));
    assert_eq!(dismissal_byte(&w, 171, 0), Ok(15));
    assert_eq!(dismissal_byte(&w, 172, 0), Ok(0));
    for id in [0, 463, 700 + 300, 1001] {
        assert!(dismissal_byte(&w, id, 0).is_err(), "id {id}");
    }
}

/// [confirmed: archaeology T712] every id a game can give has its byte: the far pointers' segments at the load base 0823h.
#[test]
fn every_club_a_game_can_start_with_has_its_byte() {
    let w = dismissal_world();
    for id in 1..=176 {
        assert!(dismissal_byte(&w, id, 0).is_ok(), "id {id}");
    }
    let segments = [
        (5, 3, 110),
        (9, 114, 110),
        (13, 108, 112),
        (17, 120, 112),
        (21, 115, 113),
        (25, 35, 116),
        (29, 98, 116),
        (37, 161, 116),
        (43, 190, 116),
        (165, 63, 68),
        (169, 57, 69),
    ];
    for (id, low, high) in segments {
        assert_eq!(dismissal_byte(&w, id, 0), Ok(low), "id {id}");
        assert_eq!(dismissal_byte(&w, id + 1, 0), Ok(high), "id {}", id + 1);
    }
    let offsets = [
        (3, 8),
        (7, 8),
        (19, 0),
        (27, 8),
        (35, 8),
        (41, 8),
        (163, 0),
        (167, 0),
    ];
    for (id, offset) in offsets {
        assert_eq!(dismissal_byte(&w, id, 0), Ok(offset), "id {id}");
        assert_eq!(dismissal_byte(&w, id + 1, 0), Ok(0), "id {}", id + 1);
    }
    assert_eq!(dismissal_byte(&w, 157, 1), Ok(1));
    assert_eq!(dismissal_byte(&w, 161, 0), Ok(0));
    assert_eq!(dismissal_byte(&w, 162, 0), Ok(0xB8));
}
