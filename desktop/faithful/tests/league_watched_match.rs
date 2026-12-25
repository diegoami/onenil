//! [confirmed:archaeology T124/F124; native T121] T122: the desktop's watched
//! league route. The T119 admission prepares the native watched session, the
//! witnessed 2-1 plays through the real live boundaries with the witnessed
//! identities, and the T121 watched transaction commits it exactly once with
//! the model's 2-1 table.
use onenil_campaign::league_campaign::WATCHED_SCORE;
use onenil_campaign::Campaign;
use onenil_desktop::campaign_match::{self, Profile};
use onenil_desktop::controller::{Controller, Key, Screen};
use onenil_desktop::live_worker::{Decision, LiveJob, Poll};
use onenil_desktop::played_league;
use onenil_desktop::timeline;
use onenil_desktop::timeline::{Completion, IntervalTimeline};
use std::path::Path;
use std::time::{Duration, Instant};

fn exe() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_onenil-desktop"))
}

fn interval(job: &mut LiveJob) -> IntervalTimeline {
    let start = Instant::now();
    loop {
        match job.poll() {
            Poll::Pending => std::thread::sleep(Duration::from_millis(5)),
            Poll::Interval(_, prefix) => return prefix,
            Poll::Ready(..) => panic!("completed before decision"),
            Poll::Failed(_, error) => panic!("{error}"),
        }
        assert!(start.elapsed() < Duration::from_secs(180));
    }
}

fn complete(job: &mut LiveJob) -> Completion {
    let start = Instant::now();
    loop {
        match job.poll() {
            Poll::Pending => std::thread::sleep(Duration::from_millis(5)),
            Poll::Ready(_, result) => return result,
            Poll::Interval(..) => panic!("duplicate interval"),
            Poll::Failed(_, error) => panic!("{error}"),
        }
        assert!(start.elapsed() < Duration::from_secs(180));
    }
}

fn run_to(controller: &mut Controller, screen: Screen) {
    let start = Instant::now();
    while controller.screen != screen {
        controller.tick();
        assert!(
            start.elapsed() < Duration::from_secs(120),
            "playback never reached {screen:?}"
        );
    }
}

#[test]
fn the_watched_timeline_renders_the_witnessed_original_match() {
    let campaign = Campaign::initial_league().unwrap();
    assert_eq!(campaign_match::profile(&campaign).unwrap(), Profile::League);
    let full = timeline::compute_campaign(&campaign).unwrap();
    full.validate_markers().unwrap();
    // The display follows the campaign: Blackburn first, the prepared
    // Newcastle fixture — not the following Chelsea slot.
    assert_eq!(
        full.club_names,
        ["Blackburn R", "Newcastle Utd"].map(String::from)
    );
    assert_eq!(full.clubs.len(), 2);
    assert!(full.clubs.contains(&130) && full.clubs.contains(&122));
    assert_eq!(full.native_return, "0AB9:EBE2");
    // The watched final board: Blackburn 1, Newcastle 2 (own-club order).
    assert_eq!(full.frames.last().unwrap().view.score, [1, 2]);
    // Half time arrives 0-0.
    let halftime = full
        .frames
        .iter()
        .position(|frame| frame.events.iter().any(|event| event.kind == "half-time"))
        .expect("the watched league match reaches half time");
    assert!(full.frames[..halftime]
        .iter()
        .all(|frame| frame.view.score == [0, 0]));
    // The three T124 goals, the witnessed names rendered, the unwitnessed
    // identity by its id — and no substitution action anywhere.
    let mut goals = Vec::new();
    for frame in &full.frames {
        for event in &frame.events {
            match event.kind.as_str() {
                "goal" => goals.push((
                    event.native["minute"].as_u64().unwrap(),
                    event.native["player"].as_u64().unwrap(),
                    event.text.clone(),
                )),
                "substitution" => panic!("the watched league match substitutes"),
                _ => (),
            }
        }
    }
    assert_eq!(
        goals,
        vec![
            (56, 2584, "Goal! G Le Saux scores.".into()),
            (79, 2426, "Goal! S Howey scores.".into()),
            (83, 2436, "Goal! #2436 scores.".into()),
        ]
    );
    // All 22 pitch positions carry an identity on every rendered frame.
    assert_eq!(full.initial.players.len(), 22);
    for frame in &full.frames {
        assert_eq!(frame.view.players.len(), 22);
    }
}

#[test]
fn the_watch_switch_routes_the_league_fixture_and_cancellation_preserves_state() {
    let campaign = Campaign::initial_league().unwrap();
    let before = campaign.encode().unwrap();
    // Watch on: the league fixture requests the live watched route, not the
    // quick board.
    let mut controller = Controller::default();
    controller.editor.campaign = campaign.clone();
    assert!(controller.watch_match);
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Preparation);
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Preparing);
    assert!(controller.prepare_requested);
    assert!(!controller.quick_requested);
    assert!(controller.message.is_empty());
    // Escape cancels the request and the campaign stays exactly as it was.
    let id = controller.job_id;
    controller.key(Key::Escape);
    assert_eq!(controller.screen, Screen::Preparation);
    assert!(!controller.prepare_requested);
    assert!(controller.editor.campaign == campaign);
    assert_eq!(controller.editor.campaign.encode().unwrap(), before);
    assert!(!controller.owns_live_request(id));
    // Watch off keeps the witnessed quick route (T119 unchanged).
    let mut controller = Controller::default();
    controller.editor.campaign = campaign;
    controller.watch_match = false;
    controller.key(Key::Enter);
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Preparing);
    assert!(controller.quick_requested);
    assert!(!controller.prepare_requested);
}

#[test]
fn the_played_league_prefers_the_watched_projection_only_for_the_watched_result() {
    let mut campaign = Campaign::initial_league().unwrap();
    assert!(played_league::for_campaign(&campaign).is_none());
    let ticket = campaign.match_ticket().unwrap();
    campaign
        .record_league_week(
            &ticket,
            [0, 2],
            "0AB9:EBE2",
            726_972,
            80_639,
            0,
            103,
            0,
            "Chelsea",
            &[],
        )
        .unwrap();
    // The quick 2-0 keeps the captured T104 round unchanged.
    let quick = played_league::for_campaign(&campaign).unwrap();
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/league-week28-table.json")).unwrap();
    assert_eq!(serde_json::to_value(&quick).unwrap(), fixture);
    // The watched 2-1 replaces it with the T121 model projection.
    let mut campaign = Campaign::initial_league().unwrap();
    let ticket = campaign.match_ticket().unwrap();
    campaign
        .record_league_watched(
            &ticket,
            WATCHED_SCORE,
            "0AB9:EBE2",
            726_972,
            80_639,
            0,
            103,
            0,
            "Chelsea",
            &[],
        )
        .unwrap();
    let watched = played_league::for_campaign(&campaign).unwrap();
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/league-week28-watched-table.json")).unwrap();
    assert_eq!(serde_json::to_value(&watched).unwrap(), fixture);
}

#[test]
fn the_watched_route_plays_to_the_real_boundaries_and_commits_once() {
    let campaign = Campaign::initial_league().unwrap();
    let mut controller = Controller::default();
    controller.editor.campaign = campaign.clone();
    controller.key(Key::Enter);
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Preparing);
    assert!(controller.prepare_requested);
    let id = controller.job_id;
    let mut job = LiveJob::spawn_campaign(exe(), id, &campaign).unwrap();
    assert!(job.decide(Decision::Continue).is_err());
    let prefix = interval(&mut job);
    prefix.validate().unwrap();
    assert_eq!(prefix.boundary, "0AB9:7E4A");
    assert_eq!(
        prefix.club_names,
        ["Blackburn R", "Newcastle Utd"].map(String::from)
    );
    // Half time: 0-0 at the real interval boundary.
    assert_eq!(prefix.frames.last().unwrap().view.score, [0, 0]);
    assert!(controller.accept_interval(id, prefix));
    assert_eq!(controller.screen, Screen::Pitch);
    run_to(&mut controller, Screen::HalfTime);
    assert!(controller.interval_halftime());
    // Nothing may commit before full time.
    assert!(controller.editor.campaign.league_played.is_none());
    // The league bench: the squad view opens read-only and the exchange is
    // refused — the original made no substitution in this match.
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Bench);
    controller.key(Key::Space);
    assert_eq!(controller.screen, Screen::MatchSquad);
    let pick = onenil_desktop::controller::Key::Enter;
    controller.key(pick);
    controller.key(pick);
    assert_eq!(controller.screen, Screen::MatchSquad);
    assert!(!controller.message.is_empty());
    assert!(controller.editor.campaign.league_played.is_none());
    controller.key(Key::Escape);
    controller.key(Key::Escape);
    assert_eq!(controller.screen, Screen::Bench);
    // Continue: the second half plays to the witnessed 2-1 full time.
    controller.key(pick);
    assert_eq!(controller.screen, Screen::Preparing);
    assert!(controller.is_resuming());
    job.decide(Decision::Continue).unwrap();
    let completion = complete(&mut job);
    assert!(completion.replacement.is_none());
    assert_eq!(completion.timeline.native_return, "0AB9:EBE2");
    assert!(controller.accept_continuation(id, completion));
    assert_eq!(controller.screen, Screen::Pitch);
    run_to(&mut controller, Screen::FullTime);
    let view = controller.match_view().unwrap();
    assert_eq!(view.view().score, [1, 2]);
    // Full time commits the watched result through T121 exactly once.
    controller.key(pick);
    assert_eq!(controller.screen, Screen::CashFlow);
    let committed = controller.editor.campaign.clone();
    assert_eq!(committed.cash, 1_691_393);
    let played = committed.league_played.as_ref().unwrap();
    assert_eq!(played.score, WATCHED_SCORE);
    assert_eq!(played.native_return, "0AB9:EBE2");
    assert_eq!(played.prepared.name, "Newcastle Utd");
    // The watched route's goal-event capture (T145): the playback timeline's
    // goals resolved to the scorer names — the unwitnessed identity by its
    // id — the minutes from the engine events, the clubs from the scorers'
    // own timeline clubs.
    assert_eq!(
        played.scorers,
        vec![
            onenil_campaign::MatchGoal {
                name: "G Le Saux".into(),
                minute: 56,
                club: 130
            },
            onenil_campaign::MatchGoal {
                name: "S Howey".into(),
                minute: 79,
                club: 122
            },
            onenil_campaign::MatchGoal {
                name: "#2436".into(),
                minute: 83,
                club: 122
            },
        ]
    );
    // The following Chelsea fixture and the week stay untouched.
    assert_eq!(committed.week_index, 54);
    assert_eq!(committed.next_fixture.slot, 55);
    assert_eq!(committed.next_fixture.opponent, 103);
    assert_eq!(committed.next_fixture.opponent_name, "Chelsea");
    committed.validate().unwrap();
    // The week tail returns to management without a second transaction.
    controller.key(Key::Space);
    assert_eq!(controller.screen, Screen::TransferNews);
    controller.key(Key::Space);
    assert_eq!(controller.screen, Screen::Main);
    assert_eq!(controller.editor.campaign, committed);
    // The watched table and results are the T121 model projection.
    let played = played_league::played_league_watched(&controller.editor.campaign).unwrap();
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/league-week28-watched-table.json")).unwrap();
    assert_eq!(serde_json::to_value(&played).unwrap(), fixture);
    controller.menu = 7;
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::LeagueResults);
    controller.key(Key::Escape);
    // A second completion is refused before any worker starts.
    controller.menu = 0;
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Preparation);
    controller.key(Key::Enter);
    assert_eq!(controller.screen, Screen::Preparation);
    assert!(controller.message.contains("outside the witnessed"));
    assert_eq!(controller.editor.campaign, committed);
    // The committed campaign reloads intact through the native save path.
    let save = std::env::temp_dir().join(format!("T122-watched-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&save);
    controller.editor.save(&save).unwrap();
    let mut editor = onenil_desktop::editor::Editor::default();
    editor.load(&save).unwrap();
    assert_eq!(editor.campaign, committed);
    assert_eq!(
        campaign_match::profile(&editor.campaign).unwrap_err(),
        "This league fixture is outside the witnessed week-28 admission."
    );
    let _ = std::fs::remove_file(&save);
}
