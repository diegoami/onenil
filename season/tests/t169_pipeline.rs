//! T169: the week advance as a pipeline (archaeology `week.md` T157, `sub_4D08` 4D08-4F80).
//! Synthetic images only: no original byte.
use onenil_campaign::exe::{Exe, DS_PARAGRAPH};
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::{self, schedule_kind, SCHEDULE_AT, STEPS};
use onenil_season::{advance, guest_rng, Inputs, Unported};
use std::sync::Arc;

/// The kind of each week as week.md lists them (a table of the weeks, not of the bytes).
fn kind_of(week: usize) -> u8 {
    match week {
        0 | 58 => 10,
        1..=4 => 1,
        8 | 14 | 18 | 25 | 31 | 37 => 3,
        23 | 29 | 35 | 41 | 46 | 51 => 4,
        10 | 12 | 20 | 22 | 27 | 33 | 39 | 43 | 48 | 53 | 57 => 5,
        _ => 0,
    }
}

/// A synthetic executable whose data segment holds the schedule at `DS:A26A` (weeks 0..=58).
fn synthetic_exe() -> Exe {
    let mut image = vec![0xEEu8; DS_PARAGRAPH * 16 + 0xA530];
    for week in 0..=58 {
        image[DS_PARAGRAPH * 16 + SCHEDULE_AT + week] = kind_of(week);
    }
    Exe::from_image(image)
}

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    GuestWorld::load(save, League::new(data).unwrap())
        .unwrap()
        .with_exe(Arc::new(synthetic_exe()))
}

/// [designed] The stop is some `Unported` step whose routine a stub file names with its owner task; while
/// step 2's stub is unchanged it is the matchday's `0AB9:EAB6` (T170). A port that moves the first
/// unported routine on does not edit this test.
fn assert_stops_at_a_known_stub(result: &Result<onenil_season::WeekReport, Unported>) {
    let Err(Unported(routine)) = result else {
        panic!("the week ran to its end: {result:?}")
    };
    let mut w = world();
    let mut rng = guest_rng();
    let i = Inputs::default();
    // a ported step 2 returns Ok and is not a stop; every stop a stub or a deeper port names is a routine address
    assert!(
        routine.len() == 9 && routine.as_bytes()[4] == b':',
        "{routine}"
    );
    if week::matchday::run(&mut w, &mut rng, &i) == Err(Unported("0AB9:EAB6")) {
        assert_eq!(
            *routine, "0AB9:EAB6",
            "step 2 is still the stub: the stop is the matchday"
        );
        assert_eq!(week::matchday::OWNER, "T170");
    }
}

fn set_week(w: &mut GuestWorld, week: u8) {
    w.set_u8(Region::State, 0, week);
}

fn calendar(w: &mut GuestWorld, club: usize, week: usize, kind: u8) {
    w.set_u8(Region::Clubs174, 174 * (club - 1) + 3 * (week - 1), kind);
}

fn flag(w: &GuestWorld, club: usize) -> u8 {
    w.u8(Region::Clubs62, 62 * (club - 1) + 0x3A)
}

#[test]
fn the_schedule_is_read_from_the_executables_data_segment() {
    let w = world();
    let count = |kind: u8| {
        (0..=58u8)
            .filter(|&k| schedule_kind(&w, k) == Some(kind))
            .count()
    };
    assert_eq!(count(0), 30);
    assert_eq!(count(1), 4);
    assert_eq!(count(3), 6);
    assert_eq!(count(4), 6);
    assert_eq!(count(5), 11);
    assert_eq!(count(10), 2);
    // a week the executable marks differently follows the executable, not a constant
    let mut image = synthetic_exe().image().to_vec();
    image[DS_PARAGRAPH * 16 + SCHEDULE_AT + 8] = 0;
    let altered = world().with_exe(Arc::new(Exe::from_image(image)));
    assert_eq!(schedule_kind(&altered, 8), Some(0));
}

#[test]
fn step_1_without_an_executable_stops_and_changes_nothing() {
    let w0 = world();
    let mut w = GuestWorld::load(w0.image().to_vec(), w0.league().clone()).unwrap();
    w.set_u8(Region::State, 0, 4);
    assert!(week::step1_week(&mut w).is_err());
    assert_eq!(w.u8(Region::State, 0), 4);
}

#[test]
fn step_1_increments_the_week_and_clears_on_a_league_week() {
    let mut w = world();
    set_week(&mut w, 4); // -> week 5, a league week
    w.region_mut(Region::State)[0x30..0x30 + 20].fill(0xAA);
    w.region_mut(Region::State)[0x44..0x44 + 20].fill(0xBB);
    w.set_u8(Region::State, 0x2F, 0xCC);
    w.set_u8(Region::State, 0x58, 0xDD);
    assert_eq!(week::step1_week(&mut w), Ok(5));
    assert_eq!(w.u8(Region::State, 0), 5);
    assert_eq!(w.u8(Region::State, 4), 1);
    assert!(w.region(Region::State)[0x30..0x30 + 20]
        .iter()
        .all(|&b| b == 0));
    assert!(w.region(Region::State)[0x44..0x44 + 20]
        .iter()
        .all(|&b| b == 0));
    assert_eq!(w.u8(Region::State, 0x2F), 0xCC, "the byte before is kept");
    assert_eq!(w.u8(Region::State, 0x58), 0xDD, "the byte after is kept");
}

#[test]
fn step_1_keeps_the_bytes_on_a_cup_week() {
    let mut w = world();
    set_week(&mut w, 7); // -> week 8, the League Cup
    w.region_mut(Region::State)[0x30..0x30 + 20].fill(0xAA);
    w.region_mut(Region::State)[0x44..0x44 + 20].fill(0xBB);
    week::step1_week(&mut w).unwrap();
    assert_eq!(w.u8(Region::State, 0), 8);
    assert!(w.region(Region::State)[0x30..0x30 + 20]
        .iter()
        .all(|&b| b == 0xAA));
    assert!(w.region(Region::State)[0x44..0x44 + 20]
        .iter()
        .all(|&b| b == 0xBB));
}

#[test]
fn step_13_flags_the_finals_of_weeks_37_51_57() {
    for (week, kind) in [(36u8, 3u8), (50, 4), (56, 6)] {
        let mut w = world();
        set_week(&mut w, week);
        calendar(&mut w, 7, usize::from(week) + 1, kind);
        calendar(&mut w, 8, usize::from(week) + 1, 0);
        w.region_mut(Region::Clubs62)[62 * 7 - 4] = 0x77; // a stale flag on club 8 is cleared
        week::step13_flags(&mut w);
        assert_eq!(flag(&w, 7), 1, "week {week}: the final's club");
        assert_eq!(flag(&w, 8), 0, "week {week}: a club with no kind");
    }
}

#[test]
fn step_13_ignores_a_cup_tie_that_is_not_a_final() {
    let mut w = world();
    set_week(&mut w, 7); // next week 8: League Cup round, not a final
    calendar(&mut w, 3, 8, 3);
    week::step13_flags(&mut w);
    assert_eq!(flag(&w, 3), 0);
    // a final week, but a league kind
    set_week(&mut w, 36);
    calendar(&mut w, 3, 37, 0);
    calendar(&mut w, 4, 37, 5);
    week::step13_flags(&mut w);
    assert_eq!((flag(&w, 3), flag(&w, 4)), (0, 0));
}

#[test]
fn step_13_flags_human_clubs_and_not_their_distant_opponents() {
    let mut w = world();
    set_week(&mut w, 31);
    w.set_u8(Region::HumanClubs, 0, 130);
    w.set_u8(Region::HumanClubs, 1, 5);
    // the human's next match is two weeks away: nothing on next week's calendar
    calendar(&mut w, 130, 33, 0);
    calendar(&mut w, 99, 32, 0);
    week::step13_flags(&mut w);
    assert_eq!((flag(&w, 130), flag(&w, 5)), (1, 1));
    assert_eq!(flag(&w, 99), 0);
    let flagged = (1..=176).filter(|&c| flag(&w, c) == 1).count();
    assert_eq!(flagged, 2);
}

#[test]
fn the_steps_are_thirteen_in_order_and_only_1_and_13_are_ported() {
    assert_eq!(STEPS.len(), 13);
    for (i, s) in STEPS.iter().enumerate() {
        assert_eq!(usize::from(s.number), i + 1);
        assert_eq!(s.ported, matches!(s.number, 1 | 13), "step {}", s.number);
        if !s.ported {
            assert!(
                s.owner.starts_with('T'),
                "step {} names its owner",
                s.number
            );
        }
    }
    assert_eq!(STEPS[1].routine, "0AB9:EAB6");
    assert_eq!(STEPS[1].owner, "T170");
}

#[test]
fn a_stubbed_week_performs_step_1_and_stops_at_the_matchday() {
    let mut w = world();
    set_week(&mut w, 4);
    let result = advance(&mut w, &mut guest_rng(), &Inputs::default());
    assert_stops_at_a_known_stub(&result);
    assert_eq!(w.u8(Region::State, 0), 5, "step 1 was performed");
    assert_eq!(w.u8(Region::State, 4), 1);
}

// --- with the player's own files (skipped without them; rule 14) -------------

fn shipped() -> Option<GuestWorld> {
    use std::path::{Path, PathBuf};
    let root: PathBuf = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96").is_dir())?;
    let save = std::fs::read(root.join("One-Nil96/SAVE1.1-0")).ok()?;
    let league = League::load(root.join("One-Nil96/ENGL-95.DAT")).ok()?;
    let exe = Exe::load(root.join("One-Nil96/1-0.EXE")).ok()?;
    Some(
        GuestWorld::load(save, league)
            .unwrap()
            .with_exe(Arc::new(exe)),
    )
}

#[test]
fn the_shipped_save_performs_step_1_and_stops_at_0ab9_eab6() {
    let Some(mut w) = shipped() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    let before = w.u8(Region::State, 0);
    let result = advance(&mut w, &mut guest_rng(), &Inputs::default());
    assert_stops_at_a_known_stub(&result);
    assert_eq!(w.u8(Region::State, 0), before + 1);
    assert_eq!(w.u8(Region::State, 4), 1);
}

#[test]
fn the_guest_rng_draws_through_the_seed_block_of_the_image() {
    let mut w = world();
    w.set_u16(Region::Seed, 0, 23260);
    let mut rng = guest_rng();
    let v = rng.draw(w.image_mut(), 16, "test");
    assert!((1..=16).contains(&v));
    assert_ne!(
        w.u16(Region::Seed, 0),
        23260,
        "the seed advanced in the image"
    );
}

#[test]
fn the_watched_and_new_game_stubs_name_their_owners() {
    use onenil_season::{new_game, week::watched};
    let mut w = world();
    let mut rng = guest_rng();
    let i = Inputs::default();
    assert_eq!(
        watched::run(&mut w, &mut rng, &i),
        Err(Unported("0AB9:E1F2"))
    );
    assert_eq!(watched::OWNER, "T207");
    assert_eq!(
        new_game::run(&mut w, &mut rng, &i),
        Err(Unported("1B55:0BA1"))
    );
    assert_eq!(new_game::OWNER, "T206");
}

#[test]
fn the_players_exe_holds_week_mds_schedule_at_a26a() {
    let Some(w) = shipped() else {
        eprintln!("skipped: no One-Nil96 originals");
        return;
    };
    for week in 0..=58u8 {
        assert_eq!(
            schedule_kind(&w, week),
            Some(kind_of(usize::from(week))),
            "week {week}"
        );
    }
}
