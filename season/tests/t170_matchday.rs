//! T170: the matchday `0AB9:EAB6` (F158, week.md step 2): the fixture list, its three passes and its tail, on
//! synthetic calendars (no original byte), with hooks that record the calls the walk makes.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::matchday::*;
use onenil_season::{guest_rng, GameRng, Inputs, Unported};

/// [rule 17] The synthetic executable of this test: the schedule bytes of the weeks it uses, as the test states them.
fn exe() -> onenil_campaign::exe::Exe {
    let kinds: [(usize, u8); 5] = [(2, 1), (5, 0), (6, 0), (8, 3), (9, 0)];
    let spans: Vec<(usize, [u8; 1])> = kinds.iter().map(|&(w, k)| (0xA26A + w, [k])).collect();
    let spans: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, &b[..])).collect();
    onenil_campaign::exe::Exe::synthetic(&spans)
}

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(std::sync::Arc::new(exe()));
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1); // the table in club order
    }
    w
}

/// Club `c`'s calendar entry of `week`: (kind, opponent, third byte: status nibble << 4 | venue nibble).
fn set(w: &mut GuestWorld, c: usize, week: usize, e: [u8; 3]) {
    for (i, b) in e.iter().enumerate() {
        w.set_u8(Region::Clubs174, 174 * (c - 1) + 3 * (week - 1) + i, *b);
    }
}

/// A fixture `home` v `away` in `week`: the home venue nibble 1, the away 0 ... the original pairs a 1 with a 0
/// (F158); both nibbles are non-zero for the list's test, so the away club's is 2 here as a cup tie's.
fn pair(w: &mut GuestWorld, week: usize, home: usize, away: usize, kind: u8) {
    set(w, home, week, [kind, away as u8, 0x01]);
    set(w, away, week, [kind, home as u8, 0x02]);
}

fn flag(w: &mut GuestWorld, c: usize) {
    w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x3A, 1);
}

#[derive(Default)]
struct Rec {
    calls: Vec<String>,
    gate: u8,
    mark: bool,
}

impl Hooks for Rec {
    fn prepare(&mut self, _w: &mut GuestWorld, f: &Fixture, shown: bool) -> Result<u8, Unported> {
        self.calls
            .push(format!("E5EF({}) {}", u8::from(shown), f.club));
        Ok(self.gate)
    }
    fn selection(&mut self, _w: &mut GuestWorld, club: u8) -> Result<(), Unported> {
        self.calls.push(format!("9CAC {club}"));
        Ok(())
    }
    fn shown_match(
        &mut self,
        _w: &mut GuestWorld,
        _r: &mut GameRng,
        f: &Fixture,
    ) -> Result<(), Unported> {
        self.calls.push(format!("E1F2 {} {}", f.club, f.week));
        Ok(())
    }
    fn headless_match(
        &mut self,
        _w: &mut GuestWorld,
        _r: &mut GameRng,
        f: &Fixture,
    ) -> Result<(), Unported> {
        self.calls.push(format!("E8F3 {}", f.club));
        Ok(())
    }
    fn result(
        &mut self,
        w: &mut GuestWorld,
        _r: &mut GameRng,
        f: &Fixture,
    ) -> Result<(), Unported> {
        self.calls.push(format!("E679 {}", f.club));
        if self.mark {
            mark_played(w, f.week, f.club);
        }
        Ok(())
    }
    fn league_events(&mut self, _w: &mut GuestWorld, _r: &mut GameRng) -> Result<(), Unported> {
        self.calls.push("9840".into());
        Ok(())
    }
    fn squad_pass(
        &mut self,
        _w: &mut GuestWorld,
        _r: &mut GameRng,
        club: u8,
        gf: u8,
        ga: u8,
        gate: u8,
    ) -> Result<(), Unported> {
        self.calls.push(format!("1897 {club} {gf} {ga} {gate}"));
        Ok(())
    }
    fn cup_tail(
        &mut self,
        _w: &mut GuestWorld,
        _r: &mut GameRng,
        _list: &[u8],
        _week: u8,
    ) -> Result<(), Unported> {
        self.calls.push("E87A".into());
        Ok(())
    }
}

fn walk(w: &mut GuestWorld, week: u8, rec: &mut Rec) -> Report {
    let mut rng = guest_rng();
    play_week(w, &mut rng, week, 0, rec).unwrap()
}

#[test]
fn the_list_is_the_home_clubs_in_table_order_each_pair_once() {
    let mut w = world();
    pair(&mut w, 7, 30, 4, 0);
    pair(&mut w, 7, 12, 20, 0);
    pair(&mut w, 7, 2, 9, 0);
    // the table's order: club 20 comes before 30 in this table
    for (i, c) in [30u8, 12, 2, 4, 9, 20].iter().enumerate() {
        w.set_u8(Region::TableOrder, i, *c);
    }
    assert_eq!(
        fixture_list(&w, 7),
        [30, 12, 2],
        "a club already paired is not listed"
    );
    for (i, c) in [20u8, 4, 9, 2, 12, 30].iter().enumerate() {
        w.set_u8(Region::TableOrder, i, *c);
    }
    assert_eq!(
        fixture_list(&w, 7),
        [20, 4, 9],
        "the first of each pair in the table's order is listed"
    );
}

#[test]
fn a_club_without_an_opponent_or_a_venue_is_not_listed() {
    let mut w = world();
    set(&mut w, 3, 5, [0, 0, 0x01]); // no opponent
    set(&mut w, 4, 5, [0, 9, 0x00]); // no venue
    set(&mut w, 5, 5, [0, 6, 0x01]);
    assert_eq!(fixture_list(&w, 5), [5]);
}

#[test]
fn unplayed_is_an_opponent_a_venue_and_a_status_of_one_or_less() {
    let mut w = world();
    for (status, want) in [(0u8, true), (1, true), (2, false), (4, false), (8, false)] {
        set(&mut w, 1, 3, [0, 2, status << 4 | 1]);
        assert_eq!(unplayed(&w, 1, 3), want, "status {status}");
    }
    set(&mut w, 1, 3, [0, 0, 1]);
    assert!(!unplayed(&w, 1, 3));
    set(&mut w, 1, 3, [0, 2, 0x10]);
    assert!(!unplayed(&w, 1, 3), "no venue nibble");
}

#[test]
fn the_flag_is_either_clubs() {
    let mut w = world();
    flag(&mut w, 8);
    assert!(flagged(&w, 8, 9) && flagged(&w, 9, 8) && !flagged(&w, 9, 10));
}

#[test]
fn shown_matches_come_first_then_the_rest_in_list_order() {
    let mut w = world();
    for (h, a) in [(1, 2), (3, 4), (5, 6), (7, 8)] {
        pair(&mut w, 9, h, a, 0);
    }
    flag(&mut w, 6); // the third fixture's away club
    flag(&mut w, 7); // the fourth's home club
    let mut rec = Rec {
        mark: true,
        ..Rec::default()
    };
    let r = walk(&mut w, 9, &mut rec);
    assert_eq!(r.list, [1, 3, 5, 7]);
    assert_eq!(r.d084, 7, "pass 1 leaves the last flagged club");
    assert_eq!(
        rec.calls[..6],
        [
            "E5EF(1) 5",
            "E1F2 5 9",
            "E679 5",
            "E5EF(1) 7",
            "E1F2 7 9",
            "E679 7"
        ]
    );
    assert_eq!(
        rec.calls[6..14],
        [
            "E5EF(0) 1",
            "9CAC 1",
            "9CAC 2",
            "E8F3 1",
            "E679 1",
            "E5EF(0) 3",
            "9CAC 3",
            "9CAC 4"
        ]
    );
    assert_eq!(&rec.calls[14..16], ["E8F3 3", "E679 3"]);
}

#[test]
fn a_result_that_does_not_mark_the_fixture_is_played_again_by_pass_three() {
    let mut w = world();
    pair(&mut w, 9, 1, 2, 0);
    flag(&mut w, 1);
    let mut rec = Rec::default(); // the result hook does not mark
    walk(&mut w, 9, &mut rec);
    assert!(
        rec.calls.contains(&"E8F3 1".to_string()),
        "the original relies on E679's marking"
    );
    let mut w = world();
    pair(&mut w, 9, 1, 2, 0);
    flag(&mut w, 1);
    let mut rec = Rec {
        mark: true,
        ..Rec::default()
    };
    walk(&mut w, 9, &mut rec);
    assert!(!rec.calls.contains(&"E8F3 1".to_string()));
    assert_eq!(
        w.u8(Region::Clubs174, 174 * 0 + 3 * 8 + 2) >> 4,
        4,
        "the status nibble becomes 4"
    );
    assert_eq!(
        w.u8(Region::Clubs174, 174 + 3 * 8 + 2) >> 4,
        4,
        "the opponent's too"
    );
}

#[test]
fn a_played_or_cancelled_fixture_is_skipped() {
    let mut w = world();
    pair(&mut w, 9, 1, 2, 0);
    set(&mut w, 1, 9, [0, 2, 0x41]);
    pair(&mut w, 9, 3, 4, 0);
    let mut rec = Rec {
        mark: true,
        ..Rec::default()
    };
    walk(&mut w, 9, &mut rec);
    assert!(
        rec.calls.iter().all(|c| !c.ends_with(" 1")),
        "{:?}",
        rec.calls
    );
    assert!(rec.calls.contains(&"E8F3 3".to_string()));
}

#[test]
fn the_gate_the_preparation_returns_reaches_the_squad_pass_of_the_tail() {
    let mut w = world();
    pair(&mut w, 6, 1, 2, 0);
    w.set_u8(Region::State, 0, 6);
    // club 100 is a foreign club (table position 100) without a fixture; seed fixed
    w.set_u16(Region::Seed, 0, 1000);
    let mut o = w.u16(Region::Seed, 0);
    let mut draw = |n: u16| {
        o = onenil_engine::rng::next_seed(o);
        onenil_engine::rng::scale(o, n)
    };
    let mut want = vec![];
    for c in 81..=176u8 {
        let (a, b) = (draw(4) - 1, draw(4) - 1);
        want.push(format!("9CAC {c}"));
        want.push(format!("1897 {c} {a} {b} 1"));
    }
    let mut rec = Rec {
        gate: 1,
        mark: true,
        ..Rec::default()
    };
    walk(&mut w, 6, &mut rec);
    let tail: Vec<String> =
        rec.calls[rec.calls.iter().position(|c| c == "9840").unwrap() + 1..].to_vec();
    assert_eq!(tail, want);
}

#[test]
fn a_foreign_club_with_a_fixture_is_not_in_the_tail() {
    let mut w = world();
    pair(&mut w, 6, 85, 86, 0);
    let mut rec = Rec {
        mark: true,
        ..Rec::default()
    };
    walk(&mut w, 6, &mut rec);
    assert!(!rec
        .calls
        .iter()
        .any(|c| c == "9CAC 85" && c.starts_with("1897")));
    assert!(!rec
        .calls
        .iter()
        .any(|c| c.starts_with("1897 85 ") || c.starts_with("1897 86 ")));
}

#[test]
fn a_cup_week_ends_in_the_cup_tail_and_has_no_league_events() {
    let mut w = world();
    pair(&mut w, 8, 1, 2, 3);
    let mut rec = Rec {
        mark: true,
        ..Rec::default()
    };
    walk(&mut w, 8, &mut rec);
    assert_eq!(rec.calls.last().unwrap(), "E87A");
    assert!(!rec
        .calls
        .iter()
        .any(|c| c == "9840" || c.starts_with("1897")));
}

#[test]
fn a_friendly_week_has_no_fixture_list_from_a_blank_calendar_and_ends_at_the_cup_tail() {
    let mut w = world();
    let mut rec = Rec::default();
    let r = walk(&mut w, 2, &mut rec);
    assert!(r.list.is_empty());
    assert_eq!(rec.calls, ["E87A"]);
}

#[test]
fn the_default_hooks_stop_at_the_first_routine_of_another_task() {
    let mut w = world();
    pair(&mut w, 6, 1, 2, 0);
    let mut rng = guest_rng();
    assert_eq!(
        play_week(&mut w, &mut rng, 6, 0, &mut Native),
        Err(Unported("0AB9:E5EF"))
    );
    // no fixture on a league week: the tail stops at 9840 (T184)
    let mut w = world();
    assert_eq!(
        play_week(&mut w, &mut guest_rng(), 5, 0, &mut Native),
        Err(Unported("0AB9:9840"))
    );
    // step 2 of the week is this walk
    let mut w = world();
    w.set_u8(Region::State, 0, 5);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("0AB9:9840"))
    );
}
