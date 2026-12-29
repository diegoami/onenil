//! [confirmed] Navigation: research manual W007/W013–W017/W031/W034–W040.
//! [designed] Unsupported actions are diagnosed; they do not invent campaign behavior.
use crate::{
    editor::{Editor, Location, Panel},
    timeline::{
        Completion, IntervalPlayback, IntervalTimeline, Phase, Playback, PlaybackView, Timeline,
    },
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Startup,
    Main,
    LeagueTables,
    LeagueResults,
    SavedGames,
    Players,
    Options,
    Instructions,
    Preparation,
    Preparing,
    Configuration,
    /// [designed:T200] The loaded game's transfer news of the week (`06E8:346F`).
    WeekNews,
    /// [designed:T200] The loaded game's league results (`01EF:3EE3`).
    WeekResults,
    /// [designed:T200] The loaded game's weekly fixtures (`1B55:42D7`).
    WeekFixtures,
    WeekStatement,
    CupResults,
    CupDraw,
    FriendlyNotice,
    Honours,
    Promoted,
    Relegated,
    /// [designed:T202] A question of the week being played.
    Asked,
    /// [designed:T253] The original's team screen before a match, as the week wrote it.
    TeamScreen,
    /// The half-time or full-time board of a short match. Any key leaves it.
    MatchBoard,
    /// The short match's timed substitution notice.
    MatchNotice,
    /// A captain choice before the watched pitch has anything to draw.
    MatchSelection,
    Pitch,
    History,
    Bench,
    MatchSquad,
    HalfTime,
    FullTime,
    CashFlow,
    TransferNews,
    TransferMarket,
    Staff,
    OtherTeams,
    Statistics,
    TeamHistory,
    /// [designed:T203] The season's end: the week-58 question and the list of past seasons (`history.rs`).
    Season,
    Watched,
    /// [designed:T202] A loaded game's Players screen (`squad_screen.rs`).
    Squad,
    /// [designed:T202] A loaded game's transfer market (`market_screen.rs`).
    Market,
    /// [designed:T260] A loaded game's staff browser (`staff_screen.rs`).
    Hiring,
    /// [designed:T260] A loaded game's other teams (`teams_screen.rs`).
    Teams,
    /// [designed:T209] A new game's prompts (`new_game.rs`).
    NewGame,
    Quit,
    QuitSave,
}

impl Screen {
    /// [confirmed: F239 §2] `1B55:0E40` asks the two questions through the original's row-25 printer.
    pub(crate) fn quit_prompt(self) -> Option<(usize, &'static str)> {
        match self {
            Self::Quit => Some((0x0E04, "Are you sure you want to quit? (Y/N)")),
            Self::QuitSave => Some((0x0E22, "Do you want to save this game? (Y/N)")),
            _ => None,
        }
    }
}

/// The main menu and season viewer's entry points into the clubs' browser.
#[derive(Debug, Clone, Copy)]
pub enum TeamsRequest {
    OtherTeams,
    FixtureList,
    NextOpponent(u8),
}

const NO_NEXT_GAME: &str = "No game this week : hit any key";
const NO_LEAGUE_RESULTS: &str = "No league results to see : hit any key";
pub(crate) const MAX_PLAYBACK_SPEED: u8 = 24;
const MAX_PITCH_FRAMES_PER_TICK: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
    Enter,
    Escape,
    Space,
    Insert,
    Delete,
    /// [confirmed: F277, F646] in a club browser (`0006:07A1`): the points for a win.
    Tab,
    /// [designed:T209] A character typed into a name.
    Char(char),
    Backspace,
    F7,
    F9,
    F10,
    Y,
    N,
    Exhibition,
    /// [confirmed: F672 §1] `r`: stop watching; in a squad list, the positions one way
    R,
    /// [confirmed: the listings `CE64`, `CE8F`] `R`, with shift: the positions the other way
    ShiftR,
    /// [confirmed: the listings `CBF0`, `E1C4`] hire a youth, sell, and print at the result screen
    H,
    S,
    P,
    /// [confirmed: F634, F639] the tactics: in a match from the team screen, and from the main menu.
    T,
    /// [confirmed: F256] the letters of the cup screens (E is [`Key::Exhibition`]).
    L,
    F,
    U,
    C,
}
/// [designed: T253] The original's keys of the match and its screens.
fn match_key(key: Key) -> Option<onenil_season::watch::Key> {
    use onenil_season::watch::Key as Match;
    Some(match key {
        Key::Escape => Match::Esc,
        Key::Enter => Match::Return,
        Key::Up => Match::Up,
        Key::Down => Match::Down,
        Key::Left => Match::Left,
        Key::Right => Match::Right,
        Key::Home => Match::Home,
        Key::Space => Match::Space,
        Key::Insert => Match::Ins,
        Key::F9 => Match::F9,
        Key::F10 => Match::F10,
        Key::Y => Match::Y,
        Key::N => Match::N,
        Key::T => Match::T,
        Key::R => Match::SmallR,
        Key::ShiftR => Match::R,
        Key::C => Match::C,
        Key::F => Match::F,
        Key::H => Match::H,
        Key::S => Match::S,
        Key::U => Match::U,
        Key::P => Match::P,
        _ => return None,
    })
}
/// [confirmed: F546 §1 and §6, `0AB9:D817`] The team screen hands these keys to `232A:0EC4`.
fn team_key(key: Key) -> Option<onenil_season::watch::Key> {
    use onenil_season::watch::Key as Match;
    match key {
        Key::End => Some(Match::End),
        Key::PageUp => Some(Match::PageUp),
        Key::PageDown => Some(Match::PageDown),
        _ => match_key(key),
    }
}

/// [confirmed: F546 §1] `232A:0EC4` moves the bar over a wrapping menu. Desktop rows are zero-based.
pub(crate) fn round_menu(key: Key, row: usize, count: usize) -> Option<usize> {
    use onenil_season::watch::Key as Match;
    Some(match team_key(key)? {
        Match::Up | Match::Left => (row + count - 1) % count,
        Match::Down | Match::Right => (row + 1) % count,
        Match::Home | Match::PageUp => 0,
        Match::End | Match::PageDown => count - 1,
        _ => return None,
    })
}

/// [designed:T78] Read-only interval bench selection state. The highlight and
/// pending pick live here; the roster itself stays in the engine-owned snapshot.
/// [designed:T200] The cash-flow statement as it was opened, and what its row 25 shows.
#[derive(Debug, Clone)]
pub struct Cashflow {
    pub before: onenil_campaign::world::World,
    pub row: Option<crate::cashflow::Row>,
}

/// [designed:T200] The loaded `1-0.EXE` and the colours of the `1-0.PAL` beside it; their bytes are never printed.
#[derive(Clone)]
pub struct Original {
    pub exe: std::sync::Arc<onenil_campaign::exe::Exe>,
    pub colours: [u32; 16],
}
impl std::fmt::Debug for Original {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Original(..)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquadSelection {
    pub highlight: usize,
    pub picked: Option<usize>,
}
/// The witnessed fresh exchange (research T74/T75; archaeology T80 policy).
const WITNESSED: (usize, u16, usize, u16) = (1, 2582, 11, 2592);
pub struct Controller {
    pub editor: Editor,
    pub screen: Screen,
    pub caller: Screen,
    pub menu: usize,
    pub preparation_menu: usize,
    pub option: usize,
    pub instruction: usize,
    pub message: String,
    pub prepare_requested: bool,
    pub job_id: u64,
    pub playback: Option<Playback>,
    pub interval_playback: Option<IntervalPlayback>,
    pub resume_requested: bool,
    pub replace_requested: bool,
    pub replace_sent: bool,
    pub squad: Option<SquadSelection>,
    pending_replacement: Option<crate::timeline::ExecutedReplacement>,
    /// [designed:T91] The witnessed caller's condition facts, delivered with
    /// the completion and consumed by the campaign's witnessed recording API.
    pending_conditions: Option<Vec<(u16, i8)>>,
    awaiting_continuation: bool,
    request_campaign: Option<onenil_campaign::Campaign>,
    pub save_requested: bool,
    pub startup_load_requested: bool,
    pub startup_new_requested: bool,
    /// [designed:T209] The new game being set up, while its prompts are on the screen.
    pub new_game: Option<Box<crate::new_game::NewGame>>,
    /// [designed:T202] The Players screen is asked for: the application makes it, over the week's machine.
    pub squad_requested: bool,
    /// [designed:T202] the request is for the team's tactics, and the row they were left on (`DS:0BEE`)
    pub tactics_requested: bool,
    pub squad_screen: Option<Box<crate::squad_screen::SquadScreen>>,
    pub market_requested: bool,
    /// [designed:T260] the request is for the scout
    pub scout_requested: bool,
    /// [designed:T260] the staff browser, and its role and list place as last left (`DS:027F`, `027C`, `027E`)
    pub staff_requested: bool,
    /// [designed:T250] the request is for this club's squad, from its team histories
    pub squad_of: Option<u8>,
    pub staff_screen: Option<Box<crate::staff_screen::StaffScreen>>,
    /// [designed:T260] the other teams' browser, and the squad's bar and panel as last left (`DS:037E`, `9A2A`)
    pub teams_requested: Option<TeamsRequest>,
    pub teams_screen: Option<Box<crate::teams_screen::TeamsScreen>>,
    pub market_screen: Option<Box<crate::market_screen::MarketScreen>>,
    pub load_requested: bool,
    /// [designed:T199] PLAY NEXT GAME asked in a world session; the application runs the native week.
    pub play_week_requested: bool,
    /// [designed:T201] The cup results' page, 1 to 11.
    pub cup_page: u8,
    /// [designed: T264] The visible page while the week waits for its key.
    pub week_page: Option<crate::week_pages::Pending>,
    /// [designed:T203] The season's screens and the answers the next week takes.
    pub season: crate::history::Season,
    /// [designed:T200] The cash-flow statement on the screen.
    pub cashflow: Option<Cashflow>,
    /// [designed:T202] The question on the screen, and the reply its keys have made, for the week to take.
    pub asked: Option<crate::asking::Dialog>,
    pub reply: Option<onenil_season::ask::Reply>,
    /// [designed:T203] The past season's file is wanted (the list's cursor); and, while one is viewed, the game set aside.
    pub past_requested: Option<usize>,
    pub live: Option<Box<onenil_campaign::Campaign>>,
    /// [designed:T250] The watched matches of the week just played.
    pub watched: Option<crate::watched::Playback>,
    /// [designed:T253] The week being played has had its match on the screen.
    pub match_shown: bool,
    /// [designed:T253] The team screen's page before a match, and the key pressed on it for the week to take.
    pub team: Option<Vec<u8>>,
    pub match_key: Option<onenil_season::watch::Key>,
    /// [designed] The key has gone to the week, which has not answered yet.
    pub team_sent: bool,
    /// [designed:T253] Play without the team screen before the match, the eleven put right as an unasked week does (O8).
    pub skip_team_screen: bool,
    pub load_entries: Vec<String>,
    pub load_index: usize,
    /// The original startup seeker's first visible item and selected row, both from 1.
    pub startup_save_view: Option<(usize, usize)>,
    pub game_name: String,
    pub close_requested: bool,
    pub speed: u8,
    /// [designed: T276] Fraction of a seeded pitch frame, in units of 1 / MAX_PLAYBACK_SPEED.
    pitch_frame_credit: usize,
    /// [confirmed:T49 W031] The configuration panel's Watch match choice.
    pub watch_match: bool,
    /// [designed:T200, rule 17] The player's own executable, for the screens drawn from it.
    pub original: Option<Original>,
    /// [designed:T260] What the screens remember between visits.
    pub remembered: crate::remembered::Remembered,
    /// [designed:T260] The club whose watch mark Return on the fixtures turns, until the application has done it.
    pub watch_mark: Option<u8>,
    /// [designed:T200] The weekly fixtures' cursor line and first entry, both from 1.
    pub fixtures_at: (usize, usize),
    /// [designed:T200] The division the league results show, 1 to 5.
    pub results_league: u8,
    /// [confirmed:T49/T102] The league quick board at its real boundary.
    pub quick: Option<crate::quick::Board>,
    pub quick_requested: bool,
    pub quick_resume_requested: bool,
    pub history_top: usize,
    /// [confirmed: W033] 0 is PREMIER LEAGUE, 1 is DIVISION ONE.
    pub league_division: usize,
    /// [designed:T128] The witnessed transfer market's own screen state.
    pub market: crate::market::Market,
    /// [designed:T130] The staff browser's own screen state.
    pub staff: crate::staff::Browser,
    pub other_teams: crate::other_teams::Browser,
    pub statistics: crate::statistics::Statistics,
    /// [designed:T200] The division (1 to 5) of the original's statistics page.
    pub statistics_division: usize,
    /// [designed:T200] The original's history screens while they are open.
    pub histories: Option<crate::team_history::Histories>,
    /// [designed:T200] The past season's menu bar, from 1, kept while the program runs.
    pub viewer_row: usize,
    /// [confirmed:T54 W043] The Statistics prerequisite: before the
    /// campaign's fourth played fixture the menu slot shows the witnessed
    /// message and any key dismisses it.
    pub statistics_locked: bool,
    /// [confirmed:T53 W044] The recorded history chapter's page and panels.
    pub team_history: crate::team_history::Browser,
    /// [confirmed: W033] The empty-results notice: the next key only dismisses it.
    pub notice: bool,
    pub exhibition: bool,
    match_ticket: Option<onenil_campaign::MatchTicket>,
    remembered_first: usize,
}
impl Default for Controller {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            screen: Screen::Main,
            caller: Screen::Main,
            menu: 0,
            preparation_menu: 2,
            option: 0,
            instruction: 0,
            message: String::new(),
            prepare_requested: false,
            job_id: 0,
            playback: None,
            interval_playback: None,
            resume_requested: false,
            replace_requested: false,
            replace_sent: false,
            squad: None,
            pending_replacement: None,
            pending_conditions: None,
            awaiting_continuation: false,
            request_campaign: None,
            save_requested: false,
            startup_load_requested: false,
            startup_new_requested: false,
            new_game: None,
            squad_requested: false,
            tactics_requested: false,
            squad_screen: None,
            market_requested: false,
            scout_requested: false,
            staff_requested: false,
            squad_of: None,
            staff_screen: None,
            teams_requested: None,
            teams_screen: None,
            market_screen: None,
            load_requested: false,
            play_week_requested: false,
            cup_page: 1,
            week_page: None,
            season: Default::default(),
            cashflow: None,
            asked: None,
            reply: None,
            past_requested: None,
            live: None,
            watched: None,
            match_shown: false,
            team: None,
            match_key: None,
            team_sent: false,
            skip_team_screen: false,
            load_entries: Vec::new(),
            load_index: 0,
            startup_save_view: None,
            game_name: "SAVE1".into(),
            close_requested: false,
            speed: 23,
            pitch_frame_credit: 0,
            watch_match: true,
            original: None,
            results_league: 1,
            watch_mark: None,
            remembered: Default::default(),
            fixtures_at: (1, 1),
            quick: None,
            quick_requested: false,
            quick_resume_requested: false,
            history_top: 0,
            league_division: 0,
            market: crate::market::Market::new(),
            staff: crate::staff::Browser::new(),
            other_teams: crate::other_teams::Browser::new(),
            statistics: crate::statistics::Statistics::new(),
            statistics_division: 1,
            histories: None,
            viewer_row: 1,
            statistics_locked: true,
            team_history: crate::team_history::Browser::new(),
            notice: false,
            exhibition: false,
            match_ticket: None,
            remembered_first: 0,
        }
    }
}
impl Controller {
    pub fn match_view(&self) -> Option<PlaybackView<'_>> {
        self.interval_playback
            .as_ref()
            .map(IntervalPlayback::view_ref)
            .or_else(|| self.playback.as_ref().map(Playback::view_ref))
    }
    pub fn is_resuming(&self) -> bool {
        self.awaiting_continuation
    }
    pub fn interval_halftime(&self) -> bool {
        self.interval_playback
            .as_ref()
            .is_some_and(|p| p.phase == Phase::HalfTime)
    }
    pub fn owns_live_request(&self, id: u64) -> bool {
        id == self.job_id
            && !self.exhibition
            && self.match_ticket.is_some()
            && self.request_campaign.is_some()
            && matches!(
                self.screen,
                Screen::Preparing
                    | Screen::Pitch
                    | Screen::History
                    | Screen::Bench
                    | Screen::MatchSquad
                    | Screen::HalfTime
            )
    }
    fn request_unchanged(&self) -> bool {
        self.request_campaign.as_ref() == Some(&self.editor.campaign)
    }
    fn fixture_matches(&self, clubs: &[u64], names: &[String; 2]) -> bool {
        if clubs.len() != 2 {
            return false;
        }
        // [T122] The league display pair follows the prepared fixture (the
        // T119 Newcastle admission), not the following Chelsea slot.
        if crate::campaign_match::profile(&self.editor.campaign)
            == Ok(crate::campaign_match::Profile::League)
        {
            let Some(prepared) = self.editor.campaign.prepared_fixture.as_ref() else {
                return false;
            };
            let display = [
                u64::from(self.editor.campaign.club.id),
                u64::from(prepared.opponent),
            ];
            let expected = [
                self.editor.campaign.club.name.clone(),
                prepared.name.clone(),
            ];
            return clubs.contains(&display[0])
                && clubs.contains(&display[1])
                && names == &expected;
        }
        clubs.contains(&u64::from(self.editor.campaign.club.id))
            && clubs.contains(&u64::from(self.editor.campaign.next_fixture.opponent))
            && *names
                == [
                    self.editor.campaign.club.name.clone(),
                    self.editor.campaign.next_fixture.opponent_name.clone(),
                ]
    }
    pub fn accept_interval(&mut self, id: u64, prefix: IntervalTimeline) -> bool {
        if !self.owns_live_request(id)
            || self.screen != Screen::Preparing
            || self.awaiting_continuation
            || self.interval_playback.is_some()
            || self.playback.is_some()
        {
            return false;
        }
        if !self.request_unchanged() || !self.fixture_matches(&prefix.clubs, &prefix.club_names) {
            return self.accept_live_error(id, "interval request/fixture differs".into());
        }
        match IntervalPlayback::new(prefix) {
            Ok(playback) => {
                self.interval_playback = Some(playback);
                self.pitch_frame_credit = 0;
                self.prepare_requested = false;
                self.screen = Screen::Pitch;
                true
            }
            Err(error) => self.accept_live_error(id, error),
        }
    }
    pub fn accept_continuation(&mut self, id: u64, completion: Completion) -> bool {
        if !self.owns_live_request(id)
            || self.screen != Screen::Preparing
            || !self.awaiting_continuation
        {
            return false;
        }
        if !self.request_unchanged()
            || !self.fixture_matches(&completion.timeline.clubs, &completion.timeline.club_names)
            || completion.timeline.validate_markers().is_err()
            || completion.native_sha256.len() != 64
            || !completion
                .native_sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return self.accept_live_error(id, "completed request/fixture differs".into());
        }
        let Some(prefix) = self.interval_playback.take() else {
            return self.accept_live_error(id, "missing owned interval".into());
        };
        // [designed:T78] The completion must carry the executed exchange exactly
        // when this controller requested one; stale or duplicate decisions refuse.
        if completion.replacement.is_some() != self.replace_requested {
            return self.accept_live_error(
                id,
                "completed continuation differs from the owned decision".into(),
            );
        }
        match prefix.attach(completion.timeline) {
            Ok(playback) => {
                self.playback = Some(playback);
                self.pending_replacement = completion.replacement;
                self.pending_conditions = completion.condition_updates;
                self.awaiting_continuation = false;
                self.resume_requested = false;
                self.replace_requested = false;
                self.replace_sent = false;
                self.squad = None;
                self.screen = Screen::Pitch;
                true
            }
            Err(error) => self.accept_live_error(id, error),
        }
    }
    pub fn accept_live_error(&mut self, id: u64, error: String) -> bool {
        if !self.owns_live_request(id) {
            return false;
        }
        eprintln!("live match stopped: {error}");
        self.clear_match();
        self.screen = Screen::Preparation;
        self.message = "Match stopped. Campaign unchanged; retry PLAY GAME.".into();
        true
    }
    /// [confirmed:W027,archaeology011a341] History contains only reached actions.
    pub fn history_lines(&self) -> Vec<String> {
        self.match_view()
            .map(|p| crate::history::lines(p.events))
            .unwrap_or_default()
    }
    pub fn visible_history(&self) -> Vec<String> {
        let lines = self.history_lines();
        let top = self
            .history_top
            .min(lines.len().saturating_sub(crate::history::PAGE_LINES));
        lines
            .into_iter()
            .skip(top)
            .take(crate::history::PAGE_LINES)
            .collect()
    }
    pub(crate) fn players(&mut self) {
        // [designed:T202] a loaded game's squad is the world's, on the original's screen
        if self.editor.campaign.is_original_world() && self.original.is_some() {
            self.squad_requested = true;
            return;
        }
        self.caller = self.screen;
        self.screen = Screen::Players;
    }
    pub(crate) fn open_statistics(&mut self) {
        if let (Some(world), Some(_)) = (self.editor.campaign.world(), self.original.as_ref()) {
            // [confirmed: F679 section 1] the original's page, locked by the week byte
            self.statistics_locked = crate::statistics::locked(world);
            self.statistics_division = crate::statistics::opening(world);
            self.screen = Screen::Statistics;
            return;
        }
        self.statistics_locked = match self.editor.campaign.world() {
            Some(world) => world.played_fixture_count(self.editor.campaign.club.id as u8) < 4,
            None => self.editor.campaign.cup_played.is_none(),
        };
        self.statistics = crate::statistics::Statistics::for_campaign(&self.editor.campaign);
        self.screen = Screen::Statistics;
    }
    /// [designed:T200] The weekly fixtures of the next game week, as the original draws them.
    pub fn fixtures_page(&self) -> Option<crate::original_screen::Page> {
        let (world, exe) = (self.editor.campaign.world()?, self.original.as_ref()?);
        let (cursor, top) = self.fixtures_at;
        let week = world.week().wrapping_add(1);
        crate::original_screen::fixtures(&exe.exe, world, week, top, cursor)
    }
    /// [designed:T200] The main menu as the original draws it, with the configuration box over it when that is open;
    /// `None` without a loaded world and the player's executable.
    pub fn main_page(&self) -> Option<crate::original_screen::Page> {
        let (Some(world), Some(exe)) = (self.editor.campaign.world(), self.original.as_ref())
        else {
            return None;
        };
        // the original's menu row: 1 is PLAY NEXT GAME, 2 the second manager's, 3 Players
        let row = match self.screen {
            Screen::Configuration => 17,
            _ if self.menu == 0 => 1,
            _ => self.menu + 2,
        };
        let view = self.remembered.club_view;
        let mut page =
            crate::original_screen::main_menu(&exe.exe, world, &self.game_name, row, view)?;
        if self.screen == Screen::Configuration {
            let row = self.remembered.configuration_menu + 1;
            crate::original_screen::configuration(&mut page, &exe.exe, world, row)?;
        }
        if let Some((offset, _)) = self.screen.quit_prompt() {
            let question = crate::original_screen::code_text(&exe.exe, offset)?;
            let question = format!("{}? (Y/N)", String::from_utf8_lossy(&question));
            crate::original_screen::message_line(&mut page, &question);
        } else if let Some(notice) = self.original_main_notice() {
            crate::original_screen::message_line(&mut page, notice);
        }
        Some(page)
    }

    pub(crate) fn original_main_notice(&self) -> Option<&str> {
        let message = self.message.as_str();
        (self.screen == Screen::Main
            && self.notice
            && matches!(message, NO_NEXT_GAME | NO_LEAGUE_RESULTS))
        .then_some(message)
    }

    /// [confirmed: F623 row 4, F295, onenil-archaeology 88078834] Open the club from the active manager's next fixture.
    fn open_next_opponents(&mut self) {
        let Some(world) = self.editor.campaign.world() else {
            return;
        };
        let club = world.managed_club();
        if club == 0 {
            return;
        }
        match world.next_fixture(club) {
            Some((1..=57, _, opponent, _, _)) => {
                self.teams_requested = Some(TeamsRequest::NextOpponent(opponent));
            }
            _ => {
                self.notice = true;
                self.message = NO_NEXT_GAME.into();
            }
        }
    }

    /// [confirmed: F679 sections 2 and 3] a key at the history list or the team histories.
    fn histories_key(&mut self, key: Key) {
        let (Some(screens), Some(world), Some(original)) = (
            self.histories.as_mut(),
            self.editor.campaign.world(),
            self.original.as_ref(),
        ) else {
            return;
        };
        // the first place of the last division (`DS:0002`)
        let last = original.exe.ds(2, 1).map_or(65, |b| usize::from(b[0]));
        match screens.key(world, last, key) {
            crate::team_history::Turned::Stays => self.message.clear(),
            crate::team_history::Turned::Leaves => {
                self.histories = None;
                self.screen = Screen::Main;
            }
            crate::team_history::Turned::Squad => {
                let world = self.editor.campaign.world();
                let shown = self.histories.as_ref().and_then(|h| h.team);
                self.squad_of = world.zip(shown).and_then(|(world, (first, bar))| {
                    crate::team_history::team_club(world, first, bar)
                });
                self.message.clear();
            }
        }
    }
    /// [designed:T260] A loaded world with the player's executable has the original's configuration box.
    pub fn original_configuration(&self) -> bool {
        self.original.is_some() && self.editor.campaign.world().is_some()
    }
    /// [confirmed: F229, F682] The box's keys over its six rows, round the ends: Return turns the row's setting over and
    /// on Continue leaves. `configuration_menu` is the row from 0 and stays between visits (`DS:0020`).
    fn configuration_key(&mut self, key: Key) {
        match key {
            Key::Down | Key::Right => {
                self.remembered.configuration_menu = (self.remembered.configuration_menu + 1) % 6
            }
            Key::Up | Key::Left => {
                self.remembered.configuration_menu = (self.remembered.configuration_menu + 5) % 6
            }
            Key::Home | Key::PageUp => self.remembered.configuration_menu = 0,
            Key::End | Key::PageDown => self.remembered.configuration_menu = 5,
            Key::Enter if self.remembered.configuration_menu == 5 => self.screen = Screen::Main,
            Key::Enter => {
                let Some(world) = self.editor.campaign.world() else {
                    return;
                };
                match crate::week::with_setting_turned(
                    world,
                    self.remembered.configuration_menu + 1,
                )
                .and_then(onenil_campaign::Campaign::from_world)
                {
                    Ok(campaign) => self.editor.campaign = campaign,
                    Err(e) => self.message = e,
                }
                if let Some(world) = self.editor.campaign.world() {
                    self.watch_match = crate::week::watch_match_on(world);
                }
            }
            Key::Escape => self.screen = Screen::Main,
            _ => {}
        }
    }
    fn unsupported(&mut self) {
        self.message = "This action is outside the desktop feasibility slice.".into();
    }
    /// [designed:T78] Confirmation sends the witnessed exchange to the owned
    /// worker; every other pair refuses here with readable feedback, before any
    /// engine contact. The snapshot stays read-only either way.
    fn confirm_replacement(&mut self, out_slot: usize, in_slot: usize) {
        // [T122] The watched league match admits no replacement: the original
        // made none in this match (T124), and the witnessed exchange belongs to
        // the fresh route. The read-only squad view stays open either way.
        if crate::campaign_match::profile(&self.editor.campaign)
            == Ok(crate::campaign_match::Profile::League)
        {
            self.message = "The watched league match admits no replacement.".into();
            return;
        }
        let Some(playback) = self.interval_playback.as_ref() else {
            self.message = "The owned interval is gone.".into();
            return;
        };
        let roster = &playback.timeline.snapshot.roster;
        let (w_out_slot, w_out, w_in_slot, w_in) = WITNESSED;
        let ids = (out_slot, in_slot) == (w_out_slot, w_in_slot)
            && roster.get(out_slot) == Some(&(u64::from(w_out)))
            && roster.get(in_slot) == Some(&(u64::from(w_in)));
        if !ids {
            self.message =
                "Only the witnessed Pearce/Gale exchange is admitted in this build.".into();
            return;
        }
        self.squad = None;
        self.replace_requested = true;
        self.awaiting_continuation = true;
        self.screen = Screen::Preparing;
    }
    /// [confirmed: F252 and F653 in onenil-archaeology 88078834] Return on the fixtures marks the match under the bar.
    fn turn_watch_mark(&mut self) {
        let (Some(world), Some(original)) = (self.editor.campaign.world(), self.original.as_ref())
        else {
            return;
        };
        let week = world.week().wrapping_add(1);
        let (cursor, top) = self.fixtures_at;
        self.watch_mark =
            crate::original_screen::fixture_club(&original.exe, world, week, top + cursor - 1);
    }

    /// The number of fixtures in the next week.
    fn next_week_fixtures(&self) -> Option<usize> {
        let world = self.editor.campaign.world()?;
        let original = self.original.as_ref()?;
        let week = world.week().checked_add(1)?;
        crate::original_screen::fixture_count(&original.exe, world, week)
    }
    /// [confirmed: F219 item 3, `01EF:3EE3`] the results of the week the game stands at, of the manager's division; a week
    /// that is not a league round (`DS:A26A`) says so.
    fn open_results(&mut self) {
        let Some((world, original)) = self.editor.campaign.world().zip(self.original.as_ref())
        else {
            return;
        };
        let week = world.week();
        if week == 0 || original.exe.ds(0xA26A + usize::from(week), 1) != Some(&[0]) {
            // [confirmed: F676] The row waits for one key before control returns to the main menu.
            self.notice = true;
            self.message = NO_LEAGUE_RESULTS.into();
            return;
        }
        let club = world.managed_club();
        self.results_league = if club == 0 {
            1
        } else {
            world.division(club).min(4) + 1
        };
        self.screen = Screen::WeekResults;
    }
    /// [confirmed: F642] the page the league table of a loaded original game opens on, from 0: the league of the manager's
    /// club, the first without one. The other routes open on the first.
    pub(crate) fn opening_table(&self) -> usize {
        match self.editor.campaign.world() {
            Some(world) if self.original.is_some() && world.managed_club() != 0 => {
                usize::from(world.division(world.managed_club()).min(4))
            }
            _ => 0,
        }
    }
    /// [confirmed: F644 §3, F256] a key on the cup results: the original's code or letter for it.
    fn cup_key(&mut self, key: Key) {
        let code = match key {
            Key::Escape => 1,
            Key::Enter => 2,
            Key::Up => 5,
            Key::Down => 6,
            Key::Left => 7,
            Key::Right => 8,
            Key::Home => 9,
            Key::End => 10,
            Key::PageUp => 11,
            Key::PageDown => 12,
            Key::Insert => 13,
            Key::Delete => 14,
            Key::L => b'L',
            Key::F => b'F',
            Key::U => b'U',
            Key::C => b'C',
            Key::Exhibition => b'E',
            _ => 0,
        };
        let (Some(world), Some(original)) = (self.editor.campaign.world(), self.original.as_ref())
        else {
            self.screen = Screen::Main;
            return;
        };
        match crate::cups::next_page(&original.exe, self.cup_page, code, world.week()) {
            Some(page) => self.cup_page = page,
            None => self.screen = Screen::Main,
        }
    }
    /// [confirmed: F643] the statement of a loaded original game. Leaving it counts down a week of stadium work (`2DB9`),
    /// which the engine has not yet: with work in progress the screen says so instead of opening.
    fn open_statement(&mut self) {
        let Some(world) = self.editor.campaign.world() else {
            return;
        };
        if self.original.is_none() || world.managed_club() == 0 {
            return;
        }
        self.cashflow = Some(Cashflow {
            before: world.clone(),
            row: None,
        });
        self.screen = Screen::WeekStatement;
    }
    /// [confirmed: F643] a key at the statement or at its row 25: the stadium work counts down as the screen is left, and
    /// on Insert more seats are offered.
    fn statement_key(&mut self, key: Key) {
        let code = crate::cashflow::code(key);
        let row = self.cashflow.as_ref().and_then(|shown| shown.row);
        let next = self.with_guest(|guest, m| match row {
            None => crate::cashflow::left(guest, m, code),
            Some(row) => crate::cashflow::key(guest, m, row, code),
        });
        match (next.flatten(), self.cashflow.as_mut()) {
            (Some(row), Some(shown)) => shown.row = Some(row),
            _ => {
                self.cashflow = None;
                self.screen = Screen::Main;
            }
        }
    }
    /// `change` made to the loaded game for the manager of the turn; the game is taken up again when bytes changed.
    fn with_guest<T>(
        &mut self,
        change: impl FnOnce(&mut onenil_campaign::guest::GuestWorld, usize) -> T,
    ) -> Option<T> {
        let world = self.editor.campaign.world()?;
        let exe = self.original.as_ref()?.exe.clone();
        let m = usize::from(world.manager_slot()).clamp(1, 2);
        let mut guest = onenil_campaign::guest::GuestWorld::load(
            world.save_bytes().to_vec(),
            world.league.clone(),
        )
        .ok()?
        .with_exe(exe);
        let before = guest.to_save_bytes();
        let result = change(&mut guest, m);
        let after = guest.to_save_bytes();
        if after != before {
            let changed = onenil_campaign::world::World::new(after, world.league.clone())
                .and_then(onenil_campaign::Campaign::from_world);
            match changed {
                Ok(campaign) => self.editor.campaign = campaign,
                Err(e) => self.message = e,
            }
        }
        Some(result)
    }
    /// [designed:T200] A loaded world whose manager of the turn has no club.
    pub fn without_club(&self) -> bool {
        self.editor
            .campaign
            .world()
            .is_some_and(|world| world.managed_club() == 0)
    }
    fn say_no_club(&mut self) {
        self.message = "You have no club: Players is not open.".into();
    }
    /// [designed] Supported prototype actions; original keeper/age guards preserved.
    pub fn option_available(&self, option: usize) -> bool {
        if self.editor.campaign.is_original_world() {
            return option == 7;
        }
        let Some(p) = self.editor.card().and_then(|id| self.editor.player(id)) else {
            return false;
        };
        match option {
            0 => p.club_position != 0,
            1 => p.age >= 18,
            4 | 7 => true,
            _ => false,
        }
    }
    pub fn accept_error(&mut self, id: u64, error: String) -> bool {
        if id != self.job_id
            || self.screen != Screen::Preparing
            || self.interval_playback.is_some()
            || self.awaiting_continuation
        {
            return false;
        }
        self.match_ticket = None;
        self.message = error;
        self.screen = Screen::Preparation;
        self.prepare_requested = false;
        true
    }
    /// [confirmed:T49/T102] Accept the quick board at its actual boundary.
    pub fn accept_quick(&mut self, id: u64, board: crate::quick::Board) -> bool {
        if id != self.job_id || self.screen != Screen::Preparing {
            return false;
        }
        let stage = board.stage;
        self.quick = Some(board);
        self.quick_requested = false;
        self.quick_resume_requested = false;
        self.screen = if stage == "HALF TIME" {
            Screen::HalfTime
        } else {
            Screen::FullTime
        };
        true
    }
    pub fn accept_quick_error(&mut self, id: u64, error: String) -> bool {
        if id != self.job_id {
            return false;
        }
        self.quick = None;
        self.quick_requested = false;
        self.quick_resume_requested = false;
        self.match_ticket = None;
        self.message = error;
        self.screen = Screen::Preparation;
        true
    }
    fn record_quick_league(&mut self) -> Result<String, String> {
        let board = self.quick.as_ref().ok_or("missing quick board")?;
        let ticket = self.match_ticket.take().ok_or("missing match request")?;
        let own = board.clubs[0] == self.editor.campaign.club.id;
        let goals = if own {
            [u16::from(board.score[0]), u16::from(board.score[1])]
        } else {
            [u16::from(board.score[1]), u16::from(board.score[0])]
        };
        let seed = onenil_campaign::league_campaign::LeagueSeed::pinned()?;
        let following = self.editor.campaign.next_fixture.clone();
        // [designed:T144] The board's scorer events attribute the result:
        // the scorer's name, minute, and scoring club (the board's club
        // order resolved to the club id).
        let goal_events: Vec<onenil_campaign::MatchGoal> = board
            .scorers
            .iter()
            .map(|scorer| onenil_campaign::MatchGoal {
                name: scorer.name.clone(),
                minute: u8::try_from(scorer.minute).unwrap_or(u8::MAX),
                club: board.clubs[usize::from(scorer.side)],
            })
            .collect();
        self.editor.campaign.record_league_week(
            &ticket,
            goals,
            "0AB9:EBE2",
            seed.cash.total_in,
            seed.cash.total_out,
            following.competition_code,
            following.opponent,
            following.flags,
            &following.opponent_name,
            &goal_events,
        )?;
        Ok("Result recorded. Continue through cash flow and transfer news.".into())
    }
    pub fn accept_timeline(&mut self, id: u64, timeline: Timeline) -> bool {
        if id != self.job_id
            || self.screen != Screen::Preparing
            || self.interval_playback.is_some()
            || self.awaiting_continuation
        {
            return false;
        }
        if let Err(error) = timeline.validate_markers() {
            return self.accept_error(id, error);
        }
        if !self.exhibition
            && (self.match_ticket.is_none()
                || timeline.native_return != "0AB9:EBE2"
                || timeline.frames.is_empty()
                || timeline.clubs.len() != 2
                || !timeline
                    .clubs
                    .contains(&u64::from(self.editor.campaign.club.id))
                || !timeline
                    .clubs
                    .contains(&u64::from(self.editor.campaign.next_fixture.opponent))
                || timeline.club_names
                    != [
                        self.editor.campaign.club.name.clone(),
                        self.editor.campaign.next_fixture.opponent_name.clone(),
                    ])
        {
            return self.accept_error(
                id,
                "Match output refused: fixture or completion differs.".into(),
            );
        }
        let mut playback = Playback::new(timeline);
        if let Err(e) = playback.start_or_continue() {
            return self.accept_error(id, e);
        }
        self.playback = Some(playback);
        self.pitch_frame_credit = 0;
        self.prepare_requested = false;
        self.screen = Screen::Pitch;
        true
    }
    /// [designed:T65] Keep the computed receipt visible without claiming week progression.
    /// [designed:T91] The witnessed Sevilla result names itself once recorded.
    pub fn recorded_result_text(&self) -> Option<String> {
        // [T122] The watched league result names itself once recorded: the
        // managed-club score order the campaign stores.
        if let Some(played) = self.editor.campaign.league_played.as_ref() {
            return Some(format!(
                "Result recorded: {} {}-{} {}. Continue through cash flow and transfer news.",
                self.editor.campaign.club.name,
                played.score[0],
                played.score[1],
                played.prepared.name
            ));
        }
        let (club, opponent, score, week) = match self.editor.campaign.second_fixture.as_ref() {
            Some(second) => (
                self.editor.campaign.club.name.clone(),
                second.fixture.opponent_name.clone(),
                second.score,
                second.week_index,
            ),
            None => {
                let played = self.editor.campaign.played_fixture.as_ref()?;
                (
                    self.editor.campaign.club.name.clone(),
                    played.fixture.opponent_name.clone(),
                    played.score,
                    played.week_index,
                )
            }
        };
        Some(format!(
            "Result recorded: {} {}-{} {}. F7 saves.",
            club, score[0], score[1], opponent
        ))
        .map(|text| {
            if week >= 1 && self.editor.campaign.week_index < 2 {
                format!("{text} Continue through cash flow and transfer news.")
            } else {
                text
            }
        })
    }
    fn record_completion(&mut self) -> Result<(), String> {
        let ticket = self.match_ticket.take().ok_or("missing match request")?;
        let replacement = self.pending_replacement.take();
        let condition_updates = self.pending_conditions.take();
        let playback = self.playback.as_ref().ok_or("missing match playback")?;
        if playback.phase != Phase::FullTime || playback.cursor != playback.timeline.frames.len() {
            return Err("match has not completed".into());
        }
        let score = playback.view().score.map(u16::try_from);
        let [first, second] = score;
        let native_return = playback.timeline.native_return.as_str();
        let score = [
            first.map_err(|_| "score outside native storage")?,
            second.map_err(|_| "score outside native storage")?,
        ];
        let league = !ticket.is_sevilla()
            && crate::campaign_match::profile(&self.editor.campaign)
                == Ok(crate::campaign_match::Profile::League);
        if ticket.is_sevilla() {
            // [designed:T91] The witnessed Sevilla result posts with the
            // caller's own condition outcomes; the campaign validates them
            // against its pinned record before anything commits.
            if replacement.is_some() {
                return Err("the witnessed Sevilla route admits no replacement".into());
            }
            return self.editor.campaign.record_sevilla_result(
                &ticket,
                score,
                native_return,
                condition_updates
                    .as_deref()
                    .ok_or("missing witnessed condition facts")?,
            );
        }
        if league {
            // [T122] The watched league result: T121's watched transaction,
            // exactly once, with the T102 gate totals and the unchanged
            // following fixture. The route admits no replacement.
            if replacement.is_some() {
                return Err("the watched league route admits no replacement".into());
            }
            let seed = onenil_campaign::league_campaign::LeagueSeed::pinned()?;
            let following = self.editor.campaign.next_fixture.clone();
            // [T145] The playback timeline's goal events attribute the
            // watched result, mirroring the quick route's board attribution:
            // the scorer's display name resolved through the campaign's
            // players and the witnessed league metadata (an unwitnessed
            // identity records by its id — fabricated names would be
            // dishonest), the minute from the engine event, the scoring
            // club from the scorer's own timeline club.
            let names = crate::campaign_match::league_player_names(&self.editor.campaign)?;
            let mut goal_events = Vec::new();
            for frame in &playback.timeline.frames {
                let clubs: std::collections::BTreeMap<u64, u64> = frame
                    .view
                    .players
                    .iter()
                    .map(|p| (p.player, p.club))
                    .collect();
                for event in &frame.events {
                    if event.kind != "goal" {
                        continue;
                    }
                    let id = event.native["player"]
                        .as_u64()
                        .ok_or("goal event without a player")?;
                    let minute = event.native["minute"]
                        .as_u64()
                        .ok_or("goal event without a minute")?;
                    let club = *clubs.get(&id).ok_or("goal scorer outside the match view")?;
                    let name = names
                        .get(&u16::try_from(id).map_err(|_| "player id outside native storage")?)
                        .cloned()
                        .unwrap_or_else(|| format!("#{id}"));
                    goal_events.push(onenil_campaign::MatchGoal {
                        name,
                        minute: u8::try_from(minute).unwrap_or(u8::MAX),
                        club: u16::try_from(club).map_err(|_| "club id outside native storage")?,
                    });
                }
            }
            return self.editor.campaign.record_league_watched(
                &ticket,
                score,
                native_return,
                seed.cash.total_in,
                seed.cash.total_out,
                following.competition_code,
                following.opponent,
                following.flags,
                &following.opponent_name,
                &goal_events,
            );
        }
        match replacement {
            // [designed:T78] One campaign transaction: result ticket plus the
            // researched persisted roster exchange (archaeology T80 policy).
            Some(replacement) => self.editor.campaign.record_match_with_replacement(
                &ticket,
                score,
                native_return,
                replacement.out_slot,
                replacement.in_slot,
                u16::try_from(replacement.out_id)
                    .map_err(|_| "player id outside native storage")?,
                u16::try_from(replacement.in_id).map_err(|_| "player id outside native storage")?,
            ),
            None => self
                .editor
                .campaign
                .record_match(&ticket, score, native_return),
        }
    }
    pub(crate) fn clear_match(&mut self) {
        self.match_ticket = None;
        self.playback = None;
        self.interval_playback = None;
        self.resume_requested = false;
        self.replace_requested = false;
        self.replace_sent = false;
        self.squad = None;
        self.pending_replacement = None;
        self.pending_conditions = None;
        self.awaiting_continuation = false;
        self.request_campaign = None;
        self.prepare_requested = false;
        self.quick = None;
        self.quick_requested = false;
        self.quick_resume_requested = false;
        self.exhibition = false;
    }
    pub fn tick(&mut self) {
        // [designed:T250] the existing speed keys set the turns shown a tick: at 22, a pass of the match loop
        if self.screen == Screen::Watched {
            if let Some(shown) = self.watched.as_mut() {
                shown.forward(usize::from(self.speed));
            }
            return;
        }
        if self.screen != Screen::Pitch {
            return;
        }
        // [designed: T276] Each of the 24 levels is a fraction of the seeded pitch's maximum rate.
        // Keep the remaining fraction across steps so the slowest levels take effect too.
        let divisor = usize::from(MAX_PLAYBACK_SPEED);
        let credit = self.pitch_frame_credit + MAX_PITCH_FRAMES_PER_TICK * usize::from(self.speed);
        self.pitch_frame_credit = credit % divisor;
        let frames = credit / divisor;
        if frames == 0 {
            return;
        }
        let phase = if let Some(p) = self.interval_playback.as_mut() {
            p.step(frames).map(|_| p.phase)
        } else if let Some(p) = self.playback.as_mut() {
            p.step(frames).map(|_| p.phase)
        } else {
            return;
        };
        match phase {
            Err(error) => {
                self.message = error;
                self.screen = Screen::Bench;
            }
            Ok(Phase::HalfTime) => self.screen = Screen::HalfTime,
            Ok(Phase::FullTime) => self.screen = Screen::FullTime,
            _ => (),
        }
    }
    pub fn key(&mut self, key: Key) {
        // [designed:T203] a past season is only looked at: no save, load, quit or week of it
        if self.live.is_some() && matches!(key, Key::F7 | Key::F9 | Key::F10 | Key::Exhibition) {
            return;
        }
        self.route_key(key);
        if self.live.is_some() {
            self.save_requested = false;
            self.play_week_requested = false;
            self.prepare_requested = false;
            // its screens are left to the viewer's menu, not to the main menu
            if self.screen == Screen::Main {
                self.screen = Screen::Season;
            }
        }
    }
    fn route_key(&mut self, key: Key) {
        if self.screen == Screen::MatchBoard {
            self.match_key = Some(onenil_season::watch::Key::F9);
            return;
        }
        if self.screen == Screen::MatchNotice {
            self.match_key = Some(match_key(key).unwrap_or(onenil_season::watch::Key::F9));
            return;
        }
        // [designed:T253] the week waits at the team screen: its keys are the original's
        if matches!(self.screen, Screen::TeamScreen | Screen::MatchSelection) {
            self.match_key = self.match_key.or_else(|| team_key(key));
            return;
        }
        // [designed:T202] the week waits for this box: its keys answer it and do nothing else
        if self.screen == Screen::Asked {
            if self.reply.is_none() {
                self.reply = self.asked.as_mut().and_then(|dialog| dialog.key(key));
            }
            return;
        }
        // [confirmed: W033] "hit any key" dismisses the notice; it does not also
        // act on the menu underneath.
        if self.notice {
            self.notice = false;
            self.message.clear();
            return;
        }
        // [designed:T250] the match is already computed: Left and Right set the speed, Return or Esc goes to the result,
        // then on to the next match or the menu, keeping the week's message. [confirmed: F634] the view is not switched.
        // [confirmed: F635 §4] the statistics of half time and of full time take any key, the result row any key too.
        if self.screen == Screen::Watched {
            use crate::watched::Shown;
            // [confirmed: F634 §2, `0AB9:E1AB`, `0B53`] the window draws and scrolls the event list over play or the result.
            if let Some(shown) = self.watched.as_mut() {
                if shown.dismiss_replacement() || shown.events_key(key) {
                    return;
                }
            }
            // [designed: T253] a match being played takes the original's keys; End, which it does not read, asks for the
            // result. Left and Right set the window's speed too.
            if let Some(shown) = self.watched.as_mut().filter(|w| w.is_live()) {
                use onenil_season::watch::{At, Key as Match};
                let wait = shown.waits().map(|(at, _, number)| (at, number));
                let at = wait.map(|(at, _)| at);
                // [confirmed: F634 §2] F10 at a poll in play exits the program immediately.
                if key == Key::F10
                    && shown.shown == Shown::Play
                    && matches!(at, None | Some(At::Play))
                {
                    self.close_requested = true;
                    return;
                }
                // [confirmed: F672 §4] the result screen's keys: `Return` the team screen, `Space` the events (above), any
                // other leaves. The window's own keys stay its own
                if at == Some(At::Result)
                    && !matches!(key, Key::Left | Key::Right | Key::F7 | Key::F9 | Key::F10)
                {
                    // [confirmed: the listing `E1C4`] `P` leaves the screen standing
                    let pressed = match key {
                        Key::Enter => Match::Return,
                        Key::Space => Match::Space,
                        Key::P => Match::P,
                        _ => Match::Esc,
                    };
                    if pressed == Match::Esc {
                        shown.leaving();
                    }
                    shown.press(pressed);
                    return;
                }
                if shown.shown == Shown::Play || at.is_some_and(|at| at != At::Result) {
                    let waits = at.is_some();
                    let pressed = match at {
                        Some(At::Screen | At::Selection) => team_key(key),
                        _ => match_key(key),
                    };
                    match (key, pressed) {
                        (Key::End, _) if !waits => {
                            shown.leave();
                        }
                        (_, Some(pressed)) => {
                            if let Some((at @ (At::Notice | At::Selection), number)) = wait {
                                if let Some(feed) = shown.feed() {
                                    feed.press_at(at, number, pressed);
                                }
                                return;
                            }
                            shown.press(pressed);
                            if matches!(at, None | Some(At::Play))
                                && matches!(key, Key::Up | Key::Down)
                            {
                                shown.turn_view(key == Key::Down);
                            }
                            if !waits && key == Key::Right {
                                self.speed = self.speed.saturating_add(1).min(MAX_PLAYBACK_SPEED);
                            } else if !waits && key == Key::Left {
                                self.speed = self.speed.saturating_sub(1).max(1);
                            }
                        }
                        _ => {}
                    }
                    return;
                }
            }
            let shown = self.watched.as_ref().map(|w| w.shown);
            let key = match (shown, key) {
                (_, Key::Left | Key::Right | Key::F7 | Key::F9 | Key::F10) => key,
                (Some(Shown::Statistics(_)), _) => Key::Enter,
                (Some(Shown::Result), _) => Key::Enter,
                _ => key,
            };
            match key {
                Key::Right => self.speed = self.speed.saturating_add(1).min(MAX_PLAYBACK_SPEED),
                Key::Left => self.speed = self.speed.saturating_sub(1).max(1),
                // [confirmed: F638 §6.2, the board's "display" keys; F647] how the players show
                Key::Up | Key::Down => {
                    if let Some(shown) = self.watched.as_mut() {
                        shown.turn_view(key == Key::Down);
                    }
                }
                Key::Enter | Key::Escape => {
                    if !self.watched.as_mut().is_some_and(|shown| shown.leave()) {
                        self.watched = None;
                        self.screen = Screen::Main;
                    }
                }
                _ => {}
            }
            return;
        }
        self.message.clear();
        // [designed:T202] the squad screen keeps its own keys
        if self.screen == Screen::Market {
            self.market_key(key);
            return;
        }
        if self.screen == Screen::Hiring {
            self.staff_key(key);
            return;
        }
        if self.screen == Screen::Teams {
            self.teams_key(key);
            return;
        }
        if self.screen == Screen::Squad {
            self.squad_key(key);
            return;
        }
        // [designed:T209] the new game's prompts have keys of their own
        if self.screen == Screen::NewGame {
            self.new_game_key(key);
            return;
        }
        match self.screen {
            Screen::NewGame | Screen::Squad | Screen::Market | Screen::Hiring | Screen::Teams => {}
            // [confirmed: F236] Y answers Yes, N and Escape answer No.
            Screen::Startup => match key {
                Key::Y => self.startup_load_requested = true,
                Key::N | Key::Escape => self.startup_new_requested = true,
                _ => (),
            },
            // [confirmed: W033] Down moves to DIVISION ONE, Up returns; the
            // capture exercises one step in each direction, so the edges clamp.
            // [confirmed: F642, `06E8:0000`, `232A:0EC4`] a loaded game drawn from its own executable: the keys step the
            // five pages, round; Home and End go to the first and the last; any other key shows the page again
            Screen::LeagueTables
                if self.original.is_some() && self.editor.campaign.is_original_world() =>
            {
                match key {
                    Key::Escape => self.screen = Screen::Main,
                    Key::Up | Key::Left | Key::PageUp | Key::Delete => {
                        self.league_division = (self.league_division + 4) % 5;
                    }
                    Key::Down | Key::Right | Key::PageDown | Key::Enter => {
                        self.league_division = (self.league_division + 1) % 5;
                    }
                    Key::Home => self.league_division = 0,
                    Key::End => self.league_division = 4,
                    _ => {}
                }
            }
            Screen::LeagueTables => match key {
                Key::Up => self.league_division = self.league_division.saturating_sub(1),
                Key::Down => {
                    let last = if self.editor.campaign.is_original_world() {
                        4
                    } else {
                        1
                    };
                    self.league_division = (self.league_division + 1).min(last);
                }
                Key::Escape => self.screen = Screen::Main,
                _ => (),
            },
            // handled above: it keeps the week's message
            Screen::Watched => {}
            Screen::LeagueResults => match key {
                Key::Escape => self.screen = Screen::Main,
                _ => (),
            },
            // [confirmed: F238] The startup list uses the season selector's keys.
            Screen::SavedGames if self.startup_save_view.is_some() => {
                if key == Key::Enter {
                    self.load_requested = true;
                } else if let Some((top, row)) = self.startup_save_view.as_mut() {
                    crate::new_game::list_key(key, self.load_entries.len(), top, row);
                    self.load_index = *top + *row - 2;
                }
            }
            // [designed] The desktop shortcut chooser keeps its own controls.
            Screen::SavedGames => match key {
                Key::Up => self.load_index = self.load_index.saturating_sub(1),
                Key::Down => {
                    self.load_index =
                        (self.load_index + 1).min(self.load_entries.len().saturating_sub(1))
                }
                Key::Enter => self.load_requested = true,
                // [confirmed] T43/r0003 step14: Escape keeps the selected save open.
                Key::Escape => (),
                // [designed] Native shortcut cancellation, not a DOS key claim.
                Key::F9 => {
                    self.screen = Screen::Main;
                    self.load_entries.clear();
                }
                _ => (),
            },
            Screen::Main => match key {
                // [confirmed: F623 row 11, F228] Weekly fixtures: the next week's; an empty list opens nothing.
                Key::Enter
                    if self.menu == 9
                        && self.editor.campaign.is_original_world()
                        && self.original.is_some() =>
                {
                    if self.next_week_fixtures().is_some_and(|count| count > 0) {
                        self.fixtures_at = (1, 1);
                        self.screen = Screen::WeekFixtures;
                    }
                }
                // [confirmed: F623 row 9, F219] League results: the last week's, or the original's message.
                Key::Enter
                    if self.menu == 7
                        && self.editor.campaign.is_original_world()
                        && self.original.is_some() =>
                {
                    self.open_results();
                }
                // [confirmed: F253] Insert steps the main screen's middle view.
                Key::Insert if self.editor.campaign.is_original_world() => {
                    self.remembered.club_view =
                        crate::original_screen::next_view(self.remembered.club_view);
                }
                // [confirmed: archaeology F623] without a club the original takes neither Players (row 3) nor the space bar, and
                // says nothing; here the refusal is said.
                Key::Enter if self.menu == 1 && self.without_club() => self.say_no_club(),
                Key::Space if self.without_club() => {
                    self.menu = 1;
                    self.say_no_club();
                }
                Key::Space => {
                    // [confirmed:T69 UI main-return, retained by T66] The
                    // shortcut selects Players; Escape keeps that main item.
                    self.menu = 1;
                    self.players();
                }
                // [designed:T199] PLAY NEXT GAME in a world session runs the native week.
                Key::Enter if self.editor.campaign.is_original_world() && self.menu == 0 => {
                    self.play_week_requested = true;
                }
                // [confirmed: F681 section 1, F623] Transfer market
                Key::Enter
                    if self.editor.campaign.is_original_world()
                        && self.original.is_some()
                        && self.menu == 3 =>
                {
                    self.market_requested = true;
                }
                // [confirmed: F682] Other teams
                Key::Enter
                    if self.editor.campaign.is_original_world()
                        && self.original.is_some()
                        && self.menu == 14 =>
                {
                    self.teams_requested = Some(TeamsRequest::OtherTeams);
                }
                // [confirmed: F523, F682] New staff
                Key::Enter
                    if self.editor.campaign.is_original_world()
                        && self.original.is_some()
                        && self.menu == 5 =>
                {
                    self.staff_requested = true;
                }
                // [confirmed: F681 section 2, F623] Use scout
                Key::Enter
                    if self.editor.campaign.is_original_world()
                        && self.original.is_some()
                        && self.menu == 4 =>
                {
                    self.market_requested = true;
                    self.scout_requested = true;
                }
                Key::Enter if self.menu == 2 && self.original_configuration() => {
                    self.open_next_opponents();
                }
                // [confirmed: F639 §3, F623] T opens the team's tactics.
                Key::T if self.original_configuration() => {
                    if self.without_club() {
                        self.say_no_club();
                    } else {
                        self.squad_requested = true;
                        self.tactics_requested = true;
                    }
                }
                // [confirmed: F679 section 2] a loaded original game has the original's lists
                Key::Enter if self.menu == 12 && self.original_configuration() => {
                    self.histories = Some(crate::team_history::Histories::default());
                    self.screen = Screen::TeamHistory;
                }
                Key::Enter if self.editor.campaign.is_original_world() && self.menu == 13 => {
                    self.open_history()
                }
                Key::Enter
                    if self.editor.campaign.is_original_world()
                        && ![1, 6, 7, 8, 10, 11, 15, 16].contains(&self.menu) =>
                {
                    self.message = "This seeded/captured route is unavailable for the loaded original world in T165."
                        .into();
                }
                // [confirmed: F643] the menu's Cashflow, row 18
                // [confirmed: F256] the menu's Cup results opens on page 1
                Key::Enter
                    if self.editor.campaign.is_original_world()
                        && self.original.is_some()
                        && self.menu == 8 =>
                {
                    self.cup_page = 1;
                    self.screen = Screen::CupResults;
                }
                Key::Enter if self.editor.campaign.is_original_world() && self.menu == 16 => {
                    self.open_statement()
                }
                Key::Enter if self.menu == 0 => {
                    self.exhibition = false;
                    self.screen = Screen::Preparation;
                }
                // [confirmed: F466 §2] E has no action on the original main menu.
                Key::Exhibition if self.editor.campaign.is_original_world() => {}
                Key::Exhibition => {
                    self.exhibition = true;
                    self.screen = Screen::Preparation;
                    self.preparation_menu = 2;
                }
                Key::Enter if self.menu == 1 => self.players(),
                // [confirmed: W033] League tables opens the unplayed division
                // table; League results reports the captured empty notice.
                Key::Enter if self.menu == 6 => {
                    self.league_division = self.opening_table();
                    self.screen = Screen::LeagueTables;
                }
                // [confirmed:T52 W049] The staff browser.
                Key::Enter if self.menu == 5 => {
                    self.staff = crate::staff::Browser::new();
                    self.screen = Screen::Staff;
                }
                // [confirmed:T139 F132] The Other-teams browser: the
                // witnessed route is fourteen Downs then Enter; it opens on
                // the Premier division at Blackburn R.
                Key::Enter if self.menu == 14 => {
                    self.other_teams = crate::other_teams::Browser::new();
                    self.screen = Screen::OtherTeams;
                }
                // [confirmed:T54 W043/W056] Statistics: before the campaign's
                // fourth played fixture (the League Cup Round 1 - F133) the
                // slot shows the witnessed prerequisite message; after it the
                // populated screen opens.
                // [designed:T260] the Fixture list is the clubs' browser with a club's weeks
                Key::Enter if self.menu == 10 && self.editor.campaign.is_original_world() => {
                    self.teams_requested = Some(TeamsRequest::FixtureList);
                }
                Key::Enter if self.menu == 11 => self.open_statistics(),
                // [confirmed:T50 W036/W037] The transfer market's witnessed
                // viewport; only the recorded player's terms are known (T128).
                Key::Enter if self.menu == 3 => {
                    self.market = crate::market::Market::new();
                    self.screen = Screen::TransferMarket;
                }
                // [confirmed:T49 W031] Game configuration opens the settings
                // panel; only the Watch match switch changes in this build.
                Key::Enter if self.menu == 15 => {
                    // [designed:T260] the original's box keeps its row between visits
                    if !self.original_configuration() {
                        self.remembered.configuration_menu = 0;
                    }
                    self.screen = Screen::Configuration;
                }
                // [confirmed:T102] The played league shows the round's results
                // instead of the unplayed empty notice; the watched 2-1 shows
                // the T121 projection (T122).
                Key::Enter
                    if self.menu == 7
                        && crate::played_league::for_campaign(&self.editor.campaign).is_some() =>
                {
                    self.screen = Screen::LeagueResults;
                }
                Key::Enter if self.menu == 7 => {
                    self.notice = true;
                    self.message = onenil_campaign::league_display::league_display()
                        .map(|display| display.empty_results)
                        .unwrap_or_else(|error| error);
                }
                // [confirmed:T53 W043] The recorded statistics prerequisite:
                // the notice is the only recorded state, in every state this
                // build can reach (league match #4 never happens).
                Key::Enter if self.menu == 11 => {
                    self.notice = true;
                    self.message = crate::team_history::Screens::pinned()
                        .map(|screens| screens.statistics_refusal)
                        .unwrap_or_else(|error| error);
                }
                // [confirmed:T53 W044] The recorded transfer-history page and
                // the three recorded team panels, only at the state the
                // capture witnesses: before any week and with no purchase or
                // hire staged, whose panels and rows are then unwitnessed.
                Key::Enter if self.menu == 12 => {
                    let campaign = &self.editor.campaign;
                    if campaign.week_index == 0
                        && campaign.purchase.is_none()
                        && campaign.scout.is_none()
                    {
                        self.team_history = crate::team_history::Browser::new();
                        self.screen = Screen::TeamHistory;
                    } else {
                        self.message = "The history screens are recorded only before the first week; a played week or a staged purchase or hire is not recorded.".into();
                    }
                }
                // [confirmed:T53 W045] The recorded seasonal prerequisite; no
                // completed season is reachable in this build.
                Key::Enter if self.menu == 13 => {
                    self.notice = true;
                    self.message = crate::team_history::Screens::pinned()
                        .map(|screens| screens.seasonal_refusal)
                        .unwrap_or_else(|error| error);
                }
                Key::F7 => self.save_requested = true,
                Key::F9 => {
                    self.load_requested = true;
                }
                Key::F10 => self.screen = Screen::Quit,
                _ => match round_menu(key, self.menu, 17) {
                    Some(row) => self.menu = row,
                    None => self.unsupported(),
                },
            },
            // [confirmed:T50, designed:T128] The witnessed market. The keys
            // are the original's; a bid or a contract the records do not
            // witness is diagnosed, never invented.
            Screen::TransferMarket => match self.market.key(key) {
                crate::market::Action::Leave => self.screen = Screen::Main,
                crate::market::Action::Purchase => {
                    let viewport = self.market.viewport();
                    if let Err(error) = self.editor.campaign.record_purchase(
                        &viewport.player,
                        viewport.offer.accepted as i32,
                        viewport.contract.signing_on_fee,
                        viewport.contract.length,
                        viewport.contract.wage,
                    ) {
                        self.market.stage = crate::market::Stage::Contract;
                        self.market.message = error;
                    }
                }
                crate::market::Action::None => (),
            },
            // [confirmed:T52, designed:T130] The recorded staff pages and the
            // one witnessed hire; everything else is diagnosed.
            // [confirmed:T139 F132] The Other-teams browser: both lists wrap
            // at their Down-16 ends, the Right/Left switch preserves each
            // division's cursor, the club view is witnessed for Manchester
            // City only, and everything unwitnessed refuses.
            Screen::OtherTeams => match self.other_teams.key(key) {
                crate::other_teams::Action::Leave => self.screen = Screen::Main,
                crate::other_teams::Action::None => (),
            },
            // [confirmed:T54 W043/W056] The statistics screen: the locked
            // prerequisite dismisses on any key; the populated screen's
            // division keys advance and return, Escape exits.
            Screen::Statistics => {
                if self.statistics_locked {
                    self.statistics_locked = false;
                    self.screen = Screen::Main;
                } else if self.original_configuration() {
                    match crate::statistics::turned(self.statistics_division, key) {
                        Some(division) => self.statistics_division = division,
                        None => self.screen = Screen::Main,
                    }
                } else {
                    match self.statistics.key(key) {
                        crate::other_teams::Action::Leave => self.screen = Screen::Main,
                        crate::other_teams::Action::None => (),
                    }
                }
            }
            Screen::Staff => match self.staff.key(key) {
                crate::staff::Action::Leave => self.screen = Screen::Main,
                crate::staff::Action::Hire(_) => {
                    let candidate = self.staff.pages().candidate.clone();
                    if let Err(error) = self.editor.campaign.record_scout_hire(
                        &candidate.name,
                        &candidate.country,
                        &candidate.rating,
                        candidate.cost_per_game,
                        candidate.signing_on_fee,
                    ) {
                        self.staff.hired = false;
                        self.staff.message = error;
                    }
                }
                crate::staff::Action::None => (),
            },
            // [confirmed:T53 W044] The recorded transfer-history page and the
            // three recorded team panels; unrecorded directions clamp.
            Screen::TeamHistory if self.histories.is_some() => self.histories_key(key),
            Screen::TeamHistory => match self.team_history.key(key) {
                crate::team_history::Action::Leave => self.screen = Screen::Main,
                crate::team_history::Action::None => (),
            },
            Screen::Players => match key {
                Key::Up | Key::Down => {
                    let (i, reserve) = match self.editor.selected {
                        Location::First(i) => (i, false),
                        Location::Reserve(i) => (i, true),
                    };
                    let next = if key == Key::Down {
                        (i + 1).min(19)
                    } else {
                        i.saturating_sub(1)
                    };
                    self.editor
                        .select(if reserve {
                            Location::Reserve(next)
                        } else {
                            Location::First(next)
                        })
                        .unwrap();
                    if !reserve {
                        self.remembered_first = next;
                    }
                }
                Key::Left | Key::Right => {
                    let at = match self.editor.selected {
                        Location::First(i) => {
                            self.remembered_first = i;
                            Location::Reserve(0)
                        }
                        Location::Reserve(_) => Location::First(self.remembered_first),
                    };
                    self.editor.select(at).unwrap();
                }
                Key::Insert => {
                    self.editor.panel = if self.editor.panel == Panel::Skills {
                        Panel::Details
                    } else {
                        Panel::Skills
                    }
                }
                Key::Enter => {
                    let result = if self.editor.carried_player().is_some() {
                        self.editor.place()
                    } else {
                        self.editor.pick()
                    };
                    if let Err(e) = result {
                        self.message = e;
                    }
                }
                Key::Escape => {
                    if self.editor.carried_player().is_some() {
                        self.editor.cancel();
                    } else {
                        self.screen = self.caller;
                    }
                }
                Key::Space
                    if self.editor.carried_player().is_none() && self.editor.card().is_some() =>
                {
                    self.editor.panel = Panel::Details;
                    self.screen = Screen::Options
                }
                _ => self.unsupported(),
            },
            // handled above
            Screen::WeekNews => {}
            // handled above
            Screen::CupDraw
            | Screen::FriendlyNotice
            | Screen::Honours
            | Screen::Promoted
            | Screen::Relegated => {}
            // answered above
            Screen::Asked
            | Screen::TeamScreen
            | Screen::MatchBoard
            | Screen::MatchNotice
            | Screen::MatchSelection => {}
            // [confirmed: F228 item 4, F252, F558 item 1] the keys move the list, Esc leaves, and Return toggles the watch mark.
            Screen::WeekFixtures => {
                use crate::original_screen::Step;
                let step = match key {
                    Key::Escape => {
                        self.screen = Screen::Main;
                        return;
                    }
                    Key::Enter => {
                        self.turn_watch_mark();
                        return;
                    }
                    Key::Up => Step::Up,
                    Key::Down => Step::Down,
                    Key::PageUp => Step::PageUp,
                    Key::PageDown => Step::PageDown,
                    Key::Home => Step::Home,
                    Key::End => Step::End,
                    _ => return,
                };
                let count = self.next_week_fixtures().unwrap_or(0);
                let (mut cursor, mut top) = self.fixtures_at;
                crate::original_screen::navigate(&mut cursor, &mut top, step, 16, count);
                self.fixtures_at = (cursor, top);
            }
            // [confirmed: F644 §3] the keys of the eleven pages
            Screen::CupResults => self.cup_key(key),
            Screen::WeekStatement => self.statement_key(key),
            // [confirmed: F219 §3, F642] `06E8:0000` translates these keys before the round step.
            Screen::WeekResults => {
                let key = match key {
                    Key::Escape => {
                        self.screen = Screen::Main;
                        return;
                    }
                    Key::PageUp | Key::Delete | Key::Backspace => Key::Up,
                    Key::PageDown | Key::Enter => Key::Down,
                    key => key,
                };
                if let Some(division) = round_menu(key, usize::from(self.results_league - 1), 5) {
                    self.results_league = division as u8 + 1;
                }
            }
            Screen::Configuration if self.original_configuration() => self.configuration_key(key),
            Screen::Configuration => match key {
                Key::Up => {
                    self.remembered.configuration_menu =
                        self.remembered.configuration_menu.saturating_sub(1)
                }
                Key::Down => {
                    self.remembered.configuration_menu =
                        (self.remembered.configuration_menu + 1).min(5)
                }
                Key::Enter if self.remembered.configuration_menu == 0 => {
                    self.watch_match = !self.watch_match;
                }
                Key::Enter => self.message = "Only Watch match changes in this build.".into(),
                Key::Escape => self.screen = Screen::Main,
                _ => self.unsupported(),
            },
            // [confirmed] B271 disables the fifth Mark selection in management (0D91=0).
            Screen::Instructions => match key {
                Key::Up => self.instruction = self.instruction.saturating_sub(1),
                Key::Down => self.instruction = (self.instruction + 1).min(3),
                Key::Escape => self.screen = Screen::Options,
                Key::Insert => {
                    self.editor.panel = Panel::Skills;
                    self.screen = Screen::Options;
                }
                Key::Enter if self.instruction == 0 => {
                    if let Some(id) = self.editor.card() {
                        if let Err(e) = self.editor.campaign.cycle_goalkeeper_positioning(id) {
                            self.message = e;
                        }
                    }
                }
                _ => self.message = "This instruction action is unavailable in this slice.".into(),
            },
            Screen::Options => match key {
                Key::Insert => {
                    self.editor.panel = if self.editor.panel == Panel::Details {
                        Panel::Skills
                    } else {
                        Panel::Details
                    }
                }
                Key::Up => self.option = self.option.saturating_sub(1),
                Key::Down => self.option = (self.option + 1).min(7),
                Key::Escape => self.screen = Screen::Players,
                Key::Enter if self.option == 7 => self.screen = Screen::Players,
                Key::Enter if self.option == 0 || self.option == 1 => {
                    if let Some(id) = self.editor.card() {
                        let result = if self.option == 0 {
                            self.editor.campaign.reposition(id)
                        } else {
                            self.editor.campaign.restore_club_position(id)
                        };
                        if let Err(e) = result {
                            self.message = e;
                        }
                    }
                }
                Key::Enter if self.option == 4 => {
                    self.editor.panel = Panel::Details;
                    self.screen = Screen::Instructions;
                }
                Key::Enter => {
                    self.message = "This player action is unavailable in this slice.".into()
                }
                _ => self.unsupported(),
            },
            Screen::Preparation | Screen::Bench => match key {
                Key::Space if self.screen == Screen::Bench && self.interval_halftime() => {
                    // [designed:T78] The original W028 bench: SPACE opens the squad
                    // view over the owned interval snapshot. Read-only until confirm.
                    self.squad = Some(SquadSelection {
                        highlight: WITNESSED.0,
                        picked: None,
                    });
                    self.screen = Screen::MatchSquad;
                }
                Key::Up => self.preparation_menu = self.preparation_menu.saturating_sub(1),
                Key::Down => self.preparation_menu = (self.preparation_menu + 1).min(3),
                Key::Space if self.screen == Screen::Preparation && !self.exhibition => {
                    self.players()
                }
                Key::Exhibition if self.screen == Screen::Preparation => {
                    self.exhibition = true;
                    self.preparation_menu = 2;
                }
                Key::Enter if self.preparation_menu == 2 => {
                    if self.screen == Screen::Preparation {
                        if !self.exhibition {
                            if self.editor.carried_player().is_some() {
                                self.message =
                                    "Finish or cancel the pending player move first.".into();
                                return;
                            }
                            if let Err(error) =
                                crate::campaign_match::validate(&self.editor.campaign)
                            {
                                self.message = error;
                                return;
                            }
                        }
                        self.match_ticket = if self.exhibition {
                            None
                        } else {
                            match self.editor.campaign.match_ticket() {
                                Ok(ticket) => Some(ticket),
                                Err(error) => {
                                    self.message = error;
                                    return;
                                }
                            }
                        };
                        self.playback = None;
                        self.interval_playback = None;
                        self.resume_requested = false;
                        self.awaiting_continuation = false;
                        if !self.exhibition
                            && crate::campaign_match::profile(&self.editor.campaign)
                                == Ok(crate::campaign_match::Profile::League)
                        {
                            self.quick = None;
                            self.request_campaign = None;
                            self.job_id += 1;
                            if self.watch_match {
                                // [T122] The watched league route: the live
                                // worker prepares the native watched session
                                // from the T119 admission (F124 parity).
                                self.request_campaign = Some(self.editor.campaign.clone());
                                self.prepare_requested = true;
                            } else {
                                // [confirmed:T49/T102] Watch off keeps the
                                // witnessed quick 2-0 at its real boundary.
                                self.quick_requested = true;
                            }
                            self.screen = Screen::Preparing;
                            return;
                        }
                        self.request_campaign = if self.exhibition {
                            None
                        } else {
                            Some(self.editor.campaign.clone())
                        };
                        self.job_id += 1;
                        self.prepare_requested = true;
                        self.screen = Screen::Preparing;
                    } else {
                        if self
                            .interval_playback
                            .as_ref()
                            .is_some_and(|p| p.phase == Phase::HalfTime)
                        {
                            self.resume_requested = true;
                            self.awaiting_continuation = true;
                            self.screen = Screen::Preparing;
                            return;
                        }
                        if let Some(p) = self.playback.as_mut() {
                            if p.phase == Phase::HalfTime {
                                let _ = p.start_or_continue();
                            }
                        }
                        self.screen = Screen::Pitch;
                    }
                }
                Key::Escape if self.screen == Screen::Preparation => {
                    self.exhibition = false;
                    self.screen = Screen::Main;
                }
                _ => self.unsupported(),
            },
            Screen::Preparing => {
                if key == Key::Escape {
                    self.job_id += 1;
                    self.match_ticket = None;
                    self.request_campaign = None;
                    self.interval_playback = None;
                    self.playback = None;
                    self.resume_requested = false;
                    self.replace_requested = false;
                    self.replace_sent = false;
                    self.awaiting_continuation = false;
                    self.prepare_requested = false;
                    self.quick = None;
                    self.quick_requested = false;
                    self.quick_resume_requested = false;
                    self.screen = Screen::Preparation;
                }
            }
            Screen::Pitch => match key {
                Key::Space => {
                    self.history_top = self
                        .history_lines()
                        .len()
                        .saturating_sub(crate::history::PAGE_LINES);
                    self.screen = Screen::History;
                }
                Key::Escape | Key::Enter => {
                    self.preparation_menu = 2;
                    self.screen = Screen::Bench;
                }
                Key::Right => self.speed = self.speed.saturating_add(1).min(MAX_PLAYBACK_SPEED),
                Key::Left => self.speed = self.speed.saturating_sub(1).max(1),
                _ => self.unsupported(),
            },
            Screen::History => {
                let end = self
                    .history_lines()
                    .len()
                    .saturating_sub(crate::history::PAGE_LINES);
                self.history_top = self.history_top.min(end);
                match key {
                    Key::Up => self.history_top = self.history_top.saturating_sub(1),
                    Key::Down => self.history_top = self.history_top.saturating_add(1).min(end),
                    Key::PageUp => {
                        self.history_top =
                            self.history_top.saturating_sub(crate::history::PAGE_LINES)
                    }
                    Key::PageDown => {
                        self.history_top = self
                            .history_top
                            .saturating_add(crate::history::PAGE_LINES)
                            .min(end)
                    }
                    Key::Home => self.history_top = 0,
                    Key::End => self.history_top = end,
                    Key::Space | Key::Escape => self.screen = Screen::Pitch,
                    _ => self.unsupported(),
                }
            }
            // [designed:T78] The interval squad view: W028 pick/put-here keys
            // over the read-only snapshot; only the witnessed exchange is admitted.
            Screen::MatchSquad => {
                let Some(squad) = self.squad.as_mut() else {
                    self.screen = Screen::Bench;
                    return;
                };
                match key {
                    Key::Up => squad.highlight = squad.highlight.saturating_sub(1),
                    Key::Down => squad.highlight = (squad.highlight + 1).min(19),
                    Key::Left | Key::Right => {
                        let row = if squad.highlight < 11 {
                            squad.highlight.min(8)
                        } else {
                            squad.highlight - 11
                        };
                        squad.highlight = if squad.highlight < 11 { 11 + row } else { row };
                    }
                    Key::Enter if squad.picked.is_none() => {
                        if squad.highlight >= 11 {
                            self.message = "Pick a first-team player first.".into();
                            return;
                        }
                        squad.picked = Some(squad.highlight);
                    }
                    Key::Enter if squad.highlight < 11 => {
                        self.message = "Choose a bench player to put here.".into();
                    }
                    Key::Enter => {
                        let out_slot = squad.picked.unwrap_or_default();
                        let in_slot = squad.highlight;
                        self.confirm_replacement(out_slot, in_slot);
                    }
                    Key::Escape => {
                        if squad.picked.is_some() {
                            squad.picked = None;
                        } else {
                            self.squad = None;
                            self.screen = Screen::Bench;
                        }
                    }
                    _ => self.unsupported(),
                }
            }
            Screen::HalfTime => {
                if self.quick.is_some() {
                    // [confirmed:T49] The quick result stops at halftime; the
                    // next key resumes the same match.
                    self.quick_resume_requested = true;
                    self.screen = Screen::Preparing;
                    return;
                }
                self.preparation_menu = 2;
                self.screen = Screen::Bench;
            }
            Screen::FullTime => {
                if self.quick.is_some() {
                    self.message = match self.record_quick_league() {
                        Ok(text) => {
                            self.quick = None;
                            self.screen = Screen::CashFlow;
                            text
                        }
                        Err(error) => {
                            self.quick = None;
                            self.screen = Screen::Main;
                            error
                        }
                    };
                    return;
                }
                self.message = if self.exhibition {
                    self.screen = Screen::Main;
                    "Exhibition complete. No campaign result was posted.".into()
                } else {
                    match self.record_completion() {
                        Ok(()) => {
                            // [designed:T80] The W030 tail: the recorded result is
                            // followed by the week's cash flow and transfer news,
                            // and the management menu carries the advanced week.
                            self.screen = Screen::CashFlow;
                            self.recorded_result_text().unwrap()
                        }
                        Err(_) => {
                            self.screen = Screen::Main;
                            "Result not recorded: missing, changed or unfinished match request."
                                .into()
                        }
                    }
                };
                self.exhibition = false;
            }
            // [designed:T80] The W030 route continues with the authenticated week
            // transaction: the pinned receipt's movement and following fixture
            // apply once, in one campaign save transaction.
            Screen::CashFlow => match key {
                Key::Space => self.screen = Screen::TransferNews,
                _ => self.unsupported(),
            },
            Screen::TransferNews => match key {
                Key::Space if crate::week::is_league(&self.editor.campaign) => {
                    // [confirmed:T102/T108] The league week was posted by
                    // record_league_week; the tail returns to management rather
                    // than running the friendly week transaction again.
                    self.screen = Screen::Main;
                    self.message = format!(
                        "Week {} complete. Next: {}. F7 saves.",
                        self.editor.campaign.week_index,
                        self.editor.campaign.next_fixture.opponent_name
                    );
                }
                Key::Space => {
                    let receipt = crate::week::WeekReceipt::for_campaign(&self.editor.campaign);
                    let result = self.editor.campaign.record_week_completion(
                        receipt.cash.total_in,
                        receipt.cash.total_out,
                        receipt.following_fixture.competition,
                        receipt.following_fixture.opponent,
                        receipt.following_fixture.flags,
                        &receipt.following_fixture.name,
                    );
                    match result {
                        Ok(()) => {
                            self.screen = Screen::Main;
                            // [confirmed:archaeology 788b833 T93] The original
                            // saves at week end; the adapter writes the native
                            // format through its existing atomic storage path.
                            if self.editor.campaign.week_index == 2 {
                                self.save_requested = true;
                            }
                            self.message = format!(
                                "Week {} complete. Next: {} ({}). F7 saves.",
                                receipt.week.index_after,
                                receipt.following_fixture.name,
                                receipt.following_fixture.manager
                            );
                        }
                        Err(e) => self.message = e,
                    }
                }
                _ => self.unsupported(),
            },
            Screen::Season => self.season_key(key),
            // [confirmed: F239 §2, F520 §2] Auto save answers the second question for the player.
            Screen::Quit => match key {
                Key::Y
                    if self
                        .editor
                        .campaign
                        .world()
                        .is_some_and(crate::week::auto_save_on) =>
                {
                    self.save_requested = true;
                    self.close_requested = true;
                }
                Key::Y => self.screen = Screen::QuitSave,
                Key::N | Key::Escape => self.screen = Screen::Main,
                _ => (),
            },
            Screen::QuitSave => match key {
                Key::Y => {
                    self.save_requested = true;
                    self.close_requested = true;
                }
                Key::N | Key::Escape => self.close_requested = true,
                _ => (),
            },
        }
    }
}

impl Controller {
    /// [designed:T209] Space belongs to the text input while a name is being entered.
    pub fn typing_name(&self) -> bool {
        self.screen == Screen::NewGame && self.new_game.as_ref().is_some_and(|game| game.typing())
    }

    /// [designed] The team screen's page while the week has not answered its key: it is drawn over the menu, which the
    /// window otherwise is by then.
    pub fn standing_team(&self) -> Option<&Vec<u8>> {
        self.team
            .as_ref()
            .filter(|_| self.team_sent && self.screen == Screen::Main)
    }

    /// [designed:T209, T260] The name editor and screens with case-sensitive character shortcuts.
    pub fn typing(&self) -> bool {
        self.typing_name() || matches!(self.screen, Screen::Squad | Screen::Hiring | Screen::Teams)
    }

    /// [designed:T260] A key of the other teams' browser.
    fn teams_key(&mut self, key: Key) {
        let Some(teams) = self.teams_screen.as_mut() else {
            self.screen = Screen::Main;
            return;
        };
        let back = if teams.from_history {
            Screen::TeamHistory
        } else {
            Screen::Main
        };
        match teams.key(key) {
            Ok(false) => {}
            Ok(true) => self.screen = back,
            Err(e) => {
                self.message = e;
                self.screen = Screen::Main;
            }
        }
    }

    /// [designed:T260] A key of the staff browser; leaving it, the application takes the game back.
    fn staff_key(&mut self, key: Key) {
        let Some(staff) = self.staff_screen.as_mut() else {
            self.screen = Screen::Main;
            return;
        };
        match staff.key(key) {
            Ok(false) => {}
            Ok(true) => self.screen = Screen::Main,
            Err(e) => {
                self.message = e;
                self.screen = Screen::Main;
            }
        }
    }

    /// [designed:T202] A key of the market; leaving it, the application takes the game back.
    fn market_key(&mut self, key: Key) {
        let Some(market) = self.market_screen.as_mut() else {
            self.screen = Screen::Main;
            return;
        };
        match market.key(key) {
            Ok(false) => {}
            Ok(true) => self.screen = Screen::Main,
            Err(e) => {
                self.message = e;
                self.screen = Screen::Main;
            }
        }
    }

    /// [designed:T202] A key of the squad screen; leaving it, the application takes the game back.
    fn squad_key(&mut self, key: Key) {
        let Some(squad) = self.squad_screen.as_mut() else {
            self.screen = Screen::Main;
            return;
        };
        match squad.key(key) {
            Ok(false) => {}
            Ok(true) => self.screen = Screen::Main,
            Err(refusal) => self.message = refusal,
        }
    }

    fn new_game_key(&mut self, key: Key) {
        let Some(game) = self.new_game.as_mut() else {
            self.screen = Screen::Startup;
            return;
        };
        game.key(key);
        self.message.clone_from(&game.message);
        if let crate::new_game::Stage::Ended(reason) = game.stage {
            // [confirmed: F235, F319] the original's program ends here
            eprintln!("{reason}");
            self.message = reason.into();
            self.close_requested = true;
        }
    }
}

#[cfg(test)]
mod startup_tests {
    use super::*;

    #[test]
    fn the_startup_question_accepts_y_n_and_escape() {
        let mut c = Controller::default();
        c.screen = Screen::Startup;
        c.key(Key::Enter);
        c.key(Key::Space);
        assert_eq!(c.screen, Screen::Startup);
        assert!(!c.startup_load_requested && !c.startup_new_requested);
        for key in [Key::N, Key::Escape] {
            c.startup_new_requested = false;
            c.key(key);
            assert!(c.startup_new_requested && !c.startup_load_requested);
            assert_eq!(c.screen, Screen::Startup);
        }
        let mut c = Controller::default();
        c.screen = Screen::Startup;
        c.key(Key::Y);
        assert!(c.startup_load_requested && !c.startup_new_requested);
        assert_eq!(c.screen, Screen::Startup);
    }
}

#[cfg(test)]
mod league_tests {
    use super::*;

    #[test]
    fn league_tables_and_results_follow_the_captured_route() {
        let mut c = Controller::default();
        c.menu = 6;
        c.key(Key::Enter);
        assert_eq!(c.screen, Screen::LeagueTables);
        assert_eq!(c.league_division, 0);
        c.key(Key::Down);
        assert_eq!(c.league_division, 1);
        c.key(Key::Down);
        assert_eq!(c.league_division, 1);
        c.key(Key::Up);
        assert_eq!(c.league_division, 0);
        c.key(Key::Escape);
        assert_eq!(c.screen, Screen::Main);
        c.menu = 7;
        c.key(Key::Enter);
        assert!(c.notice);
        assert_eq!(c.screen, Screen::Main);
        assert!(c.message.contains("No league results"));
        c.key(Key::Space);
        assert!(!c.notice && c.message.is_empty());
        assert_eq!(c.screen, Screen::Main);
        assert_eq!(c.menu, 7);
    }
}
