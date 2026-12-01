//! The Other-teams browser's retained checks: menu slot 14 opens the browser
//! on the Premier at Blackburn R; both divisions' sixteen-club lists wrap at
//! the Down-16 ends; the Right/Left division switch preserves each division's
//! cursor; the sampled clubs' panel fields and squad rows match the records;
//! Manchester City's club view renders its recorded fields and other clubs'
//! INS refuses; Esc returns to the menu; everything unwitnessed refuses.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};

fn browser_on_other_teams() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    // the witnessed route: fourteen Downs then Enter (T139's S010)
    for _ in 0..14 {
        c.key(Key::Down);
    }
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::OtherTeams);
    c
}

#[test]
fn menu_slot_fourteen_opens_the_browser_on_the_premier_at_blackburn() {
    let mut c = browser_on_other_teams();
    assert_eq!(c.screen, Screen::OtherTeams);
    let b = &c.other_teams;
    assert_eq!(b.division_name(), "PREMIER LEAGUE");
    assert_eq!(b.clubs().len(), 16);
    assert_eq!(b.selected().unwrap().name, "Blackburn R");
}

#[test]
fn down_wraps_at_sixteen_in_both_divisions() {
    let mut c = browser_on_other_teams();
    c.key(Key::Down);
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester Utd");
    for _ in 0..15 {
        c.key(Key::Down);
    }
    // the Down at the last club (Coventry City) returns to Blackburn: the
    // witnessed wrap (T139's confirming no-key poll)
    assert_eq!(c.other_teams.selected().unwrap().name, "Blackburn R");

    // the witnessed Right reaches Division One at Manchester City
    c.key(Key::Right);
    assert_eq!(c.other_teams.division_name(), "DIVISION ONE");
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
    for _ in 0..15 {
        c.key(Key::Down);
    }
    assert_eq!(c.other_teams.selected().unwrap().name, "Grimsby Town");
    c.key(Key::Down);
    // Division One's wrap: the Down at Grimsby Town returns to Manchester
    // City
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
}

#[test]
fn the_division_switch_preserves_each_divisions_cursor() {
    let mut c = browser_on_other_teams();
    // walk the Premier to Liverpool (the witnessed third club)
    for _ in 0..3 {
        c.key(Key::Down);
    }
    assert_eq!(c.other_teams.selected().unwrap().name, "Liverpool");
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
    // walk Division One to Aston Villa
    c.key(Key::Down);
    assert_eq!(c.other_teams.selected().unwrap().name, "Aston Villa");
    // the probe's witnessed reverse: Left returns to the Premier at the
    // preserved cursor (Liverpool), not at its start
    c.key(Key::Left);
    assert_eq!(c.other_teams.division_name(), "PREMIER LEAGUE");
    assert_eq!(c.other_teams.selected().unwrap().name, "Liverpool");
    // and Right restores Division One at its preserved cursor (Aston Villa)
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Aston Villa");
}

#[test]
fn the_sampled_clubs_panels_and_squads_match_the_records() {
    let mut c = browser_on_other_teams();
    let blackburn = c.other_teams.selected().unwrap();
    assert_eq!(blackburn.info.get("formation").unwrap(), "4-4-2");
    assert_eq!(blackburn.info.get("confidence").unwrap(), "worried");
    assert_eq!(blackburn.info.get("fitness").unwrap(), "reasonable");
    assert_eq!(blackburn.ratings.get("goalkeeper").copied(), Some(16));
    assert_eq!(blackburn.tactics.get("positioning").unwrap(), "push forward");
    assert_eq!(blackburn.first[0].name, "T Flowers");
    assert_eq!(blackburn.first[0].letter, "G");
    assert_eq!(blackburn.first[1].name, "I Pearce");
    assert_eq!(blackburn.subs[0].name, "T Gale");

    // Liverpool (the witnessed third selection): its own panel and squad
    for _ in 0..3 {
        c.key(Key::Down);
    }
    let liverpool = c.other_teams.selected().unwrap();
    assert_eq!(liverpool.info.get("formation").unwrap(), "4-4-2");
    assert_eq!(liverpool.first[0].name, "D James");
    assert_eq!(liverpool.first[2].name, "N Ruddock");
    assert_eq!(liverpool.subs[0].name, "D Matteo");
}

#[test]
fn citys_club_view_renders_its_recorded_fields_and_other_clubs_refuse() {
    let mut c = browser_on_other_teams();
    // the witnessed Right reaches Division One at Manchester City
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
    c.key(Key::Insert);
    let view = c.other_teams.club_view().unwrap();
    assert_eq!(view.get("Name").unwrap(), "Manchester City");
    assert_eq!(view.get("Country").unwrap(), "ENGLAND");
    assert_eq!(view.get("League").unwrap(), "DIVISION ONE");
    assert_eq!(view.get("League position").unwrap(), "1");
    assert_eq!(view.get("Stadium capacity").unwrap(), "28000");
    assert_eq!(view.get("Support").unwrap(), "huge");

    // back to the browser view's division and to an unrecorded club: the
    // Insert refuses (the club view is witnessed for Manchester City only)
    c.key(Key::Left);
    let blackburn = c.other_teams.selected().unwrap().name.clone();
    assert_eq!(blackburn, "Blackburn R");
    c.key(Key::Insert);
    assert!(c.other_teams.message.contains("unwitnessed"));
    assert!(c.other_teams.club_view().is_err());
}

#[test]
fn escape_returns_to_the_menu_and_the_unwitnessed_refuses() {
    let mut c = browser_on_other_teams();
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);

    // reopen and probe the refusals (menu slot 14 directly, the staff tests'
    // pattern)
    c.menu = 14;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::OtherTeams);
    // Left at the Premier is unwitnessed
    c.key(Key::Left);
    assert!(c.other_teams.message.contains("unwitnessed"));
    // further Rights beyond Division One are unwitnessed
    c.key(Key::Right);
    c.key(Key::Right);
    assert!(c.other_teams.message.contains("unwitnessed"));
    // the Space skills route is the named follow-up
    c.key(Key::Space);
    assert!(c.other_teams.message.contains("unwitnessed"));
}
