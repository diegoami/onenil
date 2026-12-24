//! [confirmed: archaeology F673, `runs/T678/bench-r0001.json` at `4c90fade`] The substitution allowance at half time:
//! the original's 33 cases, each a set of picks on the team screen with Watch match off. The values were given to
//! archaeology before its record was read. Skipped without originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{around_team_screen, keys, At, Key};
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs, Unported};
use sha2::Digest;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The club of the shipped save's human.
const HUMAN: usize = 130;

struct Case {
    name: &'static str,
    /// The case starts from the image after this many weeks of the shipped save with Watch match off.
    week: u32,
    /// `swap` or `copy` two of the club's places, or make the player at a place `unfit`, before the week.
    edits: &'static [(&'static str, u16, u16)],
    /// A byte of the player at a place set as the screen opens.
    pokes: &'static [(u16, &'static str, u8)],
    /// The keys: `S` Space, `D` Down, `R` Return, `E` Escape.
    keys: &'static str,
    /// `DS:D6E0` of both sides and `D6DE` of both, as the screen opens.
    start: [u8; 4],
    /// The same as it returns, the number of save bytes changed and the digest of `offset,before,after;` of each;
    /// `None` where the screen cannot be left.
    end: Option<([u8; 4], usize, &'static str)>,
}

#[rustfmt::skip]
const CASES: &[Case] = &[
    Case { name: "combos.keeper-for-keeper-pitch-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SRDDDDDDDDDDDDDRER", start: [2, 2, 0, 0], end: Some(([2, 2, 1, 0], 6, "63ec2af38d613e74c30615e61e9359f75efcac12edd033a1d046f5f4795a1b66")) },
    Case { name: "combos.keeper-for-keeper-bench-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDDDDDRDRER", start: [2, 2, 0, 0], end: Some(([2, 2, 1, 0], 6, "63ec2af38d613e74c30615e61e9359f75efcac12edd033a1d046f5f4795a1b66")) },
    Case { name: "combos.outfield-for-keeper-pitch-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SRDDDDDDDDDDDRERSE", start: [2, 2, 0, 0], end: None },
    Case { name: "combos.outfield-for-keeper-bench-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDDDRDDDRERSE", start: [2, 2, 0, 0], end: None },
    Case { name: "combos.keeper-for-outfield-pitch-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDRDDDDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "combos.keeper-for-outfield-bench-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDDDDDRDDDDDDDDDDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "combos.outfield-for-outfield-pitch-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDRDDRER", start: [2, 2, 0, 0], end: Some(([1, 2, 0, 0], 7, "eb0d2eea04f32728b1d2b8d4900c4d258b411477ac3e58146e101f46b538d1e0")) },
    Case { name: "combos.outfield-for-outfield-bench-first", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDDDRDDDDDDDDDDDDRER", start: [2, 2, 0, 0], end: Some(([1, 2, 0, 0], 7, "eb0d2eea04f32728b1d2b8d4900c4d258b411477ac3e58146e101f46b538d1e0")) },
    Case { name: "combos.outfield-for-keeper-then-keeper", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SRDDDDDDDDDDDRDDDDDDDDDDRDDDDDDRER", start: [2, 2, 0, 0], end: Some(([1, 2, 1, 0], 14, "e1fd2b1abadc25ddc67f5a20116f34b2b1aee1344541f7644b91cf6a9dbb2d9f")) },
    Case { name: "combos.two-then-keeper", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDDRDDDDDDDDDDDDDRER", start: [2, 2, 0, 0], end: Some(([0, 2, 1, 0], 17, "2f84aa2ef3681c389de713c12593fdb70b2d83f22f622b35557d6ff93bf486d1")) },
    Case { name: "combos.two-then-keeper-for-outfield", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDDDDDDDDDRSER", start: [2, 2, 0, 0], end: Some(([0, 2, 0, 0], 11, "3c680ae2f6c9fc051e50eb4158a2cbafa2a78a51c4b05f38161487788ad0cb86")) },
    Case { name: "combos.keeper-then-two-then-more", week: 8, edits: &[("swap", 14, 18)], pokes: &[], keys: "SRDDDDDDDDDDDDDRDDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDDDDDDDDDRDDDDRER", start: [2, 2, 0, 0], end: Some(([0, 2, 1, 0], 17, "2f84aa2ef3681c389de713c12593fdb70b2d83f22f622b35557d6ff93bf486d1")) },
    Case { name: "spent.third-pitch-first", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDDDDDDDDDRSER", start: [2, 2, 0, 0], end: Some(([0, 2, 0, 0], 11, "3c680ae2f6c9fc051e50eb4158a2cbafa2a78a51c4b05f38161487788ad0cb86")) },
    Case { name: "spent.third-bench-first", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDRSER", start: [2, 2, 0, 0], end: Some(([0, 2, 0, 0], 11, "3c680ae2f6c9fc051e50eb4158a2cbafa2a78a51c4b05f38161487788ad0cb86")) },
    Case { name: "spent.third-for-keeper-pitch-first", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDDRDDDDDDDDDDDDDRERSE", start: [2, 2, 0, 0], end: None },
    Case { name: "spent.and-one-more", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDDRDDDDDDDDDDDDDRDDDDDDDDRDDDDRSERSE", start: [2, 2, 0, 0], end: None },
    Case { name: "spent.third-for-keeper-bench-first", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDRSER", start: [2, 2, 0, 0], end: Some(([0, 2, 0, 0], 11, "3c680ae2f6c9fc051e50eb4158a2cbafa2a78a51c4b05f38161487788ad0cb86")) },
    Case { name: "spent.after-that-again", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDDRDRSDDDDDDDDRSER", start: [2, 2, 0, 0], end: Some(([0, 2, 0, 0], 11, "3c680ae2f6c9fc051e50eb4158a2cbafa2a78a51c4b05f38161487788ad0cb86")) },
    Case { name: "spent.taken-off-again", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDRDDDRSER", start: [2, 2, 0, 0], end: Some(([1, 2, 0, 0], 7, "eb0d2eea04f32728b1d2b8d4900c4d258b411477ac3e58146e101f46b538d1e0")) },
    Case { name: "spent.swap-back", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDRDDDDDDDDDDDDRDDRSER", start: [2, 2, 0, 0], end: Some(([1, 2, 0, 0], 7, "eb0d2eea04f32728b1d2b8d4900c4d258b411477ac3e58146e101f46b538d1e0")) },
    Case { name: "spent.two-bench-players", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDDDRDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "spent.two-starters", week: 8, edits: &[], pokes: &[], keys: "SDDDDDDDDDRDDDDDDDDDDDDDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "out.bench-injured", week: 8, edits: &[], pokes: &[(12, "fit", 0)], keys: "SDDDDDDDDDRDDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 1, "ea8b8e614f6d0cd9f9a97445ea0b1edfe3062e06b3f96ffe1a0e5efdd93ca503")) },
    Case { name: "out.starter-injured", week: 8, edits: &[], pokes: &[(10, "fit", 0)], keys: "SDDDDDDDDDDRDRER", start: [2, 2, 0, 0], end: Some(([1, 2, 0, 0], 8, "438e7da2ceedc01e601c578d48dd03ed7f3249074b48c126f17626e2f61e537f")) },
    Case { name: "out.bench-sent-off", week: 8, edits: &[], pokes: &[(12, "flags", 33)], keys: "SDDDDDDDDDRDDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 1, "9902fa65686ea672dd2d8bb42d71bf67df506b1299c2fa5cd2555cc765be8ade")) },
    Case { name: "out.starter-sent-off", week: 8, edits: &[], pokes: &[(10, "flags", 32)], keys: "SDDDDDDDDDDRDRSER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 3, "b3e073708232d22eb98270765e612b9c7c49ffb3c06910a0f407738f2b06ecf3")) },
    Case { name: "kickoff-one.look", week: 8, edits: &[("unfit", 12, 0)], pokes: &[], keys: "SER", start: [1, 2, 0, 0], end: Some(([1, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "kickoff-two.look", week: 8, edits: &[("unfit", 12, 0), ("unfit", 13, 0)], pokes: &[], keys: "SER", start: [0, 2, 0, 0], end: Some(([0, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "kickoff-two.outfield", week: 8, edits: &[("unfit", 12, 0), ("unfit", 13, 0)], pokes: &[], keys: "SDDDDDDDDDRSER", start: [0, 2, 0, 0], end: Some(([0, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "kickoff-third.look", week: 8, edits: &[("unfit", 14, 0)], pokes: &[], keys: "SER", start: [2, 2, 0, 0], end: Some(([2, 2, 0, 0], 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")) },
    Case { name: "friendly.nine-then-more", week: 1, edits: &[("copy", 21, 19), ("copy", 22, 20)], pokes: &[], keys: "SDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDDDRDDDDDDDDDDDDDDDDDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDDDDDDDDDDRDDDDDDDDDDRDDRER", start: [9, 7, 0, 0], end: Some(([0, 7, 0, 0], 42, "54100ce1f1c898139b00276e9d046ef3983e00b5de72db048edfbe7e48d0b7e2")) },
    Case { name: "friendly.keeper-for-outfield", week: 1, edits: &[("copy", 21, 19), ("copy", 22, 20)], pokes: &[], keys: "SDDDDDDDDDRDDDDDDDDRSER", start: [9, 7, 0, 0], end: Some(([9, 7, 0, 0], 2, "abd096e2dd1e0a20f527617a708dfc81d6eb253140b45e0a04e712120e481eff")) },
    Case { name: "friendly.outfield-for-keeper", week: 1, edits: &[("copy", 21, 19), ("copy", 22, 20)], pokes: &[], keys: "SRDDDDDDDDDDDRERSE", start: [9, 7, 0, 0], end: None },
];

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

struct Files {
    exe: Arc<Exe>,
    dir: PathBuf,
}

impl Files {
    fn machine(&self, save: Vec<u8>) -> Machine {
        let league = League::load(self.dir.join("ENGL-95.DAT")).unwrap();
        Machine::load(self.exe.clone(), league, save).unwrap()
    }
}

/// The images after weeks 1 and 8: the original's own, by archaeology's `runs/T667/config-r0001.json`.
fn starts(files: &Files) -> HashMap<u32, Vec<u8>> {
    let mut m = files.machine(std::fs::read(files.dir.join("SAVE1.1-0")).unwrap());
    m.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    let mut out = HashMap::new();
    for week in 1..=8 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut m.world);
        if week == 1 || week == 8 {
            out.insert(week, m.world.to_save_bytes());
        }
    }
    assert!(digest(&out[&1]).starts_with("c453de8da523"));
    assert!(digest(&out[&8]).starts_with("4c7e4a874af1"));
    out
}

fn player(m: &onenil_campaign::guest::GuestWorld, place: u16) -> usize {
    usize::from(m.u16(
        Region::Clubs62,
        62 * (HUMAN - 1) + 2 * (usize::from(place) - 1),
    ))
}

#[derive(Default)]
struct Seen {
    before: Vec<u8>,
    start: [u8; 4],
    end: Option<([u8; 4], usize, String)>,
}

fn counts(ds: &[u8]) -> [u8; 4] {
    [ds[0xD6E0], ds[0xD6E1], ds[0xD6DE], ds[0xD6DF]]
}

fn run(files: &Files, start: &[u8], case: &Case) {
    let mut m = files.machine(start.to_vec());
    for &(kind, a, b) in case.edits {
        let at = |place: u16| 62 * (HUMAN - 1) + 2 * (usize::from(place) - 1);
        let (wa, wb) = (
            player(&m.world, a) as u16,
            m.world.u16(Region::Clubs62, at(b.max(1))),
        );
        match kind {
            "swap" => {
                m.world.set_u16(Region::Clubs62, at(a), wb);
                m.world.set_u16(Region::Clubs62, at(b), wa);
            }
            "copy" => m.world.set_u16(Region::Clubs62, at(b), wa),
            _ => m
                .world
                .set_u8(Region::Players15, 15 * usize::from(wa) + 8, 0),
        }
    }
    let seen = Arc::new(Mutex::new(Seen::default()));
    let told = seen.clone();
    let pokes = case.pokes;
    let left = Arc::new(Mutex::new(
        case.keys
            .chars()
            .map(|c| match c {
                'S' => Key::Space,
                'D' => Key::Down,
                'R' => Key::Return,
                _ => Key::Esc,
            })
            .collect::<VecDeque<_>>(),
    ));
    let queue = left.clone();
    let mut rng = guest_rng();
    let result = around_team_screen(
        move |returned, world, ds| {
            let mut seen = told.lock().unwrap();
            if !returned {
                seen.before = world.to_save_bytes();
                seen.start = counts(ds);
                for &(place, field, value) in pokes {
                    let at = if field == "fit" { 8 } else { 0xB };
                    let id = player(world, place);
                    world.set_u8(Region::Players15, 15 * id + at, value);
                }
            } else {
                let now = world.to_save_bytes();
                let changes: Vec<String> = (0..now.len())
                    .filter(|&i| now[i] != seen.before[i])
                    .map(|i| format!("{i},{},{};", seen.before[i], now[i]))
                    .collect();
                seen.end = Some((
                    counts(ds),
                    changes.len(),
                    digest(changes.concat().as_bytes()),
                ));
            }
        },
        || {
            keys(
                move |point| match point.poll.at {
                    At::Interval | At::Screen => queue.lock().unwrap().pop_front(),
                    _ => None,
                },
                || m.advance(&mut rng, &Inputs::default()),
            )
        },
    );
    assert_eq!(
        left.lock().unwrap().len(),
        0,
        "{}: every key asked for",
        case.name
    );
    let seen = seen.lock().unwrap();
    assert_eq!(seen.start, case.start, "{}", case.name);
    match case.end {
        Some((counts, changed, pin)) => {
            result.unwrap();
            assert_eq!(
                seen.end,
                Some((counts, changed, pin.to_string())),
                "{}",
                case.name
            );
        }
        // the screen is still asking when the keys run out
        None => assert_eq!(result.err(), Some(Unported("0AB9:D5D6")), "{}", case.name),
    }
}

#[test]
fn every_case_of_the_originals_bench() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let files = Files {
        exe: Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        dir,
    };
    let starts = starts(&files);
    assert_eq!(CASES.len(), 33);
    for case in CASES {
        run(&files, &starts[&case.week], case);
    }
}
