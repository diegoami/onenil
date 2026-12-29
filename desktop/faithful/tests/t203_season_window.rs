//! T203: the season's end in the window — the week-58 question (F240, F645) and the list of past seasons (F241, F246). The
//! worlds are made up here, as archaeology `runs/T650/states.py` makes them; the expected digests are composed from the
//! original's recorded screens (`runs/T650/{question,list,pages}-r0001.json`). The pages are drawn with the player's own
//! `1-0.EXE` (skipped without it, rule 14).
mod common;

use onenil_campaign::{
    exe::Exe,
    world::{League, SAVE_SIZE},
};
use onenil_desktop::{
    application::Application,
    asking::{Asked, Dialog},
    controller::Key,
    controller::Screen,
    history::Season,
};
use onenil_season::ask::{Question, Reply};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

const STATE: usize = 144_042;
const LENGTH: usize = 0x3B;
const CLUBS: usize = 40;

fn history_at() -> usize {
    onenil_campaign::guest::Region::Dcbc.range().start
}

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "onenil-desktop-t203-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn word(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}
fn text(bytes: &mut [u8], at: usize, value: &str) {
    bytes[at] = value.len() as u8;
    bytes[at + 1..at + 1 + value.len()].copy_from_slice(value.as_bytes());
}
fn league_bytes() -> Vec<u8> {
    let pool = b"\0Player";
    let offsets_at = 16_299 + pool.len();
    let mut bytes = vec![0; 50_000];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    word(&mut bytes, 4, (pool.len() - 1) as u16);
    for club in 1..=176usize {
        let name = if club <= CLUBS && club % 4 == 0 {
            format!("CLUB {club:02}----")
        } else {
            format!("CLUB {club:02}")
        };
        text(&mut bytes, 118 + 16 * (club - 1), &name);
    }
    for (division, letter) in ['A', 'B', 'C', 'D', 'E'].iter().enumerate() {
        text(&mut bytes, 6 + 16 * division, &format!("DIVISION {letter}"));
    }
    bytes[16_299..16_299 + pool.len()].copy_from_slice(pool);
    for index in 0..3922usize {
        let offset = match index {
            0 => 0,
            1 => 1,
            _ => 7,
        };
        word(&mut bytes, offsets_at + 2 * index, offset);
    }
    bytes
}

/// What a manager's nine bytes of a record hold.
#[derive(Clone)]
struct Own {
    manager: usize,
    level: u8,
    place: Option<u8>,
    club: Option<u8>,
    rounds: Vec<(usize, u8)>,
    wins: Vec<usize>,
}
impl Default for Own {
    fn default() -> Self {
        Own {
            manager: 1,
            level: 1,
            place: None,
            club: None,
            rounds: vec![(3, 0), (4, 2)],
            wins: Vec::new(),
        }
    }
}

/// The history of `runs/T650`.
#[derive(Clone)]
struct History {
    seasons: usize,
    manager: u8,
    unplayed: bool,
    own: Vec<Own>,
}
impl History {
    fn of(seasons: usize) -> Self {
        History {
            seasons,
            manager: 1,
            unplayed: false,
            own: Vec::new(),
        }
    }
    fn record(&self, n: usize) -> [u8; LENGTH] {
        let mut record = [0; LENGTH];
        for k in [3, 4, 6, 7, 8] {
            for j in 0..2 {
                if !self.unplayed {
                    record[2 * k + j - 6] = (1 + (3 * k + j + n) % CLUBS) as u8;
                }
                record[2 * k + j + 6] = (12 + (k + j) % 4) as u8;
            }
        }
        for d in 0..5 {
            for place in 0..3 {
                record[0x18 + 3 * d + place] = (1 + (7 * d + 3 * place + n) % CLUBS) as u8;
            }
        }
        word(&mut record, 0x27, (1998 + self.seasons - n) as u16);
        let default = vec![Own::default()];
        let own = if self.own.is_empty() {
            &default
        } else {
            &self.own
        };
        for entry in own {
            let at = 0x20 + 9 * entry.manager;
            record[at..at + 9].fill(0);
            record[at] = entry.level;
            record[at + 1] = entry.place.unwrap_or((1 + n % 16) as u8);
            let club = entry.club.unwrap_or((1 + (n + 9) % CLUBS) as u8);
            record[at + 2] = club;
            for &(k, value) in &entry.rounds {
                // the default League Cup round changes with the season
                let value = if value == 0 { (1 + n % 4) as u8 } else { value };
                record[at + k] = value;
            }
            for &k in &entry.wins {
                record[2 * k + 1 - 6] = club;
            }
        }
        record
    }
}

fn save_bytes(history: &History, week: u8) -> Vec<u8> {
    let mut bytes = vec![0; SAVE_SIZE];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    bytes[STATE] = week;
    bytes[STATE + 1] = 1;
    bytes[STATE + 3] = 1;
    bytes[STATE + 4] = history.manager;
    word(&mut bytes, STATE + 5, 1);
    text(&mut bytes, 159_651, "Boss");
    bytes[144_577] = 7;
    for n in 1..=history.seasons {
        let at = history_at() + LENGTH * (n - 1);
        bytes[at..at + LENGTH].copy_from_slice(&history.record(n));
    }
    bytes
}

/// The window on a made-up world, the main menu's row standing on `menu`; `None` without the player's executable.
fn window(history: &History, week: u8, menu: usize) -> Option<(Fixture, Application)> {
    Exe::find_cached().and_then(|path| Exe::load(path).ok())?;
    let fixture = Fixture::new();
    let (save, league) = (fixture.0.join("SAVE1.1-0"), fixture.0.join("ENGL-95.DAT"));
    std::fs::write(&save, save_bytes(history, week)).unwrap();
    std::fs::write(&league, league_bytes()).unwrap();
    assert!(League::new(league_bytes()).is_ok());
    let mut app =
        Application::new_with_league(fixture.0.clone(), save, true, Some(league)).unwrap();
    app.controller.menu = menu;
    Some((fixture, app))
}

/// The digest of the whole page: for each cell its number (a word), character and attribute.
fn page_digest(app: &Application) -> String {
    let (page, _) = app.controller.season_page().expect("a season screen");
    let mut body = Vec::new();
    for (code, attribute) in page.0 {
        body.extend([code, attribute]);
    }
    format!("{:x}", Sha256::digest(&body))[..16].to_string()
}
/// The digest of row 25 alone.
fn row_digest(app: &Application) -> String {
    let (page, _) = app.controller.season_page().expect("a season screen");
    let body: Vec<u8> = (1..=80)
        .flat_map(|column| {
            let (code, attribute) = page.at(25, column);
            [code, attribute]
        })
        .collect();
    format!("{:x}", Sha256::digest(&body))[..16].to_string()
}

fn key(code: u8) -> Key {
    match code {
        1 => Key::Escape,
        2 => Key::Enter,
        5 => Key::Up,
        6 => Key::Down,
        7 => Key::Left,
        8 => Key::Right,
        9 => Key::Home,
        10 => Key::End,
        11 => Key::PageUp,
        12 => Key::PageDown,
        32 => Key::Space,
        _ => Key::Delete,
    }
}

const HISTORY_ROW: usize = 13;

/// Opens the list and presses `keys`, the page before each being `pages`' next.
fn walk(history: History, keys: &[u8], pages: &[&str]) {
    let Some((_fixture, mut app)) = window(&history, 4, HISTORY_ROW) else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Season);
    for (i, (&pressed, &page)) in keys.iter().zip(pages).enumerate() {
        assert_eq!(page_digest(&app), page, "before key {i} ({pressed})");
        app.key(key(pressed));
    }
}

#[test]
fn the_list_of_one_season_and_of_three() {
    walk(History::of(1), &[5, 6, 9, 10, 1], &["fbbb2473d2d2f069"; 5]);
    let (first, second, third) = ("90a7d0760d66222b", "5fb4c5441118c6c9", "c6e25df3f97bc53b");
    walk(
        History::of(3),
        &[6, 6, 6, 5, 10, 9, 8, 7, 12, 11, 88, 32, 1],
        &[
            first, second, third, third, second, third, first, second, first, third, first, first,
            first,
        ],
    );
}

#[test]
fn the_list_of_thirty_seasons_stops_at_its_ends() {
    let (newest, oldest) = ("4f79850e3687f471", "7fdaf7c328150461");
    walk(
        History::of(30),
        &[10, 6, 9, 5, 12, 1],
        &[newest, oldest, oldest, newest, newest, oldest],
    );
}

#[test]
fn what_a_record_can_show() {
    let own = |level, place, club, rounds: &[(usize, u8)], wins: &[usize]| Own {
        manager: 1,
        level,
        place,
        club: Some(club),
        rounds: rounds.to_vec(),
        wins: wins.to_vec(),
    };
    let one = |own: Vec<Own>| History {
        own,
        ..History::of(1)
    };
    for (name, history, digest) in [
        (
            "wins the League Cup and the FA Cup",
            one(vec![own(0, Some(1), 7, &[(3, 6), (4, 6)], &[3, 4])]),
            "0c08afc6e3bf12d2",
        ),
        (
            "runner-up, each round of Europe",
            one(vec![own(
                0,
                Some(2),
                8,
                &[(3, 6), (4, 1), (6, 5), (7, 9), (8, 7)],
                &[],
            )]),
            "422c1b111352a37d",
        ),
        (
            "wins the three European cups",
            one(vec![own(0, None, 9, &[(6, 7), (7, 9), (8, 9)], &[6, 7, 8])]),
            "0bdaaf0e63b5cda8",
        ),
        (
            "rounds 1 to 3 and the quarter final, the fourth division",
            one(vec![own(
                4,
                Some(16),
                12,
                &[(3, 1), (4, 2), (6, 1), (7, 3), (8, 5)],
                &[],
            )]),
            "297b9853077a2b32",
        ),
        (
            "the second manager",
            History {
                manager: 2,
                own: vec![
                    Own {
                        club: Some(3),
                        rounds: vec![(3, 1)],
                        ..Own::default()
                    },
                    Own {
                        manager: 2,
                        ..own(2, Some(5), 20, &[(4, 4)], &[])
                    },
                ],
                ..History::of(1)
            },
            "6d90d547ae451100",
        ),
        (
            "no club of the manager",
            one(vec![Own {
                club: Some(0),
                ..Own::default()
            }]),
            "852d1be39443c226",
        ),
        (
            "no cup played",
            History {
                unplayed: true,
                ..one(vec![Own {
                    rounds: Vec::new(),
                    ..Own::default()
                }])
            },
            "e38c64b0159c5ec1",
        ),
    ] {
        let Some((_fixture, mut app)) = window(&history, 4, HISTORY_ROW) else {
            eprintln!("skipped: no 1-0.EXE");
            return;
        };
        app.key(Key::Enter);
        assert_eq!(page_digest(&app), digest, "{name}");
    }
}

#[test]
fn without_a_complete_season_a_row_says_so_and_any_key_leaves() {
    for leave in [Key::Enter, Key::Escape] {
        let Some((_fixture, mut app)) = window(&History::of(0), 4, HISTORY_ROW) else {
            eprintln!("skipped: no 1-0.EXE");
            return;
        };
        app.key(Key::Enter);
        assert_eq!(app.controller.screen, Screen::Season);
        assert_eq!(row_digest(&app), "59b20ca335cba6a6");
        app.key(leave);
        assert_eq!(app.controller.screen, Screen::Main);
    }
}

/// [confirmed: F645 section 1] the question the week asks in week 58 (`01EF:4E7E`): row 25 alone, answered by `Y`, `N`
/// or Escape, every other key ignored.
#[test]
fn the_question_of_week_58_is_answered_by_y_n_or_escape() {
    let dialog = || {
        let asked = Asked {
            question: Question::SaveSeason,
            lines: Vec::new(),
            page: None,
            source: None,
        };
        Dialog::new(asked, None)
    };
    for (pressed, answer) in [(Key::Y, b'y'), (Key::N, b'n'), (Key::Escape, 0x1B)] {
        let mut dialog = dialog();
        for other in [Key::Enter, Key::Space, Key::Up] {
            assert_eq!(dialog.key(other), None, "{other:?}");
        }
        assert_eq!(dialog.key(pressed), Some(Reply::Key(answer)), "{pressed:?}");
    }
    let mut page = onenil_desktop::original_screen::Page::default();
    onenil_desktop::history::question_row(&mut page);
    let body: Vec<u8> = (1..=80)
        .flat_map(|column| {
            let (code, attribute) = page.at(25, column);
            [code, attribute]
        })
        .collect();
    assert_eq!(
        &format!("{:x}", Sha256::digest(&body))[..16],
        "b31e94cb9995b15d"
    );
}

/// With the player's files: `saves/post-league30` played in the window to its season's end writes `SAVE1.95`, the file the
/// original wrote, after `y`, and no file after `n`.
#[test]
fn the_window_keeps_the_season_of_post_league30_after_y_and_not_after_n() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache"));
    let (Ok(save), Ok(league), Some(_)) = (
        std::fs::read(root.join("saves/post-league30/SAVE1.1-0")),
        std::fs::read(root.join("One-Nil96/ENGL-95.DAT")),
        Exe::find_cached(),
    ) else {
        eprintln!("skipped: no originals under .cache (rule 14)");
        return;
    };
    for (answer, kept) in [(Key::N, false), (Key::Y, true)] {
        let fixture = Fixture::new();
        let (path, data) = (fixture.0.join("SAVE1.1-0"), fixture.0.join("ENGL-95.DAT"));
        std::fs::write(&path, &save).unwrap();
        std::fs::write(&data, &league).unwrap();
        let mut app =
            Application::new_with_league(fixture.0.clone(), path, true, Some(data)).unwrap();
        app.controller.watch_match = false;
        // [confirmed: F523 item 8.7] the week asks it once, in the week that ends the season
        let mut asked = 0;
        for _ in 0..4 {
            app.controller.screen = Screen::Main;
            app.controller.menu = 0;
            app.key(Key::Enter);
            let limit = common::Limit::new();
            while app.week_playing() {
                std::thread::sleep(std::time::Duration::from_millis(20));
                app.update();
                limit.check(&app);
                common::answer_week_screen(&mut app);
                // [F624 §2.3] the team screen before the match: left by its first item
                if app.controller.screen == Screen::TeamScreen {
                    app.key(Key::Enter);
                }
                // [designed:T202] the week's questions, answered as an unasked week answers them
                if app.controller.screen == Screen::Asked {
                    let question = &app.controller.asked.as_ref().unwrap().asked.question;
                    if *question == Question::SaveSeason {
                        asked += 1;
                        app.key(answer);
                        continue;
                    }
                    app.key(match question {
                        Question::Contract { .. } => Key::Enter,
                        Question::Job { .. } => Key::N,
                        _ => Key::Escape,
                    });
                }
            }
            assert!(
                app.controller.message.starts_with("Week played"),
                "{}",
                app.controller.message
            );
            if asked > 0 {
                break;
            }
        }
        assert_eq!(
            asked, 1,
            "the season ends within four weeks and is asked once"
        );
        let file = std::fs::read(fixture.0.join("SAVE1.95"));
        assert_eq!(file.is_ok(), kept, "{}", app.controller.message);
        if let Ok(file) = file {
            let digest = format!("{:x}", Sha256::digest(&file));
            assert_eq!(&digest[..16], "d1652e7905bc0243");
            // and the season just kept opens from the list
            let live = app
                .controller
                .editor
                .campaign
                .world()
                .unwrap()
                .save_bytes()
                .to_vec();
            app.controller.screen = Screen::Main;
            app.controller.menu = HISTORY_ROW;
            app.key(Key::Enter);
            app.key(Key::Enter);
            assert!(
                matches!(app.controller.season, Season::Viewer { .. }),
                "{}",
                app.controller.message
            );
            assert!(app.controller.season_page().is_some());
            app.key(Key::Escape);
            app.key(Key::Escape);
            assert_eq!(app.controller.screen, Screen::Main);
            assert_eq!(
                app.controller.editor.campaign.world().unwrap().save_bytes(),
                live
            );
        }
    }
}

/// A past season's file: a made-up game of its own, its manager at the club `club`.
fn past_file(club: u8) -> Vec<u8> {
    let mut bytes = save_bytes(&History::of(0), 4);
    bytes[144_577] = club;
    // the file's own turn is another manager's: the viewer puts the game's back
    bytes[STATE + 4] = 2;
    bytes
}

fn shown(app: &Application) -> onenil_desktop::original_screen::Page {
    app.controller.season_page().expect("a season screen").0
}

/// [confirmed: F241 item 5, F242] the viewer over two records: each opens its own file, the live game comes back as it was,
/// and only the live game's file is written.
#[test]
fn the_viewer_over_two_records() {
    let history = History::of(2);
    let Some((fixture, mut app)) = window(&history, 4, HISTORY_ROW) else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let save = fixture.0.join("SAVE1.1-0");
    // cursor 1 is the year 1999, so `.97`; cursor 2 is `.96`
    let (first, second) = (past_file(7), past_file(9));
    std::fs::write(fixture.0.join("SAVE1.97"), &first).unwrap();
    std::fs::write(fixture.0.join("SAVE1.96"), &second).unwrap();
    let live = std::fs::read(&save).unwrap();
    let live_world = |app: &Application| {
        app.controller
            .editor
            .campaign
            .world()
            .unwrap()
            .save_bytes()
            .to_vec()
    };
    assert_eq!(live_world(&app), live);

    app.key(Key::Enter);
    let list = shown(&app);
    app.key(Key::Enter);
    let one = shown(&app);
    assert!(one != list, "the viewer's menu, {}", app.controller.message);
    let viewed = live_world(&app);
    assert_eq!(viewed[144_577], 7);
    assert_eq!(viewed[STATE + 4], 1, "the game's manager, not the file's");
    // the highlight wraps at both ends of the seven rows
    app.key(Key::Up);
    let last = shown(&app);
    assert!(last != one);
    app.key(Key::Down);
    assert!(shown(&app) == one);
    // saving, loading and quitting are not offered over a past season
    for key in [Key::F7, Key::F9, Key::F10] {
        app.key(key);
        assert_eq!(app.controller.screen, Screen::Season, "{key:?}");
    }
    // the league tables of the past season open and come back to its menu
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::LeagueTables);
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Season);
    assert!(shown(&app) == one);
    // [confirmed: F244] the second and third rows: the past season's cup results and fixture list, each left by Escape
    // to the viewer's menu
    app.key(Key::Down);
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::CupResults);
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Season);
    app.key(Key::Down);
    app.key(Key::Enter);
    assert_eq!(
        app.controller.screen,
        Screen::Teams,
        "{}",
        app.controller.message
    );
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Season);
    assert_eq!(live_world(&app)[144_577], 7, "still the past season");
    app.key(Key::Home);
    assert!(shown(&app) == one);
    // the fifth row is the past season's player history and team pages, which come back to the menu
    for _ in 0..4 {
        app.key(Key::Down);
    }
    let fifth = shown(&app);
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::TeamHistory);
    app.key(Key::Enter);
    assert!(app.controller.histories.unwrap().team.is_some());
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Season);
    assert!(shown(&app) == fifth);
    app.key(Key::Escape);
    assert!(shown(&app) == list, "the list with its cursor");
    assert_eq!(live_world(&app), live, "the live game as it was");

    app.key(Key::Down);
    let list_two = shown(&app);
    app.key(Key::Enter);
    let two = shown(&app);
    assert!(two != one, "another record, another season");
    // the menu's bar stays where it was left
    assert!(matches!(
        app.controller.season,
        Season::Viewer { row: 5, .. }
    ));
    assert_eq!(live_world(&app)[144_577], 9);
    // the seventh row leaves as Escape does
    app.key(Key::End);
    app.key(Key::Enter);
    assert!(shown(&app) == list_two);
    assert_eq!(live_world(&app), live);
    assert_eq!(std::fs::read(&save).unwrap(), live);
    assert_eq!(std::fs::read(fixture.0.join("SAVE1.97")).unwrap(), first);
    assert_eq!(std::fs::read(fixture.0.join("SAVE1.96")).unwrap(), second);
}

/// [confirmed: F241 item 5.2, F243, F645] a season whose file is not there: its notice over the list, then Escape ends the list
/// and any other key redraws it.
#[test]
fn a_season_without_its_file_says_so() {
    for (leave, screen) in [(Key::Space, Screen::Season), (Key::Escape, Screen::Main)] {
        let Some((fixture, mut app)) = window(&History::of(1), 4, HISTORY_ROW) else {
            eprintln!("skipped: no 1-0.EXE");
            return;
        };
        let save = std::fs::read(fixture.0.join("SAVE1.1-0")).unwrap();
        app.key(Key::Enter);
        app.key(Key::Enter);
        assert_eq!(row_digest(&app), "94a21bbd18b36169");
        app.key(leave);
        assert_eq!(app.controller.screen, screen);
        if screen == Screen::Season {
            assert_eq!(page_digest(&app), "fbbb2473d2d2f069");
        }
        assert_eq!(std::fs::read(fixture.0.join("SAVE1.1-0")).unwrap(), save);
    }
}
