//! [designed:T260] `Tab` in a club browser swaps the points for a win between 3 and 2 (archaeology F277 item 5, F646;
//! `0006:07A1` calls it in every mode). Skipped without the player's own files.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{
    application::Application, controller::Key, new_game::Stage, player_panel::View,
    teams_screen::TeamsScreen,
};
use onenil_season::machine::Machine;

/// A new game with `tabs` presses of `Tab` in the club browser.
fn new_game(tabs: usize) -> Option<World> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    folder.join("ENGL-95.DAT").exists().then_some(())?;
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onenil-desktop-t260-points-{}-{}",
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), false).unwrap();
    app.start_new_game(&exe, &folder, ((12, 29), (10, 0)));
    for key in [Key::Enter, Key::Down, Key::Enter, Key::Enter] {
        app.key(key);
    }
    let stage = |app: &Application| app.controller.new_game.as_ref().unwrap().stage.clone();
    assert!(matches!(stage(&app), Stage::Club(_)));
    for _ in 0..tabs {
        app.key(Key::Tab);
    }
    for key in [Key::Enter, Key::Enter, Key::Enter] {
        app.key(key);
    }
    let world = app.controller.editor.campaign.world().cloned();
    std::fs::remove_dir_all(dir).unwrap();
    Some(world.expect("the new game"))
}

fn points_for_a_win(world: &World) -> u8 {
    world.save_bytes()[Region::Dce0.offset()]
}

/// Every club's points and wins after `weeks` weeks (`[DS:D7AA]`: points at +1, home and away wins at +2 and +3).
fn table(world: &World, weeks: usize) -> Vec<(u8, u8)> {
    let exe = Exe::find_cached().unwrap();
    let mut machine: Option<Machine> = None;
    // Watch match off: the table's points are the same either way
    let mut bytes = world.save_bytes().to_vec();
    bytes[Region::State.offset() + 0xF2] = 0;
    let mut world = World::new(bytes, world.league.clone()).unwrap();
    for week in 1..=weeks {
        let (next, after, _) =
            onenil_desktop::week::play_world_week(&world, Exe::load(&exe).ok(), machine.as_ref())
                .unwrap_or_else(|e| panic!("week {week}: {e}"));
        world = next;
        machine = Some(after);
    }
    let rows = &world.save_bytes()[Region::Clubs12.offset()..];
    (0..176)
        .map(|club| {
            let row = &rows[12 * club..][..12];
            (row[1], row[2] + row[3])
        })
        .collect()
}

#[test]
fn tab_in_the_new_games_browser_changes_what_a_win_is_worth() {
    let (Some(two), Some(three), Some(again)) = (new_game(0), new_game(1), new_game(2)) else {
        eprintln!("skipped: no originals");
        return;
    };
    // ENGL-95's own value, flipped once and twice
    assert_eq!(points_for_a_win(&two), 2);
    assert_eq!(points_for_a_win(&three), 3);
    assert_eq!(again.save_bytes(), two.save_bytes());
    // nothing but that byte differs
    let differ = (0..two.save_bytes().len())
        .filter(|&i| two.save_bytes()[i] != three.save_bytes()[i])
        .collect::<Vec<_>>();
    assert_eq!(differ, [Region::Dce0.offset()]);
    // the first week with a league win: later weeks may differ, as the standings do
    let (weeks, before) = (1..=12)
        .map(|weeks| (weeks, table(&two, weeks)))
        .find(|(_, t)| t.iter().any(|&(_, wins)| wins > 0))
        .expect("a league week");
    let after = table(&three, weeks);
    for (club, (&(points, wins), &(more, same))) in before.iter().zip(&after).enumerate() {
        assert_eq!(wins, same, "club {club}");
        assert_eq!(more, points + wins, "club {club}");
    }
}

#[test]
fn tab_in_the_running_games_browsers_swaps_it_too() {
    let (Some(world), Some(exe)) = (new_game(0), Exe::find_cached()) else {
        eprintln!("skipped: no originals");
        return;
    };
    let exe = std::sync::Arc::new(Exe::load(&exe).unwrap());
    let machine = Machine::load(
        exe.clone(),
        world.league.clone(),
        world.save_bytes().to_vec(),
    )
    .ok()
    .unwrap();
    for fixtures in [false, true] {
        let open = if fixtures {
            TeamsScreen::open_fixtures
        } else {
            TeamsScreen::open
        };
        let mut screen = open(machine.clone(), exe.clone(), 3, 1, View::default());
        let points = |screen: &TeamsScreen| GuestWorld::u8(&screen.machine.world, Region::Dce0, 0);
        assert_eq!(points(&screen), 2);
        assert!(!screen.key(Key::Tab).unwrap());
        assert_eq!(points(&screen), 3);
        screen.key(Key::Tab).unwrap();
        assert_eq!(points(&screen), 2);
    }
}
