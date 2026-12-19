//! T176: the weekly statement (`06E8:067E`, F201, F203, F204, F129).
//! Synthetic worlds carry no original byte. The witnessed week reads the player's own files at
//! runtime (`ONENIL_ORIGINALS` or the repository's `.cache`): the save, its league and the two
//! tables of `1-0.EXE`'s data segment (unpacked here, in memory only: CLAUDE.md rules 14, 17).
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::finance::{self, WageTables};
use onenil_season::{advance, guest_rng, Inputs, Unported};
use std::path::{Path, PathBuf};

const RECORD: usize = 0x5E;

fn synthetic() -> (WageTables, GuestWorld) {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    let mut w = GuestWorld::load(save, League::new(data).unwrap()).unwrap();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    (finance::diff_tables(), w)
}

fn field(w: &GuestWorld, f: usize) -> i32 {
    w.i32(Region::Managers, f)
}

fn nothing(_: &mut GuestWorld, _: &mut onenil_season::GameRng, _: u8) -> Result<(), Unported> {
    Ok(())
}

/// [confirmed: F201 item 5] the interest edge: nothing at -660, |funds| / 660 below it.
#[test]
fn the_interest_edge_is_minus_660() {
    for (funds, interest) in [
        (-660, 0),
        (-661, 1),
        (-659, 0),
        (0, 0),
        (-66_000, 100),
        (-1_320, 2),
    ] {
        let (tables, mut w) = synthetic();
        w.set_i32(Region::Managers, 0x52, funds);
        let mut rng = guest_rng();
        finance::run_with(&mut w, &mut rng, &tables, &mut nothing).unwrap();
        assert_eq!(field(&w, 0x42), interest, "funds {funds}");
        // the interest enters TOTAL OUT, and the funds move by the difference (item 4)
        assert_eq!(field(&w, 0x5A), interest);
        assert_eq!(field(&w, 0x52), funds - interest, "funds {funds}");
    }
    // 660 on the other side: a balance of +660 pays nothing
    let (tables, mut w) = synthetic();
    w.set_i32(Region::Managers, 0x52, 660);
    finance::run_with(&mut w, &mut guest_rng(), &tables, &mut nothing).unwrap();
    assert_eq!(field(&w, 0x42), 0);
}

/// [confirmed: F201 items 4 and 6] the pending postings enter the totals and move to their rows.
#[test]
fn the_pending_postings_move_to_their_printed_rows() {
    let (tables, mut w) = synthetic();
    for (f, v) in [(0x1A, 100), (0x22, 20), (0x2A, 3), (0x32, 400), (0x3A, 50)] {
        w.set_i32(Region::Managers, f, v);
    }
    w.set_i32(Region::Managers, 0x52, 1_000);
    finance::run_with(&mut w, &mut guest_rng(), &tables, &mut nothing).unwrap();
    assert_eq!(field(&w, 0x56), 123);
    assert_eq!(field(&w, 0x5A), 450);
    assert_eq!(field(&w, 0x52), 1_000 + 123 - 450);
    for (printed, pending, v) in [
        (0x1E, 0x1A, 100),
        (0x26, 0x22, 20),
        (0x2E, 0x2A, 3),
        (0x36, 0x32, 400),
        (0x3E, 0x3A, 50),
    ] {
        assert_eq!((field(&w, printed), field(&w, pending)), (v, 0));
    }
}

/// [confirmed: F204 item 4] the directors' draw is taken only with negative funds and a chairman word.
#[test]
fn the_directors_draw_needs_negative_funds_and_a_chairman() {
    let draws = |funds: i32, chairman: u16| {
        let (tables, mut w) = synthetic();
        w.set_u16(Region::Clubs62, 0x30, chairman);
        w.set_i32(Region::Managers, 0x52, funds);
        let mut rng = guest_rng();
        rng.set_seed(w.image_mut(), 7);
        finance::run_with(&mut w, &mut rng, &tables, &mut nothing).unwrap();
        rng.seed(w.image()) != 7
    };
    assert!(draws(-1_000_000, 1));
    assert!(!draws(1_000_000, 1));
    assert!(!draws(-1_000_000, 0));
}

/// [confirmed: F204 item 4] funds beyond 99,000,000 add the excess to the sundries; negative funds never.
#[test]
fn the_excess_over_99_million_joins_the_sundries() {
    let (tables, mut w) = synthetic();
    w.set_u16(Region::Clubs62, 0x30, 1);
    w.set_i32(Region::Managers, 0x52, 99_000_000 + 12_345);
    finance::run_with(&mut w, &mut guest_rng(), &tables, &mut nothing).unwrap();
    // no fixture this week: the base sundries are 0, the excess is the whole row
    assert_eq!(field(&w, 0x16), 12_345);
}

/// [designed] a manager with no club is skipped, as the original skips `DS:DCBA[m - 1] = 0`.
#[test]
fn a_manager_without_a_club_is_skipped() {
    let (tables, mut w) = synthetic();
    w.set_u8(Region::HumanClubs, 0, 0);
    w.set_i32(Region::Managers, 0x52, -1_000_000);
    finance::run_with(&mut w, &mut guest_rng(), &tables, &mut nothing).unwrap();
    assert_eq!(field(&w, 0x52), -1_000_000);
    assert_eq!(field(&w, 0x42), 0);
}

/// [designed: T176] until T177's rows are declared ported, the pipeline step stops at the first of them.
#[test]
fn the_pipeline_step_stops_at_the_income_rows_until_t177() {
    let (tables, mut w) = synthetic();
    finance::install_tables(tables);
    let r = finance::run(&mut w, &mut guest_rng(), &Inputs::default());
    assert_eq!(r, Err(Unported("06E8:0596")));
    // and the whole week still stops at an earlier step, a known stub
    let r = advance(&mut w, &mut guest_rng(), &Inputs::default());
    assert!(r.is_err());
}

// ---- the witnessed plain week, from the player's own files ----

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| {
            p.join("One-Nil96/SAVE1.1-0").is_file() && p.join("One-Nil96/1-0.EXE").is_file()
        })
}

/// LZEXE 0.91 (the public format; archaeology's `tools/static/unlzexe.py`): the load module's image.
fn unlzexe_image(data: &[u8]) -> Vec<u8> {
    assert_eq!(&data[0x1C..0x20], b"LZ91");
    let w = |at: usize| usize::from(u16::from_le_bytes([data[at], data[at + 1]]));
    let (cparhdr, cs) = (w(8), w(22));
    let stub = (cs + cparhdr) << 4;
    let packed_paras = w(stub + 8);
    let mut pos = (cs - packed_paras + cparhdr) << 4;
    let next = |pos: &mut usize| {
        let v = data[*pos];
        *pos += 1;
        v
    };
    let word = |pos: &mut usize| {
        let lo = u16::from(data[*pos]);
        let hi = u16::from(data[*pos + 1]);
        *pos += 2;
        lo | hi << 8
    };
    let mut bits = word(&mut pos);
    let mut count = 16;
    let mut getbit = |pos: &mut usize| {
        let b = bits & 1;
        count -= 1;
        if count == 0 {
            bits = u16::from(data[*pos]) | u16::from(data[*pos + 1]) << 8;
            *pos += 2;
            count = 16;
        } else {
            bits >>= 1;
        }
        b
    };
    let mut out: Vec<u8> = Vec::new();
    loop {
        if getbit(&mut pos) == 1 {
            out.push(next(&mut pos));
            continue;
        }
        let (span, length);
        if getbit(&mut pos) == 0 {
            let l = (getbit(&mut pos) << 1) | getbit(&mut pos);
            length = usize::from(l) + 2;
            span = 0xFF00 | u16::from(next(&mut pos));
        } else {
            let lo = u16::from(next(&mut pos));
            let hi = u16::from(next(&mut pos));
            span = lo | (((hi & !7) << 5) | 0xE000);
            let l = usize::from(hi & 7) + 2;
            if l == 2 {
                let extra = next(&mut pos);
                if extra == 0 {
                    break;
                }
                if extra == 1 {
                    continue;
                }
                length = usize::from(extra) + 1;
            } else {
                length = l;
            }
        }
        let back = 0x10000 - usize::from(span);
        for _ in 0..length {
            out.push(out[out.len() - back]);
        }
    }
    out
}

fn witnessed() -> Option<(WageTables, GuestWorld)> {
    let root = originals()?;
    let exe = std::fs::read(root.join("One-Nil96/1-0.EXE")).unwrap();
    let image = unlzexe_image(&exe);
    let tables = WageTables::from_data_segment(&image[0x28640..]).unwrap();
    let save = std::fs::read(root.join("One-Nil96/SAVE1.1-0")).unwrap();
    let mut league = None;
    for entry in std::fs::read_dir(root.join("One-Nil96")).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dat"))
            && std::fs::read(&path).unwrap()[..3] == save[..3]
        {
            league = Some(League::load(&path).unwrap());
        }
    }
    Some((
        tables,
        GuestWorld::load(save, league.expect("the save's league")).unwrap(),
    ))
}

/// [confirmed: F125/T81, `campaign::result::AUTHENTICATED_WEEK_TOTAL_OUT`] the shipped save's first
/// week, a friendly with a gate of 38,761: salaries 57,320 + staff 4,200 + ground maintenance 7,750 =
/// 69,270 out; funds 452,000 + 38,761 - 69,270 = 421,491. Ground maintenance and the gate are T177's
/// rows (state here, as the witnessed statement shows them); the rest is re-derived by the rule.
#[test]
fn the_witnessed_plain_week_is_rederived_from_the_shipped_save() {
    let Some((tables, mut w)) = witnessed() else {
        eprintln!("skipped: no One-Nil96 files (ONENIL_ORIGINALS or .cache)");
        return;
    };
    onenil_season::week::step1_week(&mut w);
    assert_eq!(w.u8(Region::State, 0), 1);
    let funds_before = field(&w, 0x52);
    assert_eq!(funds_before, 452_000);
    w.set_i32(Region::Managers, 0x1A, 38_761); // the friendly's pending gate (T177/T170)
    let mut rng = guest_rng();
    finance::run_with(&mut w, &mut rng, &tables, &mut |w, _, m| {
        w.set_i32(
            Region::Managers,
            RECORD * (usize::from(m) - 1) + 0x46,
            7_750,
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(field(&w, 0x4A), 57_320, "player salaries");
    assert_eq!(w.u16(Region::Managers, 0x04), 4_200, "staff salaries");
    assert_eq!(field(&w, 0x4E), 0, "no win bonus in a friendly");
    assert_eq!(field(&w, 0x16), 0, "no sundries in a friendly");
    assert_eq!(field(&w, 0x42), 0, "no interest");
    assert_eq!(field(&w, 0x5A), 69_270, "total out");
    assert_eq!(field(&w, 0x56), 38_761, "total in");
    assert_eq!(field(&w, 0x52), 421_491, "club funds");
    assert_eq!(field(&w, 0x1E), 38_761, "the gate moved to its printed row");
    assert_eq!(
        rng.seed(w.image()),
        {
            let mut fresh = witnessed().unwrap().1;
            guest_rng().seed(fresh.image_mut())
        },
        "no draw: the funds are positive"
    );
}
