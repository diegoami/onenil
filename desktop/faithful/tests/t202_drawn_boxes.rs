//! [designed:T202] The week's boxes beside the player's panel against the original's own routines
//! (`tools/t202_boxes_record.py`, `records/T202/boxes-r0008.json`): every cell of the screen, both pages of the panel.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{
    asking,
    original_screen::Page,
    player_panel::View,
    week_boxes::{self, Held},
};
use onenil_season::{
    ask::{Question, Said},
    week::human_contracts::{Offer, Refusal},
};
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn shipped() -> Option<(Arc<Exe>, GuestWorld)> {
    let path = Exe::find_cached()?;
    let folder = path.parent()?;
    let world = World::load(folder.join("SAVE1.1-0"), folder.join("ENGL-95.DAT")).ok()?;
    let exe = Arc::new(Exe::load(&path).ok()?);
    let guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())
        .ok()?
        .with_exe(exe.clone());
    Some((exe, guest))
}

fn digest(page: &Page) -> String {
    let cells: Vec<u8> = page.0.iter().flat_map(|c| [c.0, c.1]).collect();
    Sha256::digest(cells)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The contract's terms as the record read them off the original's screen: the wage there is an amount, whose code is
/// the one the player's `DS:9828` gives it to.
fn terms(exe: &Exe, case: &serde_json::Value) -> Offer {
    let wage = case["offered"].as_i64().unwrap();
    let code = (0..=255u8)
        .find(|&code| {
            let rate = exe.ds(0x9828 + 2 * usize::from(code), 2).unwrap();
            i64::from(u16::from_le_bytes([rate[0], rate[1]]).wrapping_mul(2)) == wage
        })
        .unwrap();
    Offer {
        length: case["length"].as_i64().unwrap() as i32,
        offered: code,
        demanded: 0,
        clause: case["clause"].as_bool().unwrap(),
        fee: case["fee"].as_i64().unwrap() as i32,
        demanded_fee: 0,
        rounds: 0,
    }
}

#[test]
fn every_recorded_box_is_drawn_as_the_original_draws_it() {
    let Some((exe, world)) = shipped() else {
        eprintln!("skipped: no originals (.cache)");
        return;
    };
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../records/T202/boxes-r0008.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut differ = Vec::new();
    for case in record["cases"].as_array().unwrap() {
        let mut world = world.clone();
        for patch in case["patch"].as_array().unwrap() {
            let region = match patch[0].as_str().unwrap() {
                "players8" => Region::Players8,
                "players15" => Region::Players15,
                "state" => Region::State,
                other => panic!("{other}"),
            };
            world.set_u8(
                region,
                patch[1].as_u64().unwrap() as usize,
                patch[2].as_u64().unwrap() as u8,
            );
        }
        let player = case["player"].as_u64().unwrap() as u16;
        let kind = case["box"].as_str().unwrap();
        let question = match kind {
            "offer" | "offer, free" => Question::Offer {
                player,
                buyer: case["buyer"].as_u64().unwrap() as u8,
                amount: case["amount"].as_i64().unwrap() as i32,
                contract: kind == "offer",
            },
            "youth" => Question::Trial {
                player,
                offered: world.u8(Region::Players8, 8 * usize::from(player) + 4),
                demanded: 0,
            },
            "keep" => Question::KeepYouth { player },
            "ten weeks" => Question::TenWeeks { player },
            "retiring" => Question::Retiring { player },
            "retired" => Question::Retired { player },
            "month" => Question::MonthAward,
            "signed" => Question::YouthSigned {
                player,
                wage: case["wage"].as_u64().unwrap() as u8,
            },
            "under 18" => Question::ContractTold {
                player,
                offer: None,
                said: Said::Under18,
            },
            "accepted" | "refused" | "chairman" => Question::ContractTold {
                player,
                offer: Some(terms(&exe, case)),
                said: match kind {
                    "accepted" => Said::Accepted,
                    "refused" => Said::Refused(Refusal::Money),
                    _ => Said::Refused(Refusal::Chairman),
                },
            },
            "accepted end" | "refused end" => Question::ContractOver {
                player,
                offer: terms(&exe, case),
                agreed: kind == "accepted end",
            },
            "save" => Question::SaveSeason,
            field if field.starts_with("field ") => Question::Contract {
                player,
                offer: terms(&exe, case),
            },
            "job" => Question::Job {
                manager: 1,
                club: player as u8,
            },
            other => panic!("{other}"),
        };
        let wage = match question {
            Question::Trial { offered, .. } => offered,
            _ => 0,
        };
        // a case recorded with one page holds it twice
        let screens = case["screens"].as_array().unwrap();
        let recorded = if screens[0] == screens[1] { 1 } else { 2 };
        for (view, expected) in [View::Details, View::Skills]
            .into_iter()
            .zip(screens)
            .take(recorded)
        {
            let held = Held {
                view,
                field: kind
                    .strip_prefix("field ")
                    .map_or(1, |k| k.parse().unwrap()),
                offer: match &question {
                    Question::Contract { offer, .. } => Some(offer),
                    _ => None,
                },
                wage,
                refused: false,
            };
            let page = match question {
                Question::SaveSeason => asking::page(&exe, &question, &world),
                _ => week_boxes::draw(&exe, &world, &question, &held),
            }
            .unwrap();
            if digest(&page) != expected.as_str().unwrap() {
                differ.push(format!("{kind} {player} {view:?}"));
            }
        }
    }
    assert!(differ.is_empty(), "{}: {differ:?}", differ.len());
}
