//! T202: the week's questions in the window. The keys of each box [confirmed: F625, F648, F624]; with the player's
//! originals, the shipped game's week 6 (the offer for player 2590, O11): answered N it is the headless week, answered Y
//! he is sold, once.
mod common;

use onenil_campaign::guest::Region;
use onenil_desktop::{
    application::Application,
    asking::{Asked, Dialog},
    controller::{Key, Screen},
};
use onenil_season::ask::{Question, Reply};
use onenil_season::week::human_contracts::Offer;
use std::path::PathBuf;

fn dialog(question: Question) -> Dialog {
    let lines = vec![String::new(), String::new()];
    let page = None;
    Dialog::new(
        Asked {
            question,
            lines,
            page,
            source: None,
        },
        None,
    )
}

#[test]
fn each_box_takes_the_originals_keys() {
    let yes = Some(Reply::Key(b'y'));
    let no = Some(Reply::Key(b'n'));
    let offer = |contract| Question::Offer {
        player: 1,
        buyer: 2,
        amount: 3,
        contract,
    };
    let mut sell = dialog(offer(true));
    assert_eq!([sell.key(Key::Enter), sell.key(Key::Space)], [None, None]);
    assert_eq!(sell.key(Key::Y), yes);
    assert_eq!(sell.key(Key::N), no);
    // without a contract there is no question: every key but Insert goes on
    let mut leaving = dialog(offer(false));
    assert_eq!(leaving.key(Key::Insert), None);
    assert!(leaving.key(Key::N).is_some());
    let mut job = dialog(Question::Job {
        manager: 1,
        club: 2,
    });
    assert_eq!([job.key(Key::Escape), job.key(Key::Enter)], [None, None]);
    assert_eq!(job.key(Key::N), no);
    let mut debt = dialog(Question::Debt { manager: 1 });
    assert_eq!([debt.key(Key::Enter), debt.key(Key::Y)], [None, None]);
    assert!(debt.key(Key::Escape).is_some());
    assert!(dialog(Question::MonthAward).key(Key::Space).is_some());
    // the wage: Up raises, Down lowers, round the ends; Return offers it, Esc releases
    let mut trial = dialog(Question::Trial {
        player: 1,
        offered: 1,
        demanded: 9,
    });
    assert_eq!(trial.key(Key::Down), None);
    assert_eq!(trial.key(Key::Enter), Some(Reply::Wage(255)));
    assert_eq!(trial.key(Key::Up), None);
    assert_eq!(trial.key(Key::Up), None);
    assert_eq!(trial.key(Key::Enter), Some(Reply::Wage(2)));
    assert_eq!(trial.key(Key::Escape), Some(Reply::Leave));
}

#[test]
fn the_contract_screens_fields_take_their_keys() {
    let start = Offer {
        length: 1,
        offered: 100,
        demanded: 101,
        clause: false,
        fee: 500,
        demanded_fee: 600,
        rounds: 3,
    };
    let question = Question::Contract {
        player: 1,
        offer: start.clone(),
    };
    let mut screen = dialog(question.clone());
    // Esc on the first field leaves; further on it goes back a field
    assert_eq!(screen.key(Key::Escape), Some(Reply::Leave));
    let mut screen = dialog(question);
    let keys = [
        Key::Up, // the length, lowered from 1: round to 4
        Key::Enter,
        Key::Up, // the wage: raised
        Key::Up,
        Key::Enter,
        Key::Down, // the clause: turned over
        Key::Enter,
        Key::Escape, // back to the clause
        Key::Enter,
        Key::Enter,
    ];
    for key in keys {
        assert_eq!(screen.key(key), None, "{key:?}");
    }
    assert_eq!(
        screen.key(Key::Enter),
        Some(Reply::Contract(Offer {
            length: 4,
            offered: 102,
            clause: true,
            ..start
        }))
    );
}

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The shipped game in a folder of its own, five weeks played with Watch match off; `None` without the player's files.
fn week_six(name: &str) -> Option<(Folder, Application)> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"))
        .join("One-Nil96");
    onenil_campaign::exe::Exe::find_cached()?;
    let folder = Folder(std::env::temp_dir().join(format!("t202-{name}-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    for file in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(root.join(file), folder.0.join(file)).ok()?;
    }
    let mut app = Application::new_with_league(
        folder.0.clone(),
        folder.0.join("SAVE1.1-0"),
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    for _ in 0..15 {
        app.key(Key::Down);
    }
    app.key(Key::Enter); // Game configuration
    app.key(Key::Enter); // Watch match
    app.key(Key::Escape);
    for _ in 0..15 {
        app.key(Key::Up);
    }
    assert!(!app.controller.watch_match);
    for _ in 0..4 {
        assert!(week(&mut app, None).is_empty());
    }
    // week 5 asks about player 2596's run-out contract: Return through the screen is the headless answer
    let asked = week(&mut app, Some(Key::Enter));
    assert!(
        matches!(asked[0], Question::Contract { player: 2596, .. }),
        "{asked:?}"
    );
    Some((folder, app))
}

/// PLAY NEXT GAME to the menu, each question answered with `answer`; the boxes' questions.
fn week(app: &mut Application, answer: Option<Key>) -> Vec<Question> {
    let mut asked = Vec::new();
    app.key(Key::Enter);
    let limit = common::Limit::new();
    while app.week_playing() {
        std::thread::sleep(std::time::Duration::from_millis(1));
        app.update();
        limit.check(app);
        common::answer_week_screen(app);
        // [F624 §2.3] the team screen before the match: left by its first item
        if app.controller.screen == Screen::TeamScreen {
            app.key(Key::Enter);
        }
        // [confirmed: F643] the week's statement takes one key, every week
        let statement = app
            .controller
            .asked
            .as_ref()
            .is_some_and(|dialog| matches!(dialog.asked.question, Question::Statement { .. }));
        if app.controller.screen == Screen::Asked && statement {
            drawn(app);
            app.key(Key::Escape);
        } else if app.controller.screen == Screen::Asked {
            drawn(app);
            asked.push(
                app.controller
                    .asked
                    .as_ref()
                    .unwrap()
                    .asked
                    .question
                    .clone(),
            );
            app.key(answer.unwrap_or_else(|| panic!("nothing answers {asked:?}")));
        }
    }
    while app.controller.screen != Screen::Main {
        limit.check(app);
        app.key(Key::Enter);
    }
    assert!(
        app.controller.message.starts_with("Week played"),
        "{}",
        app.controller.message
    );
    asked
}

/// Every box but week 58's question is drawn from the player's files.
fn drawn(app: &Application) {
    let dialog = app.controller.asked.as_ref().unwrap();
    assert!(
        dialog.page().is_some() || dialog.asked.question == Question::SaveSeason,
        "{:?}",
        dialog.asked.question
    );
}

fn image(app: &Application) -> Vec<u8> {
    app.controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec()
}

#[test]
fn an_offer_answered_in_the_window() {
    let Some((_a, headless)) = week_six("headless") else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    // [designed:T261] the week with the headless week's own answers, played off the window: the window finds the
    // player's screens again when a week starts (T267), so none of its weeks asks nobody
    let exe = onenil_campaign::exe::Exe::find_cached().unwrap();
    let (headless, _, _) = onenil_desktop::week::play_world_week(
        headless.controller.editor.campaign.world().unwrap(),
        Some(onenil_campaign::exe::Exe::load(&exe).unwrap()),
        None,
    )
    .unwrap();
    let headless = headless.save_bytes().to_vec();

    let (_b, mut no) = week_six("no").unwrap();
    let asked = week(&mut no, Some(Key::N));
    assert!(
        matches!(asked[..], [Question::Offer { player: 2590, .. }]),
        "{asked:?}"
    );
    assert!(image(&no) == headless, "N is not the headless week");

    let (_c, mut yes) = week_six("yes").unwrap();
    let asked = week(&mut yes, Some(Key::Y));
    let [Question::Offer { buyer, .. }] = asked[..] else {
        panic!("{asked:?}")
    };
    let club = Region::Players8.offset() + 8 * 2590;
    assert_eq!(image(&yes)[club], buyer);
    assert_ne!(image(&no)[club], buyer);
}

/// [confirmed: F648 sections 1 and 3] `INS` turns the panel of a box that stands beside it and the box stays; a key the
/// youth's box ignores puts the panel back on its first page; a player without a contract is sold by any other key.
#[test]
fn insert_turns_the_panel_and_the_box_stays() {
    let offer = |contract| Question::Offer {
        player: 1,
        buyer: 2,
        amount: 3,
        contract,
    };
    for question in [
        offer(true),
        offer(false),
        Question::KeepYouth { player: 1 },
        Question::TenWeeks { player: 1 },
        Question::Retiring { player: 1 },
        Question::Retired { player: 1 },
    ] {
        assert_eq!(
            dialog(question.clone()).key(Key::Insert),
            None,
            "{question:?}"
        );
    }
    assert_eq!(
        dialog(offer(false)).key(Key::Escape),
        Some(Reply::Key(b'\r'))
    );
}

#[test]
fn a_refused_trial_wage_can_be_replaced() {
    fn trial() -> Question {
        Question::Trial {
            player: 3590,
            offered: 20,
            demanded: 73,
        }
    }

    let mut wage = dialog(trial());
    assert_eq!(wage.key(Key::Home), None);
    assert_eq!(wage.key(Key::Enter), Some(Reply::Wage(1)));
    assert!(wage.again(dialog(trial()).asked));
    assert!(wage
        .lines()
        .iter()
        .any(|line| line.starts_with("Not enough")));
    // The first key dismisses the refusal. Only the next key changes the wage.
    assert_eq!(wage.key(Key::End), None);
    assert!(wage.lines()[1].starts_with("Wage code 1:"));
    assert_eq!(wage.key(Key::End), None);
    assert_eq!(wage.key(Key::Enter), Some(Reply::Wage(255)));
}

fn open_youth_fixture(
    name: &str,
    variable: &str,
    expected: &str,
) -> (Folder, PathBuf, Application) {
    use sha2::{Digest, Sha256};

    let input = std::env::var_os(variable)
        .unwrap_or_else(|| panic!("set {variable} to the private fixture"));
    let input = std::fs::read(input).expect("T704 save");
    assert_eq!(format!("{:x}", Sha256::digest(&input)), expected);
    let exe = onenil_campaign::exe::Exe::find_cached().expect("One-Nil 96 executable");
    let league = exe.parent().unwrap().join("ENGL-95.DAT");
    let folder = Folder(std::env::temp_dir().join(format!("{name}-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("Trial.1-0");
    std::fs::write(&save, input).unwrap();
    let app =
        Application::new_with_league(folder.0.clone(), save.clone(), true, Some(league)).unwrap();
    assert!(!app.controller.watch_match);
    (folder, save, app)
}

/// [confirmed: archaeology T704 weeks 8–9, ae1fc87d] The one-week trial is
/// hired in Players and released in the weekly wage box. Set ONENIL_EXE and
/// ONENIL_YOUTH_HIRE_SAVE to the private oracle/T704/run2/week-08.1-0.
#[test]
#[ignore = "requires the private original 96 week 8 save"]
fn hiring_and_releasing_a_youth_matches_t704() {
    use sha2::{Digest, Sha256};

    let (_folder, save, mut app) = open_youth_fixture(
        "youth-hire",
        "ONENIL_YOUTH_HIRE_SAVE",
        "bbfc61536e83838ad6d5949f2234b66d715168b17e555ebe6e3861c7f5034893",
    );
    let club = Region::Clubs62.offset() + 129 * 62;
    let before = image(&app);
    for key in [
        Key::Space,
        Key::Char('h'),
        Key::Enter,
        Key::Enter,
        Key::Escape,
    ] {
        app.key(key);
    }
    assert_eq!(app.controller.screen, Screen::Main);
    app.key(Key::F7);
    let hired = std::fs::read(&save).unwrap();
    assert_eq!(&hired[club..club + 40], &before[club..club + 40]);
    assert_eq!(hired[club + 0x32], before[club + 0x32] + 1);
    let player = Region::Players15.offset() + 15 * 3590;
    assert_eq!(&hired[player + 12..player + 14], &[1, 3]);
    assert_eq!(
        format!("{:x}", Sha256::digest(hired)),
        "d32e5175cd217f363171fd346dd5fc1363b9d7f7d1501272eb41b3f7f97a6e80"
    );

    app.key(Key::Up); // Players leaves its main-menu row selected.
    assert_eq!(app.controller.menu, 0);
    let questions = week(&mut app, Some(Key::Escape));
    assert!(questions
        .iter()
        .any(|q| matches!(q, Question::Trial { player: 3590, .. })));
    app.key(Key::F7);
    assert_eq!(
        format!("{:x}", Sha256::digest(std::fs::read(save).unwrap())),
        "5a86e575ce67b46e60982713a5ad2d6f1caf85f31fbabe10baded12fc95928f5"
    );
}

/// [confirmed: archaeology runs/T672/weeks-r0004.json, d4c489cb] Replay T704's trial
/// from the private oracle/T704/after-action-12.1-0. Set ONENIL_EXE and
/// ONENIL_YOUTH_TRIAL_SAVE, then explicitly run ignored tests.
#[test]
#[ignore = "requires the private original 96 post-hire save"]
fn signing_a_trialist_matches_the_original_week() {
    use sha2::{Digest, Sha256};
    use std::time::{Duration, Instant};

    let (_folder, save, mut app) = open_youth_fixture(
        "youth-trial",
        "ONENIL_YOUTH_TRIAL_SAVE",
        "d32e5175cd217f363171fd346dd5fc1363b9d7f7d1501272eb41b3f7f97a6e80",
    );
    let mut trial_offers = 0;
    let mut signed = 0;
    app.key(Key::Enter);
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        assert!(Instant::now() < deadline, "{:?}", app.controller.screen);
        app.update();
        match app.controller.screen {
            Screen::Main if !app.week_playing() => break,
            Screen::TeamScreen => app.key(Key::Enter),
            Screen::MatchBoard
            | Screen::MatchNotice
            | Screen::CupDraw
            | Screen::WeekNews
            | Screen::FriendlyNotice
            | Screen::Honours
            | Screen::Promoted
            | Screen::Relegated => {
                common::answer_week_screen(&mut app);
            }
            Screen::Asked => {
                let question = app
                    .controller
                    .asked
                    .as_ref()
                    .unwrap()
                    .asked
                    .question
                    .clone();
                match question {
                    Question::Trial { player: 3590, .. } => {
                        match trial_offers {
                            0 => app.key(Key::Home),
                            1 => {
                                assert!(app
                                    .controller
                                    .asked
                                    .as_ref()
                                    .unwrap()
                                    .lines()
                                    .iter()
                                    .any(|line| line.starts_with("Not enough")));
                                app.key(Key::Space);
                                app.key(Key::End);
                            }
                            _ => panic!("the maximum wage was refused"),
                        }
                        trial_offers += 1;
                        app.key(Key::Enter);
                    }
                    Question::YouthSigned {
                        player: 3590,
                        wage: 255,
                    } => {
                        signed += 1;
                        app.key(Key::Space);
                    }
                    Question::Statement { .. } | Question::MonthAward => app.key(Key::Escape),
                    _ => panic!("unexpected week 9 question {question:?}"),
                }
            }
            _ => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    assert!(
        app.controller.message.starts_with("Week played"),
        "{}",
        app.controller.message
    );
    assert_eq!((trial_offers, signed), (2, 1));
    app.key(Key::F7);
    let saved = std::fs::read(save).unwrap();
    let player = Region::Players15.offset() + 15 * 3590;
    assert_eq!(
        [saved[player + 9], saved[player + 12], saved[player + 13]],
        [255, 0, 1]
    );
    assert_eq!(
        format!("{:x}", Sha256::digest(saved)),
        "9bf40bc47fc6e06c27d1a82809ede378864ca4b46ecf70753deb3999faa369af"
    );
}
