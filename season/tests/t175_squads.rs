//! T175: the squad pass after a result and the no-fixture pass (F194, F195; archaeology `runs/T197`,
//! `runs/T198`). Synthetic worlds carry no original byte; the corpus tests read the player's own saves from
//! `ONENIL_ORIGINALS` (else `.cache`) and skip without them.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::squad_pass::*;
use onenil_season::{guest_rng, GameRng, Inputs, Unported};
use std::path::{Path, PathBuf};

/// [designed: T237] The few bytes of the data segment the pass reads in these scenarios, stated here
/// (the caps by `age > rating + 3`, a goal's weight and form by position 1); no table is copied.
fn spans() -> Vec<(usize, Vec<u8>)> {
    vec![
        (0x0D72, vec![32, 25]),
        (0x0D74 + 2, 800u16.to_le_bytes().to_vec()),
        (0x0D1A + 1, vec![5]),
    ]
}

fn exe() -> Exe {
    let spans = spans();
    let refs: Vec<(usize, &[u8])> = spans.iter().map(|(o, b)| (*o, b.as_slice())).collect();
    Exe::synthetic(&refs)
}

fn tables() -> Tables {
    Tables::from_exe(&exe()).unwrap()
}

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(std::sync::Arc::new(exe()))
}

/// Club `c` gets twenty players `100 c + 1 ..`; each is (age 25, rating byte 25, group 1, fitness 20).
fn squad(w: &mut GuestWorld, club: u8, players: usize) -> Vec<u16> {
    let ids: Vec<u16> = (1..=players as u16)
        .map(|k| 100 * u16::from(club) + k)
        .collect();
    for (k, &id) in ids.iter().enumerate() {
        w.set_u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * k, id);
        let p8 = 8 * usize::from(id);
        for (i, v) in [club, 25, 25, 70, 70, 0, 1, 1].iter().enumerate() {
            w.set_u8(Region::Players8, p8 + i, *v);
        }
        let p15 = 15 * usize::from(id);
        w.set_u8(Region::Players15, p15 + 6, 10);
        w.set_u8(Region::Players15, p15 + 7, 20);
        w.set_u8(Region::Players15, p15 + 8, 20);
    }
    ids
}

fn p15(w: &GuestWorld, id: u16, k: usize) -> u8 {
    w.u8(Region::Players15, 15 * usize::from(id) + k)
}
fn p8(w: &GuestWorld, id: u16, k: usize) -> u8 {
    w.u8(Region::Players8, 8 * usize::from(id) + k)
}
fn set15(w: &mut GuestWorld, id: u16, k: usize, v: u8) {
    w.set_u8(Region::Players15, 15 * usize::from(id) + k, v);
}
fn set8(w: &mut GuestWorld, id: u16, k: usize, v: u8) {
    w.set_u8(Region::Players8, 8 * usize::from(id) + k, v);
}

/// The next draws of the world's stream, as the listing's order would take them.
struct Oracle {
    seed: u16,
}
impl Oracle {
    fn of(w: &GuestWorld) -> Self {
        Self {
            seed: w.u16(Region::Seed, 0),
        }
    }
    fn draw(&mut self, n: u16) -> u16 {
        self.seed = onenil_engine::rng::next_seed(self.seed);
        onenil_engine::rng::scale(self.seed, n)
    }
}

// --- the arithmetic ---------------------------------------------------------------------------------

#[test]
fn the_clamp_floors_at_one_and_caps_by_age_rating_and_physio() {
    // a young player of his rating: cap 32; a player more than 3 above his rating byte: cap 25
    assert_eq!(clamp(&tables(), -5, 18, 25, 0), 1);
    assert_eq!(clamp(&tables(), 0, 18, 25, 0), 1);
    assert_eq!(clamp(&tables(), 100, 18, 25, 0), 32);
    assert_eq!(
        clamp(&tables(), 100, 30, 25, 255),
        25,
        "age 30 > 25 + 3: the second cap"
    );
    // over 19: also 27 + (physio >> 5); physio 0 -> 27, 255 -> 34
    assert_eq!(clamp(&tables(), 100, 22, 22, 0), 27);
    assert_eq!(clamp(&tables(), 100, 22, 22, 96), 30);
    assert_eq!(clamp(&tables(), 100, 22, 22, 255), 32);
    assert_eq!(clamp(&tables(), 20, 22, 22, 0), 20);
    // 19 itself is not above 19
    assert_eq!(clamp(&tables(), 100, 19, 25, 0), 32);
    // the argument is a byte, signed: 129 is -127
    assert_eq!(clamp(&tables(), 129, 18, 25, 0), 1);
}

#[test]
fn the_steps_use_the_draws_in_their_signs() {
    // flag != 0: v + r8 - r2 (r2 drawn first)
    assert_eq!(play_value(&tables(), 20, 18, 25, 0, 2, 8), 26);
    assert_eq!(play_value(&tables(), 20, 18, 25, 0, 1, 1), 20);
    // flag 0: v + r2 - r3 (r3 first), then one more below 25
    assert_eq!(rest_value(&tables(), 20, 18, 25, 0, 3, 1), 19);
    assert_eq!(
        rest_value(&tables(), 24, 18, 25, 0, 1, 1),
        25,
        "below 25 gains one"
    );
    assert_eq!(
        rest_value(&tables(), 25, 18, 25, 0, 1, 1),
        25,
        "25 itself does not"
    );
}

#[test]
fn the_injury_step_lowers_the_counter_to_zero_and_recovers() {
    assert_eq!(
        injury_value(&tables(), 20, 5, 18, 25, 0, 1, 8, 1),
        (13, 4, false)
    );
    assert_eq!(
        injury_value(&tables(), 20, 1, 18, 25, 0, 2, 1, 1),
        (21, 0, true)
    );
    assert_eq!(
        injury_value(&tables(), 20, 2, 18, 25, 0, 2, 1, 9),
        (21, 0, true),
        "the counter does not go below 0"
    );
    assert_eq!(
        injury_value(&tables(), 3, 4, 18, 25, 0, 1, 8, 1).0,
        1,
        "the fitness floors at 1"
    );
}

#[test]
fn the_cards() {
    let b = |n: u8| 1u8 << (n - 1);
    assert_eq!(cards(b(2) | b(8)), 0, "a suspension served is cleared");
    assert_eq!(cards(b(6)), b(8), "a sending-off suspends");
    assert_eq!(cards(b(5)), b(4), "a first booking carries a yellow");
    assert_eq!(
        cards(b(5) | b(4)),
        b(8),
        "a second booking suspends and clears the yellow"
    );
    assert_eq!(cards(b(4)), b(4), "a carried yellow stays");
    assert_eq!(
        cards(b(1) | b(5)),
        b(1) | b(4),
        "the other bits are untouched"
    );
    assert_eq!(
        cards(b(3) | b(5)),
        b(3) | b(4),
        "the substitute bit is not this routine's"
    );
}

#[test]
fn the_form_clamp_the_reserve_position_and_the_scorer() {
    assert_eq!(
        (
            form_clamp(-3),
            form_clamp(0),
            form_clamp(17),
            form_clamp(33),
            form_clamp(200)
        ),
        (1, 1, 17, 32, 1)
    );
    assert_eq!(reserve_position(5, 9, 12, false), 9);
    assert_eq!(
        reserve_position(5, 9, 11, false),
        5,
        "the eleventh is a starter"
    );
    assert_eq!(
        reserve_position(5, 9, 12, true),
        5,
        "a human club's reserve keeps his position"
    );
    assert!(scorer_accepts(1, 3, 4) && !scorer_accepts(1, 4, 4) && !scorer_accepts(0, 1, 9));
}

#[test]
fn the_age_penalty_scales_the_base_rating_once() {
    assert_eq!(aged_rating(80, 25, 25), 80, "inside the prime window");
    assert_eq!(aged_rating(80, 28, 25), 80);
    assert_eq!(aged_rating(80, 29, 25), 75, "one year past: 80 * 15 / 16");
    assert_eq!(aged_rating(80, 60, 25), 5, "past the cap: 1/16 left");
    assert_eq!(
        aged_rating(80, 23, 25),
        75,
        "two years short is one sixteenth"
    );
    assert_eq!(aged_rating(80, 21, 25), 70, "four years short is two");
}

// --- the routines on a world ------------------------------------------------------------------------

#[test]
fn a_played_step_draws_two_then_eight_and_clamps() {
    let mut w = world();
    let ids = squad(&mut w, 1, 14);
    w.set_u16(Region::Seed, 0, 12345);
    let mut o = Oracle::of(&w);
    let (r2, r8) = (o.draw(2), o.draw(8));
    let mut rng = guest_rng();
    Squads::new(&mut w, &mut rng)
        .unwrap()
        .player_step(ids[0], true);
    let want = play_value(&tables(), 20, 25, 25, 0, r2, r8) as u8;
    assert_eq!(p15(&w, ids[0], 7), want);
    assert_eq!(
        p15(&w, ids[0], 8),
        want,
        "an uninjured player's +8 follows +7"
    );
    assert_eq!(rng.draw_count(), 2);
}

#[test]
fn a_rested_step_draws_three_then_two_and_an_injured_player_takes_the_injury_step() {
    let mut w = world();
    let ids = squad(&mut w, 1, 14);
    w.set_u16(Region::Seed, 0, 777);
    let mut o = Oracle::of(&w);
    let (r3, r2) = (o.draw(3), o.draw(2));
    let mut rng = guest_rng();
    Squads::new(&mut w, &mut rng)
        .unwrap()
        .player_step(ids[0], false);
    assert_eq!(
        p15(&w, ids[0], 7),
        rest_value(&tables(), 20, 25, 25, 0, r3, r2) as u8
    );
    // injured: +8 = 0, counter 1: the step draws 2, 8, then the counter's draw, and recovers
    let id = ids[1];
    set15(&mut w, id, 8, 0);
    set15(&mut w, id, 0xE, 1);
    let mut o = Oracle::of(&w);
    let (a, b, d) = (o.draw(2), o.draw(8), o.draw(1));
    Squads::new(&mut w, &mut rng).unwrap().player_step(id, true);
    let (fitness, counter, recovered) = injury_value(&tables(), 20, 1, 25, 25, 0, a, b, d);
    assert_eq!(
        (p15(&w, id, 7), p15(&w, id, 0xE), recovered),
        (fitness as u8, counter, true)
    );
    assert_eq!(p15(&w, id, 8), p15(&w, id, 7), "the recovery sets +8 := +7");
}

#[test]
fn a_computer_pass_steps_starters_and_reserves_and_resets_the_reserves_position() {
    let mut w = world();
    let ids = squad(&mut w, 2, 15);
    // the reserve in slot 12 came on (bit 3 of +0xB), the one in slot 13 did not; both carry a stale position
    set15(&mut w, ids[11], 0xB, 1 << 2);
    set8(&mut w, ids[11], 6, 5);
    set8(&mut w, ids[12], 6, 6);
    w.set_u16(Region::Seed, 0, 4242);
    let mut rng = guest_rng();
    Squads::new(&mut w, &mut rng).unwrap().pass_club(2, 0, 0, 1);
    assert_eq!(
        p15(&w, ids[11], 0xB) & (1 << 2),
        0,
        "the substitute bit is cleared"
    );
    for &id in &ids[11..] {
        assert_eq!(
            p8(&w, id, 6),
            p8(&w, id, 7),
            "a computer club's reserve plays his group"
        );
    }
    assert_eq!(p15(&w, ids[0], 4), 1, "an appearance when the gate is set");
    assert_eq!(p15(&w, ids[12], 4), 0, "the unused reserve has none");
    assert_eq!(p15(&w, ids[11], 4), 1);
}

#[test]
fn every_goal_is_dealt_and_the_conceding_keeper_is_credited() {
    let mut w = world();
    let ids = squad(&mut w, 3, 14);
    set8(&mut w, ids[0], 7, 0); // slot 1 a goalkeeper
    set8(&mut w, ids[0], 6, 0);
    w.set_u16(Region::Seed, 0, 99);
    let mut rng = guest_rng();
    Squads::new(&mut w, &mut rng).unwrap().pass_club(3, 3, 2, 1);
    let outfield: u32 = ids[1..11].iter().map(|&id| u32::from(p15(&w, id, 5))).sum();
    assert_eq!(outfield, 3, "all three goals are dealt to the outfield");
    assert_eq!(p15(&w, ids[0], 5), 2, "the keeper concedes two");
    assert_eq!(w.u16(Region::Players15, 15 * usize::from(ids[0]) + 2), 2);
}

#[test]
fn no_goals_without_the_gate_or_with_an_unplayed_result() {
    for (gate, goals) in [(0u8, 3u16), (1, 0xFF)] {
        let mut w = world();
        let ids = squad(&mut w, 3, 14);
        set8(&mut w, ids[0], 7, 0);
        w.set_u16(Region::Seed, 0, 5);
        let mut rng = guest_rng();
        Squads::new(&mut w, &mut rng)
            .unwrap()
            .pass_club(3, goals, 2, gate);
        let total: u32 = ids.iter().map(|&id| u32::from(p15(&w, id, 5))).sum();
        assert_eq!(total, 0, "gate {gate}, goals {goals}");
        if goals == 0xFF {
            assert_eq!(p15(&w, ids[1], 4), 0, "no appearance either");
        }
    }
}

#[test]
fn a_human_clubs_players_take_the_rating_step_and_keep_their_position() {
    let mut w = world();
    let ids = squad(&mut w, 4, 14);
    w.set_u8(Region::HumanClubs, 0, 4);
    for &id in &ids {
        set8(&mut w, id, 3, 80);
        set8(&mut w, id, 4, 70);
        set8(&mut w, id, 1, 16); // under 18 and under his rating byte: the age penalty is 1/16 per two years short
    }
    set8(&mut w, ids[12], 6, 7);
    w.set_u16(Region::Seed, 0, 31337);
    let mut rng = guest_rng();
    Squads::new(&mut w, &mut rng).unwrap().pass_club(4, 1, 1, 1);
    // a played starter: p8[3] grows by one (age < 18), the rating moves one step toward the penalised rating
    assert_eq!(p8(&w, ids[0], 3), 81);
    let target = aged_rating(81, 16, 25);
    assert!(target < 70, "the penalised rating is lower, got {target}");
    assert_eq!(p8(&w, ids[0], 4), 69, "one step toward it");
    assert_eq!(
        p8(&w, ids[12], 6),
        7,
        "a human club's reserve keeps the position"
    );
}

#[test]
fn clubs_without_a_fixture_step_their_injured_players_only() {
    let mut w = world();
    w.set_u8(Region::State, 0, 3); // week 3
    let a = squad(&mut w, 5, 12);
    let b = squad(&mut w, 6, 12);
    // club 6 has a fixture this week (opponent byte of calendar entry week 3 is non-zero)
    w.set_u8(Region::Clubs174, 174 * 5 + 3 * 2 + 1, 5);
    for ids in [&a, &b] {
        set15(&mut w, ids[0], 8, 0);
        set15(&mut w, ids[0], 0xE, 1);
        set15(&mut w, ids[1], 8, 0); // an injured player with a counter above one stays injured for now
        set15(&mut w, ids[1], 0xE, 120);
    }
    w.set_u16(Region::Seed, 0, 2024);
    let mut rng = guest_rng();
    Squads::new(&mut w, &mut rng).unwrap().no_fixture_pass();
    assert_eq!(p15(&w, a[0], 8), p15(&w, a[0], 7), "club 5 recovers");
    assert_eq!(p15(&w, a[0], 0xE), 0);
    assert!(p15(&w, a[1], 0xE) < 120, "the counter ran down");
    assert_eq!(p15(&w, a[1], 8), 0, "still injured");
    assert_eq!(p15(&w, a[2], 7), 20, "a fit player is untouched");
    assert_eq!(p15(&w, b[0], 0xE), 1, "club 6 plays: not stepped here");
}

#[test]
fn step_six_runs_the_managers_pass_and_then_the_clubs_without_a_fixture() {
    let mut w = world();
    let ids = squad(&mut w, 1, 14);
    // the manager 1 runs club 1; his second squad holds one player, with no injury days left (`p15[8]` 0: the form drops by one)
    w.set_u8(Region::State, 0, 4);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u16(Region::State, 0x28 + 0x30, ids[0]);
    set15(&mut w, ids[0], 6, 9);
    set15(&mut w, ids[0], 8, 0);
    set15(&mut w, ids[0], 0xE, 120);
    let mut rng = guest_rng();
    assert_eq!(run(&mut w, &mut rng, &Inputs::default()), Ok(()));
    assert_eq!(p15(&w, ids[0], 6), 8);
}

// --- the corpus -------------------------------------------------------------------------------------

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

fn saves(root: &Path) -> Vec<GuestWorld> {
    let mut out = vec![];
    // rule 17: the tables are read from the player's own 1-0.EXE
    let exe = std::sync::Arc::new(Exe::load(root.join("One-Nil96").join("1-0.EXE")).unwrap());
    for entry in std::fs::read_dir(root.join("saves")).unwrap() {
        let path = entry.unwrap().path().join("SAVE1.1-0");
        let Ok(save) = std::fs::read(&path) else {
            continue;
        };
        let mut files: Vec<PathBuf> = std::fs::read_dir(root.join("One-Nil96"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
            .collect();
        files.sort();
        for f in files {
            let data = std::fs::read(&f).unwrap();
            if data[..3] == save[..3] {
                if let Ok(w) = GuestWorld::load(save.clone(), League::new(data).unwrap()) {
                    out.push(w.with_exe(exe.clone()));
                }
                break;
            }
        }
    }
    out
}

/// F195 K2, K4 and K1 on the player's own saves: the pass leaves the bits, the form and a computer club's
/// reserves where F195 finds them in every saved game.
#[test]
fn the_pass_keeps_the_saved_games_invariants() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let games = saves(&root);
    assert!(!games.is_empty());
    let mut clubs_run = 0;
    for mut w in games {
        let humans = [w.u8(Region::HumanClubs, 0), w.u8(Region::HumanClubs, 1)];
        let mut rng = guest_rng();
        for club in 1..=175u8 {
            let mut s = Squads::new(&mut w, &mut rng).unwrap();
            let human = humans.contains(&club);
            s.pass_club(club, 2, 1, 1);
            clubs_run += 1;
            let record = 62 * (usize::from(club) - 1);
            for k in 0..20 {
                let id = w.u16(Region::Clubs62, record + 2 * k);
                if id == 0 {
                    continue;
                }
                // K2: after the pass the match bits (0x04, 0x10, 0x20) and 0x02 are clear
                assert_eq!(
                    p15(&w, id, 0xB) & 0x34,
                    0,
                    "club {club} player {id}: card bits"
                );
                let form = p15(&w, id, 6);
                assert!(
                    (1..=32).contains(&form),
                    "club {club} player {id}: form {form}"
                );
                if k >= 11 && !human {
                    assert_eq!(p8(&w, id, 6), p8(&w, id, 7), "K1: club {club} reserve {id}");
                }
            }
        }
    }
    assert!(clubs_run >= 175);
}

#[test]
fn without_an_executable_the_pass_is_unported() {
    let save = vec![0u8; SAVE_SIZE];
    let mut data = vec![0u8; 16_299 + 41 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[4..6].copy_from_slice(&40u16.to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).unwrap()).unwrap();
    let mut rng = guest_rng();
    assert!(Squads::new(&mut w, &mut rng).is_err());
}
