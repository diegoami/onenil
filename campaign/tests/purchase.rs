//! [confirmed:archaeology T125/T126] The witnessed purchase posts at the
//! week's completion, adds exactly its own row, and refuses everything else.
use onenil_campaign::purchase::{PurchaseWeek, PurchasedPlayer};
use onenil_campaign::Campaign;

fn purchased() -> Campaign {
    let mut c = Campaign::initial().unwrap();
    let receipt = PurchasedPlayer::pinned().unwrap();
    c.record_purchase(&receipt.player, 370_000, 37_000, 1, 740)
        .unwrap();
    let t = c.match_ticket().unwrap();
    c.record_match(&t, [1, 4], "0AB9:EBE2").unwrap();
    c
}

fn posted() -> Campaign {
    let mut c = purchased();
    c.record_week_completion(38_761, 477_010, 1, 176, 0, "Sevilla")
        .unwrap();
    c
}

#[test]
fn the_purchase_adds_the_witnessed_row_and_nothing_moves_yet() {
    let mut c = Campaign::initial().unwrap();
    let receipt = PurchasedPlayer::pinned().unwrap();
    let cash = c.cash;
    let week = c.week_index;
    c.record_purchase(&receipt.player, 370_000, 37_000, 1, 740)
        .unwrap();
    assert_eq!(c.cash, cash);
    assert_eq!(c.week_index, week);
    assert_eq!(c.club.first_team[receipt.roster_slot], Some(2118));
    assert_eq!(c.players.len(), 19);
    let row = c.players.iter().find(|p| p.id == 2118).unwrap();
    assert_eq!(row.name, "J Gould");
    assert_eq!(row.age, 26);
    assert_eq!(row.current_position, 0);
    assert_eq!(row.availability.condition_signed, 20);
    let purchase = c.purchase.as_ref().unwrap();
    assert!(!purchase.posted);
    assert_eq!(purchase.fee, 370_000);
}

#[test]
fn the_week_posts_the_witnessed_lines_once_and_reloads() {
    let mut c = purchased();
    c.record_week_completion(38_761, 477_010, 1, 176, 0, "Sevilla")
        .unwrap();
    assert_eq!(c.cash, 13_751);
    assert_eq!(c.week_index, 1);
    assert_eq!(c.next_fixture.opponent, 176);
    assert_eq!(c.next_fixture.slot, 2);
    assert!(c.purchase.as_ref().unwrap().posted);
    let done = c.clone();
    assert!(c
        .record_week_completion(38_761, 477_010, 1, 176, 0, "Sevilla")
        .is_err());
    assert_eq!(c, done);
    let reloaded = Campaign::decode(&c.encode().unwrap()).unwrap();
    assert_eq!(reloaded, c);
    reloaded.validate().unwrap();
}

#[test]
fn the_fixture_reconciles_its_own_lines() {
    PurchaseWeek::pinned().unwrap().reconciled().unwrap();
}

#[test]
fn refuses_a_purchase_that_differs_from_the_witness() {
    let base = Campaign::initial().unwrap();
    let receipt = PurchasedPlayer::pinned().unwrap();
    let mut cases: Vec<Box<dyn Fn(&mut Campaign)>> = vec![
        Box::new(|c| {
            let r = PurchasedPlayer::pinned().unwrap();
            assert!(c
                .record_purchase(&r.player, 370_001, 37_000, 1, 740)
                .is_err());
        }),
        Box::new(|c| {
            let r = PurchasedPlayer::pinned().unwrap();
            assert!(c
                .record_purchase(&r.player, 370_000, 37_001, 1, 740)
                .is_err());
        }),
        Box::new(|c| {
            let r = PurchasedPlayer::pinned().unwrap();
            assert!(c
                .record_purchase(&r.player, 370_000, 37_000, 2, 740)
                .is_err());
        }),
        Box::new(|c| {
            let r = PurchasedPlayer::pinned().unwrap();
            assert!(c
                .record_purchase(&r.player, 370_000, 37_000, 1, 741)
                .is_err());
        }),
        Box::new(|c| {
            let mut r = PurchasedPlayer::pinned().unwrap();
            r.player.age = 27;
            assert!(c
                .record_purchase(&r.player, 370_000, 37_000, 1, 740)
                .is_err());
        }),
        Box::new(|c| {
            let mut r = PurchasedPlayer::pinned().unwrap();
            r.player.id = 2119;
            assert!(c
                .record_purchase(&r.player, 370_000, 37_000, 1, 740)
                .is_err());
        }),
    ];
    for case in cases.iter_mut() {
        let mut c = base.clone();
        case(&mut c);
        assert_eq!(c, base);
    }
    let mut c = base.clone();
    c.record_purchase(&receipt.player, 370_000, 37_000, 1, 740)
        .unwrap();
    let done = c.clone();
    assert!(c
        .record_purchase(&receipt.player, 370_000, 37_000, 1, 740)
        .is_err());
    assert_eq!(c, done);
}

#[test]
fn refuses_the_week_without_the_charge_or_with_the_plain_movement() {
    let c = purchased();
    let before = c.clone();
    for args in [
        (38_761, 69_270, 1, 176, 0, "Sevilla"),
        (38_761, 477_011, 1, 176, 0, "Sevilla"),
        (38_762, 477_010, 1, 176, 0, "Sevilla"),
        (38_761, 477_010, 1, 28, 0, "Celtic"),
    ] {
        let mut bad = before.clone();
        assert!(bad
            .record_week_completion(args.0, args.1, args.2, args.3, args.4, args.5)
            .is_err());
        assert_eq!(bad, before);
    }
    // without any purchase the same movement is foreign to the friendly week
    let mut plain = Campaign::initial().unwrap();
    let t = plain.match_ticket().unwrap();
    plain.record_match(&t, [1, 4], "0AB9:EBE2").unwrap();
    let kept = plain.clone();
    assert!(plain
        .record_week_completion(38_761, 477_010, 1, 176, 0, "Sevilla")
        .is_err());
    assert_eq!(plain, kept);
}

#[test]
fn the_roster_invariant_admits_only_the_witnessed_id() {
    let good = posted();
    Campaign::decode(&good.encode().unwrap()).unwrap();
    for edit in 0..4 {
        let mut bad = good.clone();
        match edit {
            0 => bad.club.first_team[18] = Some(9999),
            1 => bad.players.retain(|p| p.id != 2118),
            2 => bad.players.push(onenil_campaign::Player {
                id: 3455,
                name: "X".into(),
                age: 23,
                current_position: 0,
                club_position: 0,
                individual_instructions: 17,
                availability: onenil_campaign::Availability {
                    condition_signed: 20,
                    status_bits: 0,
                },
            }),
            _ => {
                let row = bad.players.iter_mut().find(|p| p.id == 2118).unwrap();
                row.age = 27;
            }
        }
        assert!(
            Campaign::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "edit {edit} was accepted"
        );
    }
}
