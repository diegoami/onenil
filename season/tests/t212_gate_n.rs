//! T212: the new game's blank world (the league loader's copies) and the manager loop after the club browser. Synthetic
//! files only; the comparison with the original's new games is `tools/newgame_check.py`.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::new_game::{blank_world, managers, Answers};
use onenil_season::Unported;
use std::sync::Arc;

const POOL: usize = 40;
const AFTER: usize = 16_299 + POOL + 1;
const BLOCK_C: usize = AFTER + 7_844 + 3_921 * 2;
const WHOLE: usize = BLOCK_C + 176 * 2 + 528 + 176 + 7_840;

fn league_bytes() -> Vec<u8> {
    let mut data: Vec<u8> = (0..WHOLE).map(|i| (i % 251) as u8).collect();
    data[..4].copy_from_slice(&[9, 0xCB, 0x07, 9]);
    data[4..6].copy_from_slice(&(POOL as u16).to_le_bytes());
    data
}

/// Each block the loader copies is the league file's bytes at its place in the read order, the five settings are 1,
/// one human manages, and nothing else is set.
#[test]
fn a_blank_world_holds_the_league_files_blocks() {
    let data = league_bytes();
    let w = blank_world(League::new(data.clone()).unwrap()).unwrap();
    for (at, region) in [
        (3, Region::Dce0),
        (3_110, Region::TableOrder),
        (3_286, Region::Dcd4),
        (4_287, Region::Names11),
        (15_298, Region::Dcd0),
        (AFTER + 7_844, Region::Initials),
        (BLOCK_C + 176, Region::D936),
        (BLOCK_C + 176 * 2 + 528, Region::D9e6),
    ] {
        assert_eq!(
            w.region(region),
            &data[at..at + region.size()],
            "{}",
            region.label()
        );
    }
    assert_eq!(w.u8(Region::HeaderByte, 0), 9);
    assert_eq!(w.u16(Region::HeaderYear, 0), 1995);
    let state = w.region(Region::State);
    for (i, &b) in state.iter().enumerate() {
        let want = match i {
            3 => 1,
            0xF2..=0xF6 => 1,
            _ => 0,
        };
        assert_eq!(b, want, "state byte {i:#x}");
    }
    assert!(w.region(Region::Players8).iter().all(|&b| b == 0));
    assert!(w.region(Region::Clubs62).iter().all(|&b| b == 0));
}

#[test]
fn a_league_file_cut_short_is_refused() {
    let mut data = league_bytes();
    data.pop();
    let refused = blank_world(League::new(data).unwrap());
    assert_eq!(refused.unwrap_err(), "the league file is cut short");
}

const CLUB: usize = 5;
const STAFF: usize = 7;
const VALUER: usize = 9;

/// A world with club 5's manager entry 7 ("B Stone"), its value entry 9 and two players.
fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let league = League::new(league_bytes()).unwrap();
    // DS:101C[x]: the expectation's table, with 3 at x = 2
    let exe = Exe::synthetic(&[(0x101E, &[3])]);
    let mut w = GuestWorld::load(save, league)
        .unwrap()
        .with_exe(Arc::new(exe));
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HeaderByte, 0, 9);
    let at = 62 * (CLUB - 1);
    w.set_u16(Region::Clubs62, at, 100);
    w.set_u16(Region::Clubs62, at + 2 * 19, 101);
    w.set_u16(Region::Clubs62, at + 0x28, STAFF as u16);
    w.set_u16(Region::Clubs62, at + 0x30, VALUER as u16);
    w.set_u8(Region::Clubs62, at + 0x33, 1);
    w.set_u8(Region::Clubs62, at + 0x36, 8);
    w.set_u8(Region::Clubs62, at + 0x37, 2);
    w.set_u8(Region::D936, CLUB - 1, 4);
    w.set_u8(Region::Dcc8, 4 * VALUER + 2, 50);
    w.set_u8(Region::Players15, 15 * 100 + 6, 70);
    w.set_u8(Region::Players15, 15 * 101 + 6, 200);
    w.set_u8(Region::Dcd4, STAFF, b'B');
    w.set_u8(Region::Names11, 11 * STAFF, 5);
    for (i, b) in b"Stone".iter().enumerate() {
        w.set_u8(Region::Names11, 11 * STAFF + 1 + i, *b);
    }
    for i in 0..94 {
        w.set_u8(Region::Managers, i, 0xAA);
    }
    w
}

fn name_of(w: &GuestWorld) -> (u8, Vec<u8>) {
    let at = 11 * STAFF;
    let len = usize::from(w.u8(Region::Names11, at));
    let surname = w.region(Region::Names11)[at + 1..at + 1 + len].to_vec();
    (w.u8(Region::Dcd4, STAFF), surname)
}

/// F315 item 3, F237, F255 item 8, F520: every write of the loop for one manager.
#[test]
fn the_manager_loop_sets_the_job_up() {
    let mut w = world();
    let answers = Answers {
        clubs: vec![CLUB as u8],
        ..Answers::default()
    };
    managers(&mut w, &answers).unwrap();
    let at = 62 * (CLUB - 1);
    assert_eq!(w.u8(Region::HumanClubs, 0), CLUB as u8);
    assert_eq!(w.u16(Region::State, 5), STAFF as u16);
    assert_eq!(w.u8(Region::State, 4), 1);
    assert_eq!(w.u8(Region::Clubs62, at + 0x3A), 1);
    // the default name is kept, the league's country chosen
    assert_eq!(name_of(&w), (b'B', b"Stone".to_vec()));
    assert_eq!(w.u8(Region::Dcd0, STAFF), 9);
    // byte +6 halved, read signed, at least 1
    assert_eq!(w.u8(Region::Players15, 15 * 100 + 6), 35);
    assert_eq!(w.u8(Region::Players15, 15 * 101 + 6), 1);
    // the manager's record cleared, its value (2 * 50 + (0xB1 - 1 + 0x10 - 8) + 4) * 800
    let value: i32 = (2 * 50 + (0xB1 - 1 + 0x10 - 8) + 4) * 800;
    for (i, &b) in w.region(Region::Managers)[..94].iter().enumerate() {
        let want = if (0x52..0x56).contains(&i) {
            value.to_le_bytes()[i - 0x52]
        } else {
            0
        };
        assert_eq!(b, want, "manager byte {i:#x}");
    }
    // the expectation 0x11 - 8 + 3, 0, the week + 1
    assert_eq!(&w.region(Region::State)[0x1B..0x1E], &[12, 0, 1]);
}

#[test]
fn a_typed_name_and_a_chosen_country_are_stored() {
    let mut w = world();
    let answers = Answers {
        clubs: vec![CLUB as u8],
        names: vec![Some("jo bloggsworth".into())],
        nationalities: vec![25],
        ..Answers::default()
    };
    managers(&mut w, &answers).unwrap();
    // "Jo Bloggswoh": the letter after the blank is a capital; the initial is the first character, the surname the rest
    assert_eq!(name_of(&w), (b'J', b"o Bloggswo".to_vec()));
    assert_eq!(w.u8(Region::Dcd0, STAFF), 25);
}

/// F233 item 5: in the full field a further key replaces the last character ("J Bloggswort" then "h").
#[test]
fn typing_past_the_field_changes_its_last_character() {
    let mut w = world();
    let answers = Answers {
        clubs: vec![CLUB as u8],
        names: vec![Some("j bloggsworth".into())],
        ..Answers::default()
    };
    managers(&mut w, &answers).unwrap();
    assert_eq!(name_of(&w), (b'J', b"Bloggsworh".to_vec()));
}

#[test]
fn what_the_loop_cannot_take_stops_it() {
    let mut w = world();
    assert_eq!(
        managers(&mut w, &Answers::default()),
        Err(Unported("0006:07A1"))
    );
    let empty = Answers {
        clubs: vec![CLUB as u8],
        names: vec![Some("   ".into())],
        ..Answers::default()
    };
    assert_eq!(
        managers(&mut world(), &empty),
        Err(Unported("0006:0002 (an emptied name)"))
    );
}
