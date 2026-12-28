//! T199: PLAY NEXT GAME in a world session runs the native week (milestone 1, the advance).
//! Synthetic worlds only (no original byte); the week of a synthetic world stops at a routine not ported yet, or at the
//! missing executable, and that stop is a stated refusal that leaves the session's world exactly as it was.
mod common;

use onenil_campaign::world::{World, SAVE_SIZE};
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    week::{auto_save_on, play_world_week, write_world_save},
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "onenil-desktop-t199-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn files(&self) -> (PathBuf, PathBuf) {
        (self.0.join("OTHER.1-0"), self.0.join("SCOT-95.DAT"))
    }
    fn write_world(&self) -> (PathBuf, PathBuf) {
        let (save, league) = self.files();
        std::fs::write(&save, save_bytes()).unwrap();
        std::fs::write(&league, league_bytes()).unwrap();
        (save, league)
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
    // as long as a real league file, whose later blocks the machine reads at load
    let mut bytes = vec![0; 40_000];
    assert!(offsets_at + 2 * 3922 + 3921 + 3921 <= bytes.len());
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    word(&mut bytes, 4, (pool.len() - 1) as u16);
    for club in 1..=176u16 {
        let name = match club {
            7 => "Managed".to_owned(),
            130 => "Opponent".to_owned(),
            _ => format!("C{club}"),
        };
        text(&mut bytes, 118 + 16 * (usize::from(club) - 1), &name);
    }
    for division in 0..7usize {
        text(&mut bytes, 6 + 16 * division, &format!("DIV{division}"));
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
fn save_bytes() -> Vec<u8> {
    let mut bytes = vec![0; SAVE_SIZE];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    bytes[144_042] = 4;
    bytes[144_043] = 1;
    bytes[144_046] = 1;
    word(&mut bytes, 144_047, 1);
    text(&mut bytes, 159_651, "Boss");
    bytes[144_577] = 7;
    bytes[154_447 + 82..154_447 + 86].copy_from_slice(&123_456i32.to_le_bytes());
    bytes[3 + 8] = 7;
    bytes[3 + 8 + 1] = 24;
    bytes[3 + 8 + 6] = 1;
    bytes[3 + 8 + 7] = 1;
    bytes[31_371 + 15 + 5] = 3;
    bytes[31_371 + 15 + 8] = 30;
    bytes[171_653] = b'A';
    let club = 90_186 + 62 * 6;
    word(&mut bytes, club, 1);
    bytes[club + 0x36] = 1;
    bytes[club + 0x37] = 1;
    let row = 101_098 + 12 * 6;
    bytes[row..row + 8].copy_from_slice(&[4, 8, 4, 0, 0, 0, 0, 0]);
    word(&mut bytes, row + 8, 9);
    word(&mut bytes, row + 10, 2);
    for week in 1..=4usize {
        let at = 103_210 + 174 * 6 + 3 * (week - 1);
        bytes[at..at + 3].copy_from_slice(&[0, 130, 0x41]);
        bytes[133_834 + 58 * 6 + week - 1] = 0x12;
    }
    let next = 103_210 + 174 * 6 + 3 * 4;
    bytes[next..next + 3].copy_from_slice(&[0, 130, 1]);
    let reverse = 103_210 + 174 * 129 + 3 * 4;
    bytes[reverse..reverse + 3].copy_from_slice(&[0, 7, 0]);
    for (index, club) in (1..=176u8).enumerate() {
        bytes[144_289 + index] = club;
    }
    bytes[144_042 + 0x2F + 4 + 1] = 7;
    bytes[144_042 + 0x43 + 4 + 1] = 4;
    bytes
}
fn loaded(fixture: &Fixture) -> Application {
    let (save, league) = fixture.files();
    Application::new_with_league(fixture.0.clone(), save, true, Some(league)).unwrap()
}

/// [designed:T199] Before the task a world session answered PLAY NEXT GAME with "unavailable for the loaded original world".
#[test]
fn play_next_game_in_a_world_session_runs_the_native_week() {
    let fixture = Fixture::new();
    fixture.write_world();
    let mut app = loaded(&fixture);
    assert_eq!(app.controller.screen, Screen::Main);
    let before = app.controller.editor.campaign.clone();
    let week = before.world().unwrap().week();
    next_game(&mut app); // menu 0: PLAY NEXT GAME
    let message = app.controller.message.clone();
    assert!(!message.contains("unavailable"), "{message}");
    if message.starts_with("Week played") {
        assert_eq!(
            app.controller.editor.campaign.world().unwrap().week(),
            week + 1,
            "{message}"
        );
    } else {
        // a stated refusal; the world is exactly as it was
        assert!(
            (message.contains("stops at") || message.contains("1-0.EXE"))
                && message.contains("nothing changed"),
            "{message}"
        );
        assert_eq!(app.controller.editor.campaign, before);
    }
}

/// [designed:T199, owner decision O5] two human managers: the week is refused first, with its reason, and nothing changes.
#[test]
fn a_two_manager_world_is_refused_with_its_reason() {
    let mut bytes = save_bytes();
    bytes[144_578] = 4; // the second human club
    let world = World::new(
        bytes,
        onenil_campaign::world::League::new(league_bytes()).unwrap(),
    )
    .unwrap();
    assert_eq!(world.humans(), (7, 4));
    let refusal = play_world_week(&world, None, None).unwrap_err();
    assert!(
        refusal.contains("Two-manager") && refusal.contains("O5"),
        "{refusal}"
    );
}

/// [designed:T199] a week that cannot run (no executable attached) says so and returns no world.
#[test]
fn a_week_that_stops_is_a_refusal_not_a_panic() {
    let world = World::new(
        save_bytes(),
        onenil_campaign::world::League::new(league_bytes()).unwrap(),
    )
    .unwrap();
    let refusal = play_world_week(&world, None, None).unwrap_err();
    assert!(
        refusal.contains("1-0.EXE") && refusal.contains("nothing changed"),
        "{refusal}"
    );
}

/// [designed:T199, owner decision O3] F7 writes the changed world's `.1-0` byte for byte (the writer is T166's: the image as it
/// stands), the league is untouched, no temporary file stays, and a world loaded from what was written is the same world.
#[test]
fn f7_writes_the_changed_world_byte_for_byte() {
    let fixture = Fixture::new();
    let (save, league) = fixture.write_world();
    let league_before = std::fs::read(&league).unwrap();
    let mut changed = save_bytes();
    changed[154_447 + 82..154_447 + 86].copy_from_slice(&987_654i32.to_le_bytes()); // the cash
    std::fs::write(&save, &changed).unwrap();
    let mut app = loaded(&fixture);
    // the session's world is now another one (what a played week leaves), then F7
    let world = World::new(
        save_bytes(),
        onenil_campaign::world::League::load(&league).unwrap(),
    )
    .unwrap();
    app.controller.editor.campaign = onenil_campaign::Campaign::from_world(world.clone()).unwrap();
    app.key(Key::F7);
    assert_eq!(app.controller.message, "Game saved.");
    assert_eq!(
        std::fs::read(&save).unwrap(),
        world.save_bytes(),
        "byte for byte"
    );
    assert_ne!(
        std::fs::read(&save).unwrap(),
        changed,
        "the file was rewritten"
    );
    assert_eq!(
        std::fs::read(&league).unwrap(),
        league_before,
        "the league is never written"
    );
    assert!(
        !fixture.0.join("OTHER.1-0.new").exists(),
        "no temporary file stays"
    );
    let again = World::load(&save, &league).unwrap();
    assert_eq!(again.save_sha256(), world.save_sha256());
}

/// [designed:T199] a write that cannot be made says so and leaves the old file whole.
#[test]
fn a_failed_save_leaves_the_old_file_whole() {
    let fixture = Fixture::new();
    let (save, league) = fixture.write_world();
    let world = World::load(&save, &league).unwrap();
    let before = std::fs::read(&save).unwrap();
    let refusal =
        write_world_save(&world, &fixture.0.join("missing-directory/SAVE1.1-0")).unwrap_err();
    assert!(refusal.contains("cannot write"), "{refusal}");
    assert_eq!(std::fs::read(&save).unwrap(), before);
}

/// [confirmed: F248 item 2] the autosave follows the byte `+0xF4` of the week-state record (Auto save game).
#[test]
fn the_autosave_follows_the_setting_byte() {
    let at = onenil_campaign::guest::Region::State.offset() + 0xF4;
    let mut bytes = save_bytes();
    let league = || onenil_campaign::world::League::new(league_bytes()).unwrap();
    assert!(!auto_save_on(&World::new(bytes.clone(), league()).unwrap()));
    bytes[at] = 1;
    assert!(auto_save_on(&World::new(bytes, league()).unwrap()));
}

/// [designed:T199, T250] With Watch match on the week is played as watched (this synthetic world's stops at O8, as any
/// week of it may); the panel's choice goes into the game, so F7 saves it.
#[test]
fn watch_match_is_the_games_own_setting() {
    let fixture = Fixture::new();
    let (save, _) = fixture.write_world();
    let mut bytes = save_bytes();
    let at = onenil_campaign::guest::Region::State.offset() + 0xF2;
    bytes[at] = 1;
    std::fs::write(&save, &bytes).unwrap();
    let mut app = loaded(&fixture);
    assert!(app.controller.watch_match);
    let before = app.controller.editor.campaign.clone();
    next_game(&mut app);
    assert!(
        !app.controller.message.contains("Watch match off"),
        "{}",
        app.controller.message
    );
    assert_eq!(app.controller.editor.campaign, before);
    turn_watch_off(&mut app);
    app.key(Key::F7);
    assert_eq!(std::fs::read(&save).unwrap()[at], 0);
}
/// PLAY NEXT GAME, then the window's updates until the week is in.
fn next_game(app: &mut Application) {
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
        // [confirmed: F643] the week's statement: left by any key
        if app.controller.screen == Screen::Asked {
            app.key(Key::Escape);
        }
    }
}
fn turn_watch_off(app: &mut Application) {
    for _ in 0..15 {
        app.key(Key::Down);
    }
    app.key(Key::Enter); // Game configuration
    assert_eq!(app.controller.screen, Screen::Configuration);
    app.key(Key::Enter); // Watch match
    app.key(Key::Escape);
    for _ in 0..15 {
        app.key(Key::Up);
    }
    assert!(!app.controller.watch_match);
}

/// The shipped game copied into a fixture, or `None` without the player's files.
fn shipped(fixture: &Fixture) -> Option<(PathBuf, PathBuf)> {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"))
        .join("One-Nil96");
    onenil_campaign::exe::Exe::find_cached()?;
    let save = fixture.0.join("SAVE1.1-0");
    let league = fixture.0.join("ENGL-95.DAT");
    std::fs::copy(root.join("SAVE1.1-0"), &save).ok()?;
    std::fs::copy(root.join("ENGL-95.DAT"), &league).ok()?;
    Some((save, league))
}
fn open(fixture: &Fixture, save: &std::path::Path, league: &std::path::Path) -> Application {
    Application::new_with_league(
        fixture.0.clone(),
        save.to_owned(),
        true,
        Some(league.to_owned()),
    )
    .unwrap()
}
fn play(app: &mut Application, weeks: usize) {
    for _ in 0..weeks {
        next_game(app);
        assert!(
            app.controller.message.starts_with("Week played"),
            "{}",
            app.controller.message
        );
    }
}
fn sha(bytes: &[u8]) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(bytes))
}

/// [confirmed: archaeology T167; onenil `records/T182/weeks-r0001.json`] Done-when 1 and 3: the shipped game plays weeks
/// 1 to 4 in the window and F7 writes the original's week-4 image, byte for byte.
#[test]
fn the_shipped_game_plays_four_weeks_as_the_original_does() {
    let fixture = Fixture::new();
    let Some((save, league)) = shipped(&fixture) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let mut app = open(&fixture, &save, &league);
    turn_watch_off(&mut app);
    let world = app.controller.editor.campaign.world().unwrap();
    let (week, funds) = (world.week(), world.cash());
    play(&mut app, 4);
    let world = app.controller.editor.campaign.world().unwrap();
    assert_eq!(world.week(), week + 4);
    assert_ne!(world.cash(), funds);
    app.key(Key::F7);
    assert_eq!(
        sha(&std::fs::read(&save).unwrap()),
        "8d326ad475b8904aa153d994ee921b78f22317af1938960d3315c3f15864fbe7"
    );
}

/// [designed:T199] Two weeks, F7, the file loaded in a new session, two more: the save does not hold the machine's
/// data-segment cells, so this shows whether anything the week reads is lost by a load.
#[test]
fn a_load_between_the_weeks_changes_nothing() {
    let fixture = Fixture::new();
    let Some((save, league)) = shipped(&fixture) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let mut app = open(&fixture, &save, &league);
    turn_watch_off(&mut app);
    play(&mut app, 4);
    let straight = app
        .controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec();
    let again = Fixture::new();
    let (save2, league2) = shipped(&again).unwrap();
    let mut first = open(&again, &save2, &league2);
    turn_watch_off(&mut first);
    play(&mut first, 2);
    first.key(Key::F7);
    drop(first);
    let mut second = open(&again, &save2, &league2);
    play(&mut second, 2);
    let reloaded = second
        .controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec();
    let differing: Vec<usize> = (0..straight.len())
        .filter(|&at| straight[at] != reloaded[at])
        .collect();
    assert!(
        differing.is_empty(),
        "{} bytes differ after a load, first at {:?}",
        differing.len(),
        &differing[..differing.len().min(12)]
    );
}

/// [designed:T199] The week runs off the window's thread: keys change nothing until it is in.
#[test]
fn a_week_being_played_takes_no_keys() {
    let fixture = Fixture::new();
    fixture.write_world();
    let mut app = loaded(&fixture);
    app.key(Key::Enter);
    assert!(app.week_playing());
    assert_eq!(app.controller.message, "Playing the week ...");
    app.key(Key::Down);
    app.key(Key::F7);
    assert_eq!(
        (app.controller.menu, app.controller.save_requested),
        (0, false)
    );
    let limit = common::Limit::new();
    while app.week_playing() {
        std::thread::sleep(std::time::Duration::from_millis(1));
        app.update();
        limit.check(&app);
        common::answer_week_screen(&mut app);
        // [F624 §2.3] the team screen before the match: left by its first item
        if app.controller.screen == Screen::TeamScreen {
            app.key(Key::Enter);
        }
        // [confirmed: F643] the week's statement: left by any key
        if app.controller.screen == Screen::Asked {
            app.key(Key::Escape);
        }
    }
    assert_ne!(app.controller.message, "Playing the week ...");
}
