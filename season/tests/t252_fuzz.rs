//! [designed: T252] Random keys at every wait of watched weeks: a player's keys must never stop the game. A few seeded
//! games here; `ONENIL_FUZZ=<games>` plays that many from each start. Skipped without originals.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, At, Key, KeyPoint};
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The team screen's waits after which a game gives up: a screen the original never lets go (F673) ends the week so.
const WAITS: u32 = 400;

/// Xorshift: the games are the seeds'.
struct Rand(u64);
impl Rand {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn pick(&mut self, keys: &[Key]) -> Key {
        keys[self.below(keys.len() as u64) as usize]
    }
}

/// Every key but `F10`, which ends the program; moving and choosing are the most of them.
const SCREEN: &[Key] = &[
    Key::Return,
    Key::Return,
    Key::Return,
    Key::Return,
    Key::Return,
    Key::Return,
    Key::Down,
    Key::Down,
    Key::Down,
    Key::Down,
    Key::Up,
    Key::Up,
    Key::Esc,
    Key::Esc,
    Key::Space,
    Key::Left,
    Key::Right,
    Key::Home,
    Key::F9,
    Key::T,
    Key::S,
    Key::F,
    Key::Y,
    Key::Y,
    Key::N,
    Key::H,
    Key::C,
    Key::U,
    Key::R,
    Key::SmallR,
    Key::Ins,
    Key::P,
];

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

fn answer(rand: &mut Rand, waits: &mut u32, point: KeyPoint) -> Option<Key> {
    match point.poll.at {
        At::Play => (rand.below(700) == 0).then(|| match rand.below(40) {
            0 => Key::R,
            1..=12 => {
                let key = rand.pick(SCREEN);
                if key == Key::R || key == Key::SmallR {
                    Key::Esc
                } else {
                    key
                }
            }
            _ => Key::Esc,
        }),
        At::PreMatch | At::Interval => (rand.below(3) != 0).then_some(Key::F9),
        At::Notice => (rand.below(2) == 0).then_some(Key::Return),
        At::Result => (rand.below(3) != 0).then(|| rand.pick(&[Key::Space, Key::Return, Key::P])),
        At::Order => Some(rand.pick(SCREEN)),
        At::Selection => None,
        At::Screen => {
            *waits += 1;
            (*waits <= WAITS).then(|| rand.pick(SCREEN))
        }
    }
}

#[test]
fn no_players_keys_stop_a_watched_week() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let games: u64 = std::env::var("ONENIL_FUZZ")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(6);
    let exe = Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap());
    let league = || League::load(dir.join("ENGL-95.DAT")).unwrap();
    // the shipped save's week 1 and, played on with Watch match off, weeks 8 (a league match) and 41 (a cup tie)
    let shipped = std::fs::read(dir.join("SAVE1.1-0")).unwrap();
    let mut starts = vec![(1, shipped.clone())];
    let mut m = Machine::load(exe.clone(), league(), shipped).unwrap();
    m.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for week in 2..=41 {
        m.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut m.world);
        if week == 8 || week == 41 {
            starts.push((week, m.world.to_save_bytes()));
        }
    }
    let mut stopped = Vec::new();
    for (week, start) in &starts {
        for seed in 0..games {
            let mut m = Machine::load(exe.clone(), league(), start.clone()).unwrap();
            m.world.set_u8(Region::State, 0xF2, 1);
            let state = Arc::new(Mutex::new((
                Rand(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (*week as u64) | 1),
                0u32,
            )));
            let source = state.clone();
            let mut rng = guest_rng();
            let result = keys(
                move |point| {
                    let (rand, waits) = &mut *source.lock().unwrap();
                    answer(rand, waits, point)
                },
                || m.advance(&mut rng, &Inputs::default()),
            );
            let waits = state.lock().unwrap().1;
            if let Err(e) = result {
                if waits <= WAITS {
                    stopped.push(format!(
                        "week {week} seed {seed}: {e:?} after {waits} waits"
                    ));
                }
            }
        }
    }
    assert!(stopped.is_empty(), "{stopped:#?}");
}
