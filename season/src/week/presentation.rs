//! [designed: T264] Read-only points where the week can wait for its window to show a page.
use onenil_campaign::guest::GuestWorld;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Results { week: u8, class: u8 },
    Draw { kind: u8 },
    Friendly { week: u8, home: u8, away: u8 },
    TransferNews,
    Honours { club: u8, award: Honour },
    SeasonMovement { movement: Movement, clubs: [u8; 42] },
}

/// [confirmed: F179 §4] The two lists shown after assigning the new divisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Promoted,
    Relegated,
}

/// [confirmed: F487 §2] The three lines `6F7F` can pass to the congratulations page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Honour {
    Cup { kind: u8, week: u8 },
    Division { level: u8 },
    Promotion,
}

type Presenter = Rc<dyn Fn(Page, &GuestWorld)>;

thread_local! {
    static PRESENTER: RefCell<Option<Presenter>> = const { RefCell::new(None) };
}

struct Restore(Option<Presenter>);

impl Drop for Restore {
    fn drop(&mut self) {
        PRESENTER.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}

/// Present each page as `run` reaches it on this thread. Without a presenter the week proceeds immediately.
pub fn with<R>(present: impl Fn(Page, &GuestWorld) + 'static, run: impl FnOnce() -> R) -> R {
    let _restore = Restore(PRESENTER.with(|slot| slot.replace(Some(Rc::new(present)))));
    run()
}

pub(crate) fn enabled() -> bool {
    PRESENTER.with(|slot| slot.borrow().is_some())
}

pub(crate) fn show(page: Page, world: &GuestWorld) {
    if let Some(present) = PRESENTER.with(|slot| slot.borrow().clone()) {
        present(page, world);
    }
}
