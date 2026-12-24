//! [designed: T704] Plays a script of a season's actions (archaeology's `runs/T704/script.json`) through the window's
//! controller, from the shipped save with Watch match off, and prints each week's image digest.
//!
//!     cargo run --release --example t704_player -- <originals dir> <script.json> [weeks]
//!
//! The window records no draw counts; `T704_OUT=<dir>` keeps the game before and after each action and after each week.
use onenil_campaign::guest::Region;
use onenil_desktop::application::Application;
use onenil_desktop::controller::{Key, Screen};
use onenil_season::ask::Question;
use onenil_season::week::{eligibility, team_repair};
use serde_json::Value;
use sha2::Digest;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn key(name: &str) -> Key {
    match name {
        "Return" => Key::Enter,
        "space" => Key::Space,
        "Escape" => Key::Escape,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Home" => Key::Home,
        "End" => Key::End,
        "Insert" => Key::Insert,
        c if c.len() == 1 => Key::Char(c.chars().next().unwrap()),
        other => panic!("unknown key {other}"),
    }
}

struct Player {
    app: Application,
}

impl Player {
    fn pump(&mut self) {
        for _ in 0..3 {
            self.app.update();
            self.app.controller.tick();
        }
    }

    fn press(&mut self, k: Key) {
        self.app.key(k);
        self.pump();
    }

    fn image(&self) -> String {
        hex(self
            .app
            .controller
            .editor
            .campaign
            .world()
            .expect("a loaded game")
            .save_bytes())
    }

    /// Keys at the main menu, then Escape until it stands.
    fn main_action(&mut self, row: Option<u64>, keys: &[Key]) {
        if let Some(row) = row {
            self.app.controller.menu = row as usize - 2;
        }
        let before = self.image();
        for &k in keys {
            self.press(k);
        }
        let left = self.app.controller.screen;
        for _ in 0..6 {
            if self.app.controller.screen == Screen::Main {
                break;
            }
            self.press(Key::Escape);
        }
        println!(
            "  screen after keys {left:?} now {:?} changed {} message {:?}",
            self.app.controller.screen,
            self.image() != before,
            self.app.controller.message
        );
    }

    /// Row 17's box: the bar to `row` (from 1), turned, then to Continue.
    fn config(&mut self, row: usize) {
        let before = self.image();
        self.app.controller.menu = 15;
        self.press(Key::Enter);
        self.press(Key::Home);
        for _ in 1..row {
            self.press(Key::Down);
        }
        self.press(Key::Enter);
        self.press(Key::End);
        self.press(Key::Enter);
        println!(
            "  config now {:?} changed {}",
            self.app.controller.screen,
            self.image() != before
        );
    }

    /// [designed: T704] The keys that make O8's exchanges on the screen before the match, for a week whose script keys
    /// leave an eleven that cannot play: worked out on a copy of the game, for scripts that move nobody in that week.
    fn repair_keys(&self, swap: Option<(usize, usize)>) -> Vec<Key> {
        let world = self.app.controller.editor.campaign.world().expect("a game");
        let exe = self
            .app
            .controller
            .original
            .as_ref()
            .expect("the executable");
        let mut guest = onenil_campaign::guest::GuestWorld::load(
            world.save_bytes().to_vec(),
            world.league.clone(),
        )
        .expect("the game")
        .with_exe(exe.exe.clone());
        let club = guest.u8(Region::HumanClubs, 0);
        // the screen's order, then the script's own swap
        team_repair::declared_exchange(&mut guest, club, 1, 1).expect("the order");
        if let Some((a, b)) = swap {
            team_repair::declared_exchange(&mut guest, club, a, b).expect("the script's swap");
        }
        let mut keys = Vec::new();
        for _ in 0..11 {
            let words: [u16; 20] = std::array::from_fn(|k| {
                guest.u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * k)
            });
            let step = team_repair::choose(&words, &|id| !eligibility::cannot_play(&guest, id));
            let Ok(Some((out, into))) = step else { break };
            keys.extend([Key::Space, Key::Home]);
            keys.extend(std::iter::repeat_n(Key::Down, out));
            keys.push(Key::Enter);
            keys.extend(std::iter::repeat_n(Key::Down, into - out));
            keys.extend([Key::Enter, Key::Escape]);
            println!("  O8 will exchange places {} and {}", out + 1, into + 1);
            team_repair::declared_exchange(&mut guest, club, out + 1, into + 1)
                .expect("an exchange");
        }
        keys
    }

    /// The week from the main menu. `team` holds the script's keys for the team screen, `yes` a bid box to take.
    fn week(&mut self, team: &mut Vec<Key>, swap: Option<(usize, usize)>, yes: &mut bool) -> bool {
        self.app.controller.menu = 0;
        // [designed] with no action for it the screen before the match is passed over, so the repair (O8) applies
        self.app.controller.skip_team_screen = team.is_empty();
        self.press(Key::Enter);
        let end = Instant::now() + Duration::from_secs(120);
        let mut seen_team = false;
        let mut repair = if team.is_empty() {
            Vec::new()
        } else {
            self.repair_keys(swap)
        };
        let mut waits = 0;
        while self.app.week_playing() || self.app.controller.screen != Screen::Main {
            assert!(
                Instant::now() < end,
                "the week does not end: {:?} {:?}",
                self.app.controller.screen,
                self.app.controller.message
            );
            self.app.update();
            self.app.controller.tick();
            match self.app.controller.screen {
                Screen::TeamScreen => {
                    let refused = self.app.controller.team.as_ref().is_some_and(|page| {
                        let text: Vec<u8> = page.iter().step_by(2).copied().collect();
                        text.windows(10).any(|w| w == b"ineligible")
                    });
                    seen_team = true;
                    waits += 1;
                    assert!(waits < 500, "the screen before the match cannot be left");
                    if refused && team.is_empty() && !repair.is_empty() {
                        println!("  the eleven is refused after the script's keys: O8 by keys");
                        *team = std::mem::take(&mut repair);
                    }
                    let k = if refused || team.is_empty() {
                        Key::Enter
                    } else {
                        team.remove(0)
                    };
                    self.app.key(k);
                }
                Screen::Asked => {
                    let question = self
                        .app
                        .controller
                        .asked
                        .as_ref()
                        .map(|d| d.asked.question.clone());
                    let k = match question {
                        Some(Question::Offer { .. }) if *yes => {
                            *yes = false;
                            println!("  box: bid accepted");
                            Key::Y
                        }
                        Some(Question::Contract { .. }) => Key::Enter,
                        Some(
                            Question::Offer { .. }
                            | Question::SaveSeason
                            | Question::Job { .. }
                            | Question::TenWeeks { .. }
                            | Question::KeepYouth { .. },
                        ) => Key::N,
                        _ => Key::Escape,
                    };
                    println!("  asked {question:?} -> {k:?}");
                    self.app.key(k);
                }
                Screen::Main => {}
                _ if !self.app.week_playing() => self.app.key(Key::Enter),
                _ => std::thread::sleep(Duration::from_millis(1)),
            }
        }
        seen_team
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(&args[0]).join("One-Nil96");
    let script: Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let weeks: u64 = args.get(2).map_or(48, |w| w.parse().unwrap());
    let folder = std::env::temp_dir().join(format!("t704-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let save = folder.join("SAVE1.1-0");
    let league = folder.join("ENGL-95.DAT");
    std::fs::copy(root.join("ENGL-95.DAT"), &league).unwrap();
    let start = {
        let shipped = std::fs::read(root.join("SAVE1.1-0")).unwrap();
        let data = onenil_campaign::world::League::load(&league).unwrap();
        let mut world = onenil_campaign::guest::GuestWorld::load(shipped, data).unwrap();
        world.set_u8(Region::State, 0xF2, 0);
        world.to_save_bytes()
    };
    println!("start {}", hex(&start));
    std::fs::write(&save, &start).unwrap();
    let app = Application::new_with_league(folder.clone(), save, true, Some(league)).unwrap();
    let mut player = Player { app };
    player.pump();
    let actions = script["actions"].as_array().unwrap();
    let mut boxes: Vec<(u64, u64)> = Vec::new();
    for week in 1..=weeks {
        println!("W {week}");
        let mut team = Vec::new();
        let mut swap = None;
        let out = std::env::var("T704_OUT").ok();
        let keep = |player: &Player, name: String| {
            if let Some(dir) = &out {
                let world = player
                    .app
                    .controller
                    .editor
                    .campaign
                    .world()
                    .expect("a game");
                std::fs::write(format!("{dir}/{name}"), world.save_bytes()).expect("kept");
            }
        };
        for a in actions.iter().filter(|a| a["week"] == week) {
            println!(" action {} {}", a["id"], a["what"]);
            let keys = || -> Vec<Key> {
                a["keys"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .map(key)
                    .collect()
            };
            keep(&player, format!("a{:02}-before", a["id"]));
            let what = a["what"].as_str().unwrap_or("");
            match a["screen"].as_str().unwrap() {
                "main" => player.main_action(a["row"].as_u64(), &keys()),
                "team" => {
                    team = keys();
                    if let Some(rest) = what.strip_prefix("eleven: swap the places ") {
                        let n: Vec<usize> =
                            rest.split(" and ").map(|x| x.parse().unwrap()).collect();
                        swap = Some((n[0], n[1]));
                    }
                }
                "box" => boxes.push((week, a["until"].as_u64().unwrap())),
                "config" => player.config(a["keys"][0].as_u64().unwrap() as usize),
                other => panic!("unknown screen {other}"),
            }
            keep(&player, format!("a{:02}-after", a["id"]));
        }
        let at = boxes
            .iter()
            .position(|&(from, to)| from <= week && week <= to);
        let mut yes = at.is_some();
        let given = !team.is_empty();
        let seen = player.week(&mut team, swap, &mut yes);
        if let (Some(i), false) = (at, yes) {
            boxes.remove(i);
        }
        if given {
            println!("  team screen {seen}, keys left {}", team.len());
        }
        keep(&player, format!("week-{week:02}"));
        println!("WEEK {week} image {}", player.image());
    }
    let _ = std::fs::remove_dir_all(folder);
}
