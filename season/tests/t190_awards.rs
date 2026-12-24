//! T190: the manager of the month and the staff exchange (F221, F222). Synthetic worlds and tables: no original byte.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::ask::{self, Question};
use onenil_season::guest_rng;
use onenil_season::week::awards::{diff_tables, month_award, run, staff_exchange, MONTH_WEEKS};
use onenil_season::week::blank_world;
use onenil_season::{Inputs, Unported};
use std::sync::{Arc, Mutex};

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

fn month_world() -> GuestWorld {
    let mut w = blank_world();
    for i in 0..16 {
        let club = 101 + i;
        w.set_u8(Region::TableOrder, i, club as u8);
        w.set_u16(Region::Clubs62, rec(club, 0x28), 7);
        w.set_u16(Region::Clubs62, rec(club, 0x2A), 8);
    }
    w.set_u8(Region::Dcc8, 4 * 7 + 2, 100);
    w.set_u8(Region::Dcc8, 4 * 8 + 2, 100);
    w
}

/// [confirmed: F221 item 1] the nine weeks of the award.
#[test]
fn the_award_weeks() {
    assert_eq!(MONTH_WEEKS, [9, 18, 25, 31, 37, 43, 48, 53, 57]);
}

/// [confirmed: F221 item 2] the highest byte `+0x35` of a league wins, the first of equals.
#[test]
fn the_first_of_equals_wins() {
    let mut w = month_world();
    w.set_u8(Region::Clubs62, rec(103, 0x35), 5);
    w.set_u8(Region::Clubs62, rec(107, 0x35), 5);
    w.set_u8(Region::Clubs62, rec(109, 0x35), 4);
    month_award(&mut w);
    assert_eq!(w.u8(Region::State, 0x21), 103);
    assert_eq!(
        w.u16(Region::State, 0x26),
        7,
        "the winner's first staff word is stored"
    );
}

/// [confirmed: F221 item 2] with every club at 0 the club shown last month stays and is rewarded again; a club at 0 never wins.
#[test]
fn with_every_club_at_zero_the_stale_winner_stays() {
    let mut w = month_world();
    w.set_u8(Region::State, 0x21, 105);
    month_award(&mut w);
    assert_eq!(w.u8(Region::State, 0x21), 105);
    assert_eq!(w.u8(Region::Dcc8, 4 * 7 + 2), 104, "rewarded again");
    let mut w = month_world();
    month_award(&mut w);
    assert_eq!(
        w.u8(Region::State, 0x21),
        0,
        "nobody has been shown: nobody to reward"
    );
    assert_eq!(w.u8(Region::Dcc8, 4 * 7 + 2), 100);
}

/// [confirmed: F221 items 3-4] the reward is +4 within 1 ... 0xB0 on both staff entries; the tally restarts for the clubs 1 ... 0xB0.
#[test]
fn the_reward_is_clamped_and_the_tally_resets() {
    let mut w = month_world();
    w.set_u8(Region::Dcc8, 4 * 7 + 2, 0xAE);
    w.set_u8(Region::Dcc8, 4 * 8 + 2, 3);
    w.set_u8(Region::Clubs62, rec(104, 0x35), 9);
    w.set_u8(Region::Clubs62, rec(176, 0x35), 9);
    month_award(&mut w);
    assert_eq!(
        (w.u8(Region::Dcc8, 4 * 7 + 2), w.u8(Region::Dcc8, 4 * 8 + 2)),
        (0xB0, 7)
    );
    assert_eq!(w.u8(Region::Clubs62, rec(104, 0x35)), 0);
    assert_eq!(w.u8(Region::Clubs62, rec(176, 0x35)), 0);
}

const MANAGER: usize = 0;
const ASSISTANT: usize = 1;

/// two leagues of the exchange in slots 1..=80: slot i holds club 96 + i; club c's manager is entry 1 + c, its assistant 201 + c
fn exchange_world() -> GuestWorld {
    let mut w = blank_world();
    for i in 1..=80usize {
        w.set_u8(Region::TableOrder, i - 1, (96 + i) as u8);
    }
    for club in 97..=176usize {
        for (kind, id) in [(MANAGER, 1 + club), (ASSISTANT, 201 + club)] {
            w.set_u16(Region::Clubs62, rec(club, 0x28 + 2 * kind), id as u16);
            w.set_u8(Region::Dcc8, 4 * id, club as u8);
            w.set_u8(Region::Dcc8, 4 * id + 3, kind as u8);
            w.set_u8(Region::Dcc8, 4 * id + 2, 50);
        }
    }
    for id in 1..=420usize {
        let assigned = (98..=177).contains(&id) || (298..=377).contains(&id);
        if !assigned {
            w.set_u8(Region::Dcc8, 4 * id + 3, u8::from(id > 200));
        }
    }
    w
}

/// the first attempt (league 1, manager) of a seed: the clubs A and B its draws name
fn first_attempt(seed: u16) -> (usize, usize) {
    let mut w = exchange_world();
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    let r1 = rng.draw(w.image_mut(), 8, "t") as usize;
    let r2 = rng.draw(w.image_mut(), 8, "t") as usize;
    (96 + 16 + 8 + r1, 96 + 16 + 16 + r2)
}

fn exchange(w: &mut GuestWorld, seed: u16) {
    let mut rng = guest_rng();
    rng.set_seed(w.image_mut(), seed);
    staff_exchange(w, &mut rng, &diff_tables());
}

fn mgr(w: &GuestWorld, club: usize) -> usize {
    usize::from(w.u16(Region::Clubs62, rec(club, 0x28)))
}

/// [confirmed: F222 item 2] a better manager of the upper next league comes to the lower club; a tie does not exchange.
#[test]
fn a_better_staff_member_changes_club_and_a_tie_does_not() {
    let seed = 11;
    let (a, b) = first_attempt(seed);
    let mut w = exchange_world();
    w.set_u8(Region::Dcc8, 4 * (1 + b) + 2, 51); // B's manager rated above A's 50
    let b_manager = 1 + b;
    exchange(&mut w, seed);
    assert_eq!(mgr(&w, a), b_manager, "B's manager works for A");
    assert_eq!(w.u8(Region::Dcc8, 4 * b_manager), a as u8);
    assert_eq!(
        w.u8(Region::Dcc8, 4 * b_manager + 1),
        b as u8,
        "and remembers his club"
    );
    assert_ne!(mgr(&w, b), 0, "a computer B hires a pool entry");
    assert_ne!(
        mgr(&w, b),
        1 + a,
        "not A's own: it was sacked, and it may be the pool's"
    );
    // a tie: rating(A) = rating(B)
    let mut w = exchange_world();
    exchange(&mut w, seed);
    assert_eq!(
        mgr(&w, a),
        1 + a,
        "equal ratings: nothing happens at the first attempt"
    );
}

/// [confirmed: F222 item 2] A human A never exchanges; a human B only for the assistant's attempts.
#[test]
fn the_human_guards() {
    let seed = 11;
    let (a, b) = first_attempt(seed);
    for (human, expect_change) in [(a, false), (b, false)] {
        let mut w = exchange_world();
        w.set_u8(Region::Dcc8, 4 * (1 + b) + 2, 99);
        w.set_u8(Region::HumanClubs, 0, human as u8);
        let before = mgr(&w, a);
        // only the first attempt's outcome is inspected: league 1, kind 0
        exchange(&mut w, seed);
        assert_eq!(mgr(&w, a) != before, expect_change, "human club {human}");
    }
}

/// [confirmed: F222 item 5] a computer club's second staff member rated above the first takes his place in the club's first entry.
#[test]
fn the_second_is_put_first_when_rated_above() {
    let seed = 11;
    let (a, b) = first_attempt(seed);
    let mut w = exchange_world();
    w.set_u8(Region::Dcc8, 4 * (1 + b) + 2, 60);
    w.set_u8(Region::Dcc8, 4 * (201 + a) + 2, 90); // A's assistant outranks the manager who arrives
    exchange(&mut w, seed);
    let first = mgr(&w, a);
    assert_eq!(
        w.u8(Region::Dcc8, 4 * first + 3),
        0,
        "the first entry is the manager's kind"
    );
    assert_eq!(
        w.u8(Region::Dcc8, 4 * first + 2),
        90,
        "the better one is first"
    );
}

/// [designed: T190] the step: outside the award weeks nothing; the exchange needs the executable's tables.
#[test]
fn the_step_by_weeks() {
    let mut w = exchange_world();
    w.set_u8(Region::State, 0, 10);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Ok(()),
        "week 10 is not an award week"
    );
    w.set_u8(Region::State, 0, 9);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Ok(()),
        "week 9: the award only, no exchange"
    );
    w.set_u8(Region::State, 0, 18);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Err(Unported("DS:02AD (no 1-0.EXE attached)"))
    );
    w.set_u8(Region::State, 0, 48);
    assert_eq!(
        run(&mut w, &mut guest_rng(), &Inputs::default()),
        Ok(()),
        "week 48: the award only"
    );
}

/// The questions `run` asks, each with the assistant word of club `of` when it was asked.
fn stops(w: &mut GuestWorld, of: usize, run: impl FnOnce(&mut GuestWorld)) -> Vec<(Question, u16)> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    ask::with(
        move |question, world| {
            let word = world.u16(Region::Clubs62, rec(of, 0x2A));
            log.lock().unwrap().push((question.clone(), word));
            question.headless()
        },
        || run(w),
    );
    let asked = asked.lock().unwrap().clone();
    asked
}

/// [confirmed: F649] a human's club that loses its assistant is told before the staff move; a computer's is not.
/// [confirmed: F221] the manager of the month box is a stop.
#[test]
fn the_award_weeks_boxes_stop_the_week() {
    let mut w = month_world();
    let asked = stops(&mut w, 101, month_award);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, Question::MonthAward);
    // a seed and a human club B of league 1's assistant attempt
    let mut told = 0;
    for seed in 1..=200 {
        for human in 129..=136 {
            let mut w = exchange_world();
            w.set_u8(Region::Dcc8, 4 * (201 + human) + 2, 99);
            w.set_u8(Region::HumanClubs, 0, human as u8);
            let asked = stops(&mut w, human, |w| exchange(w, seed));
            let Some((question, word)) = asked.first() else {
                continue;
            };
            let Question::AssistantLeaves { from, .. } = question else {
                panic!("{question:?}")
            };
            assert_eq!(
                (usize::from(*from), usize::from(*word)),
                (human, 201 + human)
            );
            assert_ne!(
                usize::from(w.u16(Region::Clubs62, rec(human, 0x2A))),
                201 + human
            );
            told += 1;
        }
        if told > 0 {
            return;
        }
    }
    panic!("no human assistant left in 200 seeds");
}
