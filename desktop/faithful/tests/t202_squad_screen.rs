//! T202: the Players screen of a loaded game changes the game the week plays. The digests are those of the original's
//! recorded visits (archaeology `runs/T670/squad-r0001.json`); skipped without the player's own files (rule 14).
use onenil_campaign::{exe::Exe, guest::Region};
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
    original_screen,
    squad_screen::{List, Mode},
};
use sha2::{Digest, Sha256};

fn digest(app: &Application) -> String {
    let world = app.controller.editor.campaign.world().expect("a world");
    Sha256::digest(world.save_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The shipped game with Watch match off, at the main menu; `None` without the files.
fn shipped(tag: &str) -> Option<(Application, std::path::PathBuf)> {
    let exe = Exe::find_cached()?;
    let folder = exe.parent()?.to_owned();
    let dir =
        std::env::temp_dir().join(format!("onenil-desktop-t202-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["SAVE1.1-0", "ENGL-95.DAT"] {
        std::fs::copy(folder.join(name), dir.join(name)).ok()?;
    }
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    // the configuration's first row
    app.controller.menu = 15;
    for key in [Key::Enter, Key::Enter, Key::Escape] {
        app.key(key);
    }
    app.controller.menu = 1;
    assert_eq!(
        digest(&app),
        "dc70e038770896c1",
        "{}",
        app.controller.message
    );
    Some((app, dir))
}

#[test]
fn an_exchange_on_the_players_screen_changes_the_game_the_week_plays() {
    let Some((mut app, dir)) = shipped("swap") else {
        eprintln!("skipped: no originals");
        return;
    };
    for key in [
        Key::Space,
        Key::Down,
        Key::Enter,
        Key::Down,
        Key::Enter,
        Key::Escape,
    ] {
        app.key(key);
    }
    assert_eq!(
        app.controller.screen,
        Screen::Main,
        "{}",
        app.controller.message
    );
    assert_eq!(
        digest(&app),
        "8a3a1aec824257cb",
        "the original's swap of 2 and 3"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn looking_at_the_squad_writes_what_the_original_writes() {
    let Some((mut app, dir)) = shipped("look") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.key(Key::Space);
    assert_eq!(
        app.controller.screen,
        Screen::Squad,
        "{}",
        app.controller.message
    );
    let page = app.controller.squad_screen.as_ref().unwrap().page();
    assert!(page.is_some(), "the screen is drawn");
    app.key(Key::Escape);
    assert_eq!(digest(&app), "9662b2853cc13433");
    std::fs::remove_dir_all(dir).unwrap();
}

/// The recorded visits' keys (the original's codes): 32 space, 5 up, 6 down, 9 Home, 2 Return, 1 Escape, letters as typed.
fn key(code: u8) -> Key {
    match code {
        32 => Key::Space,
        5 => Key::Up,
        6 => Key::Down,
        9 => Key::Home,
        2 => Key::Enter,
        1 => Key::Escape,
        other => Key::Char(char::from(other)),
    }
}

/// `space`, `down` Downs, the other keys.
fn keys(down: usize, rest: &[u8]) -> Vec<u8> {
    let mut keys = vec![32];
    keys.extend(std::iter::repeat_n(6, down));
    keys.extend_from_slice(rest);
    keys
}

/// `runs/T670/squad-r0001.json` and `runs/T657/{release,transfer}-r0001.json`: each visit's keys and image after it.
#[test]
fn the_recorded_visits_give_the_originals_images() {
    let visits: [(&str, Vec<u8>, &str); 14] = [
        ("swap-10-12", keys(9, &[2, 6, 6, 2, 1]), "89e77892738f8c4f"),
        (
            "swap-15-20",
            keys(14, &[2, 6, 6, 6, 6, 6, 2, 1]),
            "cf38525db84dadc2",
        ),
        ("pick-empty", keys(19, &[2, 1]), "9662b2853cc13433"),
        ("r-row5", keys(4, &[b'r', 1]), "f52c8728a0cbfa85"),
        ("R-row5", keys(4, &[b'R', 1]), "bd33d7cffa192d4a"),
        ("r-keeper", keys(0, &[b'r', 32, 1]), "9662b2853cc13433"),
        (
            "club-position",
            keys(4, &[b'r', b'C', 1]),
            "9662b2853cc13433",
        ),
        (
            "release-15-no",
            keys(14, &[b'F', b'n', 1]),
            "9662b2853cc13433",
        ),
        (
            "release-15",
            keys(14, &[b'F', b'y', b'y', 1]),
            "c1557c5072a45bfe",
        ),
        (
            "release-17",
            keys(16, &[b'F', b'y', b'y', 1]),
            "1df400b6d36f32b1",
        ),
        ("list-15-no", keys(14, &[b'S', b'n', 1]), "9662b2853cc13433"),
        ("list-15", keys(14, &[b'S', b'y', 2, 1]), "847986d9f3143aab"),
        ("unlist-10", keys(9, &[b'U', 1]), "f55ef5b428c99913"),
        ("unlist-10-no", keys(9, &[1]), "9662b2853cc13433"),
    ];
    let mut wrong = Vec::new();
    for (name, keys, want) in visits {
        let Some((mut app, dir)) = shipped(name) else {
            eprintln!("skipped: no originals");
            return;
        };
        for code in keys {
            app.key(key(code));
        }
        let got = digest(&app);
        if got != want || app.controller.screen != Screen::Main {
            wrong.push(format!("{name}: {got} {:?}", app.controller.screen));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `runs/T657/contract-r0001.json` and `runs/T662/terms-r0001.json`: the new-contract screen's recorded visits.
#[test]
fn the_contract_screens_visits_give_the_originals_images() {
    let at = |rest: &[u8]| keys(14, &[&[b'N'], rest].concat());
    let repeat = |code: u8, n: usize| std::iter::repeat_n(code, n);
    let low = |down: usize| -> Vec<u8> {
        [
            vec![5, 5, 5, 2],
            repeat(6, down).collect(),
            vec![2, 2, 2, 2, 32],
        ]
        .concat()
    };
    let visits: Vec<(&str, Vec<u8>, &str)> = vec![
        ("contract-look", at(&[1, 1]), "bfd97e494de02df3"),
        (
            "contract-15",
            at(&[2, 2, 2, 2, 2, 32, 1, 1]),
            "60b71349b363dff1",
        ),
        (
            "contract-more",
            at(&[
                vec![2],
                repeat(5, 10).collect(),
                vec![2, 2],
                repeat(9, 5).collect(),
                vec![2, 2, 32, 1, 1],
            ]
            .concat()),
            "a410eab81edb6c6a",
        ),
        (
            "contract-low-once",
            at(&[low(30), vec![1, 1]].concat()),
            "bfd97e494de02df3",
        ),
        (
            "contract-low-ends",
            at(&[low(30), vec![2, 2, 2, 2, 2, 32, 2, 2, 2, 2, 2, 32, 2, 1]].concat()),
            "bfd97e494de02df3",
        ),
        (
            "contract-no-internationals",
            at(&[2, 2, 5, 2, 2, 2, 32, 1, 1]),
            "bfd97e494de02df3",
        ),
    ];
    let mut wrong = Vec::new();
    for (name, keys, want) in visits {
        let Some((mut app, dir)) = shipped(name) else {
            eprintln!("skipped: no originals");
            return;
        };
        for code in keys {
            app.key(key(code));
            if app.controller.screen == Screen::Squad {
                assert!(app
                    .controller
                    .squad_screen
                    .as_ref()
                    .unwrap()
                    .page()
                    .is_some());
            }
        }
        let got = digest(&app);
        if got != want || app.controller.screen != Screen::Main {
            wrong.push(format!(
                "{name}: {got} {:?} {}",
                app.controller.screen, app.controller.message
            ));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// [confirmed: F639, F230] the team's tactics from the main menu: a row's Return flips its bit of the club's byte `+0x39`
/// in the world the week plays, Escape keeps the row for the next opening, and the screen is the menu with the box over it.
#[test]
fn the_tactics_flip_the_clubs_byte_and_keep_their_row() {
    let Some((mut app, dir)) = shipped("tactics") else {
        eprintln!("skipped: no originals");
        return;
    };
    let before = app
        .controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec();
    // [confirmed: F623] T opens the club's tactics even when Next opponents is highlighted.
    app.controller.menu = 2;
    app.key(Key::T);
    assert_eq!(app.controller.screen, Screen::Squad);
    // up from the first row is the eighth, "zonal" or "man to man"
    for key in [Key::Up, Key::Enter] {
        app.key(key);
    }
    let page = app
        .controller
        .squad_screen
        .as_ref()
        .unwrap()
        .page()
        .unwrap();
    let line: String = (22..55)
        .map(|c| original_screen::character(page.at(23, c).0))
        .collect();
    assert!(
        line.contains("zonal") || line.contains("man to man"),
        "{line}"
    );
    assert_eq!(page.at(23, 22).1, 0x70);
    app.key(Key::Escape);
    assert_eq!(
        (app.controller.screen, app.controller.remembered.club_view),
        (Screen::Main, 3)
    );
    let after = app
        .controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec();
    let changed: Vec<u8> = before
        .iter()
        .zip(&after)
        .filter(|(a, b)| a != b)
        .map(|(a, b)| a ^ b)
        .collect();
    assert_eq!(changed, [0x80]);
    // `T` opens it again on the row it was left on, and a second Return puts the byte back
    for key in [Key::T, Key::Enter, Key::Escape] {
        app.key(key);
    }
    assert_eq!(
        app.controller.editor.campaign.world().unwrap().save_bytes(),
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F680] the boxes with no question: a youth player is not sold and a trialist not released, each with its
/// message; `U` on a player with no weeks left opens the contract screen; a question takes only `y`, `n` and Escape.
#[test]
fn the_squads_boxes_answer_as_the_original_draws_them() {
    let Some((mut app, dir)) = shipped("boxes") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.controller.menu = 1;
    app.key(Key::Enter);
    let squad = app.controller.squad_screen.as_ref().unwrap();
    let [trialist, youth, done] = [1, 2, 3].map(|row| squad.player_at(row));
    app.key(Key::Escape);
    // the same save with the first a trialist, the second sixteen, the third's contract run out
    let mut save = app
        .controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec();
    save[Region::Players15.offset() + 15 * trialist + 0xD] = 3;
    save[Region::Players8.offset() + 8 * youth + 1] = 16;
    save[Region::Players15.offset() + 15 * done + 0xC] = 0;
    std::fs::write(dir.join("SAVE1.1-0"), save).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    app.controller.menu = 1;
    app.key(Key::Enter);
    let said = |app: &Application| {
        app.controller
            .squad_screen
            .as_ref()
            .unwrap()
            .message
            .clone()
    };
    app.key(Key::Char('f'));
    assert_eq!(said(&app), "You can't sack trialists : hit any key");
    for key in [Key::Space, Key::Down, Key::Char('s')] {
        app.key(key);
    }
    assert_eq!(said(&app), "You can't sell youth players : hit any key");
    for key in [Key::Space, Key::Down, Key::Char('f'), Key::Enter] {
        app.key(key);
    }
    assert!(said(&app).starts_with("Get rid of "), "{}", said(&app));
    for key in [Key::Escape, Key::Char('u')] {
        app.key(key);
    }
    assert_eq!(
        app.controller.squad_screen.as_ref().unwrap().mode,
        Mode::Contract
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F339, F333] Space opens the player's screen: a letter or Return chooses an item that can be chosen, and the
/// fifth opens his tactics, whose Return gives him his own; the world the week plays takes both.
#[test]
fn the_player_screen_runs_its_items_on_the_world() {
    let Some((mut app, dir)) = shipped("player") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.controller.menu = 1;
    app.key(Key::Enter);
    let id = app.controller.squad_screen.as_ref().unwrap().player_at(2);
    let at = Region::Players15.offset() + 15 * id + 0xA;
    let before = app.controller.editor.campaign.world().unwrap().save_bytes()[at];
    let mode = |app: &Application| app.controller.squad_screen.as_ref().unwrap().mode;
    for key in [Key::Down, Key::Space, Key::Char('t')] {
        app.key(key);
    }
    assert_eq!(mode(&app), Mode::OwnTactics);
    let page = app
        .controller
        .squad_screen
        .as_ref()
        .unwrap()
        .page()
        .unwrap();
    assert_eq!(page.at(14, 2).1, 0x70);
    app.key(Key::Enter);
    app.key(Key::Escape);
    assert_eq!(mode(&app), Mode::Player);
    let page = app
        .controller
        .squad_screen
        .as_ref()
        .unwrap()
        .page()
        .unwrap();
    let item: String = (59..76)
        .map(|c| original_screen::character(page.at(14, c).0))
        .collect();
    assert!(item.contains("Change tactics"), "{item}");
    for key in [Key::Escape, Key::Escape] {
        app.key(key);
    }
    assert_eq!(app.controller.screen, Screen::Main);
    let after = app.controller.editor.campaign.world().unwrap().save_bytes()[at];
    // the shipped player's first tactic is his own and off: Return turns it on
    assert_eq!(
        (before & 0x11, after),
        (0x10, before | 0x01),
        "{before:02x} {after:02x}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F680 section 4, F462, F491] `H` shows the manager's own list, asks the position and the trial's length
/// (which Escape does not leave), and the youth stands in that list; left and right turn the lists, and a pick in one can
/// be put in the other.
#[test]
fn the_youth_hire_fills_the_managers_list_and_the_lists_exchange() {
    let Some((mut app, dir)) = shipped("youth") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.controller.menu = 1;
    app.key(Key::Enter);
    let squad = |app: &Application| {
        let s = app.controller.squad_screen.as_ref().unwrap();
        (s.mode, s.list, s.player_at(1), s.message.clone())
    };
    for key in [Key::Char('h'), Key::Down, Key::Enter] {
        app.key(key);
        assert!(app
            .controller
            .squad_screen
            .as_ref()
            .unwrap()
            .page()
            .is_some());
    }
    assert_eq!(squad(&app).0, Mode::Trial);
    for key in [Key::Escape, Key::Down] {
        app.key(key);
    }
    assert_eq!(squad(&app).0, Mode::Trial);
    app.key(Key::Enter);
    let (mode, list, youth, _) = squad(&app);
    assert_eq!((mode, list), (Mode::List, List::Own));
    assert_ne!(youth, 0);
    let weeks = Region::Players15.offset() + 15 * youth + 0xC;
    // pick him, turn to the club's list, put him in its last place
    for key in [Key::Enter, Key::Right, Key::End, Key::Enter] {
        app.key(key);
    }
    let page = app
        .controller
        .squad_screen
        .as_ref()
        .unwrap()
        .page()
        .unwrap();
    assert_eq!(page.at(23, 59).1, 0x70);
    assert_eq!(
        app.controller.squad_screen.as_ref().unwrap().player_at(20),
        youth
    );
    app.key(Key::Escape);
    let world = app.controller.editor.campaign.world().unwrap();
    assert_eq!(world.save_bytes()[weeks], 2);
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: archaeology T689] every squad key acts on the manager's own list by the squad's rules: a youth there is
/// not sold, released or given a contract, takes a tactic, and a grown player there is sold and released.
#[test]
fn the_squads_keys_act_on_the_managers_own_list() {
    let Some((mut app, dir)) = shipped("own") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.controller.menu = 1;
    app.key(Key::Enter);
    for key in [Key::Char('h'), Key::Down, Key::Enter, Key::Enter] {
        app.key(key);
    }
    let squad = |app: &Application| {
        let s = app.controller.squad_screen.as_ref().unwrap();
        (s.mode, s.player_at(1), s.message.clone())
    };
    let youth = squad(&app).1;
    for (key, words) in [
        (Key::Char('s'), "You can't sell youth players"),
        (Key::Char('f'), "You can't sack trialists"),
        (Key::Char('n'), "is not 18 yet"),
    ] {
        app.key(key);
        assert!(squad(&app).2.contains(words), "{}", squad(&app).2);
        app.key(Key::Space);
    }
    for key in [Key::Char('t'), Key::Enter, Key::Escape, Key::Space] {
        app.key(key);
    }
    assert_eq!(squad(&app).0, Mode::Player);
    for key in [Key::Escape, Key::Escape] {
        app.key(key);
    }
    let world = app.controller.editor.campaign.world().unwrap();
    let mut save = world.save_bytes().to_vec();
    let row = Region::Players15.offset() + 15 * youth;
    // [confirmed: original 96 shipped-save replay for #569] Positioning cycles from own to the team's.
    assert_eq!(
        save[row + 0xA],
        0x81,
        "the youth's tactics after cycling positioning"
    );
    // the same player grown, contracted and with weeks left: sold, then released from the own list
    save[Region::Players8.offset() + 8 * youth + 1] = 24;
    save[row + 0xC] = 20;
    save[row + 0xD] = 0;
    std::fs::write(dir.join("SAVE1.1-0"), save).unwrap();
    let mut app = Application::new(dir.clone(), dir.join("SAVE1.1-0"), true).unwrap();
    app.controller.menu = 1;
    app.key(Key::Enter);
    for key in [Key::Right, Key::Char('s'), Key::Y, Key::Space] {
        app.key(key);
    }
    let listed = |app: &Application| {
        let s = app.controller.squad_screen.as_ref().unwrap();
        (s.list, s.player_at(1))
    };
    assert_eq!(listed(&app), (List::Own, youth));
    for key in [Key::Char('f'), Key::Y, Key::Y] {
        app.key(key);
    }
    assert_eq!(listed(&app), (List::Own, 0), "{}", squad(&app).2);
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: the listings `232A:0EC4` (the bar over twenty rows, round the ends), `0AB9:CCB2` (`DS:037E` back to 1 only
/// in a match); archaeology T704, week 3] The squad's bar stays where it was left, and `Down` from row 20 is row 1. The
/// original's script lists place 7 with fourteen `Down`s from the row a swap left, 13.
#[test]
fn the_squad_bar_stays_where_it_was_left_and_goes_round() {
    let Some((mut app, dir)) = shipped("bar") else {
        eprintln!("skipped: no originals");
        return;
    };
    let bar = |app: &Application| app.controller.squad_screen.as_ref().expect("open").cursor;
    app.key(Key::Space);
    for _ in 0..12 {
        app.key(Key::Down);
    }
    app.key(Key::Escape);
    app.key(Key::Space);
    assert_eq!(bar(&app), 13, "kept between the screens");
    for _ in 0..14 {
        app.key(Key::Down);
    }
    assert_eq!(bar(&app), 7, "round the end");
    for _ in 0..7 {
        app.key(Key::Up);
    }
    assert_eq!(bar(&app), 20, "round the other");
    // [confirmed: `0AB9:AD43`] the squad behind the club browser has the same bar
    app.key(Key::Escape);
    app.controller.menu = 14;
    for key in [Key::Enter, Key::Space, Key::Down, Key::Down, Key::Down] {
        app.key(key);
    }
    assert_eq!(
        app.controller.teams_screen.as_ref().expect("open").cursor,
        3
    );
    app.key(Key::Escape);
    app.key(Key::Escape);
    assert_eq!(
        app.controller.screen,
        Screen::Main,
        "{}",
        app.controller.message
    );
    app.controller.menu = 1;
    app.key(Key::Space);
    assert_eq!(bar(&app), 3, "moved by the other club's squad");
    std::fs::remove_dir_all(dir).unwrap();
}

/// [confirmed: F333 and F624 in onenil-archaeology 88078834, #569] Return in the reserves' own-tactics panel changes
/// the player it shows. Start with the shipped squad and hire the youth who occupies the first reserve row.
#[test]
fn own_tactics_apply_to_the_reserve_shown() {
    let Some((mut app, dir)) = shipped("reserve-tactics") else {
        eprintln!("skipped: no originals");
        return;
    };
    app.key(Key::Space);
    let first_team = app.controller.squad_screen.as_ref().unwrap().player_at(1);
    for code in [b'h', 2, 2, b't'] {
        app.key(key(code));
    }
    let squad = app.controller.squad_screen.as_ref().unwrap();
    assert_eq!(squad.list, List::Own);
    assert_eq!(squad.mode, Mode::OwnTactics);
    assert_eq!((squad.cursor, squad.own_row), (1, 1));
    let reserve = squad.player_at(squad.cursor);
    assert_ne!(reserve, 0);
    assert_ne!(reserve, first_team);
    let first_bits = 15 * first_team + 0xA;
    let reserve_bits = 15 * reserve + 0xA;
    let first_before = squad.machine.world.u8(Region::Players15, first_bits);
    let reserve_before = squad.machine.world.u8(Region::Players15, reserve_bits);

    app.key(Key::Enter);
    let squad = app.controller.squad_screen.as_ref().unwrap();
    let first_after = squad.machine.world.u8(Region::Players15, first_bits);
    let reserve_after = squad.machine.world.u8(Region::Players15, reserve_bits);
    std::fs::remove_dir_all(dir).unwrap();
    assert_eq!(
        (reserve_after != reserve_before, first_after != first_before),
        (true, false),
        "reserve tactic byte {reserve_before:#04x} to {reserve_after:#04x}, first team {first_before:#04x} to {first_after:#04x}"
    );
    assert_eq!(
        reserve_after & !0x11,
        reserve_before & !0x11,
        "only positioning changes"
    );
}
