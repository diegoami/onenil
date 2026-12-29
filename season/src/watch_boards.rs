//! [confirmed: F287, F380, F383, F635] The statistics pages of a match with Watch match off.
use crate::watch::{match_details, MatchStart, Seen};
use onenil_campaign::guest::GuestWorld;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortBoardKind {
    Interval,
    PenaltyNotice,
    Result,
}

pub struct ShortBoard {
    pub match_details: MatchStart,
    pub statistics: Seen,
    pub remaining: u16,
    /// The last penalty round and the attribute the original drew it in.
    pub shoot_out_round: Option<(u16, u8)>,
    pub half: Option<[u8; 2]>,
    /// Commentary in screen order. Each record has a template, side and the two surnames.
    pub commentary: Vec<(u8, u8, String, String)>,
}

struct Presentation {
    show: Box<dyn FnMut(ShortBoardKind, ShortBoard)>,
    result: Option<ShortBoard>,
    injury: Option<(ShortBoard, u16)>,
    shoot_out_round: Option<(u16, u8)>,
}

thread_local! {
    static PRESENTATION: RefCell<Option<Presentation>> = const { RefCell::new(None) };
}

struct Restore(Option<Presentation>);

impl Drop for Restore {
    fn drop(&mut self) {
        PRESENTATION.with(|p| *p.borrow_mut() = self.0.take());
    }
}

/// Show the short match's boards during this week. The callback may wait for a key.
pub fn short_boards<R>(
    show: impl FnMut(ShortBoardKind, ShortBoard) + 'static,
    run: impl FnOnce() -> R,
) -> R {
    let presentation = Presentation {
        show: Box::new(show),
        result: None,
        injury: None,
        shoot_out_round: None,
    };
    let _restore = Restore(PRESENTATION.with(|p| p.borrow_mut().replace(presentation)));
    run()
}

pub(crate) fn presenting() -> bool {
    PRESENTATION.with(|p| p.borrow().is_some())
}

/// [confirmed: F636 §5, `0AB9:846C`–`8480`] The original appends the penalty announcement and pauses on
/// the drawn score before zeroing it for the kicks. The board projects that event without writing the queue.
pub(crate) fn penalty_notice(world: &GuestWorld, ds: &[u8]) {
    if ds[0xD1CB] == 0 {
        return;
    }
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            let mut board = snapshot(world, ds);
            board
                .commentary
                .push((0x3D, 1, String::new(), String::new()));
            (p.show)(ShortBoardKind::PenaltyNotice, board);
        }
    });
}

/// Keep the final clock display sent by the existing shoot-out routine.
pub(crate) fn shoot_out_round(seen: &Seen) {
    let Seen::Mark(mark) = seen else { return };
    let (Some(round), Some(colour)) = (mark["value"].as_u64(), mark["shoot_out_colour"].as_u64())
    else {
        return;
    };
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            p.shoot_out_round = Some((round as u16, colour as u8));
        }
    });
}

pub(crate) fn interval(world: &GuestWorld, ds: &[u8]) {
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            (p.show)(ShortBoardKind::Interval, snapshot(world, ds));
        }
    });
}

pub(crate) fn keep_result(world: &GuestWorld, ds: &[u8]) {
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            let mut board = snapshot(world, ds);
            board.shoot_out_round = p.shoot_out_round.take();
            p.result = Some(board);
        }
    });
}

/// [confirmed: F635 §3] The substitution line is drawn over the short match's score
/// board. Keep the board for the key source at `6A7A` and read the notice's delay in seconds.
pub(crate) fn keep_injury_board(world: &GuestWorld, ds: &[u8], forced: bool) -> bool {
    PRESENTATION.with(|p| {
        let mut p = p.borrow_mut();
        let Some(p) = p.as_mut() else { return false };
        let at = 0x0B14 + 2 * usize::from(forced);
        let seconds = u16::from_le_bytes([ds[at], ds[at + 1]]);
        p.injury = Some((snapshot(world, ds), seconds));
        true
    })
}

/// Take the board underneath the original's substitution notice, inside its key source.
pub fn take_injury_board() -> Option<(ShortBoard, u16)> {
    PRESENTATION.with(|p| p.borrow_mut().as_mut()?.injury.take())
}

/// [confirmed: F624 §2.3] The statistics from the team menu's own key wait.
pub fn take_team_statistics(world: &GuestWorld) -> Option<ShortBoard> {
    let ds = onenil_engine::watched_compiled::native::take_team_statistics()?;
    Some(snapshot(world, &ds))
}

pub(crate) fn show_result() {
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            if let Some(board) = p.result.take() {
                (p.show)(ShortBoardKind::Result, board);
            }
        }
    });
}

fn snapshot(world: &GuestWorld, ds: &[u8]) -> ShortBoard {
    let word = |at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    // [confirmed: F638 §4, 09BD] The newest three records, or those before the first unused entry.
    let surname = |at| {
        let id = word(at);
        if id == 0 {
            String::new()
        } else {
            world.league().surname(id)
        }
    };
    let mut commentary = Vec::new();
    let mut index = usize::from(word(0x0380));
    for _ in 0..3 {
        if index == 0 {
            break;
        }
        let at = 0xA52A + 6 * index;
        if ds[at] == 0xFF {
            break;
        }
        commentary.push((ds[at], ds[at + 5], surname(at + 1), surname(at + 3)));
        index = if index == 1 { 0x6A4 } else { index - 1 };
    }
    commentary.reverse();
    ShortBoard {
        match_details: match_details(world, ds),
        statistics: onenil_engine::watched_compiled::native::statistics_seen(ds),
        remaining: word(0xD0AE),
        shoot_out_round: None,
        half: (ds[0xD0C7] != 0xFF).then(|| [ds[0xD0C6], ds[0xD0C7]]),
        commentary,
    }
}
