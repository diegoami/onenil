//! T250: PLAY NEXT GAME with Watch match on. With the player's originals, weeks 1-4 of the shipped save give the images of
//! the original's watched weeks (the heads are those of `season/tests/t249_observation.rs`), and each week's match is kept
//! from its kick-off to its end with its goals on the board.
use onenil_campaign::{
    exe::Exe,
    world::{League, World},
};
use onenil_desktop::{
    match_view::draw,
    week::{play_world_week_watching, with_watch_match},
};
use sha2::{Digest, Sha256};

#[test]
fn four_watched_weeks_keep_the_originals_images_and_their_matches() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let mut world = with_watch_match(&World::new(save, league).unwrap(), true).unwrap();
    let mut carried = None;
    let view_exe = Exe::load(&path).unwrap();
    for (week, (image, goals)) in [
        ("f3aa2e4f", 5),
        ("c0c3a6a3", 2),
        ("cc464890", 3),
        ("7cc8b1ba", 3),
    ]
    .into_iter()
    .enumerate()
    {
        let exe = Some(Exe::load(&path).unwrap());
        let (next, machine, matches) =
            play_world_week_watching(&world, exe, carried.as_ref()).unwrap();
        let head: String = Sha256::digest(next.save_bytes())
            .iter()
            .take(4)
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(head, image, "week {}", week + 1);
        assert_eq!(matches.len(), 1);
        let shown = &matches[0];
        let end = shown.end.as_ref().unwrap();
        assert_eq!(usize::from(end.score[0] + end.score[1]), goals);
        let last = shown.steps.len() - 1;
        assert_eq!(shown.steps[last].score, end.score);
        assert_eq!(shown.steps[last].figures.len(), 22);
        assert_eq!(shown.steps[last].clock, Some(0));
        assert!(!shown.lines.is_empty());
        for at in [0, last / 2, last] {
            draw(&view_exe, &shown.view(at, b"league", 100, 23)).unwrap();
        }
        world = next;
        carried = Some(machine);
    }
}
