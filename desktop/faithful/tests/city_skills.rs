//! The Other-teams skills route's retained checks (T151): Space in
//! Manchester City's club view opens the witnessed skills screen — M
//! Bosnich, the 22 measured values (archaeology F150's decode, the fixture
//! pinned to the T150 record) — the further selection refuses, Escape
//! returns to the club view, and Space elsewhere refuses.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::other_teams::CitySkills;

fn city_club_view() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    // the witnessed route: fourteen Downs then Enter (T139's S010), the
    // Right to Division One at Manchester City, Insert into the club view
    for _ in 0..14 {
        c.key(Key::Down);
    }
    c.key(Key::Enter);
    c.key(Key::Right);
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
    c.key(Key::Insert);
    c
}

#[test]
fn the_fixture_pins_the_witnessed_values() {
    let skills = CitySkills::pinned().unwrap();
    assert_eq!(skills.player, "M Bosnich");
    assert_eq!(skills.club, "Manchester City");
    let values: Vec<u16> = skills.categories.iter().map(|c| c.value).collect();
    assert_eq!(
        values,
        [18, 17, 18, 16, 15, 12, 13, 8, 14, 15, 9, 8, 8, 8, 8, 1, 9, 3, 9, 5, 8, 8]
    );
    assert_eq!(skills.categories[0].category, "Shot stopping");
    assert_eq!(
        skills.categories[21].category,
        "Free kick taking"
    );
}

#[test]
fn space_in_citys_club_view_opens_the_witnessed_skills_screen() {
    let mut c = city_club_view();
    c.key(Key::Space);
    assert!(c.other_teams.skills, "the skills screen did not open");
    assert!(c.other_teams.message.is_empty());
    // Escape returns to the club view [designed, the panel modes' cancel]
    c.key(Key::Escape);
    assert!(!c.other_teams.skills);
    assert_eq!(c.other_teams.selected().unwrap().name, "Manchester City");
    // and Space reopens it
    c.key(Key::Space);
    assert!(c.other_teams.skills);
}

#[test]
fn the_skills_screens_further_selection_refuses() {
    let mut c = city_club_view();
    c.key(Key::Space);
    assert!(c.other_teams.skills);
    for key in [Key::Down, Key::Up, Key::Insert] {
        c.key(key);
        assert!(
            c.other_teams.message.contains("unwitnessed"),
            "{key:?}: the further selection did not refuse"
        );
        assert!(c.other_teams.skills, "{key:?}: the skills screen closed");
    }
    // Escape alone leaves it
    c.key(Key::Escape);
    assert!(!c.other_teams.skills);
}

#[test]
fn space_refuses_outside_citys_club_view() {
    // the browser view's Space refuses (Blackburn, the opening state)
    let mut c = browser_on_other_teams();
    c.key(Key::Space);
    assert!(c.other_teams.message.contains("unwitnessed"));
    assert!(!c.other_teams.skills);

    // the club view of an unrecorded club: the Insert refuses, so the club
    // view (and its skills route) is unreachable — the refusal message is
    // the established one
    let mut c = browser_on_other_teams();
    c.key(Key::Insert);
    assert!(c.other_teams.message.contains("unwitnessed"));
    assert!(!c.other_teams.skills);
}

fn browser_on_other_teams() -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    for _ in 0..14 {
        c.key(Key::Down);
    }
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::OtherTeams);
    c
}
