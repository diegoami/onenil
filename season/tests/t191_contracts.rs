//! T191: the human's contracts (F207). Synthetic worlds and tables; the witnessed renewals read the player's own files.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::guest_rng;
use onenil_season::week::blank_world;
use onenil_season::week::finance::{diff_tables, WageTables};
use onenil_season::week::human_contracts::{
    accept_default, chairman_refuses, fee, hire_bonus, human_branch, judge, new_offer,
    own_club_gate, payoff, post_hire, release, renegotiate, sign, signing_fee, squad_pass,
    step_fee, Offer, Refusal,
};
use onenil_season::Unported;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn world() -> GuestWorld {
    let mut w = blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::State, 4, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    w.set_u16(Region::Clubs62, 0x30, 1);
    w.set_u8(Region::Dcc8, 4 + 2, 100);
    w.set_u8(Region::Clubs62, 0x33, 100);
    w.set_u8(Region::Clubs62, 0x36, 10); // the facility is 1,820,000 (T181's arithmetic)
                                         // player 5 of another club (2): age 30 over the rating byte 25, code 160, counter 5
    w.set_u8(Region::Players8, 40, 2);
    w.set_u8(Region::Players8, 41, 30);
    w.set_u8(Region::Players8, 42, 25);
    w.set_u8(Region::Players8, 44, 160);
    w.set_u8(Region::Players15, 75 + 0xC, 5);
    w.set_i32(Region::Managers, 0x52, 452_000);
    w
}

/// [confirmed: F207 item 2] the screen's starting state: the length 1 when the age exceeds the rating byte, the offered code the player's,
/// the demanded code within 6 of it, the fee 100 times the wage word, the rounds 3 ... 5 (`random(3) + 2`).
#[test]
fn the_offer_state() {
    let t = diff_tables();
    for seed in 0..100u16 {
        let mut w = world();
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), seed);
        let o = new_offer(&mut w, &mut rng, &t, 5, false);
        assert_eq!(
            (o.length, o.offered),
            (1, 160),
            "age over the rating: one year, no draw"
        );
        assert!(
            (155..=165).contains(&o.demanded),
            "the code plus random(6) less random(6)"
        );
        assert_eq!(o.fee, fee(&t, 160));
        assert!((3..=5).contains(&o.rounds), "random(3) + 2");
    }
    // age at or under the rating draws the length 1 ... 4
    let mut w = world();
    w.set_u8(Region::Players8, 41, 20);
    let lengths: std::collections::BTreeSet<_> = (0..200u16)
        .map(|s| {
            let mut x = w.clone();
            let mut rng = guest_rng();
            rng.set_seed(x.image_mut(), s);
            new_offer(&mut x, &mut rng, &t, 5, false).length
        })
        .collect();
    assert_eq!(lengths.into_iter().collect::<Vec<_>>(), vec![1, 2, 3, 4]);
}

/// [confirmed: F207 item 2] a contract above 10 weeks starts the offered code at the larger of the two; the fee is waived for the human's own player with a year or more left.
#[test]
fn the_codes_and_the_waived_fee() {
    let t = diff_tables();
    let mut w = world();
    w.set_u8(Region::Players15, 75 + 0xC, 30);
    w.set_u8(Region::Players15, 75 + 9, 170);
    let mut rng = guest_rng();
    let o = new_offer(&mut w, &mut rng, &t, 5, false);
    assert_eq!(o.offered, 170);
    assert!(
        o.demanded >= 170,
        "above 10 weeks the demand is at least the offered code"
    );
    assert_eq!(signing_fee(&t, 160, 58, true), 0);
    assert_eq!(signing_fee(&t, 160, 57, true), fee(&t, 160));
    assert_eq!(signing_fee(&t, 160, 58, false), fee(&t, 160));
}

/// [confirmed: F207 item 4] the three refusals: money, internationals, the chairman; the answer that passes is signed and posts its fee only.
#[test]
fn the_refusals_and_the_posting() {
    let t = diff_tables();
    let mut w = world();
    let mut rng = guest_rng();
    let offer = new_offer(&mut w, &mut rng, &t, 5, false);
    let mut good = offer.clone();
    good.demanded = 4; // nothing demanded
    good.offered = 200;
    assert_eq!(judge(&w, &t, 1, 5, &good, false, 0), None);
    let mut poor = good.clone();
    poor.offered = 0;
    poor.demanded = 255;
    assert_eq!(judge(&w, &t, 1, 5, &poor, false, 0), Some(Refusal::Money));
    // internationals: a code above 0xB4, no clause, the byte +5 not 8
    w.set_u8(Region::Players8, 44, 0xB5);
    let mut intl = good.clone();
    intl.clause = false;
    assert_eq!(
        judge(&w, &t, 1, 5, &intl, false, 0),
        Some(Refusal::Internationals)
    );
    w.set_u8(Region::Players8, 45, 8);
    assert_eq!(
        judge(&w, &t, 1, 5, &intl, false, 0),
        None,
        "a player of nationality 8 needs no clause"
    );
    // the chairman: the funds' room is the overdraft facility plus 20,000
    w.set_i32(Region::Managers, 0x52, -1_830_000);
    assert!(chairman_refuses(&w, 1, 30_000));
    assert!(
        !chairman_refuses(&w, 1, 10_000),
        "-1,840,000 is the limit itself"
    );
    assert_eq!(
        judge(&w, &t, 1, 5, &good, false, 30_000),
        Some(Refusal::Chairman)
    );
    // signing: the length in weeks, the code, the clause, the mark cleared, the fee alone posted
    let mut w = world();
    w.set_u8(Region::Players15, 75 + 0xD, 2);
    let mut a = good.clone();
    a.length = 3;
    a.fee = 12_345;
    sign(&mut w, 1, 5, &a);
    assert_eq!(w.u8(Region::Players15, 75 + 0xC), 3 * 58);
    assert_eq!(
        (
            w.u8(Region::Players15, 75 + 9),
            w.u8(Region::Players15, 75 + 0xD)
        ),
        (200, 0)
    );
    assert_eq!(w.i32(Region::Managers, 0x3A), 12_345);
}

/// [confirmed: F207 item 4, F476, F204 items 1-2] a player of the human's own club passes unless `p8[4] - 0x50` is greater than `265B(club)`, that is
/// `0xB1 - rank + 0x10 - place`; a refusal uses the rounds all at once; the fee keys stay within 0 ... 1,000,000.
#[test]
fn the_own_club_gate_and_the_fee_keys() {
    let t = diff_tables();
    let mut w = world();
    w.set_u8(Region::Players8, 40, 1); // the human's own club
    w.set_u8(Region::Clubs62, 0x33, 100);
    w.set_u8(Region::Clubs62, 0x36, 11); // 265B = 0xB1 - 100 + 0x10 - 11 = 82
    for (level, refused) in [
        (0x50u8 + 81, false),
        (0x50 + 82, false),
        (0x50 + 83, true),
        (0, false),
    ] {
        w.set_u8(Region::Players8, 44, level);
        assert_eq!(own_club_gate(&w, 5, 1), refused, "level {level}");
    }
    w.set_u8(Region::Players8, 44, 0x50 + 83);
    let good = Offer {
        length: 1,
        offered: 255,
        demanded: 4,
        clause: true,
        fee: 1_000_000,
        demanded_fee: 0,
        rounds: 4,
    };
    assert_eq!(
        judge(&w, &t, 1, 5, &good, true, 0),
        Some(Refusal::OwnClub),
        "the gate comes first"
    );
    let mut asked = 0;
    let signed = renegotiate(&mut w, &mut guest_rng(), &t, 1, 5, 0, &mut |o| {
        asked += 1;
        Some(o.clone())
    });
    assert_eq!(
        (signed, asked),
        (Ok(false), 1),
        "the gate uses every round at once"
    );
    assert_eq!(step_fee(999_995, 10), 1_000_000);
    assert_eq!(step_fee(5, -10), 0);
    // a player of another club: the default offer is judged until the rounds are used
    let mut w = world();
    assert!(
        renegotiate(&mut w, &mut guest_rng(), &t, 1, 5, 0, &mut |o| Some(
            onenil_season::week::human_contracts::Offer {
                demanded: 4,
                ..o.clone()
            }
        ))
        .unwrap()
    );
    assert_eq!(
        renegotiate(
            &mut world(),
            &mut guest_rng(),
            &t,
            1,
            0,
            0,
            &mut accept_default
        ),
        Ok(false),
        "player 0: nothing"
    );
    assert_eq!(
        renegotiate(&mut world(), &mut guest_rng(), &t, 1, 5, 0, &mut |_| None),
        Ok(false),
        "leaving the screen"
    );
}

/// [confirmed: F207 items 7-8] the pay-off, the staff hire's bonus and the release's stop.
#[test]
fn the_payoff_the_hire_bonus_and_the_release() {
    let t = diff_tables();
    assert_eq!(payoff(&t, 100, 0), 0);
    assert_eq!(payoff(&t, 100, 10), i32::from(t.wage(100)) * 10);
    let mut w = world();
    // [confirmed: F563 item 1, `2DA8`] an entry without a team costs nothing to sign
    w.set_u8(Region::Dcc8, 4 * 9 + 3, 2);
    w.set_u8(Region::Dcc8, 4 * 9 + 2, 50);
    let cost = i32::from(t.role_cost[2]) * 50;
    assert_eq!(hire_bonus(&w, &t, 9), 0, "unemployed");
    w.set_u8(Region::Dcc8, 4 * 9, 3);
    assert_eq!(hire_bonus(&w, &t, 9), cost * 58);
    assert_eq!(hire_bonus(&w, &t, 0), 0, "an empty entry");
    post_hire(&mut w, &t, 1, 9);
    assert_eq!(w.i32(Region::Managers, 0x3A), cost * 58);
    assert_eq!(release(&mut w, 5), Err(Unported("1B55:67BD")));
}

/// [confirmed: F207 item 9] the weekly pass: a counter falls by one; the 10-week notice and a young player's end are unread and restore the world;
/// a contract that ends opens the screen and, unsigned, is marked.
#[test]
fn the_weekly_pass_over_a_squad() {
    let t = diff_tables();
    let mut w = world();
    w.set_u8(Region::Players15, 75 + 0xC, 20);
    squad_pass(
        &mut w,
        &mut guest_rng(),
        &t,
        1,
        &[5, 0, 99],
        &mut accept_default,
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(w.u8(Region::Players15, 75 + 0xC), 19);
    // 11 weeks: the notice at 10 is answered N: only the counter falls, no draw, no mark
    let mut w = world();
    w.set_u8(Region::Players15, 75 + 0xC, 11);
    let mut expected = w.clone();
    expected.set_u8(Region::Players15, 75 + 0xC, 10);
    let mut rng = guest_rng();
    rng.attach_trace();
    squad_pass(
        &mut w,
        &mut rng,
        &t,
        1,
        &[5],
        &mut |_| panic!("no contract screen at ten weeks"),
        &mut Vec::new(),
    )
    .unwrap();
    assert!(rng.take_trace().unwrap().is_empty());
    assert_eq!(w, expected);
    // 1 week left, age 30: the screen; refused for want of money, he is marked
    let mut w = world();
    w.set_u8(Region::Players15, 75 + 0xC, 1);
    squad_pass(
        &mut w,
        &mut guest_rng(),
        &t,
        1,
        &[5],
        &mut |o| {
            Some(onenil_season::week::human_contracts::Offer {
                offered: 0,
                demanded: 255,
                ..o.clone()
            })
        },
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(
        (
            w.u8(Region::Players15, 75 + 0xC),
            w.u8(Region::Players15, 75 + 0xD)
        ),
        (0, 2)
    );
    // a young player's last week: the wage screen draws the demand twice, and Esc releases him
    let mut w = world();
    w.set_u8(Region::Players8, 41, 17);
    w.set_u8(Region::Players15, 75 + 0xC, 1);
    w.set_u16(Region::Clubs62, 0, 5);
    w.set_u8(Region::Clubs62, 0x32, 12);
    let mut rng = guest_rng();
    rng.attach_trace();
    squad_pass(
        &mut w,
        &mut rng,
        &t,
        1,
        &[5],
        &mut |_| panic!("not the senior contract screen"),
        &mut Vec::new(),
    )
    .unwrap();
    let draws: Vec<(String, u16)> = rng
        .take_trace()
        .unwrap()
        .into_iter()
        .map(|r| (r.site, r.n))
        .collect();
    assert_eq!(
        draws,
        [("1B55:49F4".to_string(), 6), ("1B55:49FC".to_string(), 6)]
    );
    assert_eq!(
        (
            w.u8(Region::Players8, 41),
            w.u8(Region::Players15, 75 + 0xD)
        ),
        (0, 0)
    );
    assert_eq!(w.u16(Region::Clubs62, 0), 0);
    assert_eq!(w.u8(Region::Clubs62, 0x32), 11);
}

/// [confirmed: F326 items 3-5] `DS:D142[m]`, when not 0, is listed first, whatever the week's parity; a marked player who is
/// `D142[k]` is not listed a second time; with 0 (no match watched) the parity rule alone lists him.
#[test]
fn the_best_player_of_the_last_match_is_listed_first() {
    let t = diff_tables();
    let mut w = world();
    // the human club 1 holds players 5 and 6, both marked, of this week's parity, with fitness above 0
    w.set_u16(Region::Clubs62, 0, 5);
    w.set_u16(Region::Clubs62, 2, 6);
    for id in [5usize, 6] {
        w.set_u8(Region::Players8, 8 * id, 1);
        w.set_u8(Region::Players15, 15 * id + 0xD, 2);
        w.set_u8(Region::Players15, 15 * id + 8, 1);
        w.set_u8(Region::Players15, 15 * id + 0xC, 0);
    }
    let listed = |w: &GuestWorld, best: [u16; 2]| {
        let mut list = Vec::new();
        human_branch(&mut w.clone(), &mut guest_rng(), &t, 1, &mut list, best).unwrap();
        list
    };
    assert_eq!(listed(&w, [0, 0]), [5, 6]);
    assert_eq!(listed(&w, [6, 0]), [6, 5]);
    // the other parity: only the best player is listed
    w.set_u8(Region::State, 0, 1);
    assert_eq!(listed(&w, [6, 0]), [6]);
    assert_eq!(listed(&w, [0, 6]), Vec::<u16>::new());
}

// ---- the witnessed default renewals, from the player's own executable ----

fn exe() -> Option<Exe> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"));
    let path = root.join("One-Nil96/1-0.EXE");
    path.is_file().then(|| Exe::load(path).unwrap())
}

/// [confirmed: F207, `runs/T210`] the two renewals of the ten saves: player 2596 (week 4 to 5: counter 1 to 58, code 217 to 215, age 29 over the
/// rating byte 26, the fee 190,000 = 100 x W[215]) and player 2592 (renewed at week 27, age 35 over 29, code 176 kept, counter 2 to 53 by week 32): both
/// length 1 with the offered code the rating code. The offer and the posting are re-derived; the acceptance of a player of the human's own club
/// passes the gate (`BAF6`/`7B19`), shown on the shipped save by `the_two_witnessed_renewals_pass_the_gate_on_the_shipped_save`.
#[test]
fn the_two_witnessed_default_renewals() {
    let Some(exe) = exe() else {
        eprintln!("skipped: no One-Nil96/1-0.EXE");
        return;
    };
    let mut w = world().with_exe(Arc::new(exe));
    let t = WageTables::from_world(&w).unwrap();
    for (age, rating, code, old_code, counter, expect_fee) in [
        (29u8, 26u8, 215u8, 217u8, 1u8, Some(190_000)),
        (35, 29, 176, 176, 0, None),
    ] {
        w.set_u8(Region::Players8, 40, 1); // the human's own club
        w.set_u8(Region::Players8, 41, age);
        w.set_u8(Region::Players8, 42, rating);
        w.set_u8(Region::Players8, 44, code);
        w.set_u8(Region::Players15, 75 + 9, old_code);
        w.set_u8(Region::Players15, 75 + 0xC, counter);
        w.set_i32(Region::Managers, 0x3A, 0);
        let mut rng = guest_rng();
        let offer = new_offer(&mut w, &mut rng, &t, 5, true);
        assert_eq!(
            (offer.length, offer.offered),
            (1, code),
            "one year, the rating code offered"
        );
        if let Some(f) = expect_fee {
            assert_eq!(offer.fee, f, "the fee is 100 x W[code]");
        }
        sign(&mut w, 1, 5, &offer);
        assert_eq!(w.u8(Region::Players15, 75 + 0xC), 58);
        assert_eq!(w.u8(Region::Players15, 75 + 9), code);
        assert_eq!(
            w.i32(Region::Managers, 0x3A),
            offer.fee,
            "the fee alone is posted"
        );
    }
}

/// [confirmed: F207 `runs/T210` (the renewals), F476, F204] on the player's own shipped save the two witnessed renewals pass the gate and the whole screen:
/// players 2596 and 2592 of the human's club, with their witnessed codes 215 and 176 and the default answer. Skips without the originals.
#[test]
fn the_two_witnessed_renewals_pass_the_gate_on_the_shipped_save() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"))
        .join("One-Nil96");
    let (Some(exe), Ok(save)) = (exe(), std::fs::read(root.join("SAVE1.1-0"))) else {
        eprintln!("skipped: no originals");
        return;
    };
    let league = ["ENGL-95.DAT", "ENGL-94.DAT"]
        .iter()
        .filter_map(|name| League::load(root.join(name)).ok())
        .find(|l| l.bytes()[..3] == save[..3])
        .expect("the league the save names");
    let w = GuestWorld::load(save, league)
        .unwrap()
        .with_exe(Arc::new(exe));
    let t = WageTables::from_world(&w).unwrap();
    let club = usize::from(w.u8(Region::HumanClubs, 0));
    for (pid, code) in [(2596usize, 215u8), (2592, 176)] {
        assert_eq!(
            usize::from(w.u8(Region::Players8, 8 * pid)),
            club,
            "player {pid} is the human's"
        );
        let mut x = w.clone();
        x.set_u8(Region::Players8, 8 * pid + 4, code);
        assert!(
            !own_club_gate(&x, pid, club),
            "player {pid} passes the gate"
        );
        let signed = renegotiate(&mut x, &mut guest_rng(), &t, 1, pid, 0, &mut accept_default);
        assert_eq!(
            signed,
            Ok(true),
            "player {pid}: the default answer is accepted"
        );
        assert_eq!(x.u8(Region::Players15, 15 * pid + 0xC), 58, "one year");
        assert_eq!(x.u8(Region::Players15, 15 * pid + 9), code);
    }
}

/// [confirmed: F326 item 5] the machine's hooks read `DS:D142[1]` and `[2]` from the data segment's cells.
#[test]
fn the_machine_reads_the_best_players_from_its_cells() {
    use onenil_season::week::hooks::MachineHooks;
    use onenil_season::week::matchday::Hooks;
    let mut ds = vec![0u8; 0x1_0000];
    let mut hooks = MachineHooks {
        ds: &mut ds,
        shown: false,
        substitutions: Default::default(),
    };
    assert_eq!(hooks.best_players(), [0, 0]);
    ds[0xD144..0xD148].copy_from_slice(&[0x1E, 0x0A, 0x07, 0x00]);
    let mut hooks = MachineHooks {
        ds: &mut ds,
        shown: false,
        substitutions: Default::default(),
    };
    assert_eq!(hooks.best_players(), [0x0A1E, 7]);
}
