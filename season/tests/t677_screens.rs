//! [confirmed: archaeology F672, `runs/T677/*.json`] Stops of a watched match acted in: `R`, the injury's notice, extra
//! time's team screens and the result screen, against the images of the original's runs. Skipped without originals.
//!
//! The values of `R` were not blind (the finding's table had been seen); the others matched at the first run, after the
//! records were open.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{keys, At, Key, KeyPoint};
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use serde_json::{json, Value};
use sha2::Digest;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn key(name: &str) -> Key {
    match name {
        "Esc" => Key::Esc,
        "Return" => Key::Return,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Home" => Key::Home,
        "space" => Key::Space,
        "R" => Key::R,
        "t" => Key::T,
        other => panic!("{other}"),
    }
}

/// An F637 script as `season/examples/script.rs` drives it.
struct Script {
    left: Vec<Value>,
    goals: usize,
    last: u8,
    team: u64,
    intervals: u64,
    order: u64,
    notice: u64,
    result: u64,
}

impl Script {
    fn take(&mut self, due: impl Fn(&Value) -> bool) -> Option<Key> {
        let at = self.left.iter().position(|e| due(&e["at"]))?;
        Some(key(self.left.remove(at)["key"].as_str().unwrap()))
    }

    fn answer(&mut self, p: KeyPoint) -> Option<Key> {
        let goals = p.poll.score[0] + p.poll.score[1];
        self.goals += usize::from(goals.saturating_sub(self.last));
        self.last = goals;
        let number = |v: &Value| v.as_u64().unwrap_or(u64::MAX);
        let found = match p.poll.at {
            At::Play => {
                let (n, goals) = (p.n as u64, self.goals as u64);
                let minute = u64::from(90u16.saturating_sub(p.poll.remaining));
                self.take(|at| {
                    at.get("poll").is_some_and(|v| number(v) <= n)
                        || at.get("after_goal").is_some_and(|v| number(v) <= goals)
                        || at.get("minute").is_some_and(|v| number(v) <= minute)
                })
            }
            At::Screen | At::Interval => {
                self.intervals += u64::from(p.poll.at == At::Interval);
                self.team += 1;
                let k = self.team;
                self.take(|at| at["screen"] == "team" && number(&at["n"]) == k)
            }
            At::Order => {
                self.order += 1;
                let k = self.order;
                self.take(|at| at["screen"] == "order" && number(&at["n"]) == k)
            }
            At::Notice => {
                self.notice += 1;
                let k = self.notice;
                self.take(|at| at.get("notice").is_some_and(|v| number(v) == k))
            }
            At::Result => {
                self.result += 1;
                let k = self.result;
                self.take(|at| at.get("result").is_some_and(|v| number(v) == k))
            }
            At::PreMatch | At::Selection => None,
        };
        // an unanswered team screen is left; extra time's walk to PLAY GAME by themselves
        found.or_else(|| (p.poll.at == At::Screen && self.intervals < 2).then_some(Key::Return))
    }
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

    /// The image after `weeks` of the shipped save with Watch match off.
    fn after(&self, weeks: u32) -> Vec<u8> {
        let mut m = self.machine(std::fs::read(self.dir.join("SAVE1.1-0")).unwrap());
        m.world.set_u8(Region::State, 0xF2, 0);
        let mut rng = guest_rng();
        for _ in 0..weeks {
            m.advance(&mut rng, &Inputs::default()).unwrap();
            menu::return_to_menu(&mut m.world);
        }
        m.world.to_save_bytes()
    }

    /// The week of `start` watched with `entries`: the image it leaves.
    fn watched(&self, start: &[u8], entries: Vec<Value>) -> String {
        let mut m = self.machine(start.to_vec());
        m.world.set_u8(Region::State, 0xF2, 1);
        let mut rng = guest_rng();
        let script = Arc::new(Mutex::new(Script {
            left: entries,
            goals: 0,
            last: 0,
            team: 0,
            intervals: 0,
            order: 0,
            notice: 0,
            result: 0,
        }));
        let source = script.clone();
        keys(
            move |point| source.lock().unwrap().answer(point),
            || m.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
        menu::return_to_menu(&mut m.world);
        digest(&m.world.to_save_bytes())
    }
}

fn team(n: u64, key: &str) -> Value {
    json!({"at": {"screen": "team", "n": n}, "key": key})
}

#[test]
fn the_stops_of_a_watched_match_leave_the_originals_images() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let dir = root.join("One-Nil96");
    let files = Files {
        exe: Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        dir,
    };
    let records = Path::new(env!("CARGO_MANIFEST_DIR")).join("../records/T252");
    let script = |name: &str| -> Vec<Value> {
        serde_json::from_str(&std::fs::read_to_string(records.join(name)).unwrap()).unwrap()
    };
    let week8 = files.after(7);
    let week41 = files.after(40);
    assert!(digest(&week8).starts_with("aa118b459585"));
    assert!(digest(&week41).starts_with("31285558000d"));
    let goals = script("after-goal-sub-view-script.json");
    let cup = script("order-and-own-tactic-script.json");
    let with = |base: &[Value], extra: Vec<Value>| [base.to_vec(), extra].concat();

    // `R`, with the clock running and with it stopped
    for (poll, image) in [
        (
            20_307,
            "f89290272d4a743ca94b3f2c68018c485620b1e24339b6163f44ad0807ce2eb2",
        ),
        (
            60_783,
            "e8f56b7756428d7c845bf7d57b6c35dfbd840a5890641d03c94cf6046e41465f",
        ),
    ] {
        let r = vec![json!({"at": {"poll": poll}, "key": "R"})];
        assert_eq!(files.watched(&week8, with(&goals, r)), image, "R at {poll}");
    }
    // the result screen: no key and Space leave the week; Return opens the team screen, which re-sorts the eleven
    let left = "3ffdfd2ffb0b5273c43d82a56cd1eec4093cdb6e9861376a3d4b5d08805a3a16";
    let sorted = "e5ab9f4cbc0af6bbbaa6d518d4ce14a828f4f76d5e6fa3f38df91293211e91f2";
    let result = |n: u64, key: &str| json!({"at": {"result": n}, "key": key});
    for (extra, image) in [
        (vec![], left),
        (vec![result(1, "space"), result(2, "Esc")], left),
        (vec![result(1, "Return")], sorted),
        (vec![result(1, "Return"), team(27, "Esc")], sorted),
    ] {
        assert_eq!(
            files.watched(&week8, with(&goals, extra.clone())),
            image,
            "{extra:?}"
        );
    }
    // a tactic at either half of extra time
    for (first, image) in [
        (
            9,
            "ca44593b0c8b457a317c7875eddd0781442e7898732fbe39b92c2dea0778777a",
        ),
        (
            10,
            "a5c4b0b9b0f5bfc2023e061c026e6110dca50bd5c7fcaf96a56ff9b6f8cccbb8",
        ),
    ] {
        let extra = ["Down", "Return", "Home", "Return", "Esc"]
            .iter()
            .zip(first..)
            .map(|(key, n)| team(n, key))
            .collect();
        assert_eq!(files.watched(&week41, with(&cup, extra)), image, "{first}");
    }
    // the injury's notice: no key, Escape, and the screen left without a change are the week as it was (F656)
    let kept = "a1a849c96a88ea5ae006123da4235715c3eeff2d3d13009caf9a4623f5ca8fe1";
    let notice = |key: &str| json!({"at": {"notice": 5}, "key": key});
    for extra in [vec![], vec![notice("Esc")], vec![notice("Return")]] {
        assert_eq!(
            files.watched(&week41, with(&cup, extra.clone())),
            kept,
            "{extra:?}"
        );
    }
}
