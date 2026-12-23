//! [designed: T250] The watched matches of a week, kept from the week's own telling (`onenil_season::watch`, T249) and
//! played back as views of the original's match screen. The week is already computed: nothing here reaches it, so speed,
//! a skip or closing the window changes no draw.
use crate::match_view::{Figure, Line, View};
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_season::watch::{MatchEnd, MatchStart, Moment, Seen};
use serde_json::Value;
use std::sync::Arc;

/// One pass of the match loop as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub figures: Vec<Figure>,
    pub ball: Option<Figure>,
    pub score: [u8; 2],
    pub clock: Option<u16>,
    /// How many of the match's lines had been said.
    pub said: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub start: MatchStart,
    pub steps: Vec<Step>,
    pub lines: Vec<Line>,
    pub end: Option<MatchEnd>,
}

fn number(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

/// [confirmed: F638 §6.1] a position word: the row from the centre in the low byte, the column in the high one.
fn position(v: &Value) -> (i8, i8) {
    let [row, column] = (number(v) as u16).to_le_bytes();
    (row as i8, column as i8)
}

impl Match {
    fn new(start: MatchStart) -> Self {
        Self {
            start,
            steps: Vec::new(),
            lines: Vec::new(),
            end: None,
        }
    }

    fn surname(&self, id: u16) -> Vec<u8> {
        self.start
            .sides
            .iter()
            .flat_map(|side| side.squad.iter().flatten())
            .find(|player| player.id == id)
            .map(|player| player.surname.chars().map(|c| c as u8).collect())
            .unwrap_or_default()
    }

    /// [confirmed: F638 §6.2] the 22 and the ball of a pass. Slots 1-11 are side 1, 12-22 side 0, and 1 and 12 the
    /// goalkeepers, who show as the face (02h with the ball); [designed: owner, 2026-11-08, original-style numbers] the
    /// others show as the original's numbers style, `2Fh + (slot - 1) mod 11`.
    fn step(&self, snapshot: &Value, score: [u8; 2]) -> Step {
        let actor = number(&snapshot["actor"]);
        let figures = snapshot["scenes"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(i, scene)| {
                let slot = i + 1;
                let side = usize::from(slot <= 11);
                let keeper = slot == 1 || slot == 12;
                let (row, column) = position(&scene["word0"]);
                Figure {
                    row,
                    column,
                    code: if keeper {
                        1 + u8::from(actor == slot as u64)
                    } else {
                        0x2F + ((slot - 1) % 11) as u8
                    },
                    attribute: self.start.sides[side].kit[usize::from(keeper)],
                }
            })
            .collect();
        let ball = &snapshot["ball"];
        let (row, column) = position(&ball["word0"]);
        let previous = self.steps.last();
        Step {
            figures,
            // [confirmed: F638 §6.3] 07h, or 09h in the air [derived: the speed test is not told]
            ball: ball.get("word0").map(|_| Figure {
                row,
                column,
                code: if number(&ball["byte14"]) == 0 { 7 } else { 9 },
                attribute: 0x0F,
            }),
            score,
            clock: previous.and_then(|step| step.clock),
            said: self.lines.len(),
        }
    }

    /// [confirmed: F638 §4] an entry equal to the newest one is not taken.
    fn say(&mut self, code: u8, side: u8, player: u16, secondary: u16) {
        let line = Line {
            code,
            first: self.surname(player),
            second: self.surname(secondary),
            side,
        };
        if self.lines.last() != Some(&line) {
            self.lines.push(line);
            if let Some(step) = self.steps.last_mut() {
                step.said = self.lines.len();
            }
        }
    }

    /// The view of step `at`. `competition`, `attendance` and `speed` are not told by the week's telling.
    pub fn view(&self, at: usize, competition: &[u8], attendance: i32, speed: u8) -> View {
        let step = &self.steps[at.min(self.steps.len().saturating_sub(1))];
        let [first, second] = &self.start.sides;
        let name = |name: &str| name.chars().map(|c| c as u8).collect::<Vec<u8>>();
        View {
            names: [name(&first.name), name(&second.name)],
            colours: [first.kit[0], second.kit[0]],
            competition: competition.to_vec(),
            attendance,
            score: step.score,
            clock: step.clock,
            lines: self.lines[step.said.saturating_sub(3)..step.said].to_vec(),
            speed,
            figures: step.figures.clone(),
            ball: step.ball,
        }
    }
}

/// [confirmed: F224, F225] the competition a club's fixture of `week` is played in, as the board writes it; `week` and the
/// fixtures are the world's before the week is played.
pub fn competition(exe: &Exe, before: &World, club: u8) -> Vec<u8> {
    let week = before.week();
    let at = 174 * usize::from(club.saturating_sub(1)) + 3 * usize::from(week.saturating_sub(1));
    before
        .save_bytes()
        .get(Region::Clubs174.offset() + at)
        .and_then(|&kind| crate::original_screen::competition(exe, kind, week))
        .unwrap_or_default()
}

/// [designed:T250] The matches of a week being shown, one after another.
#[derive(Debug, Clone)]
pub struct Playback {
    pub matches: Arc<Vec<Match>>,
    /// The competition and the attendance of each match.
    pub labels: Vec<(Vec<u8>, i32)>,
    pub which: usize,
    pub at: usize,
}

impl Playback {
    pub fn new(matches: Arc<Vec<Match>>, labels: Vec<(Vec<u8>, i32)>) -> Option<Self> {
        (!matches.is_empty()).then_some(Self {
            matches,
            labels,
            which: 0,
            at: 0,
        })
    }
    fn last(&self) -> usize {
        self.matches[self.which].steps.len() - 1
    }
    pub fn ended(&self) -> bool {
        self.at >= self.last()
    }
    /// `steps` further on, stopping at the match's last pass.
    pub fn forward(&mut self, steps: usize) {
        self.at = self.at.saturating_add(steps).min(self.last());
    }
    /// The full time shown, then the next match; `false` when there is none.
    pub fn leave(&mut self) -> bool {
        if !self.ended() {
            self.at = self.last();
            true
        } else if self.which + 1 < self.matches.len() {
            (self.which, self.at) = (self.which + 1, 0);
            true
        } else {
            false
        }
    }
    pub fn view(&self, speed: u8) -> View {
        let (competition, attendance) = self
            .labels
            .get(self.which)
            .map_or((&[][..], 0), |(c, a)| (c.as_slice(), *a));
        self.matches[self.which].view(self.at, competition, attendance, speed)
    }
}

/// Collects the week's telling into matches, as it is told.
#[derive(Debug, Default)]
pub struct Recorder {
    pub matches: Vec<Match>,
}

impl Recorder {
    pub fn take(&mut self, moment: Moment) {
        match moment {
            Moment::Start(start) => self.matches.push(Match::new(*start)),
            Moment::End(end) => {
                if let Some(last) = self.matches.last_mut() {
                    if let Some(step) = last.steps.last_mut() {
                        step.score = end.score;
                    }
                    last.end = Some(end);
                }
            }
            Moment::Seen(seen) => {
                let Some(current) = self.matches.last_mut().filter(|m| m.end.is_none()) else {
                    return;
                };
                match seen {
                    Seen::Tick {
                        snapshot, score, ..
                    } => {
                        let step = current.step(&snapshot, score);
                        current.steps.push(step);
                    }
                    Seen::Clock { clock, .. } => {
                        if let Some(step) = current.steps.last_mut() {
                            step.clock = Some(number(&clock["remaining"]) as u16);
                        }
                    }
                    Seen::Event {
                        code,
                        side,
                        player,
                        secondary,
                        ..
                    } => current.say(code, side, player, secondary),
                    Seen::Mark(_) => {}
                }
            }
            Moment::Part(_) => {}
        }
    }

    pub fn finish(self) -> Arc<Vec<Match>> {
        Arc::new(
            self.matches
                .into_iter()
                .filter(|m| !m.steps.is_empty())
                .collect(),
        )
    }
}
