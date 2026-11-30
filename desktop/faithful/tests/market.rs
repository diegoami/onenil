//! [confirmed:T50, designed:T128] The witnessed transfer market: the twenty
//! listed names, one recorded player, the refused 70,000 and the accepted
//! 370,000 that records exactly T127's purchase.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::market::{Stage, Viewport};

fn market() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    c.menu = 3;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::TransferMarket);
    c
}

#[test]
fn the_viewport_is_the_witnessed_one() {
    let viewport = Viewport::pinned().unwrap();
    assert_eq!(viewport.rows.len(), 20);
    assert_eq!(viewport.tab, "DOMESTIC");
    assert_eq!(viewport.rows[0].name, "J Gould");
    assert_eq!(viewport.rows[0].player_id, Some(2118));
    assert_eq!(viewport.rows[19].name, "A Pearce");
    assert_eq!(viewport.rows[19].letter, "C");
    assert!(viewport.rows[1..].iter().all(|row| row.player_id.is_none()));
    assert_eq!(viewport.details.value, 370_000);
    assert_eq!(viewport.details.wage, 740);
    assert_eq!(viewport.contract.signing_on_fee, 37_000);
    let c = market();
    assert_eq!(c.market.rows().len(), 77);
    assert_eq!(c.market.rows()[0].name, "J Gould");
}

#[test]
fn the_refused_bid_reaches_the_offer_and_changes_nothing() {
    let mut c = market();
    let before = c.editor.campaign.clone();
    c.key(Key::Enter);
    assert_eq!(c.market.stage, Stage::Offer);
    assert_eq!(c.market.offer, 370_000);
    for _ in 0..3 {
        c.key(Key::End);
    }
    assert_eq!(c.market.offer, 70_000);
    c.key(Key::Enter);
    assert_eq!(c.market.message, "BID REFUSED : try again");
    assert_eq!(c.market.stage, Stage::Offer);
    assert_eq!(c.editor.campaign, before);
    c.key(Key::Escape);
    assert_eq!(c.market.stage, Stage::List);
    assert_eq!(c.editor.campaign, before);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
    assert_eq!(c.editor.campaign, before);
}

#[test]
fn the_accepted_offer_records_the_purchase_and_leaves_cash_alone() {
    let mut c = market();
    c.key(Key::Enter);
    assert_eq!(c.market.stage, Stage::Offer);
    c.key(Key::Enter);
    assert_eq!(c.market.stage, Stage::Contract);
    assert_eq!(c.market.length, 1);
    assert_eq!(c.market.wage, 740);
    assert_eq!(c.market.signing_on_fee, 37_000);
    for _ in 0..5 {
        c.key(Key::Enter);
    }
    assert_eq!(c.market.stage, Stage::Accepted);
    let purchase = c.editor.campaign.purchase.as_ref().unwrap();
    assert_eq!(purchase.player_id, 2118);
    assert_eq!(purchase.fee, 370_000);
    assert_eq!(purchase.signing_on_fee, 37_000);
    assert!(!purchase.posted);
    assert_eq!(c.editor.campaign.cash, 452_000);
    assert_eq!(c.editor.campaign.club.first_team[18], Some(2118));
    c.key(Key::Space);
    assert_eq!(c.market.stage, Stage::List);
    assert_eq!(c.market.rows().len(), 76);
    assert!(c.market.rows().iter().all(|row| row.name != "J Gould"));
}

#[test]
fn a_changed_contract_and_another_row_refuse() {
    let mut c = market();
    c.key(Key::Down);
    assert_eq!(c.market.index, 1);
    let before = c.editor.campaign.clone();
    c.key(Key::Enter);
    assert_eq!(c.market.stage, Stage::List);
    assert!(!c.market.message.is_empty());
    assert_eq!(c.editor.campaign, before);
    // [confirmed:archaeology T137] Right enters the FOREIGN tab (witnessed);
    // a further Right stays, because the other leagues are unwitnessed.
    c.key(Key::Right);
    assert_eq!(c.market.tab, 1);
    assert!(c.market.message.is_empty());
    c.key(Key::Right);
    assert_eq!(c.market.tab, 1);
    assert!(c.market.message.contains("unwitnessed"));
    // back to DOMESTIC, where Gould's changed contract still refuses
    c.key(Key::Left);
    assert_eq!(c.market.tab, 0);
    c.key(Key::Up);
    c.key(Key::Enter);
    assert_eq!(c.market.stage, Stage::Offer);
    c.key(Key::Enter);
    assert_eq!(c.market.stage, Stage::Contract);
    c.key(Key::Down);
    assert!(c.market.edited);
    for _ in 0..5 {
        c.key(Key::Enter);
    }
    assert_eq!(c.market.stage, Stage::Contract);
    assert!(c.editor.campaign.purchase.is_none());
}
