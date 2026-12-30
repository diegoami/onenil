//! [designed: T169] The season crate: the week of One-Nil 96 (`01EF:4D08`) as a pipeline of named
//! steps over the guest world (`onenil_campaign::guest`). Each later port task owns one stub file
//! under `week/`, `season_end/` or `transfers.rs`, so the ports never edit a shared module list.
pub mod machine;
pub mod menu;
pub mod new_game;
pub mod season_end;
pub mod transfers;
mod watch_boards;
pub mod week;

pub use watch::{
    keys, watch, Key, KeyPoint, MatchEnd, MatchGoal, MatchPlayer, MatchSide, MatchStart, Moment,
};

pub use week::advance;

/// The game RNG (T167, `engine/src/rng.rs`).
pub use onenil_engine::rng::GameRng;

/// [confirmed: F167, F175; `docs/season/T167.md`] The game RNG of a guest world: the seed is the
/// 2-byte save block `[DS:DE84]` (`Region::Seed`), drawn through `GuestWorld::image_mut()`.
pub fn guest_rng() -> GameRng {
    GameRng::at(onenil_campaign::guest::Region::Seed.offset())
}

/// [designed] The human's declared choices for a week: Watch match, team policy and the answers
/// to questions. Empty until the ports that read them land.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inputs {
    pub watch_match: bool,
    pub answers: Vec<u8>,
}

/// [designed: T292] The substitution rules a season is played with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SubstitutionRules {
    #[default]
    Original,
    Expanded,
}

/// A routine the pipeline reaches that is not ported yet, by its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unported(pub &'static str);

/// [designed: T200] A line of the week's transfer news (`06E8:346F`): output only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferNews {
    pub player: u16,
    pub seller: u8,
    pub buyer: u8,
    /// The attribute of the player's initial and name (`1B55:724A`), as he stood when the line was drawn.
    pub colour: u8,
}

/// What a week did: the new week byte, the steps that ran and what its screens show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeekReport {
    pub week: u8,
    pub steps_run: Vec<u8>,
    /// [confirmed: F240] the seasonal game `1B55:7991` wrote (the 28 blocks), when the season ended in this week and its
    /// question was answered yes; the file's name is [`season_end::history::seasonal_name`]'s.
    pub seasonal: Option<Vec<u8>>,
    /// The transfers, in the order the original draws them.
    pub news: Vec<TransferNews>,
    /// [designed: T201] A cup week's screens (`01EF:4ACD`): the game as it stood when the week handler drew them, before
    /// the next round's draw (`4A8F`). Output only.
    pub cup_draw: Option<CupScreens>,
    /// [designed: T201] The rounds drawn after those screens, each with its own page. Output only.
    pub drawn: Option<DrawnRounds>,
}

/// [confirmed: F186 item 1, F198 item 2] the cups (kinds 3, 4, 6, 7, 8) whose next round was drawn in the week, each shown
/// by `1B31(kind, 1)` with `DS:02D6` set, and the game as those pages saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawnRounds {
    pub kinds: Vec<u8>,
    pub save: Vec<u8>,
}

/// [confirmed: F475 item 4] the week handler's screens: the week played, its class (`DS:A26A`: 0 a league week, 3 the
/// League Cup, 4 the FA Cup, 5 the European cups) and the game as `4ACD` saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CupScreens {
    pub week: u8,
    pub class: u8,
    pub save: Vec<u8>,
}

/// [designed: T202, "the week asks"] The questions the week puts to the human, and who answers them. With no one asked
/// (a headless week) every question takes the owner's declared answer (O11-O13: N), so a week runs as before, draw for
/// draw. With an answerer the week stops at the question, hands it the game as it stands there, and goes on with the key.
pub mod ask {
    use crate::week::human_contracts::{Answer, Offer, Refusal};
    use onenil_campaign::guest::GuestWorld;
    use std::cell::{Cell, RefCell};
    use std::sync::{Arc, Mutex};

    /// A question of the week, at the routine that shows it.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Question {
        /// `01EF:4E5D` in week 58 (F240, F645): save the full seasonal information?
        SaveSeason,
        /// `06E8:36EA` (F648): a computer club offers `amount` for a human club's player. Without a `contract` he is sold
        /// whatever the key.
        Offer {
            player: u16,
            buyer: u8,
            amount: i32,
            contract: bool,
        },
        /// [confirmed: F648 §1, `06E8:38E5`] A refused bid still sells because the club is beyond its overdraft limit.
        ChairmanOverrules,
        /// [confirmed: F625, archaeology ae1fc87d] `01EF:39F7`: a club has just made a job offer. Escape dismisses it.
        JobAnnouncement { manager: u8, club: u8 },
        /// `01EF:3A21` (F625): another club wants the manager `manager` (1 or 2).
        Job { manager: u8, club: u8 },
        /// `06E8:3082` in the weekly pass (F326): a contract has ten weeks left; yes opens the contract screen.
        TenWeeks { player: u16 },
        /// `06E8:3B6B` (F479, F648): the contract of a player of 17 or less has run out; he is signed at a wage code of at
        /// least `demanded`, or he leaves.
        Trial {
            player: u16,
            offered: u8,
            demanded: u8,
        },
        /// `06E8:30CB` at the season's end (F551): a youth is one no longer; yes opens the contract screen, no releases him.
        KeepYouth { player: u16 },
        /// `0AB9:C0A3` (F207, F624): the contract screen, asked at each confirmation.
        Contract { player: u16, offer: Offer },
        /// The contract screen's message after a confirmation, or before it is drawn for a player below 18 (F624 section 1);
        /// `offer` is the terms on the screen. Any key.
        ContractTold {
            player: u16,
            offer: Option<Offer>,
            said: Said,
        },
        /// The contract screen's end: the discussions agreed, or not once the rounds are used up (F624 section 1). Any key.
        ContractOver {
            player: u16,
            offer: Offer,
            agreed: bool,
        },
        /// `06E8:3B6B` (F648 section 2): the youth is signed at the wage code `wage`. Any key.
        YouthSigned { player: u16, wage: u8 },
        /// `1B55:378A` (F322, F648): the squad of the manager `manager` is transfer-listed for debt. Only Esc closes it.
        Debt { manager: u8 },
        /// `06E8:2FB1` from `3123` (F171, F648): a human club's player will retire at the end of the year.
        Retiring { player: u16 },
        /// The same box for a player who has retired; his records are zeroed after it.
        Retired { player: u16 },
        /// `01EF:291E` (F280, F625): the manager `manager` leaves their club.
        Dismissed { manager: u8 },
        /// `01EF:36E5` (F649): the assistant of the human's club `from` has joined the club `to`.
        AssistantLeaves { from: u8, to: u8 },
        /// `1B55:7090` (F221): the manager of the month box.
        MonthAward,
        /// `1B55:2DB9` (F643) in the week's statement: the manager's stadium work is finished. Only Esc leaves it.
        StadiumReady { manager: u8 },
        /// `06E8:0891` (F643): the manager's statement at the end of the weekly finance pass, or what its row 25 shows
        /// after a key.
        Statement {
            manager: u8,
            row: Option<crate::week::stadium::Row>,
        },
    }

    /// What the contract screen's message says.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Said {
        Under18,
        Accepted,
        Refused(Refusal),
    }

    /// What the human answers.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Reply {
        /// The key of a "(Y/N)" question or a box.
        Key(u8),
        /// The wage code a youth is signed at.
        Wage(u8),
        /// The contract screen's fields as confirmed.
        Contract(Answer),
        /// The screen is left with nothing done.
        Leave,
    }

    /// Escape: it closes every box that asks nothing.
    pub const ESC: u8 = 0x1B;

    /// The key that answers no.
    pub const NO: u8 = b'n';

    impl Question {
        /// [designed: owner O11-O13] what a week nobody is asked about answers: N; Esc at a youth's wage; the contract
        /// screen keeps its offer (Return).
        pub fn headless(&self) -> Reply {
            match self {
                Question::Trial { .. } => Reply::Leave,
                Question::Contract { offer, .. } => Reply::Contract(offer.clone()),
                Question::Statement { .. } => Reply::Key(crate::week::stadium::ESC),
                Question::Debt { .. }
                | Question::ChairmanOverrules
                | Question::JobAnnouncement { .. }
                | Question::Retiring { .. }
                | Question::Retired { .. }
                | Question::Dismissed { .. }
                | Question::AssistantLeaves { .. }
                | Question::MonthAward
                | Question::StadiumReady { .. }
                | Question::ContractTold { .. }
                | Question::ContractOver { .. }
                | Question::YouthSigned { .. } => Reply::Key(ESC),
                _ => Reply::Key(NO),
            }
        }
    }

    type Answerer = Arc<Mutex<dyn FnMut(&Question, &GuestWorld) -> Reply + Send>>;

    #[derive(Clone, Copy)]
    enum PlayerPanel {
        Unset,
        FromMatch(bool),
        FromWindow(bool),
    }

    thread_local! {
        static ASKED: RefCell<Option<Answerer>> = const { RefCell::new(None) };
    }

    thread_local! {
        static NEWS: RefCell<Vec<crate::TransferNews>> = const { RefCell::new(Vec::new()) };
        static PANEL: Cell<PlayerPanel> = const { Cell::new(PlayerPanel::Unset) };
    }

    /// [designed: T202] The transfer news of the week being played, once its market has run: the screen that stands under a
    /// notice which writes its row 25 alone. Output only.
    pub fn week_news() -> Vec<crate::TransferNews> {
        NEWS.with(|n| n.borrow().clone())
    }

    pub(crate) fn set_week_news(news: &[crate::TransferNews]) {
        NEWS.with(|n| *n.borrow_mut() = news.to_vec());
    }

    /// [confirmed: F648 §1, F700] The panel page, if the machine or the window has supplied it.
    pub fn week_player_panel() -> Option<bool> {
        PANEL.with(|panel| match panel.get() {
            PlayerPanel::FromMatch(skills) | PlayerPanel::FromWindow(skills) => Some(skills),
            PlayerPanel::Unset => None,
        })
    }

    pub(crate) fn begin_player_panel(skills: Option<bool>) {
        PANEL.with(|panel| panel.set(skills.map_or(PlayerPanel::Unset, PlayerPanel::FromMatch)));
    }

    /// The window's last displayed player panel. This value never enters a save or a decision.
    pub fn show_player_panel(skills: bool) {
        PANEL.with(|panel| panel.set(PlayerPanel::FromWindow(skills)));
    }

    pub(crate) fn shown_player_panel() -> Option<bool> {
        PANEL.with(|panel| match panel.get() {
            PlayerPanel::FromWindow(skills) => Some(skills),
            _ => None,
        })
    }

    struct Restore(Option<Answerer>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ASKED.with(|a| *a.borrow_mut() = self.0.take());
        }
    }

    /// Run `run` (a week's advance on this thread) asking `answerer` its questions; it may block, and the week waits.
    pub fn with<R>(
        answerer: impl FnMut(&Question, &GuestWorld) -> Reply + Send + 'static,
        run: impl FnOnce() -> R,
    ) -> R {
        let answerer: Answerer = Arc::new(Mutex::new(answerer));
        let _restore = Restore(ASKED.with(|a| a.borrow_mut().replace(answerer)));
        run()
    }

    /// The answerer's reply to `question`; `None` when nobody is asked.
    pub(crate) fn asked(question: &Question, world: &GuestWorld) -> Option<Reply> {
        let answerer = ASKED.with(|a| a.borrow().clone())?;
        let reply = answerer.lock().ok().map(|mut a| a(question, world));
        reply
    }

    /// A box that asks nothing: the week waits until the answerer returns, whatever it returns.
    pub(crate) fn notice(question: Question, world: &GuestWorld) {
        asked(&question, world);
    }

    /// The reply to `question`: the answerer's, or the headless week's.
    pub(crate) fn reply(question: Question, world: &GuestWorld) -> Reply {
        asked(&question, world).unwrap_or_else(|| question.headless())
    }

    /// A "(Y/N)" question: `Y` and `N` answer it, Escape too where `escape` (not at the job offer, F625); any other key
    /// is ignored and the question stays (F625, F648), so it is asked again. A reply that is no key is no.
    pub(crate) fn yes_or_no(question: Question, escape: bool, world: &GuestWorld) -> bool {
        loop {
            match reply(question.clone(), world) {
                Reply::Key(b'n' | b'N') => return false,
                Reply::Key(ESC) if escape => return false,
                Reply::Key(b'y' | b'Y') => return true,
                Reply::Key(_) => {}
                _ => return false,
            }
        }
    }
}

/// [designed: T249] The shown matches of a week as they run. The observer is called in the week's own order and
/// may block; it is told what the machine already holds and nothing it does reaches the week.
pub mod watch {
    use crate::week::generated::Entry;
    use onenil_campaign::guest::{GuestWorld, Region};
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    pub use crate::watch_boards::{
        short_boards, take_injury_board, take_team_statistics, ShortBoard, ShortBoardKind,
    };
    pub use onenil_engine::watched_compiled::native::{
        screen_squad, At, Key, Keys, Observer, Poll, Seen, SquadPlace,
    };

    /// A player of a side at kick-off.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MatchPlayer {
        pub id: u16,
        pub initial: char,
        pub surname: String,
        /// The position byte (`p8[6]`), whose colour (`DS:8708`) a scorer's line takes.
        pub position: u8,
        /// [confirmed: F624, `1B55:724A`] 6 without fitness, 5 or 4 by the marks of `p15[0xB]`, else 0: the position's.
        pub marked: u8,
    }

    /// Side 0 is the listed club's opponent (`DS:D6E4`), side 1 the listed club (`DS:D6E6`).
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MatchSide {
        pub club: u8,
        pub name: String,
        pub human: bool,
        /// The two kit colours (`DS:D0C8 ..= D0CB`, `0AB9:88DA`).
        pub kit: [u8; 2],
        /// The twenty squad words' players in order, `None` for an empty slot: the first eleven start.
        pub squad: Vec<Option<MatchPlayer>>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MatchStart {
        pub sides: [MatchSide; 2],
        /// [confirmed: F205] the attendance (`DS:D6E8`), as the board shows it from the kick-off.
        pub attendance: i32,
    }

    /// An entry of a side's goal list (`DS:D128`, `D0E3`, F325).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct MatchGoal {
        pub side: u8,
        pub player: u16,
        /// The list's minute byte without its bit 7.
        pub minute: u8,
        /// Bit 7 of that byte: set for an own goal (`DS:D1CA`, listed for the side it counts for) or with `DS:D0B7`.
        pub flagged: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MatchEnd {
        /// The score cells at the end, `DS:D0C4`, `D0C5`: after a shoot-out they hold its tally.
        pub score: [u8; 2],
        /// The match's score, extra time's goals included and a shoot-out's not (`DS:D087`, `D086`).
        pub match_score: [u8; 2],
        /// Side 0's list, then side 1's (at most eleven each, as the original keeps them).
        pub goals: Vec<MatchGoal>,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum Moment {
        Start(Box<MatchStart>),
        /// The routine that runs next (a half, a pause, the extra time, the shoot-out).
        Part(Entry),
        Seen(Seen),
        End(MatchEnd),
    }

    type Sink = Arc<Mutex<dyn FnMut(Moment) + Send>>;

    struct Watch {
        sink: Sink,
        /// A match has started and not ended.
        open: bool,
    }

    thread_local! {
        static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
    }

    struct Restore(Option<Watch>);
    impl Drop for Restore {
        fn drop(&mut self) {
            WATCH.with(|w| *w.borrow_mut() = self.0.take());
        }
    }

    /// Run `run` (a week's advance on this thread) telling `observer` of every shown match it plays.
    pub fn watch<R>(observer: impl FnMut(Moment) + Send + 'static, run: impl FnOnce() -> R) -> R {
        let sink: Sink = Arc::new(Mutex::new(observer));
        let _restore = Restore(WATCH.with(|w| w.borrow_mut().replace(Watch { sink, open: false })));
        run()
    }

    /// [designed: T252] A key point of a shown match.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct KeyPoint {
        /// The poll's number in this match, from 1, across its halves (archaeology's `{"poll": n}`).
        pub n: usize,
        pub poll: Poll,
    }

    type Source = Arc<Mutex<dyn FnMut(KeyPoint) -> Option<Key> + Send>>;

    thread_local! {
        static KEYS: RefCell<Option<(Source, Arc<Mutex<usize>>)>> = const { RefCell::new(None) };
        /// The key given at half time: the team screen's first wait takes it.
        static OPENING: RefCell<Option<Key>> = const { RefCell::new(None) };
    }

    struct RestoreKeys(Option<(Source, Arc<Mutex<usize>>)>);
    impl Drop for RestoreKeys {
        fn drop(&mut self) {
            KEYS.with(|k| *k.borrow_mut() = self.0.take());
        }
    }

    thread_local! {
        static SCREEN: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
    }

    /// [designed: T252] Inside the key source, at a wait that shows a screen: the 4,000 bytes of the text page the
    /// player sees, 25 rows of 80 cells, each a CP437 character and an attribute byte, as the original's own text
    /// routines wrote them. `None` in play and outside the source.
    pub fn screen() -> Option<Vec<u8>> {
        SCREEN
            .with(|s| s.borrow().clone())
            .filter(|cells| !cells.is_empty())
    }

    /// [designed: T252] Run `run` (a week's advance on this thread) asking `source` for the human's key at every key
    /// point of its shown matches. It may block: the match waits for it. With no key the week is the week without it.
    pub fn keys<R>(
        source: impl FnMut(KeyPoint) -> Option<Key> + Send + 'static,
        run: impl FnOnce() -> R,
    ) -> R {
        let source: Source = Arc::new(Mutex::new(source));
        let count = Arc::new(Mutex::new(0));
        let _restore = RestoreKeys(KEYS.with(|k| k.borrow_mut().replace((source, count))));
        run()
    }

    /// What [`around_team_screen`] tells: `false` as the screen opens and `true` as it returns, with the game's blocks and
    /// the data segment.
    type Around = Box<dyn FnMut(bool, &mut GuestWorld, &[u8])>;

    thread_local! {
        static AROUND: RefCell<Option<Around>> = const { RefCell::new(None) };
    }

    /// [designed: T252] Run `run` showing `told` the game just before and just after each half-time team screen the human
    /// opens (`0AB9:7E4C` and `7E4F`), for comparing what the screen changed with the original's.
    pub fn around_team_screen<R>(
        told: impl FnMut(bool, &mut GuestWorld, &[u8]) + 'static,
        run: impl FnOnce() -> R,
    ) -> R {
        AROUND.with(|a| *a.borrow_mut() = Some(Box::new(told)));
        let result = run();
        AROUND.with(|a| *a.borrow_mut() = None);
        result
    }

    pub(crate) fn team_screen_seen(returned: bool, world: &mut GuestWorld, ds: &[u8]) {
        AROUND.with(|a| {
            if let Some(told) = a.borrow_mut().as_mut() {
                told(returned, world, ds);
            }
        });
    }

    /// Whether the human opens the team screen at this half time: the source is asked with [`At::Interval`], and the key
    /// it gives is the screen's first.
    pub(crate) fn opens_at_half_time(ds: &[u8]) -> bool {
        let Some(keys) = engine_keys() else {
            return false;
        };
        let poll = Poll {
            tick: 0,
            remaining: u16::from_le_bytes([ds[0xD0AE], ds[0xD0AF]]),
            score: [ds[0xD0C4], ds[0xD0C5]],
            at: At::Interval,
            notice_seconds: None,
        };
        let key = keys.lock().ok().and_then(|mut f| f(poll, &[]));
        OPENING.with(|k| *k.borrow_mut() = key);
        key.is_some()
    }

    thread_local! {
        static BEFORE_MATCH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Whether the human opens the team screen before this match: the source is asked with [`At::PreMatch`], and the key
    /// it gives is the screen's first. Asked once, before the headless week would repair a refused team.
    pub(crate) fn asks_before_match() -> bool {
        BEFORE_MATCH.with(|b| b.set(false));
        let Some(keys) = engine_keys() else {
            return false;
        };
        let poll = Poll {
            tick: 0,
            remaining: 0,
            score: [0, 0],
            at: At::PreMatch,
            notice_seconds: None,
        };
        let key = keys.lock().ok().and_then(|mut f| f(poll, &[]));
        OPENING.with(|k| *k.borrow_mut() = key);
        BEFORE_MATCH.with(|b| b.set(key.is_some()));
        key.is_some()
    }

    /// Whether [`asks_before_match`] was answered for the match now reaching its screen; taken once.
    pub(crate) fn opens_before_match() -> bool {
        BEFORE_MATCH.with(|b| b.replace(false))
    }

    /// The result screen's wait: the human's key, or none.
    pub(crate) fn result_key(ds: &[u8]) -> Option<Key> {
        let keys = engine_keys()?;
        let poll = Poll {
            tick: 0,
            remaining: 0,
            score: [ds[0xD0C4], ds[0xD0C5]],
            at: At::Result,
            notice_seconds: None,
        };
        // the player sees the pitch's page; the stored footer `DS:4B12` is not drawn
        let pitch = ds.get(0x10000..0x10000 + 4000).unwrap_or(&[]);
        SCREEN.with(|s| s.borrow_mut().replace(pitch.to_vec()).map(drop));
        let key = keys.lock().ok().and_then(|mut f| f(poll, pitch));
        SCREEN.with(|s| s.borrow_mut().take());
        key
    }

    /// A match starts: its polls are counted from 1.
    pub(crate) fn kick_off() {
        KEYS.with(|k| {
            if let Some((_, count)) = k.borrow().as_ref() {
                if let Ok(mut n) = count.lock() {
                    *n = 0;
                }
            }
        });
    }

    /// The engine's key source for a generated routine, when the week has one. Only the polls in play are counted.
    pub(crate) fn engine_keys() -> Option<Keys> {
        let (source, count) = KEYS.with(|k| k.borrow().clone())?;
        Some(Arc::new(Mutex::new(move |poll: Poll, cells: &[u8]| {
            if poll.at == At::Screen {
                if let Some(key) = OPENING.with(|k| k.borrow_mut().take()) {
                    return Some(key);
                }
            }
            let mut n = count.lock().ok()?;
            *n += usize::from(poll.at == At::Play);
            let point = KeyPoint { n: *n, poll };
            drop(n);
            SCREEN.with(|s| s.borrow_mut().replace(cells.to_vec()).map(drop));
            let key = source.lock().ok().and_then(|mut f| f(point));
            SCREEN.with(|s| s.borrow_mut().take());
            key
        })))
    }

    fn sink() -> Option<Sink> {
        WATCH.with(|w| w.borrow().as_ref().map(|w| w.sink.clone()))
    }

    fn tell(sink: &Sink, moment: Moment) {
        if let Ok(mut f) = sink.lock() {
            f(moment);
        }
    }

    pub(crate) fn part(entry: Entry) {
        if let Some(s) = sink() {
            tell(&s, Moment::Part(entry));
        }
    }

    /// The engine's observer for a generated routine, when the week is watched.
    pub(crate) fn engine_observer(entry: Entry) -> Option<Observer> {
        let s = sink()?;
        Some(Arc::new(Mutex::new(move |seen| {
            if entry == Entry::ShootOut {
                crate::watch_boards::shoot_out_round(&seen);
            }
            tell(&s, Moment::Seen(seen))
        })))
    }

    /// An event the season crate's own code queued (the kick-off's).
    pub(crate) fn queued(ds: &[u8]) {
        let Some(s) = sink() else { return };
        let word = |at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
        let at = 0xA52A + 6 * usize::from(word(0x0380));
        tell(
            &s,
            Moment::Seen(Seen::Event {
                tick: 0,
                code: ds[at],
                side: ds[at + 5],
                player: word(at + 1),
                secondary: word(at + 3),
                minute: word(0xD0B2),
            }),
        );
    }

    /// Whether a watched match has opened a playback that is still receiving its screens.
    pub(crate) fn match_open() -> bool {
        WATCH.with(|watch| watch.borrow().as_ref().is_some_and(|state| state.open))
    }

    /// The match as it stands at its kick-off.
    pub(crate) fn start(world: &GuestWorld, ds: &[u8]) {
        let Some(s) = sink() else { return };
        let start = match_details(world, ds);
        WATCH.with(|w| {
            if let Some(w) = w.borrow_mut().as_mut() {
                w.open = true;
            }
        });
        tell(&s, Moment::Start(Box::new(start)));
    }

    pub(crate) fn match_details(world: &GuestWorld, ds: &[u8]) -> MatchStart {
        let side = |k: usize| {
            let club = ds[0xD6E4 + 2 * k];
            let squad = (0..20)
                .map(|i| {
                    let id = world.u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * i);
                    (id != 0).then(|| MatchPlayer {
                        id,
                        initial: char::from(world.u8(Region::Initials, usize::from(id))),
                        surname: world.league().surname(id),
                        position: world.u8(Region::Players8, 8 * usize::from(id) + 6),
                        marked: {
                            let row = 15 * usize::from(id);
                            let marks = world.u8(Region::Players15, row + 0xB);
                            match world.u8(Region::Players15, row + 8) {
                                0 => 6,
                                _ if marks & 0xA0 != 0 => 5,
                                _ if marks & 2 != 0 => 4,
                                _ => 0,
                            }
                        },
                    })
                })
                .collect();
            MatchSide {
                club,
                name: world.league().club_name(club),
                human: (0..2).any(|h| world.u8(Region::HumanClubs, h) == club),
                kit: [ds[0xD0C8 + k], ds[0xD0CA + k]],
                squad,
            }
        };
        MatchStart {
            sides: [side(0), side(1)],
            attendance: i32::from_le_bytes([ds[0xD6E8], ds[0xD6E9], ds[0xD6EA], ds[0xD6EB]]),
        }
    }

    /// The statistics screen of the season's own code (`1998:045C` at `7E2A` and `E459`).
    pub(crate) fn statistics(ds: &[u8]) {
        if let Some(s) = sink() {
            tell(
                &s,
                Moment::Seen(onenil_engine::watched_compiled::native::statistics_seen(ds)),
            );
        }
    }

    /// The end of the match [`start`] told of, if any.
    pub(crate) fn end(ds: &[u8]) {
        let open = WATCH.with(|w| {
            w.borrow_mut()
                .as_mut()
                .is_some_and(|w| std::mem::take(&mut w.open))
        });
        let (true, Some(s)) = (open, sink()) else {
            return;
        };
        statistics(ds);
        let mut goals = Vec::new();
        for side in 0..2u8 {
            for n in 1..=usize::from(ds[0xD128 + usize::from(side)]).min(11) {
                let at = 0xD0E3 + 0x21 * usize::from(side) + 3 * n;
                goals.push(MatchGoal {
                    side,
                    player: u16::from_le_bytes([ds[at], ds[at + 1]]),
                    minute: ds[at + 2] & 0x7F,
                    flagged: ds[at + 2] & 0x80 != 0,
                });
            }
        }
        tell(
            &s,
            Moment::End(MatchEnd {
                score: [ds[0xD0C4], ds[0xD0C5]],
                match_score: [ds[0xD087], ds[0xD086]],
                goals,
            }),
        );
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn set(ds: &mut [u8], at: usize, v: u16) {
            ds[at..at + 2].copy_from_slice(&v.to_le_bytes());
        }

        /// A match's kick-off and end on a synthetic world and data segment.
        #[test]
        fn a_match_is_told_with_its_sides_and_its_goal_lists() {
            let mut world = crate::week::blank_world();
            world.set_u16(Region::Clubs62, 0, 7);
            world.set_u16(Region::Clubs62, 62, 8);
            world.set_u8(Region::HumanClubs, 0, 2);
            world.set_u8(Region::Initials, 7, b'J');
            let mut ds = vec![0u8; 0x10000];
            ds[0xD6E4] = 1;
            ds[0xD6E6] = 2;
            ds[0xD0C8..0xD0CC].copy_from_slice(&[10, 11, 12, 13]);
            ds[0xD0C5] = 1;
            ds[0xD087] = 3;
            ds[0xD129] = 1;
            set(&mut ds, 0xD0E3 + 0x21 + 3, 8);
            ds[0xD0E3 + 0x21 + 5] = 0x80 | 44;
            let seen = Arc::new(Mutex::new(Vec::new()));
            let log = seen.clone();
            watch(
                move |m| log.lock().unwrap().push(m),
                || {
                    end(&ds); // nothing started: nothing told
                    start(&world, &ds);
                    end(&ds);
                    end(&ds);
                },
            );
            let seen = seen.lock().unwrap();
            let [Moment::Start(start), Moment::Seen(Seen::Mark(_)), Moment::End(end)] = &seen[..]
            else {
                panic!("{seen:?}");
            };
            let [first, second] = &start.sides;
            assert_eq!((first.club, first.human, first.kit), (1, false, [10, 12]));
            assert_eq!((second.club, second.human, second.kit), (2, true, [11, 13]));
            assert_eq!(first.squad.len(), 20);
            assert_eq!(
                first.squad[0].as_ref().map(|p| (p.id, p.initial)),
                Some((7, 'J'))
            );
            assert_eq!(first.squad[1], None);
            assert_eq!((end.score, end.match_score), ([0, 1], [3, 0]));
            assert_eq!(
                end.goals,
                [MatchGoal {
                    side: 1,
                    player: 8,
                    minute: 44,
                    flagged: true
                }]
            );
        }
    }
}
