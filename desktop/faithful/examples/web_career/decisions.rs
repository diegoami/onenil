//! [designed: T299] The desktop's weekly dialog, driven by browser actions.
use super::session::Interaction;
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_desktop::{
    asking::{self, Dialog},
    controller::Key,
    original_screen::{grouped, statement_values},
    week::Answerer,
};
use onenil_season::{
    ask::Question,
    week::stadium::{Row, PRICE},
};
use serde_json::{json, Value};
use std::sync::Arc;

const ACK: &[(&str, &str)] = &[("continue", "Continue")];
const YES_NO: &[(&str, &str)] = &[("yes", "Yes"), ("no", "No")];
const STADIUM: &[(&str, &str)] = &[("insert", "Stadium work"), ("continue", "Continue")];
const SEATS: &[(&str, &str)] = &[
    ("up", "Add 1,000"),
    ("down", "Remove 1,000"),
    ("enter", "Confirm purchase"),
    ("escape", "Back"),
];
const TRIAL: &[(&str, &str)] = &[
    ("up", "Raise wage"),
    ("down", "Lower wage"),
    ("enter", "Offer wage"),
    ("escape", "Release player"),
];

fn key(action: &str) -> Key {
    match action {
        "yes" => Key::Y,
        "no" => Key::N,
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "enter" => Key::Enter,
        "insert" => Key::Insert,
        "change" => Key::Right,
        _ => Key::Escape,
    }
}

fn statement(exe: &Exe, guest: &GuestWorld, manager: u8) -> Option<Vec<Value>> {
    let mut save = guest.to_save_bytes();
    save[Region::State.offset() + 4] = manager;
    let world = World::new(save, guest.league().clone()).ok()?;
    let values = statement_values(exe, &world)?;
    let items = [
        "Gate receipts",
        "Prize money",
        "TV coverage",
        "Radio coverage",
        "Players sold",
        "Sponsorship",
        "Directors' contribution",
        "Total income",
        "Player salaries",
        "Win bonuses",
        "Staff salaries",
        "Ground maintenance",
        "Players bought",
        "Contracts",
        "Interest",
        "Sundries",
        "Total expenses",
        "Club funds",
        "Overdraft facility",
    ];
    let amounts = values
        .rows
        .into_iter()
        .chain([values.funds, values.overdraft]);
    Some(
        items
            .iter()
            .zip(amounts)
            .map(|(label, value)| json!([format!("{label}  {}", grouped(value)), false]))
            .collect(),
    )
}

fn rows(exe: &Exe, world: &GuestWorld, dialog: &Dialog) -> Vec<Value> {
    let lines = match dialog.asked.question {
        Question::Statement { manager, row: None } => {
            if let Some(rows) = statement(exe, world, manager) {
                return rows;
            }
            dialog.lines()
        }
        Question::Statement { row: Some(row), .. } => match row {
            Row::Buy { count, most } => vec![
                format!("Add {} seats", grouped(i32::from(count) * 1_000)),
                format!("Cost {}", grouped(i32::from(count) * PRICE)),
                format!("Up to {} new seats", grouped(i32::from(most) * 1_000)),
            ],
            Row::Ready(weeks) => vec![format!("Your stadium will be ready in {weeks} weeks.")],
            Row::Finished => vec!["The work on your stadium is finished.".into()],
            Row::Full => vec!["Your stadium is at maximum capacity.".into()],
            Row::NoMoney => vec!["The club cannot afford the work.".into()],
            Row::Bought => vec!["Stadium work has been commissioned.".into()],
        },
        _ => dialog.lines(),
    };
    lines
        .into_iter()
        .map(|line| {
            let selected = line.starts_with('>');
            json!([line.trim_start_matches('>').trim_start(), selected])
        })
        .collect()
}

pub(super) fn answerer(exe: Arc<Exe>, interaction: Arc<Interaction>) -> Answerer {
    let mut previous: Option<Dialog> = None;
    Box::new(move |question, world| {
        if interaction.cancelled() {
            return question.headless();
        }
        let asked = asking::asked(question, world);
        let reused = previous
            .take()
            .and_then(|mut dialog| dialog.again(asked.clone()).then_some(dialog));
        let mut dialog = reused.unwrap_or_else(|| Dialog::new(asked, Some(&exe)));
        loop {
            let (title, actions) = match question {
                Question::Contract { .. } => {
                    let field = dialog.contract().map_or(1, |(_, field)| field);
                    let contract = match field {
                        1 => &[
                            ("left", "Shorten term"),
                            ("right", "Extend term"),
                            ("enter", "Next field"),
                            ("escape", "Leave contract"),
                        ][..],
                        2 => &[
                            ("up", "Raise wage"),
                            ("down", "Lower wage"),
                            ("enter", "Next field"),
                            ("escape", "Previous field"),
                        ][..],
                        3 => &[
                            ("change", "Toggle clause"),
                            ("enter", "Next field"),
                            ("escape", "Previous field"),
                        ][..],
                        4 => &[
                            ("left", "Lower fee"),
                            ("right", "Raise fee"),
                            ("enter", "Next field"),
                            ("escape", "Previous field"),
                        ][..],
                        _ => &[("enter", "Confirm contract"), ("escape", "Previous field")][..],
                    };
                    ("Contract renewal", contract)
                }
                Question::Trial { .. } => ("Youth trial", TRIAL),
                Question::TenWeeks { .. } => ("Contract reminder", YES_NO),
                Question::KeepYouth { .. } => ("Youth contract", YES_NO),
                Question::Offer { contract: true, .. } => ("Transfer offer", YES_NO),
                Question::Offer { .. } => ("Transfer notice", ACK),
                Question::Job { .. } => ("Job offer", YES_NO),
                Question::SaveSeason => ("Season archive", YES_NO),
                Question::Statement { row: None, .. } => ("Weekly statement", STADIUM),
                Question::Statement {
                    row: Some(Row::Buy { .. }),
                    ..
                } => ("Stadium expansion", SEATS),
                Question::Statement { .. } | Question::StadiumReady { .. } => ("Stadium work", ACK),
                _ => ("Club notice", ACK),
            };
            let Some(choice) = interaction.ask(
                json!({
                    "kind": "decision", "title": title, "rows": rows(&exe, world, &dialog),
                }),
                actions,
            ) else {
                return question.headless();
            };
            if let Some(reply) = dialog.key(key(&choice)) {
                previous = Some(dialog);
                return reply;
            }
        }
    })
}
