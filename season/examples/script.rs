//! [designed: T252] A week watched with a declared key script, for comparing with the original's run of the same script.
//!
//!     script <image> <league> <script.json> [--image-out FILE]
//!
//! The script is archaeology's (F637): a JSON list of `{"at": point, "key": name}`. Points: `{"poll": n}`,
//! `{"after_goal": n}`, `{"minute": m}`, `{"screen": "team" | "order", "n": k}`, `{"notice": n}`. A key due while another
//! waits is given at the next poll; a point never reached fails the run and is named. A screen's wait with no entry is
//! answered as a week without a script answers it.
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, watch, At, Key, KeyPoint, Moment};
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use serde_json::Value;
use sha2::Digest;
use std::sync::{Arc, Mutex};

fn key(name: &str) -> Key {
    match name {
        "Esc" => Key::Esc,
        "Return" => Key::Return,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Home" => Key::Home,
        "space" => Key::Space,
        "R" => Key::R,
        "t" => Key::T,
        "F9" => Key::F9,
        "c" => Key::C,
        "f" => Key::F,
        "h" => Key::H,
        "n" => Key::N,
        "s" => Key::S,
        "u" => Key::U,
        "y" => Key::Y,
        "r" => Key::SmallR,
        "Ins" => Key::Ins,
        "p" => Key::P,
        other => panic!("unknown key {other}"),
    }
}

#[derive(Debug, Default)]
struct Run {
    /// The entries not yet given.
    left: Vec<(Value, Key)>,
    given: Vec<String>,
    goals: usize,
    last_goals: u8,
    team_waits: u64,
    /// The halves' starts asked so far: after the first, the screens are extra time's.
    intervals: u64,
    order_waits: u64,
    notices: u64,
    results: u64,
}

impl Run {
    fn take(&mut self, due: impl Fn(&Value) -> bool) -> Option<Key> {
        let at = self.left.iter().position(|(point, _)| due(point))?;
        Some(self.left.remove(at).1)
    }

    fn answer(&mut self, p: KeyPoint) -> Option<Key> {
        let goals = p.poll.score[0] + p.poll.score[1];
        if goals > self.last_goals {
            self.goals += usize::from(goals - self.last_goals);
        }
        self.last_goals = goals;
        let number = |v: &Value| v.as_u64().unwrap_or(u64::MAX);
        let key = match p.poll.at {
            At::Play => {
                let (n, goals) = (p.n as u64, self.goals as u64);
                let minute = 90u16.saturating_sub(p.poll.remaining);
                self.take(|at| {
                    at.get("poll").is_some_and(|v| number(v) <= n)
                        || at.get("after_goal").is_some_and(|v| number(v) <= goals)
                        || at
                            .get("minute")
                            .is_some_and(|v| number(v) <= u64::from(minute))
                })
            }
            At::Screen | At::Interval => {
                // the interval's opening key is its screen's first wait: count it once
                self.intervals += u64::from(p.poll.at == At::Interval);
                self.team_waits += 1;
                let k = self.team_waits;
                self.take(|at| at["screen"] == "team" && number(&at["n"]) == k)
            }
            // A script without selection inputs uses the original's default at the captain and taker prompts.
            At::PreMatch | At::Selection => None,
            At::Result => {
                self.results += 1;
                let k = self.results;
                self.take(|at| at.get("result").is_some_and(|v| number(v) == k))
            }
            At::Order => {
                self.order_waits += 1;
                let k = self.order_waits;
                self.take(|at| at["screen"] == "order" && number(&at["n"]) == k)
            }
            At::Notice => {
                self.notices += 1;
                let k = self.notices;
                self.take(|at| at.get("notice").is_some_and(|v| number(v) == k))
            }
        };
        if let Some(key) = key {
            self.given.push(format!(
                "{:?} poll {} tick {} minutes left {} at {:?}",
                key, p.n, p.poll.tick, p.poll.remaining, p.poll.at
            ));
        }
        // the team screen waits for a key: with no entry it is left as before the match; extra time's screens walk to
        // PLAY GAME by themselves
        key.or_else(|| (p.poll.at == At::Screen && self.intervals < 2).then_some(Key::Return))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let save = std::fs::read(&args[0]).expect("the week image");
    let league = League::load(&args[1]).expect("the league file");
    let script: Value =
        serde_json::from_str(&std::fs::read_to_string(&args[2]).expect("the script"))
            .expect("a JSON script");
    let entries = script
        .as_array()
        .expect("a list")
        .iter()
        .map(|e| (e["at"].clone(), key(e["key"].as_str().expect("a key"))))
        .collect();
    let exe = onenil_campaign::exe::Exe::find_beside(&args[0]).expect("1-0.EXE beside the image");
    let exe = onenil_campaign::exe::Exe::load(exe).expect("an unpacked 1-0.EXE");
    let mut m = Machine::load(Arc::new(exe), league, save).expect("a machine");
    m.world.set_u8(Region::State, 0xF2, 1); // Watch match on
    let run = Arc::new(Mutex::new(Run {
        left: entries,
        ..Run::default()
    }));
    let source = run.clone();
    let end = Arc::new(Mutex::new(None));
    let told = end.clone();
    let sides = Arc::new(Mutex::new(None));
    let started = sides.clone();
    let mut rng = guest_rng();
    rng.attach_trace();
    let result = watch(
        move |moment| match moment {
            Moment::Start(s) => {
                *started.lock().unwrap() = Some([0, 1].map(|k| (s.sides[k].club, s.sides[k].human)))
            }
            Moment::End(e) => *told.lock().unwrap() = Some(e),
            _ => {}
        },
        || {
            keys(
                move |point| source.lock().unwrap().answer(point),
                || m.advance(&mut rng, &Inputs::default()),
            )
        },
    );
    let draws = rng.take_trace().map_or(0, |t| t.len());
    menu::return_to_menu(&mut m.world);
    let image = m.world.to_save_bytes();
    let digest = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
    println!(
        "start image sha256 {}",
        digest(&std::fs::read(&args[0]).expect("the image"))
    );
    println!("image sha256 {}", digest(&image));
    if let Some(i) = args.iter().position(|a| a == "--image-out") {
        std::fs::write(&args[i + 1], &image).expect("the image written");
    }
    for slot in 0..2 {
        let club = m.world.u8(Region::HumanClubs, slot);
        if (1..=176).contains(&club) {
            let at = 62 * (usize::from(club) - 1);
            let squad: Vec<u16> = (0..20)
                .map(|k| m.world.u16(Region::Clubs62, at + 2 * k))
                .collect();
            let own: Vec<u8> = squad[..11]
                .iter()
                .map(|&id| m.world.u8(Region::Players15, 15 * usize::from(id) + 0xA))
                .collect();
            println!(
                "club {club} +39h {} squad {squad:?} own tactics of the eleven {own:?}",
                m.world.u8(Region::Clubs62, at + 0x39)
            );
        }
    }
    let run = run.lock().unwrap();
    for line in &run.given {
        println!("given {line}");
    }
    println!("result {:?}", result.map(|_| ()));
    println!("draws {draws}");
    println!("sides (club, human) {:?}", sides.lock().unwrap());
    if let Some(end) = end.lock().unwrap().as_ref() {
        println!(
            "score {:?} match score {:?} goals {:?}",
            end.score,
            end.match_score,
            end.goals
                .iter()
                .map(|g| (g.side, g.player, g.minute, g.flagged))
                .collect::<Vec<_>>()
        );
    }
    if !run.left.is_empty() {
        println!("FAILED, points never reached: {:?}", run.left);
        std::process::exit(1);
    }
}
