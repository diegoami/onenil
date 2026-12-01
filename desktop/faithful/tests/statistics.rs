//! [confirmed:archaeology T54 W043/W056, F133] The statistics screen: the
//! prerequisite message before the campaign's fourth played fixture, the
//! populated panels after it, the division switching, and the exit. The
//! recorded rows (Cole's 7, Liverpool's best attack 13, Liverpool's four
//! consecutive wins) are the pinned evidence the screen renders.
use onenil_campaign::Campaign;
use onenil_desktop::controller::{Controller, Key, Screen};

fn crate_statistics_prerequisite() -> &'static str {
    onenil_desktop::statistics::PREREQUISITE
}

fn controller_with_statistics(locked: bool) -> Controller {
    let mut c = Controller::default();
    c.editor.campaign = Campaign::initial().unwrap();
    if !locked {
        // the campaign's fourth played fixture recorded: the witnessed cup
        // week (archaeology T143's cup-week-r0001.json)
        c.editor.campaign.cup_played =
            Some(onenil_campaign::CupPlayed {
                score: [3, 0],
                scorers: vec![
                    onenil_campaign::CupScorer {
                        name: "T Gale".into(),
                        minute: 5,
                    },
                    onenil_campaign::CupScorer {
                        name: "M Atkins".into(),
                        minute: 13,
                    },
                    onenil_campaign::CupScorer {
                        name: "T Sherwood".into(),
                        minute: 47,
                    },
                ],
                attendance: 27_912,
            });
    }
    c.menu = 11;
    c.key(Key::Enter);
    assert_eq!(c.screen, Screen::Statistics);
    c
}

#[test]
fn the_locked_prerequisite_shows_the_witnessed_message_and_dismisses() {
    let mut c = controller_with_statistics(true);
    assert!(c.statistics_locked);
    // the witnessed prerequisite text (T54 W043)
    assert_eq!(
        crate_statistics_prerequisite(),
        "Not available until after league match #4 : hit any key"
    );
    // any key dismisses back to the menu
    c.key(Key::Space);
    assert_eq!(c.screen, Screen::Main);
    // and the slot stays locked: reopening shows the message again
    c.menu = 11;
    c.key(Key::Enter);
    assert!(c.statistics_locked);
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}

#[test]
fn the_populated_panels_render_the_recorded_rows() {
    let c = controller_with_statistics(false);
    assert!(!c.statistics_locked);
    // the recorded top scorers (W056's screen): Cole leads with 7
    let panels = c.statistics.panels().unwrap();
    assert_eq!(panels.top_scorers[0].name, "Cole");
    assert_eq!(panels.top_scorers[0].team, "Manchester Utd");
    assert_eq!(panels.top_scorers[0].goals, 7);
    assert_eq!(panels.top_scorers[1].name, "Walters");
    assert_eq!(panels.top_scorers[1].goals, 6);
    // the recorded team league statistics: the best attack Liverpool 13
    let stats: Vec<(_, _)> = panels
        .team_stats
        .iter()
        .map(|r| (r.stat.as_str(), (r.club.as_str(), r.count)))
        .collect();
    assert_eq!(stats[0], ("Best attack", ("Liverpool", 13)));
    assert_eq!(stats[1], ("Worst attack", ("Sheffield Wed", 2)));
    assert_eq!(stats[2], ("Best defence", ("Liverpool", 2)));
    assert_eq!(stats[3], ("Worst defence", ("West Ham Utd", 13)));
    assert_eq!(stats[4], ("Most home wins", ("Liverpool", 2)));
    // the recorded current form: Liverpool's four consecutive wins
    assert_eq!(panels.form[0].stat, "Consecutive wins");
    assert_eq!(panels.form[0].club, "Liverpool");
    assert_eq!(panels.form[0].count, 4);
    assert_eq!(panels.form[1].stat, "Consecutive defeats");
    assert_eq!(panels.form[1].club, "Arsenal");
    assert_eq!(panels.form[1].count, 3);
    assert_eq!(panels.form[2].stat, "Games without a win");
    assert_eq!(panels.form[2].club, "Arsenal");
    assert_eq!(panels.form[2].count, 4);
    assert_eq!(panels.form[3].stat, "Games without defeat");
    assert_eq!(panels.form[3].club, "Liverpool");
    assert_eq!(panels.form[3].count, 4);
}

#[test]
fn down_and_enter_advance_up_and_delete_return_escape_exits() {
    let mut c = controller_with_statistics(false);
    assert_eq!(c.statistics.division_name(), "PREMIER LEAGUE");
    // Down advances to Division One's recorded panels (Fjortoft leads with 7)
    c.key(Key::Down);
    assert_eq!(c.statistics.division_name(), "DIVISION ONE");
    let panels = c.statistics.panels().unwrap();
    assert_eq!(panels.top_scorers[0].name, "Fjortoft");
    assert_eq!(panels.top_scorers[0].goals, 7);
    // Enter advances too (but Division One is the last recorded division)
    c.key(Key::Enter);
    assert_eq!(c.statistics.division_name(), "DIVISION ONE");
    // Up returns to the Premier
    c.key(Key::Up);
    assert_eq!(c.statistics.division_name(), "PREMIER LEAGUE");
    // Delete returns as well
    c.key(Key::Down);
    c.key(Key::Delete);
    assert_eq!(c.statistics.division_name(), "PREMIER LEAGUE");
    // Escape exits to the menu
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
}
