//! [confirmed: archaeology F673, `runs/T678/bench-r0001.json` at `4c90fade`] The substitution allowance at half time:
//! the original's 33 cases, each a set of picks on the team screen with Watch match off. The values were given to
//! archaeology before its record was read. Skipped without originals.
#[path = "support/t678.rs"]
mod bench;

use onenil_season::watch::{keys, At, Key};
use onenil_season::{guest_rng, Inputs};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[test]
fn every_case_of_the_originals_bench() {
    bench::each_case(|machine, case| {
        let left = Arc::new(Mutex::new(
            case.keys
                .chars()
                .map(|key| match key {
                    'S' => Key::Space,
                    'D' => Key::Down,
                    'R' => Key::Return,
                    'E' => Key::Esc,
                    _ => panic!("unknown bench key {key}"),
                })
                .collect::<VecDeque<_>>(),
        ));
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
