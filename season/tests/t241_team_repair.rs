//! T241: the native week's human team repair, first-eligible-remaining-v2 (owner O8). Synthetic worlds; the week-7 swap on the player's own save.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::week::blank_world;
use onenil_season::week::team_repair::{plan, refused, repair_club, NoEligible};
use onenil_season::Unported;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const CLUB: u8 = 130;
const BASE: usize = 62 * (CLUB as usize - 1);

fn ids(from: u16, n: usize) -> [u16; 20] {
    std::array::from_fn(|k| if k < n { from + k as u16 } else { 0 })
}

fn words(w: &GuestWorld) -> [u16; 20] {
    std::array::from_fn(|k| w.u16(Region::Clubs62, BASE + 2 * k))
}

/// club 130 with the words given, every player fit and free, the positions (byte +6) in slot order; a synthetic executable for the sort
fn world(slots: [u16; 20]) -> GuestWorld {
    let mut w = blank_world().with_exe(Arc::new(Exe::synthetic(&[])));
    w.set_u8(Region::HumanClubs, 0, CLUB);
    for (k, &id) in slots.iter().enumerate() {
        w.set_u16(Region::Clubs62, BASE + 2 * k, id);
        if id != 0 {
            let id = usize::from(id);
            w.set_u8(Region::Players15, 15 * id + 8, 20);
            w.set_u8(Region::Players8, 8 * id + 6, 1 + (k.min(10)) as u8);
        }
    }
    w
}

fn suspend(w: &mut GuestWorld, id: u16) {
    w.set_u8(Region::Players15, 15 * usize::from(id) + 0xB, 0x80);
}

/// [confirmed: archaeology F418 (T423)] week 7: the starter 2588 is suspended and the first eligible bench player, 2592, takes the place.
#[test]
fn the_week_seven_swap() {
    let slots = ids(2581, 18);
    let mut w = world(slots);
    suspend(&mut w, 2588);
    assert!(refused(&w, CLUB));
    let p = plan(&slots, &|id| id != 2588).unwrap();
    assert_eq!(p.exchanges, [(7, 11)]);
    assert_eq!((p.slots[7], p.slots[11], p.count), (2592, 2588, 18));
    assert_eq!(repair_club(&mut w, CLUB), Ok(true));
    let after = words(&w);
    assert!(
        after[..11].contains(&2592) && !after[..11].contains(&2588),
        "{after:?}"
    );
    assert_eq!(
        after[11], 2588,
        "the suspended player takes the incoming player's bench place"
    );
    assert_eq!(
        w.u8(Region::Clubs62, BASE + 0x32),
        18,
        "the count is recounted"
    );
    assert!(!refused(&w, CLUB));
}

/// The same swap on the player's own shipped save (club 130's words), skipped without it.
#[test]
fn the_week_seven_swap_on_the_shipped_roster() {
    let root = std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache"))
        .join("One-Nil96");
    let exe = root.join("1-0.EXE");
    let (true, Ok(save)) = (exe.is_file(), std::fs::read(root.join("SAVE1.1-0"))) else {
        eprintln!("skipped: no originals");
        return;
    };
    let league = ["ENGL-95.DAT", "ENGL-94.DAT"]
        .iter()
        .filter_map(|name| League::load(root.join(name)).ok())
        .find(|l| l.bytes()[..3] == save[..3])
        .expect("the league the save names");
    let mut w = GuestWorld::load(save, league)
        .unwrap()
        .with_exe(Arc::new(Exe::load(exe).unwrap()));
    assert_eq!(w.u8(Region::HumanClubs, 0), CLUB);
    let before = words(&w);
    assert!(before[..11].contains(&2588) && before[11] == 2592);
    suspend(&mut w, 2588);
    assert_eq!(repair_club(&mut w, CLUB), Ok(true));
    let after = words(&w);
    assert!(after[..11].contains(&2592) && after[11] == 2588);
}

/// [designed: O8] v2 also fills an empty starting place (v1 does not).
#[test]
fn an_empty_starting_place_is_filled() {
    let mut slots = ids(100, 15);
    slots[4] = 0;
    let p = plan(&slots, &|_| true).unwrap();
    assert_eq!(p.exchanges, [(4, 11)]);
    assert_eq!((p.slots[4], p.slots[11], p.count), (111, 0, 14));
}

/// [designed: O8] with nobody eligible on the bench the rule refuses, and the world stays as it was.
#[test]
fn a_roster_v2_refuses() {
    let slots = ids(100, 13);
    assert_eq!(plan(&slots, &|id| id > 112 || id < 103), Err(NoEligible));
    let mut w = world(slots);
    for id in [103, 111, 112] {
        suspend(&mut w, id);
    }
    let before = w.clone();
    assert_eq!(
        repair_club(&mut w, CLUB),
        Err(Unported("O8 (no eligible player in slots 11-19)"))
    );
    assert!(w == before, "nothing changed");
}

/// A team the original accepts is left alone, empty places on the bench included.
#[test]
fn an_accepted_team_is_not_touched() {
    let mut slots = ids(100, 18);
    slots[13] = 0;
    let mut w = world(slots);
    let before = w.clone();
    assert_eq!(repair_club(&mut w, CLUB), Ok(false));
    assert!(w == before);
}

/// [confirmed: `0AB9:D1D4`, F170 item 2] leaving the screen sorts the manager's second list too: an empty one writes the
/// empty slot's key, 14, into player record 0.
#[test]
fn leaving_the_screen_sorts_the_managers_second_list() {
    let mut w = world(ids(2581, 18));
    suspend(&mut w, 2588);
    assert_eq!(repair_club(&mut w, CLUB), Ok(true));
    assert_eq!(w.u8(Region::Players8, 6), 14);
}

/// The second list is put in position order, and its players count with the squad's in `+0x32`.
#[test]
fn the_second_list_is_sorted_and_counted() {
    let mut w = world(ids(2581, 18));
    suspend(&mut w, 2588);
    // two players out of order in the second list of manager 1 (the game record's +0x28 + 0x30)
    for (k, (id, position)) in [(100u16, 9u8), (101, 2)].into_iter().enumerate() {
        w.set_u16(Region::State, 0x28 + 0x30 + 2 * k, id);
        w.set_u8(Region::Players8, 8 * usize::from(id) + 6, position);
    }
    assert_eq!(repair_club(&mut w, CLUB), Ok(true));
    let list: Vec<u16> = (0..3)
        .map(|k| w.u16(Region::State, 0x28 + 0x30 + 2 * k))
        .collect();
    assert_eq!(list, [101, 100, 0]);
    assert_eq!(w.u8(Region::Clubs62, BASE + 0x32), 20);
    assert_eq!(
        w.u8(Region::Players8, 8 * 100 + 6),
        9,
        "each keeps their own position"
    );
    assert_eq!(w.u8(Region::Players8, 8 * 101 + 6), 2);
}

/// [confirmed: F335 item 6, F386 item 3] in the pre-match screen the order is `0AB9:164F`'s, not `1B55:7777`'s: it is
/// not stable, so two players of one position can change places, and a player who cannot play goes last.
#[test]
fn the_screen_keeps_the_order_164f_gives() {
    let mut w = world(ids(2581, 18));
    for k in 0..18u16 {
        let position = match k {
            0 | 1 => 3,
            2 => 2,
            _ => 5,
        };
        w.set_u8(Region::Players8, 8 * usize::from(2581 + k) + 6, position);
    }
    suspend(&mut w, 2590);
    assert_eq!(repair_club(&mut w, CLUB), Ok(true));
    let after = words(&w);
    // a stable sort would leave 2581 before 2582
    assert_eq!(after[..3], [2583, 2582, 2581]);
    assert_eq!(after[11], 2590);
}

/// [confirmed: F457 item 3, F423; the oracle in `post-league30`'s second season] an eleven with an empty place is refused too
/// ("insufficient players"), and v2 moves the first eligible bench player into it.
#[test]
fn an_empty_place_alone_is_refused_and_filled() {
    let mut slots = ids(2581, 18);
    slots[9] = 0;
    let mut w = world(slots);
    assert!(refused(&w, CLUB));
    assert_eq!(repair_club(&mut w, CLUB), Ok(true));
    assert!(words(&w)[..11].iter().all(|&id| id != 0), "{:?}", words(&w));
}
