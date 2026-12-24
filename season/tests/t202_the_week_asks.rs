//! [designed: T202] "The week asks": the shipped game's first offer for a human's player (week 6, player 2590, O11). Asked
//! and answered as the owner's decision says, a week is the headless one in draws and image; accepted, it sells him once.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::ask::{self, Question, Reply, Said};
use onenil_season::machine::Machine;
use onenil_season::season_end::players;
use onenil_season::week::finance::WageTables;
use onenil_season::week::{blank_world, human_contracts, managers, menu};
use onenil_season::{guest_rng, GameRng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// One week asked of an answerer that says `key` to every question; the questions, the draws and the image.
fn week(machine: &Machine, rng: &GameRng, key: u8) -> (Vec<Question>, usize, Vec<u8>) {
    let (mut machine, mut rng) = (machine.clone(), rng.clone());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    rng.attach_trace();
    ask::with(
        move |question, _| {
            log.lock().unwrap().push(question.clone());
            Reply::Key(key)
        },
        || machine.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    menu::return_to_menu(&mut machine.world);
    let draws = rng.take_trace().unwrap().len();
    let asked = asked.lock().unwrap().clone();
    (asked, draws, machine.world.to_save_bytes())
}

#[test]
fn an_offer_is_asked_and_its_yes_sells_the_player_once() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut machine = Machine::load(exe, league, save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for _ in 1..=5 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    // headless, with nobody asked
    let (mut plain, mut plain_rng) = (machine.clone(), rng.clone());
    plain_rng.attach_trace();
    plain.advance(&mut plain_rng, &Inputs::default()).unwrap();
    menu::return_to_menu(&mut plain.world);
    let draws = plain_rng.take_trace().unwrap().len();

    let (asked, said_no_draws, said_no) = week(&machine, &rng, ask::NO);
    let offer = asked
        .iter()
        .find(|q| matches!(q, Question::Offer { player: 2590, .. }))
        .cloned()
        .unwrap_or_else(|| panic!("week 6 offers for 2590: {asked:?}"));
    assert_eq!(said_no_draws, draws);
    assert!(
        said_no == plain.world.to_save_bytes(),
        "the answered week differs"
    );

    let (asked, _, sold) = week(&machine, &rng, b'y');
    let offers = asked
        .iter()
        .filter(|q| matches!(q, Question::Offer { player: 2590, .. }))
        .count();
    assert_eq!(offers, 1);
    assert!(sold != said_no);
    let Question::Offer { buyer, amount, .. } = offer else {
        unreachable!()
    };
    // he is at the buyer's, and the offer stands once in the manager's players-sold row (moved by the statement or still
    // pending)
    let after = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        sold,
    )
    .unwrap();
    assert_eq!(after.world.u8(Region::Players8, 8 * 2590), buyer);
    let row =
        |world: &onenil_campaign::guest::GuestWorld, at: usize| world.i32(Region::Managers, at);
    let kept = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        said_no,
    )
    .unwrap();
    let money = |world| row(world, 0x2A) + row(world, 0x2E);
    assert_eq!(money(&after.world) - money(&kept.world), amount);
}

/// The shipped game as loaded, and its generator.
fn shipped(root: &Path) -> (Machine, GameRng) {
    let dir = root.join("One-Nil96");
    let mut machine = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        std::fs::read(dir.join("SAVE1.1-0")).unwrap(),
    )
    .unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    (machine, guest_rng())
}

/// One week with nobody asked.
fn headless_week(machine: &mut Machine, rng: &mut GameRng) {
    machine.advance(rng, &Inputs::default()).unwrap();
    menu::return_to_menu(&mut machine.world);
}

/// One week asked of `answer`: the questions and the world after it.
fn asked_week(
    machine: &Machine,
    rng: &GameRng,
    answer: impl Fn(&Question) -> Reply + Send + 'static,
) -> (Vec<Question>, Machine) {
    let (mut machine, mut rng) = (machine.clone(), rng.clone());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    ask::with(
        move |question, _| {
            log.lock().unwrap().push(question.clone());
            answer(question)
        },
        || headless_week(&mut machine, &mut rng),
    );
    let asked = asked.lock().unwrap().clone();
    (asked, machine)
}

/// The weeks left of a player's contract and his leaving mark (`p15+0xC`, `p15+0xD`).
fn contract(machine: &Machine, player: u16) -> (u8, u8) {
    let at = 15 * usize::from(player);
    (
        machine.world.u8(Region::Players15, at + 0xC),
        machine.world.u8(Region::Players15, at + 0xD),
    )
}

/// Every week of the first season, each question answered with its own headless reply, is the week nobody is asked
/// about; the ten-weeks notice and the run-out contract are both among them.
#[test]
fn a_season_answered_headless_is_the_season_nobody_is_asked_about() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let (mut plain, mut plain_rng) = shipped(&root);
    let (mut answered, mut answered_rng) = (plain.clone(), plain_rng.clone());
    plain_rng.attach_trace();
    answered_rng.attach_trace();
    let asked = Arc::new(Mutex::new(Vec::new()));
    for week in 1..=60 {
        headless_week(&mut plain, &mut plain_rng);
        let log = asked.clone();
        ask::with(
            move |question, _| {
                log.lock().unwrap().push(question.clone());
                question.headless()
            },
            || headless_week(&mut answered, &mut answered_rng),
        );
        assert!(
            answered.world.to_save_bytes() == plain.world.to_save_bytes(),
            "week {week} differs"
        );
    }
    assert_eq!(
        answered_rng.take_trace().unwrap().len(),
        plain_rng.take_trace().unwrap().len()
    );
    let asked = asked.lock().unwrap();
    assert!(asked.iter().any(|q| matches!(q, Question::TenWeeks { .. })));
    assert!(asked.iter().any(|q| matches!(q, Question::Contract { .. })));
    assert!(asked.contains(&Question::MonthAward));
}

/// [confirmed: F326] week 5's run-out contract (player 2596): confirmed as offered he is signed; left, he is marked to go.
#[test]
fn a_run_out_contract_is_signed_or_left() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let (mut machine, mut rng) = shipped(&root);
    for _ in 1..5 {
        headless_week(&mut machine, &mut rng);
    }
    let (asked, signed) = asked_week(&machine, &rng, Question::headless);
    assert!(
        asked
            .iter()
            .any(|q| matches!(q, Question::Contract { player: 2596, .. })),
        "{asked:?}"
    );
    let (asked, left) = asked_week(&machine, &rng, |q| match q {
        Question::Contract { .. } => Reply::Leave,
        q => q.headless(),
    });
    let confirmations = asked
        .iter()
        .filter(|q| matches!(q, Question::Contract { player: 2596, .. }))
        .count();
    assert_eq!(confirmations, 1);
    assert_ne!(contract(&signed, 2596).1, 2);
    assert!(contract(&signed, 2596).0 > 0);
    assert_eq!(contract(&left, 2596), (0, 2));
}

/// [confirmed: F326 item 4] week 15's ten-weeks notice (player 2595): N leaves the contract, Y opens the contract screen.
#[test]
fn ten_weeks_left_opens_the_contract_screen_on_yes() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let (mut machine, mut rng) = shipped(&root);
    for _ in 1..15 {
        headless_week(&mut machine, &mut rng);
    }
    let notice = |q: &Question| matches!(q, Question::TenWeeks { player: 2595 });
    let screen = |q: &Question| matches!(q, Question::Contract { player: 2595, .. });
    let (asked, no) = asked_week(&machine, &rng, Question::headless);
    assert!(asked.iter().any(notice), "{asked:?}");
    assert!(!asked.iter().any(screen));
    assert_eq!(contract(&no, 2595).0, 10);
    let (asked, yes) = asked_week(&machine, &rng, |q| match q {
        Question::TenWeeks { .. } => Reply::Key(b'y'),
        q => q.headless(),
    });
    assert!(asked.iter().any(screen), "{asked:?}");
    assert!(contract(&yes, 2595).0 > 10);
}

/// A blank world with the first human manager at club 5 and one player of theirs (id 81, `age`, rating byte 26, wage
/// code 120, contract flag 1), over synthetic tables (no original byte): the shipped game's first season reaches neither
/// of the two youth questions.
fn youth(age: u8) -> GuestWorld {
    let classes: Vec<u8> = (65..=87u8).filter(|c| ![81, 85].contains(c)).collect();
    let mut names = vec![21u8];
    names.extend(&classes);
    let exe = Exe::synthetic(&[
        (0x2DC, &[0; 256]),
        (0x9828, &[1; 512]),
        (0x12E2, &names),
        (0x1312, &[21, 24]),
        (0x12CE, &[26, 29]),
        (0x1313, &[24, 58, 116, 174, 232]),
    ]);
    let mut w = blank_world().with_exe(Arc::new(exe));
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
    }
    w.set_u8(Region::HumanClubs, 0, 5);
    w.set_u16(Region::Clubs62, 62 * 4, 81);
    w.set_u8(Region::Clubs62, 62 * 4 + 0x32, 12);
    for (k, v) in [5, age, 26, 120, 120, 7, 3, 3].into_iter().enumerate() {
        w.set_u8(Region::Players8, 8 * 81 + k, v);
    }
    w.set_u8(Region::Players15, 15 * 81 + 0xD, 1);
    w
}

/// `run` asked with `answer`: its result, the questions and the world after it.
fn asked_of<R>(
    mut world: GuestWorld,
    answer: impl FnMut(&Question) -> Reply + Send + 'static,
    run: impl FnOnce(&mut GuestWorld) -> R,
) -> (R, Vec<Question>, GuestWorld) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    let mut answer = answer;
    let result = ask::with(
        move |question, _| {
            log.lock().unwrap().push(question.clone());
            answer(question)
        },
        || run(&mut world),
    );
    let asked = asked.lock().unwrap().clone();
    (result, asked, world)
}

/// [confirmed: F171 item 4, F648] `30CB` at the season's end: yes opens the contract screen, where a confirmed offer
/// keeps the youth and a screen left marks them to go; no releases them (`t194_players.rs`).
#[test]
fn a_youth_kept_at_the_seasons_end_is_offered_a_contract() {
    let season_end = |w: &mut GuestWorld| players::run(w, &mut guest_rng(), &Inputs::default());
    let yes = |q: &Question| match q {
        Question::KeepYouth { .. } => Reply::Key(b'y'),
        q => q.headless(),
    };
    let (result, asked, signed) = asked_of(youth(24), yes, season_end);
    result.unwrap();
    assert_eq!(asked[0], Question::KeepYouth { player: 81 });
    assert!(matches!(asked[1], Question::Contract { player: 81, .. }));
    // [confirmed: F624 section 1] the verdict and the end screen are told
    assert!(matches!(
        asked[2],
        Question::ContractTold {
            said: Said::Accepted,
            ..
        }
    ));
    assert!(matches!(
        asked[3],
        Question::ContractOver { agreed: true, .. }
    ));
    assert_eq!(asked.len(), 4);
    assert_eq!(signed.u16(Region::Clubs62, 62 * 4), 81);
    assert_eq!(signed.u8(Region::Players15, 15 * 81 + 0xD), 0);
    assert!(signed.u8(Region::Players15, 15 * 81 + 0xC) > 0);
    let (result, _, left) = asked_of(
        youth(24),
        move |q| match q {
            Question::Contract { .. } => Reply::Leave,
            q => yes(q),
        },
        season_end,
    );
    result.unwrap();
    assert_eq!(left.u16(Region::Clubs62, 62 * 4), 81);
    assert_eq!(left.u8(Region::Players15, 15 * 81 + 0xD), 2);
}

/// [confirmed: F479 item 5, F648] `3B6B`, the run-out contract of a player under 18: below the demand it is asked again,
/// at the demand they are signed, left (Esc) they are released.
#[test]
fn a_trial_youths_wage_is_asked_until_it_is_enough() {
    let pass = |w: &mut GuestWorld| {
        let tables = WageTables::from_world(w).unwrap();
        let mut list = Vec::new();
        let mut ask = human_contracts::accept_default;
        human_contracts::squad_pass(w, &mut guest_rng(), &tables, 1, &[81], &mut ask, &mut list)
    };
    let mut world = youth(17);
    world.set_u8(Region::Players15, 15 * 81 + 0xC, 1);
    let mut low = true;
    let (result, asked, signed) = asked_of(
        world.clone(),
        move |q| match q {
            Question::Trial { demanded, .. } if std::mem::take(&mut low) => {
                Reply::Wage(demanded - 1)
            }
            Question::Trial { demanded, .. } => Reply::Wage(*demanded),
            q => q.headless(),
        },
        pass,
    );
    result.unwrap();
    let Question::Trial {
        player: 81,
        offered: 120,
        demanded,
    } = asked[0]
    else {
        panic!("{asked:?}")
    };
    // [confirmed: F648 section 2] asked again below the demand, then the signing is told
    assert_eq!(asked.len(), 3);
    assert_eq!(
        asked[2],
        Question::YouthSigned {
            player: 81,
            wage: demanded
        }
    );
    assert_eq!(signed.u16(Region::Clubs62, 62 * 4), 81);
    assert_eq!(signed.u8(Region::Players15, 15 * 81 + 9), demanded);
    assert_eq!(signed.u8(Region::Players15, 15 * 81 + 0xD), 1);
    let (result, _, left) = asked_of(world, Question::headless, pass);
    result.unwrap();
    assert_eq!(left.u16(Region::Clubs62, 62 * 4), 0);
    assert_eq!(left.u8(Region::Clubs62, 62 * 4 + 0x32), 11);
}

/// [confirmed: F625, F316, F255] the first job offer of the shipped game (in its second season): N goes on, Y is the
/// move to the other club (`01EF:38C0`), and the offer is cleared either way.
#[test]
fn a_job_offer_taken_moves_the_manager() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let (mut machine, mut rng) = shipped(&root);
    for _ in 1..=80 {
        let before = (machine.clone(), rng.clone());
        let (asked, _) = asked_week(&before.0, &before.1, Question::headless);
        if let Some(&Question::Job { manager, club }) =
            asked.iter().find(|q| matches!(q, Question::Job { .. }))
        {
            let old = machine
                .world
                .u8(Region::HumanClubs, usize::from(manager) - 1);
            let result = ask::with(
                |q, _| match q {
                    Question::Job { .. } => Reply::Key(b'y'),
                    q => q.headless(),
                },
                || machine.advance(&mut rng, &Inputs::default()).map(|_| ()),
            );
            result.unwrap();
            let m = usize::from(manager);
            assert_ne!(old, club);
            assert_eq!(machine.world.u8(Region::HumanClubs, m - 1), club);
            assert_eq!(machine.world.u8(Region::State, 0x18 + m), 0);
            return;
        }
        headless_week(&mut machine, &mut rng);
    }
    panic!("no job offer in 80 weeks");
}

/// [confirmed: F240, F645] week 58's question, asked in the middle of the week: Y gives the seasonal game the answer
/// fixed beforehand gives and changes nothing of the game; N gives none.
#[test]
fn the_seasonal_save_is_asked_in_week_58() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let (mut machine, mut rng) = shipped(&root);
    for _ in 1..=80 {
        let (asked, no) = asked_week(&machine, &rng, Question::headless);
        if !asked.contains(&Question::SaveSeason) {
            headless_week(&mut machine, &mut rng);
            continue;
        }
        let (mut fixed, mut fixed_rng) = (machine.clone(), rng.clone());
        let inputs = Inputs {
            answers: vec![b'y'],
            ..Inputs::default()
        };
        let want = fixed.advance(&mut fixed_rng, &inputs).unwrap().seasonal;
        let got = ask::with(
            |q, _| match q {
                Question::SaveSeason => Reply::Key(b'y'),
                q => q.headless(),
            },
            || machine.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        menu::return_to_menu(&mut machine.world);
        assert!(want.is_some());
        assert!(got.seasonal == want, "the seasonal game differs");
        assert!(machine.world.to_save_bytes() == no.world.to_save_bytes());
        return;
    }
    panic!("no season's end in 80 weeks");
}

/// [confirmed: F171 item 4, F648] the retiring and retired boxes are stops; the retired player's box is over his records.
#[test]
fn the_retiring_and_retired_boxes_stop_the_season_end() {
    for (age, want) in [
        (30, Question::Retiring { player: 81 }),
        (31, Question::Retired { player: 81 }),
    ] {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        ask::with(
            move |question, world| {
                let age = world.u8(Region::Players8, 8 * 81 + 1);
                log.lock().unwrap().push((question.clone(), age));
                question.headless()
            },
            || players::run(&mut youth(age), &mut guest_rng(), &Inputs::default()),
        )
        .unwrap();
        assert_eq!(*seen.lock().unwrap(), [(want, age + 1)]);
    }
}

/// [confirmed: F322, F648] the debt notice stops the week when someone is newly listed, after the marking; not again.
#[test]
fn the_debt_notice_stops_the_week_once() {
    let debt = |w: &mut GuestWorld| managers::run(w, &mut guest_rng(), &Inputs::default());
    let mut world = youth(24);
    world.set_u8(Region::Players15, 15 * 81 + 0xC, 20);
    world.set_i32(Region::Managers, 0x52, -100_000_000);
    let (result, asked, world) = asked_of(world, Question::headless, debt);
    result.unwrap();
    assert_eq!(asked, [Question::Debt { manager: 1 }]);
    assert_eq!(world.u8(Region::Players15, 15 * 81 + 0xD), 2);
    let (result, asked, _) = asked_of(world, Question::headless, debt);
    result.unwrap();
    assert!(asked.is_empty(), "{asked:?}");
}

/// [confirmed: F625, F648, F582] the keys a question ignores leave it asked (Return at "(Y/N)", Escape too at the job
/// offer); a player below 18 is refused the contract screen before it draws; the screen keeps the terms as left.
#[test]
fn ignored_keys_the_young_and_the_next_round() {
    let season_end = |w: &mut GuestWorld| players::run(w, &mut guest_rng(), &Inputs::default());
    let mut keys = vec![b'n', b'\r'];
    let (result, asked, _) = asked_of(
        youth(24),
        move |q| match q {
            Question::KeepYouth { .. } => Reply::Key(keys.pop().unwrap()),
            q => q.headless(),
        },
        season_end,
    );
    result.unwrap();
    assert_eq!(asked, vec![Question::KeepYouth { player: 81 }; 2]);
    let mut world = youth(17);
    world.set_u8(Region::Players15, 15 * 81 + 0xC, 11);
    let seed = world.u16(Region::Seed, 0);
    let (result, asked, world) = asked_of(
        world,
        |_| Reply::Key(b'y'),
        |w| {
            let tables = WageTables::from_world(w).unwrap();
            let mut list = Vec::new();
            let mut ask = human_contracts::accept_default;
            human_contracts::squad_pass(w, &mut guest_rng(), &tables, 1, &[81], &mut ask, &mut list)
        },
    );
    result.unwrap();
    // a player below 18 is told so before the screen is drawn
    assert_eq!(
        asked,
        [
            Question::TenWeeks { player: 81 },
            Question::ContractTold {
                player: 81,
                offer: None,
                said: Said::Under18
            }
        ]
    );
    assert_eq!(world.u16(Region::Seed, 0), seed);
    // the first round refused: the second starts with the terms left
    let mut world = youth(24);
    world.set_u8(Region::Players15, 15 * 81 + 0xC, 1);
    let mut first = true;
    let (result, asked, _) = asked_of(
        world,
        move |q| match q {
            Question::Contract { offer, .. } if std::mem::take(&mut first) => {
                let mut low = offer.clone();
                (low.offered, low.fee, low.demanded) = (1, 0, 200);
                Reply::Contract(low)
            }
            Question::Contract { .. } => Reply::Leave,
            q => q.headless(),
        },
        |w| {
            let tables = WageTables::from_world(w).unwrap();
            let mut list = Vec::new();
            let mut ask = human_contracts::accept_default;
            human_contracts::squad_pass(w, &mut guest_rng(), &tables, 1, &[81], &mut ask, &mut list)
        },
    );
    result.unwrap();
    let [Question::Contract { offer: one, .. }, Question::ContractTold {
        said: Said::Refused(_),
        ..
    }, Question::Contract { offer: two, .. }] = &asked[..]
    else {
        panic!("{asked:?}")
    };
    assert!(one.offered != 1);
    assert_eq!((two.offered, two.fee), (1, 0));
}
