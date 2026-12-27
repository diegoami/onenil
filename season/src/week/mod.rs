//! [confirmed: archaeology `static/1-0-exe/week.md` (T157), `sub_4D08` 4D08-4F80] The week
//! advance as a pipeline of named steps. Steps 1 and 13 are ported here; every other step calls a
//! stub file that returns `Unported(<routine>)` and names the task that owns it.
use crate::{GameRng, Inputs, Unported, WeekReport};
use onenil_campaign::guest::{GuestWorld, Region};

pub mod awards;
pub mod computer_team;
pub mod contracts;
pub mod cup_tail;
pub mod cups;
pub mod duty;
pub mod eligibility;
pub mod european;
pub mod european_groups;
pub mod finance;
pub mod fulltime;
pub mod generated;
pub mod goal;
pub mod headless;
pub mod hooks;
pub mod human_contracts;
pub mod human_squads;
pub mod income;
pub mod kit_colours;
pub mod league_round;
pub mod league_tail;
pub mod leave;
pub mod lineup_sort;
pub mod managers;
pub mod market;
pub mod marking;
pub mod match_play;
pub mod matchday;
pub mod menu;
pub mod new_players;
pub mod pause;
pub mod prepare;
pub mod presentation;
pub mod proximity;
pub mod result;
pub mod scene_codes;
pub mod scene_fill;
pub mod short_step;
pub mod shown;
pub mod squad_pass;
pub mod stadium;
pub mod staff_ratings;
pub mod substitute;
pub mod substitutions;
pub mod team_repair;
pub mod team_screen;
pub mod team_setup;

/// A step of `01EF:4D08`: its number in week.md, name, the routine it calls first, whether it is
/// ported, and the task that owns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub number: u8,
    pub name: &'static str,
    pub routine: &'static str,
    pub ported: bool,
    pub owner: &'static str,
}

const fn step(
    number: u8,
    name: &'static str,
    routine: &'static str,
    ported: bool,
    owner: &'static str,
) -> Step {
    Step {
        number,
        name,
        routine,
        ported,
        owner,
    }
}

/// The thirteen steps in the order the original runs them.
pub const STEPS: [Step; 13] = [
    step(1, "the week", "01EF:4D16-4D53", true, "T169"),
    step(2, "the matchday", matchday::ROUTINE, false, matchday::OWNER),
    step(
        3,
        "after the matchday, by kind",
        league_round::ROUTINE,
        false,
        league_round::OWNER,
    ),
    step(4, "draws on fixed weeks", cups::ROUTINE, false, cups::OWNER),
    step(5, "finance", finance::ROUTINE, false, finance::OWNER),
    step(
        6,
        "the human squads",
        squad_pass::ROUTINE,
        false,
        squad_pass::OWNER,
    ),
    step(
        7,
        "the computer clubs' transfer market",
        market::ROUTINE,
        false,
        market::OWNER,
    ),
    step(8, "debt", managers::ROUTINE, false, managers::OWNER),
    step(
        9,
        "every sixth week: the call-up",
        duty::ROUTINE,
        false,
        duty::OWNER,
    ),
    step(
        10,
        "the season end and the board",
        "01EF:29CE",
        false,
        managers::OWNER,
    ),
    step(11, "jobs", "01EF:3A66", false, managers::OWNER),
    step(12, "flagged weeks", awards::ROUTINE, false, awards::OWNER),
    step(13, "next week's flags", "01EF:4F00-4F7D", true, "T169"),
];

/// [confirmed: `seg_01EF_07.asm` 4D2D, `static/1-0-exe/week.md`] The season schedule is the byte at
/// `DS:A26A + week` of the data segment, one competition kind per week 0..=58 (0 league, 1 friendly,
/// 3 League Cup, 4 FA Cup, 5 European, 10 an end). [designed: owner, 2026-12-19, CLAUDE.md rule 17]
/// It is read from the player's own `1-0.EXE` (`GuestWorld::ds`); no copy of it is embedded.
pub const SCHEDULE_AT: usize = 0xA26A;

/// The competition kind of `week`, read from the executable's data segment.
pub fn schedule_kind(world: &GuestWorld, week: u8) -> Option<u8> {
    world.ds(SCHEDULE_AT + usize::from(week), 1).map(|b| b[0])
}

const STATE_WEEK: usize = 0;
const STATE_FLAG: usize = 4;
const CLEAR_A: usize = 0x30;
const CLEAR_B: usize = 0x44;
const CLEAR_LEN: usize = 20;
const CLUBS: usize = 176;
const RECORD62_FLAG: usize = 0x3A;

/// Step 1 [confirmed: 4D16-4D53]: game state +4 := 1, the week byte incremented, and on a league
/// week (schedule byte 0) the 20 bytes at +0x30 and +0x44 cleared. Returns the new week.
pub fn step1_week(world: &mut GuestWorld) -> Result<u8, Unported> {
    let next = world.u8(Region::State, STATE_WEEK).wrapping_add(1);
    // the original indexes the table with the byte; past its 59 entries it reads the data after it
    let kind = schedule_kind(world, next).ok_or(Unported("DS:A26A (no 1-0.EXE attached)"))?;
    world.set_u8(Region::State, STATE_FLAG, 1);
    world.set_u8(Region::State, STATE_WEEK, next);
    let week = next;
    if kind == 0 {
        for at in [CLEAR_A, CLEAR_B] {
            world.region_mut(Region::State)[at..at + CLEAR_LEN].fill(0);
        }
    }
    Ok(week)
}

/// Step 13 [confirmed: 4F00-4F7D]: for every club, byte 0x3A of its 62-byte record := 1 for a
/// human club (`DS:DCBA`, `DS:DCBB`), or when the club's calendar kind for the next week is 3, 4
/// or 6 and the next week is 37, 51 or 57; else 0.
/// [designed] a calendar read past the club's 58 weeks takes the following bytes of the region,
/// and past the region reads 0, as no kind (the original reads other memory there).
pub fn step13_flags(world: &mut GuestWorld) {
    let week = world.u8(Region::State, STATE_WEEK);
    let next = week.wrapping_add(1);
    let humans = [
        world.u8(Region::HumanClubs, 0),
        world.u8(Region::HumanClubs, 1),
    ];
    for club in 1..=CLUBS {
        let flag = if humans.contains(&(club as u8)) {
            1
        } else {
            let at = 174 * (club - 1) + 3 * usize::from(week);
            let kind = world.region(Region::Clubs174).get(at).copied().unwrap_or(0);
            u8::from((3..=4).contains(&kind) || kind == 6) & u8::from(matches!(next, 37 | 51 | 57))
        };
        world.set_u8(Region::Clubs62, 62 * (club - 1) + RECORD62_FLAG, flag);
    }
}

/// `01EF:4D08`: the week advance, step by step. Stops at the first step not ported yet.
pub fn advance(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    inputs: &Inputs,
) -> Result<WeekReport, Unported> {
    advance_with(world, rng, inputs, &mut matchday::Native)
}

/// The season's last week (`DS:A26A` kind 10).
const LAST_WEEK: u8 = 0x3A;

/// [confirmed: F523 item 8.7, the listing `01EF:4E75`-`4E8C`] [designed: owner O13] the season's end in week 58, before
/// the board: the question whether to save the full seasonal information (`inputs.answers`, no answer is N; on `Y` the
/// game is saved with the week byte one lower, F240). Returns the seasonal game's bytes and the inputs with the answer.
fn season_save(world: &mut GuestWorld, inputs: &Inputs) -> (Option<Vec<u8>>, Inputs) {
    // [designed: T202] an answer fixed beforehand stands; else the player is asked here, where the original asks
    let mut said = inputs.clone();
    if said.answers.is_empty() {
        let question = crate::ask::Question::SaveSeason;
        if crate::ask::yes_or_no(question, true, world) {
            said.answers.push(b'y');
        }
    }
    // the file's name is the caller's (`seasonal_name`, from the game's own file name)
    let seasonal = crate::season_end::history::seasonal_save(world, "", &said).map(|f| f.bytes);
    (seasonal, said)
}

/// [confirmed: the listing `01EF:4EA7`-`4EAA`] after week 58's board: the clubs' scores and ranks (`25FD`) and the new
/// season's head (`2CD1`, which leaves the week 0 and counts the season).
fn season_turn(world: &mut GuestWorld, rng: &mut GameRng, said: &Inputs) -> Result<(), Unported> {
    crate::season_end::clubs::run(world, rng, said)?;
    crate::season_end::head::run(world, rng, said)
}

/// [designed: T173] `advance` with the matchday's hooks given: the machine (`Machine::advance`) passes its own
/// (`hooks::MachineHooks`); `advance` passes the defaults, which refuse with the routines' addresses.
pub fn advance_with(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    inputs: &Inputs,
    hooks: &mut dyn matchday::Hooks,
) -> Result<WeekReport, Unported> {
    let mut report = WeekReport::default();
    crate::ask::set_week_news(&[]);
    crate::ask::begin_player_panel(None);
    let week = step1_week(world)?;
    report.week = week;
    report.steps_run.push(1);
    matchday::run_with(world, rng, inputs, hooks)?;
    // the later steps call their stubs in the original's order once step 2 is ported
    league_round::run(world, rng, inputs)?;
    report.cup_draw = league_round::cup_screens(world);
    // [confirmed: F475 §4, F523 §8] results and tables as `4ACD` leaves them, before later draws and finance.
    if let Some(screens) = &report.cup_draw {
        presentation::show(
            presentation::Page::Results {
                week: screens.week,
                class: screens.class,
            },
            world,
        );
    }
    cups::run(world, rng, inputs)?;
    // 4D08 (F523 item 8): a cup week draws its next round, any other week may run a European round
    european::run(world, rng, inputs)?;
    let kinds = cups::drawn(world);
    report.drawn = (!kinds.is_empty()).then(|| crate::DrawnRounds {
        kinds,
        save: world.to_save_bytes(),
    });
    finance::run(world, rng, inputs)?;
    squad_pass::run(world, rng, inputs)?;
    crate::ask::begin_player_panel(hooks.skills_panel());
    report.news = market::run_with(world, rng, inputs, hooks.best_players())?;
    crate::ask::set_week_news(&report.news);
    // [confirmed: F220 §5, F523 §8] `3A1D` shows the news before a debt or season-save question.
    if !report.news.is_empty() {
        presentation::show(presentation::Page::TransferNews, world);
    }
    managers::run(world, rng, inputs)?;
    duty::run(world, rng, inputs)?;
    // [confirmed: the listing `01EF:4E75`-`4EAD`] week 58 asks and saves before the board, and turns the season after it
    let said = (world.u8(Region::State, STATE_WEEK) == LAST_WEEK).then(|| {
        let (seasonal, said) = season_save(world, inputs);
        report.seasonal = seasonal;
        said
    });
    for manager in 1..=2 {
        managers::board(world, rng, manager, hooks.result_flag())?;
    }
    if let Some(said) = said {
        season_turn(world, rng, &said)?;
    }
    managers::jobs(world, rng)?;
    awards::run(world, rng, inputs)?;
    // 4D08 item 10 (F523): the manager's slot is 1 again
    world.set_u8(Region::State, STATE_FLAG, 1);
    step13_flags(world);
    report.steps_run.push(13);
    Ok(report)
}

/// A synthetic world (no original byte) for the differentials and the examples.
pub fn blank_world() -> GuestWorld {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    GuestWorld::load(save, League::new(data).unwrap()).unwrap()
}

/// The differential of step 13 (`tools/step13_oracle.py`, `tools/diff/T169.py`): a line
/// `week human1 human2 k1..k176 s1..s176` (`k<c>` the club's calendar kind at the byte step 13
/// reads, `s<c>` its stale flag byte) answers the 176 flag bytes.
pub fn diff(input: &str) -> Option<String> {
    let v: Vec<u8> = input
        .split_whitespace()
        .map(|t| t.parse().ok())
        .collect::<Option<_>>()?;
    if v.len() != 3 + 2 * CLUBS {
        return None;
    }
    let mut w = blank_world();
    let week = v[0];
    w.set_u8(Region::State, 0, week);
    w.set_u8(Region::HumanClubs, 0, v[1]);
    w.set_u8(Region::HumanClubs, 1, v[2]);
    for c in 0..CLUBS {
        let at = 174 * c + 3 * usize::from(week);
        if at < Region::Clubs174.size() {
            w.set_u8(Region::Clubs174, at, v[3 + c]);
        }
        w.set_u8(Region::Clubs62, 62 * c + RECORD62_FLAG, v[3 + CLUBS + c]);
    }
    step13_flags(&mut w);
    let out: Vec<String> = (0..CLUBS)
        .map(|c| w.u8(Region::Clubs62, 62 * c + RECORD62_FLAG).to_string())
        .collect();
    Some(out.join(" "))
}
