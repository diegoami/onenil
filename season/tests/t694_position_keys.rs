//! [confirmed: the listing `0AB9:ABD9` (archaeology's reading, T694); `0AB9:D02B`] The position keys on the squad page:
//! `r` one position up and 13 to 0, `R` one down and 0 to 13, none skipped; refused for a natural goalkeeper
//! (`p8 + 7` = 0). `H` in a match hires nobody. At half time of the shipped save's week 1.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, At, Key};
use onenil_season::{guest_rng, Inputs};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("ONENIL_ORIGINALS")?);
    root.join("One-Nil96/1-0.EXE").exists().then_some(root)
}

#[test]
fn the_position_keys_wrap_both_ways_and_spare_the_goalkeeper() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1);
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let squad: Vec<usize> = (0..11)
        .map(|k| usize::from(m.world.u16(Region::Clubs62, at + 2 * k)))
        .collect();
    let position = |m: &Machine, p: usize| m.world.u8(Region::Players8, 8 * p + 6);
    let before: Vec<u8> = squad.iter().map(|&p| position(&m, p)).collect();

    // the squad page; `r` on the keeper at place 1, its message taken; down to the man whose position is 12
    let place = before.iter().position(|&p| p == 12).expect("a man at 12");
    let mut script = vec![Key::Space, Key::SmallR, Key::Return];
    script.extend(vec![Key::Down; place]);
    // two up: 13, then 0; he stays on his row until the page is left, and one down is 13 again
    script.extend([Key::SmallR, Key::SmallR]);
    // `H` hires nobody in a match
    script.extend([Key::R, Key::H, Key::Return, Key::Esc, Key::Return]);
    let script = Arc::new(Mutex::new(VecDeque::from(script)));
    let left = script.clone();
    let rows = Arc::new(Mutex::new(Vec::new()));
    let seen = rows.clone();
    let mut rng = guest_rng();
    keys(
        move |point| match point.poll.at {
            At::Interval => Some(Key::F9),
            At::Screen => {
                let page = onenil_season::watch::screen().unwrap();
                let key = left.lock().unwrap().pop_front();
                let row: Vec<u8> = (0..80).map(|k| page[160 * 24 + 2 * k]).collect();
                seen.lock().unwrap().push((key, row));
                key.or((seen.lock().unwrap().len() < 200).then_some(Key::Return))
            }
            _ => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap_or_else(|e| {
        for (k, row) in rows.lock().unwrap().iter().take(30) {
            let text: String = row
                .iter()
                .map(|&c| {
                    if (32..=126).contains(&c) {
                        c as char
                    } else {
                        '#'
                    }
                })
                .collect();
            eprintln!("{k:?} |{text}|");
        }
        panic!("{e:?}")
    });
    assert!(script.lock().unwrap().is_empty(), "every key asked for");

    let rows = rows.lock().unwrap();
    // the wait that takes a message shows a row unlike the page's own, which the next wait has again
    let message = |after: Key| {
        let i = rows.iter().position(|(k, _)| *k == Some(after)).unwrap();
        assert_ne!(rows[i + 1].1, rows[i].1, "{after:?} is answered");
    };
    message(Key::SmallR);
    message(Key::H);

    let now: Vec<u8> = squad.iter().map(|&p| position(&m, p)).collect();
    let mut expected = before.clone();
    expected[place] = 13;
    assert_eq!(now, expected, "from {before:?}");
    let hired = (0..20)
        .filter(|&k| m.world.u16(Region::Clubs62, at + 2 * k) != 0)
        .count();
    assert_eq!(hired, 18, "nobody hired");
}
