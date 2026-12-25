//! [designed:T202] The debt notice and the assistant's line, whole, over the screen the week had last shown, against the
//! original's own routines (`tools/t202_notices_record.py`, `records/T202/notices-r0001.json`).
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{asking, original_screen::Page};
use onenil_season::{ask::Question, TransferNews};
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn digest(page: &Page) -> String {
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    if let Some(dir) = std::env::var_os("ONENIL_T200_PAGES") {
        std::fs::write(std::path::Path::new(&dir).join("notice.bin"), &cells).unwrap();
    }
    Sha256::digest(&cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The shipped game with the recorder's sums and managers of the month.
fn shipped() -> Option<(Arc<Exe>, GuestWorld, u8)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let mut guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .ok()?
        .with_exe(exe.clone());
    let humans = guest.u8(Region::HumanClubs, 0);
    let fields = [
        0x06, 0x0A, 0x0E, 0x12, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x42, 0x46, 0x4A, 0x4E, 0x52, 0x56,
        0x5A,
    ];
    for (k, byte) in [20u8, 0, 0, 0].into_iter().enumerate() {
        guest.set_u8(Region::Managers, k, byte);
    }
    for (k, at) in fields.into_iter().enumerate() {
        let value = (k as i32 + 1) * 12345 - if k % 4 == 3 { 100_000 } else { 0 };
        for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
            guest.set_u8(Region::Managers, at + i, byte);
        }
    }
    for (k, (club, person)) in [1, 20, humans, 100, 150]
        .into_iter()
        .zip([1u16, 2, 3, 40, 200])
        .enumerate()
    {
        guest.set_u8(Region::State, 0x21 + k, club);
        guest.set_u16(Region::State, 0x26 + 2 * k, person);
    }
    Some((exe, guest, humans))
}

fn record() -> serde_json::Value {
    serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/notices-r0001.json"
        ))
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn the_debt_notice_stands_over_the_statement_as_the_originals_does() {
    let Some((exe, world, _)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let page = asking::page_over(&exe, &Question::Debt { manager: 1 }, &world, &[]).unwrap();
    assert_eq!(digest(&page), record()["debt"].as_str().unwrap());
}

#[test]
fn the_assistants_line_stands_over_the_managers_of_the_month_as_the_originals_does() {
    let Some((exe, world, humans)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let question = Question::AssistantLeaves {
        from: humans,
        to: 40,
    };
    let page = asking::page_over(&exe, &question, &world, &[]).unwrap();
    assert_eq!(digest(&page), record()["assistant"].as_str().unwrap());
}

/// [confirmed: listing `01EF:4E0F`-`4E46`] with transfer news that week, the debt notice stands over the news page.
#[test]
fn with_news_the_debt_notice_stands_over_the_news() {
    let Some((exe, world, _)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let news = [TransferNews {
        player: 1,
        seller: 2,
        buyer: 3,
        colour: 7,
    }];
    let question = Question::Debt { manager: 1 };
    let page = asking::page_over(&exe, &question, &world, &news).unwrap();
    let under = onenil_desktop::original_screen::transfer_news(
        &exe,
        &World::new(world.to_save_bytes(), world.league().clone()).unwrap(),
        &news,
    )
    .unwrap();
    let alone = asking::page_over(&exe, &question, &world, &[]).unwrap();
    let row = 24 * 80;
    assert_eq!(page.0[..row], under.0[..row]);
    assert_eq!(page.0[row..], alone.0[row..]);
}

/// [confirmed: archaeology T714] week 58's question writes row 25 over the last page the week drew: a forced sale's
/// page, else the transfer news, else the last offer, else the manager's cash flow.
#[test]
fn week_58s_question_stands_over_the_weeks_last_page() {
    let Some((exe, world, _)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let above = 24 * 80;
    let made = World::new(world.to_save_bytes(), world.league().clone()).unwrap();
    let news = [TransferNews {
        player: 1,
        seller: 2,
        buyer: 3,
        colour: 7,
    }];
    let statement = onenil_desktop::original_screen::statement(&exe, &made).unwrap();
    let transfers = onenil_desktop::original_screen::transfer_news(&exe, &made, &news).unwrap();
    let mut row = Page::default();
    onenil_desktop::history::question_row(&mut row);
    let ask = |drawn: &mut asking::Drawn, question: &Question, news: &[TransferNews]| {
        drawn.screen(&exe, question, &world, news).unwrap()
    };
    let question = Question::SaveSeason;
    let mut drawn = asking::Drawn::default();
    let page = ask(&mut drawn, &question, &[]);
    assert_eq!(page.0[..above], statement.0[..above]);
    assert_eq!(page.0[above..], row.0[above..]);
    assert_eq!(
        ask(&mut drawn, &question, &news).0[..above],
        transfers.0[..above]
    );
    let offer = Question::Offer {
        player: 2590,
        buyer: 40,
        amount: 100_000,
        contract: true,
    };
    // the offer's own page is none of `screen`'s: it is drawn beside the player's panel
    assert!(drawn.screen(&exe, &offer, &world, &[]).is_none());
    let held = onenil_desktop::week_boxes::Held {
        view: Default::default(),
        offer: None,
        field: 1,
        wage: 0,
        refused: false,
    };
    let offered = onenil_desktop::week_boxes::draw(&exe, &world, &offer, &held).unwrap();
    assert_eq!(
        ask(&mut drawn, &question, &[]).0[..above],
        offered.0[..above]
    );
    // the news is copied over any offer's page
    assert_eq!(
        ask(&mut drawn, &question, &news).0[..above],
        transfers.0[..above]
    );
    let debt = ask(&mut drawn, &Question::Debt { manager: 1 }, &news);
    assert_eq!(
        ask(&mut drawn, &question, &news).0[..above],
        debt.0[..above]
    );
}
