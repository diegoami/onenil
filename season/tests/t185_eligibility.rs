//! T185: who may play (`1B55:4F89`) and the international call-up (`1B55:6E74`, F160 section 3, F162), on synthetic
//! worlds (no original byte); the corpus test reads the player's own saves and skips without them.
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::duty::{call_up, run};
use onenil_season::week::eligibility::cannot_play;
use onenil_season::{guest_rng, Inputs};

/// A world whose league file gives club `c` the country `country(c)` and player `id` the nationality `nation(id)`.
fn world(country: impl Fn(usize) -> u8, nation: impl Fn(usize) -> u8) -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    // the league file's blocks: club country (R07, 176 bytes at 2934) and player nationality (R15)
    for c in 0..176 {
        data[2_934 + c] = country(c + 1);
    }
    let nationality_at = 16_299 + n + 1 + 7_844 + 3_921;
    for id in 0..3_921 {
        data[nationality_at + id] = nation(id);
    }
    GuestWorld::load(save, League::new(data).unwrap()).unwrap()
}

fn player(w: &mut GuestWorld, club: u8, slot: usize, id: u16, rating: u8, fitness: u8, bits: u8) {
    w.set_u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * slot, id);
    w.set_u8(Region::Players8, 8 * usize::from(id) + 4, rating);
    w.set_u8(Region::Players15, 15 * usize::from(id) + 8, fitness);
    w.set_u8(Region::Players15, 15 * usize::from(id) + 0xB, bits);
}

fn bits(w: &GuestWorld, id: u16) -> u8 {
    w.u8(Region::Players15, 15 * usize::from(id) + 0xB)
}

#[test]
fn a_player_who_cannot_play() {
    let mut w = world(|_| 9, |_| 9);
    for (id, fit, b, want) in [
        (5u16, 20u8, 0u8, false),
        (5, 1, 0, false),
        (5, 0, 0, true),
        (5, 0xFF, 0, true),
        (5, 20, 0x80, true),
        (5, 20, 0x20, true),
        (5, 20, 0x02, true),
        (5, 20, 0x04, true),
        (5, 20, 0x01, false),
        (5, 20, 0x08, false),
        (5, 20, 0x10, false),
        (5, 20, 0x40, false),
        (0, 20, 0, true),
    ] {
        w.set_u8(Region::Players15, 15 * usize::from(id) + 8, fit);
        w.set_u8(Region::Players15, 15 * usize::from(id) + 0xB, b);
        assert_eq!(
            cannot_play(&w, id),
            want,
            "id {id} fitness {fit} bits {b:#x}"
        );
    }
}

/// Club 7 (country 9) with twenty players ids 101 ..= 120, all foreign (nationality 25), rating 255, fit, capped.
fn foreign_club() -> GuestWorld {
    let mut w = world(|_| 9, |id| if (101..=120).contains(&id) { 25 } else { 9 });
    w.set_u8(Region::HumanClubs, 0, 7);
    for k in 0..20 {
        player(&mut w, 7, k, 101 + k as u16, 255, 20, 0x01);
    }
    w
}

#[test]
fn at_most_five_are_called_and_the_call_sets_bit_two() {
    let mut w = foreign_club();
    w.set_u16(Region::Seed, 0, 4242);
    let mut rng = guest_rng();
    call_up(&mut w, &mut rng);
    let called: Vec<u16> = (101..=120).filter(|&id| bits(&w, id) & 0x02 != 0).collect();
    assert_eq!(called.len(), 5, "twenty eligible players: the limit of five is reached (255 beats 180 + random(100) 74 times in 100)");
    assert!(
        called.iter().all(|&id| bits(&w, id) == 0x03),
        "the capped bit stays"
    );
    // the order of the squad is not changed (the list is shuffled as a copy and restored)
    let squad: Vec<u16> = (0..20)
        .map(|k| w.u16(Region::Clubs62, 62 * 6 + 2 * k))
        .collect();
    assert_eq!(squad, (101..=120).collect::<Vec<u16>>());
}

#[test]
fn the_club_s_own_nationals_unfit_and_uncapped_players_are_never_called_and_cost_no_draw() {
    let mut w = world(|_| 9, |id| if id == 101 { 9 } else { 25 });
    w.set_u8(Region::HumanClubs, 0, 7);
    player(&mut w, 7, 0, 101, 255, 20, 0x01); // a national: no draw, never called
    player(&mut w, 7, 1, 102, 255, 0, 0x01); // unfit
    player(&mut w, 7, 2, 103, 255, 20, 0x00); // not a capped international
    player(&mut w, 7, 3, 104, 181, 20, 0x01); // 181 can never exceed 180 + random(100)
    w.set_u16(Region::Seed, 0, 9);
    let mut rng = guest_rng();
    call_up(&mut w, &mut rng);
    for id in 101..=104 {
        assert_eq!(bits(&w, id) & 0x02, 0, "player {id}");
    }
    // the shuffles take 20 draws a list, two lists; the walk draws once for each foreign player met:
    // 102, 103 and 104 (the national 101 is skipped before the draw)
    assert_eq!(rng.draw_count(), 40 + 3);
}

#[test]
fn computer_clubs_and_a_manager_slot_without_a_club_are_not_called_up() {
    let mut w = foreign_club();
    w.set_u8(Region::HumanClubs, 0, 0);
    w.set_u16(Region::Seed, 0, 7);
    let mut rng = guest_rng();
    call_up(&mut w, &mut rng);
    assert_eq!(rng.draw_count(), 0);
    assert!((101..=120).all(|id| bits(&w, id) == 0x01));
}

#[test]
fn both_managers_are_called_in_their_order_and_the_state_list_is_shuffled_too() {
    let mut w = world(|_| 9, |_| 25);
    w.set_u8(Region::HumanClubs, 0, 7);
    w.set_u8(Region::HumanClubs, 1, 8);
    w.set_u16(Region::Seed, 0, 11);
    let mut rng = guest_rng();
    call_up(&mut w, &mut rng);
    assert_eq!(
        rng.draw_count(),
        2 * 40,
        "two managers, two lists each, twenty draws a list, no player"
    );
}

#[test]
fn the_call_up_runs_on_a_week_that_is_a_multiple_of_six_only() {
    for (week, called) in [
        (5u8, false),
        (6, true),
        (7, false),
        (12, true),
        (18, true),
        (24, true),
    ] {
        let mut w = foreign_club();
        w.set_u8(Region::State, 0, week);
        w.set_u16(Region::Seed, 0, 4242);
        let mut rng = guest_rng();
        run(&mut w, &mut rng, &Inputs::default()).unwrap();
        assert_eq!(rng.draw_count() > 0, called, "week {week}");
    }
}

fn originals() -> Option<std::path::PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

/// F162: on the player's saved games a flagged player (bit 2) is fit... and the call-up never flags a player the
/// rule does not allow: run the call-up on every saved game and check each flag against the rule's conditions.
#[test]
fn on_the_saved_games_every_call_is_a_foreign_fit_capped_international() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut paths = vec![root.join("One-Nil96/SAVE1.1-0")];
    for e in std::fs::read_dir(root.join("saves")).unwrap() {
        paths.push(e.unwrap().path().join("SAVE1.1-0"));
    }
    let (mut games, mut called_total) = (0, 0);
    for path in paths {
        let Ok(save) = std::fs::read(&path) else {
            continue;
        };
        let mut files: Vec<_> = std::fs::read_dir(root.join("One-Nil96"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
            .collect();
        files.sort();
        for f in files {
            let data = std::fs::read(&f).unwrap();
            if data[..3] != save[..3] {
                continue;
            }
            let Ok(mut w) = GuestWorld::load(save.clone(), League::new(data).unwrap()) else {
                break;
            };
            let before: Vec<u8> = (0..3921usize).map(|id| bits(&w, id as u16)).collect();
            for seed in [1u16, 777, 31337] {
                let mut v = w.clone();
                v.set_u16(Region::Seed, 0, seed);
                call_up(&mut v, &mut guest_rng());
                for id in 1..3921u16 {
                    let (b0, b1) = (before[usize::from(id)], bits(&v, id));
                    if b1 == b0 {
                        continue;
                    }
                    assert_eq!(b1, b0 | 0x02, "player {id}: only bit 2 is set");
                    assert!(b0 & 0x01 != 0, "player {id} is a capped international");
                    assert!(
                        v.u8(Region::Players15, 15 * usize::from(id) + 8) as i8 > 0,
                        "player {id} is fit"
                    );
                    let club = v.u8(Region::Players8, 8 * usize::from(id));
                    let country = v.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1];
                    assert_ne!(
                        v.league_region(LeagueRegion::PlayerBlockB)[usize::from(id)],
                        country,
                        "player {id} is foreign"
                    );
                    assert!(
                        v.u8(Region::HumanClubs, 0) == club || v.u8(Region::HumanClubs, 1) == club,
                        "a human club's player"
                    );
                    called_total += 1;
                }
            }
            w.set_u8(Region::State, 0, 0);
            games += 1;
            break;
        }
    }
    assert!(games >= 1, "no saved game was found");
    let _ = called_total;
}

/// F162's 30 states (the corpus saves and the oracle's week images): every call-up flag in them is within the rule,
/// as `runs/T162/check.py` states it: a human club's foreign, fit, capped player of rating 182 or more, five at
/// most to a club, and none after the club has played since the last sixth week.
#[test]
fn the_flags_of_the_saved_states_are_within_the_rule() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let mut paths = vec![root.join("One-Nil96/SAVE1.1-0")];
    for e in std::fs::read_dir(root.join("saves")).unwrap() {
        paths.push(e.unwrap().path().join("SAVE1.1-0"));
    }
    if let Ok(dir) = std::fs::read_dir(root.join("oracle")) {
        for d in dir.flatten() {
            if let Ok(files) = std::fs::read_dir(d.path()) {
                paths.extend(files.flatten().map(|f| f.path()).filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("week-"))
                        && p.extension().is_some_and(|x| x == "1-0")
                }));
            }
        }
    }
    let (mut states, mut flagged_total) = (0, 0);
    for path in paths {
        let Ok(save) = std::fs::read(&path) else {
            continue;
        };
        if save.len() != SAVE_SIZE {
            continue;
        }
        let mut files: Vec<_> = std::fs::read_dir(root.join("One-Nil96"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
            .collect();
        files.sort();
        for f in files {
            let data = std::fs::read(&f).unwrap();
            if data[..3] != save[..3] {
                continue;
            }
            let Ok(w) = GuestWorld::load(save.clone(), League::new(data).unwrap()) else {
                break;
            };
            let week = usize::from(w.u8(Region::State, 0));
            let humans = [w.u8(Region::HumanClubs, 0), w.u8(Region::HumanClubs, 1)];
            let last = week - week % 6;
            let mut per_club = std::collections::BTreeMap::new();
            for club in 1..=176u8 {
                for k in 0..20 {
                    let id = w.u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * k);
                    if id == 0 || bits(&w, id) & 0x02 == 0 {
                        continue;
                    }
                    flagged_total += 1;
                    let label = format!("{}: player {id} of club {club}", path.display());
                    assert!(humans.contains(&club), "{label}: a computer club");
                    assert!(bits(&w, id) & 0x01 != 0, "{label}: not capped");
                    assert!(
                        w.u8(Region::Players15, 15 * usize::from(id) + 8) as i8 > 0,
                        "{label}: not fit"
                    );
                    assert!(
                        w.u8(Region::Players8, 8 * usize::from(id) + 4) > 181,
                        "{label}: rating"
                    );
                    let country = w.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1];
                    assert_ne!(
                        w.league_region(LeagueRegion::PlayerBlockB)[usize::from(id)],
                        country,
                        "{label}: not foreign"
                    );
                    assert!(
                        last >= 6,
                        "{label}: no call-up has been made yet in week {week}"
                    );
                    for wk in last + 1..=week {
                        let at = 174 * (usize::from(club) - 1) + 3 * (wk - 1);
                        let e = &w.region(Region::Clubs174)[at..at + 3];
                        assert!(
                            !(e[1] != 0 && e[2] >> 4 == 4),
                            "{label}: the club played in week {wk} since the call-up"
                        );
                    }
                    *per_club.entry(club).or_insert(0) += 1;
                }
            }
            assert!(
                per_club.values().all(|&n| n <= 5),
                "more than five flagged at a club"
            );
            states += 1;
            break;
        }
    }
    assert!(states >= 16, "F162 has 30 states (16 corpus saves and 14 oracle images); found {states} (flags {flagged_total})");
}
