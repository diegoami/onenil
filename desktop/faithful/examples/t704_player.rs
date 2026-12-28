//! [designed: T704] A season played through the window's controller by a script of actions (archaeology's
//! `runs/T704/script.json`, not held here), from the shipped save with Watch match off; each week's image digest is
//! printed. With a record (`records/T704/native-r0004.json`) every week is checked against it and the first difference
//! ends the run with a failure: the standing check of a season with the player acting throughout.
//!
//!     cargo run --release --example t704_player -- <originals dir> <script.json> [weeks] [record.json]
//!
//! At a refused line-up it repairs as the scripted runs do [designed: the runs' rules, not the game's]: the first man of
//! places 1 to 11 who cannot play for the first of places 12 to 20 who can; too many at a position, `r` on the first of
//! them by place until there is room (RULE P); too many goalkeepers, the last of them for the first man of the bench who
//! is none (RULE Q). `T704_OUT=<dir>` keeps the game before and after each action and after each week.
use onenil_campaign::guest::Region;
use onenil_desktop::application::Application;
use onenil_desktop::controller::{Key, Screen};
use onenil_season::ask::Question;
use onenil_season::watch::SquadPlace;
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

    /// [designed: T704, archaeology's `team_selection.repair`] One exchange of O8 as keys, from the squad as it stands at
    /// the screen: the first man who cannot play at places 1 to 11 for the first of places 12 to 20 who can, else an empty
    /// place among the eleven filled. `None` when nothing is to do. The bar ends on the man's new row.
    fn exchange_keys(&self) -> Option<Vec<Key>> {
        let squad = onenil_season::watch::screen_squad();
        let can =
            |&SquadPlace {
                 id,
                 fitness,
                 status,
                 ..
             }: &SquadPlace| { id != 0 && fitness as i8 >= 1 && status & 0xA6 == 0 };
        let bench = || (11..20).find(|&i| can(&squad[i]));
        let (out, into) = match (0..11).find(|&o| squad[o].id != 0 && !can(&squad[o])) {
            Some(o) => (o, bench().expect("a bench man")),
            None => match (0..11).find(|&o| squad[o].id == 0) {
                Some(o) => (o, bench().expect("a bench man")),
                None => return None,
            },
        };
        println!("  O8 exchanges places {} and {}", out + 1, into + 1);
        let (from, to) = if squad[out].id == 0 {
            (into, out)
        } else {
            (out, into)
        };
        let mut keys = vec![Key::Space, Key::Home];
        keys.extend(std::iter::repeat_n(Key::Down, from));
        keys.push(Key::Enter);
        let step = if to > from { Key::Down } else { Key::Up };
        keys.extend(std::iter::repeat_n(step, to.abs_diff(from)));
        keys.extend([Key::Enter, Key::Escape]);
        Some(keys)
    }

    /// [designed: owner of the scripted runs, T704 "RULE P"] The first position, 1 to 13, that more than three of the
    /// eleven who can play hold, and the first of them by place.
    fn over_full() -> Option<(u8, usize)> {
        let squad = onenil_season::watch::screen_squad();
        let can =
            |&SquadPlace {
                 id,
                 fitness,
                 status,
                 ..
             }: &SquadPlace| { id != 0 && fitness as i8 >= 1 && status & 0xA6 == 0 };
        let at = |p: u8| {
            squad[..11]
                .iter()
                .filter(|m| can(m) && m.position == p)
                .count()
        };
        let p = (1..=13).find(|&p| at(p) > 3)?;
        Some((
            p,
            (0..11).find(|&k| can(&squad[k]) && squad[k].position == p)?,
        ))
    }

    /// Whether the man at `place` has to be stepped on: his position holds more than three, or is the goalkeeper's.
    fn still_over(place: usize) -> bool {
        let squad = onenil_season::watch::screen_squad();
        let p = squad[place].position;
        let can =
            |&SquadPlace {
                 id,
                 fitness,
                 status,
                 ..
             }: &SquadPlace| { id != 0 && fitness as i8 >= 1 && status & 0xA6 == 0 };
        p == 0
            || squad[..11]
                .iter()
                .filter(|m| can(m) && m.position == p)
                .count()
                > 3
    }

    /// [designed: "RULE Q"] The last man by place, 1 to 11, at position 0, for the first of places 12 to 20 who can play
    /// and is no goalkeeper, as O8 exchanges them; `None` with no such man.
    fn keeper_keys(&self) -> Option<Vec<Key>> {
        let squad = onenil_season::watch::screen_squad();
        let can = |m: &SquadPlace| m.id != 0 && m.fitness as i8 >= 1 && m.status & 0xA6 == 0;
        println!("  keepers line, squad {squad:?}");
        let out = (0..11)
            .rev()
            .find(|&k| can(&squad[k]) && squad[k].position == 0)?;
        let into = (11..20).find(|&i| can(&squad[i]) && squad[i].position != 0)?;
        println!("  rule Q: places {} and {}", out + 1, into + 1);
        let mut keys = vec![Key::Space, Key::Home];
        keys.extend(std::iter::repeat_n(Key::Down, out));
        keys.push(Key::Enter);
        keys.extend(std::iter::repeat_n(Key::Down, into - out));
        keys.extend([Key::Enter, Key::Escape]);
        Some(keys)
    }

    /// The week from the main menu. `team` holds the script's keys for the team screen, `yes` a bid box to take.
    fn week(&mut self, team: &mut Vec<Key>, yes: &mut bool) -> bool {
        self.app.controller.menu = 0;
        // the screen before the match is shown every week, and O8 is made on it, as the harness makes it
        self.app.controller.skip_team_screen = false;
        self.press(Key::Enter);
        let end = Instant::now() + Duration::from_secs(120);
        let mut seen_team = false;
        let mut repair: std::collections::VecDeque<Key> = Default::default();
        let mut repairing = false;
        // rule P: the line is taken, then the man is to be found, then stepped until his position has room
        let (mut too_many, mut stepping) = (false, None::<usize>);
        let mut keepers = false;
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
                    let text: Vec<u8> = self
                        .app
                        .controller
                        .team
                        .as_ref()
                        .map(|page| page.iter().step_by(2).copied().collect())
                        .unwrap_or_default();
                    let said = |word: &[u8]| text.windows(word.len()).any(|w| w == word);
                    let refused = said(b"ineligible") || said(b"insufficient");
                    seen_team = true;
                    waits += 1;
                    assert!(waits < 1000, "the screen before the match cannot be left");
                    // the script's keys first, on the squad as it is; then the repair, only at a refusal
                    let k = if !team.is_empty() {
                        team.remove(0)
                    } else if let Some(k) = repair.pop_front() {
                        k
                    } else if let Some(place) = stepping {
                        if Self::still_over(place) {
                            println!("  rule P: r again");
                            Key::R
                        } else {
                            stepping = None;
                            repair = [Key::Enter].into();
                            Key::Escape
                        }
                    } else if refused {
                        repairing = true;
                        Key::Enter
                    } else if said(b"has no goalkeeper") {
                        panic!("STOP: no goalkeeper");
                    } else if said(b"too many goalkeepers") {
                        keepers = true;
                        Key::Enter
                    } else if keepers {
                        keepers = false;
                        repair = self.keeper_keys().expect("STOP: no man for rule Q").into();
                        repair.pop_front().expect("keys")
                    } else if said(b"too many") {
                        too_many = true;
                        Key::Enter
                    } else if too_many {
                        too_many = false;
                        let (position, place) = Self::over_full().expect("an over-full position");
                        println!(
                            "  rule P: position {position}, the man at place {}",
                            place + 1
                        );
                        repair = [Key::Home]
                            .into_iter()
                            .chain(std::iter::repeat_n(Key::Down, place))
                            .chain([Key::R])
                            .collect();
                        // once those are out, his position is looked at
                        stepping = Some(place);
                        Key::Space
                    } else if repairing {
                        match self.exchange_keys() {
                            Some(keys) => {
                                repair = keys.into();
                                repair.pop_front().expect("keys")
                            }
                            None => {
                                repairing = false;
                                Key::Enter
                            }
                        }
                    } else {
                        Key::Enter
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
                // [confirmed: F635] with Watch off the match shows its boards and its notices; each takes a key, and the
                // team screens between are played on as they stand by the arm above
                Screen::MatchBoard => self.app.key(Key::Space),
                Screen::MatchNotice => self.app.key(Key::Escape),
                // the week's own pages, answered as the window's runner answers them
                Screen::CupDraw | Screen::FriendlyNotice | Screen::Honours | Screen::WeekNews
                    if self.app.week_playing() =>
                {
                    self.app.key(Key::Escape)
                }
                Screen::Promoted | Screen::Relegated if self.app.week_playing() => {
                    self.app.key(Key::Space)
                }
                Screen::Main => {}
                _ if !self.app.week_playing() => self.app.key(Key::Enter),
                other => panic!("unknown screen while the week plays: {other:?}"),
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
    let record: Option<Value> = args
        .get(3)
        .map(|r| serde_json::from_slice(&std::fs::read(r).unwrap()).unwrap());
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
            match a["screen"].as_str().unwrap() {
                "main" => player.main_action(a["row"].as_u64(), &keys()),
                "team" => {
                    // the screen before the match takes a letter by its name, the menu screens as typed
                    team = keys()
                        .into_iter()
                        .map(|k| match k {
                            Key::Char('t') => Key::T,
                            Key::Char('s') => Key::S,
                            Key::Char('r') => Key::R,
                            Key::Char(c) => panic!("no name for {c} on this screen"),
                            other => other,
                        })
                        .collect();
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
        let seen = player.week(&mut team, &mut yes);
        if let (Some(i), false) = (at, yes) {
            boxes.remove(i);
        }
        if given {
            println!("  team screen {seen}, keys left {}", team.len());
        }
        keep(&player, format!("week-{week:02}"));
        let image = player.image();
        println!("WEEK {week} image {image}");
        if let Some(rows) = record.as_ref().and_then(|r| r["weeks"].as_array()) {
            let want = rows.iter().find(|r| r["week"] == week);
            if let Some(want) = want.and_then(|r| r["image_sha256"].as_str()) {
                assert_eq!(image, want, "week {week} differs from the record");
            }
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}
