//! [designed: T174] A generated (compiled from the listing) routine run over the season machine's memory:
//! the data segment and the far blocks are placed in one flat image, their far pointer cells written, and
//! the result copied back. Only bytes placed here are known: a read of any other is an error, never a zero.
use super::{compiled::Cpu, match_graph};
use crate::{Draw, Engine};
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

/// [designed: T252] The stop of a run nobody answers, at a line-up the team screen refuses.
pub const REFUSED_UNATTENDED: &str =
    "the team screen waits for a key: the line-up is refused (no goalkeeper, say)";

/// [designed: T249] What a run shows while it runs. Every value is read without changing anything.
/// [designed: T704] One of the human side's twenty places as the team screen shows it: the player's id (0 for an empty
/// place), fitness `p15[8]`, status bits `p15[0x0B]` and position `p8[6]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquadPlace {
    pub id: u16,
    pub fitness: u8,
    pub status: u8,
    pub position: u8,
}

static SCREEN_SQUAD: Mutex<Vec<SquadPlace>> = Mutex::new(Vec::new());

/// [designed: T704] The squad at the latest wait of a team screen that had a key source, for a player of scripted keys
/// on another thread than the week's (one game at a time). Empty before the first.
pub fn screen_squad() -> Vec<SquadPlace> {
    SCREEN_SQUAD
        .lock()
        .map_or_else(|_| Vec::new(), |s| s.clone())
}

pub(super) fn see_squad(squad: Vec<SquadPlace>) {
    if let Ok(mut seen) = SCREEN_SQUAD.lock() {
        *seen = squad;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Seen {
    /// The end of one tick (`0AB9:7B79`): the 22 scene records, the ball, the actor and the clock cells
    /// (`watched_match`'s snapshot), and the live goals `DS:D0C4`, `D0C5`.
    Tick {
        tick: usize,
        snapshot: serde_json::Value,
        score: [u8; 2],
    },
    /// [confirmed: archaeology F638 §7] One player's turn is over (the key read `0AB9:78B7`, where the original has drawn
    /// him and the ball): his slot 1 to 22, the slot on the ball (`DS:D09F`), his record (`DS:CCEF + 25 slot`) and the
    /// ball's (`DS:CF46`).
    Turn {
        tick: usize,
        slot: u8,
        actor: u8,
        player: [u8; 25],
        ball: [u8; 15],
    },
    /// [confirmed: F638 §6.4] An official or a mark was drawn or put away (`1998:087B`, `09A3`, `093F`): the two
    /// linesmen's and the referee's records (`DS:CF2E`, `CF35`, `CF3C`) and the mark's (`CF56`: a card or a flag, by its
    /// character). Told when one of them has changed.
    Officials {
        tick: usize,
        officials: [[u8; 7]; 3],
        mark: [u8; 7],
    },
    /// The clock as the driver has it after the tick (`0AB9:7C94`).
    Clock {
        tick: usize,
        clock: serde_json::Value,
    },
    /// A record appended to the event queue (`0AB9:0F94`): the players are ids, 0 for none.
    Event {
        tick: usize,
        code: u8,
        side: u8,
        player: u16,
        secondary: u16,
        minute: u16,
    },
    /// A presentation boundary the screen shows or waits at: a delay, a name, the statistics, an announcement.
    Mark(serde_json::Value),
}

/// [confirmed: archaeology F634 §2] A key of the human during play. Every key not named here is read and ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Esc,
    Return,
    Up,
    Down,
    Left,
    Right,
    Space,
    F9,
    F10,
    R,
    /// `T` and the navigation keys of the team screen and its lists.
    T,
    Home,
    End,
    PageUp,
    PageDown,
    /// The letters the squad and player screens read, and `Y` and `N` of a question. All but `r` are upper-cased before
    /// they are compared (`26C9:1986`).
    C,
    F,
    H,
    N,
    S,
    U,
    Y,
    /// `r`, the other way round the positions from `R` (`CE64`, `CE8F`).
    SmallR,
    /// The INS key, the players' change of information (`D833`).
    Ins,
    /// `P` of the result screen: print the commentary.
    P,
}

impl Key {
    /// The code the original's handler leaves for the key (F634 §2).
    pub(super) fn code(self) -> u16 {
        match self {
            Key::Esc => 1,
            Key::Return => 2,
            Key::Up => 5,
            Key::Down => 6,
            Key::Left => 7,
            Key::Right => 8,
            Key::Home => 9,
            Key::End => 10,
            Key::PageUp => 11,
            Key::PageDown => 12,
            Key::Space => 0x20,
            Key::R => 0x52,
            Key::T => 0x54,
            Key::F9 => 0xD1,
            Key::F10 => 0xD2,
            Key::C => 0x63,
            Key::F => 0x66,
            Key::H => 0x68,
            Key::N => 0x6E,
            Key::S => 0x73,
            Key::U => 0x75,
            Key::Y => 0x79,
            Key::SmallR => 0x72,
            Key::Ins => 0x0D,
            Key::P => 0x70,
        }
    }
}

/// [confirmed: F634 §1] A key point: the poll of `0AB9:7916` that ends one player's turn, 22 a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Poll {
    pub tick: usize,
    /// The minutes left, `DS:D0AE`.
    pub remaining: u16,
    /// The live goals `DS:D0C4`, `D0C5`.
    pub score: [u8; 2],
    pub at: At,
    /// [confirmed: F499, `0AB9:6AF5`] The argument to `19A6` for the substitution notice.
    pub notice_seconds: Option<u16>,
}

/// Where the key is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// The poll in play (`0AB9:7916`); no key goes on.
    Play,
    /// The team screen waits (`0AB9:D5D6` and its lists): it needs a key.
    Screen,
    /// The captain or taker selector (`0AB9:B6BD`). No key before its delay expires keeps the incumbent.
    Selection,
    /// The timed notice of an offered substitution (`0AB9:6A7A`); no key lets it pass.
    Notice,
    /// The kick order before a shoot-out waits (`0AB9:7EF0`); no key answers Return, the next of the list (O9).
    Order,
    /// Half time, before the team screen `D5D6(0)`: any key opens it, no key leaves it as it is (O10).
    Interval,
    /// Before kick-off, before the team screen `D5D6(1)`: any key opens it, no key is the week without it (O8, O10).
    PreMatch,
    /// The result screen of a watched match waits (`0AB9:E1BF`); Return opens the team screen, Space the events, any
    /// other key, and no key, leaves it.
    Result,
}

/// [designed: T252] Asked at every key point, with the text page the player sees (80 x 25 cells of a character and an
/// attribute byte; nothing in play); `None` is no key. It may block: the match waits.
pub type Keys = Arc<Mutex<dyn FnMut(Poll, &[u8]) -> Option<Key> + Send>>;

/// [confirmed: archaeology F383, F635 §4] What `1998:045C` reads of the data segment `ds` for its screen, added to
/// `mark`: per side nine numbers (`DS:D0D2 + 10 k`), the two words of the possession and territory bars (`DS:D1C0`,
/// `D1C4`), the man of the match (`DS:D142`), the scorer lines (`DS:D0E3 + 33 k + 3 m`: player and minute byte) and
/// the skip flag `DS:D075`. Reads only.
pub fn statistics(ds: &[u8], mark: &mut serde_json::Value) {
    let word = |at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    let sides = [0, 1];
    mark["numbers"] = serde_json::json!(sides.map(|k| &ds[0xD0D2 + 10 * k..0xD0D2 + 10 * k + 9]));
    mark["possession"] = serde_json::json!([word(0xD1C0), word(0xD1C2)]);
    mark["territory"] = serde_json::json!([word(0xD1C4), word(0xD1C6)]);
    mark["man_of_match"] = serde_json::json!(word(0xD142));
    mark["scorers"] = serde_json::json!(sides.map(|k| {
        (1..=11)
            .map(|m| 0xD0E3 + 33 * k + 3 * m)
            .filter(|&at| word(at) != 0)
            .map(|at| [word(at), u16::from(ds[at + 2])])
            .collect::<Vec<_>>()
    }));
    mark["skipped"] = serde_json::json!(ds[0xD075] != 0);
}

/// [designed: T252] The statistics the season's own code shows (half time, full time), as the mark the engine's
/// `045C` gives.
pub fn statistics_seen(ds: &[u8]) -> Seen {
    let mut mark = serde_json::json!({
        "site": "1998:045C",
        "kind": "statistics",
        "live_goals": [ds[0xD0C4], ds[0xD0C5]],
        "elapsed": u16::from_le_bytes([ds[0xD0B2], ds[0xD0B3]]),
    });
    statistics(ds, &mut mark);
    Seen::Mark(mark)
}

thread_local! {
    static TEAM_STATISTICS: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// The statistics snapshot only inside the team menu's own key source.
pub fn take_team_statistics() -> Option<Vec<u8>> {
    TEAM_STATISTICS.with(|statistics| statistics.borrow_mut().take())
}

pub(super) fn with_team_statistics<R>(snapshot: Vec<u8>, wait: impl FnOnce() -> R) -> R {
    let previous = TEAM_STATISTICS.with(|statistics| statistics.borrow_mut().replace(snapshot));
    let answer = wait();
    TEAM_STATISTICS.with(|statistics| *statistics.borrow_mut() = previous);
    answer
}

/// [designed: T249] Called during a run, in the run's own order: it may block (the run waits for it).
pub type Observer = Arc<Mutex<dyn FnMut(Seen) + Send>>;

/// The flat image: the data segment at 0, the blocks from `BASE`, the screen pages, the stack at `B0000`.
const LEN: usize = 0x110000;
const BASE: usize = 0x10000;
const PAGES: [usize; 5] = [0x90000, 0x91000, 0x92000, 0x93000, 0xB8000];
/// `(far pointer cell, screen page)`: the screen and video pointers the start writes.
const SCREENS: [(usize, usize); 8] = [
    (0xD08A, 0x90000),
    (0xD08E, 0x91000),
    (0xD092, 0x92000),
    (0xD096, 0x93000),
    (0xD09A, 0xB8000),
    (0xDD58, 0x90000),
    (0xDD5C, 0x91000),
    (0xDD60, 0x93000),
];
const DS_LEN: usize = 0x10000;
pub(super) const CODE_BASE: u16 = 0xD79C;
/// [confirmed: F236, F419] `DS:F872`, the video state the start writes (`24BC:19ED`), read by the text output: it
/// changes what is drawn, not what is computed (tried by hand with 0 and with 1: a shoot-out's draws and saved image
/// are the same; no test holds this).
const VIDEO_STATE: usize = 0xF872;

/// One far block of the machine.
pub struct Block {
    /// The offset in the data segment of the block's far pointer cell.
    pub slot: u16,
    pub bytes: Vec<u8>,
}

/// The routines this entry runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Routine {
    /// `0AB9:DBC6`: the extra event of a match step (F361); near, `ret 2`.
    ExtraEvent,
    /// `0AB9:7C3F` (F364): one half of the watched match, to its end.
    Half,
    /// `0AB9:7C3F` called for the second half (`7E6E`): [confirmed: archaeology T709, the run of new game 93] everything
    /// on the stack lies 6 bytes lower than in the first.
    SecondHalf,
    /// `0AB9:7E73` and `7EBE` (F276): the two halves of extra time.
    ExtraFirst,
    ExtraSecond,
    /// `0AB9:8434` (F276): the penalty shoot-out; near, no argument.
    ShootOut,
    /// `0AB9:7CD4` (F273), `7D53` (F279) and `B42E` (F326): the end of a watched match.
    Slot,
    Pause,
    /// `0AB9:B42E` (F326 item 5): the best player of the match.
    Best,
    /// [designed: T252] `0AB9:D5D6(0)`, the team screen of half time (`7E4C`), its keys the human's.
    TeamScreen,
    /// [designed: T252] `0AB9:D5D6(1)`, the team screen before kick-off (`E300`), its keys the human's.
    PreMatch,
    /// [designed: T252] `0AB9:D5D6(1)` from the result screen (`E1E5`), its keys the human's.
    ResultScreen,
    /// [confirmed: F636 §1] `0AB9:6A7A`, the substitution notice at `6BB4`.
    InjuryNotice {
        forced: bool,
        side: u8,
    },
    /// [confirmed: F636 §1] `0AB9:D5D6(1)`, the team screen at `6BC6`.
    InjuryScreen,
    /// [confirmed: F276, listing `7EA4`, `7ECF`] `0AB9:D5D6(1)` at the start of an extra-time half.
    ExtraTeam {
        first: bool,
    },
}

/// What a run cannot know and the machine must say.
pub struct Cells<'a> {
    /// [designed: owner, 2026-12-19, rule 17] The code segments of the player's own executable (its load image up to the
    /// data segment): the routines read their text constants from them.
    pub code: &'a [u8],
    /// Data segment ranges `(from, to)` that nothing in the machine holds.
    pub unknown: &'a [(usize, usize)],
    /// [designed: F544] The paragraph the program is taken to be loaded at: a segment `1AE2`'s unset word holds is
    /// this plus the listing's own segment.
    pub load_base: u16,
    /// `(block slot, offset)` of the byte the pointer `DS:D0C0` names.
    pub mode: (u16, usize),
}

/// The bytes of the screen pages as `ds` carries them, after the data segment.
pub const SCREENS_LEN: usize = PAGES.len() * PAGE_LEN;
const PAGE_LEN: usize = 4000;

/// [confirmed: archaeology F638 §1, the call at `0AB9:E2D9`] The pitch is drawn anew at a match's start (`DA41`): the
/// next run starts on a fresh page, without the players the last match left. See [`carries_pages`].
pub fn fresh_pitch(ds: &mut [u8]) {
    if ds.len() >= DS_LEN + SCREENS_LEN {
        ds[DS_LEN + 1] = 0; // a drawn page's first attribute is not 0
    }
}

/// [confirmed: the listing `0AB9:7E12`-`7E21`] At half time the pitch's page `[DS:DD58]` is copied to `[DS:DD60]`, which
/// the team screen `D5D6(0)` copies back over the pitch as it is left (`D8DD`-`D8F3`).
pub fn save_pitch(ds: &mut [u8]) {
    if ds.len() >= DS_LEN + SCREENS_LEN {
        ds.copy_within(DS_LEN..DS_LEN + PAGE_LEN, DS_LEN + 3 * PAGE_LEN);
    }
}

/// Whether the run takes the screen pages `ds` carries, or starts on a fresh pitch.
///
/// [confirmed: archaeology F638 §1, `0AB9:DA41`] a shoot-out (`8434`) draws the pitch again, and [confirmed: F278 item 5,
/// `0AB9:6F98`] a step is refused by the character standing in the cell: the players the extra time left on the page
/// must be gone. [designed] The stored screens are not drawn here, so the fresh pitch is the blank page the match also
/// starts on.
fn carries_pages(routine: Routine, ds: &[u8]) -> bool {
    ds.len() >= DS_LEN + SCREENS_LEN && ds[DS_LEN + 1] != 0 && routine != Routine::ShootOut
}

/// A run's draws, or why it stopped (`blocks` and `ds` are then left as they were).
///
/// `ds` is the data segment; where it is followed by `SCREENS_LEN` more bytes, those are the screen pages,
/// carried from one run to the next: the original keeps its drawn pitch in them and the match reads it.
pub fn run(
    routine: Routine,
    ds: &mut [u8],
    blocks: &mut [Block],
    cells: &Cells<'_>,
) -> Result<Vec<Draw>, String> {
    run_observed(routine, ds, blocks, cells, None, None)
}

/// [designed: T249, T252] [`run`] with an observer, which changes no draw and no byte, and with the human's keys.
pub fn run_observed(
    routine: Routine,
    ds: &mut [u8],
    blocks: &mut [Block],
    cells: &Cells<'_>,
    observer: Option<Observer>,
    keys: Option<Keys>,
) -> Result<Vec<Draw>, String> {
    let mut image = vec![0u8; LEN];
    let mut known = vec![false; LEN];
    image[..DS_LEN].copy_from_slice(&ds[..DS_LEN]);
    known[..DS_LEN].fill(true);
    for &(from, to) in cells.unknown {
        known[from..to].fill(false);
    }
    let mut at = BASE;
    let mut places = Vec::with_capacity(blocks.len());
    for b in blocks.iter() {
        if at + b.bytes.len() > PAGES[0] {
            return Err("the blocks do not fit below the screen pages".into());
        }
        image[at..at + b.bytes.len()].copy_from_slice(&b.bytes);
        known[at..at + b.bytes.len()].fill(true);
        places.push(at);
        at = (at + b.bytes.len() + 15) & !15;
    }
    // [designed: T207] a page not carried yet is a blank text screen
    let carried = carries_pages(routine, ds);
    for (k, page) in PAGES.into_iter().enumerate() {
        if carried {
            let from = DS_LEN + k * PAGE_LEN;
            image[page..page + PAGE_LEN].copy_from_slice(&ds[from..from + PAGE_LEN]);
        } else {
            for i in 0..PAGE_LEN / 2 {
                image[page + 2 * i] = b' ';
                image[page + 2 * i + 1] = 7;
            }
            image[page + 0x90E] = 9;
        }
        known[page..page + PAGE_LEN].fill(true);
    }
    // a segment of the listing lives at `code_base + segment`
    let code_at = 16 * usize::from(CODE_BASE);
    if code_at + cells.code.len() > LEN {
        return Err("the code segments do not fit".into());
    }
    image[code_at..code_at + cells.code.len()].copy_from_slice(cells.code);
    known[code_at..code_at + cells.code.len()].fill(true);
    // the cells this entry writes: the machine's own bytes come back afterwards
    let mut injected: Vec<(usize, usize)> = Vec::new();
    let mut put = |off: usize, v: &[u8]| {
        image[off..off + v.len()].copy_from_slice(v);
        known[off..off + v.len()].fill(true);
        injected.push((off, v.len()));
    };
    let far = |a: usize| {
        let mut v = [0u8; 4];
        v[..2].copy_from_slice(&((a & 15) as u16).to_le_bytes());
        v[2..].copy_from_slice(&((a >> 4) as u16).to_le_bytes());
        v
    };
    for (b, &a) in blocks.iter().zip(&places) {
        put(usize::from(b.slot), &far(a));
    }
    for (slot, page) in SCREENS {
        put(slot, &far(page));
    }
    let mode = blocks
        .iter()
        .position(|b| b.slot == cells.mode.0)
        .map(|i| places[i] + cells.mode.1)
        .ok_or("no block holds the mode byte")?;
    put(0xD0C0, &far(mode));
    // `DS:DE84`: the pointer to the seed word `DS:A51C`
    put(0xDE84, &[0x1C, 0xA5, 0, 0]);
    // no key pending and no mouse
    for off in [0xDD64, 0xDE8C, 0xDE8E] {
        put(off, &[0, 0]);
    }
    put(0xF91F, &[0]);
    // [designed] the runtime's screen state the start writes (F403: `24BC:19ED`, `1EEE`), read by the shoot-out's text
    // output; both 0 and 1 were tried on a shoot-out: the same draws and saved image
    for off in [VIDEO_STATE, 0xDE1E, 0xDE20, 0xE0DC, 0xE0DE, 0xDE82] {
        put(off, &[0, 0]);
    }
    // [confirmed: F261 item 4, F289] `DS:A52A` is the processor flag of the runtime's long multiply: both
    // its paths give the same low 32 bits, so its value does not matter
    put(0xA52A, &[0]);

    let engine = Engine {
        image: image.into_boxed_slice().into(),
    };
    let mut c = Cpu::new(engine);
    c.known = known;
    c.flat_memory = true;
    c.inner_sites = true;
    c.load_base = cells.load_base;
    c.code_base = CODE_BASE;
    c.r[9] = c.code_base.wrapping_add(0x0AB9);
    c.r[11] = 0;
    c.r[10] = 0xB000;
    // [derived: F544, T709] the stack stands where the original's does in archaeology's harness, so that an address in it
    // that is left unset and read is the original's: `41A7` then finds 3E60h of itself
    // [derived: archaeology T268] against the first half's, `SP` at `7C3F`'s entry is 6 lower in the second half and 4
    // higher in both halves of extra time (measured with Watch off; a watched extra time was not run). Extra time enters
    // here at `7E73`/`7EBE`, whose own frame puts `7C3F` 4 below the first half's, so its base is 8 higher
    let base: u16 = match routine {
        Routine::SecondHalf => 0x3EA4 - 6,
        Routine::ExtraFirst | Routine::ExtraSecond => 0x3EA4 + 8,
        _ => 0x3EA4,
    };
    c.r[5] = base + 12;
    c.r[4] = base;
    c.stack_bounds = Some((0xB0000 + usize::from(base) - 0x1000, 0xB3EC4));
    c.watch_trace = Some(vec![]);
    c.track_events = observer.is_some();
    c.observer = observer;
    c.keys = keys;
    let result = match routine {
        Routine::ExtraEvent => c
            .push(0)
            .and_then(|()| c.invoke(match_graph::p_0ab9_dbc6, false, 0x0AB9, 0xDBC6, 0xDFEC)),
        Routine::Half | Routine::SecondHalf => {
            c.invoke(match_graph::p_0ab9_7c3f, false, 0x0AB9, 0x7C3F, 0x7E69)
        }
        // `E008`'s calls; the return address is the listing's next instruction
        Routine::ExtraFirst => c.invoke(match_graph::p_0ab9_7e73, false, 0x0AB9, 0x7E73, 0xE0B6),
        Routine::ExtraSecond => c.invoke(match_graph::p_0ab9_7ebe, false, 0x0AB9, 0x7EBE, 0xE0B9),
        Routine::ShootOut => c.invoke(match_graph::p_0ab9_8434, false, 0x0AB9, 0x8434, 0xE101),
        Routine::Slot => c.invoke(match_graph::p_0ab9_7cd4, false, 0x0AB9, 0x7CD4, 0xE1A5),
        Routine::Pause => c.invoke(match_graph::p_0ab9_7d53, false, 0x0AB9, 0x7D53, 0xE1A8),
        Routine::Best => c.invoke(match_graph::p_0ab9_b42e, false, 0x0AB9, 0xB42E, 0xE1AB),
        Routine::TeamScreen => {
            c.in_screen = true;
            c.push(0).and_then(|()| {
                c.invoke(
                    super::action_graph::p_0ab9_d5d6,
                    false,
                    0x0AB9,
                    0xD5D6,
                    0x7E4F,
                )
            })
        }
        Routine::PreMatch => {
            c.in_screen = true;
            c.push(1).and_then(|()| {
                c.invoke(
                    super::action_graph::p_0ab9_d5d6,
                    false,
                    0x0AB9,
                    0xD5D6,
                    0xE303,
                )
            })
        }
        Routine::ResultScreen => {
            c.in_screen = true;
            c.push(1).and_then(|()| {
                c.invoke(
                    super::action_graph::p_0ab9_d5d6,
                    false,
                    0x0AB9,
                    0xD5D6,
                    0xE1E8,
                )
            })
        }
        Routine::InjuryNotice { forced, side } => c
            .push(u16::from(forced))
            .and_then(|()| c.push(u16::from(side)))
            .and_then(|()| {
                c.invoke(
                    super::action_graph::p_0ab9_6a7a,
                    false,
                    0x0AB9,
                    0x6A7A,
                    0x6BB7,
                )
            }),
        Routine::ExtraTeam { first } => {
            c.in_screen = true;
            c.push(1).and_then(|()| {
                c.invoke(
                    super::action_graph::p_0ab9_d5d6,
                    false,
                    0x0AB9,
                    0xD5D6,
                    if first { 0x7EA7 } else { 0x7ED2 },
                )
            })
        }
        Routine::InjuryScreen => c.push(1).and_then(|()| {
            c.invoke(
                super::action_graph::p_0ab9_d5d6,
                false,
                0x0AB9,
                0xD5D6,
                0x6BC9,
            )
        }),
    };
    c.see_marks();
    if let Err(e) = result {
        return Err(match c.missing.get() {
            Some(m) => format!("{e}; unknown byte {:05X}", m.address),
            None => e,
        });
    }
    if c.observer.is_some() && routine == Routine::SecondHalf {
        let _ = c.see_extra_time_boundary("SecondHalf", "after");
    }
    let keep: Vec<(usize, Vec<u8>)> = injected
        .iter()
        .map(|&(o, n)| (o, ds[o..o + n].to_vec()))
        .collect();
    ds[..DS_LEN].copy_from_slice(&c.e.image[0..DS_LEN]);
    for (o, v) in keep {
        ds[o..o + v.len()].copy_from_slice(&v);
    }
    if ds.len() >= DS_LEN + SCREENS_LEN {
        for (k, page) in PAGES.into_iter().enumerate() {
            let to = DS_LEN + k * PAGE_LEN;
            ds[to..to + PAGE_LEN].copy_from_slice(&c.e.image[page..page + PAGE_LEN]);
        }
    }
    for (b, &a) in blocks.iter_mut().zip(&places) {
        let n = b.bytes.len();
        b.bytes.copy_from_slice(&c.e.image[a..a + n]);
    }
    Ok(std::mem::take(&mut c.draws))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shoot-out starts on a fresh pitch; every other routine keeps the one the match has drawn.
    #[test]
    fn a_shoot_out_does_not_keep_the_drawn_players() {
        let mut ds = vec![0u8; DS_LEN + SCREENS_LEN];
        ds[DS_LEN + 1] = 7; // a drawn page's first attribute
        for routine in [Routine::Half, Routine::ExtraFirst, Routine::ExtraSecond] {
            assert!(carries_pages(routine, &ds), "{routine:?}");
        }
        assert!(!carries_pages(Routine::ShootOut, &ds));
        fresh_pitch(&mut ds); // a new match
        assert!(!carries_pages(Routine::Half, &ds));
    }
}
