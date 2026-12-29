//! [designed: T252] The human's keys during a shown match, on a synthetic half without originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_engine::rng::DrawRecord;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, watch, At, Key, KeyPoint, Moment, Seen};
use onenil_season::week::blank_world;
use onenil_season::week::generated::{self, Entry};
use onenil_season::{guest_rng, Inputs, Unported};
use std::collections::VecDeque;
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
    let run = half(&[(1, Key::F10)]);
    assert_eq!(run.result, Err(Unported("0AB9:7C3F")));
    assert_eq!(run.points.len(), 1);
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

/// What week 1 leaves when the team screen is opened at poll 100 and fed `screen`'s keys.
struct Screened {
    draws: usize,
    image: Vec<u8>,
    /// The human club's tactics byte `+0x39` and its first eleven's own bytes `+0x0A`.
    club: u8,
    own: Vec<u8>,
    unused: usize,
}

fn screened(dir: &Path, open: usize, screen: &[Key]) -> Screened {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let mut rng = guest_rng();
    rng.attach_trace();
    let left = Arc::new(Mutex::new(screen.iter().copied().collect::<VecDeque<_>>()));
    let queue = left.clone();
    keys(
        move |point| {
            if point.poll.at == At::Screen {
                queue.lock().unwrap().pop_front()
            } else {
                (point.poll.at == At::Play && point.n == open).then_some(Key::Esc)
            }
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let own = (0..11)
        .map(|k| {
            let id = usize::from(m.world.u16(Region::Clubs62, at + 2 * k));
            m.world.u8(Region::Players15, 15 * id + 0xA)
        })
        .collect();
    let unused = left.lock().unwrap().len();
    Screened {
        draws: rng.take_trace().unwrap().len(),
        image: m.world.to_save_bytes(),
        club: m.world.u8(Region::Clubs62, at + 0x39),
        own,
        unused,
    }
}

/// [confirmed: archaeology F634 §3 (leaving is neutral; a flip writes one bit of `+0x39`; a player's `T` writes his
/// `+0x0A`), F639]
#[test]
fn the_team_screen_in_play_leaves_the_match_alone_unless_a_tactic_changes() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    use Key::{Down, Esc, Home, Return, Space, Up, T};
    let none = screened(&dir, 0, &[]);
    assert_eq!(none.draws, 176_134);
    let left = screened(&dir, 100, &[Return]);
    assert_eq!((left.draws, left.unused), (none.draws, 0));
    assert_eq!(left.image, none.image);
    // the screen's own match statistics (`045C`): it waits for a key and changes nothing
    let stats = screened(&dir, 100, &[Up, Return, Esc, Down, Return]);
    assert_eq!((stats.draws, stats.unused), (none.draws, 0));
    // row 1 of the club's tactics
    let row = screened(&dir, 100, &[Down, Return, Return, Esc, Up, Return]);
    assert_eq!((row.club, row.unused), (none.club ^ 1, 0));
    assert_ne!(row.draws, none.draws);
    // row 8, marking: flipped once it changes the match, twice it is as it was
    let mark = [Down, Return, Down, Down, Down, Down, Down, Down, Down];
    let once = screened(&dir, 100, &[&mark[..], &[Return, Esc, Up, Return]].concat());
    assert_eq!(once.club, none.club ^ 0x80);
    assert_ne!(once.draws, none.draws);
    let twice = screened(
        &dir,
        100,
        &[&mark[..], &[Return, Return, Esc, Up, Return]].concat(),
    );
    assert_eq!((twice.draws, twice.club), (none.draws, none.club));
    assert_eq!(twice.image, none.image);
    // a player's own tactics: the second of the eleven, row 1
    let own = screened(&dir, 100, &[Space, Down, T, Home, Return, Esc, Esc, Return]);
    assert_eq!(own.unused, 0);
    assert_eq!(own.club, none.club);
    let changed: Vec<usize> = (0..11).filter(|&k| own.own[k] != none.own[k]).collect();
    assert_eq!(changed, [1]);
    assert_ne!(own.draws, none.draws);
}

/// Week 1 with a substitution asked for on the squad screen at poll 100, `answer` at the first notice and then `swap`'s
/// keys: the draws, the club's twenty squad words and the notices offered.
fn substitution(
    dir: &Path,
    answer: Option<Key>,
    swap: &[Key],
    half_time: Option<Key>,
) -> (
    Vec<onenil_engine::rng::DrawRecord>,
    Vec<u16>,
    usize,
    Vec<u8>,
) {
    use Key::{Esc, Return, Space};
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let mut rng = guest_rng();
    rng.attach_trace();
    let mut screen: VecDeque<Key> = [&[Space, Return, Esc, Return][..], swap]
        .concat()
        .into_iter()
        .collect();
    let notices = Arc::new(Mutex::new(0));
    let count = notices.clone();
    keys(
        move |point| match point.poll.at {
            At::Play => (point.n == 100).then_some(Esc),
            At::Screen => screen.pop_front(),
            At::Notice => {
                assert_eq!(point.poll.notice_seconds, Some(4));
                let page = onenil_season::watch::screen().unwrap();
                assert_eq!(page_digest(&page[160 * 24..]), "84f7b390c8e5c242");
                let mut n = count.lock().unwrap();
                *n += 1;
                answer.filter(|_| *n == 1)
            }
            At::Interval => half_time,
            At::Selection | At::Order | At::PreMatch | At::Result => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let squad = (0..20)
        .map(|k| m.world.u16(Region::Clubs62, at + 2 * k))
        .collect();
    let offered = *notices.lock().unwrap();
    (
        rng.take_trace().unwrap(),
        squad,
        offered,
        m.world.to_save_bytes(),
    )
}

/// [confirmed: archaeology F634 §3, F636 §1 (a request draws nothing; with no key or Escape at the notice no screen
/// opens and it is offered again; a swap exchanges the two places and the match goes another way)]
#[test]
fn a_substitution_is_asked_for_offered_at_a_stoppage_and_made() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    use Key::{Down, Esc, Return, Space};
    let (draws, squad, offered, save) = substitution(&dir, None, &[], None);
    assert_eq!(draws.len(), 176_134);
    assert!(offered > 1, "offered again at each stoppage");
    let (same, unchanged, _, same_save) = substitution(&dir, Some(Esc), &[], None);
    assert!(
        same == draws,
        "the same draws in order with Escape or without a key"
    );
    assert_eq!(unchanged, squad);
    assert!(
        same_save == save,
        "the same saved game with Escape or without a key"
    );
    // Space, ten Downs, Return, Down, Return: places 11 and 12
    let mut swap = vec![Space];
    swap.extend([Down; 10]);
    swap.extend([Return, Down, Return, Esc, Return]);
    let (other, after, offered, _) = substitution(&dir, Some(Return), &swap, None);
    assert_eq!(offered, 1, "made, so not offered again");
    assert_ne!(other.len(), draws.len());
    assert_ne!(after[..11], squad[..11]);
    assert!(
        after[..11].contains(&squad[11]),
        "the first substitute came on"
    );
    // [confirmed: the listing `7E12`-`7E21`, `D8DD`-`D8F3`; archaeology `runs/T661` (the original opens the screen at
    // half time)] after the substitution, the half-time screen opened and left changes nothing
    for open in [Return, Key::F9] {
        let swap_and_open = match open {
            Return => swap.clone(),
            _ => [swap.clone(), vec![Return]].concat(),
        };
        let (opened, side, _, _) = substitution(&dir, Some(Return), &swap_and_open, Some(open));
        assert_eq!(
            (opened.len(), side),
            (other.len(), after.clone()),
            "{open:?}"
        );
    }
}

/// [confirmed: archaeology F636 §3] Half time: left alone the week is unchanged; opened and left too; a tactic changed
/// there changes the match.
#[test]
fn half_time_opens_the_team_screen_only_at_the_humans_key() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let at_half_time = |open: Option<Key>, screen: &[Key]| {
        let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
        let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
        let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
        let mut m = Machine::load(exe, league, save).unwrap();
        m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
        let mut rng = guest_rng();
        rng.attach_trace();
        let mut screen: VecDeque<Key> = screen.iter().copied().collect();
        keys(
            move |point| match point.poll.at {
                At::Interval => open,
                At::Screen => screen.pop_front(),
                _ => None,
            },
            || m.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        (rng.take_trace().unwrap().len(), m.world.to_save_bytes())
    };
    use Key::{Down, Esc, Return, Up};
    let none = at_half_time(None, &[]);
    assert_eq!(none.0, 176_134);
    assert!(at_half_time(Some(Return), &[]) == none, "opened and left");
    let tactic = at_half_time(Some(Down), &[Return, Return, Esc, Up, Return]);
    assert_ne!(tactic.0, none.0);
}

/// Week 1 with Watch match off, the team screen opened at half time with `screen`'s keys: the draws and the club's
/// first eleven and bench places.
fn watch_off_half_time(dir: &Path, screen: &[Key]) -> (usize, Vec<u16>) {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    rng.attach_trace();
    let left = Arc::new(Mutex::new(screen.iter().copied().collect::<VecDeque<_>>()));
    let queue = left.clone();
    keys(
        move |point| match point.poll.at {
            At::Interval | At::Screen => queue.lock().unwrap().pop_front(),
            _ => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let squad = (0..20)
        .map(|k| m.world.u16(Region::Clubs62, at + 2 * k))
        .collect();
    assert_eq!(left.lock().unwrap().len(), 0, "every key was asked for");
    (rng.take_trace().unwrap().len(), squad)
}

/// [derived: the interval's call of `D5D6(0)` at `0AB9:7E4C` is under `DS:D1CB`, whatever Watch match says] With Watch
/// match off the human still opens the team screen at half time and changes the side.
#[test]
fn with_watch_off_half_time_still_takes_the_humans_picks() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    use Key::{Down, Esc, Return, Space};
    let (draws, squad) = watch_off_half_time(&dir, &[]);
    assert_eq!(draws, 23_006);
    // Space, nine Downs to place 10, Return, two to place 12, Return, out and play
    let mut swap = vec![Space];
    swap.extend([Down; 9]);
    swap.extend([Return, Down, Down, Return, Esc, Return]);
    let (other, after) = watch_off_half_time(&dir, &swap);
    assert_ne!(after, squad);
    assert!(after[..11].contains(&squad[11]), "the substitute came on");
    assert_ne!(other, draws);
}

/// [designed: T252] A screen waits for the human as long as they like: the run's step limit starts again at each key.
#[test]
fn the_team_screen_waits_through_any_number_of_keys() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    use Key::{Down, Esc, Return, Space};
    // the squad opened, two thousand moves of the cursor, then out and play
    let mut browse = vec![Space];
    browse.extend([Down; 2_000]);
    browse.extend([Esc, Return]);
    let (draws, _) = watch_off_half_time(&dir, &browse);
    assert_eq!(draws, 23_006);
}

/// [confirmed: archaeology F636 §5, `runs/T638/run-A-r0001.json`] The kick order: with no key the next of the list
/// (the original's 250,273 draws); `Down, Return, Up, Return` takes the second, then the first.
#[test]
fn the_shoot_outs_kickers_follow_the_chosen_order() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe.clone(), league.clone(), save).unwrap();
    let mut rng = guest_rng();
    m.world.set_u8(Region::State, 0xF2, 0); // Watch match off
    for _ in 1..=40 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        onenil_season::week::menu::return_to_menu(&mut m.world);
    }
    let week_40 = m.world.to_save_bytes();
    let shoot_out = |order: &[Key]| {
        let mut m = Machine::load(exe.clone(), league.clone(), week_40.clone()).unwrap();
        m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
        let mut rng = guest_rng();
        rng.attach_trace();
        let mut order: VecDeque<Key> = order.iter().copied().collect();
        let kickers = Arc::new(Mutex::new((false, Vec::new())));
        let log = kickers.clone();
        watch(
            move |moment| {
                let mut k = log.lock().unwrap();
                match moment {
                    Moment::Part(part) => k.0 = part == Entry::ShootOut,
                    // event 60 is the kick's: side 0 is the human's here
                    Moment::Seen(Seen::Event {
                        code: 60,
                        side: 0,
                        player,
                        ..
                    }) if k.0 => k.1.push(player),
                    _ => {}
                }
            },
            || {
                keys(
                    move |point| match point.poll.at {
                        At::Order => order.pop_front(),
                        _ => None,
                    },
                    || m.advance(&mut rng, &Inputs::default()),
                )
            },
        )
        .unwrap();
        let kickers = kickers.lock().unwrap().1.clone();
        (rng.take_trace().unwrap().len(), kickers)
    };
    use Key::{Down, Return, Up};
    let (draws, listed) = shoot_out(&[]);
    assert_eq!(draws, 250_273);
    let (other, chosen) = shoot_out(&[Down, Return, Up, Return]);
    assert_eq!(chosen[..3], [listed[1], listed[0], listed[2]]);
    assert_ne!(other, draws);
}

/// [confirmed: archaeology F670 (the view is saved); `0AB9:78B7` `7979`-`799B`] The markers' view is the save's byte
/// `[DS:DCC0] + 0x17`: Down writes it, and a match that starts with it set plays as one where it was pressed early.
#[test]
fn the_view_is_saved_and_the_next_match_starts_in_it() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let week = |view: u8, press: Option<usize>| {
        let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
        let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
        let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
        let mut m = Machine::load(exe, league, save).unwrap();
        m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
        m.world.set_u8(Region::Clubs46, 0x17, view);
        let mut rng = guest_rng();
        rng.attach_trace();
        keys(
            move |point| (Some(point.n) == press).then_some(Key::Down),
            || m.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        (
            rng.take_trace().unwrap().len(),
            m.world.u8(Region::Clubs46, 0x17),
            m.world.to_save_bytes(),
        )
    };
    let pressed = week(0, Some(100));
    let saved = week(1, None);
    assert_eq!((pressed.1, saved.1), (1, 1));
    assert_eq!(saved.0, pressed.0);
    assert!(saved.2 == pressed.2, "the same image either way");
    assert_ne!(saved.0, 176_134);
}

/// A page's or a row's digest: the screens' texts are the original's and are not written here.
fn page_digest(cells: &[u8]) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(cells))[..16].to_string()
}

/// [confirmed: archaeology F225, F229 (the team box's headers and its six rows); the listing `1B55:1FF1`, `0EE3`,
/// `10AF`] A screen's wait hands over the page the original's text routines wrote. [derived] The first digest changed when
/// `1B55:142B` was ported: only row 3's fixture title differs, which the page showed as old stack bytes before.
#[test]
fn a_screen_wait_hands_over_the_page_the_player_sees() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    rng.attach_trace();
    let pages = Arc::new(Mutex::new(Vec::new()));
    let seen = pages.clone();
    // the menu opened with a key it ignores, the squad, back, play
    let mut script: VecDeque<Key> = [Key::F9, Key::Space, Key::Esc, Key::Return].into();
    keys(
        move |point| match point.poll.at {
            At::Interval => script.pop_front(),
            At::Screen => {
                seen.lock()
                    .unwrap()
                    .push(onenil_season::watch::screen().unwrap());

                script.pop_front()
            }
            _ => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    assert_eq!(rng.take_trace().unwrap().len(), 23_006);
    assert_eq!(onenil_season::watch::screen(), None);
    let pages = pages.lock().unwrap();
    assert_eq!(pages.len(), 3);
    let [menu, squad, back] = [&pages[0], &pages[1], &pages[2]];
    assert_eq!(menu, back);
    assert_eq!(
        (page_digest(menu), page_digest(squad)),
        ("0c352266b60c3e34".into(), "7807b1cd579f9aea".into())
    );
}

/// Week 1 with `before` asked before kick-off and `screen`'s keys at its waits: the result, the draws, the image and the
/// club's squad words. `unfit` declares the player at that place injured before the week.
fn before_the_match(
    dir: &Path,
    watched: u8,
    unfit: Option<usize>,
    before: Option<Key>,
    screen: &[Key],
    rows: &Arc<Mutex<Vec<Vec<u8>>>>,
) -> (Vec<DrawRecord>, Vec<u8>, Vec<u16>, usize) {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, watched);
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    if let Some(place) = unfit {
        let id = usize::from(m.world.u16(Region::Clubs62, at + 2 * (place - 1)));
        m.world.set_u8(Region::Players15, 15 * id + 8, 0);
    }
    let mut rng = guest_rng();
    rng.attach_trace();
    let left = Arc::new(Mutex::new(screen.iter().copied().collect::<VecDeque<_>>()));
    let queue = left.clone();
    let bottom = rows.clone();
    keys(
        move |point| match point.poll.at {
            At::PreMatch => before,
            At::Screen => {
                let page = onenil_season::watch::screen().unwrap();
                bottom.lock().unwrap().push(page[160 * 24..].to_vec());
                queue.lock().unwrap().pop_front()
            }
            _ => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    let squad = (0..20)
        .map(|k| m.world.u16(Region::Clubs62, at + 2 * k))
        .collect();
    let unused = left.lock().unwrap().len();
    (
        rng.take_trace().unwrap(),
        m.world.to_save_bytes(),
        squad,
        unused,
    )
}

/// [confirmed: the listing `E2FE`-`E300` (`D5D6(1)` before kick-off), `D29E`] Opened and left by `PLAY GAME`, the week is
/// the week without it, watched or not.
#[test]
fn the_team_screen_before_kick_off_left_alone_changes_nothing() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    for (watched, draws) in [(0, 23_006), (1, 176_134)] {
        let rows = Arc::default();
        let none = before_the_match(&dir, watched, None, None, &[], &rows);
        assert_eq!(none.0.len(), draws);
        let opened = before_the_match(&dir, watched, None, Some(Key::F9), &[Key::Return], &rows);
        let differ: Vec<usize> = (0..none.1.len())
            .filter(|&i| none.1[i] != opened.1[i])
            .collect();
        eprintln!(
            "watched {watched}: draws {} {}, {} bytes differ {:?}",
            none.0.len(),
            opened.0.len(),
            differ.len(),
            &differ[..differ.len().min(40)]
        );
        assert_eq!(opened.3, 0, "the screen was asked");
        assert!(
            opened.0.len() == none.0.len() && opened.1 == none.1,
            "watched {watched}"
        );

        // [confirmed: F546 and the original's `D817`] Visit both ends and return to PLAY GAME on row 3.
        let moved = before_the_match(
            &dir,
            watched,
            None,
            Some(Key::F9),
            &[Key::End, Key::PageUp, Key::PageDown, Key::Up, Key::Return],
            &rows,
        );
        assert_eq!(moved.3, 0, "the menu read all the navigation keys");
        assert!(
            moved.0 == opened.0 && moved.1 == opened.1,
            "navigation changed the draw stream or saved game with Watch match {watched}"
        );
    }
}

/// [confirmed: the listing `D29E`: an ineligible player in the eleven is refused] A human who opens the screen is not
/// repaired for: `PLAY GAME` is refused until they take the injured player out.
#[test]
fn a_refused_line_up_waits_for_the_human_before_kick_off() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    use Key::{Down, Esc, Return, Space, F9};
    // the screen sorts the eleven, so the injured man of place 10 stands in place 11. PLAY GAME is refused: the reason
    // is on the bottom row and takes a key, the screen stands; then Space, ten Downs to place 11, Return, five to place 16, Return, out and PLAY GAME
    let mut screen = vec![Return, Space, Space];
    screen.extend([Down; 10]);
    screen.extend([Return]);
    screen.extend([Down; 5]);
    screen.extend([Return, Esc, Return]);
    let rows = Arc::default();
    let picked = before_the_match(&dir, 0, Some(10), Some(F9), &screen, &rows);
    // [confirmed: the listing `D258`, `06F2`, `06F6`] the message's row, then the menu's own again
    let rows = rows.lock().unwrap();
    let text = |row: &[u8]| (0..80).map(|k| char::from(row[2 * k])).collect::<String>();
    assert_ne!(rows[1], rows[0]);
    assert!(
        text(&rows[1]).contains(" : hit any key"),
        "{}",
        text(&rows[1])
    );
    // [confirmed: archaeology F696, `runs/T715/row-r0001.json` (11b341ba), a run of the original: the row's sha256
    // 6428c365eb2659b6..., `DS:E0DE` 0, so centred (`24BC:05E8`) with 6 blanks on each side; the same text so placed in
    // `runs/T106/session-r0002/step-0014` and `0016`, `r0003` and `r0004/step-0013`, `r0013/step-0043`,
    // `runs/T56/session-r0001/step-0093` and `runs/T61/session-r0001/step-0011`]
    assert_eq!(page_digest(&rows[1]), "6428c365eb2659b6");
    assert_eq!(rows[2], rows[0], "the row is put back");
    assert_eq!(picked.3, 0, "every key asked for");
    let shipped = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let m = Machine::load(exe, league, shipped).unwrap();
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let place = |p: usize| m.world.u16(Region::Clubs62, at + 2 * (p - 1));
    assert!(!picked.2[..11].contains(&place(10)), "{:?}", picked.2);
    assert!(picked.2[..11].contains(&place(16)), "{:?}", picked.2);
}

/// Week 1 watched with `script`'s keys, then the week after: each week's draws, `D074` and `D075` not being saved.
fn two_weeks(dir: &Path, script: &'static [(usize, Key)]) -> (usize, usize) {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1);
    let mut rng = guest_rng();
    rng.attach_trace();
    let mut week = |keys_of_it: &'static [(usize, Key)]| {
        let before = rng.draw_count();
        keys(
            move |point| {
                keys_of_it
                    .iter()
                    .find(|k| point.poll.at == At::Play && k.0 == point.n)
                    .map(|k| k.1)
            },
            || m.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        (rng.draw_count() - before) as usize
    };
    (week(script), week(&[]))
}

/// [confirmed: the listing `0AB9:DB68`; archaeology F672 §1 (the rest of the match is unwatched and draws far less;
/// the next week is watched as before)] `R` stops watching; a second `R` changes nothing.
#[test]
fn r_leaves_the_watched_match_and_the_next_week_is_watched() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let none = two_weeks(&dir, &[]);
    let left = two_weeks(&dir, &[(2_000, Key::R)]);
    assert_eq!(none.0, 176_134);
    assert!(left.0 < 100_000, "{left:?}");
    assert!(left.1 > 150_000, "watched again: {left:?}");
    assert_eq!(two_weeks(&dir, &[(2_000, Key::R), (2_010, Key::R)]), left);
}

/// Week 1 watched, the team screen opened at `open` (before kick-off or at half time) with `screen`'s keys: the draws,
/// the image, the first squad player's listing byte `+0xD`, the squad's first word and the bottom row of every wait.
fn asked_in_the_team_screen(
    dir: &Path,
    open: At,
    screen: &[Key],
) -> (usize, Vec<u8>, u8, usize, Vec<Vec<u8>>) {
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1);
    let at = 62 * (usize::from(m.world.u8(Region::HumanClubs, 0)) - 1);
    let first = usize::from(m.world.u16(Region::Clubs62, at));
    let mut rng = guest_rng();
    rng.attach_trace();
    let left = Arc::new(Mutex::new(screen.iter().copied().collect::<VecDeque<_>>()));
    let queue = left.clone();
    let rows = Arc::new(Mutex::new(Vec::new()));
    let bottom = rows.clone();
    keys(
        move |point| {
            if point.poll.at == At::Screen {
                let page = onenil_season::watch::screen().unwrap();
                bottom.lock().unwrap().push(page[160 * 24..].to_vec());
                queue.lock().unwrap().pop_front()
            } else {
                (point.poll.at == open).then_some(Key::F9)
            }
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap_or_else(|e| {
        for row in rows.lock().unwrap().iter() {
            eprintln!(
                "row |{}|",
                (0..80)
                    .map(|k| match row[2 * k] {
                        c @ 32..=126 => c as char,
                        _ => '#',
                    })
                    .collect::<String>()
            );
        }
        panic!("{open:?} {screen:?} {e:?}")
    });
    assert_eq!(left.lock().unwrap().len(), 0, "every key asked for");
    let rows = rows.lock().unwrap().clone();
    (
        rng.take_trace().unwrap().len(),
        m.world.to_save_bytes(),
        m.world.u8(Region::Players15, 15 * first + 0xD),
        // the players the squad's twenty words name
        (0..20)
            .filter(|&k| m.world.u16(Region::Clubs62, at + 2 * k) != 0)
            .count(),
        rows,
    )
}

/// [confirmed: the listing `232A:06E5`-`076A` (the question on the pitch page's bottom row, `Y` or not), `D070` (`S`),
/// `D02B` (`F`, ignored while `DS:0D18`)] `S` asks before it lists a player: `N` changes nothing and leaves the match as
/// it was, `Y` marks him. `F` releases before kick-off and does nothing in the match.
#[test]
fn a_sale_and_a_release_are_asked_and_answered_in_the_team_screen() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    use Key::{Esc, Return, Space, F, N, S, Y};
    for open in [At::PreMatch, At::Interval] {
        let left = asked_in_the_team_screen(&dir, open, &[Space, Esc, Return]);
        let no = asked_in_the_team_screen(&dir, open, &[Space, S, N, Esc, Return]);
        // the wait after `S` shows the question, the next one the screen's own row again
        assert_ne!(no.4[2], no.4[1], "{open:?}");
        assert_eq!(no.4[3], no.4[1], "{open:?}");
        assert_eq!((no.0, no.2), (left.0, left.2), "{open:?}");
        assert!(no.1 == left.1, "{open:?}: a sale declined changes nothing");
        let yes = asked_in_the_team_screen(&dir, open, &[Space, S, Y, Space, Esc, Return]);
        assert_eq!((left.2 == 2, yes.2), (false, 2), "{open:?}");
    }
    // a substitute's release before kick-off takes him out of the squad's words
    let left = asked_in_the_team_screen(&dir, At::PreMatch, &[Space, Esc, Return]);
    let mut release = vec![Space];
    release.extend([Key::Down; 13]);
    release.extend([F, Y, Y, Esc, Return]);
    let yes = asked_in_the_team_screen(&dir, At::PreMatch, &release);
    assert_eq!(yes.3 + 1, left.3, "released");
    // at half time `F` is ignored
    let left = asked_in_the_team_screen(&dir, At::Interval, &[Space, Esc, Return]);
    let ignored = asked_in_the_team_screen(&dir, At::Interval, &[Space, F, Esc, Return]);
    assert!(ignored.0 == left.0 && ignored.1 == left.1);
}

/// [confirmed: the listing `1B55:142B`, `0AB9:D75D`] The team screen's third row carries the fixture's title, written
/// from the player's own executable. Left unwritten it showed ten cells of the stack's old bytes. The row is pinned by
/// digest (rule 14).
#[test]
fn the_team_screen_names_the_fixture() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let save = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let league = League::load(dir.join("ENGL-95.DAT")).unwrap();
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let mut m = Machine::load(exe, league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 1);
    let mut rng = guest_rng();
    let row = Arc::new(Mutex::new(Vec::new()));
    let seen = row.clone();
    keys(
        move |point| match point.poll.at {
            At::Interval => Some(Key::F9),
            At::Screen => {
                let mut row = seen.lock().unwrap();
                if row.is_empty() {
                    let page = onenil_season::watch::screen().unwrap();
                    row.extend((0..40).map(|k| page[320 + 2 * k]));
                }
                Some(Key::Return)
            }
            _ => None,
        },
        || m.advance(&mut rng, &Inputs::default()),
    )
    .unwrap();
    let row = row.lock().unwrap().clone();
    assert!(row.iter().all(|&b| b != 0), "{row:02X?}");
    assert_eq!(
        format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&row)),
        "12bc8ea902cc72eac7f8dfecd0e811407b49cc88e9462a0d6eff55aa1dc4f631"
    );
}
