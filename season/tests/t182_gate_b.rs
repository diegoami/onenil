//! T182: Gate B fixes in merged tasks' files. Synthetic images only: no original byte.
use onenil_campaign::guest::Region;
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::income::{diff_tables, post_match};
use onenil_season::week::menu::return_to_menu;

/// A draw's site is the return address of the call that made it, which is what `tools/compare_week.py` matches against the
/// original's caller chain. `1B55:2735` calls the generator at 27AC (`call far 232A:076D`, 5 bytes), so its draws return to
/// `27B1`, not the `push` at `27A9` (seg_1B55: 27A9 push 0x3e7, 27AC call, 27B1 cdq). Both of an attendance's support
/// draws go through it.
#[test]
fn the_support_draws_are_named_by_their_return_address() {
    let mut w = blank_world();
    w.set_u8(Region::State, 0, 4);
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    for club in [1usize, 2] {
        w.set_u8(Region::D936, club - 1, 100);
    }
    w.set_u8(Region::D9e6, 0, 99);
    let mut rng = guest_rng();
    rng.attach_trace();
    post_match(&mut w, &mut rng, &diff_tables(), 2, 1, true);
    let sites: Vec<String> = rng
        .take_trace()
        .unwrap()
        .into_iter()
        .take(2)
        .map(|d| d.site)
        .collect();
    assert_eq!(sites, ["1B55:27B1", "1B55:27B1"]);
}

/// The two draws that trim an attendance are named by their return addresses too: `random(50)` over the ground's capacity
/// is `call far 232A:076D` at `28BD` (returns `28C2`), `random(500)` over the limit at `294A` (returns `294F`).
#[test]
fn the_attendance_trim_draws_are_named_by_their_return_address() {
    for (venue, capacity, want) in [(1u8, 0u8, "1B55:28C2"), (0, 99, "1B55:294F")] {
        let mut w = blank_world();
        w.set_u8(Region::State, 0, 4);
        w.set_u8(Region::State, 3, 1);
        w.set_u8(Region::HumanClubs, 0, 1);
        for club in [1usize, 2] {
            w.set_u8(Region::D936, club - 1, 255);
        }
        w.set_u8(Region::D9e6, 0, capacity);
        // the home club's calendar entry of week 4: its flags byte is the venue
        w.set_u8(Region::Clubs174, 3 * 4 - 3 + 2, venue);
        let mut tables = diff_tables();
        tables.support = [200; 24];
        let mut rng = guest_rng();
        rng.attach_trace();
        post_match(&mut w, &mut rng, &tables, 2, 1, true);
        let sites: Vec<String> = rng
            .take_trace()
            .unwrap()
            .into_iter()
            .map(|d| d.site)
            .collect();
        assert_eq!(sites.get(2).map(String::as_str), Some(want), "{sites:?}");
    }
}

/// [confirmed: F224 item 8] back at the menu the next opponent of the current manager's club is marked, and only then:
/// not without a club, not in week 0x3A, not in a week without an opponent.
#[test]
fn the_menu_marks_the_next_opponent_and_nothing_else() {
    let marked = |week: u8, club: u8, opponent: u8, manager: u8| {
        let mut w = blank_world();
        w.set_u8(Region::State, 0, week);
        w.set_u8(Region::State, 4, manager);
        w.set_u8(Region::HumanClubs, usize::from(manager.max(1) - 1), club);
        if club != 0 {
            // the calendar entry of the week after `week`: its byte 1 is the opponent
            let at = 174 * (usize::from(club) - 1) + 3 * usize::from(week) + 1;
            w.set_u8(Region::Clubs174, at, opponent);
        }
        let mut want = w.to_save_bytes();
        return_to_menu(&mut w);
        let got = w.to_save_bytes();
        let changed: Vec<usize> = (0..want.len()).filter(|&i| want[i] != got[i]).collect();
        if !changed.is_empty() {
            want[changed[0]] = got[changed[0]];
            assert_eq!(want, got, "one byte at most");
        }
        (changed.len(), w.u8(Region::Clubs62, 62 * 4 + 0x3A))
    };
    assert_eq!(marked(3, 1, 5, 1), (1, 1), "the opponent, club 5");
    assert_eq!(marked(3, 2, 5, 2), (1, 1), "the second manager's club");
    assert_eq!(marked(3, 1, 0, 1), (0, 0), "no opponent");
    assert_eq!(marked(0x39, 1, 5, 1), (0, 0), "week 0x3A");
    assert_eq!(marked(3, 0, 5, 1), (0, 0), "no club");
}
