//! T202: the week's other questions reached through the window. With the player's originals, each state is the shipped
//! game (or `saves/post-league30`) with a declared edit that brings the question about; the window shows the box, takes
//! the original's key and the week posts the effect. [designed] The edited states are not witnessed in the original.
mod common;

use onenil_campaign::guest::Region;
use onenil_desktop::{
    application::Application,
    controller::{Key, Screen},
};
use onenil_season::ask::Question;
use std::path::PathBuf;

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn root() -> PathBuf {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache"))
}

/// `save` with `edit` made to it, Watch match off, loaded in a folder of its own.
fn edited(
    name: &str,
    save: &str,
    edit: impl FnOnce(&mut Vec<u8>),
) -> Option<(Folder, Application)> {
    let mut bytes = std::fs::read(root().join(save)).ok()?;
    let league = std::fs::read(root().join("One-Nil96/ENGL-95.DAT")).ok()?;
    onenil_campaign::exe::Exe::find_cached()?;
    bytes[Region::State.offset() + 0xF2] = 0;
    edit(&mut bytes);
    let folder = Folder(std::env::temp_dir().join(format!("t202b-{name}-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    std::fs::write(folder.0.join("SAVE1.1-0"), bytes).unwrap();
    std::fs::write(folder.0.join("ENGL-95.DAT"), league).unwrap();
    let app = Application::new_with_league(
        folder.0.clone(),
        folder.0.join("SAVE1.1-0"),
        true,
        Some(folder.0.join("ENGL-95.DAT")),
    )
    .unwrap();
    Some((folder, app))
}

/// The id in place `k` of the first manager's squad.
fn squad(save: &[u8], k: usize) -> usize {
    let club = usize::from(save[Region::HumanClubs.offset()]);
    let at = Region::Clubs62.offset() + 62 * (club - 1) + 2 * k;
    usize::from(u16::from_le_bytes([save[at], save[at + 1]]))
}
fn p8(id: usize, field: usize) -> usize {
    Region::Players8.offset() + 8 * id + field
}
fn p15(id: usize, field: usize) -> usize {
    Region::Players15.offset() + 15 * id + field
}
fn image(app: &Application) -> Vec<u8> {
    app.controller
        .editor
        .campaign
        .world()
        .unwrap()
        .save_bytes()
        .to_vec()
}

/// PLAY NEXT GAME to the menu. `keys` answers a box; a box it does not is answered as an unasked week answers it.
fn week(app: &mut Application, keys: impl Fn(&Question) -> Option<Vec<Key>>) -> Vec<Question> {
    let mut asked = Vec::new();
    // [designed] these states' elevens may be refused at the team screen, which these tests are not about
    app.controller.skip_team_screen = true;
    app.controller.screen = Screen::Main;
    app.controller.menu = 0;
    app.key(Key::Enter);
    let limit = common::Limit::new();
    while app.week_playing() {
        std::thread::sleep(std::time::Duration::from_millis(1));
        app.update();
        limit.check(app);
        common::answer_week_screen(app);
        // [derived] a match with Watch off still opens team screens while it is played: `skip_team_screen` leaves out
        // only the one before it. Left by the first item
        if app.controller.screen == Screen::TeamScreen {
            app.key(Key::Enter);
        }
        if app.controller.screen == Screen::Asked {
            let question = app
                .controller
                .asked
                .as_ref()
                .unwrap()
                .asked
                .question
                .clone();
            let answer = keys(&question).unwrap_or_else(|| {
                vec![match question {
                    Question::Contract { .. } => Key::Enter,
                    Question::Job { .. } => Key::N,
                    _ => Key::Escape,
                }]
            });
            // every box but week 58's question is drawn from the player's files
            assert!(
                app.controller.asked.as_ref().unwrap().page().is_some()
                    || question == Question::SaveSeason,
                "{question:?}"
            );
            asked.push(question);
            for key in answer {
                app.key(key);
            }
        }
    }
    assert!(
        app.controller.message.starts_with("Week played"),
        "{}",
        app.controller.message
    );
    asked
}

const SHIPPED: &str = "One-Nil96/SAVE1.1-0";

#[test]
fn the_debt_notice_waits_for_esc_and_the_squad_is_listed() {
    let Some((_folder, mut app)) = edited("debt", SHIPPED, |save| {
        let funds = Region::Managers.offset() + 0x52;
        save[funds..funds + 4].copy_from_slice(&(-100_000_000i32).to_le_bytes());
    }) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let first = squad(&image(&app), 0);
    let asked = week(&mut app, |q| {
        // Return leaves the notice standing; only Esc closes it
        matches!(q, Question::Debt { .. }).then(|| vec![Key::Enter, Key::Escape])
    });
    assert!(asked.contains(&Question::Debt { manager: 1 }), "{asked:?}");
    assert_eq!(image(&app)[p15(first, 0xD)], 2);
}

#[test]
fn the_finished_stadium_work_is_told_and_the_seats_are_in() {
    let Some((_folder, mut app)) = edited("stadium", SHIPPED, |save| {
        let record = Region::Managers.offset();
        save[record] = 3;
        save[record + 2] = 1;
    }) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let before = image(&app);
    let ground = Region::D9e6.offset() + usize::from(before[Region::HumanClubs.offset()]) - 1;
    let asked = week(&mut app, |_| None);
    assert!(
        asked.contains(&Question::StadiumReady { manager: 1 }),
        "{asked:?}"
    );
    assert_eq!(image(&app)[ground], before[ground] + 3);
}

#[test]
fn a_trial_youth_is_signed_by_the_wage_keys_and_released_by_esc() {
    let edit = |save: &mut Vec<u8>| {
        let id = squad(save, 1);
        save[p8(id, 1)] = 17;
        save[p15(id, 0xC)] = 1;
    };
    let Some((_a, mut signed)) = edited("signed", SHIPPED, edit) else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let id = squad(&image(&signed), 1);
    let asked = week(&mut signed, |q| {
        matches!(q, Question::Trial { .. }).then(|| {
            let mut keys = vec![Key::Up; 6];
            keys.push(Key::Enter);
            keys
        })
    });
    assert!(
        asked
            .iter()
            .any(|q| matches!(q, Question::Trial { player, .. } if usize::from(*player) == id)),
        "{asked:?}"
    );
    // the box starts at the wage the question offers, and six Ups raise it by six
    let code = asked
        .iter()
        .find_map(|q| match q {
            Question::Trial { offered, .. } => Some(*offered),
            _ => None,
        })
        .unwrap();
    let after = image(&signed);
    assert_eq!((after[p15(id, 0xD)], after[p15(id, 9)]), (1, code + 6));
    let (_b, mut released) = edited("released", SHIPPED, edit).unwrap();
    week(&mut released, |_| None);
    assert_eq!(squad(&image(&released), 1), 0);
}

#[test]
fn the_seasons_end_boxes_are_shown() {
    // week 56 of the season: the week after next is the season's turn
    let Some((_folder, mut app)) = edited("season", "saves/post-league30/SAVE1.1-0", |save| {
        // (age, the byte +2, the flag): a youth no longer, one about to retire, one who has
        for (place, (age, limit, flag)) in [(1, (23, 30, 1)), (2, (34, 30, 0)), (3, (36, 30, 0))] {
            let id = squad(save, place);
            save[p8(id, 1)] = age;
            save[p8(id, 2)] = limit;
            save[p15(id, 0xD)] = flag;
        }
    }) else {
        eprintln!("skipped: no post-league30 save or originals");
        return;
    };
    let start = image(&app);
    let [youth, retiring, retired] = [1, 2, 3].map(|k| squad(&start, k));
    let mut asked = Vec::new();
    for _ in 0..3 {
        asked.extend(week(&mut app, |q| match q {
            Question::KeepYouth { .. } => Some(vec![Key::N]),
            _ => None,
        }));
    }
    for want in [
        Question::KeepYouth {
            player: youth as u16,
        },
        Question::Retiring {
            player: retiring as u16,
        },
        Question::Retired {
            player: retired as u16,
        },
    ] {
        assert!(asked.contains(&want), "{want:?} not in {asked:?}");
    }
    // released and retired players' records are gone
    let after = image(&app);
    assert_eq!((after[p8(youth, 0)], after[p8(retired, 0)]), (0, 0));
}
