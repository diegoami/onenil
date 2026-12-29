//! T250: PLAY NEXT GAME with Watch match on. With the player's originals, weeks 1-4 of the shipped save give the images of
//! the original's watched weeks (the heads are those of `season/tests/t249_observation.rs`), and each week's match is kept
//! from its kick-off to its end with its goals on the board.
use onenil_campaign::{
    exe::Exe,
    world::{League, World},
};
use onenil_desktop::{
    controller::{Controller, Key, Screen},
    match_view::{draw, Style},
    watched::{competition, Feed, Match, Playback, Shown, Step},
    week::{play_world_week_watching, with_watch_match},
};
use onenil_season::watch::{
    At, Key as MatchKey, KeyPoint, MatchSide, MatchStart, Moment, Poll, Seen,
};
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[test]
fn live_display_keys_update_the_view_and_reach_the_match() {
    let feed = Arc::new(Feed::default());
    let side = |club| MatchSide {
        club,
        name: format!("SIDE {club}"),
        human: false,
        kit: [1, 2],
        squad: Vec::new(),
    };
    feed.take(Moment::Start(Box::new(MatchStart {
        sides: [side(1), side(2)],
        attendance: 0,
    })));
    feed.take(Moment::Seen(Seen::Turn {
        tick: 0,
        slot: 1,
        actor: 1,
        player: [0; 25],
        ball: [0; 15],
    }));
    let mut controller = Controller::default();
    controller.watched = Playback::live(Arc::clone(&feed), Vec::new());
    controller.screen = Screen::Watched;
    for (index, (key, expected_key, expected_style)) in [
        (Key::Down, MatchKey::Down, Style::Letters),
        (Key::Up, MatchKey::Up, Style::Game),
    ]
    .into_iter()
    .enumerate()
    {
        controller.key(key);
        assert_eq!(controller.watched.as_ref().unwrap().style, expected_style);
        let point = KeyPoint {
            n: index + 1,
            poll: Poll {
                tick: 0,
                remaining: 90,
                score: [0; 2],
                at: At::Play,
                notice_seconds: None,
            },
        };
        assert_eq!(feed.key_point(point, None), Some(expected_key));
    }
}

#[test]
fn four_watched_weeks_keep_the_originals_images_and_their_matches() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let mut world = with_watch_match(&World::new(save, league).unwrap(), true).unwrap();
    let mut carried = None;
    let view_exe = Exe::load(&path).unwrap();
    for (week, (image, goals)) in [
        ("f3aa2e4f", 5),
        ("c0c3a6a3", 2),
        ("cc464890", 3),
        ("7cc8b1ba", 3),
    ]
    .into_iter()
    .enumerate()
    {
        let exe = Some(Exe::load(&path).unwrap());
        let (next, machine, _, matches) =
            play_world_week_watching(&world, exe, carried.as_ref()).unwrap();
        let head: String = Sha256::digest(next.save_bytes())
            .iter()
            .take(4)
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(head, image, "week {}", week + 1);
        assert_eq!(matches.len(), 1);
        let shown = &matches[0];
        let end = shown.end.as_ref().unwrap();
        assert_eq!(usize::from(end.score[0] + end.score[1]), goals);
        let last = shown.steps.len() - 1;
        assert_eq!(shown.steps[last].score, end.score);
        // most of the 22 are on the pitch in each half (two on one cell show as one); half way they are going off
        for at in [last / 4, 3 * last / 4] {
            let figures = shown.view(at, b"league", 100, 23).figures.len();
            assert!(figures >= 18, "week {}: {figures} at {at}", week + 1);
        }
        assert_eq!(shown.steps[last].clock, Some(0));
        assert!(!shown.lines.is_empty());
        for at in [0, last / 2, last] {
            draw(&view_exe, &shown.view(at, b"league", 100, 23)).unwrap();
        }
        // half time's statistics within the match, full time's after its last pass, both drawn
        let [half, full] = &shown.statistics[..] else {
            panic!("week {}: {:?}", week + 1, shown.statistics);
        };
        assert!(half.after > 0 && half.after <= last, "{}", half.after);
        assert_eq!(full.after, last + 1);
        assert_eq!(full.goals, end.score);
        assert_eq!(full.scorers[0].len() + full.scorers[1].len(), goals);
        let mut played = Playback::new(Arc::new(vec![shown.clone()]), Vec::new()).unwrap();
        for screen in [Shown::Statistics(0), Shown::Result, Shown::Statistics(1)] {
            if screen == Shown::Statistics(1) {
                assert!(played.leave());
            } else {
                played.forward(shown.steps.len());
            }
            assert_eq!(played.shown, screen);
            let page = played.page(&view_exe, 23).unwrap().0;
            // [confirmed: `0AB9:E1AB`, `0B53`] Space at the result opens the list of the match's events, Esc closes it
            if screen == Shown::Result {
                assert!(played.events_key(Key::Space));
                assert_ne!(played.page(&view_exe, 23).unwrap().0, page);
                assert!(played.events_key(Key::Up));
                assert!(played.events_key(Key::Escape));
                assert_eq!(played.page(&view_exe, 23).unwrap().0, page);
                assert!(!played.events_key(Key::Escape));
            }
            if screen == Shown::Statistics(0) {
                assert!(played.leave());
            }
        }
        assert!(!played.leave());
        world = next;
        carried = Some(machine);
    }
}

/// Two made-up matches of three passes: the ticks move to full time and stop, Return goes to the next match and then to the
/// menu, Esc goes to full time first; Up and Down change only how the players show (F647).
#[test]
fn the_shown_matches_are_played_one_after_another() {
    let side = |club| MatchSide {
        club,
        name: format!("SIDE {club}"),
        human: false,
        kit: [1, 2],
        squad: Vec::new(),
    };
    let start = MatchStart {
        sides: [side(1), side(2)],
        attendance: 0,
    };
    let step = Step {
        delta: Vec::new(),
        score: [0, 0],
        clock: None,
        said: 0,
        tick: 0,
        slot: None,
    };
    let shown = Match::of(start, vec![step; 3]);
    let mut c = Controller::default();
    c.watched = Playback::new(Arc::new(vec![shown.clone(), shown]), Vec::new());
    c.screen = Screen::Watched;
    c.speed = 1;
    c.message = "Week played.".into();
    let at = |c: &Controller| {
        c.watched
            .as_ref()
            .map(|shown| (shown.which, shown.at))
            .unwrap()
    };
    c.tick();
    assert_eq!(at(&c), (0, 1));
    // the board's "display" keys step the five views round from the save's (0, shown as numbers until a key)
    let style = |c: &Controller| c.watched.as_ref().unwrap().style;
    assert_eq!(style(&c), Style::Numbers);
    for expected in [
        Style::Letters,
        Style::Arrows,
        Style::Sides,
        Style::Numbers,
        Style::Game,
    ] {
        c.key(Key::Down);
        assert_eq!(style(&c), expected);
    }
    c.key(Key::Up);
    assert_eq!(style(&c), Style::Numbers);
    // a save's own view is where a match starts
    let shown = c.watched.as_mut().unwrap();
    for (byte, expected) in [
        (1, Style::Letters),
        (2, Style::Arrows),
        (3, Style::Sides),
        (4, Style::Numbers),
        (0, Style::Numbers),
    ] {
        shown.start_view(byte);
        assert_eq!(shown.style, expected, "view {byte}");
    }
    c.tick();
    c.tick();
    assert_eq!(at(&c), (0, 2));
    c.key(Key::Space);
    assert_eq!((c.screen, at(&c)), (Screen::Watched, (0, 2)));
    c.key(Key::Enter);
    assert_eq!(at(&c), (1, 0));
    c.key(Key::Escape);
    assert_eq!(at(&c), (1, 2));
    c.key(Key::Escape);
    assert_eq!(c.screen, Screen::Main);
    assert!(c.watched.is_none());
    assert_eq!(c.message, "Week played.");
}

/// The board's competition is that of the week about to be played: after four weeks of the shipped save, the manager's
/// club's next match is the original's `LEAGUE MATCH #1` (`runs/T04/T04-week-r0005.json`).
#[test]
fn the_board_names_the_match_about_to_be_played() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let mut world = World::new(save, league).unwrap();
    let mut carried = None;
    for _ in 1..=4 {
        let exe = Some(Exe::load(&path).unwrap());
        let (next, machine, _, _) = play_world_week_watching(
            &with_watch_match(&world, false).unwrap(),
            exe,
            carried.as_ref(),
        )
        .unwrap();
        (world, carried) = (next, Some(machine));
    }
    let exe = Exe::load(&path).unwrap();
    let label = competition(&exe, &world, world.managed_club());
    assert_eq!(
        label.to_ascii_uppercase(),
        b"LEAGUE MATCH #1",
        "{}",
        String::from_utf8_lossy(&label)
    );
}
