//! [designed] Headless native campaign application and deterministic persistence probe.
use onenil_campaign::{
    storage::PendingSave, Campaign, Location, AUTHENTICATED_WEEK_TOTAL_IN,
    AUTHENTICATED_WEEK_TOTAL_OUT,
};
use serde::Deserialize;
use std::{
    io::{self, Read, Write},
    path::Path,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpeningWeekReceipt {
    score: [u16; 2],
    native_return: String,
    replacement: Option<Replacement>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Replacement {
    out_slot: usize,
    in_slot: usize,
    out_id: u16,
    in_id: u16,
}

// [designed:T295] The web host supplies the receipt of its own completed engine
// session. Post it through the same bounded campaign transactions as the desktop.
fn opening_week(command: &str) -> Result<(), String> {
    let limit = 1024 * 1024;
    let mut input = Vec::new();
    io::stdin()
        .lock()
        .take(limit as u64 + 1)
        .read_to_end(&mut input)
        .map_err(|error| error.to_string())?;
    if input.len() > limit {
        return Err("Opening week input exceeds the native save size limit.".into());
    }
    let campaign = if command == "record-opening-week" {
        let receipt: OpeningWeekReceipt =
            serde_json::from_slice(&input).map_err(|error| error.to_string())?;
        let mut campaign = Campaign::initial()?;
        let ticket = campaign.match_ticket()?;
        if let Some(replacement) = receipt.replacement {
            campaign.record_match_with_replacement(
                &ticket,
                receipt.score,
                &receipt.native_return,
                replacement.out_slot,
                replacement.in_slot,
                replacement.out_id,
                replacement.in_id,
            )?;
        } else {
            campaign.record_match(&ticket, receipt.score, &receipt.native_return)?;
        }
        campaign.record_week_completion(
            AUTHENTICATED_WEEK_TOTAL_IN,
            AUTHENTICATED_WEEK_TOTAL_OUT,
            1,
            176,
            0,
            "Sevilla",
        )?;
        campaign
    } else {
        let campaign = Campaign::decode(&input)?;
        if campaign.week_index != 1
            || campaign.played_fixture.is_none()
            || campaign.next_fixture.opponent != 176
            || campaign.second_fixture.is_some()
        {
            return Err("The browser can open a completed opening week.".into());
        }
        campaign
    };
    io::stdout()
        .lock()
        .write_all(&campaign.encode()?)
        .map_err(|error| error.to_string())
}

fn location(text: &str) -> Result<Location, String> {
    let (kind, index) = text
        .split_once(':')
        .ok_or("use first:INDEX or reserve:INDEX")?;
    let index = index.parse().map_err(|_| "invalid roster index")?;
    match kind {
        "first" => Ok(Location::First(index)),
        "reserve" => Ok(Location::Reserve(index)),
        _ => Err("unknown roster list".into()),
    }
}
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [command] = args.as_slice() {
        if matches!(
            command.as_str(),
            "record-opening-week" | "open-opening-week"
        ) {
            return opening_week(command);
        }
    }
    if args.len() < 2 {
        return Err("new|inspect|project FILE; swap FILE first:I reserve:J; position|instruction FILE PLAYER VALUE; stage FILE SOURCE DEST".into());
    }
    let path = Path::new(&args[1]);
    let mut state = if args[0] == "new" {
        if path.exists() {
            return Err("new campaign target already exists".into());
        }
        Campaign::initial()?
    } else {
        Campaign::load(path)?
    };
    match args[0].as_str() {
        "new" => (),
        "load" if args.len() == 3 => {
            state = Campaign::load(Path::new(&args[2]))?;
        }
        "inspect" => {
            println!(
                "{}",
                serde_json::to_string(&state).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        "project" => {
            println!("{}", state.source_projection()?);
            return Ok(());
        }
        "swap" | "stage" if args.len() == 4 => {
            state.exchange(location(&args[2])?, location(&args[3])?)?
        }
        "position" | "instruction" if args.len() == 4 => {
            let player = args[2].parse().map_err(|_| "invalid player identity")?;
            let value = args[3].parse().map_err(|_| "value outside byte domain")?;
            if args[0] == "position" {
                state.set_position(player, value)?;
            } else {
                state.set_instructions(player, value)?;
            }
        }
        _ => return Err("unsupported campaign command/arguments".into()),
    }
    if args[0] == "stage" {
        let staged = PendingSave::prepare(&state, path)?;
        println!(
            "{}",
            serde_json::json!({"stage":"synced-before-replace","temporary":staged.pending_path()})
        );
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut line = String::new();
        io::stdin()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        if line.trim() != "commit" {
            return Err("staged save cancelled".into());
        }
        println!(
            "{}",
            serde_json::to_string(&staged.commit()?).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    println!(
        "{}",
        serde_json::to_string(&state.save(path)?).map_err(|e| e.to_string())?
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
