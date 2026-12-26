//! [designed:T202] The week's "stadium finished" notice, whole, against the original's own statement routine
//! (`tools/t202_stadium_ready_record.py`, `records/T202/stadium-r0001.json`).
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::asking;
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
    use onenil_desktop::{
        asking::{Asked, Dialog},
        controller::Key,
    };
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

/// With ONENIL_EXE and ONENIL_STADIUM_OPENING_SAVE, replay T704 weeks
/// 38–39 including the archived week 38 bid acceptance (action 28).
#[test]
fn completed_stadium_survives_reload_and_the_next_week() {
    use onenil_desktop::{
        application::Application,
        controller::{Key, Screen},
    };

    let Some(input) = std::env::var_os("ONENIL_STADIUM_OPENING_SAVE") else {
        return;
    };
    let start = std::fs::read(input).expect("T704 week 37 save");
    assert_eq!(
        format!("{:x}", Sha256::digest(&start)),
        "01e17477a6691c46cb1414ddf35ac21eb454c8b876bef4e488362f499c6f35d9"
    );
    let exe = Exe::find_cached().expect("One-Nil 96 executable");
    let league = exe.parent().unwrap().join("ENGL-95.DAT");

    struct Folder(std::path::PathBuf);
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let folder =
        Folder(std::env::temp_dir().join(format!("stadium-opening-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let save = folder.0.join("Ground.1-0");
    std::fs::write(&save, &start).unwrap();
    let open = || {
        let mut app = Application::new_with_league(
            folder.0.clone(),
            save.clone(),
            false,
            Some(league.clone()),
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
        // Use the headless lineup repair for the same eligibility exchange
        // exercised by the original T704 replay and the X11 verification.
        app.controller.skip_team_screen = true;
        assert!(!app.controller.watch_match);
        app
    };

    let mut app = open();
    assert_eq!(play_opening_week(&mut app, true), 1);
    app.key(Key::F7);
    let opened = std::fs::read(&save).unwrap();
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
    let mut app = open();
    app.key(Key::F7);
    assert_eq!(std::fs::read(&save).unwrap(), opened);
    assert_eq!(play_opening_week(&mut app, false), 0);
    app.key(Key::F7);
    let next = std::fs::read(&save).unwrap();
    assert_eq!(next[capacity], opened[capacity]);
    assert_eq!(
        format!("{:x}", Sha256::digest(next)),
        "dd173728ad69729ba7092cb74afc45007f5dca216adb1369e898d39b2aa26662"
    );
}

fn play_opening_week(
    app: &mut onenil_desktop::application::Application,
    accept_bid: bool,
) -> usize {
    use onenil_desktop::controller::{Key, Screen};
    use std::time::{Duration, Instant};

    let mut openings = 0;
    app.key(Key::Enter);
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        assert!(Instant::now() < deadline, "{:?}", app.controller.screen);
        app.update();
        match app.controller.screen {
            Screen::Main if !app.week_playing() => break,
            Screen::TeamScreen | Screen::CupDraw | Screen::WeekNews => app.key(Key::Enter),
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
    openings
}
