//! [confirmed: archaeology F673, `runs/T678/bench-r0001.json` at `4c90fade`] The substitution allowance at half time:
//! the original's 33 cases, each a set of picks on the team screen with Watch match off. The values were given to
//! archaeology before its record was read. Skipped without originals.
#[path = "support/t678.rs"]
mod bench;

use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::watch;
use onenil_season::watch::{keys, At, Key};
use onenil_season::week::eligibility::{cannot_play, OUT_BITS};
use onenil_season::week::{match_play, substitutions};
use onenil_season::{guest_rng, Inputs, SubstitutionRules};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[test]
fn expanded_rules_let_the_computer_use_its_bench() {
    bench::each_case(|machine, case| {
        let allowance = match case.name {
            "spent.third-pitch-first" => 5,
            "friendly.nine-then-more" => 7,
            _ => return,
        };
        for watching in [false, true] {
            let mut machine = machine.clone();
            let human = machine.world.u8(Region::HumanClubs, 0);
            machine
                .world
                .set_u8(Region::State, 0xF2, u8::from(watching));
            let captured = Arc::new(Mutex::new(None));
            let halftime = captured.clone();
            let pending = recorded_keys("SER");
            watch::around_team_screen(
                move |returned, world, ds| {
                    if !returned {
                        halftime
                            .lock()
                            .unwrap()
                            .get_or_insert_with(|| (world.clone(), ds.to_vec()));
                    }
                },
                || {
                    keys(
                        move |point| match point.poll.at {
                            At::Interval | At::Screen => pending.lock().unwrap().pop_front(),
                            At::Result => Some(Key::Esc),
                            _ => None,
                        },
                        || {
                            machine.advance_with_substitution_rules(
                                &mut guest_rng(),
                                &Inputs {
                                    watch_match: watching,
                                    ..Inputs::default()
                                },
                                SubstitutionRules::Expanded,
                            )
                        },
                    )
                },
            )
            .unwrap();
            let (mut world, mut ds) = captured.lock().unwrap().take().unwrap();
            let side = usize::from(ds[0xD6E4] == human);
            check_computer_changes(&mut world, &mut ds, side, watching, allowance);
        }
    });
}

fn check_computer_changes(
    world: &mut GuestWorld,
    ds: &mut [u8],
    side: usize,
    watching: bool,
    allowance: u8,
) {
    let counter = 0xD6E0 + side;
    assert_eq!(ds[counter], allowance);
    let club = usize::from(ds[0xD6E4 + 2 * side]);
    let row = 62 * (club - 1);
    let starters: Vec<_> = (0..11)
        .map(|p| world.u16(Region::Clubs62, row + 2 * p))
        .collect();
    // [designed:T293] Give the computer enough tired starters to try every available change.
    ds[0xD0AE..0xD0B0].copy_from_slice(&2u16.to_le_bytes());
    let scores = 0xD146 + 40 * side;
    ds[scores + 4..scores + 24].fill(0);
    assert_eq!(match_play::whole(world, ds), watching);
    if watching {
        match_play::drive_second(world, ds, &mut guest_rng()).unwrap();
    } else {
        substitutions::pass(world, ds).unwrap();
    }
    let changes = (0..11)
        .map(|p| world.u16(Region::Clubs62, row + 2 * p))
        .filter(|id| !starters.contains(id))
        .count();
    let context = format!("Watch match {watching}, allowance {allowance}");
    if allowance == 5 {
        assert_eq!(changes, 5, "{context}");
        assert_eq!(ds[counter], 0, "{context}");
        assert!((11..17).any(|p| !cannot_play(world, world.u16(Region::Clubs62, row + 2 * p))));
    } else {
        assert!(changes > 5, "{context}: {changes} changes");
    }
    println!("{context}: the computer made {changes} changes");
}

fn recorded_keys(script: &str) -> Arc<Mutex<VecDeque<Key>>> {
    Arc::new(Mutex::new(
        script
            .chars()
            .map(|key| match key {
                'S' => Key::Space,
                'D' => Key::Down,
                'R' => Key::Return,
                'E' => Key::Esc,
                _ => panic!("unknown bench key {key}"),
            })
            .collect(),
    ))
}

#[test]
fn every_case_of_the_originals_bench() {
    bench::each_case(|machine, case| {
        let left = recorded_keys(case.keys);
        let queue = left.clone();
        bench::verify(case, machine, |machine| {
            keys(
                move |point| match point.poll.at {
                    At::Interval | At::Screen => queue.lock().unwrap().pop_front(),
                    _ => None,
                },
                || {
                    machine
                        .advance(&mut guest_rng(), &Inputs::default())
                        .map(drop)
                },
            )
        });
        assert!(
            left.lock().unwrap().is_empty(),
            "{}: every key asked for",
            case.name
        );
    });
}

#[test]
fn expanded_competitive_matches_charge_five_changes_including_the_keeper() {
    const SWAPS: [(usize, usize); 6] = [(7, 12), (8, 13), (9, 14), (10, 15), (1, 16), (2, 17)];
    bench::each_case(|machine, case| {
        if case.name != "spent.third-pitch-first" {
            return;
        }
        for watching in [false, true] {
            let mut machine = machine.clone();
            let club = machine.world.u8(Region::HumanClubs, 0);
            let row = 62 * (usize::from(club) - 1);
            let place = move |n: usize| row + 2 * (n - 1);
            // [designed: T292] A fit reserve keeper and five fit outfield reserves.
            let (field, keeper) = (
                machine.world.u16(Region::Clubs62, place(16)),
                machine.world.u16(Region::Clubs62, place(18)),
            );
            machine.world.set_u16(Region::Clubs62, place(16), keeper);
            machine.world.set_u16(Region::Clubs62, place(18), field);
            assert_eq!(
                machine
                    .world
                    .u8(Region::Players8, 8 * usize::from(keeper) + 7),
                0
            );
            let reserves = SWAPS.map(|(off, on)| {
                let id = machine.world.u16(Region::Clubs62, place(on));
                assert_ne!(id, 0);
                assert_eq!(
                    machine.world.u8(Region::Players8, 8 * usize::from(id) + 7) == 0,
                    off == 1,
                );
                // Match the starter's role so the completed eleven can leave the screen.
                let starter = usize::from(machine.world.u16(Region::Clubs62, place(off)));
                let role = machine.world.u8(Region::Players8, 8 * starter + 6);
                machine
                    .world
                    .set_u8(Region::Players8, 8 * usize::from(id) + 6, role);
                let at = 15 * usize::from(id);
                machine.world.set_u8(Region::Players15, at + 8, 30);
                let flags = machine.world.u8(Region::Players15, at + 0xB);
                machine
                    .world
                    .set_u8(Region::Players15, at + 0xB, flags & !OUT_BITS);
                id
            });
            machine
                .world
                .set_u8(Region::State, 0xF2, u8::from(watching));

            let mut pending = VecDeque::from([Key::Space]);
            for (off, on) in SWAPS {
                pending.push_back(Key::Home);
                pending.extend(std::iter::repeat_n(Key::Down, off - 1));
                pending.push_back(Key::Return);
                pending.extend(std::iter::repeat_n(Key::Down, on - off));
                pending.push_back(Key::Return);
            }
            pending.extend([Key::Esc, Key::Return]);
            let pending = Arc::new(Mutex::new(pending));
            let queue = pending.clone();
            let unused = reserves[5];
            let before_and_after = Arc::new(Mutex::new(Vec::new()));
            let captured = before_and_after.clone();
            watch::around_team_screen(
                move |_, world, ds| {
                    let side = usize::from(ds[0xD6E4] != club);
                    let remaining = ds[0xD6E0 + side] + ds[0xD6DD] - ds[0xD6DE + side];
                    let starters = (1..=11)
                        .map(|n| world.u16(Region::Clubs62, place(n)))
                        .collect::<Vec<_>>();
                    captured.lock().unwrap().push((remaining, starters));
                },
                || {
                    keys(
                        move |point| match point.poll.at {
                            At::Interval => queue.lock().unwrap().pop_front(),
                            At::Screen => {
                                let next = queue.lock().unwrap().pop_front();
                                if next == Some(Key::Esc) {
                                    let page = watch::screen().unwrap();
                                    let text: Vec<_> = page.iter().step_by(2).copied().collect();
                                    let exhausted = b"NO MORE SUBS";
                                    assert!(text
                                        .windows(exhausted.len())
                                        .any(|line| line == exhausted));
                                    let reserve = watch::screen_squad()[16];
                                    assert_eq!(reserve.id, unused);
                                    assert!(reserve.fitness as i8 > 0);
                                    assert_eq!(reserve.status & OUT_BITS, 0);
                                }
                                next
                            }
                            At::Result => Some(Key::Esc),
                            _ => None,
                        },
                        || {
                            machine.advance_with_substitution_rules(
                                &mut guest_rng(),
                                &Inputs {
                                    watch_match: watching,
                                    ..Inputs::default()
                                },
                                SubstitutionRules::Expanded,
                            )
                        },
                    )
                },
            )
            .unwrap_or_else(|error| panic!("Watch match {watching}: {error:?}"));
            assert!(pending.lock().unwrap().is_empty());
            let captured = before_and_after.lock().unwrap();
            assert_eq!(captured.len(), 2);
            assert_eq!(captured[0].0, 5);
            assert_eq!(captured[1].0, 0);
            assert!(reserves[..5].iter().all(|id| captured[1].1.contains(id)));
            assert!(!captured[1].1.contains(&reserves[5]));
        }
    });
}

#[test]
fn expanded_friendlies_can_use_all_nine_eligible_reserves() {
    bench::each_case(|machine, case| {
        if case.name != "friendly.nine-then-more" {
            return;
        }
        let queue = recorded_keys(case.keys);
        let pending = queue.clone();
        bench::verify(case, machine, |machine| {
            keys(
                move |point| match point.poll.at {
                    At::Interval | At::Screen => pending.lock().unwrap().pop_front(),
                    _ => None,
                },
                || {
                    machine
                        .advance_with_substitution_rules(
                            &mut guest_rng(),
                            &Inputs::default(),
                            SubstitutionRules::Expanded,
                        )
                        .map(drop)
                },
            )
        });
        assert!(queue.lock().unwrap().is_empty());
    });
}
