//! [designed:T202] The week's "stadium finished" notice, whole, against the original's own statement routine
//! (`tools/t202_stadium_ready_record.py`, `records/T202/stadium-r0001.json`).
mod common;

use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{
    application::Application,
    asking,
    controller::{Key, Screen},
};
use onenil_season::ask::Question;
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[test]
fn the_notice_is_the_originals_screen() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let folder = path.parent().unwrap();
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(&path).unwrap());
    let mut guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .unwrap()
        .with_exe(exe.clone());
    // the week counts the last week off before it says so: nothing left, the sums as the recorder's
    for (k, byte) in [20u8, 0, 0, 0].into_iter().enumerate() {
        guest.set_u8(Region::Managers, k, byte);
    }
    let fields = [
        0x06, 0x0A, 0x0E, 0x12, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x42, 0x46, 0x4A, 0x4E, 0x52, 0x56,
        0x5A,
    ];
    for (k, at) in fields.into_iter().enumerate() {
        let value = (k as i32 + 1) * 12345 - if k % 4 == 3 { 100_000 } else { 0 };
        for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
            guest.set_u8(Region::Managers, at + i, byte);
        }
    }
    let page = asking::page(&exe, &Question::StadiumReady { manager: 1 }, &guest).unwrap();
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
        std::fs::write(std::path::Path::new(&dir).join("stadium.bin"), &cells).unwrap();
    }
    let digest: String = Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/stadium-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(digest, record["screen"].as_str().unwrap());
}

#[test]
fn the_opening_notice_waits_for_escape() {
    use onenil_desktop::asking::{Asked, Dialog};
    use onenil_season::ask::Reply;

    let mut notice = Dialog::new(
        Asked {
            question: Question::StadiumReady { manager: 1 },
            lines: vec![],
            page: None,
            source: None,
        },
        None,
    );
    assert_eq!(notice.key(Key::Enter), None);
    assert_eq!(notice.key(Key::Space), None);
    assert_eq!(notice.key(Key::Escape), Some(Reply::Key(0x1b)));
}

struct Folder(std::path::PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stadium_fixture(name: &str, variable: &str, expected: &str) -> (Folder, Vec<u8>) {
    let path = std::env::var_os(variable)
        .unwrap_or_else(|| panic!("set {variable} to the private fixture"));
    let start = std::fs::read(path).expect("T704 week save");
    assert_eq!(format!("{:x}", Sha256::digest(&start)), expected);
    let folder = Folder(std::env::temp_dir().join(format!("{name}-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    std::fs::write(folder.0.join("Ground.1-0"), &start).unwrap();
    (folder, start)
}

impl Folder {
    fn save(&self) -> Vec<u8> {
        std::fs::read(self.0.join("Ground.1-0")).unwrap()
    }

    fn open(&self) -> Application {
        let exe = Exe::find_cached().expect("One-Nil 96 executable");
        let league = exe.parent().unwrap().join("ENGL-95.DAT");
        let mut app = Application::new_with_league(
            self.0.clone(),
            self.0.join("Ground.1-0"),
            false,
            Some(league),
        )
        .unwrap();
        app.startup();
        app.key(Key::Y);
        assert_eq!(
            app.controller.screen,
            Screen::Main,
            "{}",
            app.controller.message
        );
        assert!(!app.controller.watch_match);
        app
    }
}

/// [confirmed: F643 and T704 weeks 37–39, ae1fc87d] Set ONENIL_EXE and
/// ONENIL_STADIUM_OPENING_SAVE to the private oracle/T704/run2/week-37.1-0.
/// The keys include T704's opening-week bid acceptance (action 28).
#[test]
#[ignore = "requires the private original 96 week 37 save"]
fn completed_stadium_survives_reload_and_the_next_week() {
    let (folder, start) = stadium_fixture(
        "stadium-opening",
        "ONENIL_STADIUM_OPENING_SAVE",
        "01e17477a6691c46cb1414ddf35ac21eb454c8b876bef4e488362f499c6f35d9",
    );
    let mut app = folder.open();
    // Headless eligibility repair makes the same exchange as the T704 keys.
    app.controller.skip_team_screen = true;
    assert_eq!(play_stadium_week(&mut app, true, &[]), 1);
    app.key(Key::F7);
    let opened = folder.save();
    let construction = Region::Managers.offset();
    let capacity = Region::D9e6.offset() + 129; // Blackburn is club 130.
    assert_eq!(&start[construction..construction + 4], &[3, 0, 1, 0]);
    assert_eq!(&opened[construction..construction + 4], &[0; 4]);
    assert_eq!(opened[capacity], start[capacity] + 3);
    assert_eq!(
        format!("{:x}", Sha256::digest(&opened)),
        "94b96a094fbd07f36fe3688fa3b9b7c148e57eda2b99b91d9e77376faeac701a"
    );
    drop(app);
    let mut app = folder.open();
    app.controller.skip_team_screen = true;
    app.key(Key::F7);
    assert_eq!(folder.save(), opened);

    // Reopen Cashflow from Main. Leaving an idle construction record should
    // neither show another opening notice nor write a charge or capacity.
    open_cashflow(&mut app);
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Main);
    app.key(Key::Down);
    app.key(Key::F7);
    assert_eq!(folder.save(), opened);
    assert_eq!(play_stadium_week(&mut app, false, &[]), 0);
    app.key(Key::F7);
    let next = folder.save();
    assert_eq!(next[capacity], opened[capacity]);
    assert_eq!(
        format!("{:x}", Sha256::digest(next)),
        "dd173728ad69729ba7092cb74afc45007f5dca216adb1369e898d39b2aa26662"
    );
}

fn open_cashflow(app: &mut Application) {
    app.key(Key::Up);
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::WeekStatement);
}

/// [confirmed: archaeology T704 weeks 9–10, ae1fc87d] Set ONENIL_EXE and
/// ONENIL_STADIUM_PURCHASE_SAVE to the private oracle/T704/run2/week-09.1-0.
#[test]
#[ignore = "requires the private original 96 week 9 save"]
fn stadium_purchase_and_following_week_match_t704() {
    let (folder, start) = stadium_fixture(
        "stadium-purchase",
        "ONENIL_STADIUM_PURCHASE_SAVE",
        "5a86e575ce67b46e60982713a5ad2d6f1caf85f31fbabe10baded12fc95928f5",
    );
    let mut app = folder.open();
    open_cashflow(&mut app);
    for key in [
        Key::Insert,
        Key::Right,
        Key::Right,
        Key::Enter,
        Key::Space,
        Key::Escape,
    ] {
        app.key(key);
    }
    assert_eq!(app.controller.screen, Screen::Main);
    app.key(Key::F7);
    let purchase = folder.save();
    let construction = Region::Managers.offset();
    let funds = construction + 0x52;
    let balance = |image: &[u8]| i32::from_le_bytes(image[funds..funds + 4].try_into().unwrap());
    assert_eq!(&purchase[construction..construction + 4], &[3, 0, 29, 0]);
    assert_eq!(balance(&purchase), balance(&start) - 1_500_000);
    assert_eq!(
        format!("{:x}", Sha256::digest(purchase)),
        "0e87cd4084f209a38146b7d9dfa0bb94f42578bdb3706876dff7012e75b9c33d"
    );

    // T704's week 10 replaces the suspended starter, then changes one
    // centre back's position after the second lineup refusal.
    let mut repair = vec![Key::Enter, Key::Enter, Key::Space];
    repair.extend([Key::Down; 10]);
    repair.extend([
        Key::Enter,
        Key::Down,
        Key::Down,
        Key::Enter,
        Key::Escape,
        Key::Enter,
        Key::Enter,
        Key::Space,
    ]);
    repair.extend([Key::Up; 11]);
    repair.extend([Key::R, Key::Escape, Key::Enter]);
    app.key(Key::Down);
    assert_eq!(play_stadium_week(&mut app, false, &repair), 0);
    app.key(Key::F7);
    let next = folder.save();
    assert_eq!(&next[construction..construction + 4], &[3, 0, 28, 0]);
    assert_eq!(
        format!("{:x}", Sha256::digest(next)),
        "50175aa23a3f265de2c63787af7d8672093e064a98a42080b5689efb3167d464"
    );
}

fn play_stadium_week(app: &mut Application, accept_bid: bool, team_keys: &[Key]) -> usize {
    use std::time::{Duration, Instant};

    let mut openings = 0;
    let mut team_keys = team_keys.iter().copied();
    let mut previous_wait = None;
    app.key(Key::Enter);
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        assert!(Instant::now() < deadline, "{:?}", app.controller.screen);
        app.update();
        match app.controller.screen {
            Screen::Main if !app.week_playing() => break,
            Screen::TeamScreen => {
                let snapshot = app.snapshot();
                let wait = snapshot["wait"].as_str();
                if let Some(wait) = wait.filter(|wait| Some(*wait) != previous_wait.as_deref()) {
                    // [derived] a week with Watch off opens team screens while its match is played: once the scripted
                    // keys are used, such a screen is left by its first item
                    app.key(team_keys.next().unwrap_or(Key::Enter));
                    previous_wait = Some(wait.to_owned());
                }
            }
            Screen::MatchBoard
            | Screen::MatchNotice
            | Screen::CupDraw
            | Screen::WeekNews
            | Screen::FriendlyNotice
            | Screen::Honours
            | Screen::Promoted
            | Screen::Relegated => {
                common::answer_week_screen(app);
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
                    Question::StadiumReady { manager: 1 } => {
                        openings += 1;
                        app.key(Key::Enter);
                        assert_eq!(app.controller.screen, Screen::Asked);
                        app.key(Key::Escape);
                    }
                    Question::Statement { .. } => app.key(Key::Escape),
                    Question::Offer { .. } if accept_bid => app.key(Key::Y),
                    _ => panic!("unexpected stadium replay question {question:?}"),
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
    assert!(team_keys.next().is_none(), "week skipped lineup keys");
    openings
}
