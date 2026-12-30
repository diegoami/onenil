//! [designed] Adapter owns the controller, paths and exactly one cancellable worker.
use crate::{
    controller::{Controller, Key, Screen, TeamsRequest},
    live_worker::{Decision, LiveJob, Poll as LivePoll},
    worker::{Job, Poll},
};
use onenil_campaign::exe::Exe;
use onenil_season::SubstitutionRules;
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
/// The program's start and the moment a new game is asked for, each as hour and minute.
pub type Clocks = ((u8, u8), (u8, u8));
pub(crate) const WEEK_IN_PROGRESS: &str = "Playing the week ...";

pub struct Application {
    pub controller: Controller,
    pub root: PathBuf,
    pub save_path: PathBuf,
    pub job: Option<Job>,
    pub live_job: Option<LiveJob>,
    quick: Option<(u64, crate::quick::Match)>,
    live_id: Option<u64>,
    last_step: Instant,
    redraw: bool,
    save_candidates: Vec<PathBuf>,
    original_league: Option<PathBuf>,
    substitution_rules: SubstitutionRules,
    /// [designed:T199] The last week's machine: what the week left in the data segment, which the save does not hold.
    carried: Option<onenil_season::machine::Machine>,
    /// [designed:T199] The week being played off the UI thread.
    week_job: Option<std::thread::JoinHandle<PlayedWeek>>,
    /// [designed:T202] The questions of that week and the way back for their replies.
    desk: Option<crate::asking::Desk>,
    /// [confirmed: F221, F625, F643] The previous page under a question that overwrites part of it.
    week_backdrop: Option<crate::original_screen::Page>,
    /// [designed:T253] The week's match as it is played, and the world it was played from (for its board's words).
    live: Option<(
        std::sync::Arc<crate::watched::Feed>,
        onenil_campaign::world::World,
    )>,
    timed_match_wait: Option<(onenil_season::watch::At, usize)>,
}
#[cfg(test)]
#[path = "t261_watch_off.rs"]
mod t261_watch_off;

type PlayedWeek = Result<
    (
        onenil_campaign::Campaign,
        onenil_season::machine::Machine,
        Option<onenil_season::season_end::history::SaveFile>,
    ),
    String,
>;
impl Application {
    pub fn new(root: PathBuf, save_path: PathBuf, load: bool) -> Result<Self, String> {
        Self::new_with_league(root, save_path, load, None)
    }

    /// [designed:T165] A DOS save takes an explicit league, or resolves one
    /// unique header-matching sibling DAT at load time. Native JSON is unchanged.
    /// [designed:T280] A refused direct load ends startup before the file can be a save target.
    pub fn new_with_league(
        root: PathBuf,
        save_path: PathBuf,
        load: bool,
        original_league: Option<PathBuf>,
    ) -> Result<Self, String> {
        Self::open(
            root,
            save_path,
            load,
            original_league,
            SubstitutionRules::Original,
        )
    }

    /// [designed:T293] Desktop play uses the expanded rules unless explicitly set to the 96 rules.
    #[cfg(any(feature = "software", feature = "egui"))]
    pub(crate) fn new_desktop(
        root: PathBuf,
        save_path: PathBuf,
        load: bool,
        original_league: Option<PathBuf>,
    ) -> Result<Self, String> {
        Self::open(
            root,
            save_path,
            load,
            original_league,
            SubstitutionRules::Expanded,
        )
    }

    fn open(
        root: PathBuf,
        save_path: PathBuf,
        load: bool,
        original_league: Option<PathBuf>,
        default_rules: SubstitutionRules,
    ) -> Result<Self, String> {
        let mut controller = Controller::default();
        if load {
            Self::load_editor(&mut controller.editor, &save_path, &original_league)
                .map_err(|error| format!("Load refused for {}: {error}", save_path.display()))?;
        }
        controller.game_name = game_name(&save_path);
        Self::take_watch_match(&mut controller);
        let mut app = Self {
            controller,
            root,
            save_path,
            job: None,
            live_job: None,
            quick: None,
            live_id: None,
            save_candidates: Vec::new(),
            original_league,
            substitution_rules: match std::env::var("ONENIL_EXPANDED_SUBSTITUTIONS").as_deref() {
                Ok("0") => SubstitutionRules::Original,
                Ok("1") => SubstitutionRules::Expanded,
                _ => default_rules,
            },
            carried: None,
            week_job: None,
            desk: None,
            week_backdrop: None,
            live: None,
            timed_match_wait: None,
            last_step: Instant::now(),
            redraw: true,
        };
        if app.controller.editor.campaign.is_original_world() {
            let _ = app.load_original_exe();
        }
        Ok(app)
    }

    fn original_save(path: &std::path::Path) -> bool {
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("1-0"))
    }

    fn matching_league(save: &std::path::Path) -> Result<PathBuf, String> {
        let bytes = std::fs::read(save).map_err(|e| e.to_string())?;
        let header = bytes
            .get(..3)
            .ok_or("an original save is shorter than its league header")?;
        let directory = save
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        let mut matches = Vec::new();
        for entry in std::fs::read_dir(directory).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("dat"))
                && std::fs::read(&path).map_err(|e| e.to_string())?.get(..3) == Some(header)
            {
                matches.push(path);
            }
        }
        match matches.len() {
            1 => Ok(matches.remove(0)),
            0 => Err("no sibling DAT carries the original save's league header".into()),
            _ => Err("more than one sibling DAT matches; use --league".into()),
        }
    }

    fn load_editor(
        editor: &mut crate::editor::Editor,
        path: &std::path::Path,
        league: &Option<PathBuf>,
    ) -> Result<(), String> {
        if Self::original_save(path) {
            let league = match league {
                Some(path) => path.clone(),
                None => Self::matching_league(path)?,
            };
            editor.load_original(path, &league)
        } else {
            editor.load(path)
        }
    }
    /// [designed:T199] A loaded world brings its own Watch match setting to the configuration panel.
    fn take_watch_match(controller: &mut Controller) {
        if let Some(world) = controller.editor.campaign.world() {
            controller.watch_match = crate::week::watch_match_on(world);
        }
    }
    /// [designed: T267] An explicit override wins, then a local installation, then the configured cache paths.
    fn original_path(&self) -> Result<PathBuf, String> {
        if let Some(path) = std::env::var_os("ONENIL_EXE") {
            return Ok(path.into());
        }
        let files =
            std::iter::once(self.save_path.as_path()).chain(self.original_league.as_deref());
        if let Some(path) = files.clone().find_map(Exe::find_beside) {
            return Ok(path);
        }
        let caches = Exe::cache_paths();
        if let Some(path) = caches.iter().find(|p| p.is_file()) {
            return Ok(path.clone());
        }
        let searched = files
            .map(|file| file.with_file_name("1-0.EXE"))
            .chain(caches)
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let beside = if self.original_league.is_some() {
            "save or league"
        } else {
            "save"
        };
        Err(format!("1-0.EXE missing beside {beside} and in .cache/One-Nil96 (nothing changed). Searched: {searched}"))
    }

    fn load_original_exe(&mut self) -> Result<Arc<Exe>, String> {
        if let Some(original) = &self.controller.original {
            return Ok(original.exe.clone());
        }
        let path = self.original_path()?;
        let exe = Arc::new(Exe::load(&path).map_err(|error| {
            format!("Could not open 1-0.EXE (nothing changed). See terminal for the path. {error}")
        })?);
        // [designed: T282] A loaded world can display with fallback colors, with the palette error visible.
        match crate::week::original_with_palette(&path, exe.clone()) {
            Ok(original) => self.controller.original = Some(original),
            Err(error) => {
                eprintln!("{error}");
                self.controller.message =
                    "Using fallback colors. Check 1-0.PAL beside 1-0.EXE.".into();
            }
        }
        Ok(exe)
    }

    /// [designed:T199] A week is being played; the window repaints until `update` has taken it.
    pub fn week_playing(&self) -> bool {
        self.week_job.is_some()
    }
    /// [designed:T209] The prompts over the player's own files: the executable the rebuild reads, the league files beside
    /// it, and the clock of the moment for the two seeds (F399).
    fn begin_new_game(&mut self) {
        let path = match self.original_path() {
            Ok(path) => path,
            Err(error) => {
                eprintln!("{error}");
                self.controller.message = error;
                return;
            }
        };
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // [designed] the clock is read in UTC: it only seeds the generator
        let clock = (((seconds / 3600) % 24) as u8, ((seconds / 60) % 60) as u8);
        // [designed:T204] a check declares the two clocks, so that its new game can be set beside a run of the original
        let clocks = std::env::var("ONENIL_NEW_GAME_CLOCKS")
            .ok()
            .and_then(|text| declared_clocks(&text))
            .unwrap_or((clock, clock));
        let folder = path.parent().map(PathBuf::from).unwrap_or_default();
        self.start_new_game(&path, &folder, clocks);
    }

    /// [designed:T209] [`Application::begin_new_game`] with the files and the clocks given.
    pub fn start_new_game(
        &mut self,
        exe: &std::path::Path,
        folder: &std::path::Path,
        clocks: Clocks,
    ) {
        // [designed:T260] a new game is a fresh program: the cells at their start values
        self.controller.remembered = Default::default();
        self.controller.menu = 0;
        let loaded = Exe::load(exe)
            .and_then(|loaded| crate::week::original_with_palette(exe, Arc::new(loaded)));
        let original = match loaded {
            Ok(loaded) => loaded,
            Err(e) => {
                self.controller.message = format!("A new game could not start: {e}");
                return;
            }
        };
        self.cancel_workers();
        let exe = original.exe.clone();
        self.controller.original = Some(original);
        // [confirmed: the run from the program's entry, `t260_newgame.rs`] the prompt opens with the program's own name
        let name = "Save1".to_owned();
        self.controller.new_game = Some(Box::new(crate::new_game::NewGame::new(
            exe, folder, &name, clocks,
        )));
        if let Some(game) = self.controller.new_game.as_mut() {
            game.remembered = self.controller.remembered;
        }
        self.controller.screen = Screen::NewGame;
        self.controller.message.clear();
    }

    /// [designed:T209] A built game becomes the session's: its file is `<name>.1-0` beside the configured save.
    fn take_new_game(&mut self) {
        let Some(made) = self
            .controller
            .new_game
            .as_mut()
            .and_then(|game| game.made.take())
        else {
            return;
        };
        self.controller.new_game = None;
        let path = self.save_path.with_file_name(format!("{}.1-0", made.name));
        let replaces = path.exists();
        match onenil_campaign::Campaign::from_world(made.world) {
            Ok(campaign) => {
                self.controller.editor = crate::editor::Editor::default();
                self.controller.editor.campaign = campaign;
                self.carried = None;
                self.save_path = path;
                self.controller.game_name = made.name.clone();
                Self::take_watch_match(&mut self.controller);
                self.controller.job_id += 1;
                self.controller.screen = Screen::Main;
                self.controller.clear_match();
                self.controller.message = if replaces {
                    format!(
                        "New game. {0}.1-0 exists: the next save replaces it.",
                        made.name
                    )
                } else {
                    format!("New game. F7 saves it to {0}.1-0.", made.name)
                };
            }
            Err(e) => {
                self.controller.screen = Screen::Startup;
                self.controller.message = format!("The new game was refused: {e}");
            }
        }
    }

    /// [designed:T202] The machine a manager's screen works on: the one the last week left, or one loaded from the world;
    /// `None` without a loaded original.
    fn managed(
        &self,
    ) -> Option<(
        Result<onenil_season::machine::Machine, String>,
        std::sync::Arc<onenil_campaign::exe::Exe>,
    )> {
        let (Some(world), Some(original)) = (
            self.controller.editor.campaign.world(),
            self.controller.original.as_ref(),
        ) else {
            return None;
        };
        let exe = original.exe.clone();
        let carried = self
            .carried
            .as_ref()
            .filter(|machine| crate::week::still_current(machine, world))
            .cloned()
            .map(|mut machine| {
                crate::week::take_settings(&mut machine, world);
                machine
            });
        let machine = match carried {
            Some(machine) => Ok(machine),
            None => onenil_season::machine::Machine::load(
                exe.clone(),
                world.league.clone(),
                world.save_bytes().to_vec(),
            ),
        };
        let cells = self.controller.remembered;
        let machine = machine.map(|mut machine| {
            cells.put(&mut machine);
            machine
        });
        Some((machine, exe))
    }

    /// [confirmed: F252] the watch mark of `club` and its opponent of the next game week, in the carried machine.
    fn turn_watch_mark(&mut self, club: u8) {
        match self.managed() {
            Some((Ok(mut machine), _)) => {
                onenil_season::menu::watch::toggle(&mut machine.world, club);
                self.give_back(machine);
            }
            Some((Err(e), _)) => self.controller.message = e,
            None => {}
        }
    }

    /// [confirmed: F681 section 1] the market over that machine; without a club nothing happens.
    fn open_market(&mut self) {
        let Some((machine, exe)) = self.managed() else {
            return;
        };
        match machine {
            Ok(machine) => {
                let view = self.controller.remembered.panel;
                use crate::market_screen::MarketScreen;
                let scout = std::mem::take(&mut self.controller.scout_requested);
                let opened = if scout {
                    MarketScreen::scout(machine, exe, view)
                } else {
                    MarketScreen::open(machine, exe, view)
                };
                if let Some(market) = opened {
                    self.controller.market_screen = Some(Box::new(market));
                    self.controller.screen = Screen::Market;
                    self.controller.message.clear();
                }
            }
            Err(e) => self.controller.message = e,
        }
    }

    /// [confirmed: F523] the staff browser, on the role and row it was last left on.
    fn open_staff(&mut self) {
        let Some((machine, exe)) = self.managed() else {
            return;
        };
        let (role, place) = self.controller.remembered.staff_at;
        match machine
            .map(|machine| crate::staff_screen::StaffScreen::open(machine, exe, role, place))
        {
            Ok(Some(staff)) => {
                self.controller.staff_screen = Some(Box::new(staff));
                self.controller.screen = Screen::Hiring;
                self.controller.message.clear();
            }
            Ok(None) => self.controller.message = "The staff tables are missing.".into(),
            Err(e) => self.controller.message = e,
        }
    }

    fn open_teams(&mut self, request: TeamsRequest) {
        let Some((machine, exe)) = self.managed() else {
            return;
        };
        let panel = self.controller.remembered.panel;
        let view = self.controller.remembered.club_view;
        match machine {
            Ok(machine) => {
                // [confirmed: `0AB9:AD43`] the browser's squad has the own squad's bar, `DS:037E`
                use crate::teams_screen::TeamsScreen;
                let cursor = usize::from(machine.u8(crate::squad_screen::BAR)).clamp(1, 20);
                let mut teams = match request {
                    TeamsRequest::OtherTeams => {
                        TeamsScreen::open(machine, exe, view, cursor, panel)
                    }
                    TeamsRequest::FixtureList => {
                        TeamsScreen::open_fixtures(machine, exe, view, cursor, panel)
                    }
                    TeamsRequest::NextOpponent(club) => {
                        TeamsScreen::open_opponent(machine, exe, view, cursor, panel, club)
                    }
                };
                teams.archived = self.controller.live.is_some();
                self.controller.teams_screen = Some(Box::new(teams));
                self.controller.screen = Screen::Teams;
                self.controller.message.clear();
            }
            Err(e) => self.controller.message = e,
        }
    }

    /// [confirmed: F679 section 3] the squad of a club, from its team histories.
    fn open_club(&mut self, club: u8) {
        let Some((machine, exe)) = self.managed() else {
            return;
        };
        let panel = self.controller.remembered.panel;
        let view = self.controller.remembered.club_view;
        match machine.map(|machine| {
            // [confirmed: `0AB9:AD43`] the squad has the own squad's bar, `DS:037E`
            let cursor = usize::from(machine.u8(crate::squad_screen::BAR)).clamp(1, 20);
            crate::teams_screen::TeamsScreen::open_club(machine, exe, view, cursor, panel, club)
        }) {
            Ok(Some(mut teams)) => {
                teams.archived = self.controller.live.is_some();
                self.controller.teams_screen = Some(Box::new(teams));
                self.controller.screen = Screen::Teams;
                self.controller.message.clear();
            }
            Ok(None) => self.controller.message = "The club is not in the table.".into(),
            Err(e) => self.controller.message = e,
        }
    }

    fn open_squad(&mut self) {
        let Some((machine, exe)) = self.managed() else {
            return;
        };
        let c = &self.controller;
        let c_items = c.remembered.squad_items;
        let (panel, youth) = (c.remembered.panel, c.remembered.youth);
        let tactics = c.tactics_requested;
        let (row, menu, game) = (
            c.remembered.tactics_row,
            if c.menu == 0 { 1 } else { c.menu + 2 },
            c.game_name.clone(),
        );
        self.controller.tactics_requested = false;
        let items = c_items;
        match machine.and_then(|machine| {
            use crate::squad_screen::SquadScreen;
            if tactics {
                Ok(SquadScreen::tactics(machine, exe, row, menu, &game))
            } else {
                SquadScreen::open(machine, exe)
            }
        }) {
            Ok(mut squad) => {
                (squad.item, squad.own_row) = items;
                squad.view = panel;
                (squad.youth_line, squad.weeks) = youth;
                self.controller.squad_screen = Some(Box::new(squad));
                self.controller.screen = Screen::Squad;
                self.controller.message.clear();
            }
            Err(e) => self.controller.message = e,
        }
    }

    /// [designed:T202] A left squad screen or market gives the game back: the world the next week plays.
    fn take_squad(&mut self) {
        if self.controller.screen != Screen::Market {
            if let Some(market) = self.controller.market_screen.take() {
                self.controller.remembered.take(&market.machine);
                self.controller.remembered.panel = market.view;
                self.give_back(market.machine);
            }
        }
        if self.controller.screen != Screen::Hiring {
            if let Some(staff) = self.controller.staff_screen.take() {
                self.controller.remembered.take(&staff.machine);
                self.controller.remembered.staff_at = (staff.role, staff.place);
                self.give_back(staff.machine);
            }
        }
        if self.controller.screen != Screen::Teams {
            if let Some(teams) = self.controller.teams_screen.take() {
                self.controller.remembered.take(&teams.machine);
                self.controller.remembered.panel = teams.panel;
                self.controller.remembered.club_view = teams.view;
                self.give_back(teams.machine);
            }
        }
        if self.controller.screen == Screen::Squad {
            return;
        }
        let Some(squad) = self.controller.squad_screen.take() else {
            return;
        };
        self.controller.remembered.take(&squad.machine);
        if squad.mode == crate::squad_screen::Mode::Tactics {
            // [confirmed: F639 §4] the row is kept and the middle view is the team
            self.controller.remembered.tactics_row = squad.cursor;
            self.controller.remembered.club_view = 3;
        }
        self.controller.remembered.squad_items = (squad.item, squad.own_row);
        self.controller.remembered.panel = squad.view;
        self.controller.remembered.youth = (squad.youth_line, squad.weeks);
        self.give_back(squad.machine);
    }

    fn give_back(&mut self, mut machine: onenil_season::machine::Machine) {
        if self.controller.editor.campaign.world().is_none() {
            return;
        }
        self.controller.remembered.put(&mut machine);
        // the machine's league: a youth hired abroad took his country there, in memory only (F668)
        let played = onenil_campaign::world::World::new(
            machine.world.to_save_bytes(),
            machine.world.league().clone(),
        )
        .and_then(onenil_campaign::Campaign::from_world);
        match played {
            Ok(campaign) => {
                self.controller.editor.campaign = campaign;
                self.carried = Some(machine);
            }
            Err(e) => self.controller.message = format!("The change was refused: {e}"),
        }
    }

    pub fn key(&mut self, key: Key) {
        self.invalidate_view();
        // [designed:T199] nothing changes the game under a week being played; [designed:T202] a box of it takes its keys
        if self.week_playing() {
            if let Some(page) = self.controller.week_page.as_ref() {
                if page.ends(key) {
                    if let Some(page) = self.controller.week_page.take() {
                        self.week_backdrop = Some(page.page.clone());
                        self.controller.screen = Screen::Main;
                        page.finish();
                    }
                }
                return;
            }
            if matches!(
                self.controller.screen,
                Screen::Asked
                    | Screen::Watched
                    | Screen::TeamScreen
                    | Screen::MatchBoard
                    | Screen::MatchNotice
                    | Screen::MatchSelection
            ) {
                self.controller.key(key);
                self.send_reply();
                self.send_match_key();
            }
            return;
        }
        let watched = self.controller.watch_match;
        self.controller.key(key);
        if self.controller.watch_match != watched {
            self.put_watch_match();
        }
        if self.controller.startup_load_requested {
            self.controller.startup_load_requested = false;
            self.startup_load();
        }
        if self.controller.startup_new_requested {
            self.controller.startup_new_requested = false;
            // [confirmed: W002, F236] N goes on to the new game's prompts
            self.begin_new_game();
        }
        // [designed:T260] the new game's browser reads and leaves the same cells as the game's screens
        if let Some(game) = self.controller.new_game.as_ref() {
            self.controller.remembered = game.remembered;
        }
        self.take_new_game();
        if std::mem::take(&mut self.controller.market_requested) {
            self.open_market();
        }
        if let Some(club) = self.controller.squad_of.take() {
            self.open_club(club);
        }
        if std::mem::take(&mut self.controller.staff_requested) {
            self.open_staff();
        }
        if let Some(club) = self.controller.watch_mark.take() {
            self.turn_watch_mark(club);
        }
        if let Some(request) = self.controller.teams_requested.take() {
            self.open_teams(request);
        }
        if std::mem::take(&mut self.controller.squad_requested) {
            self.open_squad();
        }
        self.take_squad();
        if let Some(cursor) = self.controller.past_requested.take() {
            self.open_past(cursor);
        }
        if self.controller.play_week_requested {
            self.controller.play_week_requested = false;
            self.play_world_week();
        }
        self.sync_jobs();
        if self.controller.save_requested {
            self.controller.save_requested = false;
            let saved = if let Some(world) = self.controller.editor.campaign.world() {
                // [designed:T199, owner decision O3] a world session saves to the player's DOS `.1-0`, byte for byte
                if Self::original_save(&self.save_path) {
                    crate::week::write_world_save(world, &self.save_path).map(|()| "Game saved.")
                } else {
                    Err("a world session saves only to its DOS .1-0 file.".into())
                }
            } else {
                self.save_path
                    .parent()
                    .map(std::fs::create_dir_all)
                    .transpose()
                    .map_err(|e| e.to_string())
                    .and_then(|_| self.controller.editor.save(&self.save_path))
                    .map(|outcome| {
                        if outcome.directory_synced {
                            "Native campaign saved (F9 reloads)."
                        } else {
                            "Native campaign saved; directory durability not confirmed."
                        }
                    })
            };
            self.controller.message = match saved {
                Ok(message) => message.into(),
                Err(error) => {
                    // [designed: T268] After a refused save, the player can recover from the menu.
                    if self.controller.close_requested {
                        self.controller.close_requested = false;
                        self.controller.screen = Screen::Main;
                    }
                    format!("Save refused: {error}")
                }
            };
        }
        if self.controller.load_requested {
            self.controller.load_requested = false;
            if self.controller.screen == Screen::SavedGames {
                if let Some(path) = self
                    .save_candidates
                    .get(self.controller.load_index)
                    .cloned()
                {
                    self.restore(path);
                }
            } else {
                self.choose_save();
            }
        }
    }
    fn cancel_workers(&mut self) {
        if let Some(mut job) = self.job.take() {
            if let Err(error) = job.cancel() {
                self.controller.message = error;
            }
        }
        if let Some(mut job) = self.live_job.take() {
            if let Err(error) = job.cancel() {
                self.controller.message = error;
            }
        }
        self.live_id = None;
    }
    fn sync_jobs(&mut self) {
        if self.controller.screen != Screen::Preparing {
            if let Some(mut job) = self.job.take() {
                if let Err(error) = job.cancel() {
                    self.controller.message = error;
                }
            }
        }
        if self.live_job.is_some()
            && !self
                .live_id
                .is_some_and(|id| self.controller.owns_live_request(id))
        {
            if let Some(mut job) = self.live_job.take() {
                if let Err(error) = job.cancel() {
                    self.controller.message = error;
                }
            }
            self.live_id = None;
        }
    }
    /// [designed] The desktop chooser offers native and original saves.
    pub fn choose_save(&mut self) {
        self.choose_saves(false);
    }

    /// [confirmed: F238] Startup Y offers only original saves, at most 40, and opens a lone save directly.
    fn choose_saves(&mut self, original_startup: bool) {
        let directory = self
            .save_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        let discovered = (|| -> Result<Vec<PathBuf>, String> {
            let entries = match std::fs::read_dir(directory) {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
                Err(e) => return Err(e.to_string()),
            };
            let mut paths = Vec::new();
            for entry in entries {
                let entry = entry.map_err(|e| e.to_string())?;
                let path = entry.path();
                let native = !original_startup
                    && path
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("json"));
                if (Self::original_save(&path) || native)
                    && entry.file_type().map_err(|e| e.to_string())?.is_file()
                {
                    paths.push(path);
                    if !original_startup && paths.len() > 1024 {
                        return Err("more than 1024 native/original save files".into());
                    }
                }
            }
            // [designed] Keep the chooser's order by name across host filesystems.
            paths.sort_by_key(|p| (save_entry_name(p).to_lowercase(), p.clone()));
            if original_startup {
                paths.truncate(40);
            }
            Ok(paths)
        })();
        let paths = match discovered {
            Ok(paths) => paths,
            Err(e) => {
                self.controller.message = format!("Save list refused: {e}");
                return;
            }
        };
        self.controller.load_entries = paths
            .iter()
            .map(|p| {
                if original_startup {
                    let name = game_name(p);
                    name.split('.')
                        .next()
                        .unwrap_or_default()
                        .chars()
                        .take(12)
                        .collect()
                } else {
                    save_entry_name(p)
                }
            })
            .collect();
        self.controller.load_index = 0;
        self.controller.startup_save_view = None;
        self.save_candidates = paths;
        match self.save_candidates.len() {
            0 => {
                self.controller.message = if original_startup {
                    "Cannot find any saved games"
                } else {
                    "No native or original saves in the configured directory."
                }
                .into();
            }
            1 => self.restore(self.save_candidates[0].clone()),
            _ => {
                self.cancel_workers();
                self.controller.clear_match();
                self.controller.job_id += 1;
                self.controller.screen = Screen::SavedGames;
                self.controller.startup_save_view = original_startup.then_some((1, 1));
                self.controller.message.clear();
            }
        }
    }
    fn restore(&mut self, path: PathBuf) {
        let original = Self::original_save(&path);
        match Self::load_editor(&mut self.controller.editor, &path, &self.original_league) {
            Ok(()) => {
                // Editor validates the complete candidate before replacing live state.
                self.cancel_workers();
                self.carried = None;
                // [confirmed: the run on `DS:037E`, F700] the original loads only as it starts: every cell begins again
                self.controller.remembered = Default::default();
                self.controller.menu = 0;
                Self::take_watch_match(&mut self.controller);
                self.controller.job_id += 1;
                self.controller.game_name = game_name(&path);
                self.save_path = path;
                self.controller.original = None;
                self.controller.screen = Screen::Main;
                self.controller.load_entries.clear();
                self.controller.startup_save_view = None;
                self.save_candidates.clear();
                self.controller.clear_match();
                self.controller.message = if original {
                    "Original world loaded (F7 saves it to its .1-0 file, byte for byte).".into()
                } else {
                    "Native campaign restored.".into()
                };
                if original {
                    let _ = self.load_original_exe();
                }
            }
            Err(e) => self.controller.message = format!("Load refused: {e}"),
        }
    }
    /// [designed:T199] The panel's choice goes into a world session's game.
    fn put_watch_match(&mut self) {
        let Some(world) = self.controller.editor.campaign.world() else {
            return;
        };
        match crate::week::with_watch_match(world, self.controller.watch_match)
            .and_then(onenil_campaign::Campaign::from_world)
        {
            Ok(campaign) => self.controller.editor.campaign = campaign,
            Err(e) => self.controller.message = e,
        }
    }
    /// [designed:T199] The native week of a world session, on its own thread so the window stays drawn; the week reads only the
    /// copies it is given, so how long the window takes changes no draw.
    fn play_world_week(&mut self) {
        let Some(world) = self.controller.editor.campaign.world() else {
            return;
        };
        let world = world.clone();
        let exe = self.load_original_exe();
        if let Err(error) = &exe {
            eprintln!("{error}");
        }
        // [designed:T260] the week's machine holds the remembered cells: its team screen reads the bar and the panel
        let carried = match self.managed() {
            Some((Ok(machine), _)) => Some(machine),
            _ => self.carried.clone(),
        };
        self.week_backdrop = self.controller.main_page();
        self.controller.message = WEEK_IN_PROGRESS.into();
        let game = self.controller.game_name.clone();
        // [designed: T202, T264] Questions and pages share the week worker's ordered display channel.
        let original = self
            .controller
            .original
            .as_ref()
            .map(|original| original.exe.clone());
        let mut presenter = None;
        let answerer = original.map(|exe| {
            let (display, messages) = std::sync::mpsc::channel();
            let (replies, reply_rx) = std::sync::mpsc::channel();
            self.desk = Some(crate::asking::Desk { messages, replies });
            presenter = Some((display.clone(), exe.clone()));
            let mut drawn = crate::asking::Drawn::default();
            let answerer: crate::week::Answerer = Box::new(move |question, world| {
                let mut asked = crate::asking::asked(question, world);
                asked.page = drawn.screen(&exe, question, world, &onenil_season::ask::week_news());
                asked.source = Some((exe.clone(), std::sync::Arc::new(world.clone())));
                use crate::player_panel::View;
                let panel = onenil_season::ask::week_player_panel().map(|skills| {
                    if skills {
                        View::Skills
                    } else {
                        View::Details
                    }
                });
                match display.send(crate::asking::Message::Question(asked, panel)) {
                    Ok(()) => match reply_rx.recv() {
                        Ok(crate::asking::Answer { reply, panel }) => {
                            if let Some(view) = panel {
                                onenil_season::ask::show_player_panel(view == View::Skills);
                                if matches!(question, onenil_season::ask::Question::Offer { .. }) {
                                    drawn.keep_offer(&exe, world, question, view);
                                }
                            }
                            reply
                        }
                        Err(_) => question.headless(),
                    },
                    Err(_) => question.headless(),
                }
            });
            answerer
        });
        // [designed:T253] a watched match is played as it is shown, when the window can show it
        let feed = self.controller.original.is_some().then(|| {
            std::sync::Arc::new(if crate::week::watch_match_on(&world) {
                crate::watched::Feed::default()
            } else {
                crate::watched::Feed::unwatched()
            })
        });
        if let Some(feed) = feed.as_ref() {
            feed.show_before_match(!self.controller.skip_team_screen);
        }
        self.live = feed.clone().map(|feed| (feed, world.clone()));
        let substitution_rules = self.substitution_rules;
        self.week_job = Some(std::thread::spawn(move || {
            let play = || {
                crate::week::play_world_week_with_exe(
                    &world,
                    exe,
                    carried.as_ref(),
                    Vec::new(),
                    &game,
                    answerer,
                    feed,
                    substitution_rules,
                )
            };
            let (world, machine, _, _, seasonal, _, _) = match presenter {
                Some((display, exe)) => {
                    let pages = crate::week_pages::Presenter::default();
                    onenil_season::week::presentation::with(
                        move |event, guest| pages.show(event, guest, &exe, &display),
                        play,
                    )
                }
                None => play(),
            }?;
            Ok((
                onenil_campaign::Campaign::from_world(world)?,
                machine,
                seasonal,
            ))
        }));
    }
    /// [designed:T253] The match of the week being played goes on the screen once it has something to show.
    fn show_match(&mut self) {
        let Some((feed, before)) = self.live.as_ref() else {
            return;
        };
        // The opening team screen and the short match's boards and team screens.
        if self.controller.watched.is_none() && feed.matches() == 0 {
            if let Some((at, page, number)) = feed.waits() {
                use onenil_season::watch::At;
                let screen = match at {
                    At::Interval | At::Result => Screen::MatchBoard,
                    At::Notice => Screen::MatchNotice,
                    At::Selection => Screen::MatchSelection,
                    _ => Screen::TeamScreen,
                };
                self.timed_match_wait =
                    matches!(at, At::Notice | At::Selection).then_some((at, number));
                // A timed wait can be reached before playback has a pitch frame.
                if self.timed_match_wait.is_some() {
                    feed.show_timed_wait(number);
                }
                if self.controller.screen != screen || self.controller.team.as_ref() != Some(&page)
                {
                    self.controller.team = Some(page);
                    self.controller.team_sent = false;
                    self.controller.screen = screen;
                    self.redraw = true;
                }
            } else if matches!(
                self.controller.screen,
                Screen::MatchNotice | Screen::MatchSelection
            ) {
                self.timed_match_wait = None;
                self.controller.team = None;
                self.controller.screen = Screen::Main;
                self.redraw = true;
            }
            return;
        }
        let exe = self.controller.original.as_ref().map(|o| o.exe.clone());
        let labels = (0..feed.matches())
            .filter_map(|which| feed.start(which))
            .map(|start| {
                let competition = exe
                    .as_ref()
                    .map(|exe| crate::watched::competition(exe, before, start.sides[1].club))
                    .unwrap_or_default();
                (competition, start.attendance)
            })
            .collect::<Vec<_>>();
        match self.controller.watched.as_mut() {
            Some(shown) => shown.labels = labels,
            // the match not yet shown; once left it is not brought back
            None if matches!(self.controller.screen, Screen::Main | Screen::TeamScreen | Screen::MatchSelection)
                && !self.controller.match_shown
                // the week tells as this runs: a match is taken up only with its words
                && !labels.is_empty() =>
            {
                if let Some(mut shown) = crate::watched::Playback::live(feed.clone(), labels) {
                    if let Some(world) = self.controller.editor.campaign.world() {
                        shown.start_from(world);
                    }
                    self.controller.watched = Some(shown);
                    self.controller.match_shown = true;
                    self.controller.team_sent = false;
                    self.controller.screen = Screen::Watched;
                    self.last_step = Instant::now();
                    self.redraw = true;
                }
            }
            None => {}
        }
    }
    /// [designed:T253] The key pressed on the team screen goes to the waiting week.
    fn send_match_key(&mut self) {
        let Some(key) = self.controller.match_key.take() else {
            return;
        };
        if let Some((feed, _)) = self.live.as_ref() {
            if matches!(
                self.controller.screen,
                Screen::MatchNotice | Screen::MatchSelection
            ) {
                if let Some((at, number)) = self.timed_match_wait.take() {
                    feed.press_at(at, number, key);
                }
            } else {
                feed.press(key);
            }
        }
        self.controller.screen = Screen::Main;
        self.controller.team_sent = true;
    }
    /// [designed: T202, T253, T264] After the match, show the next question or page of the live week.
    fn take_week_message(&mut self) {
        if self.controller.screen == Screen::Watched {
            return;
        }
        let Some(message) = self
            .desk
            .as_ref()
            .and_then(|desk| desk.messages.try_recv().ok())
        else {
            return;
        };
        // the week has answered: the team screen's page no longer stands
        self.controller.team_sent = false;
        let (mut asked, panel) = match message {
            crate::asking::Message::Page(page) => {
                self.controller.screen = page.screen();
                self.controller.week_page = Some(page);
                self.redraw = true;
                return;
            }
            crate::asking::Message::Question(asked, panel) => (asked, panel),
        };
        if let Some(page) = self.week_backdrop.as_ref() {
            let previous = self.controller.asked.as_ref().map(|d| &d.asked.question);
            asked.keep_page(page, previous);
        }
        if !self
            .controller
            .asked
            .as_mut()
            .is_some_and(|dialog| dialog.again(asked.clone()))
        {
            let exe = self.controller.original.as_ref().map(|o| &o.exe);
            let mut dialog = crate::asking::Dialog::new(asked, exe.map(|e| &**e));
            dialog.keep_player_panel(panel);
            self.controller.asked = Some(dialog);
        }
        self.controller.screen = Screen::Asked;
        self.redraw = true;
    }
    /// [designed:T202] The reply the keys made goes back to the waiting week.
    fn send_reply(&mut self) {
        let Some(reply) = self.controller.reply.take() else {
            return;
        };
        if let Some(desk) = self.desk.as_ref() {
            // the dialog is kept, in case the same question comes again
            let mut panel = None;
            if let Some(dialog) = self.controller.asked.as_ref() {
                if let Some(page) = dialog.page() {
                    self.week_backdrop = Some(page);
                    panel = dialog.player_panel();
                }
            }
            let _ = desk.replies.send(crate::asking::Answer { reply, panel });
        }
        self.controller.screen = Screen::Main;
    }
    /// [confirmed: F241 item 5, F242] a past season is looked at from its own file, `<game>.<yy>`, beside the game, after the
    /// current game is saved over its file. The live game stays in memory, so nothing is read back.
    fn open_past(&mut self, cursor: usize) {
        let Some(world) = self.controller.editor.campaign.world() else {
            return;
        };
        let name = crate::history::season_file(world, &self.controller.game_name, cursor);
        let Ok(bytes) = std::fs::read(self.save_path.with_file_name(&name)) else {
            self.controller.season = crate::history::Season::Missing { cursor };
            return;
        };
        let past = crate::week::past_world(world, bytes)
            .and_then(onenil_campaign::Campaign::from_world)
            .and_then(|past| {
                if Self::original_save(&self.save_path) {
                    crate::week::write_world_save(world, &self.save_path)?;
                }
                Ok(past)
            });
        match past {
            Ok(past) => self.controller.enter_past(past, cursor),
            Err(e) => self.controller.message = format!("{name} could not be opened: {e}"),
        }
    }
    /// [designed:T199] A finished week: the world is replaced only by a week that ran to its end.
    fn take_week(&mut self) {
        if !self.week_job.as_ref().is_some_and(|job| job.is_finished()) {
            return;
        }
        let Some(job) = self.week_job.take() else {
            return;
        };
        self.redraw = true;
        (self.desk, self.controller.asked) = (None, None);
        self.week_backdrop = None;
        self.controller.week_page = None;
        self.live = None;
        self.controller.team = None;
        self.controller.team_sent = false;
        if matches!(
            self.controller.screen,
            Screen::TeamScreen | Screen::MatchBoard | Screen::MatchNotice | Screen::MatchSelection
        ) {
            self.controller.screen = Screen::Main;
        }
        self.controller.match_shown = false;
        if self.controller.screen == Screen::Asked {
            self.controller.screen = Screen::Main;
        }
        let played = job.join().unwrap_or_else(|_| {
            Err("The week failed inside the game's code; nothing changed.".into())
        });
        self.controller.message = match played {
            Ok((campaign, machine, seasonal)) => {
                // [confirmed: F240] the seasonal game is written beside the game, before the autosave
                let kept = match seasonal {
                    Some(file) => {
                        let path = self.save_path.with_file_name(&file.name);
                        match crate::week::write_game_file(&file.bytes, &path) {
                            Ok(()) => format!(" Season kept as {}.", file.name),
                            Err(e) => format!(" The season could not be kept: {e}"),
                        }
                    }
                    None => String::new(),
                };
                self.controller.editor.campaign = campaign;
                self.controller.remembered.take(&machine);
                self.carried = Some(machine);
                let world = self.controller.editor.campaign.world();
                let week = world.map(|w| w.week());
                // [confirmed: F248] Auto save game: the game saves itself after the advance
                let saved = match world {
                    Some(w)
                        if crate::week::auto_save_on(w) && Self::original_save(&self.save_path) =>
                    {
                        match crate::week::write_world_save(w, &self.save_path) {
                            Ok(()) => " Saved.".to_string(),
                            Err(e) => format!(" The autosave failed: {e}"),
                        }
                    }
                    _ => String::new(),
                };
                // [designed: owner O10-O13] without the player's screens nobody is asked, and the answers the week
                // took are said; with them the boxes were shown, and there is nothing to add
                let answered = match self.controller.original {
                    Some(_) => "",
                    None => " Offers answered No; team unchanged.",
                };
                format!(
                    "Week played, now week {}.{answered}{kept}{saved}",
                    week.unwrap_or(0)
                )
            }
            // [designed: T253] a week that stops in its match leaves no match on the screen: nothing of it is kept
            Err(refusal) => {
                if self.controller.watched.take().is_some() {
                    self.controller.screen = Screen::Main;
                }
                refusal
            }
        };
    }
    /// [designed:#577,#273] Input and delivered updates invalidate the view.
    /// The observer's diagnostic fields are independent of what a screen draws.
    pub(crate) fn invalidate_view(&mut self) {
        self.redraw = true;
    }

    #[cfg(any(feature = "software", feature = "egui"))]
    pub(crate) fn take_redraw(&mut self) -> bool {
        std::mem::take(&mut self.redraw)
    }

    #[cfg(feature = "egui")]
    pub(crate) fn needs_update(&self) -> bool {
        self.match_animates()
            || self.controller.screen == Screen::Preparing
            || self.live_job.is_some()
            || self.job.is_some()
            || self.week_playing()
    }

    fn match_animates(&self) -> bool {
        matches!(self.controller.screen, Screen::Pitch | Screen::Watched)
    }

    pub fn update(&mut self) {
        self.update_worker(std::env::current_exe().map_err(|e| e.to_string()));
    }
    /// [designed:T77] Real executable injection for launchers and headless lifecycle tests.
    pub fn update_with_executable(&mut self, executable: &std::path::Path) {
        self.update_worker(Ok(executable.to_owned()));
    }
    fn update_worker(&mut self, executable: Result<PathBuf, String>) {
        self.show_match();
        self.take_week_message();
        self.take_week();
        self.sync_jobs();
        // [confirmed:T49/T102/T118] The league quick match is fast enough to
        // compute in-process; it stops at the original halftime boundary.
        if self.controller.quick_requested {
            let id = self.controller.job_id;
            let campaign = self.controller.editor.campaign.clone();
            let outcome = crate::quick::Match::start(&campaign)
                .and_then(|mut session| session.to_half_time().map(|board| (session, board)));
            match outcome {
                Ok((session, board)) => {
                    self.quick = Some((id, session));
                    self.controller.accept_quick(id, board);
                }
                Err(error) => {
                    self.controller.accept_quick_error(id, error);
                }
            }
        }
        if self.controller.quick_resume_requested {
            let id = self.controller.job_id;
            let outcome = self
                .quick
                .as_mut()
                .filter(|(quick_id, _)| *quick_id == id)
                .ok_or_else(|| "missing quick match".to_owned())
                .and_then(|(_, session)| session.from_half_time());
            match outcome {
                Ok(board) => {
                    self.controller.accept_quick(id, board);
                }
                Err(error) => {
                    self.quick = None;
                    self.controller.accept_quick_error(id, error);
                }
            }
        }
        if self.quick.is_some()
            && !matches!(
                self.controller.screen,
                Screen::Preparing | Screen::HalfTime | Screen::FullTime
            )
        {
            self.quick = None;
        }
        if self.controller.prepare_requested && self.job.is_none() && self.live_job.is_none() {
            self.redraw = true;
            let id = self.controller.job_id;
            if self.controller.exhibition {
                match executable
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|exe| Job::spawn(exe, &self.root, id))
                {
                    Ok(job) => self.job = Some(job),
                    Err(error) => {
                        self.controller.accept_error(id, error);
                    }
                }
            } else {
                match executable.as_ref().map_err(Clone::clone).and_then(|exe| {
                    LiveJob::spawn_campaign(exe, id, &self.controller.editor.campaign)
                }) {
                    Ok(job) => {
                        self.live_job = Some(job);
                        self.live_id = Some(id);
                    }
                    Err(error) => {
                        self.controller.accept_live_error(id, error);
                    }
                }
            }
        }
        // [designed:T78] The request flag survives until the continuation arrives:
        // accept_continuation checks the completion against it.
        if self.controller.replace_requested && !self.controller.replace_sent {
            self.controller.replace_sent = true;
            let id = self.controller.job_id;
            let result = self
                .live_job
                .as_mut()
                .ok_or_else(|| "missing live match worker".to_owned())
                .and_then(|job| job.decide(Decision::ReplaceVerified));
            if let Err(error) = result {
                self.controller.accept_live_error(id, error);
                self.sync_jobs();
            }
        } else if self.controller.resume_requested && !self.controller.replace_requested {
            self.controller.resume_requested = false;
            let id = self.controller.job_id;
            let result = self
                .live_job
                .as_mut()
                .ok_or_else(|| "missing live match worker".to_owned())
                .and_then(|job| job.decide(Decision::Continue));
            if let Err(error) = result {
                self.controller.accept_live_error(id, error);
                self.sync_jobs();
            }
        }
        if let Some(job) = self.job.as_mut() {
            match job.poll() {
                Poll::Pending => (),
                Poll::Ready(id, t) => {
                    self.redraw = true;
                    self.controller.accept_timeline(id, t);
                    self.job = None;
                    self.last_step = Instant::now();
                }
                Poll::Failed(id, error) => {
                    self.redraw = true;
                    self.controller.accept_error(id, error);
                    self.job = None;
                }
            }
        }
        if let Some(job) = self.live_job.as_mut() {
            match job.poll() {
                LivePoll::Pending => (),
                LivePoll::Interval(id, prefix) => {
                    self.redraw = true;
                    self.controller.accept_interval(id, prefix);
                    self.last_step = Instant::now();
                }
                LivePoll::Ready(id, completion) => {
                    self.redraw = true;
                    self.controller.accept_continuation(id, completion);
                    self.live_job = None;
                    self.live_id = None;
                    self.last_step = Instant::now();
                }
                LivePoll::Failed(id, error) => {
                    self.redraw = true;
                    self.controller.accept_live_error(id, error);
                    self.live_job = None;
                    self.live_id = None;
                }
            }
        }
        self.sync_jobs();
        if self.last_step.elapsed() >= Duration::from_millis(16) {
            self.redraw |= self.match_animates();
            self.controller.tick();
            self.last_step = Instant::now();
        }
    }
}
impl Application {
    /// [confirmed: W001] A fresh launch shows the load question before any campaign.
    pub fn startup(&mut self) {
        self.controller.screen = Screen::Startup;
        self.controller.message.clear();
    }
    /// [confirmed: F238] An original launch searches its save directory.
    /// [designed] A native launch opens its configured save or the supplied campaign.
    fn startup_load(&mut self) {
        if Self::original_save(&self.save_path) {
            self.choose_saves(true);
        } else if self.save_path.exists() {
            self.restore(self.save_path.clone());
            if self.controller.screen != Screen::Startup
                && !self.controller.editor.campaign.is_original_world()
            {
                self.controller.message = "Saved campaign loaded.".into();
            }
        } else {
            self.controller.editor = crate::editor::Editor::default();
            self.controller.screen = Screen::Main;
            self.controller.message = "Supplied campaign loaded (no native save yet).".into();
        }
    }
    /// [designed] Optional read-only diagnostic snapshot; never accepts state or commands.
    pub fn snapshot(&self) -> serde_json::Value {
        let c = &self.controller;
        let playback = c.match_view();
        // [designed:T253] where the match waits for a key, once the window shows it there
        let wait = c
            .watched
            .as_ref()
            .and_then(|w| w.waits())
            .or_else(|| {
                matches!(
                    c.screen,
                    Screen::TeamScreen
                        | Screen::MatchBoard
                        | Screen::MatchNotice
                        | Screen::MatchSelection
                )
                .then(|| self.live.as_ref()?.0.waits())
                .flatten()
            })
            .map(|(at, _, n)| format!("{at:?} {n}"));
        serde_json::json!({
            "wait":wait,
            "team":c.team.as_ref().filter(|_|c.screen == Screen::TeamScreen),
            "match_board":c.team.as_ref().filter(|_|matches!(c.screen, Screen::MatchBoard | Screen::MatchNotice
                    | Screen::MatchSelection)),
            "quit_row_cells":c.screen.quit_prompt().and_then(|_| c.main_page()).map(|page| {
                use crate::original_screen::{COLUMNS, ROWS};
                page.0[(ROWS - 1) * COLUMNS..].iter().flat_map(|&(code, attribute)|[code,attribute]).collect::<Vec<_>>()
            }),
            "week_page_cells":c.week_page.as_ref().map(|p|p.page.0.iter().flat_map(|&(code, attribute)|[code,attribute]).collect::<Vec<_>>()),
            "asked":c.asked.as_ref().filter(|_|c.screen == Screen::Asked).map(|d|format!("{:?}",d.asked.question).split([' ','{','(']).next().unwrap_or_default().to_owned()),
            "staff_screen":c.staff_screen.as_ref().map(|s|format!("{} {} {:?} {:?} {}",s.revision,s.role,s.place,s.mode,s.message)),
            "teams_screen":c.teams_screen.as_ref().map(|t|format!("{} {} {} {}",t.revision,t.top,t.row,t.message)),
            "market_screen":c.market_screen.as_ref().map(|m|format!("{} {:?} {:?} {}",m.revision,m.place,m.mode,m.message)),
            "squad_screen":c.squad_screen.as_ref().map(|s|format!("{} {} {:?} {}",s.revision,s.cursor,s.mode,s.message)),
            "new_game":c.new_game.as_ref().map(|g|format!("{:?} {}",g.stage,g.message)),
            "squad_open":c.squad.is_some(),
            "squad_highlight":c.squad.as_ref().map(|s|s.highlight),
            "squad_picked":c.squad.as_ref().and_then(|s|s.picked),
            "interval_roster":c.interval_playback.as_ref().map(|p|p.timeline.snapshot.roster.clone()),
            "substitution_rules":format!("{:?}", self.substitution_rules),
            "remaining_subs":c.interval_playback.as_ref().map(|p|p.timeline.snapshot.remaining_subs),
            "history_top":c.history_top,
            "visible_history":if c.screen == Screen::History {Some(c.visible_history())} else {None},
            "pitch_markers":playback.map(|p| p.view().players.iter().zip(p.markers()).map(|(player,m)|serde_json::json!({"scene":player.scene,"player":player.player,"selector":m[0],"attribute":m[1],"position":player.position,"label":crate::timeline::numbered_marker(m[0]).to_string()})).collect::<Vec<_>>()),
            "match_clubs":playback.map(|p|p.club_names),
            "recent_actions":playback.map(|p|p.events.iter().rev().take(8).rev().map(|e|serde_json::json!({"text":e.text,"native":e.native})).collect::<Vec<_>>()),
            "instruction":c.instruction,
            "option_available":(0..8).map(|i|c.option_available(i)).collect::<Vec<_>>(),
            "save_path":self.save_path,
            "game_name":c.game_name,
            "load_entries":c.load_entries,
            "load_index":c.load_index,
            "club_view":c.remembered.club_view,
            "menus":[c.menu,c.preparation_menu,c.option],
            "speed":c.speed,
            "close_requested":c.close_requested,
            "screen":format!("{:?}",c.screen),
            "league_division":c.league_division,
            "notice":c.notice,
            "panel":format!("{:?}",c.editor.panel),
            "selected":format!("{:?}",c.editor.selected),
            "card":c.editor.card(),
            "carried":c.editor.carried_player(),
            "first":c.editor.campaign.club.first_team,
            "reserve":c.editor.campaign.club.reserves,
            "campaign":c.editor.campaign,
            "exhibition":c.exhibition,
            "job":c.job_id,
            "worker_pid":self.job.as_ref().map(|j|j.pid()).or_else(||self.live_job.as_ref().map(|j|j.pid())),
            "live_worker":self.live_job.is_some(),
            "match_stage":if c.interval_playback.is_some(){Some("incomplete")}else if c.playback.is_some(){Some("complete")}else{None},
            "resuming":c.is_resuming(),
            "loaded_frames":playback.map(|p|p.loaded_frames),
            "phase":playback.map(|p|format!("{:?}",p.phase)),
            "frames":playback.map(|p|p.cursor),
            "events":playback.map(|p|p.events.len()),
            "clock":playback.map(|p|p.view().clock),
            "score":playback.map(|p|p.view().score),
            "quick":c.quick.as_ref().map(|b|serde_json::json!({"stage":b.stage,"clubs":b.clubs,"score":b.score,"lines":b.lines,"scorers":b.scorers,"attendance":b.attendance})),
            "watched":c.watched.as_ref().map(|w|{let (shootout,steps,step)=w.with(|m|(m.shootout,m.steps.len(),(m.steps[w.at].clock,m.steps[w.at].score,m.steps[w.at].said)));serde_json::json!({"match":w.which,"shown":format!("{:?}",w.shown),"shootout":shootout,"matches":w.matches(),"at":w.at,"steps":steps,"clock":step.0,"score":step.1,"lines":step.2})}),
            "watch_match":c.watch_match,
            "league_played":crate::played_league::for_campaign(&c.editor.campaign),
            "players":playback.map(|p|p.view().players.len()),
            "message":c.message,
        })
    }
}

/// `12:29,10:00`: the program's start and the new game, each as hour and minute.
fn declared_clocks(text: &str) -> Option<Clocks> {
    let clock = |part: &str| {
        let (hour, minute) = part.split_once(':')?;
        Some((hour.parse().ok()?, minute.parse().ok()?))
    };
    let (start, new_game) = text.split_once(',')?;
    Some((clock(start)?, clock(new_game)?))
}

fn game_name(path: &std::path::Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .map(|ch| if ch.is_control() { '?' } else { ch })
        .collect()
}

/// Keep a DOS SAVE1.1-0 distinct from a native SAVE1.json in mixed choosers.
fn save_entry_name(path: &std::path::Path) -> String {
    if Application::original_save(path) {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .map(|ch| if ch.is_control() { '?' } else { ch })
            .collect()
    } else {
        game_name(path)
    }
}
