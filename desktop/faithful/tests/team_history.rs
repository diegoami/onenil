//! [confirmed:archaeology T53 W043/W044/W045, `runs/T53/session-r0001`] The
//! history chapter's recorded routes: the two refusal notices, the empty
//! transfer-history page and the three recorded team panels. Movement turns
//! recorded screen to recorded screen and never draws an unrecorded club.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::team_history::{Screens, Stage, SEASONAL_REFUSAL, STATISTICS_REFUSAL};

fn main_menu() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    c
}

fn week_one() -> Controller {
    let mut c = main_menu();
    let ticket = c.editor.campaign.match_ticket().unwrap();
    c.editor
        .campaign
        .record_match(&ticket, [1, 4], "0AB9:EBE2")
        .unwrap();
    c.editor
        .campaign
        .record_week_completion(38_761, 69_270, 1, 176, 0, "Sevilla")
        .unwrap();
    c
}

#[test]
fn the_fixture_is_the_recorded_one() {
    let screens = Screens::pinned().unwrap();
    assert_eq!(screens.statistics_refusal, STATISTICS_REFUSAL);
    assert_eq!(screens.seasonal_refusal, SEASONAL_REFUSAL);
    let clubs: Vec<_> = screens
        .team_screens
        .iter()
        .map(|screen| screen.club.as_str())
        .collect();
    assert_eq!(clubs, ["Blackburn R", "Manchester Utd", "Aston Villa"]);
    assert_eq!(screens.team_screens[2].division, "DIVISION ONE");
    let joined: Vec<String> = screens
        .team_screens
        .iter()
        .map(|screen| screen.lines.join("\n"))
        .collect();
    assert!(joined[0].contains("A Shearer") && joined[0].contains("111"));
    assert!(joined[1].contains("B McLair") && joined[1].contains("204"));
    assert!(joined[2].contains("D Atkinson") && joined[2].contains("P McGrath"));
    assert!(screens
        .transfer_history
        .lines
        .iter()
        .any(|line| line.contains("PLAYER TRANSFER HISTORY")));
}

#[test]
fn statistics_opens_the_w043_prerequisite_and_seasonal_reports_the_refusal() {
    let mut c = main_menu();
    // [confirmed:T54 W043, T144] Before the campaign's fourth played fixture
    // the slot opens the statistics screen locked: the witnessed
    // prerequisite message, any key dismisses back to the menu.
    c.menu = 11;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Statistics);
    assert!(c.statistics_locked);
    assert_eq!(
        onenil_desktop::statistics::PREREQUISITE,
        STATISTICS_REFUSAL
    );
    c.key(Key::Space);
    assert_eq!(c.screen, Screen::Main);
    assert_eq!(c.menu, 11);

    // [confirmed:T54] The seasonal history slot keeps its recorded refusal.
    c.menu = 13;
    c.key(Key::Enter);
    assert!(c.notice);
    assert_eq!(c.message, SEASONAL_REFUSAL);
    c.key(Key::Space);
    assert!(!c.notice && c.message.is_empty());
    assert_eq!(c.menu, 13);
}

#[test]
fn player_team_history_turns_recorded_screen_to_recorded_screen() {
    let mut c = main_menu();
    c.menu = 12;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::TeamHistory);
    assert_eq!(c.team_history.stage, Stage::TransferHistory);
    assert!(c
        .team_history
        .page()
        .iter()
        .any(|line| line.contains("PLAYER TRANSFER HISTORY")));
    assert!(c
        .team_history
        .page()
        .iter()
        .any(|line| line.contains("team histories")));
    // [confirmed:T53 W044] Down left an empty page.
    c.key(Key::Down);
    assert_eq!(c.team_history.stage, Stage::TransferHistory);
    // Enter opens the team histories browser at the recorded Blackburn panel.
    c.key(Key::Enter);
    assert_eq!(c.team_history.stage, Stage::TeamBrowse);
    assert_eq!(c.team_history.club(), Some("Blackburn R"));
    assert_eq!(c.team_history.division(), Some("PREMIER LEAGUE"));
    // the recorded moves and their reverses; everything else clamps
    c.key(Key::Down);
    assert_eq!(c.team_history.club(), Some("Manchester Utd"));
    c.key(Key::Right);
    assert_eq!(c.team_history.club(), Some("Aston Villa"));
    assert_eq!(c.team_history.division(), Some("DIVISION ONE"));
    c.key(Key::Down);
    assert_eq!(c.team_history.club(), Some("Aston Villa"));
    c.key(Key::Left);
    assert_eq!(c.team_history.club(), Some("Manchester Utd"));
    c.key(Key::Up);
    assert_eq!(c.team_history.club(), Some("Blackburn R"));
    c.key(Key::Right);
    assert_eq!(c.team_history.club(), Some("Blackburn R"));
    c.key(Key::Up);
    assert_eq!(c.team_history.club(), Some("Blackburn R"));
    // [confirmed:T53 W044] Escape returns directly to management with the
    // Player/team history item still selected.
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
    assert_eq!(c.menu, 12);
}

#[test]
fn a_staged_purchase_refuses_the_entry() {
    let mut c = main_menu();
    c.menu = 3;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::TransferMarket);
    for _ in 0..7 {
        c.key(Key::Enter);
    }
    assert!(c.editor.campaign.purchase.is_some());
    // the accepted contract returns to the list, whose Escape leaves
    c.key(Key::Space);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
    c.menu = 12;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Main);
    assert!(c.message.contains("not recorded"));
    assert!(c.editor.campaign.purchase.is_some());
}

#[test]
fn a_staged_hire_refuses_the_entry() {
    let mut c = main_menu();
    c.menu = 5;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Staff);
    c.key(Key::Insert);
    c.key(Key::Insert);
    // [confirmed:archaeology T132, F128] Szulc is row 50 of the witnessed pool
    for _ in 0..49 {
        c.key(Key::Down);
    }
    assert_eq!(c.staff.selected().as_deref(), Some("Z Szulc"));
    c.key(Key::Enter);
    c.key(Key::Y);
    assert!(c.editor.campaign.scout.is_some());
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
    c.menu = 12;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Main);
    assert!(c.message.contains("not recorded"));
}

#[test]
fn a_played_week_refuses_the_entry() {
    let mut c = week_one();
    assert_eq!(c.editor.campaign.week_index, 1);
    c.menu = 12;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Main);
    assert!(c.message.contains("not recorded"));
    // the refusals stay honest in every reachable state: the statistics
    // slot is the locked W043 prerequisite (the one played fixture is fewer
    // than four - F133), the seasonal slot its recorded refusal
    c.menu = 11;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Statistics);
    assert!(c.statistics_locked);
    assert_eq!(
        onenil_desktop::statistics::PREREQUISITE,
        STATISTICS_REFUSAL
    );
    c.key(Key::Space);
    c.menu = 13;
    c.key(Key::Enter);
    assert_eq!(c.message, SEASONAL_REFUSAL);
}
