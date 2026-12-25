//! [confirmed: archaeology F643] The week's own statement (`06E8:0891`): shown at the end of each manager's finance
//! pass, one key read, and the stadium work counted off as it is left; `INS` shows the weeks left.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_desktop::cashflow::{Row, ESC, INSERT};
use onenil_desktop::week::play_world_week_watching;
use onenil_season::ask::{self, Question, Reply};
use std::sync::{Arc, Mutex};

#[test]
fn the_week_shows_the_statement_and_insert_the_weeks_left() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let mut save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    // [confirmed: F490] the finance record's word `+2`: weeks of work left
    let weeks = Region::Managers.offset() + 2;
    save[weeks..weeks + 2].copy_from_slice(&5u16.to_le_bytes());
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let world = World::new(save, league).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let asked = seen.clone();
    let (next, ..) = ask::with(
        move |question, _| {
            if !matches!(question, Question::Statement { .. }) {
                return question.headless();
            }
            asked.lock().unwrap().push(question.clone());
            Reply::Key(match question {
                Question::Statement { row: None, .. } => INSERT,
                _ => ESC,
            })
        },
        || play_world_week_watching(&world, Some(Exe::load(&path).unwrap()), None),
    )
    .unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        [
            Question::Statement {
                manager: 1,
                row: None
            },
            Question::Statement {
                manager: 1,
                row: Some(Row::Ready(4))
            },
        ]
    );
    assert_eq!(next.save_bytes()[weeks], 4);
}
