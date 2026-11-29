//! [confirmed:archaeology T132 `runs/T132/session-r0003`, F127/F128] The full
//! lists in the window: the market's 77-row DOMESTIC list and the staff
//! browser's 200-entry Scouts pool, both walked to their clamps, with the
//! witnessed screens unchanged.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::market::{Domestic, Viewport};
use onenil_desktop::staff::Pool;

fn controller() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    c
}

#[test]
fn the_fixtures_are_the_recorded_ones() {
    let domestic = Domestic::pinned().unwrap();
    let viewport = Viewport::pinned().unwrap();
    assert_eq!(domestic.rows.len(), 77);
    assert_eq!(domestic.rows[0].name, "J Gould");
    assert_eq!(domestic.rows[76].name, "P Rideout");
    // T128's recorded viewport is the list's first twenty rows
    for (row, recorded) in domestic.rows.iter().zip(&viewport.rows) {
        assert_eq!(row.name, recorded.name);
        assert_eq!(row.letter, recorded.letter);
    }

    let pool = Pool::pinned().unwrap();
    assert_eq!(pool.entries.len(), 200);
    assert_eq!(pool.entries[0], "A Cuccureddu");
    assert_eq!(pool.entries[10], "W Salvioni");
    assert_eq!(pool.entries[37], "T Parkes");
    assert_eq!(pool.entries[49], "Z Szulc");
    assert_eq!(pool.entries[199], "D Harmon");
}

#[test]
fn the_market_walks_all_77_rows_and_clamps_at_both_ends() {
    let mut c = controller();
    c.menu = 3;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::TransferMarket);
    assert_eq!(c.market.index, 0);
    assert_eq!(c.market.window_start(), 0);
    for _ in 0..76 {
        c.key(Key::Down);
    }
    assert_eq!(c.market.index, 76);
    assert_eq!(c.market.rows()[76].name, "P Rideout");
    // the window trails the cursor's bottom edge, as the capture's viewport did
    assert_eq!(c.market.window_start(), 57);
    c.key(Key::Down);
    assert_eq!(c.market.index, 76);
    // and back to the recorded first viewport
    for _ in 0..76 {
        c.key(Key::Up);
    }
    assert_eq!(c.market.index, 0);
    assert_eq!(c.market.window_start(), 0);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}

#[test]
fn a_bid_on_an_unrecorded_row_refuses() {
    let mut c = controller();
    c.menu = 3;
    c.key(Key::Enter);
    let before = c.editor.campaign.clone();
    for _ in 0..5 {
        c.key(Key::Down);
    }
    assert_ne!(c.market.index, 0);
    c.key(Key::Enter);
    assert_eq!(c.market.stage, onenil_desktop::market::Stage::List);
    assert!(c
        .market
        .message
        .contains("Only the recorded player's terms"));
    assert_eq!(c.editor.campaign, before);
}

#[test]
fn the_scouts_pool_walks_all_200_entries_and_the_incumbent_refuses() {
    let mut c = controller();
    c.menu = 5;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Staff);
    c.key(Key::Insert);
    c.key(Key::Insert);
    assert_eq!(c.staff.role_name(), "Scouts");
    assert_eq!(c.staff.names().len(), 200);
    for _ in 0..199 {
        c.key(Key::Down);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("D Harmon"));
    assert_eq!(c.staff.window_start(), 180);
    c.key(Key::Down);
    assert_eq!(c.staff.selected().as_deref(), Some("D Harmon"));

    // the incumbent sits at row 38; the footer advertises his sack there and
    // the question behind it is refused, because it is not recorded
    for _ in 0..162 {
        c.key(Key::Up);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("T Parkes"));
    assert!(c.staff.footer().contains("SACK T Parkes"));
    let before = c.editor.campaign.clone();
    c.key(Key::Enter);
    assert_eq!(c.staff.stage, onenil_desktop::staff::Stage::Browsing);
    assert!(c
        .staff
        .message
        .contains("The incumbent's sack question is not recorded"));
    assert_eq!(c.editor.campaign, before);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}
