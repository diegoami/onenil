//! [designed:T261] For a window test that plays a week it is not about: the answers to the week's boards, notices and
//! pages, and the limit no wait may pass.
//! Each test program takes what it needs of this module, so what one leaves unused is no warning.
#![allow(dead_code)]
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use std::time::{Duration, Instant};

/// [confirmed: F635] With Watch off a match shows its boards and its notices, and each takes a key; the week's own pages
/// take one too (`week_page`). False for every other screen, the team screen and a question among them: those the test
/// answers itself.
pub fn answer_week_screen(app: &mut Application) -> bool {
    let key = match app.controller.screen {
        Screen::MatchBoard => Key::Space,
        Screen::MatchNotice => Key::Escape,
        Screen::Promoted | Screen::Relegated => Key::Space,
        _ if app.controller.week_page.is_some() => Key::Escape,
        _ => return false,
    };
    app.key(key);
    true
}

/// The time a week has to end in.
pub struct Limit(Instant);

impl Limit {
    pub fn new() -> Self {
        Limit(Instant::now() + Duration::from_secs(120))
    }

    /// Fails by the name of the screen the week waits on, once its time is up.
    pub fn check(&self, app: &Application) {
        assert!(
            Instant::now() < self.0,
            "the week does not end: it waits on {:?}, asked {:?}; {}",
            app.controller.screen,
            app.controller.asked.as_ref().map(|d| &d.asked.question),
            app.controller.message
        );
    }
}
