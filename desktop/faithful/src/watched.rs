//! [designed: T250] The watched matches of a week, kept from the week's own telling (`onenil_season::watch`, T249) and
//! played back as views of the original's match screen. The week is already computed: nothing here reaches it, so speed,
//! a skip or closing the window changes no draw.
use crate::controller::Key as Pressed;
use crate::match_view::{Figure, Line, Style, View};
use crate::original_screen::Page;
use onenil_campaign::{exe::Exe, guest::Region, world::World};
use onenil_season::watch::{
    At, Key, KeyPoint, MatchEnd, MatchStart, Moment, Seen, ShortBoard, ShortBoardKind,
};
use onenil_season::week::generated::Entry;
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The match as it stands after one turn or pass: what it changed on the pitch, and the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The pitch cells the step writes: the cell of the screen and its character and attribute, 0 for the background.
    pub delta: Vec<(u16, u32)>,
    pub score: [u8; 2],
    pub clock: Option<u16>,
    /// How many of the match's lines had been said.
    pub said: usize,
    /// The pass of the match loop the step was told in, counted over the whole match, and the slot whose turn it ends.
    pub tick: usize,
    pub slot: Option<u8>,
}

/// [confirmed: F383, F635 §4] what a statistics screen of the match shows (`1998:045C`), as the machine held it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Statistics {
    /// How many of the match's steps had been told: fewer than all of them at half time.
    pub after: usize,
    /// Per side, the nine numbers of its column (`DS:D0D2 + 10 k`).
    pub numbers: [[u8; 9]; 2],
    /// The two counts each bar splits (`DS:D1C0`, `D1C4`).
    pub possession: [u16; 2],
    pub territory: [u16; 2],
    /// `DS:D142`, 0 for none.
    pub man_of_match: u16,
    /// Per side, the goal lines: the player and the minute byte (bit 7: a penalty or an own goal).
    pub scorers: [Vec<(u16, u8)>; 2],
    /// The goals as they stood (`DS:D0C4`, `D0C5`).
    pub goals: [u8; 2],
    /// `DS:D075`: the rest of the match was skipped, and the screen has no table.
    pub skipped: bool,
    /// [confirmed: F634 §2, `DBBF`, `DFFB`] An update in unwatched play that does not take a key.
    pub without_prompt: bool,
}

impl Statistics {
    fn told(mark: &Value, after: usize) -> Self {
        let small = |v: &Value| number(v) as u8;
        let pair = |v: &Value| [number(&v[0]) as u16, number(&v[1]) as u16];
        Self {
            after,
            numbers: [0, 1].map(|k| std::array::from_fn(|j| small(&mark["numbers"][k][j]))),
            possession: pair(&mark["possession"]),
            territory: pair(&mark["territory"]),
            man_of_match: number(&mark["man_of_match"]) as u16,
            scorers: [0, 1].map(|k| {
                mark["scorers"][k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|line| (number(&line[0]) as u16, small(&line[1])))
                    .collect()
            }),
            goals: [0, 1].map(|k| small(&mark["live_goals"][k])),
            skipped: mark["skipped"].as_bool().unwrap_or(false),
            without_prompt: mark["mode"].as_u64() == Some(1)
                && mark["wait"].as_bool() == Some(false),
        }
    }
}

/// [confirmed: F635, F638] A short match's board, using the same statistics and commentary as the watched view.
pub(crate) fn short_board(exe: &Exe, before: &World, board: &ShortBoard) -> Option<Page> {
    let start = &board.match_details;
    let Seen::Mark(mark) = &board.statistics else {
        return None;
    };
    let table = Statistics::told(mark, 0);
    let club = start.sides[1].club;
    let name = |text: &str| text.chars().map(|c| c as u8).collect();
    let view = View {
        names: start.sides.each_ref().map(|side| name(&side.name)),
        colours: start.sides.each_ref().map(|side| side.kit[0]),
        competition: competition(exe, before, club),
        attendance: start.attendance,
        score: table.goals,
        clock: board.shoot_out_round.is_none().then_some(board.remaining),
        lines: board
            .commentary
            .iter()
            .map(|(code, side, first, second)| Line {
                code: *code,
                side: *side,
                first: name(first),
                second: name(second),
            })
            .collect(),
        ..View::default()
    };
    let mut page = crate::match_view::statistics(
        exe,
        &view,
        &table,
        board.half,
        start,
        first_leg(before, club),
    )?;
    if let Some((round, colour)) = board.shoot_out_round {
        crate::match_view::draw_clock(&mut page, exe, round, colour)?;
    }
    Some(page)
}

/// [confirmed: F636 §5, `0AB9:8476`–`847B`] The original passes its own Pascal string to the message box.
pub(crate) fn penalty_message(exe: &Exe, page: &mut Page) -> Option<()> {
    let at = 0x0AB9 * 16 + 0x8422;
    let (&length, tail) = exe.image().get(at..)?.split_first()?;
    let message = std::str::from_utf8(tail.get(..usize::from(length))?).ok()?;
    crate::original_screen::message_line(page, &format!("{message} : hit any key"));
    Some(())
}

/// The cells of the 80 x 25 screen.
const CELLS: usize = 2000;
/// A whole pitch is kept every so many steps.
const EVERY: usize = 512;

/// [confirmed: F638 §6, archaeology F641] the pitch as the original holds it: cells are written and given the background
/// back one at a time, by the player, the ball or the official that moves, whatever stands there by then.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pitch {
    cells: Vec<u32>,
    delta: Vec<(u16, u32)>,
    /// Where slots 1-22, the ball and the two linesmen, the referee and the mark were last drawn.
    players: [Option<(i8, i8)>; 22],
    ball: Option<(i8, i8)>,
    officials: [Option<Figure>; 4],
    actor: u8,
    /// The last pass told, as told, and the passes before the part it is in.
    told: usize,
    before: usize,
    slot: Option<u8>,
    score: [u8; 2],
    clock: Option<u16>,
}

impl Default for Pitch {
    fn default() -> Self {
        Self {
            cells: vec![0; CELLS],
            delta: Vec::new(),
            players: [Some(WAITING); 22],
            ball: None,
            officials: [Some(AWAY); 4],
            actor: 0,
            told: 0,
            before: 0,
            slot: None,
            score: [0; 2],
            clock: None,
        }
    }
}

/// [confirmed: F638 §6.1] the screen cell of a position, unless it is off the pitch (11, 0).
fn cell_of((row, column): (i8, i8)) -> Option<usize> {
    if (row, column) == OFF {
        return None;
    }
    let row = 15 + i32::from(row);
    let column = 40 + i32::from(column);
    ((1..=25).contains(&row) && (1..=80).contains(&column))
        .then(|| (row as usize - 1) * 80 + column as usize - 1)
}

impl Pitch {
    fn write(&mut self, at: usize, value: u32) {
        if self.cells[at] != value {
            self.cells[at] = value;
            self.delta.push((at as u16, value));
        }
    }

    /// The pass `tick`, told from 1 again in each part of the match.
    fn pass_of(&mut self, tick: usize) {
        let part = tick < self.told;
        if part {
            self.before += self.told;
        }
        // [confirmed: F641 difference 2] the first pass of the second half draws no official
        let new = tick != self.told && !part;
        self.told = tick;
        // [confirmed: F638 §7] the linesmen and the referee are drawn again each pass, after the 22
        if new {
            for k in 0..3 {
                if let Some(official) = self.officials[k].filter(|f| f.code != 0) {
                    self.official(k, official);
                }
            }
        }
    }

    /// [confirmed: F638 §6.3, `6E28`] a player leaves his old cell and is written at his position.
    /// `outfield` is the slot of an outfield player, 0 for a goalkeeper: kept with the cell for the style.
    fn player(&mut self, slot: usize, position: (i8, i8), code: u8, attribute: u8, outfield: u8) {
        if let Some(previous) = self.players[slot - 1].filter(|&p| p != position) {
            if let Some(at) = cell_of(previous) {
                self.write(at, 0);
            }
        }
        self.players[slot - 1] = Some(position);
        if let Some(at) = cell_of(position) {
            self.write(at, u32::from_le_bytes([code, attribute, outfield, 0]));
        }
    }

    /// [confirmed: F638 §6.3, `0A16`] the ball leaves only a cell that still shows it, and is written only on the bare
    /// background.
    fn ball(&mut self, ball: Figure) {
        let position = (ball.row, ball.column);
        if let Some(at) = self.ball.filter(|&p| p != position).and_then(cell_of) {
            if matches!(self.cells[at].to_le_bytes()[0], 7 | 9) {
                self.write(at, 0);
            }
        }
        self.ball = Some(position);
        if let Some(at) = cell_of(position).filter(|&at| self.cells[at] == 0) {
            self.write(at, u32::from_le_bytes([ball.code, ball.attribute, 0, 0]));
        }
    }

    /// [confirmed: F638 §6.4, `087B`] an official or a mark: its old cell is given back only while it still shows one.
    fn official(&mut self, which: usize, new: Figure) {
        let position = (new.row, new.column);
        if let Some(old) = self.officials[which].map(|f| (f.row, f.column)) {
            if let Some(at) = cell_of(old).filter(|_| old != position) {
                let [code, attribute, ..] = self.cells[at].to_le_bytes();
                if attribute == 5
                    || matches!((code, attribute), (0xFE, 0x0E | 0x0C) | (0xAE | 0xAF, 0x0E))
                {
                    self.write(at, 0);
                }
            }
        }
        self.officials[which] = Some(new);
        if let Some(at) = cell_of(position) {
            self.write(at, u32::from_le_bytes([new.code, new.attribute, 0, 0]));
        }
    }

    /// [confirmed: F638 §6.4, `093F`] a mark put away: it waits at (-9, 0), with the background there.
    fn put_away(&mut self) {
        if self.officials[3].is_some_and(|m| (m.row, m.column) != WAITING) {
            self.official(3, AWAY);
            if let Some(at) = cell_of(WAITING) {
                self.write(at, 0);
            }
        }
    }

    /// [confirmed: F638 §1] the view built again (a shoot-out): the bare pitch.
    fn clear(&mut self) {
        for at in 0..CELLS {
            self.write(at, 0);
        }
        (self.players, self.ball, self.officials) = ([Some(WAITING); 22], None, [Some(AWAY); 4]);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub start: MatchStart,
    pub steps: Vec<Step>,
    pub lines: Vec<Line>,
    pub end: Option<MatchEnd>,
    /// The step the penalty shoot-out begins at, when the match has one.
    pub shootout: Option<usize>,
    /// The statistics screens of the match, in the order shown: half time's, then full time's.
    pub statistics: Vec<Statistics>,
    /// The latest nonblocking board after R, separate from the interval and result.
    skipping_statistics: Option<Statistics>,
    replacements: Vec<ReplacementLine>,
    /// The pitch before every `EVERY`th step.
    frames: Vec<Vec<u32>>,
    pitch: Pitch,
}

/// [confirmed: F389, F499, F690] The timed substitution line over the live pitch.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ReplacementLine {
    after: usize,
    incoming: Vec<u8>,
    outgoing: Vec<u8>,
    colours: [u8; 2],
    duration: Duration,
}

/// [confirmed: F638 §6.4] `DS:0D32`: where an official or a mark is put away.
const WAITING: (i8, i8) = (-9, 0);
/// [confirmed: F638 §6.1] `DS:0D2E`: not on the pitch.
const OFF: (i8, i8) = (11, 0);
/// An official or a mark that has not come on: it waits, and shows nothing.
const AWAY: Figure = Figure {
    row: WAITING.0,
    column: WAITING.1,
    code: 0,
    attribute: 0,
    slot: 0,
};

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
        slot: 0,
    }
}

fn number(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

impl Match {
    fn new(start: MatchStart) -> Self {
        Self {
            start,
            steps: Vec::new(),
            lines: Vec::new(),
            end: None,
            shootout: None,
            frames: Vec::new(),
            statistics: Vec::new(),
            skipping_statistics: None,
            replacements: Vec::new(),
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

    fn replacement(&mut self, mark: &Value) {
        let incoming = self.surname(number(&mark["second_player"]) as u16);
        let outgoing = self.surname(number(&mark["first_player"]) as u16);
        let colours = [0, 1].map(|i| number(&mark["colours"][i]) as u8);
        self.replacements.push(ReplacementLine {
            after: self.steps.len(),
            incoming,
            outgoing,
            colours,
            duration: Duration::from_secs(number(&mark["duration_seconds"])),
        });
    }

    /// A match made of the given steps, as a test builds one.
    pub fn of(start: MatchStart, steps: Vec<Step>) -> Self {
        let mut made = Self::new(start);
        for step in steps {
            made.push(step);
        }
        made
    }

    fn push(&mut self, step: Step) {
        if self.steps.len() % EVERY == 0 {
            let mut frame = self
                .frames
                .last()
                .cloned()
                .unwrap_or_else(|| vec![0; CELLS]);
            let from = self.steps.len().saturating_sub(EVERY);
            apply(&mut frame, &self.steps[from..]);
            self.frames.push(frame);
        }
        self.steps.push(step);
    }

    /// What has changed since the last step, with the board as it stands, as a step.
    fn step(&mut self) {
        let step = Step {
            delta: std::mem::take(&mut self.pitch.delta),
            score: self.pitch.score,
            clock: self.pitch.clock,
            said: self.lines.len(),
            tick: self.pitch.before + self.pitch.told,
            slot: self.pitch.slot.take(),
        };
        self.push(step);
    }

    /// One player's turn: his record and the ball's (`DS:CCEF + 25 slot`, `DS:CF46`). [confirmed: F638 §6.2] slots 1-11
    /// are side 1, 12-22 side 0, and 1 and 12 the goalkeepers, who show as the face (02h with the ball); the others show
    /// by the view's [`Style`].
    fn turn(&mut self, tick: usize, slot: u8, actor: u8, player: &[u8; 25], ball: &[u8; 15]) {
        self.pitch.pass_of(tick);
        self.pitch.actor = actor;
        let slot_at = usize::from(slot);
        if (1..=22).contains(&slot_at) {
            let keeper = slot == 1 || slot == 12;
            let side = usize::from(slot <= 11);
            // the record's own character is what the game drew in the style the save holds (the running figure)
            let code = if keeper {
                1 + u8::from(actor == slot)
            } else {
                player[4]
            };
            let attribute = self.start.sides[side].kit[usize::from(keeper)];
            let outfield = if keeper { 0 } else { slot };
            self.pitch.player(
                slot_at,
                (player[0] as i8, player[1] as i8),
                code,
                attribute,
                outfield,
            );
        }
        let speed = [7, 9, 11].map(|at| u16::from_le_bytes([ball[at], ball[at + 1]]));
        self.pitch
            .ball(ball_at(ball[0] as i8, ball[1] as i8, ball[14] != 0, speed));
        self.pitch.slot = Some(slot);
        self.step();
    }

    /// [confirmed: F638 §6.4] the officials' records and the mark's: the position in bytes 0-1, the character and its
    /// attribute in 4-5.
    fn officials(&mut self, officials: &[[u8; 7]; 3], mark: &[u8; 7]) {
        let figure = |r: &[u8; 7]| Figure {
            row: r[0] as i8,
            column: r[1] as i8,
            code: r[4],
            attribute: r[5],
            slot: 0,
        };
        for (k, record) in officials.iter().enumerate() {
            let official = figure(record);
            if official.code == 0 {
                continue;
            }
            // [confirmed: F638 §6.4, `093F`] one put away leaves the background where it waits
            if (official.row, official.column) == WAITING {
                self.pitch.official(k, AWAY);
                if let Some(at) =
                    cell_of(WAITING).filter(|&at| self.pitch.cells[at].to_le_bytes()[1] == 5)
                {
                    self.pitch.write(at, 0);
                }
            } else {
                self.pitch.official(k, official);
            }
        }
        let mark = figure(mark);
        if mark.code == 0 || (mark.row, mark.column) == WAITING {
            self.pitch.put_away();
        } else {
            self.pitch.official(3, mark);
        }
    }

    /// The score read at the end of a pass. [designed] A goal is told only there: it is shown from the pass's first new
    /// line of commentary, where the original redraws it.
    fn scored(&mut self, score: [u8; 2]) {
        if score == self.pitch.score {
            return;
        }
        self.pitch.score = score;
        let tick = self.pitch.before + self.pitch.told;
        let start = self
            .steps
            .iter()
            .rposition(|step| step.tick != tick)
            .map_or(0, |at| at + 1);
        let said = self.steps.get(start.wrapping_sub(1)).map_or(0, |s| s.said);
        for step in self.steps[start..].iter_mut().filter(|s| s.said > said) {
            step.score = score;
        }
    }

    /// The pitch as it stands after the step `at`.
    fn pitch_at(&self, at: usize) -> Vec<u32> {
        let from = at / EVERY * EVERY;
        let mut cells = self
            .frames
            .get(at / EVERY)
            .cloned()
            .unwrap_or_else(|| vec![0; CELLS]);
        apply(&mut cells, self.steps.get(from..=at).unwrap_or_default());
        cells
    }

    /// [confirmed: F638 §4] an entry equal to the newest one is not taken.
    fn say(&mut self, code: u8, side: u8, player: u16, secondary: u16) {
        let line = Line {
            code,
            first: self.surname(player),
            second: self.surname(secondary),
            side,
        };
        // the line stands from the step that follows: the original says it before that turn's end
        if self.lines.last() != Some(&line) {
            self.lines.push(line);
        }
    }

    /// The view of step `at`. `competition`, `attendance` and `speed` are not told by the week's telling.
    pub fn view(&self, at: usize, competition: &[u8], attendance: i32, speed: u8) -> View {
        // the style is the caller's: numbers unless it says otherwise
        let at = at.min(self.steps.len().saturating_sub(1));
        let step = &self.steps[at];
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
            style: Style::default(),
            figures: self
                .pitch_at(at)
                .iter()
                .enumerate()
                .filter(|(_, &value)| value != 0)
                .map(|(cell, &value)| {
                    let [code, attribute, slot, _] = value.to_le_bytes();
                    Figure {
                        row: (cell / 80 + 1) as i8 - 15,
                        column: (cell % 80 + 1) as i8 - 40,
                        code,
                        attribute,
                        slot,
                    }
                })
                .collect(),
            ball: None,
        }
    }
}

/// The changes of `steps`, made to a pitch.
fn apply(cells: &mut [u32], steps: &[Step]) {
    for step in steps {
        for &(at, value) in &step.delta {
            cells[usize::from(at)] = value;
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

/// [confirmed: listings `1998:0273`, `022B`, `039A`] in a cup tie's second leg, the first leg's score byte of side 1's
/// club: a cup week of kind 6 (weeks 12 and 22) or a European one of kinds 7 and 8, its first leg in the week `022B`
/// names.
pub fn first_leg(before: &World, club: u8) -> Option<u8> {
    let week = before.week().saturating_add(1);
    let at = 174 * usize::from(club.checked_sub(1)?) + 3 * usize::from(week - 1);
    let kind = *before.save_bytes().get(Region::Clubs174.offset() + at)?;
    let first = match week {
        12 => 10,
        22 => 20,
        33 => 27,
        43 => 39,
        53 => 48,
        _ => return None,
    };
    let second = (kind == 6 && week <= 22) || matches!(kind, 7 | 8);
    let score = Region::Clubs58.offset() + 58 * usize::from(club - 1) + first - 1;
    before.save_bytes().get(score).copied().filter(|_| second)
}

/// [designed: T253] A week being played while its match is watched: what it has told, and how far it may run. The week's
/// thread tells and waits here; the window reads and lets it on. Nothing here reaches the week but the waiting.
#[derive(Debug)]
pub struct Feed {
    state: Mutex<Fed>,
    moved: Condvar,
}

struct Fed {
    recorder: Recorder,
    /// The week runs on while its match has told fewer steps than this.
    want: usize,
    /// The rest of the match was asked for: nothing waits any more.
    free: bool,
    /// The half time's screen was passed.
    half: bool,
    /// The result screen was reached: play is over, though the week has not yet told so.
    resulting: bool,
    /// The week's match is animated.
    watching: bool,
    /// The team screen before a match is shown.
    before: bool,
    /// The keys pressed for the match and not yet taken.
    keys: VecDeque<Key>,
    /// Where the match waits for a key, with the page the player sees there.
    waits: Option<(At, Vec<u8>)>,
    /// How many screens' waits, kick orders and notices the match has come to.
    waited: usize,
    /// The timed wait most recently handed to the renderer.
    timed_visible: Option<usize>,
    /// The poll in play at which the match waits for a key, for a key that belongs to a point of the match.
    hold: Option<Hold>,
}

/// [designed: T253] Whether the match is to wait at this poll for a key.
pub type Hold = Box<dyn FnMut(&KeyPoint) -> bool + Send>;

impl std::fmt::Debug for Fed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Fed(..)")
    }
}

/// [designed: #548] The steps the match may run past what is shown, beyond the next tick's: one pass of the match loop,
/// the turns of the twenty-two, whose score is read at its end and written back onto its steps. A key the match reads
/// acts that much after what was on the screen.
const PASS: usize = 22;

impl Default for Feed {
    fn default() -> Self {
        Self {
            state: Mutex::new(Fed {
                recorder: Recorder::default(),
                want: PASS,
                free: false,
                half: false,
                resulting: false,
                watching: true,
                before: true,
                keys: VecDeque::new(),
                waits: None,
                waited: 0,
                timed_visible: None,
                hold: None,
            }),
            moved: Condvar::new(),
        }
    }
}

impl Feed {
    fn state(&self) -> MutexGuard<'_, Fed> {
        // a thread that failed while holding it leaves what it had told
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// [designed: T253] A week whose match is not watched.
    pub fn unwatched() -> Self {
        let feed = Self::default();
        feed.state().watching = false;
        feed
    }
    /// [designed: T253] Whether the team screen before a match is shown. Without it the eleven is put right as the week
    /// with no key does (O8), which the recorded key scripts were run with.
    pub fn show_before_match(&self, show: bool) {
        self.state().before = show;
    }
    /// What the week tells.
    pub fn take(&self, moment: Moment) {
        let mut fed = self.state();
        if matches!(moment, Moment::Start(_)) {
            (fed.want, fed.free, fed.half, fed.resulting) = (PASS, false, false, false);
        }
        fed.recorder.take(moment);
    }
    /// A key point of the week's match: the match waits here until the window is near enough, or, at a screen, until a
    /// key is pressed. The key returned is the one the original would read there.
    pub fn key_point(&self, point: KeyPoint, page: Option<Vec<u8>>) -> Option<Key> {
        let at = point.poll.at;
        let mut fed = self.state();
        match at {
            At::Play => {
                let held = fed.hold.as_mut().is_some_and(|hold| hold(&point));
                if held {
                    fed.waits = Some((at, Vec::new()));
                    fed.waited += 1;
                }
                loop {
                    let told = fed.recorder.matches.last().map_or(0, |m| m.steps.len());
                    if fed.free || (held && !fed.keys.is_empty()) || (!held && told < fed.want) {
                        break;
                    }
                    fed = self.moved.wait(fed).unwrap_or_else(PoisonError::into_inner);
                }
                fed.waits = None;
                fed.keys.pop_front()
            }
            // [confirmed: F624 §2.3] the original shows the team screen before every match of the human's; `F9` opens it
            At::PreMatch => fed.before.then_some(Key::F9),
            At::Interval => {
                if !fed.watching {
                    // The short match's board has already taken its key. Open the team screen
                    // without forwarding that key to the screen's menu.
                    return (!fed.free).then_some(Key::F9);
                }
                while !fed.half && !fed.free {
                    fed = self.moved.wait(fed).unwrap_or_else(PoisonError::into_inner);
                }
                // [confirmed: F636 §3; the listing `7EA4`, `7ECF`] the original shows the team screen at half time and at each
                // half of extra time; `F9`, which its menu ignores, opens it
                (!fed.free).then_some(Key::F9)
            }
            At::Selection if !fed.watching => None,
            At::Selection => {
                // [confirmed: F640] Each choice has a fresh 180-tick wait at about 18.2 Hz.
                self.wait_for_key(
                    fed,
                    at,
                    page.unwrap_or_default(),
                    Some(Duration::from_millis(9_900)),
                )
            }
            At::Notice => self.wait_for_key(
                fed,
                at,
                page.unwrap_or_default(),
                point
                    .poll
                    .notice_seconds
                    .map(|seconds| Duration::from_secs(u64::from(seconds))),
            ),
            At::Screen | At::Order => {
                // [designed] the rest asked for: a screen is left by its first item
                self.wait_for_key(fed, at, page.unwrap_or_default(), None)
                    .or_else(|| (at == At::Screen).then_some(Key::Return))
            }
            // [confirmed: F672 §4, the listing `E1AB`-`E1EC`] the result screen waits: `Return` opens the team screen,
            // `Space` the list of events, any other key leaves it
            At::Result => {
                if !fed.watching || fed.free {
                    return None;
                }
                // the week tells of the match's end only once this screen is left: the wait is the end of play
                fed.resulting = true;
                self.wait_for_key(fed, at, Vec::new(), None)
            }
        }
    }

    fn wait_for_key(
        &self,
        mut fed: MutexGuard<'_, Fed>,
        at: At,
        page: Vec<u8>,
        timeout: Option<Duration>,
    ) -> Option<Key> {
        fed.waits = Some((at, page));
        fed.waited += 1;
        let waiting = |fed: &mut Fed| fed.keys.is_empty() && !fed.free;
        if timeout.is_some() && fed.watching {
            // Playback can still be showing the preceding play. Start the delay when it reaches the prompt.
            let number = fed.waited;
            fed = self
                .moved
                .wait_while(fed, |fed| waiting(fed) && fed.timed_visible != Some(number))
                .unwrap_or_else(PoisonError::into_inner);
        }
        let mut fed = match timeout {
            Some(time) => {
                self.moved
                    .wait_timeout_while(fed, time, waiting)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0
            }
            None => self
                .moved
                .wait_while(fed, waiting)
                .unwrap_or_else(PoisonError::into_inner),
        };
        fed.waits = None;
        fed.keys.pop_front()
    }

    pub(crate) fn show_timed_wait(&self, number: usize) {
        let mut fed = self.state();
        if fed.timed_visible != Some(number) {
            fed.timed_visible = Some(number);
            self.moved.notify_all();
        }
    }

    pub(crate) fn show_short_board(&self, kind: ShortBoardKind, page: Page) {
        let at = match kind {
            ShortBoardKind::Interval => At::Interval,
            ShortBoardKind::PenaltyNotice | ShortBoardKind::Result => At::Result,
        };
        let cells = page
            .0
            .into_iter()
            .flat_map(|(code, colour)| [code, colour])
            .collect();
        self.wait_for_key(self.state(), at, cells, None);
    }

    pub(crate) fn injury_notice(&self, page: Vec<u8>, seconds: u16) -> Option<Key> {
        self.wait_for_key(
            self.state(),
            At::Notice,
            page,
            Some(Duration::from_secs(seconds.into())),
        )
    }

    /// A key can answer only the timed prompt that was drawn when it was pressed.
    pub(crate) fn press_at(&self, at: At, number: usize, key: Key) {
        self.let_on(|fed| {
            if fed.waited == number
                && matches!(fed.waits, Some((waiting_at, _)) if waiting_at == at)
                && fed.keys.is_empty()
            {
                fed.keys.push_back(key);
            }
        });
    }
    /// Whether the match of that number is at its result screen: the last one kicked off.
    fn resulting(&self, which: usize) -> bool {
        let fed = self.state();
        fed.resulting && which + 1 == fed.recorder.matches.len()
    }
    /// A key pressed in the window for the match.
    pub fn press(&self, key: Key) {
        self.let_on(|fed| fed.keys.push_back(key));
    }
    /// Where the match waits, the page it shows there, and how many such waits there have been.
    pub fn waits(&self) -> Option<(At, Vec<u8>, usize)> {
        let fed = self.state();
        // a key already pressed is on its way: the wait is over
        fed.waits
            .as_ref()
            .filter(|_| fed.keys.is_empty())
            .map(|(at, page)| (*at, page.clone(), fed.waited))
    }
    /// The polls in play at which the match is to wait.
    pub fn hold_when(&self, hold: Hold) {
        self.let_on(|fed| fed.hold = Some(hold));
    }
    fn let_on(&self, change: impl FnOnce(&mut Fed)) {
        change(&mut self.state());
        self.moved.notify_all();
    }
    /// How many matches have something to show.
    pub fn matches(&self) -> usize {
        let fed = self.state();
        fed.recorder
            .matches
            .iter()
            .filter(|m| !m.steps.is_empty())
            .count()
    }
    /// The clubs' kick-off of match `which`, once it has something to show.
    pub fn start(&self, which: usize) -> Option<MatchStart> {
        let fed = self.state();
        let shown = fed.recorder.matches.iter().filter(|m| !m.steps.is_empty());
        shown.map(|m| m.start.clone()).nth(which)
    }
}

/// The matches a playback shows: a week's, played out, or one being played.
#[derive(Debug, Clone)]
enum Matches {
    Done(Arc<Vec<Match>>),
    Live(Arc<Feed>),
}

/// [designed:T250] The matches of a week being shown, one after another.
#[derive(Debug, Clone)]
pub struct Playback {
    matches: Matches,
    /// The competition and the attendance of each match.
    pub labels: Vec<(Vec<u8>, i32)>,
    pub which: usize,
    pub at: usize,
    pub style: Style,
    /// The save's view byte as the display keys step it, 0 to 4 (`Style::VIEWS`).
    view: u8,
    /// The list of the match's events over the pitch or result, by its lowest event (from 1).
    events: Scroll,
    next_replacement: usize,
    replacement_until: Option<Instant>,
    /// The save the week started from.
    before: Option<Arc<World>>,
    pub shown: Shown,
    /// How many of the match's statistics screens have been passed.
    passed: usize,
    /// The result was asked for while the match was still being played.
    skipping: bool,
    leaving: bool,
    /// `R` was given in this match: it ends without its result screen.
    stopped: bool,
}

/// [confirmed: `0AB9:0B53`] the list of the match's events: the lowest one shown, from 1, while it is open.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scroll {
    pub newest: Option<usize>,
    /// The lowest `newest` shown since it was opened.
    pub least: usize,
}

impl Scroll {
    /// A key for `said` events told: Space opens the list on the newest, where there is one; while it
    /// is open every key is its own, Esc and Return closing it. The answer says whether the key was the list's.
    pub fn key(&mut self, key: Pressed, said: usize) -> bool {
        let Some(newest) = self.newest else {
            // without an event, Space does nothing
            self.newest = (key == Pressed::Space && said > 0).then_some(said);
            self.least = said;
            return key == Pressed::Space;
        };
        // [confirmed: the listing `0C59`-`0D4F`] a line or seventeen older unless the top row is blank, a line or
        // seventeen newer as far as the newest, Home to the oldest seventeen, End to the newest
        let top = newest < 17;
        self.newest = match key {
            Pressed::Up if !top => Some(newest - 1),
            Pressed::PageUp if !top => Some(newest.saturating_sub(17)),
            Pressed::Down => Some((newest + 1).min(said)),
            Pressed::PageDown => Some((newest + 17).min(said)),
            Pressed::Home => Some(said.min(17)),
            Pressed::End => Some(said),
            Pressed::Escape | Pressed::Enter => None,
            _ => Some(newest),
        };
        self.least = self.newest.map_or(self.least, |n| n.min(self.least));
        true
    }
}

/// What of a watched match is on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Play,
    /// The statistics screen of that number (`Match::statistics`), waiting for a key.
    Statistics(usize),
    /// [confirmed: F327, F635 §4, `E008`] the match over, the result row under the pitch, waiting for a key.
    Result,
}

/// [confirmed: F640] Read the selector's duty, players and focus from its cells.
/// [designed: T284] Lay out the squad and player information in a desktop panel.
pub(crate) fn selection_page(cells: &[u8]) -> Option<Page> {
    if cells.len() != 2 * CELLS {
        return None;
    }
    let at = |row: usize, column: usize| 2 * ((row - 1) * 80 + column - 1);
    let mut page = Page::default();
    let duty: Vec<_> = (62..=73).map(|col| cells[at(20, col)]).collect();
    page.print(2, 4, b"Select for", 0x0f);
    page.print(2, 15, &duty, 0x0b);
    page.print(4, 4, b"Starting eleven", 0x0b);
    page.print(4, 32, b"Player information", 0x0b);
    for (place, source_row) in (2..=12).enumerate() {
        let dest_row = place + 6;
        let selected = cells[at(source_row, 59) + 1] == 0x70;
        let name: Vec<_> = (62..=74).map(|col| cells[at(source_row, col)]).collect();
        let colour = if selected {
            0x70
        } else {
            cells[at(source_row, 62) + 1]
        };
        page.print(dest_row, 4, format!("{:2}.", place + 1).as_bytes(), colour);
        page.print(dest_row, 8, &name, colour);
        if selected {
            page.paint(dest_row, 4, 19, colour);
        }
    }
    for dest_row in 6..=22 {
        let source_row = dest_row - 3;
        let details: Vec<_> = (3..=48)
            .map(|column| cells[at(source_row, column)])
            .map(|glyph| {
                if (0xB0..=0xDF).contains(&glyph) {
                    b' '
                } else {
                    glyph
                }
            })
            .collect();
        page.print(dest_row, 32, &details, 0x07);
    }
    page.print(
        24,
        4,
        b"Enter: choose    Esc: keep    C: computer chooses    Ins: details",
        0x0b,
    );
    if !duty.windows(7).any(|word| word == b"CAPTAIN") {
        page.print(25, 4, b"Space: view pitch", 0x07);
    }
    Some(page)
}

impl Playback {
    pub fn new(matches: Arc<Vec<Match>>, labels: Vec<(Vec<u8>, i32)>) -> Option<Self> {
        (!matches.is_empty()).then(|| Self::of(Matches::Done(matches), labels))
    }
    /// What the matches take from the save the week starts from: the view byte and the calendar with its first legs.
    pub fn start_from(&mut self, before: &World) {
        self.start_view(
            before
                .save_bytes()
                .get(Region::Clubs46.offset() + 0x17)
                .copied()
                .unwrap_or(0),
        );
        self.before = Some(Arc::new(before.clone()));
    }
    /// [confirmed: F670] the view byte of the save the week starts from (`[DS:DCC0] + 0x17`). [designed: owner,
    /// 2026-11-08] 0, the shipped save's running figure, shows as numbers until a display key is pressed.
    pub fn start_view(&mut self, byte: u8) {
        self.view = byte.min(4);
        self.style = match self.view {
            0 => Style::Numbers,
            v => Style::VIEWS[usize::from(v)],
        };
    }
    /// [confirmed: listing `0AB9:7979`-`799B`, `DS:A338`] a display key: Down one view on, Up one back, round the five.
    pub fn turn_view(&mut self, down: bool) {
        self.view = (self.view + if down { 1 } else { 4 }) % 5;
        self.style = Style::VIEWS[usize::from(self.view)];
    }
    /// [designed: T253] A week still being played, once its match has something to show.
    pub fn live(feed: Arc<Feed>, labels: Vec<(Vec<u8>, i32)>) -> Option<Self> {
        (feed.matches() > 0).then(|| Self::of(Matches::Live(feed), labels))
    }
    fn of(matches: Matches, labels: Vec<(Vec<u8>, i32)>) -> Self {
        Self {
            matches,
            labels,
            which: 0,
            at: 0,
            style: Style::default(),
            view: 0,
            events: Scroll::default(),
            next_replacement: 0,
            replacement_until: None,
            before: None,
            shown: Shown::Play,
            passed: 0,
            skipping: false,
            leaving: false,
            stopped: false,
        }
    }
    /// `read` on the match on the screen.
    pub fn with<R>(&self, read: impl FnOnce(&Match) -> R) -> R {
        match &self.matches {
            Matches::Done(all) => read(&all[self.which]),
            Matches::Live(feed) => {
                let fed = feed.state();
                let mut shown = fed.recorder.matches.iter().filter(|m| !m.steps.is_empty());
                // a live playback is made only when a match has something to show, and matches are only added
                read(shown.nth(self.which).expect("the match on the screen"))
            }
        }
    }
    pub fn matches(&self) -> usize {
        match &self.matches {
            Matches::Done(all) => all.len(),
            Matches::Live(feed) => feed.matches(),
        }
    }
    /// [designed: T253] The match is being played and the week has not told its end: its keys go to the match.
    pub fn is_live(&self) -> bool {
        self.live_feed().is_some() && self.with(|m| m.end.is_none())
    }
    /// Where the live match waits for a key, once the window has shown it up to there.
    pub fn waits(&self) -> Option<(At, Vec<u8>, usize)> {
        if self.listing() || self.replacement_until.is_some() {
            return None;
        }
        let waits = self.live_feed()?.waits()?;
        (matches!(self.shown, Shown::Play | Shown::Result) && self.at >= self.last())
            .then_some(waits)
    }
    pub fn press(&mut self, key: Key) {
        // [confirmed: F672 §1] read at a poll in play only
        self.stopped |= matches!(key, Key::R | Key::SmallR)
            && self.shown == Shown::Play
            && self.waits().is_none_or(|w| w.0 == At::Play);
        if let Some(feed) = self.live_feed() {
            feed.press(key);
        }
    }
    /// The match played out: its result, or after `R` the statistics, the result screen not being entered.
    fn finish(&mut self) {
        self.at = self.last();
        self.shown = match self.full_time().filter(|_| self.stopped) {
            Some(number) => Shown::Statistics(number),
            None => Shown::Result,
        };
    }
    pub fn feed(&self) -> Option<Arc<Feed>> {
        self.live_feed().cloned()
    }
    fn live_feed(&self) -> Option<&Arc<Feed>> {
        match &self.matches {
            Matches::Done(_) => None,
            Matches::Live(feed) => Some(feed),
        }
    }
    /// The match has been told to its end.
    fn over(&self) -> bool {
        match &self.matches {
            Matches::Done(_) => true,
            Matches::Live(feed) => self.with(|m| m.end.is_some()) || feed.resulting(self.which),
        }
    }
    fn last(&self) -> usize {
        self.with(|m| m.steps.len() - 1)
    }
    /// The match is played out: its last pass is on the screen.
    pub fn ended(&self) -> bool {
        self.over() && self.at >= self.last()
    }
    /// The half time's screen still to come: its number and the step it follows.
    fn interval(&self) -> Option<(usize, usize)> {
        let over = self.over();
        self.with(|of| {
            let screen = of.statistics.get(self.passed)?;
            // the first screen is half time's when the match goes on after it, or has yet to
            let half = if over {
                screen.after < of.steps.len()
            } else {
                self.passed == 0
            };
            half.then(|| (self.passed, screen.after.saturating_sub(1)))
        })
    }
    /// The full time's screen, when the match told one.
    fn full_time(&self) -> Option<usize> {
        self.over().then(|| {
            self.with(|of| {
                of.statistics
                    .iter()
                    .rposition(|screen| screen.after >= of.steps.len())
            })
        })?
    }
    /// [confirmed: F389] Any key dismisses the original timed line without reaching play.
    pub(crate) fn dismiss_replacement(&mut self) -> bool {
        if self.replacement_until.take().is_none() {
            return false;
        }
        self.next_replacement += 1;
        true
    }

    /// `steps` further on, stopping at half time's screen and at the result.
    pub fn forward(&mut self, steps: usize) {
        // [confirmed: F634 §2, F378] The list holds the displayed frame until it is closed.
        if self.listing() {
            return;
        }
        if let Some(until) = self.replacement_until {
            if Instant::now() < until {
                return;
            }
            self.dismiss_replacement();
        }
        // the result screen was left: on to the statistics once the week has told them
        if self.shown == Shown::Result && self.leaving && !self.is_live() {
            self.leaving = false;
            self.leave();
        }
        if self.shown != Shown::Play {
            return;
        }
        if self.skipping {
            if self.over() {
                self.skipping = false;
                self.finish();
            }
            return;
        }
        let to = self.at.saturating_add(steps).min(self.last());
        let interval = self.interval();
        let next = self.live_feed().and_then(|_| {
            self.with(|of| {
                of.replacements
                    .get(self.next_replacement)
                    .map(|line| (line.after.saturating_sub(1), line.duration))
            })
        });
        if let Some((at, duration)) = next {
            if at <= interval.map_or(to, |(_, half)| to.min(half)) {
                self.at = self.at.max(at);
                self.replacement_until = Some(Instant::now() + duration);
                return;
            }
        }
        match interval {
            Some((number, at)) if to >= at => {
                (self.at, self.shown) = (at, Shown::Statistics(number));
            }
            _ => {
                self.at = to;
                if self.ended() {
                    self.finish();
                }
            }
        }
        if let Some(feed) = self.live_feed() {
            let want = self.at + steps + PASS;
            feed.let_on(|fed| fed.want = fed.want.max(want));
        }
    }
    /// A key: from play to the result, from the result to the full time's statistics, from half time's statistics back
    /// to play, and from the last screen of a match to the next; `false` when there is none.
    pub fn leave(&mut self) -> bool {
        match self.shown {
            Shown::Play => {
                if self.over() {
                    self.finish();
                } else if let Some(feed) = self.live_feed() {
                    feed.let_on(|fed| fed.free = true);
                    self.skipping = true;
                }
                return true;
            }
            Shown::Statistics(number) if Some(number) != self.full_time() => {
                self.passed = number + 1;
                self.shown = Shown::Play;
                if let Some(feed) = self.live_feed() {
                    feed.let_on(|fed| fed.half = true);
                }
                return true;
            }
            // the week is still at its result screen: nothing to go on to yet
            Shown::Result if self.is_live() && !self.skipping => return true,
            Shown::Result => {
                if let Some(number) = self.full_time() {
                    self.shown = Shown::Statistics(number);
                    return true;
                }
            }
            Shown::Statistics(_) => {}
        }
        if self.which + 1 >= self.matches() {
            return false;
        }
        (self.which, self.at, self.passed) = (self.which + 1, 0, 0);
        self.next_replacement = 0;
        self.replacement_until = None;
        self.stopped = false;
        self.shown = Shown::Play;
        true
    }
    /// [designed: T253] The key that leaves the result screen was given: the window goes on when the week has.
    pub fn leaving(&mut self) {
        self.leaving = true;
    }
    /// The screen as it stands, by the player's own `1-0.EXE`.
    pub fn page(&self, exe: &Exe, speed: u8) -> Option<Page> {
        if let Some((At::Selection, cells, number)) = self.waits() {
            let page = selection_page(&cells);
            self.live_feed()?.show_timed_wait(number);
            return page;
        }
        // [designed: T253] a screen of the original's own, as it wrote it
        if let Some((at @ (At::Screen | At::Order | At::Notice), cells, number)) = self.waits() {
            if cells.len() == 2 * CELLS {
                if at == At::Notice {
                    self.live_feed()?.show_timed_wait(number);
                }
                return Some(Page(cells.chunks(2).map(|c| (c[0], c[1])).collect()));
            }
        }
        let view = self.view(speed);
        if self.replacement_until.is_some() {
            return self.with(|of| {
                let line = of.replacements.get(self.next_replacement)?;
                let page = crate::match_view::draw(exe, &view)?;
                crate::match_view::replacement_notice(
                    exe,
                    page,
                    &line.incoming,
                    &line.outgoing,
                    line.colours,
                )
            });
        }
        if self.shown == Shown::Play && self.stopped {
            let board = self.with(|of| {
                let table = of.skipping_statistics.as_ref()?;
                if self.at < table.after.saturating_sub(1)
                    || of.shootout.is_some_and(|start| self.at >= start)
                {
                    return None;
                }
                crate::match_view::statistics(exe, &view, table, None, &of.start, None)
            });
            if board.is_some() {
                return board;
            }
        }
        match self.shown {
            Shown::Play | Shown::Result => {
                let page = if self.shown == Shown::Result {
                    crate::match_view::result(exe, &view)
                } else {
                    crate::match_view::draw(exe, &view)
                }?;
                let Some(newest) = self.events.newest else {
                    return Some(page);
                };
                self.with(|of| {
                    crate::match_view::events(
                        exe,
                        &view,
                        page,
                        &of.lines,
                        newest,
                        self.events.least,
                    )
                })
            }
            Shown::Statistics(number) => self.with(|of| {
                let table = of.statistics.get(number)?;
                // [confirmed: `0AB9:7D86`] the score kept at half time (`DS:D0C6`): every screen after the first
                // match's first has it, and the first itself when it is half time's
                let half = of.statistics.first();
                let half = half.filter(|_| of.statistics.len() > 1 || of.end.is_none());
                let leg = self
                    .before
                    .as_ref()
                    .and_then(|before| first_leg(before, of.start.sides[1].club));
                crate::match_view::statistics(
                    exe,
                    &view,
                    table,
                    half.map(|s| s.goals),
                    &of.start,
                    leg,
                )
            }),
        }
    }
    /// Whether the list of the match's events is open: its keys are the window's and bring no wait of the match.
    pub fn listing(&self) -> bool {
        self.events.newest.is_some()
    }
    /// [confirmed: F634 §2, `0AB9:E1AB`] Space opens the list during play or at the result. The list takes its own keys.
    pub fn events_key(&mut self, key: Pressed) -> bool {
        if !self.listing() && self.shown != Shown::Result {
            let pitch = self.shown == Shown::Play && !self.skipping;
            if key != Pressed::Space || !pitch || self.waits().is_some_and(|w| w.0 != At::Play) {
                return false;
            }
        }
        let said = self.with(|of| of.steps.get(self.at).map_or(0, |step| step.said));
        self.events.key(key, said)
    }
    pub fn view(&self, speed: u8) -> View {
        let (competition, attendance) = self
            .labels
            .get(self.which)
            .map_or((&[][..], 0), |(c, a)| (c.as_slice(), *a));
        View {
            style: self.style,
            ..self.with(|of| of.view(self.at, competition, attendance, speed))
        }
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
                    let (said, clock) = (last.lines.len(), last.pitch.clock);
                    if let Some(step) = last.steps.last_mut() {
                        (step.score, step.said, step.clock) = (end.score, said, clock);
                    }
                    last.end = Some(end);
                }
            }
            Moment::Seen(seen) => {
                let Some(current) = self.matches.last_mut().filter(|m| m.end.is_none()) else {
                    return;
                };
                match seen {
                    // the end of a pass: the players are drawn at their turns; the score is read here
                    Seen::Tick { score, .. } => current.scored(score),
                    Seen::Turn {
                        tick,
                        slot,
                        actor,
                        player,
                        ball,
                    } => current.turn(tick, slot, actor, &player, &ball),
                    Seen::Officials {
                        officials, mark, ..
                    } => current.officials(&officials, &mark),
                    Seen::Clock { clock, .. } => {
                        current.pitch.clock = Some(number(&clock["remaining"]) as u16);
                    }
                    Seen::Event {
                        code,
                        side,
                        player,
                        secondary,
                        ..
                    } => current.say(code, side, player, secondary),
                    Seen::Mark(mark)
                        if mark["kind"] == "statistics" && mark["team_menu"] != true =>
                    {
                        let board = Statistics::told(&mark, current.steps.len());
                        if board.without_prompt {
                            current.skipping_statistics = Some(board);
                        } else {
                            current.statistics.push(board);
                        }
                    }
                    Seen::Mark(mark) if mark["kind"] == "replacement_announcement" => {
                        current.replacement(&mark);
                    }
                    Seen::Mark(_) => {}
                }
            }
            Moment::Part(entry) => {
                let current = self.matches.last_mut().filter(|m| m.end.is_none());
                if let Some(current) = current.filter(|_| entry == Entry::ShootOut) {
                    current.shootout = Some(current.steps.len());
                    current.pitch.clear();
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
