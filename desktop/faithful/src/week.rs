//! [designed:T80] The authenticated friendly-week receipt (research T81/T82),
//! pinned by digest: the one observed week's cash movement, transfer rows and
//! following fixture. No value here generalises beyond that week.
use crate::watched::{Feed, Match, Recorder};
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_season::{
    ask::{self, Question, Reply},
    guest_rng,
    machine::Machine,
    season_end::history::{seasonal_name, SaveFile},
    watch,
    week::menu,
    Inputs, SubstitutionRules, TransferNews,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

fn pinned_receipt(text: &str, sha: &str) -> WeekReceipt {
    let digest = format!("{:x}", Sha256::digest(text.as_bytes()));
    assert_eq!(digest, sha, "week receipt identity differs");
    serde_json::from_str(text).expect("the pinned week receipt parses")
}

pub const WEEK_RECEIPT: &str = include_str!("../assets/week-receipt.json");
pub const WEEK_RECEIPT_SHA256: &str =
    "821dd0c1fce2dd5024ec332aa3a3ff7c02bfb53cd37978f9b1991aa958536332";

/// [confirmed:archaeology T102] The witnessed week-28 cash flow and transfer
/// news of the late-season league campaign.
pub const LEAGUE_RECEIPT: &str = include_str!("../assets/league-week-receipt.json");
pub const LEAGUE_RECEIPT_SHA256: &str =
    "f4445d243e67e3bcc1ed693658831bd604bcd5567b9aa29b8edc51d0957b16a3";

/// [confirmed:archaeology T125] The purchase week's own statement: the
/// friendly week with the witnessed purchase staged and completed.
pub const PURCHASE_RECEIPT: &str = include_str!("../assets/purchase-week-receipt.json");
pub const PURCHASE_RECEIPT_SHA256: &str =
    "4237936ae289b562c1ecde3bb766175aeab59c6db1337f12cef31a0c84f6c5ad";

/// [confirmed:archaeology T129] The hire week's own statement: the friendly
/// week with the witnessed scout hire staged and completed (staff salaries
/// 4,236 per F129's rule).
pub const HIRE_RECEIPT: &str = include_str!("../assets/hire-week-receipt.json");
pub const HIRE_RECEIPT_SHA256: &str =
    "cd157fa80015f6a266622f84eec547a19ecfddb3e9d73fb6d1e3970d8a8fc165";

/// The late-season league campaign (prepared or played week 28).
pub fn is_league(campaign: &onenil_campaign::Campaign) -> bool {
    campaign.prepared_fixture.is_some() || campaign.league_played.is_some()
}

pub fn league_receipt() -> WeekReceipt {
    let digest = format!("{:x}", Sha256::digest(LEAGUE_RECEIPT.as_bytes()));
    assert_eq!(
        digest, LEAGUE_RECEIPT_SHA256,
        "league receipt identity differs"
    );
    serde_json::from_str(LEAGUE_RECEIPT).expect("the league receipt parses")
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferRow {
    pub player: String,
    pub from: String,
    pub to: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FollowingFixture {
    pub competition: u8,
    pub opponent: u16,
    pub flags: u8,
    pub name: String,
    pub manager: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceResearch {
    pub session: String,
    pub session_sha256: String,
    pub fixtures: String,
    pub fixtures_sha256: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekReceipt {
    pub schema: String,
    pub source_research: SourceResearch,
    pub club: u16,
    pub manager: u8,
    pub week: WeekIndex,
    pub cash: WeekCash,
    pub transfer_rows: Vec<TransferRow>,
    pub following_fixture: FollowingFixture,
    pub roster_unchanged: bool,
    pub interpretation: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekIndex {
    pub index_before: u8,
    pub index_after: u8,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekCash {
    pub before: i32,
    pub gate_receipts: i32,
    pub prize_money: i32,
    #[serde(default)]
    pub tv_coverage: i32,
    #[serde(default)]
    pub radio_coverage: i32,
    #[serde(default)]
    pub players_sold: i32,
    #[serde(default)]
    pub sponsorship: i32,
    #[serde(default)]
    pub directors_handout: i32,
    pub total_in: i32,
    pub player_salaries: i32,
    pub win_bonuses: i32,
    pub staff_salaries: i32,
    pub ground_maintenance: i32,
    #[serde(default)]
    pub players_bought: i32,
    #[serde(default)]
    pub contracts: i32,
    #[serde(default)]
    pub interest: i32,
    #[serde(default)]
    pub sundries: i32,
    pub total_out: i32,
    pub after: i32,
    pub overdraft_facility: i32,
}
impl WeekReceipt {
    /// [confirmed:archaeology 788b833 T93] Choose the completed match's week
    /// receipt. A persisted second result retains its own receipt after advance.
    /// A staged or posted witnessed purchase makes this the purchase week and a
    /// staged or posted witnessed hire the hire week (T125/T129); both staged
    /// together is unwitnessed, so the plain week's receipt stands and the
    /// campaign's own completion refuses the movement.
    pub fn for_campaign(campaign: &onenil_campaign::Campaign) -> Self {
        if is_league(campaign) {
            league_receipt()
        } else if campaign.second_fixture.is_some() {
            let receipt = onenil_campaign::sevilla_week::SevillaWeek::pinned()
                .expect("the pinned Sevilla week receipt authenticates");
            serde_json::from_value(receipt.presentation).expect("the pinned presentation parses")
        } else if campaign.purchase.is_some() && campaign.scout.is_none() {
            Self::purchase()
        } else if campaign.scout.is_some() && campaign.purchase.is_none() {
            Self::hire()
        } else {
            Self::pinned()
        }
    }

    /// Panic-free construction: the pinned digest guards every field, so a
    /// mismatch is a build/runtime invariant, not a recoverable error.
    pub fn pinned() -> Self {
        let digest = format!("{:x}", Sha256::digest(WEEK_RECEIPT.as_bytes()));
        assert_eq!(digest, WEEK_RECEIPT_SHA256, "week receipt identity differs");
        serde_json::from_str(WEEK_RECEIPT).expect("the pinned week receipt parses")
    }

    /// [confirmed:archaeology T125] The purchase week's own receipt, bound to
    /// the campaign's pinned purchase week (funds 13,751).
    pub fn purchase() -> Self {
        let receipt = pinned_receipt(PURCHASE_RECEIPT, PURCHASE_RECEIPT_SHA256);
        let pinned = onenil_campaign::purchase::PurchaseWeek::pinned()
            .expect("the pinned purchase week authenticates");
        assert_eq!(
            receipt.cash.after, pinned.cash.funds,
            "the purchase receipt's funds differ from the pinned purchase week"
        );
        receipt
    }

    /// [confirmed:archaeology T129] The hire week's own receipt, bound to the
    /// campaign's pinned scout week (funds 391,527).
    pub fn hire() -> Self {
        let receipt = pinned_receipt(HIRE_RECEIPT, HIRE_RECEIPT_SHA256);
        let pinned = onenil_campaign::staff::ScoutWeek::pinned()
            .expect("the pinned scout week authenticates");
        assert_eq!(
            receipt.cash.after, pinned.cash.funds,
            "the hire receipt's funds differ from the pinned scout week"
        );
        receipt
    }
}

/// [confirmed: F05] Watch match is byte `+0xF2` of the week-state record.
const WATCH_AT: usize = 0xF2;
/// [confirmed: F229] The configuration's five settings: Watch match, Sacking, Auto save game, Friendlies, Auto player
/// select.
const SETTINGS: std::ops::RangeInclusive<usize> = WATCH_AT..=0xF6;

/// [confirmed: F05] the world's own Watch match setting.
pub fn watch_match_on(world: &World) -> bool {
    world.save_bytes()[Region::State.offset() + WATCH_AT] != 0
}

/// [designed:T199] The configuration panel's Watch match choice, written into the world as the original keeps it, so that F7
/// saves what the player chose.
pub fn with_watch_match(world: &World, on: bool) -> Result<World, String> {
    let mut bytes = world.save_bytes().to_vec();
    bytes[Region::State.offset() + WATCH_AT] = u8::from(on);
    World::new(bytes, world.league.clone())
}

/// [designed:T260] The configuration box's Return on row `row` (1 to 5), written into the world as the original keeps it.
pub fn with_setting_turned(world: &World, row: usize) -> Result<World, String> {
    let mut bytes = world.save_bytes().to_vec();
    let at = Region::State.offset() + SETTINGS.start() + row - 1;
    bytes[at] = u8::from(bytes[at] == 0);
    World::new(bytes, world.league.clone())
}

/// [designed:T260] The settings the player turned since `machine` was carried, put into it.
pub(crate) fn take_settings(machine: &mut Machine, world: &World) {
    for at in SETTINGS {
        let value = world.save_bytes()[Region::State.offset() + at];
        machine.world.set_u8(Region::State, at, value);
    }
}

/// [designed:T199] The machine of the last week, when it still stands for this world (the five settings aside).
pub(crate) fn still_current(machine: &Machine, world: &World) -> bool {
    let (held, now) = (machine.world.to_save_bytes(), world.save_bytes());
    let state = Region::State.offset();
    held.len() == now.len()
        && (0..held.len())
            .all(|at| held[at] == now[at] || SETTINGS.contains(&at.wrapping_sub(state)))
}

/// The week's world and machine, its transfer news and its shown matches.
pub type Watched = (World, Machine, Vec<TransferNews>, Arc<Vec<Match>>);

/// [designed:T199] PLAY NEXT GAME in a world session: the native week on a copy of the session's machine (the world and the
/// data-segment cells a week leaves for the next one), made from the player's own `1-0.EXE` (rule 17) when there is none to
/// carry. The caller keeps the returned machine for the next week. A week that stops at a routine not ported yet changes
/// nothing and says where; no panic. A second human manager is refused first (owner decision O5). With Watch match on
/// the shown matches are kept for the window. The questions of the week are answered No and the team plays unchanged (O10-O13).
pub fn play_world_week(
    world: &World,
    exe: Option<Exe>,
    carried: Option<&Machine>,
) -> Result<(World, Machine, Vec<TransferNews>), String> {
    play_world_week_watching(world, exe, carried)
        .map(|(world, machine, news, _)| (world, machine, news))
}

/// [designed:T250] [`play_world_week`] with the shown matches it played, when Watch match is on.
pub fn play_world_week_watching(
    world: &World,
    exe: Option<Exe>,
    carried: Option<&Machine>,
) -> Result<Watched, String> {
    play_world_week_answering(world, exe, carried, Vec::new(), "SAVE1")
        .map(|(world, machine, news, matches, _, _, _)| (world, machine, news, matches))
}

/// A played week: what [`Watched`] holds, and the seasonal game when the season ended with a yes (F240).
pub type Played = (
    World,
    Machine,
    Vec<TransferNews>,
    Arc<Vec<Match>>,
    Option<SaveFile>,
    Option<onenil_season::CupScreens>,
    Option<onenil_season::DrawnRounds>,
);

/// [designed: T296] Play a browser quick week using the desktop's world-week
/// adapter, its headless replies and a carried machine.
pub fn play_quick_browser_week(
    world: &World,
    exe: Arc<Exe>,
    carried: Option<&Machine>,
    substitutions: SubstitutionRules,
) -> Result<(World, Machine), String> {
    let quick = with_watch_match(world, false)?;
    let (next, machine, ..) = play_world_week_with_exe(
        &quick,
        Ok(exe),
        carried,
        Vec::new(),
        "SAVE1",
        None,
        None,
        substitutions,
    )?;
    Ok((next, machine))
}

/// [designed:T203] [`play_world_week_watching`] with the answers to the week's questions; `game` is the game's name, of
/// which the seasonal file takes its own.
pub fn play_world_week_answering(
    world: &World,
    exe: Option<Exe>,
    carried: Option<&Machine>,
    answers: Vec<u8>,
    game: &str,
) -> Result<Played, String> {
    play_world_week_asking(world, exe, carried, answers, game, None, None)
}

/// [designed: T202] What answers the week's questions while it is played; it may block, and the week waits.
pub type Answerer = Box<dyn FnMut(&Question, &GuestWorld) -> Reply + Send>;

/// [designed: T298] The native match's observations and key waits, shared by
/// the desktop and browser week presenters.
pub trait MatchPresentation: Send + Sync {
    fn observe(&self, moment: watch::Moment);
    fn key(&self, point: watch::KeyPoint, page: Option<Vec<u8>>) -> Option<watch::Key>;
    fn short_board(&self, _kind: watch::ShortBoardKind, _page: crate::original_screen::Page) {}
    fn injury_notice(
        &self,
        point: watch::KeyPoint,
        cells: Vec<u8>,
        _seconds: u16,
    ) -> Option<watch::Key> {
        self.key(point, Some(cells))
    }
}

impl MatchPresentation for Feed {
    fn observe(&self, moment: watch::Moment) {
        self.take(moment);
    }

    fn key(&self, point: watch::KeyPoint, page: Option<Vec<u8>>) -> Option<watch::Key> {
        self.key_point(point, page)
    }

    fn short_board(&self, kind: watch::ShortBoardKind, page: crate::original_screen::Page) {
        self.show_short_board(kind, page);
    }

    fn injury_notice(
        &self,
        _: watch::KeyPoint,
        cells: Vec<u8>,
        seconds: u16,
    ) -> Option<watch::Key> {
        Feed::injury_notice(self, cells, seconds)
    }
}

/// [designed: T298] Run a browser week with the same machine and save
/// transaction as the desktop. The caller owns the playback and key waits.
pub fn play_watched_browser_week(
    world: &World,
    exe: Arc<Exe>,
    carried: &Machine,
    substitutions: SubstitutionRules,
    presenter: Arc<dyn MatchPresentation>,
) -> Result<(World, Machine), String> {
    let watching = with_watch_match(world, true)?;
    let (next, machine, ..) = play_world_week_presented(
        &watching,
        Ok(exe),
        Some(carried),
        Vec::new(),
        "SAVE1",
        None,
        Some(presenter),
        substitutions,
    )?;
    Ok((next, machine))
}

/// [designed: T202] [`play_world_week_answering`], the week's questions asked of `answerer`; with none, the headless week's
/// answers.
pub fn play_world_week_asking(
    world: &World,
    exe: Option<Exe>,
    carried: Option<&Machine>,
    answers: Vec<u8>,
    game: &str,
    answerer: Option<Answerer>,
    // [designed: T253] with a feed the match is told to it as it is played and waits for it; nothing is kept here
    feed: Option<Arc<Feed>>,
) -> Result<Played, String> {
    let exe = exe.map(Arc::new).ok_or_else(|| {
        "The week needs your 1-0.EXE, which was not found; nothing changed.".to_owned()
    });
    play_world_week_with_exe(
        world,
        exe,
        carried,
        answers,
        game,
        answerer,
        feed,
        SubstitutionRules::Original,
    )
}

/// [designed: T267] Play with the same executable the window loaded, or report its lookup error.
pub(crate) fn play_world_week_with_exe(
    world: &World,
    exe: Result<Arc<Exe>, String>,
    carried: Option<&Machine>,
    answers: Vec<u8>,
    game: &str,
    answerer: Option<Answerer>,
    feed: Option<Arc<Feed>>,
    substitution_rules: SubstitutionRules,
) -> Result<Played, String> {
    play_world_week_presented(
        world,
        exe,
        carried,
        answers,
        game,
        answerer,
        feed.map(|feed| feed as Arc<dyn MatchPresentation>),
        substitution_rules,
    )
}

fn play_world_week_presented(
    world: &World,
    exe: Result<Arc<Exe>, String>,
    carried: Option<&Machine>,
    answers: Vec<u8>,
    game: &str,
    answerer: Option<Answerer>,
    feed: Option<Arc<dyn MatchPresentation>>,
    substitution_rules: SubstitutionRules,
) -> Result<Played, String> {
    let (first, second) = world.humans();
    if first != 0 && second != 0 {
        return Err(
            "Two-manager weeks are not played here (owner decision O5); nothing changed.".into(),
        );
    }
    let watching = watch_match_on(world);
    let mut machine = match carried.filter(|m| still_current(m, world)) {
        Some(machine) => machine.clone(),
        None => Machine::load(exe?, world.league.clone(), world.save_bytes().to_vec())?,
    };
    take_settings(&mut machine, world);
    machine
        .world
        .set_u8(Region::State, WATCH_AT, u8::from(watching));
    let inputs = Inputs {
        watch_match: watching,
        answers,
    };
    let name = seasonal_name(&machine.world, game);
    // the generator's state is the seed word of the image, so each week takes it up where the last one left it
    let recorder = Arc::new(Mutex::new(Recorder::default()));
    let log = recorder.clone();
    let live = feed.clone();
    let presentation = feed
        .as_ref()
        .and_then(|feed| Some((feed.clone(), machine.world.exe()?.clone(), world.clone())));
    let short = presentation.clone().filter(|_| !watching);
    let team_statistics = presentation.map(|(_, exe, before)| (exe, before, machine.world.clone()));
    let played = || {
        let injury = short
            .as_ref()
            .map(|(_, exe, before)| (exe.clone(), before.clone()));
        let advance = || {
            let mut advance = || {
                machine.advance_with_substitution_rules(
                    &mut guest_rng(),
                    &inputs,
                    substitution_rules,
                )
            };
            match short {
                Some((feed, exe, before)) => watch::short_boards(
                    move |kind, board| {
                        if let Some(mut page) = crate::watched::short_board(&exe, &before, &board) {
                            if kind == watch::ShortBoardKind::PenaltyNotice
                                && crate::watched::penalty_message(&exe, &mut page).is_none()
                            {
                                return;
                            }
                            feed.short_board(kind, page);
                        }
                    },
                    advance,
                ),
                None => advance(),
            }
        };
        watch::watch(
            move |moment| match &live {
                Some(feed) => feed.observe(moment),
                None => {
                    if let Ok(mut recorder) = log.lock() {
                        recorder.take(moment);
                    }
                }
            },
            || match feed {
                Some(feed) => watch::keys(
                    move |point| {
                        let page = watch::screen();
                        if let (watch::At::Screen, Some((exe, before, guest))) =
                            (point.poll.at, &team_statistics)
                        {
                            if let Some(board) = watch::take_team_statistics(guest) {
                                if let Some(drawn) =
                                    crate::watched::short_board(exe, before, &board)
                                {
                                    let cells = drawn
                                        .0
                                        .into_iter()
                                        .flat_map(|(code, colour)| [code, colour])
                                        .collect();
                                    return feed.key(point, Some(cells));
                                }
                            }
                        }
                        if let (watch::At::Notice, Some((exe, before))) = (point.poll.at, &injury) {
                            if let Some((board, seconds)) = watch::take_injury_board() {
                                let mut cells = page.unwrap_or_default();
                                if let Some(board) =
                                    crate::watched::short_board(exe, before, &board)
                                {
                                    // [confirmed: F635 §3] the original drew the notice in row 25.
                                    let board_cells = (crate::original_screen::ROWS - 1)
                                        * crate::original_screen::COLUMNS;
                                    for (out, (code, colour)) in
                                        cells.chunks_exact_mut(2).zip(board.0).take(board_cells)
                                    {
                                        out.copy_from_slice(&[code, colour]);
                                    }
                                }
                                return feed.injury_notice(point, cells, seconds);
                            }
                        }
                        feed.key(point, page)
                    },
                    advance,
                ),
                None => advance(),
            },
        )
    };
    let advanced = match answerer {
        Some(answerer) => ask::with(answerer, played),
        None => played(),
    };
    let report = advanced.map_err(|stop| {
        format!(
            "The week stops at {}, which is not ported yet; nothing changed.",
            stop.0
        )
    })?;
    // [confirmed: F224 item 8] the game is back at its menu, which has drawn its panel
    menu::return_to_menu(&mut machine.world);
    let next = World::new(machine.world.to_save_bytes(), world.league.clone())?;
    let seasonal = report.seasonal.map(|bytes| SaveFile { name, bytes });
    let matches = recorder
        .lock()
        .map(|mut r| std::mem::take(&mut *r))
        .unwrap_or_default()
        .finish();
    Ok((
        next,
        machine,
        report.news,
        matches,
        seasonal,
        report.cup_draw,
        report.drawn,
    ))
}

/// [designed:T199] The player's own `1-0.EXE` from the private cache, when there is one.
pub fn cached_exe() -> Option<Exe> {
    Exe::find_cached().and_then(|path| Exe::load(path).ok())
}

/// [designed:T200, rule 17] The player's own executable with the palette beside it, for the screens drawn from them.
pub fn cached_original() -> Option<crate::controller::Original> {
    let path = Exe::find_cached()?;
    original_with_palette(&path, Arc::new(Exe::load(&path).ok()?)).ok()
}

/// [designed: T267] The palette comes from the same folder as the chosen executable.
pub(crate) fn original_with_palette(
    path: &Path,
    exe: Arc<Exe>,
) -> Result<crate::controller::Original, String> {
    let palette_path = path.with_file_name("1-0.PAL");
    let bytes = std::fs::read(&palette_path)
        .map_err(|error| format!("cannot read {}: {error}", palette_path.display()))?;
    let colours = crate::original_screen::palette(&bytes).ok_or_else(|| {
        let expected = crate::original_screen::PALETTE_BYTES;
        let reason = if bytes.len() == expected {
            "RGB component outside the VGA range of 0 to 63".into()
        } else {
            format!("expected {expected} bytes, got {}", bytes.len())
        };
        format!("invalid palette at {}: {reason}", palette_path.display())
    })?;
    Ok(crate::controller::Original { exe, colours })
}

/// [designed:T199, owner decision O3] F7 in a world session: the player's DOS `.1-0` written byte for byte from the world's
/// guest image (T166's writer: the 28 blocks in F03's order, which is the image as it stands), through a temporary file and a
/// rename so a failed write leaves the old file whole. The league file is never written (T166's hazard).
pub fn write_world_save(world: &World, path: &std::path::Path) -> Result<(), String> {
    write_game_file(world.save_bytes(), path)
}

/// [confirmed: F241 item 5.4] a seasonal file as a world of its own, with the game's league data and the manager of the turn.
pub fn past_world(live: &World, mut bytes: Vec<u8>) -> Result<World, String> {
    let at = Region::State.offset() + 4;
    if let Some(manager) = bytes.get_mut(at) {
        *manager = live.manager_slot();
    }
    World::new(bytes, live.league.clone())
}

/// [designed:T203] A game file written whole or not at all.
pub fn write_game_file(bytes: &[u8], path: &std::path::Path) -> Result<(), String> {
    use std::io::Write;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".new");
    let temporary = std::path::PathBuf::from(temporary);
    let written = std::fs::File::create(&temporary)
        .and_then(|mut file| file.write_all(bytes).and_then(|_| file.sync_all()))
        .and_then(|_| std::fs::rename(&temporary, path));
    written.map_err(|error| {
        let _ = std::fs::remove_file(&temporary);
        format!("cannot write {}: {error}", path.display())
    })
}

/// [confirmed: F248 item 2, `0006:1D1C-1D2A`] after the advance the game saves itself when the byte `+0xF4` of the week-state
/// record `[DS:D7D2]` (the setting Auto save game, F229) is not 0.
pub fn auto_save_on(world: &World) -> bool {
    world
        .save_bytes()
        .get(Region::State.offset() + 0xF4)
        .is_some_and(|&setting| setting != 0)
}
