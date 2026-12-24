//! [confirmed: archaeology F692, `runs/T697/pages-r0001.json`] The text page at the team screen opened in play, against
//! the original's on week 8 of T661's script: the digest of the whole 4,000 bytes at each wait, nothing of the page.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::League;
use onenil_season::machine::Machine;
use onenil_season::watch::{self, At, Key, KeyPoint};
use onenil_season::week::menu;
use onenil_season::{guest_rng, Inputs};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The original's pages: team screen waits 1, 2 and 10, the squad list (wait 11), the player panel's other page (`INS`
/// there) and the tactics (`Down`, `Return` from wait 1).
const PAGES: [(&str, &str); 6] = [
    (
        "wait-01",
        "0c31ed7ab2bdd9bd07007aff378a3f18ca108ff226deb30b65f5e9aa73594bfd",
    ),
    (
        "wait-02",
        "ed6807a3b6241b0619935fabbd1895061ab9d00ef0cc9f44d107d217f1ca9f95",
    ),
    (
        "wait-10",
        "794eb53b1820d351f00e6b777362ed48c8073fedd0661dca04a780af7fc7cd1c",
    ),
    (
        "squad-list",
        "791bae4028aacff3347f0cfba520734ede5db4693451957971fc1634b501659e",
    ),
    (
        "panel-other-page",
        "9f2641d727c61e19c98a404cbd20ff7cd94256be17bafdc28f790e051607e8ee",
    ),
    (
        "tactics",
        "d4006a902ce1ae4857576750144b09a5cfd4dec4fc5c07441026e11d197bbe35",
    ),
];

/// The team screen's keys of `records/T252/after-goal-sub-view-script.json` up to wait 10, after the first goal's `Esc`.
const SCRIPT: [Key; 10] = [
    Key::Down,
    Key::Return,
    Key::Return,
    Key::Esc,
    Key::Up,
    Key::Space,
    Key::Return,
    Key::Esc,
    Key::Return,
    Key::Space,
];

fn original() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
        .map(|p| p.join("One-Nil96"))
}

/// Week 8 with `keys` at the team screen's waits after the first goal: the digest of the page at each of `taken`.
fn pages(dir: &Path, keys: Vec<Key>, taken: &[usize]) -> Vec<String> {
    let mut machine = Machine::load(
        Arc::new(Exe::load(dir.join("1-0.EXE")).unwrap()),
        League::load(dir.join("ENGL-95.DAT")).unwrap(),
        std::fs::read(dir.join("SAVE1.1-0")).unwrap(),
    )
    .unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for _ in 0..7 {
        machine.advance(&mut rng, &Inputs::default()).unwrap();
        menu::return_to_menu(&mut machine.world);
    }
    machine.world.set_u8(Region::State, 0xF2, 1);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (digests, taken) = (seen.clone(), taken.to_vec());
    // the run is on a thread of its own, unwound once the last page is taken: nothing of the week after it is wanted
    let week = std::thread::spawn(move || {
        let (mut asked, mut wait) = (false, 0);
        watch::keys(
            move |point: KeyPoint| match point.poll.at {
                At::Play => {
                    let scored = point.poll.score[0] + point.poll.score[1] > 0;
                    (scored && !std::mem::replace(&mut asked, scored)).then_some(Key::Esc)
                }
                At::Screen if asked => {
                    wait += 1;
                    if taken.contains(&wait) {
                        let page = watch::screen().unwrap();
                        digests
                            .lock()
                            .unwrap()
                            .push(format!("{:x}", Sha256::digest(&page[..4000])));
                    }
                    if Some(&wait) == taken.last() {
                        std::panic::resume_unwind(Box::new(()));
                    }
                    Some(keys.get(wait - 1).copied().unwrap_or(Key::Return))
                }
                At::Screen => Some(Key::Return),
                // the script opens the screen at the injury's notice
                At::Notice => Some(Key::Return),
                _ => None,
            },
            || machine.advance(&mut rng, &Inputs::default()),
        )
        .unwrap();
    });
    assert!(week.join().is_err(), "the week ended before the last page");
    let seen = seen.lock().unwrap().clone();
    seen
}

#[test]
fn the_team_screens_pages_in_play_are_the_originals() {
    let Some(dir) = original() else {
        eprintln!("skipped: no originals (ONENIL_ORIGINALS or .cache)");
        return;
    };
    let mut got = pages(&dir, SCRIPT.to_vec(), &[1, 2, 10, 11]);
    let mut panel = SCRIPT.to_vec();
    panel.push(Key::Ins);
    got.extend(pages(&dir, panel, &[12]));
    got.extend(pages(&dir, vec![Key::Down, Key::Return], &[3]));
    let expected: Vec<(&str, &str)> = PAGES.to_vec();
    let got: Vec<(&str, &str)> = PAGES
        .iter()
        .map(|p| p.0)
        .zip(got.iter().map(String::as_str))
        .collect();
    assert_eq!(got, expected);
}
