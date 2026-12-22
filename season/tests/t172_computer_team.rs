//! T172: the computer clubs' eleven (F200: `0AB9:9CAC` and its helpers), the squad sort (F170) and the
//! formation's roles (F178). The scenarios are archaeology's `tests/static/test_computer_selection.py`
//! ported one by one; the corpus tests read the player's own saves and skip without them.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::week::computer_team::*;
use std::path::{Path, PathBuf};

/// [designed: T237] The tables of a synthetic data segment: the style string, the divisor and the hand
/// rows as F200's prose states them (row 0: groups 3, 7 and 10 give 0, the others 1; row 1: groups 4,
/// 8 and 11 give 1, the others 0; the row of an id is `[0, 1, 0][id mod 3]`), plus the few bytes of the
/// other tables a test reads (`extra`: `(DS offset, bytes)`); no table of the original is copied.
fn tables(extra: &[(usize, &[u8])]) -> Tables {
    let mut spans: Vec<(usize, Vec<u8>)> = vec![
        (0x0D9A, vec![6, 3, 7, 10, 4, 8, 11]),
        (0x1287, vec![16]),
        (0x12BA, vec![0, 1, 0]),
    ];
    for g in 0..14usize {
        spans.push((0x129E + g, vec![u8::from(![3, 7, 10].contains(&g))]));
        spans.push((0x129E + 14 + g, vec![u8::from([4, 8, 11].contains(&g))]));
    }
    // the replacement-group rows of the positions the scenarios use: (count, groups...), 8 bytes a row
    for (position, row) in [
        (0usize, &[1u8, 0][..]),
        (1, &[2, 5, 1]),
        (2, &[1, 2]),
        (3, &[2, 1, 3]),
        (7, &[5, 1, 3, 5, 6, 7]),
    ] {
        spans.push((0x0BF6 + 8 * position, row.to_vec()));
    }
    for (o, b) in extra {
        spans.push((*o, b.to_vec()));
    }
    let refs: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    Tables::from_exe(&Exe::synthetic(&refs)).unwrap()
}

/// (id, group, position played, rating, fitness, form, card bits)
type Row = (u16, u8, u8, u8, u8, u8, u8);

fn mk(rows: &[Row]) -> Squad {
    let mut slots = [0u16; 20];
    let mut sq = Squad::new(tables(&[]), [0; 20], rows.len());
    for (i, r) in rows.iter().enumerate() {
        slots[i] = r.0;
        sq.p8.insert(r.0, [0, 0, 0, 0, r.3, 0, r.2, r.1]);
        let mut q = [0u8; 15];
        q[6] = r.5;
        q[8] = r.4;
        q[0xB] = r.6;
        sq.p15.insert(r.0, q);
    }
    sq.slots = slots;
    sq
}

/// A player id near `base` with `id % 3 == modulo` (the hand row of `4E81`).
fn pid(base: u16, modulo: u16) -> u16 {
    base - base % 3 + modulo
}

/// Slot 1 a goalkeeper and 2 to 11 strong outfielders (group 1, position 1) unless a slot is overridden.
fn club(overrides: &[(usize, Row)], reserves: &[Row]) -> Squad {
    let mut rows: Vec<Row> = (1..=11u16)
        .map(|i| {
            (
                2001 + 3 * i,
                u8::from(i != 1),
                u8::from(i != 1),
                150,
                100,
                0,
                0,
            )
        })
        .collect();
    for (slot, row) in overrides {
        rows[slot - 1] = *row;
    }
    rows.extend_from_slice(reserves);
    mk(&rows)
}

fn slot(sq: &Squad, k: usize) -> u16 {
    sq.slots[k - 1]
}

#[test]
fn the_style_index_is_the_one_based_place_in_the_string() {
    let sq = mk(&[]);
    let got: Vec<usize> = [3, 7, 10, 4, 8, 11, 0, 1, 12]
        .iter()
        .map(|&p| sq.style(p))
        .collect();
    assert_eq!(got, [1, 2, 3, 4, 5, 6, 0, 0, 0]);
}

#[test]
fn the_hand_rows_follow_the_player_id_modulo_three() {
    let mut got = [[0u8; 3]; 3];
    for m in 0..3u16 {
        for (k, g) in [0u8, 3, 4].iter().enumerate() {
            let id = 300 + 3 * (3 * m + k as u16) + m;
            got[m as usize][k] = mk(&[(id, *g, 1, 100, 100, 0, 0)]).hand(id);
        }
    }
    assert_eq!(got, [[1, 0, 1], [0, 0, 1], [1, 0, 1]]);
}

#[test]
fn the_mismatches() {
    let m = |modulo: u16, g: u8, pos: u8| {
        let p = pid(300, modulo);
        mk(&[(p, g, pos, 100, 100, 0, 0)]).mismatch(p)
    };
    assert!(m(0, 1, 3) && !m(0, 3, 3));
    assert!(!m(1, 4, 4) && m(1, 3, 4));
    assert!(m(0, 1, 10) && m(0, 1, 7) && m(1, 3, 11) && m(1, 3, 8) && !m(0, 3, 10) && !m(1, 4, 11));
    assert!(m(0, 1, 0) && m(0, 0, 1) && !m(0, 0, 0) && !m(0, 1, 1));
}

#[test]
fn an_unavailable_player() {
    let one = |fit: u8, card: u8| mk(&[(7, 1, 1, 100, fit, 0, card)]).unavailable(7);
    assert!(mk(&[]).unavailable(0) && !one(100, 0));
    for (fit, want) in [
        (1, false),
        (0, true),
        (0x80, true),
        (0xFF, true),
        (0x7F, false),
    ] {
        assert_eq!(one(fit, 0), want, "fitness {fit}");
    }
    for card in [0x80, 0x20, 0x04, 0x02, 0xA6] {
        assert!(one(100, card), "card {card:#x}");
    }
    for card in [0x01, 0x08, 0x10, 0x40, 0x59] {
        assert!(!one(100, card), "card {card:#x}");
    }
}

#[test]
fn the_value_of_a_player() {
    let v = |g: u8, pos: u8, rating: u8, fit: u8, form: u8, mode: u8, card: u8| {
        mk(&[(3, g, pos, rating, fit, form, card)]).value(3, mode)
    };
    assert_eq!(v(1, 1, 80, 100, 0, 1, 0), 118);
    assert_eq!(v(1, 1, 80, 100, 10, 1, 0), 128);
    assert_eq!(v(1, 1, 80, 100, 0xF0, 1, 0), 102);
    assert_eq!(v(1, 1, 80, 100, 0x1F, 1, 0), 149);
    assert_eq!(v(1, 1, 80, 100, 0x20, 1, 0), 118);
    assert_eq!(v(1, 1, 80, 100, 0x7F, 1, 0), 118);
    assert_eq!(v(0, 0, 80, 100, 0x20, 1, 0), 111);
    assert_eq!(v(0, 0, 80, 100, 0x20, 0, 0), 134);
    assert_eq!(v(0, 0, 80, 100, 5, 1, 0), 123);
    assert_eq!(v(1, 1, 200, 100, 31, 1, 0), 256);
    assert_eq!(v(1, 1, 10, 1, 0, 1, 0), 0);
    assert_eq!(v(1, 1, 80, 100, 0, 1, 0x80), 0);
    assert_eq!(v(1, 1, 80, 0, 0, 1, 0), 0);
    assert_eq!(v(1, 3, 80, 100, 0, 1, 0), 59);
    assert_eq!(v(1, 3, 81, 100, 0, 1, 0), 59);
    assert_eq!(v(3, 3, 80, 100, 0, 1, 0), 118);
}

fn with_slots(sq: &Squad, ids: &[u16]) -> [u16; 21] {
    let mut s = [0u16; 21];
    for (i, id) in ids.iter().enumerate() {
        s[1 + i] = *id;
    }
    let _ = sq;
    s
}

#[test]
fn the_registration_keeps_the_first_of_equal_players_and_replaces_with_a_better() {
    let (a, b, c) = (pid(300, 0), pid(303, 0), pid(306, 0));
    let mut sq = mk(&[
        (a, 1, 1, 100, 100, 0, 0),
        (b, 1, 1, 100, 100, 0, 0),
        (c, 1, 1, 101, 100, 0, 0),
    ]);
    let s = with_slots(&sq, &[a, b, c]);
    let mut d = [0usize; GROUPS];
    sq.register(&mut d, &s, 1);
    sq.register(&mut d, &s, 2);
    assert_eq!(d[1], 1);
    sq.register(&mut d, &s, 3);
    assert_eq!(d[1], 3);
    let mut d = [0usize; GROUPS];
    sq.p15.get_mut(&c).unwrap()[8] = 0;
    sq.register(&mut d, &s, 3);
    assert_eq!(d[1], 0, "an unavailable player is not registered");
}

#[test]
fn the_search_takes_the_last_matching_group_and_a_sided_position_the_wanted_hand() {
    let (a, b, c) = (pid(300, 0), pid(303, 0), pid(306, 0));
    let sq = mk(&[
        (a, 5, 1, 100, 100, 0, 0),
        (b, 1, 1, 100, 100, 0, 0),
        (c, 2, 1, 100, 100, 0, 0),
    ]);
    let s = with_slots(&sq, &[a, b, c]);
    let mut d = [0usize; GROUPS];
    d[5] = 1;
    d[1] = 2;
    assert_eq!(
        sq.find(&d, &s, c),
        2,
        "position 1 prefers groups 5 then 1: the last wins"
    );
    d[1] = 0;
    assert_eq!(sq.find(&d, &s, c), 1);
    d[5] = 0;
    assert_eq!(sq.find(&d, &s, c), 0);
    // position 3 prefers groups 1 then 3; the group-1 player has hand 1 and is skipped
    let (left, other, wanting) = (pid(300, 0), pid(303, 0), pid(305, 2));
    let sq = mk(&[
        (left, 3, 3, 100, 100, 0, 0),
        (other, 1, 1, 100, 100, 0, 0),
        (wanting, 1, 3, 100, 100, 0, 0),
    ]);
    let s = with_slots(&sq, &[left, other, wanting]);
    let mut d = [0usize; GROUPS];
    d[1] = 2;
    d[3] = 1;
    assert_eq!(sq.find(&d, &s, wanting), 1);
}

#[test]
fn a_natural_swap_moves_the_positions_with_the_players() {
    // a group-2 player plays position 1; a weaker group-1 reserve exists
    let (old, res) = (
        (pid(2200, 0), 2, 1, 150, 100, 0, 0),
        (pid(2300, 0), 1, 1, 70, 100, 0, 0),
    );
    let mut sq = club(&[(5, old)], &[res]);
    sq.select();
    assert_eq!(slot(&sq, 5), res.0);
    assert_eq!(slot(&sq, 12), old.0);
    assert_eq!(
        sq.p8(old.0)[6],
        2,
        "the old starter returns to his own group"
    );
    assert_eq!(sq.p8(res.0)[6], 1, "the new starter takes the old position");
}

#[test]
fn the_slot_one_goalkeeper_rule() {
    let (old, res) = (
        (pid(2100, 0), 1, 1, 150, 100, 0, 0),
        (pid(2300, 0), 1, 1, 70, 100, 0, 0),
    );
    let mut sq = club(&[(1, old)], &[res]);
    sq.select();
    assert_eq!(slot(&sq, 1), res.0);
    assert_eq!(slot(&sq, 12), old.0);
}

#[test]
fn the_replacement_takes_the_first_of_equal_weights() {
    // an unavailable starter and no reserve of the preferred groups; row 1 of 0DA6: groups 3 and 4 both weigh 11
    let bad = (pid(2200, 0), 1, 1, 150, 0, 0, 0);
    let (r1, r2) = (
        (pid(2300, 0), 3, 1, 100, 100, 0, 0),
        (pid(2400, 0), 4, 1, 100, 100, 0, 0),
    );
    let mut sq = club(&[(5, bad)], &[r1, r2]);
    sq.tables = tables(&[(0x0DA6 + 14 + 3, &[11, 11])]);
    sq.select();
    assert_eq!(
        (slot(&sq, 5), slot(&sq, 12), slot(&sq, 13)),
        (r1.0, bad.0, r2.0)
    );
}

#[test]
fn the_replacement_weight_of_the_wrong_hand_is_halved() {
    // position 3 wants hand 0: group 2, hand 1 weighs 12, halved 6, and loses against 11 (group 5)
    let bad = (pid(2200, 0), 3, 3, 150, 0, 0, 0);
    let (wrong, right) = (
        (pid(2300, 0), 2, 1, 100, 100, 0, 0),
        (pid(2401, 1), 5, 1, 100, 100, 0, 0),
    );
    let mut sq = club(&[(5, bad)], &[wrong, right]);
    // row 3 of the weights: group 2 weighs 12, group 5 weighs 11
    sq.tables = tables(&[(0x0DA6 + 3 * 14 + 2, &[12]), (0x0DA6 + 3 * 14 + 5, &[11])]);
    sq.select();
    assert_eq!((slot(&sq, 5), slot(&sq, 13)), (right.0, bad.0));
    // position 7 wants hand 0: group 6, hand 1: 13 halved 6; group 12, hand 0: 4; the halved one still wins
    let bad = (pid(2200, 0), 7, 7, 150, 0, 0, 0);
    let (wrong, right) = (
        (pid(2300, 0), 6, 1, 100, 100, 0, 0),
        (pid(2401, 1), 12, 1, 100, 100, 0, 0),
    );
    let mut sq = club(&[(5, bad)], &[right, wrong]);
    // row 7 of the weights: group 6 weighs 13, group 12 weighs 4
    sq.tables = tables(&[(0x0DA6 + 7 * 14 + 6, &[13]), (0x0DA6 + 7 * 14 + 12, &[4])]);
    assert_eq!((sq.hand(wrong.0), sq.hand(right.0)), (1, 0));
    sq.select();
    assert_eq!(
        (slot(&sq, 5), slot(&sq, 12), slot(&sq, 13)),
        (wrong.0, right.0, bad.0)
    );
}

fn bench_of(rows: &[Row]) -> (Squad, [u16; 21]) {
    let sq = mk(rows);
    let mut s = [0u16; 21];
    for (i, r) in rows.iter().enumerate() {
        s[12 + i] = r.0;
    }
    (Squad { n: 15, ..sq }, s)
}

#[test]
fn the_bench_puts_a_goalkeeper_in_slot_12() {
    let (g, a, b, c) = (pid(2300, 0), pid(2303, 0), pid(2306, 0), pid(2309, 0));
    let rows = [
        (a, 1, 1, 100, 100, 0, 0),
        (g, 0, 0, 100, 100, 0, 0),
        (b, 1, 1, 100, 100, 0, 0),
        (c, 1, 1, 100, 100, 0, 0),
    ];
    let (sq, mut s) = bench_of(&rows);
    sq.bench(&mut s);
    assert_eq!(&s[12..16], &[g, c, b, a]);
}

#[test]
fn the_bench_takes_the_better_outfielders_for_slots_13_and_14() {
    let (g, o1, o2, o3) = (pid(2300, 0), pid(2303, 0), pid(2306, 0), pid(2309, 0));
    let rows = [
        (g, 0, 0, 100, 100, 0, 0),
        (o1, 1, 1, 120, 100, 0, 0),
        (o2, 1, 1, 90, 100, 0, 0),
        (o3, 1, 1, 100, 100, 0, 0),
    ];
    let (sq, mut s) = bench_of(&rows);
    sq.bench(&mut s);
    assert_eq!(&s[12..16], &[g, o1, o3, o2]);
    let (mut sq, mut s) = bench_of(&rows);
    sq.p15.get_mut(&o2).unwrap()[8] = 0;
    sq.bench(&mut s);
    assert_eq!(
        &s[12..16],
        &[g, o1, o3, o2],
        "an unavailable player in slot 14 is replaced whatever the values"
    );
}

#[test]
fn an_unavailable_player_in_slot_12_is_replaced_by_an_outfielder() {
    let (a, b) = (pid(2300, 0), pid(2306, 0));
    let rows = [
        (a, 1, 1, 100, 0, 0, 0),
        (pid(2400, 0), 1, 1, 100, 100, 0, 0),
        (pid(2403, 0), 1, 1, 100, 100, 0, 0),
        (b, 1, 1, 100, 100, 0, 0),
    ];
    let (sq, mut s) = bench_of(&rows);
    sq.bench(&mut s);
    assert_eq!((s[12], s[15]), (b, a));
}

#[test]
fn a_club_of_fewer_than_fifteen_has_no_bench_pass() {
    let rows: Vec<Row> = (1..=14u16)
        .map(|i| {
            (
                2001 + 3 * i,
                u8::from(i != 1),
                u8::from(i != 1),
                150,
                100,
                0,
                0,
            )
        })
        .collect();
    let mut sq = mk(&rows);
    let before = sq.slots;
    sq.select();
    assert_eq!(sq.slots, before);
}

// --- the squad sort (F170) --------------------------------------------------------------------

fn sort_case(keys: &[u8], human: bool) -> (Vec<u16>, Squad) {
    // ids 101.. in slot order with the given position codes; 0 in `keys` as 255 means an empty slot
    let mut rows = vec![];
    let mut slots = [0u16; 20];
    for (i, &k) in keys.iter().enumerate() {
        if k == 255 {
            continue;
        }
        let id = 101 + i as u16;
        rows.push((id, 1, k, 100, 100, 0, 0));
        slots[i] = id;
    }
    let mut sq = mk(&rows);
    sq.slots = slots;
    sq.sort_first_eleven(human);
    (sq.slots[..11].to_vec(), sq)
}

#[test]
fn the_human_sort_is_stable_with_the_hole_last() {
    // F169's reorder: a hole at slot 3, one record 0 untouched
    let keys = [0, 1, 255, 2, 5, 4, 3, 3, 6, 7, 5];
    let (order, sq) = sort_case(&keys, true);
    assert_eq!(order, [101, 102, 104, 107, 108, 106, 105, 111, 109, 110, 0]);
    let _ = sq;
    // equal keys keep their order
    let (order, _) = sort_case(&[2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2], true);
    assert_eq!(
        order,
        [102, 104, 106, 108, 110, 101, 103, 105, 107, 109, 111]
    );
}

#[test]
fn the_computer_sort_is_wirths_quicksort_and_not_stable() {
    // the steps of F170 item 5 by hand: pivot key(list[(1 + 11) >> 1]) = key(slot 6)
    let keys = [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2];
    let (order, _) = sort_case(&keys, false);
    // all equal: the pivot never stops the scans, so equal keys swap (a stable sort would leave 101 ... 111);
    // the vector follows F170 item 5's steps (checked against a separate reading of them in Python)
    assert_eq!(
        order,
        [108, 107, 109, 111, 110, 106, 102, 101, 103, 105, 104]
    );
    let (order, _) = sort_case(&[3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1], false);
    let keys_after: Vec<u8> = order
        .iter()
        .map(|&id| [3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1][usize::from(id) - 101])
        .collect();
    assert!(keys_after.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(
        order,
        [105, 108, 111, 102, 109, 106, 103, 110, 101, 104, 107]
    );
}

#[test]
fn the_keys_come_back_unchanged_and_record_zero_ends_at_14_with_two_empties() {
    let keys = [3, 255, 1, 255, 2, 3, 1, 2, 3, 1, 2];
    let (order, sq) = sort_case(&keys, true);
    for (i, &k) in keys.iter().enumerate() {
        if k != 255 {
            assert_eq!(sq.p8(101 + i as u16)[6], k, "the key of player {}", 101 + i);
        }
    }
    assert_eq!(&order[9..], &[0, 0]);
    assert_eq!(sq.p8(0)[6], 14);
}

#[test]
fn the_roles_overwrite_the_eleven_in_the_formation_order() {
    let rows: Vec<Row> = (1..=11u16)
        .map(|i| (200 + i, 1, 1, 100, 100, 0, 0))
        .collect();
    let mut sq = mk(&rows);
    // formation 2's row of the roles (14 bytes at 9404 + 14 * 2)
    sq.tables = tables(&[(
        0x9404 + 28,
        &[13, 0, 1, 2, 2, 6, 6, 10, 11, 9, 12, 13, 2, 6],
    )]);
    sq.set_roles(2).unwrap();
    let roles: Vec<u8> = (1..=11).map(|k| sq.p8(slot(&sq, k))[6]).collect();
    assert_eq!(roles, [0, 1, 2, 2, 6, 6, 10, 11, 9, 12, 13]);
    assert_eq!(sq.set_roles(27), Err(TeamError::Formation(27)));
}

// --- the corpus (the player's own saves) -------------------------------------------------------

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

fn league_for(root: &Path, save: &[u8]) -> League {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root.join("One-Nil96"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
        .collect();
    files.sort();
    for path in files {
        let data = std::fs::read(&path).unwrap();
        if data[..3] == save[..3] {
            return League::new(data).unwrap();
        }
    }
    panic!("no league file carries the save's header");
}

fn world_of(root: &Path, path: &Path) -> GuestWorld {
    let save = std::fs::read(path).unwrap();
    let league = league_for(root, &save);
    // rule 17: the tables are read from the player's own 1-0.EXE
    let exe = Exe::load(root.join("One-Nil96").join("1-0.EXE")).unwrap();
    GuestWorld::load(save, league)
        .unwrap()
        .with_exe(std::sync::Arc::new(exe))
}

fn games(root: &Path) -> Vec<(String, GuestWorld)> {
    let mut out = vec![];
    for entry in std::fs::read_dir(root.join("saves")).unwrap() {
        let path = entry.unwrap().path().join("SAVE1.1-0");
        if !path.exists() {
            continue;
        }
        let w = world_of(root, &path);
        let (week, season) = (w.u8(Region::State, 0), w.u8(Region::State, 1));
        if season == 1 && (1..=47).contains(&week) {
            out.push((
                path.parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
                w,
            ));
        }
    }
    out
}

const HUMAN: u8 = 130;

/// F200's saved window: the squad of week 4 selected once equals the squad of week 5, for every computer
/// club that plays (the human club and the human's opponent excluded; a changed squad set excluded).
#[test]
fn the_week_four_to_five_window_reproduces_club_by_club() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let games = games(&root);
    let by = |week: u8| {
        games
            .iter()
            .find(|(_, w)| w.u8(Region::State, 0) == week)
            .map(|(_, w)| w)
    };
    let (Some(a), Some(b)) = (by(4), by(5)) else {
        eprintln!("skipped: the saves of weeks 4 and 5 are not in the cache");
        return;
    };
    let final_save = world_of(&root, &root.join("saves/post-league30/SAVE1.1-0"));
    let order: Vec<u8> = final_save.region(Region::TableOrder).to_vec();
    let opponent = {
        let at = 174 * (usize::from(HUMAN) - 1) + 3 * 4 + 1; // week 5, the opponent byte
        final_save.u8(Region::Clubs174, at)
    };
    let (mut clubs, mut changed_saved, mut changed_replay) = (0, 0, 0);
    let (mut home, mut foreign) = (0, 0);
    for (n, &club) in order.iter().enumerate() {
        if n < 80 && (club == HUMAN || club == opponent) {
            continue;
        }
        let sa = load_squad(a, club).unwrap();
        let sb = load_squad(b, club).unwrap();
        let (mut x, mut y) = (sa.slots.to_vec(), sb.slots.to_vec());
        x.sort_unstable();
        y.sort_unstable();
        if x != y {
            continue;
        }
        let mut replay = sa.clone();
        replay.select();
        let want = &sb.slots[..sb.n];
        assert_eq!(&replay.slots[..sb.n], want, "club {club}: the slot order");
        for &id in want {
            assert_eq!(
                replay.p8(id)[6],
                sb.p8(id)[6],
                "club {club}, player {id}: the position played"
            );
        }
        clubs += 1;
        if n < 80 {
            home += 1
        } else {
            foreign += 1
        }
        changed_saved += usize::from(
            &sa.slots[..sa.n] != want || want.iter().any(|&id| sa.p8(id)[6] != sb.p8(id)[6]),
        );
        changed_replay += usize::from(
            &replay.slots[..sa.n] != &sa.slots[..sa.n]
                || want.iter().any(|&id| sa.p8(id)[6] != replay.p8(id)[6]),
        );
    }
    assert_eq!(
        (home, foreign),
        (76, 96),
        "F200: 76 home clubs and 96 without a league"
    );
    assert_eq!(changed_saved, changed_replay);
    assert!(changed_saved >= 40 && clubs == 172);
}

/// F178's check: in the season-end save, every computer club's formation byte and the roles of its eleven.
#[test]
fn the_formation_byte_and_roles_of_every_computer_club_in_the_season_end_save() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let path = root.join("saves/post-league30/SAVE1.1-0");
    if !path.exists() {
        eprintln!("skipped: no post-league30 save");
        return;
    }
    let w = world_of(&root, &path);
    let mut checked = 0;
    for club in 1..=175u8 {
        if club == HUMAN {
            continue;
        }
        let a = formation_index(&w, club);
        let squad = load_squad(&w, club).unwrap();
        if squad.slots[..11].contains(&0) {
            continue;
        }
        let mut expect = squad.clone();
        expect
            .set_roles(a)
            .unwrap_or_else(|e| panic!("club {club}: A = {a}: {e:?}"));
        for k in 1..=11 {
            assert_eq!(
                squad.p8(slot(&squad, k))[6],
                expect.p8(slot(&squad, k))[6],
                "club {club}, slot {k}"
            );
        }
        assert_eq!(
            w.u8(Region::Clubs62, 62 * (usize::from(club) - 1) + 0x39),
            squad.tables.formation_byte(a),
            "club {club}"
        );
        checked += 1;
    }
    assert_eq!(
        checked, 174,
        "F178: all 175 computer clubs (the human's 130 excepted)"
    );
}

/// F178 item 2 with `53FB` (F178, F289) and `4E0C` (F210) read: a computer club with players is prepared: the strategy byte is the formation's, and the bits of byte +0xA of
/// every squad player's record follow his class (`p8[6]`): bit 5 (0x10) for the classes 0 to 4.
#[test]
fn a_club_with_players_is_prepared_with_the_bits_of_53fb() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut w = world_of(&root, &root.join("saves/post-league30/SAVE1.1-0"));
    prepare_computer_club(&mut w, 1).unwrap();
    let squad = load_squad(&w, 1).unwrap();
    let tab = squad.tables.formation_byte(formation_index(&w, 1));
    assert_eq!(w.u8(Region::Clubs62, 0x39), tab);
    let mut seen = 0;
    for &id in squad.slots.iter().filter(|&&id| id != 0) {
        let class = w.u8(Region::Players8, 8 * usize::from(id) + 6);
        let bits = w.u8(Region::Players15, 15 * usize::from(id) + 0xA);
        assert_eq!(bits & 0x10 != 0, class <= 4, "player {id}, class {class}");
        seen += 1;
    }
    assert!(seen >= 11);
}

#[test]
fn without_an_executable_the_tables_are_unported() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut w = world_of(&root, &root.join("saves/post-league30/SAVE1.1-0"));
    let bare = {
        let path = root.join("saves/post-league30/SAVE1.1-0");
        let save = std::fs::read(&path).unwrap();
        GuestWorld::load(save.clone(), league_for(&root, &save)).unwrap()
    };
    let mut bare = bare;
    assert!(matches!(
        select_club(&mut bare, 1),
        Err(TeamError::Unported(_))
    ));
    assert!(select_club(&mut w, 1).is_ok());
}
