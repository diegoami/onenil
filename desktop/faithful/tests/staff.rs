//! [confirmed:T52, designed:T130] The staff browser: the recorded pages, the
//! three recorded refusals, Szulc's Okay? (Y/N), the hire, and the sack
//! question that only N answers in the record.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::staff::{Pages, Stage};

fn browser() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    c.menu = 5;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Staff);
    c
}

fn to_szulc(c: &mut Controller) {
    c.key(Key::Insert);
    c.key(Key::Insert);
    assert_eq!(c.staff.role_name(), "Scouts");
    // [confirmed:archaeology T132, F128] the whole Scouts pool is witnessed;
    // Szulc is row 50 of it, and the window follows the cursor
    for _ in 0..49 {
        c.key(Key::Down);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("Z Szulc"));
}

#[test]
fn the_pages_are_the_recorded_ones() {
    let pages = Pages::pinned().unwrap();
    assert_eq!(pages.roles(), ["Assistants", "Physios", "Scouts"]);
    assert_eq!(pages.pages_of("Assistants")[0].names.len(), 20);
    assert_eq!(pages.pages_of("Physios")[0].names.len(), 20);
    assert_eq!(pages.pages_of("Scouts").len(), 2);
    assert_eq!(pages.pages_of("Scouts")[1].names.last().unwrap(), "Z Szulc");
    assert!(pages.answers["N Pezzotti"].contains("not interested"));
    assert_eq!(pages.candidate.signing_on_fee, 29_928);

    let c = browser();
    assert_eq!(c.staff.role_name(), "Assistants");
    assert_eq!(c.staff.names()[0], "N Pezzotti");
}

#[test]
fn the_roles_cycle_and_the_pool_clamps_without_invented_rows() {
    let mut c = browser();
    let assistants = c.staff.names();
    c.key(Key::Insert);
    assert_eq!(c.staff.role_name(), "Physios");
    c.key(Key::Insert);
    assert_eq!(c.staff.role_name(), "Scouts");
    let first = c.staff.names();
    assert_eq!(first[0], "A Cuccureddu");
    // [confirmed:archaeology T132, F128] the pool's 200 entries all shift by
    // one Down and the end clamps; no unwitnessed row ever appears
    for _ in 0..first.len() {
        c.key(Key::Down);
    }
    assert_eq!(c.staff.names().len(), 200);
    assert_eq!(c.staff.selected().as_deref(), Some("D Harmon"));
    c.key(Key::Down);
    assert_eq!(c.staff.selected().as_deref(), Some("D Harmon"));
    c.key(Key::Delete);
    assert_eq!(c.staff.role_name(), "Physios");
    assert_eq!(c.staff.names()[0], "S Giunta");
    c.key(Key::Delete);
    assert_eq!(c.staff.names(), assistants);
}

#[test]
fn the_recorded_refusals_show_their_own_text_and_change_nothing() {
    let mut c = browser();
    let before = c.editor.campaign.clone();
    c.key(Key::Enter);
    assert!(c.staff.message.contains("Pezzotti is not interested"));
    assert_eq!(c.staff.stage, Stage::Browsing);
    assert_eq!(c.editor.campaign, before);
}

#[test]
fn the_offer_n_then_y_records_the_hire() {
    let mut c = browser();
    to_szulc(&mut c);
    c.key(Key::Enter);
    assert_eq!(c.staff.stage, Stage::Confirm);
    assert!(c.staff.message.contains("Okay? (Y/N)"));
    c.key(Key::N);
    assert_eq!(c.staff.stage, Stage::Browsing);
    assert!(c.editor.campaign.scout.is_none());
    c.key(Key::Enter);
    assert_eq!(c.staff.stage, Stage::Confirm);
    c.key(Key::Y);
    assert_eq!(c.staff.stage, Stage::Browsing);
    let scout = c.editor.campaign.scout.as_ref().unwrap();
    assert_eq!(scout.name, "Z Szulc");
    assert_eq!(scout.signing_on_fee, 29_928);
    assert!(!scout.posted);
    assert_eq!(c.editor.campaign.cash, 452_000);
    // the panel now shows him at Blackburn, previous Katowice
    let (_, current, previous) = c.staff.panel().unwrap();
    assert_eq!(current, "Blackburn R");
    assert_eq!(previous, "Katowice");
}

#[test]
fn the_sack_question_only_takes_n_and_escape_leaves() {
    let mut c = browser();
    to_szulc(&mut c);
    c.key(Key::Enter);
    c.key(Key::Y);
    c.key(Key::Enter);
    assert_eq!(c.staff.stage, Stage::SackConfirm);
    assert_eq!(c.staff.message, "Sack Szulc? (Y/N)");
    c.key(Key::Y);
    assert!(c.editor.campaign.scout.is_some());
    assert!(c.staff.message.contains("No affirmative"));
    c.key(Key::N);
    assert_eq!(c.staff.stage, Stage::Browsing);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}

#[test]
fn another_role_offer_is_not_recorded() {
    let mut c = browser();
    // Assistants' first candidate has a recorded refusal, not an offer; a
    // candidate without a recorded answer cannot be hired either
    c.key(Key::Insert);
    c.key(Key::Insert);
    c.key(Key::Down);
    let before = c.editor.campaign.clone();
    c.key(Key::Enter);
    assert!(c.staff.message.contains("not recorded"));
    assert_eq!(c.editor.campaign, before);
}
