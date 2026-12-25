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
    let c = browser_on_other_teams();
    assert_eq!(c.screen, Screen::OtherTeams);
    let b = &c.other_teams;
    assert_eq!(b.division_name(), "PREMIER LEAGUE");
    assert_eq!(b.clubs().len(), 16);
    assert_eq!(b.selected().unwrap().name, "Blackburn R");
}

#[test]
fn down_wraps_at_each_divisions_extent() {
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
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
}

#[test]
fn the_right_cycle_walks_all_seven_divisions() {
    let mut c = browser_on_other_teams();
    // the witnessed journey: five Rights reach EUROPEAN (landing at its
    // recorded start Tirane), four flip its pages (Brondby, PAOK Salonika,
    // PSV Eindhoven, Celtic), the Right at the last page's start reaches
    // SUPER LEAGUE (at Juventus), and the Right at SUPER LEAGUE lands back
    // on the Premier at Blackburn R (T141's Right-10 poll)
    let expected: [(&str, &str); 11] = [
        ("DIVISION ONE", "Manchester City"),
        ("DIVISION TWO", "Stoke City"),
        ("DIVISION THREE", "Crewe Alexandra"),
        ("NON-LEAGUE", "Bournemouth"),
        ("EUROPEAN", "Tirane"),
        ("EUROPEAN", "Brondby"),
        ("EUROPEAN", "PAOK Salonika"),
        ("EUROPEAN", "PSV Eindhoven"),
        ("EUROPEAN", "Celtic"),
        ("SUPER LEAGUE", "Juventus"),
        ("PREMIER LEAGUE", "Blackburn R"),
    ];
    for (division, club) in expected {
        c.key(Key::Right);
        assert_eq!(c.other_teams.division_name(), division);
        assert_eq!(c.other_teams.selected().unwrap().name, club);
    }
    // the recorded extents: Division Three fifteen, EUROPEAN seventy-nine
    let recorded: [(&str, usize); 2] = [("DIVISION THREE", 15), ("EUROPEAN", 79)];
    for (division, expected_len) in recorded {
        let division_field = c
            .other_teams
            .record
            .divisions
            .iter()
            .find(|d| d.name == division)
            .unwrap();
        assert_eq!(division_field.clubs.len(), expected_len, "{}", division);
    }
}

#[test]
fn european_flips_pages_and_the_last_page_reaches_super_league() {
    let mut c = browser_on_other_teams();
    // to EUROPEAN: the journey's fifth Right (the recorded page starts:
    // Tirane, Brondby, PAOK Salonika, PSV Eindhoven, Celtic)
    for _ in 0..5 {
        c.key(Key::Right);
    }
    assert_eq!(c.other_teams.division_name(), "EUROPEAN");
    assert_eq!(c.other_teams.selected().unwrap().name, "Tirane");
    // the Down at the page's last club (Odense) wraps within the page
    for _ in 0..15 {
        c.key(Key::Down);
    }
    assert_eq!(c.other_teams.selected().unwrap().name, "Odense");
    c.key(Key::Down);
    assert_eq!(c.other_teams.selected().unwrap().name, "Tirane");
    // the Right at the page start flips to the next page's recorded start
    let flips = ["Brondby", "PAOK Salonika", "PSV Eindhoven", "Celtic"];
    for page_club in flips {
        c.key(Key::Right);
        assert_eq!(c.other_teams.selected().unwrap().name, page_club);
    }
    // the last page's Right reaches SUPER LEAGUE at its recorded first club
    c.key(Key::Right);
    assert_eq!(c.other_teams.division_name(), "SUPER LEAGUE");
    assert_eq!(c.other_teams.selected().unwrap().name, "Juventus");
    // and the Right at SUPER LEAGUE cycles back to the Premier
    c.key(Key::Right);
    assert_eq!(c.other_teams.division_name(), "PREMIER LEAGUE");
    assert_eq!(c.other_teams.selected().unwrap().name, "Blackburn R");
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
    assert_eq!(
        blackburn.tactics.get("positioning").unwrap(),
        "push forward"
    );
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
fn the_further_divisions_give_their_recorded_clubs() {
    let mut c = browser_on_other_teams();
    // Division One: the first Right lands at its first club (Manchester
    // City)
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
    // Division Two: the switch lands at its first club (Stoke City); Oldham
    // Ath sits at position three and carries R Graham (T141's walk)
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Stoke City");
    for _ in 0..3 {
        c.key(Key::Down);
    }
    let oldham = c.other_teams.selected().unwrap();
    assert_eq!(oldham.name, "Oldham Ath");
    assert!(oldham
        .first
        .iter()
        .chain(oldham.subs.iter())
        .any(|p| p.name == "R Graham"));
    // Division Three: the switch lands at Crewe Alexandra; Hull City sits
    // at position five and carries J Graham
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Crewe Alexandra");
    for _ in 0..5 {
        c.key(Key::Down);
    }
    let hull = c.other_teams.selected().unwrap();
    assert_eq!(hull.name, "Hull City");
    assert!(hull
        .first
        .iter()
        .chain(hull.subs.iter())
        .any(|p| p.name == "J Graham"));
    // NON-LEAGUE: the switch lands at Bournemouth; Cardiff City - block
    // 173's club - sits at position three and carries no Graham
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Bournemouth");
    for _ in 0..3 {
        c.key(Key::Down);
    }
    let cardiff = c.other_teams.selected().unwrap();
    assert_eq!(cardiff.name, "Cardiff City");
    assert!(!cardiff
        .first
        .iter()
        .chain(cardiff.subs.iter())
        .any(|p| p.name.contains("Graham")));
    assert_eq!(cardiff.first[0].name, "D Williams");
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
    // the Space skills route is the named follow-up
    c.key(Key::Space);
    assert!(c.other_teams.message.contains("unwitnessed"));
}

#[test]
fn left_retreats_one_division_and_the_mid_page_right_refuses() {
    let mut c = browser_on_other_teams();
    // walk the Premier to Liverpool (the witnessed third club)
    for _ in 0..3 {
        c.key(Key::Down);
    }
    c.key(Key::Right);
    assert_eq!(c.other_teams.division_name(), "DIVISION ONE");
    // the witnessed retreat: Left returns to the Premier at the preserved
    // cursor
    c.key(Key::Left);
    assert_eq!(c.other_teams.division_name(), "PREMIER LEAGUE");
    assert_eq!(c.other_teams.selected().unwrap().name, "Liverpool");
    // a Right from a EUROPEAN cursor that is not a page start refuses (the
    // witnessed flips land at the recorded page starts only)
    for _ in 0..5 {
        c.key(Key::Right);
    }
    assert_eq!(c.other_teams.division_name(), "EUROPEAN");
    assert_eq!(c.other_teams.selected().unwrap().name, "Tirane");
    c.key(Key::Down);
    c.key(Key::Right);
    assert!(c.other_teams.message.contains("unwitnessed"));
    assert_eq!(c.other_teams.selected().unwrap().name, "Rapid Vienna");
}
