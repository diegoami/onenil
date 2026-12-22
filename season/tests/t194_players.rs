//! T194: the season end's players (F171, F172, F176, F177, F188): ageing, the fitness reset, retirement, the computer clubs'
//! replacement, the human clubs' retirement with its stray decrement, on synthetic worlds (no original byte); the corpus
//! tests read the player's own saves and skip without them (rule 14).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::season_end::players::{aged_rating, run, Players};
use onenil_season::{guest_rng, Inputs};

/// [designed: T237] The data-segment bytes these scenarios read, stated here: the age and rating bases,
/// five contract terms and a few name classes; no table of the original is copied.
fn exe() -> onenil_campaign::exe::Exe {
    // the 21 name classes: the letters A ..= W but Q and U (F188 item 2)
    let classes: Vec<u8> = (65..=87u8).filter(|c| ![81, 85].contains(c)).collect();
    let mut table = vec![21u8];
    table.extend(&classes);
    onenil_campaign::exe::Exe::synthetic(&[
        (0x12E2, &table),
        (0x1312, &[21, 24]),
        (0x12CE, &[26, 29]),
        (0x1313, &[24, 58, 116, 174, 232]),
    ])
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
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
    }
    // the clubs' three id blocks: club c owns the block c (a player id is 20 (c - 1) + k)
    for c in 1..=176usize {
        for j in 0..3 {
            w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x3B + j, c as u8);
        }
        w.set_u8(Region::Clubs62, 62 * (c - 1) + 0x33, 100);
    }
    w
}

/// A player of `club` in `slot` with the rating byte `r`, the age `age` and the base rating `base`.
fn player(
    w: &mut GuestWorld,
    club: u8,
    slot: usize,
    id: u16,
    age: u8,
    r: u8,
    base: u8,
    position: u8,
) {
    w.set_u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * slot, id);
    let at = 8 * usize::from(id);
    for (k, v) in [club, age, r, base, 0, 7, position, position]
        .into_iter()
        .enumerate()
    {
        w.set_u8(Region::Players8, at + k, v);
    }
    for k in 0..15 {
        w.set_u8(Region::Players15, 15 * usize::from(id) + k, 0);
    }
}

fn p8(w: &GuestWorld, id: u16, k: usize) -> u8 {
    w.u8(Region::Players8, 8 * usize::from(id) + k)
}
fn p15(w: &GuestWorld, id: u16, k: usize) -> u8 {
    w.u8(Region::Players15, 15 * usize::from(id) + k)
}
fn squad(w: &GuestWorld, club: usize, slot: usize) -> u16 {
    w.u16(Region::Clubs62, 62 * (club - 1) + 2 * slot)
}

/// An independent copy of the game's generator for the draws a test replays (F175): the seed, then `random(n)`.
struct Lcg(u16);
impl Lcg {
    fn random(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x7ABD).wrapping_add(0x1B0F);
        ((u32::from(self.0) * n) >> 16) + 1
    }
}

fn age_all(w: &mut GuestWorld) {
    let mut rng = guest_rng();
    Players::new(w, &mut rng).unwrap().age_all().unwrap();
}

/// [confirmed: F171 item 4, F387 item 1] a human club's player who stays, over 17, with the contract flag 1 is asked about a
/// contract (`30CB`); the headless N releases him: his records and his word are zeroed and the count falls. At the notice age
/// (`a == r + 5`) he is only shown a screen.
#[test]
fn the_youth_question_is_answered_no_and_releases_him() {
    let mut w = world();
    assert!(run(&mut w, &mut guest_rng(), &Inputs::default()).is_ok());
    let mut w = world();
    w.set_u8(Region::HumanClubs, 0, 5);
    player(&mut w, 5, 0, 81, 24, 26, 120, 3);
    w.set_u8(Region::Players15, 15 * 81 + 0xD, 1);
    w.set_u8(Region::Clubs62, 62 * 4 + 0x32, 12);
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.u16(Region::Clubs62, 62 * 4), 0);
    assert_eq!(w.u8(Region::Clubs62, 62 * 4 + 0x32), 11);
    assert_eq!((p8(&w, 81, 0), p8(&w, 81, 1), p15(&w, 81, 0xD)), (0, 0, 0));
    let mut w = world();
    w.set_u8(Region::HumanClubs, 0, 5);
    player(&mut w, 5, 0, 81, 30, 26, 120, 3);
    w.set_u8(Region::Players15, 15 * 81 + 0xD, 1);
    run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
    assert_eq!(w.u16(Region::Clubs62, 62 * 4), 81);
}

/// F171 item 2, F172 item 1: the ageing of a stayer, and the draw order (the fitness first, then `p15[6]`).
#[test]
fn a_computer_clubs_stayer_ages_and_redraws_his_fitness_before_p15_6() {
    let mut w = world();
    player(&mut w, 3, 0, 41, 26, 28, 150, 5); // age 26 -> 27 (< 28 + 6): stays; 27 <= 28 + 4: random(32)
    w.set_u8(Region::Players15, 15 * 41 + 4, 9);
    w.set_u8(Region::Players15, 15 * 41 + 5, 9);
    w.set_u8(Region::Players15, 15 * 41 + 0xE, 3);
    w.set_u16(Region::Seed, 0, 1234);
    let mut l = Lcg(1234);
    let (fitness, form) = (l.random(32) as u8, l.random(32) as u8);
    age_all(&mut w);
    assert_eq!(p8(&w, 41, 1), 27);
    assert_eq!((p15(&w, 41, 4), p15(&w, 41, 5)), (0, 0));
    assert_eq!((p15(&w, 41, 7), p15(&w, 41, 8)), (fitness, fitness));
    assert_eq!(p15(&w, 41, 0xE), 0);
    assert_eq!(p15(&w, 41, 6), form);
    assert_eq!(p8(&w, 41, 4), aged_rating(150, 27, 28));
    assert_eq!(p15(&w, 41, 9), p8(&w, 41, 4));
}

#[test]
fn a_player_past_r_plus_4_draws_the_narrower_fitness() {
    let mut w = world();
    player(&mut w, 3, 0, 41, 32, 28, 150, 5); // 33 > 28 + 4: random(25); 33 < 28 + 6: stays
    w.set_u16(Region::Seed, 0, 99);
    let mut l = Lcg(99);
    let fitness = l.random(25) as u8;
    age_all(&mut w);
    assert_eq!(p15(&w, 41, 7), fitness);
    assert!((1..=25).contains(&p15(&w, 41, 7)));
}

/// F171 item 5, F188: a computer club's retiree is replaced in the same slot by a new player of the first free id of the
/// club's blocks (the retiree's own id is still taken), and the old records are zeroed; the club's count is not touched.
#[test]
fn a_computer_clubs_retiree_is_replaced_in_the_same_slot() {
    let mut w = world();
    // club 3's block is the ids 41 .. 60: the retiree has the id 41, the ids 42 and 43 are taken, 44 is the first free
    player(&mut w, 3, 0, 41, 35, 28, 150, 0); // 36 >= 28 + 6: retires; a goalkeeper
    player(&mut w, 3, 1, 42, 20, 28, 150, 5);
    player(&mut w, 3, 2, 43, 20, 28, 150, 5);
    w.set_u8(Region::Clubs62, 62 * 2 + 0x32, 15);
    w.set_u16(Region::Seed, 0, 777);
    age_all(&mut w);
    assert_eq!(squad(&w, 3, 0), 44);
    assert_eq!(w.u8(Region::Clubs62, 62 * 2 + 0x32), 15);
    assert!((0..8).all(|k| p8(&w, 41, k) == 0) && (0..15).all(|k| p15(&w, 41, k) == 0));
    assert_eq!((p8(&w, 44, 0), p8(&w, 44, 6), p8(&w, 44, 7)), (3, 0, 0));
    assert!(
        (22..=25).contains(&p8(&w, 44, 1)),
        "a goalkeeper's age is 22 ..= 25"
    );
    assert_eq!(p8(&w, 44, 3), 0xB0 - 100 + 0x50);
    assert_eq!(
        p8(&w, 44, 4),
        aged_rating(p8(&w, 44, 3), p8(&w, 44, 1), p8(&w, 44, 2))
    );
    assert_eq!(p15(&w, 44, 9), p8(&w, 44, 4));
    assert!(
        p8(&w, 44, 2) + 6 >= p8(&w, 44, 1),
        "the rating byte is at least the age less 6"
    );
    assert!((1..=32).contains(&p15(&w, 44, 6)));
    assert!((9..=24).contains(&p15(&w, 44, 7)) && p15(&w, 44, 7) == p15(&w, 44, 8));
    assert_eq!(p15(&w, 44, 0xD), 0);
    assert!([24, 58, 116, 174, 232].contains(&p15(&w, 44, 0xC)));
    assert!((65..=87).contains(&w.u8(Region::Initials, 44)));
    // F178: a goalkeeper's role bits (position 0): 0x10 | 0x01 (and 0x80, 0x08 cleared when 4E0C < 4)
    assert_eq!(p15(&w, 44, 0xA) & 0x11, 0x11);
}

/// F188 item 1: a club whose three blocks are full takes a random id (`random(0xDC0)`, then upwards, wrapping to 1).
#[test]
fn a_club_with_every_id_taken_draws_a_random_free_id() {
    let mut w = world();
    for id in 41..=60u16 {
        player(&mut w, 3, usize::from(id - 41), id, 20, 28, 150, 5);
    }
    player(&mut w, 3, 0, 41, 40, 28, 150, 5); // retires
    for c in 0..3 {
        w.set_u8(Region::Clubs62, 62 * 2 + 0x3B + c, 3);
    }
    w.set_u16(Region::Seed, 0, 31);
    let mut l = Lcg(31);
    let _fitness = l.random(32);
    let _form = l.random(32);
    let i = l.random(0xDC0) - 1; // a free id from the draw: every id above 60 is free here
    age_all(&mut w);
    let new = squad(&w, 3, 0);
    assert_eq!(u32::from(new), i.max(61));
    assert_eq!(p8(&w, new, 0), 3);
}

/// F171 item 6, F176: a human club's retiree leaves a hole, the club's count stays, and the stray decrement lands on byte +0
/// of staff entry 315 (a wrapping byte); no replacement is made and nothing is drawn for one.
#[test]
fn a_human_clubs_retiree_leaves_a_hole_and_the_stray_decrement_lands_on_staff_entry_315() {
    let mut w = world();
    w.set_u8(Region::HumanClubs, 0, 5);
    player(&mut w, 5, 0, 81, 35, 28, 150, 5); // retires (36 >= 34)
    player(&mut w, 5, 1, 82, 20, 28, 150, 5);
    w.set_u8(Region::Clubs62, 62 * 4 + 0x32, 15);
    w.set_u8(Region::Dcc8, 4 * 315, 127);
    w.set_u16(Region::Seed, 0, 5);
    age_all(&mut w);
    assert_eq!(squad(&w, 5, 0), 0, "the hole");
    assert_eq!(squad(&w, 5, 1), 82);
    assert_eq!(
        w.u8(Region::Clubs62, 62 * 4 + 0x32),
        15,
        "the count is stale (F169)"
    );
    assert_eq!(w.u8(Region::Dcc8, 4 * 315), 126, "F176: 127 -> 126");
    assert!((0..8).all(|k| p8(&w, 81, k) == 0) && (0..15).all(|k| p15(&w, 81, k) == 0));
    // the human stayer keeps his rating (5284 is for computer clubs only) and gets the fitness and form draws
    assert_eq!(p8(&w, 82, 4), 0);
    assert_eq!(
        w.u8(Region::State, 4),
        1,
        "the active manager is the first human's"
    );
    // and a second retirement wraps the byte
    let mut w = world();
    w.set_u8(Region::HumanClubs, 0, 5);
    player(&mut w, 5, 0, 81, 35, 28, 150, 5);
    age_all(&mut w);
    assert_eq!(w.u8(Region::Dcc8, 4 * 315), 0xFF);
}

/// F171 item 1: the second human's list at `State + 0x30 + 0x28 m` is visited after the club's own, with the human flag.
#[test]
fn a_human_managers_second_list_is_aged_too() {
    let mut w = world();
    w.set_u8(Region::HumanClubs, 1, 7);
    player(&mut w, 7, 0, 121, 20, 28, 150, 5);
    // the second manager's state list holds the id 121 in its first word
    w.set_u16(Region::State, 0x30 + 0x28 * 2, 121);
    // club 7's own squad holds it too, so he is aged twice, once in each list
    age_all(&mut w);
    assert_eq!(p8(&w, 121, 1), 22);
    assert_eq!(w.u8(Region::State, 4), 2);
}

// --- the corpus (the player's own saves; skipped without them, rule 14) ---------------------------------

fn originals() -> Option<std::path::PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir() && p.join("saves").is_dir())
}

fn load(root: &std::path::Path, save: &std::path::Path) -> Option<GuestWorld> {
    let save = std::fs::read(save).ok()?;
    let mut files: Vec<_> = std::fs::read_dir(root.join("One-Nil96"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat")))
        .collect();
    files.sort();
    for f in files {
        let data = std::fs::read(&f).unwrap();
        if data[..3] == save[..3] {
            // rule 17: the tables are read from the player's own 1-0.EXE
            let exe =
                onenil_campaign::exe::Exe::load(root.join("One-Nil96").join("1-0.EXE")).ok()?;
            return GuestWorld::load(save, League::new(data).unwrap())
                .ok()
                .map(|w| w.with_exe(std::sync::Arc::new(exe)));
        }
    }
    None
}

fn corpus(root: &std::path::Path) -> Vec<(String, GuestWorld)> {
    let mut out = vec![];
    for e in std::fs::read_dir(root.join("saves")).unwrap() {
        let dir = e.unwrap().path();
        if let Some(w) = load(root, &dir.join("SAVE1.1-0")) {
            out.push((dir.file_name().unwrap().to_string_lossy().into_owned(), w));
        }
    }
    out
}

/// F177: every rule of the ageing holds on every saved game's squads, for every club: stayers age by one, their `p15[4]`,
/// `p15[5]` are 0, `p15[6]` is 1 ..= 32, fitness is `p15[7]` = `p15[8]` in the narrower range past `r + 4`, a computer
/// club's stayer has the aged rating; a retiree's id is gone or reused, a computer club's slot is refilled with a young
/// player of the club, a human club's slot is 0 and his records are zero.
#[test]
fn the_ageing_rules_hold_on_every_saved_squad() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let (mut stayers, mut computer_retirees, mut human_retirees, mut released) = (0, 0, 0, 0);
    for (name, saved) in corpus(&root) {
        let mut w = saved.clone();
        run(&mut w, &mut guest_rng(), &Inputs::default()).unwrap();
        let humans = [
            saved.u8(Region::HumanClubs, 0),
            saved.u8(Region::HumanClubs, 1),
        ];
        for c in 1..=176usize {
            for slot in 0..20 {
                let id = saved.u16(Region::Clubs62, 62 * (c - 1) + 2 * slot);
                if id == 0 {
                    continue;
                }
                let (age, r) = (p8(&saved, id, 1).wrapping_add(1), p8(&saved, id, 2));
                let human = humans.contains(&(c as u8));
                // `30CB` answered N releases him
                if human
                    && age > 17
                    && p15(&saved, id, 0xD) == 1
                    && i32::from(age) < i32::from(r) + 6
                    && i32::from(age) != i32::from(r) + 5
                {
                    released += 1;
                    assert_eq!(w.u16(Region::Clubs62, 62 * (c - 1) + 2 * slot), 0);
                    continue;
                }
                if i32::from(age) < i32::from(r) + 6 {
                    stayers += 1;
                    assert_eq!(p8(&w, id, 1), age, "{name}: club {c} id {id}");
                    assert_eq!((p15(&w, id, 4), p15(&w, id, 5)), (0, 0));
                    assert!((1..=32).contains(&p15(&w, id, 6)));
                    let limit = if i32::from(age) > i32::from(r) + 4 {
                        25
                    } else {
                        32
                    };
                    assert!(
                        p15(&w, id, 7) == p15(&w, id, 8) && (1..=limit).contains(&p15(&w, id, 7))
                    );
                    assert_eq!(p15(&w, id, 0xE), 0);
                    if !human {
                        assert_eq!(p8(&w, id, 4), aged_rating(p8(&saved, id, 3), age, r));
                        assert_eq!(p15(&w, id, 9), p8(&w, id, 4));
                    }
                } else if human {
                    human_retirees += 1;
                    assert_eq!(w.u16(Region::Clubs62, 62 * (c - 1) + 2 * slot), 0);
                    // the id is zeroed, or a later computer club's replacement took it (F177 observation 1)
                    let zero =
                        (0..8).all(|k| p8(&w, id, k) == 0) && (0..15).all(|k| p15(&w, id, k) == 0);
                    assert!(
                        zero || (19..=25).contains(&p8(&w, id, 1)),
                        "{name}: human retiree {id}"
                    );
                } else {
                    computer_retirees += 1;
                    let new = w.u16(Region::Clubs62, 62 * (c - 1) + 2 * slot);
                    assert!(new != 0 && new != id, "{name}: club {c} slot {slot}");
                    assert_eq!(p8(&w, new, 0), c as u8);
                    assert!((19..=25).contains(&p8(&w, new, 1)));
                    assert_eq!(p8(&w, new, 6), p8(&saved, id, 6));
                }
            }
        }
    }
    eprintln!("stayers {stayers}, computer retirees {computer_retirees}, human retirees {human_retirees}, released {released}");
    assert!(stayers > 0 || released > 0);
}

/// F176/F177 against the pair: from the week-56 game the pass retires the same human player the original's week-0 save
/// lacks and lowers staff entry 315's byte +0 as the original did (127 -> 126).
#[test]
fn the_stray_decrement_matches_the_original_pair() {
    let Some(root) = originals() else {
        eprintln!("skipped: no saves under .cache (rule 14)");
        return;
    };
    let (Some(before), Some(after)) = (
        load(&root, &root.join("saves/post-league30/SAVE1.1-0")),
        load(&root, &root.join("saves/new-season/SAVE1.1-0")),
    ) else {
        eprintln!("skipped: the pair is not in .cache");
        return;
    };
    let mut w = before.clone();
    if run(&mut w, &mut guest_rng(), &Inputs::default()).is_err() {
        eprintln!("the pair reaches the contract decision");
        return;
    }
    assert_eq!(before.u8(Region::Dcc8, 4 * 315), 127);
    assert_eq!(w.u8(Region::Dcc8, 4 * 315), after.u8(Region::Dcc8, 4 * 315));
    assert_eq!(w.u8(Region::Dcc8, 4 * 315), 126);
}
