//! [designed: T252] The human's keys during a shown match, on a synthetic half without originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, Key, KeyPoint};
use onenil_season::week::blank_world;
use onenil_season::week::generated::{self, Entry};
use onenil_season::{guest_rng, Inputs, Unported};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct Half {
    result: Result<(), Unported>,
    speed: u8,
    view: u8,
    ds: Vec<u8>,
    draws: String,
    points: Vec<KeyPoint>,
}

/// One half of three ticks on a blank world, with `script`'s key at its poll number.
fn half(script: &[(usize, Key)]) -> Half {
    let mut world = blank_world();
    let mut ds = vec![0u8; 0x10000];
    ds[0xD0B8] = 1; // the clock runs
    ds[0xD0AE] = 3; // ticks left
    ds[0xA2EC] = 1; // the speaker is off: its routines are not ported
    for k in 1..=22usize {
        ds[0x0B17 + k] = k as u8; // the order of the turns
    }
    // the steps `048C` takes for Up and Down
    ds[0xA338] = 0xFF;
    ds[0xA339] = 1;
    let mut rng = guest_rng();
    rng.attach_trace();
    let points = Arc::new(Mutex::new(Vec::new()));
    let log = points.clone();
    let script = script.to_vec();
    let result = keys(
        move |point| {
            log.lock().unwrap().push(point);
            script.iter().find(|k| k.0 == point.n).map(|k| k.1)
        },
        || generated::run(&mut world, &mut ds, &mut rng, Entry::Half),
    );
    let points = points.lock().unwrap().clone();
    Half {
        result,
        speed: world.u8(Region::State, 2),
        // the byte `DS:D0C0` names (F423)
        view: world.u8(Region::Clubs46, 0x17),
        ds,
        draws: format!("{:?}", rng.take_trace()),
        points,
    }
}

#[test]
fn every_turn_ends_in_a_key_point() {
    let half = half(&[]);
    assert_eq!(half.points.len(), 3 * 22);
    let numbers: Vec<usize> = half.points.iter().map(|p| p.n).collect();
    assert_eq!(numbers, (1..=66).collect::<Vec<_>>());
    assert_eq!(half.points[22].poll.tick, 2);
    assert_eq!((half.speed, half.view), (0, 0));
}

#[test]
fn left_and_right_move_the_speed_byte_within_its_ends() {
    let none = half(&[]);
    // Right at 0 stays; two Lefts, one Right
    let run = half(&[
        (1, Key::Right),
        (2, Key::Left),
        (3, Key::Left),
        (4, Key::Right),
    ]);
    assert_eq!(run.speed, 1);
    assert_eq!(run.draws, none.draws, "speed changes no draw");
    assert_eq!(run.result, none.result);
}

#[test]
fn up_and_down_step_the_view_and_wrap() {
    assert_eq!(half(&[(1, Key::Down)]).view, 1);
    assert_eq!(half(&[(1, Key::Up)]).view, 4);
    assert_eq!(half(&[(1, Key::Down), (30, Key::Down)]).view, 2);
}

#[test]
fn keys_that_change_nothing_change_nothing_and_unread_screens_stop_by_name() {
    let none = half(&[]);
    let quiet = half(&[(5, Key::Space), (6, Key::F9), (7, Key::F9)]);
    assert_eq!((quiet.speed, quiet.view), (0, 0));
    assert_eq!(quiet.draws, none.draws);
    assert_eq!(quiet.ds, none.ds);
    for key in [Key::Esc, Key::Return, Key::R, Key::F10] {
        let run = half(&[(1, key)]);
        assert_eq!(run.result, Err(Unported("0AB9:7C3F")), "{key:?}");
        assert_eq!(run.points.len(), 1, "{key:?}");
    }
}

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

/// Week 1 of the shipped save watched with `script`'s keys: its draws and the speed byte it leaves.
fn week_one(dir: &Path, script: &'static [(usize, Key)]) -> (usize, u8) {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let mut rng = guest_rng();
    rng.attach_trace();
    keys(
        move |point| script.iter().find(|k| k.0 == point.n).map(|k| k.1),
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    (
        rng.take_trace().unwrap().len(),
        m.world.u8(Region::State, 2),
    )
}

/// [confirmed: archaeology F160 (the draws without keys), F634 §2 (speed changes no draw; view 1 changes the match)]
#[test]
fn on_the_originals_week_speed_keeps_the_draws_and_view_one_does_not() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let (draws, speed) = week_one(&dir, &[]);
    assert_eq!(draws, 176_134);
    let (faster, changed) = week_one(&dir, &[(100, Key::Left), (101, Key::Left)]);
    assert_eq!(faster, draws);
    assert_eq!(changed, speed + 2);
    let (view_one, _) = week_one(&dir, &[(100, Key::Down)]);
    assert_ne!(view_one, draws);
}
