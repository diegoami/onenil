//! [confirmed: F287, F380, F383, F635] The statistics pages of a match with Watch match off.
use crate::watch::{match_details, MatchStart, Seen};
use onenil_campaign::guest::GuestWorld;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortBoardKind {
    Interval,
    Result,
}

pub struct ShortBoard {
    pub kind: ShortBoardKind,
    pub match_details: MatchStart,
    pub statistics: Seen,
    pub remaining: u16,
    pub half: Option<[u8; 2]>,
    /// Commentary in screen order. Each record has a template, side and the two surnames.
    pub commentary: Vec<(u8, u8, String, String)>,
}

struct Presentation {
    show: Box<dyn FnMut(ShortBoard)>,
    result: Option<ShortBoard>,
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
pub fn short_boards<R>(show: impl FnMut(ShortBoard) + 'static, run: impl FnOnce() -> R) -> R {
    let presentation = Presentation {
        show: Box::new(show),
        result: None,
    };
    let _restore = Restore(PRESENTATION.with(|p| p.borrow_mut().replace(presentation)));
    run()
}

pub(crate) fn interval(world: &GuestWorld, ds: &[u8]) {
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            (p.show)(snapshot(world, ds, ShortBoardKind::Interval));
        }
    });
}

pub(crate) fn keep_result(world: &GuestWorld, ds: &[u8]) {
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            p.result = Some(snapshot(world, ds, ShortBoardKind::Result));
        }
    });
}

pub(crate) fn show_result() {
    PRESENTATION.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            if let Some(board) = p.result.take() {
                (p.show)(board);
            }
        }
    });
}

fn snapshot(world: &GuestWorld, ds: &[u8], kind: ShortBoardKind) -> ShortBoard {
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
        kind,
        match_details: match_details(world, ds),
        statistics: onenil_engine::watched_compiled::native::statistics_seen(ds),
        remaining: word(0xD0AE),
        half: (ds[0xD0C7] != 0xFF).then(|| [ds[0xD0C6], ds[0xD0C7]]),
        commentary,
    }
}
