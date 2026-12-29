//! T165: mixed original/native loading and the first world-backed screens.
use onenil_campaign::{world::SAVE_SIZE, Campaign};
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "onenil-desktop-world-{}-{}",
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
    let mut bytes = vec![0; offsets_at + 2 * 3922 + 3921 + 3921];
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

#[test]
fn direct_load_and_f7_write_the_save_byte_for_byte_and_leave_the_league_untouched() {
    let fixture = Fixture::new();
    let (save, league) = fixture.write_world();
    let before = (
        std::fs::read(&save).unwrap(),
        std::fs::read(&league).unwrap(),
    );
    let mut app = loaded(&fixture);
    assert_eq!(app.controller.editor.campaign.club.name, "Managed");
    assert_eq!(app.controller.editor.campaign.manager.name, "Boss");
    assert_eq!(app.controller.editor.campaign.cash, 123_456);
    assert!(app.controller.editor.campaign.is_original_world());
    // [T199, owner decision O3] F7 in a world session writes the player's `.1-0` byte for byte: an unplayed world is
    // written as it was loaded, and the league file is never written.
    app.key(Key::F7);
    assert_eq!(app.controller.message, "Game saved.");
    assert_eq!(std::fs::read(&save).unwrap(), before.0);
    assert_eq!(std::fs::read(&league).unwrap(), before.1);
    assert!(!fixture.0.join("SAVE1.json").exists());
    assert_eq!(
        format!("{:x}", Sha256::digest(&before.0)),
        app.controller.editor.campaign.origin.save_sha256
    );
}

#[test]
fn mixed_chooser_and_invalid_load_preserve_live_state() {
    let fixture = Fixture::new();
    let (save, league) = fixture.write_world();
    Campaign::initial()
        .unwrap()
        .save(&fixture.0.join("SAVE1.json"))
        .unwrap();
    let mut app = Application::new(fixture.0.clone(), fixture.0.join("SAVE1.json"), false).unwrap();
    app.choose_save();
    assert_eq!(app.controller.screen, Screen::SavedGames);
    assert_eq!(app.controller.load_entries, ["OTHER.1-0", "SAVE1"]);
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Main);
    assert!(app.controller.editor.campaign.is_original_world());
    let campaign = app.controller.editor.campaign.clone();
    let target = app.save_path.clone();
    let mut bad = save_bytes();
    bad[0] ^= 1;
    std::fs::write(&save, bad).unwrap();
    app.choose_save();
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::SavedGames);
    assert_eq!(app.controller.editor.campaign, campaign);
    assert_eq!(app.save_path, target);
    assert!(app.controller.message.contains("refused"));
    std::fs::remove_file(league).unwrap();
    app.choose_save();
    app.key(Key::Enter);
    assert!(app.controller.message.contains("no sibling DAT"));
}

#[test]
fn league_matching_is_unique_and_a_missing_explicit_dos_save_never_seeds() {
    let fixture = Fixture::new();
    let (save, league) = fixture.write_world();
    let app = Application::new(fixture.0.clone(), save.clone(), true).unwrap();
    assert!(app.controller.editor.campaign.is_original_world());
    std::fs::write(fixture.0.join("OTHER.DAT"), league_bytes()).unwrap();
    let error = Application::new(fixture.0.clone(), save, true)
        .err()
        .expect("an ambiguous DOS league must abort direct load");
    assert!(error.contains("more than one"), "{error}");

    let invalid = fixture.0.join("INVALID.1-0");
    let bytes = b"ENG";
    std::fs::write(&invalid, bytes).unwrap();
    let error =
        Application::new_with_league(fixture.0.clone(), invalid.clone(), true, Some(league))
            .err()
            .expect("an invalid DOS save must abort direct load");
    assert!(error.contains("Load refused"), "{error}");
    assert!(error.contains(invalid.to_str().unwrap()), "{error}");
    assert_eq!(std::fs::read(&invalid).unwrap(), bytes);

    let missing = fixture.0.join("MISSING.1-0");
    let error = Application::new(fixture.0.clone(), missing, true)
        .err()
        .expect("a missing explicit DOS save must abort direct load");
    assert!(error.contains("Load refused"), "{error}");
}

#[test]
fn startup_y_lists_original_saves_and_loads_the_selection() {
    let fixture = Fixture::new();
    let (other, _) = fixture.write_world();
    let missing = fixture.0.join("MISSING.1-0");
    std::fs::write(fixture.0.join("AAA.json"), b"not a DOS save").unwrap();
    let mut app = Application::new(fixture.0.clone(), missing.clone(), false).unwrap();
    app.startup();
    app.key(Key::Y);
    assert_eq!(app.controller.screen, Screen::Main);
    assert_eq!(app.save_path, other);

    let selected = fixture.0.join("SELECTED.1-0");
    std::fs::write(&selected, save_bytes()).unwrap();
    let mut app = Application::new(fixture.0.clone(), missing, false).unwrap();
    app.startup();
    app.key(Key::Y);
    assert_eq!(app.controller.screen, Screen::SavedGames);
    assert_eq!(app.controller.load_entries, ["OTHER", "SELECTED"]);
    app.key(Key::End);
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::SavedGames);
    assert_eq!(app.controller.load_index, 1);
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Main);
    assert_eq!(app.save_path, selected);
}

#[test]
fn startup_y_with_no_original_saves_keeps_the_opening_question() {
    let fixture = Fixture::new();
    std::fs::write(fixture.0.join("NATIVE.json"), b"not a DOS save").unwrap();
    let missing = fixture.0.join("MISSING.1-0");
    let mut app = Application::new(fixture.0.clone(), missing.clone(), false).unwrap();
    app.startup();
    app.key(Key::Y);
    assert_eq!(app.controller.screen, Screen::Startup);
    assert!(!app.controller.editor.campaign.is_original_world());
    assert_eq!(app.controller.message, "Cannot find any saved games");
    assert!(!missing.exists());
}

#[test]
fn players_tables_results_and_statistics_read_the_world_not_the_seed() {
    let fixture = Fixture::new();
    fixture.write_world();
    let mut app = loaded(&fixture);
    // the views and clamped keys here are those of a session without the player's executable, which a machine that has
    // one loads (and then has the original's screens, T202)
    app.controller.original = None;
    app.key(Key::Space);
    assert_eq!(app.controller.screen, Screen::Players);
    assert_eq!(app.controller.editor.player(1).unwrap().name, "A Player");
    app.key(Key::Insert);
    app.key(Key::Escape);
    for _ in 1..6 {
        app.key(Key::Down);
    }
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::LeagueTables);
    for _ in 0..5 {
        app.key(Key::Down);
    }
    assert_eq!(app.controller.league_division, 4);
    let played =
        onenil_desktop::played_league::for_campaign(&app.controller.editor.campaign).unwrap();
    assert_eq!(played.rows.len(), 16);
    assert_eq!(played.rows[0].club, "C1");
    assert_eq!(played.results.len(), 1);
    assert_eq!(
        (played.results[0].home_goals, played.results[0].away_goals),
        (2, 1)
    );
    app.key(Key::Escape);
    app.controller.menu = 11;
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Statistics);
    assert!(!app.controller.statistics_locked);
    assert_eq!(app.controller.statistics.division_name(), "DIV1");
    let panels = app.controller.statistics.panels().unwrap();
    assert_eq!(panels.top_scorers[0].name, "A Player");
    assert_eq!(panels.top_scorers[0].goals, 3);
    assert_eq!(panels.form[0].club, "Managed");
    for _ in 0..4 {
        app.key(Key::Down);
    }
    assert_eq!(app.controller.statistics.division_name(), "DIV5");
    app.key(Key::Escape);
    app.controller.menu = 3;
    let before = app.controller.editor.campaign.clone();
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::Main);
    assert_eq!(app.controller.editor.campaign, before);
    assert!(app.controller.message.contains("unavailable"));
}

#[cfg(feature = "raster")]
#[test]
fn the_main_raster_has_no_seeded_opponent_residue() {
    let fixture = Fixture::new();
    fixture.write_world();
    let app = loaded(&fixture);
    let font = std::env::var_os("ONENIL_DESKTOP_FONT").unwrap();
    let mut renderer = onenil_desktop::render::Renderer::new(std::path::Path::new(&font)).unwrap();
    renderer.draw(&app.controller);
    let screen = renderer.screen_text();
    assert!(screen.contains("Managed"));
    assert!(screen.contains("Boss"));
    assert!(screen.contains("123,456"));
    assert!(screen.contains("Opponent"));
    assert!(!screen.contains("P St Germain"));
    assert!(!screen.contains("Fernandez"));
}

/// [confirmed: F642] with the player's executable loaded, the table opens on the manager's league and the keys go round
/// the five pages. A synthetic executable: the keys read none of its bytes.
#[test]
fn the_table_pages_go_round_in_a_loaded_original_game() {
    let fixture = Fixture::new();
    fixture.write_world();
    let mut app = loaded(&fixture);
    app.controller.original = Some(onenil_desktop::controller::Original {
        exe: std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[])),
        colours: [0; 16],
    });
    app.controller.menu = 6;
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::LeagueTables);
    let world = app.controller.editor.campaign.world().unwrap();
    let own = usize::from(world.division(world.managed_club()).min(4));
    assert_eq!(app.controller.league_division, own);
    app.key(Key::Home);
    for (key, page) in [
        (Key::Up, 4),
        (Key::Down, 0),
        (Key::Enter, 1),
        (Key::Delete, 0),
        (Key::End, 4),
        (Key::Right, 0),
        (Key::PageUp, 4),
        (Key::Home, 0),
        (Key::Insert, 0),
    ] {
        app.key(key);
        assert_eq!(app.controller.league_division, page, "{key:?}");
        assert_eq!(app.controller.screen, Screen::LeagueTables);
    }
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Main);
}

/// [confirmed: F643] with the player's executable loaded, the menu's Cashflow opens the statement and any key leaves;
/// Insert keeps the screen for its row, and every visit counts a week of stadium work off.
#[test]
fn cash_flow_opens_from_the_menu_and_any_key_leaves() {
    let fixture = Fixture::new();
    fixture.write_world();
    let mut app = loaded(&fixture);
    app.controller.original = Some(onenil_desktop::controller::Original {
        exe: std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[])),
        colours: [0; 16],
    });
    app.controller.menu = 16;
    for key in [Key::Enter, Key::Escape, Key::Down] {
        app.key(Key::Enter);
        assert_eq!(app.controller.screen, Screen::WeekStatement);
        app.key(key);
        assert_eq!(app.controller.screen, Screen::Main);
    }
    app.key(Key::Enter);
    app.key(Key::Insert);
    assert_eq!(app.controller.screen, Screen::WeekStatement);
    assert!(app.controller.cashflow.as_ref().unwrap().row.is_some());
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Main);
    // five weeks of work in the first manager's record (word +2)
    let (save, _) = fixture.files();
    let mut bytes = std::fs::read(&save).unwrap();
    let work = onenil_campaign::guest::Region::Managers.offset() + 2;
    bytes[work] = 5;
    std::fs::write(&save, bytes).unwrap();
    let mut app = loaded(&fixture);
    app.controller.original = Some(onenil_desktop::controller::Original {
        exe: std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[])),
        colours: [0; 16],
    });
    app.controller.menu = 16;
    for _ in 0..2 {
        app.key(Key::Enter);
        app.key(Key::Enter);
        assert_eq!(app.controller.screen, Screen::Main);
    }
    let world = app.controller.editor.campaign.world().unwrap();
    assert_eq!(world.save_bytes()[work], 3);
}

/// [confirmed: F644 §3] with the player's executable loaded, Cup results opens on page 1 and the keys walk the pages that
/// are there in the week; Esc leaves. A synthetic executable: the pages' first weeks are stated here as made-up bytes.
#[test]
fn cup_results_opens_from_the_menu_and_the_keys_walk_the_pages() {
    let fixture = Fixture::new();
    fixture.write_world();
    let mut app = loaded(&fixture);
    // the first week of each page 1 to 11: the second pages only later than any week here
    let weeks: [u8; 11] = [0, 250, 0, 250, 0, 250, 0, 250, 0, 250, 250];
    app.controller.original = Some(onenil_desktop::controller::Original {
        exe: std::sync::Arc::new(onenil_campaign::exe::Exe::synthetic(&[(0x02BE, &weeks)])),
        colours: [0; 16],
    });
    app.controller.menu = 8;
    app.key(Key::Enter);
    assert_eq!(app.controller.screen, Screen::CupResults);
    for (key, page) in [
        (Key::Down, 3),
        (Key::Right, 5),
        (Key::Up, 3),
        (Key::C, 7),
        (Key::Exhibition, 9),
        (Key::Down, 1),
        (Key::U, 5),
        (Key::L, 1),
        (Key::F, 3),
        (Key::End, 1),
        (Key::Left, 9),
        (Key::Home, 1),
        (Key::Insert, 1),
    ] {
        app.key(key);
        assert_eq!(app.controller.cup_page, page, "{key:?}");
        assert_eq!(app.controller.screen, Screen::CupResults);
    }
    app.key(Key::Escape);
    assert_eq!(app.controller.screen, Screen::Main);
}
