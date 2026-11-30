//! [confirmed:archaeology T137 `runs/T137/session-r0003`, F131] The FOREIGN
//! tab and the full staff pools in the window: the witnessed tab switch, the
//! 94-row FOREIGN list and the three 200-entry staff pools, with the
//! witnessed DOMESTIC viewport and recorded first pages unchanged.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::market::{Domestic, Foreign};

fn controller() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    c
}

fn open_market(c: &mut Controller) {
    c.menu = 3;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::TransferMarket);
}

fn open_staff(c: &mut Controller) {
    c.menu = 5;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Staff);
}

#[test]
fn the_foreign_fixture_is_the_recorded_one() {
    let foreign = Foreign::pinned().unwrap();
    assert_eq!(foreign.rows.len(), 94);
    assert_eq!(foreign.rows[0].name, "M Lipcak");
    assert_eq!(foreign.rows[93].name, "P V Hooydonk");
    let domestic = Domestic::pinned().unwrap();
    // the two tabs' first rows differ: the switch moved tabs, not rows
    assert_ne!(foreign.rows[0].name, domestic.rows[0].name);
}

#[test]
fn the_right_left_switch_reaches_foreign_and_back() {
    let mut c = controller();
    open_market(&mut c);
    assert_eq!(c.market.tab_name(), "DOMESTIC");
    assert_eq!(c.market.rows().len(), 77);
    c.key(Key::Right);
    assert_eq!(c.market.tab_name(), "FOREIGN");
    assert_eq!(c.market.rows().len(), 94);
    assert_eq!(c.market.rows()[0].name, "M Lipcak");
    assert_eq!(c.market.rows()[93].name, "P V Hooydonk");
    // the switch resets the cursor to the tab's first row (witnessed: the
    // FOREIGN viewport opened at its first row, T50 step-0007)
    assert_eq!(c.market.index, 0);
    // the FOREIGN list clamps at both ends
    for _ in 0..94 {
        c.key(Key::Down);
    }
    assert_eq!(c.market.index, 93);
    c.key(Key::Down);
    assert_eq!(c.market.index, 93);
    for _ in 0..94 {
        c.key(Key::Up);
    }
    assert_eq!(c.market.index, 0);
    // a bid on a FOREIGN row refuses: only Gould's terms are recorded
    c.key(Key::Enter);
    assert!(c
        .market
        .message
        .contains("Only the recorded player's terms"));
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}

#[test]
fn left_returns_to_domestic_and_right_stays_at_foreigns_end() {
    let mut c = controller();
    open_market(&mut c);
    c.key(Key::Right);
    assert_eq!(c.market.tab_name(), "FOREIGN");
    // Right at FOREIGN stays: the other leagues are unwitnessed
    c.key(Key::Right);
    assert_eq!(c.market.tab_name(), "FOREIGN");
    assert!(c.market.message.contains("unwitnessed"));
    // Left returns to DOMESTIC (witnessed: T50 step-0008)
    c.key(Key::Left);
    assert_eq!(c.market.tab_name(), "DOMESTIC");
    assert_eq!(c.market.rows()[0].name, "J Gould");
    // Left at DOMESTIC stays
    c.key(Key::Left);
    assert_eq!(c.market.tab_name(), "DOMESTIC");
    assert!(c.market.message.contains("unwitnessed"));
}

#[test]
fn the_staff_pools_browse_all_three_roles_to_their_clamps() {
    let mut c = controller();
    open_staff(&mut c);
    assert_eq!(c.staff.names().len(), 200);
    assert_eq!(c.staff.names()[0], "N Pezzotti");
    for _ in 0..199 {
        c.key(Key::Down);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("M Tero"));
    c.key(Key::Down);
    assert_eq!(c.staff.selected().as_deref(), Some("M Tero"));
    // the role switch carries the slot cursor (witnessed: T137's carried
    // position clamped to the entered pool's end)
    c.key(Key::Insert);
    assert_eq!(c.staff.role_name(), "Physios");
    assert_eq!(c.staff.selected().as_deref(), Some("A Marshall"));
    c.key(Key::Insert);
    assert_eq!(c.staff.role_name(), "Scouts");
    // Scouts is not re-walked here (T132's record stands); the cursor is
    // carried to Scouts' end
    assert_eq!(c.staff.selected().as_deref(), Some("D Harmon"));
    for _ in 0..199 {
        c.key(Key::Up);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("A Cuccureddu"));
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}
