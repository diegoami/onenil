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

/// [T182 Done-when 2] One synthetic league week played end to end, every value invented (no original byte): a human
/// club with a fixture that is shown, a computer fixture played headless, full squads and one player for sale. The
/// pinned digest is ours, not the original's.
mod synthetic_week {
    use onenil_campaign::exe::Exe;
    use onenil_campaign::guest::Region;
    use onenil_campaign::world::{League, SAVE_SIZE};
    use onenil_season::machine::Machine;
    use onenil_season::{guest_rng, Inputs};
    use std::sync::Arc;

    const HUMAN: u8 = 1;

    /// Every value is invented: 80 clubs of 16 players, two league fixtures in week 5.
    fn league_week() -> Machine {
        let mut save = vec![0u8; SAVE_SIZE];
        save[0] = 9;
        save[1..3].copy_from_slice(&1995u16.to_le_bytes());
        let n = 40usize;
        let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
        data[..3].copy_from_slice(&save[..3]);
        data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
        let exe = Exe::synthetic(&[
            (0, &[0u8; 0xA530][..]),
            (0xA26A + 5, &[0]),
            (0xBF0, &[0, 16, 32, 48, 64]),
            (0x12BE, &[0, 1, 2, 3, 2]),
            (0x12CC, &[4, 4]),
            (0x0D1A, &[1; 16]),
            (0x0D72, &[50, 50]),
            (
                0x0D74,
                &[
                    1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0,
                    1, 0, 1, 0, 1, 0,
                ],
            ),
            (0x0D90, &[3]),
        ]);
        let mut m = Machine::load(Arc::new(exe), League::new(data).unwrap(), save).unwrap();
        let w = &mut m.world;
        w.set_u8(Region::State, 0, 4);
        w.set_u8(Region::HumanClubs, 0, HUMAN);
        for i in 0..176 {
            w.set_u8(Region::TableOrder, i, i as u8 + 1);
        }
        for club in 1..=176usize {
            let base = 62 * (club - 1);
            for slot in 0..16usize {
                let id = 20 * (club - 1) + slot + 1;
                w.set_u16(Region::Clubs62, base + 2 * slot, id as u16);
                // one goalkeeper first, then four outfield classes in turn (`D29E` refuses more than three of one)
                let class = if slot == 0 {
                    0u8
                } else {
                    1 + (slot as u8 - 1) % 4
                };
                let p8 = [1u8, 24, 1, 2, 50, 20, class, class];
                for (k, v) in p8.iter().enumerate() {
                    w.set_u8(Region::Players8, 8 * id + k, *v);
                }
                w.set_u8(Region::Players15, 15 * id + 8, 100);
            }
        }
        // the shown fixture's clubs carry the flag the menu and the season start set
        for club in [1usize, 2] {
            w.set_u8(Region::Clubs62, 62 * (club - 1) + 0x3A, 1);
        }
        w.set_u8(Region::Dce0, 0, 3);
        // one human manager, at the menu (the game record: their number at +3, the current one at +4)
        w.set_u8(Region::State, 3, 1);
        w.set_u8(Region::State, 4, 1);
        // the human club's last player is marked for sale; he is listed in a week of his `p8[5]`'s parity (week 5: odd)
        let sold = 16usize;
        w.set_u8(Region::Players15, 15 * sold + 0xD, 2);
        w.set_u8(Region::Players8, 8 * sold + 5, 21);
        for (home, away) in [(1usize, 2usize), (3, 4)] {
            for (club, opp, venue) in [(home, away, 1u8), (away, home, 0)] {
                let at = 174 * (club - 1) + 3 * 4;
                w.set_u8(Region::Clubs174, at + 1, opp as u8);
                w.set_u8(Region::Clubs174, at + 2, venue);
            }
        }
        m
    }

    /// FNV-1a over the save image: stable across toolchains, unlike the standard hasher.
    fn digest(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
        })
    }

    struct Played {
        before: Machine,
        after: Machine,
        steps: Vec<u8>,
        sites: Vec<String>,
    }

    fn play() -> Played {
        let before = league_week();
        let mut after = league_week();
        let mut rng = guest_rng();
        rng.attach_trace();
        let report = after
            .advance(&mut rng, &Inputs::default())
            .expect("the week runs through");
        let sites = rng
            .take_trace()
            .unwrap()
            .into_iter()
            .map(|d| d.site)
            .collect();
        Played {
            before,
            after,
            steps: report.steps_run,
            sites,
        }
    }

    #[test]
    fn a_synthetic_league_week_plays_end_to_end() {
        let p = play();
        let (was, now) = (&p.before.world, &p.after.world);
        // the report names the pipeline's first and last step; the ones between are asserted by what they leave
        assert_eq!(p.steps, [1, 13]);
        assert_eq!(now.u8(Region::State, 0), 5);
        // step 2: both fixtures are played and marked (status 4 beside the venue)
        for club in 1..=4usize {
            let at = 174 * (club - 1) + 3 * 4 + 2;
            assert_eq!(now.u8(Region::Clubs174, at) >> 4, 4, "club {club}");
        }
        assert!(
            p.sites.iter().any(|s| s == "0AB9:DBD1"),
            "the shown match ran its extra events"
        );
        assert!(
            p.sites.iter().any(|s| s == "0AB9:D9BD"),
            "the headless match ran"
        );
        // step 3: the table took both results, three points for a win and one each for a draw
        let points = |w: &onenil_campaign::guest::GuestWorld, club: usize| {
            w.u8(Region::Clubs12, 12 * (club - 1) + 1)
        };
        for (home, away) in [(1usize, 2usize), (3, 4)] {
            let gained =
                points(now, home) + points(now, away) - points(was, home) - points(was, away);
            assert!(
                gained == 2 || gained == 3,
                "{home} v {away}: {gained} points"
            );
        }
        // step 6: the human manager's books moved
        assert_ne!(now.region(Region::Managers), was.region(Region::Managers));
        // step 9: the listed player was offered to the computer clubs
        assert!(
            p.sites.iter().any(|s| s == "06E8:2BC4"),
            "buyers were drawn for him"
        );
        // the same seed, the same week
        let again = play();
        assert_eq!(p.sites, again.sites);
        let image = now.to_save_bytes();
        assert_eq!(image, again.after.world.to_save_bytes());
        // ours, not the original's: no original week is made of these values
        assert_eq!(digest(&image), 0xe866_f2de_2570_613a);
    }
}
