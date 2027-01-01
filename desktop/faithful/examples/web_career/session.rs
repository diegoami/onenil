//! [designed: T298] Pause a candidate week at the engine's own key waits.
//! The host owns the revision of each prompt and the last committed save.
use super::{read_command, reply, Command};
use onenil_campaign::exe::Exe;
use onenil_desktop::{
    match_view::sentence, original_screen::character, watched::Recorder, week::MatchPresentation,
};
use onenil_season::watch::{At, Key, KeyPoint, Moment};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

#[derive(Default)]
pub(super) struct Interaction {
    cancelled: AtomicBool,
}

impl Interaction {
    pub(super) fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub(super) fn ask(&self, mut prompt: Value, actions: &[(&str, &str)]) -> Option<String> {
        if self.cancelled() {
            return None;
        }
        prompt["actions"] = json!(actions);
        if reply(&json!({"interaction": prompt})).is_ok() {
            loop {
                match read_command() {
                    Ok(Some(Command::Respond { choice })) if choice == "cancel" => break,
                    Ok(Some(Command::Respond { choice }))
                        if actions.iter().any(|a| a.0 == choice) =>
                    {
                        return Some(choice)
                    }
                    Ok(Some(_)) => {
                        if reply(&json!({"error": "Choose an action on the current screen."}))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Ok(None) | Err(_) => break,
                }
            }
        }
        self.cancelled.store(true, Ordering::Relaxed);
        None
    }
}

pub(super) struct Watched {
    pub interaction: Arc<Interaction>,
    pub exe: Arc<Exe>,
    pub recorder: Mutex<Recorder>,
}

fn text(bytes: &[u8]) -> String {
    bytes
        .iter()
        .copied()
        .map(character)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn prompt_rows(page: &[u8]) -> Vec<Value> {
    page.chunks_exact(160)
        .filter_map(|row| {
            let bytes: Vec<_> = row.chunks_exact(2).map(|cell| cell[0]).collect();
            let line = bytes
                .iter()
                .map(|&code| {
                    if (0xB0..=0xDF).contains(&code) {
                        ' '
                    } else {
                        character(code)
                    }
                })
                .collect::<String>();
            (!line.trim().is_empty()).then(|| {
                json!([
                    line.trim_end(),
                    row.chunks_exact(2)
                        .any(|cell| cell[0] != b' ' && cell[1] == 0x70)
                ])
            })
        })
        .collect()
}

const CONTINUE: &[(&str, &str)] = &[("continue", "Continue")];
const TEAM: &[(&str, &str)] = &[
    ("up", "Up"),
    ("down", "Down"),
    ("left", "Left"),
    ("right", "Right"),
    ("enter", "Select"),
    ("space", "Squad / details"),
    ("escape", "Back"),
];
const SELECT: &[(&str, &str)] = &[
    ("up", "Up"),
    ("down", "Down"),
    ("enter", "Select"),
    ("escape", "Keep current"),
    ("computer", "Computer chooses"),
];

impl Watched {
    fn view(&self, point: KeyPoint) -> Value {
        let recorder = self.recorder.lock().expect("match recorder");
        let Some(game) = recorder.matches.last() else {
            return Value::Null;
        };
        let teams = game.start.sides.each_ref().map(|side| &side.name);
        let mut view = json!({
            "teams": teams,
            "score": point.poll.score,
            "remaining": point.poll.remaining,
        });
        if !game.steps.is_empty() {
            let latest = game.view(game.steps.len() - 1, &[], game.start.attendance, 0);
            let commentary: Vec<_> = latest
                .lines
                .iter()
                .filter_map(|line| sentence(&self.exe, line))
                .map(|line| text(&line))
                .collect();
            let figures: Vec<_> = latest
                .figures
                .iter()
                .map(|figure| {
                    let (label, side) = match figure.slot {
                        1..=11 => (figure.slot.to_string(), "listed"),
                        12..=22 => ((figure.slot - 11).to_string(), "opponent"),
                        _ if matches!(figure.code, 7 | 9) => ("●".into(), "ball"),
                        _ => ("•".into(), "official"),
                    };
                    json!([figure.column, figure.row, label, side])
                })
                .collect();
            view["commentary"] = json!(commentary);
            view["figures"] = json!(figures);
        }
        view
    }
}

impl MatchPresentation for Watched {
    fn observe(&self, moment: Moment) {
        if !self.interaction.cancelled() {
            self.recorder.lock().expect("match recorder").take(moment);
        }
    }

    fn key(&self, point: KeyPoint, page: Option<Vec<u8>>) -> Option<Key> {
        if self.interaction.cancelled() {
            return (point.poll.at == At::Play).then_some(Key::F10);
        }
        let (kind, title, actions) = match point.poll.at {
            At::Play if point.n % 330 == 1 => ("play", "Live match", CONTINUE),
            At::PreMatch | At::Play => return None,
            At::Interval => (
                "interval",
                "Interval",
                &[("hold", "Keep lineup"), ("team", "Open team screen")][..],
            ),
            At::Screen => ("team", "Team screen", TEAM),
            At::Selection => ("selection", "Select a player", SELECT),
            At::Notice => ("notice", "Match notice", CONTINUE),
            At::Order => (
                "order",
                "Penalty order",
                &[("up", "Up"), ("down", "Down"), ("enter", "Select")][..],
            ),
            At::Result => ("result", "Full time", &[("continue", "Finish week")][..]),
        };
        let choice = self.interaction.ask(
            json!({
                "kind": kind, "title": title, "match": self.view(point),
            "rows": page.as_deref()
                .filter(|_| matches!(point.poll.at, At::Screen | At::Selection | At::Notice | At::Order))
                .map(prompt_rows).unwrap_or_default(),
            }),
            actions,
        );
        match choice.as_deref() {
            Some("team") => Some(Key::F9),
            Some("up") => Some(Key::Up),
            Some("down") => Some(Key::Down),
            Some("left") => Some(Key::Left),
            Some("right") => Some(Key::Right),
            Some("enter") => Some(Key::Return),
            Some("escape") => Some(Key::Esc),
            Some("space") => Some(Key::Space),
            Some("computer") => Some(Key::C),
            None if point.poll.at == At::Play => Some(Key::F10),
            _ => None,
        }
    }
}
