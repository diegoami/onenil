//! [confirmed:archaeology T125/T129, F129] The purchase and hire weeks' own
//! receipts: the window names the staged week, completes it with its
//! witnessed movement exactly once, and the plain receipt stands elsewhere.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::week::WeekReceipt;

fn controller() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    c
}

fn stage_purchase(c: &mut Controller) {
    c.menu = 3;
    c.key(Key::Enter);
    for _ in 0..7 {
        c.key(Key::Enter);
    }
    c.key(Key::Space);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}

fn stage_hire(c: &mut Controller) {
    c.menu = 5;
    c.key(Key::Enter);
    c.key(Key::Insert);
    c.key(Key::Insert);
    for _ in 0..49 {
        c.key(Key::Down);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("Z Szulc"));
    c.key(Key::Enter);
    c.key(Key::Y);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}

fn record_friendly(c: &mut Controller) {
    let ticket = c.editor.campaign.match_ticket().unwrap();
    c.editor
        .campaign
        .record_match(&ticket, [1, 4], "0AB9:EBE2")
        .unwrap();
}

#[test]
fn the_receipts_bind_to_the_campaign_fixtures() {
    let purchase = WeekReceipt::purchase();
    assert_eq!(purchase.cash.total_out, 477_010);
    assert_eq!(purchase.cash.after, 13_751);
    assert_eq!(purchase.cash.players_bought, 370_000);
    assert_eq!(purchase.cash.contracts, 37_000);
    assert_eq!(purchase.cash.player_salaries, 58_060);
    assert_eq!(purchase.cash.staff_salaries, 4_200);
    assert!(purchase.transfer_rows.is_empty());
    assert!(!purchase.roster_unchanged);

    let hire = WeekReceipt::hire();
    assert_eq!(hire.cash.total_out, 99_234);
    assert_eq!(hire.cash.after, 391_527);
    assert_eq!(hire.cash.contracts, 29_928);
    assert_eq!(hire.cash.staff_salaries, 4_236);
    // [confirmed:F129] the staff line is the four slots' cost per game:
    // 4,200 - 480 (Parkes out) + 516 (Szulc in) = 4,236
    assert_eq!(4_200 - 480 + 516, 4_236);
}

#[test]
fn for_campaign_names_the_staged_week() {
    // the initial state keeps the plain week
    let fresh = controller();
    assert_eq!(
        WeekReceipt::for_campaign(&fresh.editor.campaign)
            .cash
            .total_out,
        69_270
    );

    let mut c = controller();
    stage_purchase(&mut c);
    let receipt = WeekReceipt::for_campaign(&c.editor.campaign);
    assert_eq!(receipt.cash.total_out, 477_010);
    assert_eq!(receipt.cash.after, 13_751);

    let mut h = controller();
    stage_hire(&mut h);
    let receipt = WeekReceipt::for_campaign(&h.editor.campaign);
    assert_eq!(receipt.cash.total_out, 99_234);
    assert_eq!(receipt.cash.after, 391_527);
}

#[test]
fn the_purchase_week_completes_with_its_own_movement_once() {
    let mut c = controller();
    stage_purchase(&mut c);
    assert!(c.editor.campaign.purchase.is_some());
    record_friendly(&mut c);
    let receipt = WeekReceipt::for_campaign(&c.editor.campaign);
    // the plain week's movement refuses: the purchase week's own movement is
    // the only one admitted
    c.editor
        .campaign
        .record_week_completion(
            38_761,
            69_270,
            receipt.following_fixture.competition,
            receipt.following_fixture.opponent,
            receipt.following_fixture.flags,
            &receipt.following_fixture.name,
        )
        .unwrap_err();
    c.editor
        .campaign
        .record_week_completion(
            receipt.cash.total_in,
            receipt.cash.total_out,
            receipt.following_fixture.competition,
            receipt.following_fixture.opponent,
            receipt.following_fixture.flags,
            &receipt.following_fixture.name,
        )
        .unwrap();
    assert_eq!(c.editor.campaign.cash, 13_751);
    assert_eq!(c.editor.campaign.week_index, 1);
    assert!(c.editor.campaign.purchase.as_ref().unwrap().posted);
    // the completed week keeps its own receipt after the advance
    let receipt = WeekReceipt::for_campaign(&c.editor.campaign);
    assert_eq!(receipt.cash.total_out, 477_010);
    // and persists across a save/load cycle
    let path = std::path::Path::new("/tmp/opencode/t135-purchase.json");
    c.editor.campaign.save(path).unwrap();
    let loaded = Campaign::load(path).unwrap();
    assert_eq!(loaded.cash, 13_751);
    assert_eq!(loaded.week_index, 1);
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_hire_week_completes_with_its_own_movement_once() {
    let mut c = controller();
    stage_hire(&mut c);
    assert!(c.editor.campaign.scout.is_some());
    record_friendly(&mut c);
    let receipt = WeekReceipt::for_campaign(&c.editor.campaign);
    c.editor
        .campaign
        .record_week_completion(
            38_761,
            69_270,
            receipt.following_fixture.competition,
            receipt.following_fixture.opponent,
            receipt.following_fixture.flags,
            &receipt.following_fixture.name,
        )
        .unwrap_err();
    c.editor
        .campaign
        .record_week_completion(
            receipt.cash.total_in,
            receipt.cash.total_out,
            receipt.following_fixture.competition,
            receipt.following_fixture.opponent,
            receipt.following_fixture.flags,
            &receipt.following_fixture.name,
        )
        .unwrap();
    assert_eq!(c.editor.campaign.cash, 391_527);
    assert_eq!(c.editor.campaign.week_index, 1);
    assert!(c.editor.campaign.scout.as_ref().unwrap().posted);
    let path = std::path::Path::new("/tmp/opencode/t135-hire.json");
    c.editor.campaign.save(path).unwrap();
    let loaded = Campaign::load(path).unwrap();
    assert_eq!(loaded.cash, 391_527);
    let _ = std::fs::remove_file(path);
}
