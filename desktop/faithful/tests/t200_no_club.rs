//! T200: the main menu, drawn as the original draws it, with a club and without (archaeology F623, F224, F227). The synthetic
//! executable and world hold no original byte; the checks against the original's screens read the player's own files.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, LeagueRegion, Region},
    world::{League, World, SAVE_SIZE},
};
use onenil_desktop::{
    application::Application,
    controller::Key,
    original_screen::{
        character, draw_stored, main_menu, next_view, palette, viewer_menu, Page, COLUMNS, ROWS,
    },
};
use sha2::{Digest, Sha256};

const HUMAN_CLUB: usize = 144_577;
const STATE: usize = 144_042;

fn word(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}
fn text(bytes: &mut [u8], at: usize, value: &str) {
    bytes[at] = value.len() as u8;
    bytes[at + 1..at + 1 + value.len()].copy_from_slice(value.as_bytes());
}
fn league_bytes() -> Vec<u8> {
    let pool = b"\0Player";
    let offsets_at = 16_299 + pool.len();
    // as long as a real league file, whose later blocks the machine reads at load
    let mut bytes = vec![0; 50_000];
    assert!(offsets_at + 2 * 3922 + 3921 + 3921 <= bytes.len());
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    word(&mut bytes, 4, (pool.len() - 1) as u16);
    for club in 1..=176u16 {
        let name = match club {
            7 => "Managed".to_owned(),
            130 => "Opponent".to_owned(),
            _ => format!("C{club}"),
        };
        text(&mut bytes, 118 + 16 * (usize::from(club) - 1), &name);
    }
    for division in 0..7usize {
        text(&mut bytes, 6 + 16 * division, &format!("DIV{division}"));
    }
    bytes[16_299..16_299 + pool.len()].copy_from_slice(pool);
    for index in 0..3922usize {
        let offset = match index {
            0 => 0,
            1 => 1,
            _ => 7,
        };
        word(&mut bytes, offsets_at + 2 * index, offset);
    }
    bytes
}
fn save_bytes() -> Vec<u8> {
    let mut bytes = vec![0; SAVE_SIZE];
    bytes[..3].copy_from_slice(b"\x19\xcb\x07");
    bytes[144_042] = 4;
    bytes[144_043] = 1;
    bytes[144_046] = 1;
    word(&mut bytes, 144_047, 1);
    text(&mut bytes, 159_651, "Boss");
    bytes[144_577] = 7;
    bytes[154_447 + 82..154_447 + 86].copy_from_slice(&123_456i32.to_le_bytes());
    bytes[3 + 8] = 7;
    bytes[3 + 8 + 1] = 24;
    bytes[3 + 8 + 6] = 1;
    bytes[3 + 8 + 7] = 1;
    bytes[31_371 + 15 + 5] = 3;
    bytes[31_371 + 15 + 8] = 30;
    bytes[171_653] = b'A';
    let club = 90_186 + 62 * 6;
    word(&mut bytes, club, 1);
    bytes[club + 0x36] = 1;
    bytes[club + 0x37] = 1;
    let row = 101_098 + 12 * 6;
    bytes[row..row + 8].copy_from_slice(&[4, 8, 4, 0, 0, 0, 0, 0]);
    word(&mut bytes, row + 8, 9);
    word(&mut bytes, row + 10, 2);
    for week in 1..=4usize {
        let at = 103_210 + 174 * 6 + 3 * (week - 1);
        bytes[at..at + 3].copy_from_slice(&[0, 130, 0x41]);
        bytes[133_834 + 58 * 6 + week - 1] = 0x12;
    }
    let next = 103_210 + 174 * 6 + 3 * 4;
    bytes[next..next + 3].copy_from_slice(&[0, 130, 1]);
    let reverse = 103_210 + 174 * 129 + 3 * 4;
    bytes[reverse..reverse + 3].copy_from_slice(&[0, 7, 0]);
    for (index, club) in (1..=176u8).enumerate() {
        bytes[144_289 + index] = club;
    }
    bytes[144_042 + 0x2F + 4 + 1] = 7;
    bytes[144_042 + 0x43 + 4 + 1] = 4;
    bytes
}

/// A stored screen of one row: `text` in `attribute` from the 1-based cell `first`.
fn screen(first: u16, attribute: u8, text: &str) -> Vec<u8> {
    let mut bytes = first.to_le_bytes().to_vec();
    bytes.extend([1, text.len() as u8, 0xFF, attribute]);
    bytes.extend(text.bytes());
    bytes
}
fn cell_of(row: u16, column: u16) -> u16 {
    (row - 1) * 80 + column
}

/// Synthetic screens at the original's addresses, each with its own letter at a cell of its own.
fn synthetic() -> Exe {
    let screens: Vec<(usize, Vec<u8>)> = [
        (0x45E6, 1, 'a'),
        (0x4342, 2, 'b'),
        (0x5A28, 3, 'c'),
        (0x69C4, 4, 'd'),
        (0x5066, 6, 'e'),
        (0x516E, 7, 'f'),
        (0x55D6, 8, 'g'),
        (0x145E, 25, 'h'),
    ]
    .into_iter()
    .map(|(at, row, letter)| (at, screen(cell_of(row, 30), 0x1F, &letter.to_string())))
    .collect();
    let mut dashes = vec![15u8];
    dashes.extend([b'-'; 15]);
    let mut spans: Vec<(usize, &[u8])> = screens.iter().map(|(a, b)| (*a, b.as_slice())).collect();
    spans.push((0x0F10, &dashes));
    spans.push((0xA23C, &[3; 8]));
    Exe::synthetic(&spans)
}
fn clubless(offer: u8) -> World {
    let mut bytes = save_bytes();
    bytes[HUMAN_CLUB] = 0;
    bytes[STATE + 3] = 1; // one human
    bytes[STATE + 0x18 + 1] = offer;
    World::new(bytes, League::new(league_bytes()).unwrap()).unwrap()
}
fn line(page: &Page, row: usize) -> String {
    (1..=COLUMNS)
        .map(|c| character(page.at(row, c).0))
        .collect()
}

#[test]
fn a_stored_screen_sets_attributes_and_repeats_the_last_cell() {
    // row 2 from column 3, two rows of five cells: X in 0x0A, then three more of it, then Y in 0x0B
    let bytes = [
        83, 0, 2, 5, 0xFF, 0x0A, b'X', 0, 3, 0xFF, 0x0B, b'Y', b'Z', 0, 4,
    ];
    let exe = Exe::synthetic(&[(0x100, &bytes)]);
    let mut page = Page::default();
    draw_stored(&mut page, &exe, 0x100).unwrap();
    for column in 3..=6 {
        assert_eq!(page.at(2, column), (b'X', 0x0A), "column {column}");
    }
    assert_eq!(page.at(2, 7), (b'Y', 0x0B));
    for column in 3..=7 {
        assert_eq!(page.at(3, column), (b'Z', 0x0B), "column {column}");
    }
    assert_eq!(page.at(2, 8), (0, 0));
}

#[test]
fn the_menu_without_a_club_without_and_with_an_offer() {
    let exe = synthetic();
    let page = main_menu(&exe, &clubless(0), "EXAMPLE", 1, 1).unwrap();
    assert_eq!(&line(&page, 2)[70..77], "EXAMPLE");
    assert_eq!(page.at(2, 71).1, 0x0B);
    assert_eq!(&line(&page, 5)[2..6], "Boss");
    assert_eq!(page.at(5, 3).1, 0x07);
    for column in 59..=78 {
        assert_eq!(page.at(5, column).1, 0x70, "the highlight, column {column}");
    }
    assert_eq!(character(page.at(7, 30).0), 'f', "no team is interested");
    assert_eq!(character(page.at(8, 30).0), ' ');
    assert_eq!(character(page.at(25, 30).0), 'h');

    let page = main_menu(&exe, &clubless(130), "EXAMPLE", 3, 1).unwrap();
    assert_eq!(character(page.at(8, 30).0), 'g', "a club wants the manager");
    assert_eq!(&line(&page, 14)[28..43], "Opponent-------");
    assert_eq!((page.at(14, 29).1, page.at(14, 43).1), (3, 9));
    assert_eq!(page.at(7, 59).1, 0x70);
    assert_eq!(page.0.len(), COLUMNS * ROWS);
}

/// [confirmed: archaeology F623's table] without a club Players and the space bar open nothing; the refusal is said.
#[test]
fn without_a_club_players_is_refused_and_said() {
    let dir = std::env::temp_dir().join(format!("onenil-desktop-t200-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (save, league) = (dir.join("OTHER.1-0"), dir.join("SCOT-95.DAT"));
    let mut bytes = save_bytes();
    bytes[HUMAN_CLUB] = 0;
    std::fs::write(&save, bytes).unwrap();
    std::fs::write(&league, league_bytes()).unwrap();
    let mut app = Application::new_with_league(dir.clone(), save, true, Some(league)).unwrap();
    let screen = app.controller.screen;
    app.key(Key::Space);
    assert_eq!(app.controller.screen, screen);
    assert!(
        app.controller.message.contains("no club"),
        "{}",
        app.controller.message
    );
    app.controller.message.clear();
    app.key(Key::Enter); // the highlight stands on Players
    assert_eq!(app.controller.screen, screen);
    assert!(app.controller.message.contains("no club"));
    std::fs::remove_dir_all(dir).unwrap();
}

fn original_exe() -> Option<Exe> {
    Exe::find_cached().and_then(|path| Exe::load(path).ok())
}

/// The ten screens decode from the player's executable to the cells the original's decoder writes: the counts and digests
/// of archaeology `runs/T628/grids-r0001.json` (commit 651be856).
#[test]
fn the_stored_screens_decode_as_the_originals_decoder_does() {
    let Some(exe) = original_exe() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    for (at, cells, digest) in DIGESTS {
        let decode = |fill: (u8, u8)| {
            let mut page = Page(vec![fill; COLUMNS * ROWS]);
            draw_stored(&mut page, &exe, at).unwrap();
            page
        };
        let (one, two) = (decode((1, 0xFE)), decode((2, 0xFD)));
        let mut body = Vec::new();
        let mut written = 0;
        for i in (0..COLUMNS * ROWS).filter(|&i| one.0[i] == two.0[i]) {
            body.extend((i as u16).to_le_bytes());
            body.extend([one.0[i].0, one.0[i].1]);
            written += 1;
        }
        assert_eq!(written, cells, "DS:{at:04X}");
        assert_eq!(
            format!("{:x}", Sha256::digest(&body)),
            digest,
            "DS:{at:04X}"
        );
    }
}
/// The palette rule against the captured original main screen: every attribute colour its cells show is the file's entry
/// `n + 1`.
#[test]
fn the_palette_gives_the_captured_screens_colours() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let Ok(file) = std::fs::read(path.with_file_name("1-0.PAL")) else {
        eprintln!("skipped: no 1-0.PAL");
        return;
    };
    let colours = palette(&file).unwrap();
    let exe = Exe::load(path).unwrap();
    let mut page = Page::default();
    for at in [0x45E6, 0x4342, 0x5A28, 0x69C4] {
        draw_stored(&mut page, &exe, at).unwrap();
    }
    let cells: serde_json::Value =
        serde_json::from_str(include_str!("../assets/cells.json")).unwrap();
    let captured = cells["screens"]["main"].as_array().unwrap();
    let mut seen = [0usize; 16];
    for (i, &(code, attribute)) in page.0.iter().enumerate() {
        let (character, ink) = (
            captured[i][0].as_str().unwrap(),
            captured[i][1].as_u64().unwrap(),
        );
        // the same printable character, away from the highlight and the printed values
        let n = usize::from(attribute & 15);
        if code > 32
            && code < 127
            && character == char::from(code).to_string()
            && [2, 4, 5, 7].contains(&n)
        {
            assert_eq!(
                u64::from(colours[n]),
                ink,
                "cell {i}, attribute {attribute:#04x}"
            );
            seen[n] += 1;
        }
    }
    assert!([2, 4, 5, 7].iter().all(|&n| seen[n] > 0), "{seen:?}");
}

const DIGESTS: [(usize, usize, &str); 10] = [
    (
        0x45E6,
        600,
        "e551c779000b640dd6239a78c71aeb08bada21d11aa2e869284ac862000abc3f",
    ),
    (
        0x4342,
        69,
        "af198b690ead5e03fb42495a71148058382675e93398920976582568b8beade0",
    ),
    (
        0x5A28,
        44,
        "dee5bb8cd963f9d011863066199b4d0ce87ba64c80749716f46009d881ff7b72",
    ),
    (
        0x5A4E,
        66,
        "d72e3e4f518de645668e87a0c24732320d5d1d5943057251af6e4e8330cf737d",
    ),
    (
        0x59EE,
        44,
        "24bc6fd681c0063ff1e4af0c59749a9263f90e51c1d63f3fdb622f78fda226d8",
    ),
    (
        0x69C4,
        456,
        "41131d91a4dbaa6befe5646cff894b6852501a924db05f62ac602f5c00fa2d2a",
    ),
    (
        0x5066,
        864,
        "c47e2d1253fd9a9e3b3f9076ba3843628f54fd16280d25c42134555159411bca",
    ),
    (
        0x516E,
        231,
        "1ad4781b48a14e3b7b9b83204db1e0d1ae91f9a259237550cb2abb508d9bc1d5",
    ),
    (
        0x55D6,
        231,
        "0c14027016c00da124e301f56ba9bbfcd51a4bfb0d592bbe41782e3a570a7cf5",
    ),
    (
        0x145E,
        80,
        "f172cfc58e34d67f1cecf26ca67707690dfd557910092436ced96be762b15f26",
    ),
];

/// The made-up game of archaeology `runs/T628/states.py` (commit 651be856): every name and number in it is invented.
fn made_up(club: u8, offer: u8) -> World {
    let mut save = vec![0u8; SAVE_SIZE];
    save[..3].copy_from_slice(b"\x19\xcb\x07");
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    // where the league file's blocks lie
    let probe = GuestWorld::load(save.clone(), League::new(data.clone()).unwrap()).unwrap();
    let at = |region| {
        probe.league_region(region).as_ptr() as usize - probe.league().bytes().as_ptr() as usize
    };
    let (names, lands, colours, leagues) = (
        at(LeagueRegion::ClubNames),
        at(LeagueRegion::ClubBlockA),
        at(LeagueRegion::ClubBlock528),
        at(LeagueRegion::DivisionNames),
    );
    drop(probe);
    for (k, name) in ["ALPHA LEAGUE", "BETA LEAGUE", "GAMMA LEAGUE"]
        .iter()
        .enumerate()
    {
        text(&mut data, leagues + 16 * k, name);
    }
    let block = |region: Region| region.offset();
    for (id, name) in [
        (5usize, "Northfield"),
        (9, "Eastvale"),
        (12, "Westmoor Town"),
    ] {
        text(&mut data, names + 16 * (id - 1), name);
        data[lands + id - 1] = 2;
        save[block(Region::D9e6) + id - 1] = 30;
        save[block(Region::D936) + id - 1] = 90;
        data[colours + 3 * (id - 1)..colours + 3 * id].copy_from_slice(&[1, 2, 3]);
    }
    for (id, name) in [(7usize, "A.Sample"), (8, "B.Example"), (9, "C.Person")] {
        text(&mut save, block(Region::Names11) + 11 * id, name);
    }
    let game = block(Region::State);
    save[game] = 8; // the week
    save[game + 1] = 1;
    save[game + 3] = 1;
    save[game + 4] = 1;
    word(&mut save, game + 5, 7);
    word(&mut save, game + 7, 8);
    save[game + 0x19] = offer;
    save[block(Region::HumanClubs)] = club;
    for (id, level, place, manager) in [(5usize, 1u8, 4u8, 7u16), (9, 2, 11, 8), (12, 1, 2, 9)] {
        let record = block(Region::Clubs62) + 62 * (id - 1);
        word(&mut save, record + 0x28, manager);
        word(&mut save, record + 0x30, 20 + id as u16);
        save[record + 0x32] = 19;
        save[record + 0x33] = 100;
        save[record + 0x36] = place;
        save[record + 0x37] = level;
        save[block(Region::Dcc8) + 4 * (20 + id) + 2] = 100;
    }
    let money = block(Region::Managers) + 0x5E - 12;
    save[money..money + 4].copy_from_slice(&1_234_567i32.to_le_bytes());
    for (id, opponent, venue) in [(5usize, 12u8, 1u8), (9, 12, 0)] {
        let entry = block(Region::Clubs174) + 174 * (id - 1) + 3 * 8;
        save[entry..entry + 3].copy_from_slice(&[0, opponent, venue]);
    }
    word(&mut save, block(Region::HeaderYear), 1995);
    World::new(save, League::new(data).unwrap()).unwrap()
}

/// Every cell the original prints over its stored screens, for the three one-manager states of `runs/T628/grids-r0001.json`:
/// (row, column, cells, attribute only) and the digest of row, column, code and attribute. With a club, row 8 columns 20 to 55
/// is left out: the made-up country is a word of the grid's data segment, not of the executable's.
#[test]
fn the_printed_cells_are_the_originals() {
    let Some(exe) = original_exe() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let states: [(u8, u8, &[(usize, usize, usize, bool)], &str); 3] = [
        (
            5,
            0,
            &WITH_CLUB,
            "5c2a5624f50465dbaa08c2f7d47f7ed301ca9b8e784d4ad5b8ad1fe8a89006f9",
        ),
        (
            0,
            0,
            &NO_CLUB,
            "8dd6049df8394e72642a8e1f9c0e530bf14a862817f79690dde36ddc7476ad2b",
        ),
        (
            0,
            12,
            &OFFERED,
            "6067bcdf70ad2a0fee2e60f9168bdcbefbe5e126006c76ba823fafd51346bd3c",
        ),
    ];
    for (club, offer, runs, digest) in states {
        let page = main_menu(&exe, &made_up(club, offer), "EXAMPLE", 1, 1).unwrap();
        let mut body = Vec::new();
        let mut shown = String::new();
        for &(row, column, cells, attribute_only) in runs {
            for c in column..column + cells {
                let (code, attribute) = page.at(row, c);
                let code = if attribute_only { 0 } else { code };
                body.extend([row as u8, c as u8, code, attribute]);
            }
            shown += &format!(
                "\n{row},{column} {:02X} |{}|",
                page.at(row, column).1,
                (column..column + cells)
                    .map(|c| character(page.at(row, c).0))
                    .collect::<String>()
            );
        }
        assert_eq!(
            format!("{:x}", Sha256::digest(&body)),
            digest,
            "club {club}, offer {offer}: {shown}"
        );
    }
}
const NO_CLUB: [(usize, usize, usize, bool); 3] =
    [(2, 71, 7, false), (5, 3, 8, false), (5, 59, 20, true)];
const OFFERED: [(usize, usize, usize, bool); 4] = [
    (2, 71, 7, false),
    (5, 3, 8, false),
    (5, 59, 20, true),
    (14, 29, 15, false),
];
const WITH_CLUB: [(usize, usize, usize, bool); 32] = [
    (2, 71, 7, false),
    (3, 3, 15, false),
    (4, 39, 15, false),
    (5, 3, 8, false),
    (5, 59, 20, true),
    (6, 49, 1, false),
    (6, 51, 1, false),
    (6, 53, 1, false),
    (7, 3, 9, false),
    (8, 17, 1, false),
    (9, 11, 7, false),
    (10, 43, 11, false),
    (12, 53, 1, false),
    (13, 3, 15, false),
    (14, 49, 5, false),
    (15, 3, 8, false),
    (16, 50, 4, false),
    (17, 3, 11, false),
    (18, 17, 1, false),
    (18, 52, 2, false),
    (20, 42, 3, false),
    (20, 46, 1, false),
    (20, 48, 3, false),
    (20, 52, 1, false),
    (20, 54, 1, false),
    (21, 2, 15, false),
    (22, 14, 4, false),
    (22, 42, 3, false),
    (22, 46, 1, false),
    (22, 48, 3, false),
    (22, 52, 1, false),
    (22, 54, 1, false),
];

/// [confirmed: the original's captured screens of the shipped save, archaeology `runs/T45/session-r0001/step-0017.json`
/// (view 2) and `runs/T125/session-r0001/step-0002.json` (view 3)] the middle box, columns 21 to 55 of rows 1 to 24, is
/// the original's character for character: only its digest is kept here.
#[test]
fn the_staff_and_team_views_are_the_captured_screens() {
    let (Some(exe), Some(path)) = (original_exe(), Exe::find_cached()) else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let (Ok(save), Ok(league)) = (
        std::fs::read(folder.join("SAVE1.1-0")),
        League::load(folder.join("ENGL-95.DAT")),
    ) else {
        eprintln!("skipped: no shipped save and league file");
        return;
    };
    let world = World::new(save, league).unwrap();
    for (view, digest) in [
        (
            2,
            "60f09bde5da7a0e39068f47fc5017f1cc4443bd4a2c87938a26a4c1056c8ae88",
        ),
        (
            3,
            "c9898803952b4eb8cb3a2e492b19b6020295c6fab59b53b5641bf14e03e4d61e",
        ),
    ] {
        let page = main_menu(&exe, &world, "SAVE1", 1, view).unwrap();
        let middle = (1..=24)
            .map(|row| {
                (21..=55)
                    .map(|column| character(page.at(row, column).0))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            format!("{:x}", Sha256::digest(middle.as_bytes())),
            digest,
            "view {view}:\n{middle}"
        );
    }
}

/// [confirmed: F253] Insert steps the views 1, 2, 3 and 1 again.
#[test]
fn insert_steps_the_views() {
    assert_eq!([next_view(1), next_view(2), next_view(3)], [2, 3, 1]);
}

/// [confirmed: F241 item 5.6, F623] the viewer's menu of a past season, cell for cell the two states of
/// `runs/T628/grids-r0001.json`, the highlight on the first of its seven rows.
#[test]
fn the_viewers_menu_is_the_originals() {
    let Some(exe) = original_exe() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    for (club, runs, digest) in [
        (
            5u8,
            &VIEWER[..],
            "853cdabec24246ca1ebf0debb2a3b9d8484cc1f4601a408bdd393f8f4685ee66",
        ),
        (
            0,
            &VIEWER_NO_CLUB[..],
            "d7452a4e9a724efd6ba01bbb9c249b0c946530354475490fcb7e3211cb0c3729",
        ),
    ] {
        // The F623 record shows the club-information panel.
        let page = viewer_menu(&exe, &made_up(club, 0), "EXAMPLE", 1, 1).unwrap();
        let mut body = Vec::new();
        for &(row, column, cells, attribute_only) in runs {
            for c in column..column + cells {
                let (code, attribute) = page.at(row, c);
                body.extend([
                    row as u8,
                    c as u8,
                    if attribute_only { 0 } else { code },
                    attribute,
                ]);
            }
        }
        assert_eq!(
            format!("{:x}", Sha256::digest(&body)),
            digest,
            "club {club}"
        );
    }
}
const VIEWER: [(usize, usize, usize, bool); 39] = [
    (2, 71, 7, false),
    (3, 3, 15, false),
    (4, 39, 15, false),
    (5, 3, 8, false),
    (6, 49, 1, false),
    (6, 51, 1, false),
    (6, 53, 1, false),
    (7, 3, 9, false),
    (7, 59, 20, true),
    (8, 17, 1, false),
    (9, 11, 7, false),
    (10, 43, 11, false),
    (11, 1, 19, false),
    (12, 1, 19, false),
    (12, 53, 1, false),
    (13, 1, 19, false),
    (14, 1, 19, false),
    (14, 49, 5, false),
    (15, 1, 19, false),
    (16, 1, 19, false),
    (16, 50, 4, false),
    (17, 1, 19, false),
    (18, 1, 19, false),
    (18, 52, 2, false),
    (19, 1, 19, false),
    (20, 1, 19, false),
    (20, 42, 3, false),
    (20, 46, 1, false),
    (20, 48, 3, false),
    (20, 52, 1, false),
    (20, 54, 1, false),
    (21, 1, 19, false),
    (22, 1, 19, false),
    (22, 42, 3, false),
    (22, 46, 1, false),
    (22, 48, 3, false),
    (22, 52, 1, false),
    (22, 54, 1, false),
    (23, 1, 19, false),
];
const VIEWER_NO_CLUB: [(usize, usize, usize, bool); 16] = [
    (2, 71, 7, false),
    (5, 3, 8, false),
    (7, 59, 20, true),
    (11, 1, 19, false),
    (12, 1, 19, false),
    (13, 1, 19, false),
    (14, 1, 19, false),
    (15, 1, 19, false),
    (16, 1, 19, false),
    (17, 1, 19, false),
    (18, 1, 19, false),
    (19, 1, 19, false),
    (20, 1, 19, false),
    (21, 1, 19, false),
    (22, 1, 19, false),
    (23, 1, 19, false),
];
