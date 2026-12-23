//! [designed: T250] The watched matches of a week, kept from the week's own telling (`onenil_season::watch`, T249) and
//! played back as views of the original's match screen. The week is already computed: nothing here reaches it, so speed,
//! a skip or closing the window changes no draw.
use crate::match_view::{Figure, Line, View};
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_season::watch::{MatchEnd, MatchStart, Moment, Seen};
use onenil_season::week::generated::Entry;
use serde_json::Value;
use std::sync::Arc;

/// The pitch after one turn or pass, as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub figures: Vec<Figure>,
    pub ball: Option<Figure>,
    pub score: [u8; 2],
    pub clock: Option<u16>,
    /// How many of the match's lines had been said.
    pub said: usize,
}

/// What the pitch holds while the match is being told: the records the original draws from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Pitch {
    /// Slots 1-22 as positions; `None` until a slot has been told.
    players: [Option<(i8, i8)>; 22],
    ball: Option<Figure>,
    /// The linesmen, the referee and the mark (a card or a flag), in that order.
    officials: [Option<Figure>; 4],
    actor: u8,
    score: [u8; 2],
    clock: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub start: MatchStart,
    pub steps: Vec<Step>,
    pub lines: Vec<Line>,
    pub end: Option<MatchEnd>,
    /// The step the penalty shoot-out begins at, when the match has one.
    pub shootout: Option<usize>,
    pitch: Pitch,
}

/// [confirmed: F638 §6.4] `DS:0D32`: where an official or a mark is put away.
const WAITING: (i8, i8) = (-9, 0);

/// [confirmed: F638 §6.3, F261 item 4] the ball: 09h while its flag `+0Eh` says it is in the air and `0B3F`'s number is
/// above 2, else 07h. That number is the product `(|vx| + |vy|) * t` of its words `+7`, `+9` and `+0Bh`, the low 16 bits,
/// compared unsigned.
fn ball_at(row: i8, column: i8, airborne: bool, [vx, vy, t]: [u16; 3]) -> Figure {
    let size = |v: u16| (v as i16).unsigned_abs();
    let speed = size(vx).wrapping_add(size(vy)).wrapping_mul(t);
    Figure {
        row,
        column,
        code: if airborne && speed > 2 { 9 } else { 7 },
        attribute: 0x0F,
    }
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
            shootout: None,
            pitch: Pitch::default(),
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

    /// A match made of the given steps, as a test builds one.
    pub fn of(start: MatchStart, steps: Vec<Step>) -> Self {
        Self {
            steps,
            ..Self::new(start)
        }
    }

    /// [confirmed: F638 §7, §6.2] the pitch as it stands, added as a step. Slots 1-11 are side 1, 12-22 side 0, and 1
    /// and 12 the goalkeepers, who show as the face (02h with the ball); [designed: owner, 2026-11-08, original-style
    /// numbers] the others show as the original's numbers style, `2Fh + (slot - 1) mod 11`.
    fn step(&mut self) {
        let players = self
            .pitch
            .players
            .iter()
            .enumerate()
            .filter_map(|(i, position)| {
                let (row, column) = (*position)?;
                let slot = i + 1;
                let side = usize::from(slot <= 11);
                let keeper = slot == 1 || slot == 12;
                Some(Figure {
                    row,
                    column,
                    code: if keeper {
                        1 + u8::from(usize::from(self.pitch.actor) == slot)
                    } else {
                        0x2F + ((slot - 1) % 11) as u8
                    },
                    attribute: self.start.sides[side].kit[usize::from(keeper)],
                })
            });
        self.steps.push(Step {
            figures: players
                .chain(self.pitch.officials.iter().flatten().copied())
                .collect(),
            ball: self.pitch.ball,
            score: self.pitch.score,
            clock: self.pitch.clock,
            said: self.lines.len(),
        });
    }

    /// The end of a pass: all 22 and the ball as they stand.
    fn pass(&mut self, snapshot: &Value, score: [u8; 2]) {
        for (i, scene) in snapshot["scenes"]
            .as_array()
            .into_iter()
            .flatten()
            .take(22)
            .enumerate()
        {
            self.pitch.players[i] = Some(position(&scene["word0"]));
        }
        let ball = &snapshot["ball"];
        if ball.get("word0").is_some() {
            let (row, column) = position(&ball["word0"]);
            let speed = ["word7", "word9", "word11"].map(|word| number(&ball[word]) as u16);
            self.pitch.ball = Some(ball_at(row, column, number(&ball["byte14"]) != 0, speed));
        }
        self.pitch.actor = number(&snapshot["actor"]) as u8;
        self.pitch.score = score;
        self.step();
    }

    /// One player's turn: his record and the ball's (`DS:CCEF + 25 slot`, `DS:CF46`).
    fn turn(&mut self, slot: u8, actor: u8, player: &[u8; 25], ball: &[u8; 15]) {
        if let Some(place) = self
            .pitch
            .players
            .get_mut(usize::from(slot).wrapping_sub(1))
        {
            *place = Some((player[0] as i8, player[1] as i8));
        }
        let speed = [7, 9, 11].map(|at| u16::from_le_bytes([ball[at], ball[at + 1]]));
        self.pitch.ball = Some(ball_at(ball[0] as i8, ball[1] as i8, ball[14] != 0, speed));
        self.pitch.actor = actor;
        self.step();
    }

    /// [confirmed: F638 §6.4] the officials' records and the mark's: the position in bytes 0-1, the character and its
    /// attribute in 4-5. A mark put away waits at (-9, 0) with the background restored, so it is not drawn there.
    fn officials(&mut self, officials: &[[u8; 7]; 3], mark: &[u8; 7]) {
        let figure = |r: &[u8; 7]| {
            (r[4] != 0).then_some(Figure {
                row: r[0] as i8,
                column: r[1] as i8,
                code: r[4],
                attribute: r[5],
            })
        };
        for (place, record) in self.pitch.officials.iter_mut().zip(officials) {
            *place = figure(record);
        }
        self.pitch.officials[3] = figure(mark).filter(|f| (f.row, f.column) != WAITING);
        self.step();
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
    // the week played is the one after the week the world stands at
    let week = before.week().saturating_add(1);
    let at = 174 * usize::from(club.saturating_sub(1)) + 3 * usize::from(week - 1);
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
                    } => current.pass(&snapshot, score),
                    Seen::Turn {
                        slot,
                        actor,
                        player,
                        ball,
                        ..
                    } => current.turn(slot, actor, &player, &ball),
                    Seen::Officials {
                        officials, mark, ..
                    } => current.officials(&officials, &mark),
                    Seen::Clock { clock, .. } => {
                        current.pitch.clock = Some(number(&clock["remaining"]) as u16);
                        if let Some(step) = current.steps.last_mut() {
                            step.clock = current.pitch.clock;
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
            Moment::Part(entry) => {
                let current = self.matches.last_mut().filter(|m| m.end.is_none());
                if let Some(current) = current.filter(|_| entry == Entry::ShootOut) {
                    current.shootout = Some(current.steps.len());
                }
            }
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

#[cfg(test)]
mod tests {
    use super::ball_at;

    /// [confirmed: F261 item 4] the archaeology's two cases, a still ball, and a ball on the ground.
    #[test]
    fn the_ball_in_the_air_shows_by_the_product_of_its_speed_and_time() {
        let code =
            |airborne, vx: i16, vy: i16, t| ball_at(0, 0, airborne, [vx as u16, vy as u16, t]).code;
        assert_eq!(code(true, 0, 1, 2), 7);
        assert_eq!(code(true, 0, 1, 3), 9);
        assert_eq!(code(true, 0, -1, 29), 9);
        assert_eq!(code(true, 0, 0, 100), 7);
        assert_eq!(code(false, 0, 1, 3), 7);
    }
}
