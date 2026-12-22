//! T182: Gate B fixes in merged tasks' files. Synthetic images only: no original byte.
use onenil_campaign::guest::Region;
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::income::{diff_tables, post_match};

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
