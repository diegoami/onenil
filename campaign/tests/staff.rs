//! [confirmed:archaeology T52] The witnessed scout hire posts at the week's
//! completion and refuses everything the capture does not show.
use onenil_campaign::staff::{ScoutHire, ScoutWeek};
use onenil_campaign::Campaign;

fn hire(c: &mut Campaign) {
    let receipt = ScoutHire::pinned().unwrap();
    let candidate = &receipt.candidate;
    c.record_scout_hire(
        &candidate.name,
        &candidate.country,
        &candidate.rating,
        candidate.cost_per_game,
        candidate.signing_on_fee,
    )
    .unwrap();
}

fn hired() -> Campaign {
    let mut c = Campaign::initial().unwrap();
    hire(&mut c);
    let t = c.match_ticket().unwrap();
    c.record_match(&t, [1, 4], "0AB9:EBE2").unwrap();
    c
}

#[test]
fn the_hire_changes_no_cash_and_is_not_posted() {
    let mut c = Campaign::initial().unwrap();
    let cash = c.cash;
    hire(&mut c);
    assert_eq!(c.cash, cash);
    assert_eq!(c.week_index, 0);
    let scout = c.scout.as_ref().unwrap();
    assert_eq!(scout.name, "Z Szulc");
    assert_eq!(scout.signing_on_fee, 29_928);
    assert_eq!(scout.cost_per_game, 516);
    assert!(!scout.posted);
    assert!(c.purchase.is_none());
}

#[test]
fn the_week_posts_the_bonus_once_and_reloads() {
    let mut c = hired();
    c.record_week_completion(38_761, 99_234, 1, 176, 0, "Sevilla")
        .unwrap();
    assert_eq!(c.cash, 391_527);
    assert_eq!(c.week_index, 1);
    assert_eq!(c.next_fixture.opponent, 176);
    assert!(c.scout.as_ref().unwrap().posted);
    let done = c.clone();
    assert!(c
        .record_week_completion(38_761, 99_234, 1, 176, 0, "Sevilla")
        .is_err());
    assert_eq!(c, done);
    let reloaded = Campaign::decode(&c.encode().unwrap()).unwrap();
    assert_eq!(reloaded, c);
    reloaded.validate().unwrap();
}

#[test]
fn the_fixture_reconciles_it() {
    ScoutWeek::pinned().unwrap().reconciled().unwrap();
}

#[test]
fn refuses_other_candidates_terms_and_a_second_hire() {
    let base = Campaign::initial().unwrap();
    let cases: Vec<(String, String, String, u16, i32)> = vec![
        (
            "A Cuccureddu".into(),
            "ITALY".into(),
            "Clairvoyant".into(),
            516,
            29_928,
        ),
        (
            "Z Szulc".into(),
            "POLAND".into(),
            "Observant".into(),
            516,
            29_928,
        ),
        (
            "Z Szulc".into(),
            "POLAND".into(),
            "Vigilant".into(),
            517,
            29_928,
        ),
        (
            "Z Szulc".into(),
            "POLAND".into(),
            "Vigilant".into(),
            516,
            29_927,
        ),
    ];
    for (name, country, rating, cost, bonus) in cases {
        let mut c = base.clone();
        assert!(c
            .record_scout_hire(&name, &country, &rating, cost, bonus)
            .is_err());
        assert_eq!(c, base);
    }
    let mut c = hired();
    let done = c.clone();
    assert!(c
        .record_scout_hire("Z Szulc", "POLAND", "Vigilant", 516, 29_928)
        .is_err());
    assert_eq!(c, done);
}

#[test]
fn refuses_the_other_week_movements_and_the_company_of_a_purchase() {
    let c = hired();
    for args in [
        (38_761, 69_270, 1, 176, 0, "Sevilla"),
        (38_761, 477_010, 1, 176, 0, "Sevilla"),
        (38_761, 99_234, 1, 28, 0, "Celtic"),
    ] {
        let mut bad = c.clone();
        assert!(bad
            .record_week_completion(args.0, args.1, args.2, args.3, args.4, args.5)
            .is_err());
        assert_eq!(bad, c);
    }
    // a purchase cannot join the hire
    let mut both = Campaign::initial().unwrap();
    hire(&mut both);
    let row = onenil_campaign::purchase::PurchasedPlayer::pinned()
        .unwrap()
        .player;
    assert!(both.record_purchase(&row, 370_000, 37_000, 1, 740).is_err());
    assert!(both.scout.is_some());
    assert!(both.purchase.is_none());
}

#[test]
fn the_recorded_hire_is_rederived_from_the_fixture() {
    let good = {
        let mut c = hired();
        c.record_week_completion(38_761, 99_234, 1, 176, 0, "Sevilla")
            .unwrap();
        c
    };
    Campaign::decode(&good.encode().unwrap()).unwrap();
    for edit in 0..3 {
        let mut bad = good.clone();
        match edit {
            0 => bad.scout.as_mut().unwrap().signing_on_fee = 1,
            1 => bad.scout.as_mut().unwrap().name = "T Parkes".into(),
            _ => {
                bad.scout = None;
            }
        }
        let encoded = serde_json::to_vec(&bad).unwrap();
        assert!(
            Campaign::decode(&encoded).is_err(),
            "edit {edit} was accepted"
        );
    }
}
