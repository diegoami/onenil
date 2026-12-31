//! [designed: #632] Local readonly experiment over T210's watched cup week.
use onenil_campaign::{exe::Exe, guest::Region, world::League};
use onenil_season::{
    guest_rng,
    machine::Machine,
    watch::{self, At, Key, MatchEnd, Moment, Seen},
    week::menu,
    Inputs, SubstitutionRules,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct Trace {
    parts: Vec<String>,
    clubs: Option<[u8; 2]>,
    human: Option<u8>,
    end: Option<MatchEnd>,
    trace: Sha256,
    pre_shootout: Option<String>,
    order: Vec<Value>,
    script_remaining: usize,
}

fn run(root: &Path, order: &str, rules: SubstitutionRules) -> Result<Value, String> {
    let save = std::fs::read(root.join("SAVE1.1-0")).map_err(|e| e.to_string())?;
    let league = League::load(root.join("ENGL-95.DAT")).map_err(|e| e.to_string())?;
    let exe = Arc::new(Exe::load(root.join("1-0.EXE")).map_err(|e| e.to_string())?);
    let mut machine = Machine::load(exe.clone(), league.clone(), save)?;
    let mut rng = guest_rng();
    machine.world.set_u8(Region::State, 0xF2, 0);
    for _ in 1..=40 {
        machine
            .advance(&mut rng, &Inputs::default())
            .map_err(|e| e.0)?;
        menu::return_to_menu(&mut machine.world);
    }
    let mut machine = Machine::load(exe.clone(), league.clone(), machine.world.to_save_bytes())?;
    let mut rng = guest_rng();
    machine.world.set_u8(Region::State, 0xF2, 1);
    let start_digest = format!("{:x}", Sha256::digest(machine.world.to_save_bytes()));
    let trace = Arc::new(Mutex::new(Trace::default()));
    let observed = trace.clone();
    let scripted = trace.clone();
    let mut pending = VecDeque::new();
    if order != "native" {
        for key in order.split(',') {
            pending.push_back(match key {
                "up" => Key::Up,
                "down" => Key::Down,
                "return" => Key::Return,
                "escape" => Key::Esc,
                _ => return Err(format!("invalid shootout key: {key}")),
            });
        }
        if pending.len() > 32 {
            return Err("shootout script is longer than 32 keys".into());
        }
    }
    trace.lock().unwrap().script_remaining = pending.len();
    rng.attach_trace();
    let report = watch::watch(
        move |moment| {
            let mut t = observed.lock().unwrap();
            match moment {
                Moment::Start(start) => {
                    t.clubs = Some(start.sides.clone().map(|side| side.club));
                    t.human = start
                        .sides
                        .iter()
                        .find(|side| side.human)
                        .map(|side| side.club);
                }
                Moment::Part(entry) => {
                    let part = format!("{entry:?}");
                    if part == "ShootOut" {
                        t.pre_shootout = Some(format!("{:x}", t.trace.clone().finalize()));
                    }
                    t.parts.push(part);
                }
                Moment::Seen(Seen::Tick {
                    tick,
                    snapshot,
                    score,
                }) => {
                    let payload = json!([tick, snapshot, score]);
                    t.trace.update(payload.to_string().as_bytes());
                    t.trace.update(b"\n");
                }
                Moment::Seen(Seen::Event {
                    tick,
                    code,
                    side,
                    player,
                    secondary,
                    minute,
                }) => {
                    let payload = json!([tick, code, side, player, secondary, minute]);
                    t.trace.update(payload.to_string().as_bytes());
                    t.trace.update(b"\n");
                }
                Moment::End(end) => t.end = Some(end),
                _ => {}
            }
        },
        || {
            // The original native defaults are used for every other key point.
            watch::keys(
                move |point| {
                    if point.poll.at != At::Order {
                        return None;
                    }
                    let mut trace = scripted.lock().unwrap();
                    let action = if trace.human == Some(130) { pending.pop_front() } else { None };
                    trace.script_remaining = pending.len();
                    trace.order.push(json!({
                        "remaining": point.poll.remaining, "score": point.poll.score,
                        "answer": action.map(|key| format!("{key:?}")),
                        "screen_sha256": watch::screen().map(|cells| format!("{:x}", Sha256::digest(cells))),
                    }));
                    action
                },
                || machine.advance_with_substitution_rules(&mut rng, &Inputs::default(), rules),
            )
        },
    )
    .map_err(|e| e.0)?;
    let trace = trace.lock().unwrap();
    let clubs = trace.clubs.ok_or("watched fixture did not start")?;
    let human = trace.human.ok_or("watched fixture has no human club")?;
    let end = trace.end.as_ref().ok_or("watched result was not emitted")?;
    let week = report.week;
    if week != 41
        || clubs != [130, 112]
        || human != 130
        || trace.order.is_empty()
        || trace.script_remaining != 0
    {
        return Err("cup fixture identity or completed kick-order script differs".into());
    }
    let slot = |club: u8| 58 * (usize::from(club) - 1) + usize::from(week) - 1;
    let read = |m: &Machine| {
        let scores = clubs.map(|club| m.world.u8(Region::Clubs58, slot(club)));
        let venues = clubs.map(|club| m.world.u8(Region::Clubs174, 3 * slot(club) + 2));
        (scores, venues)
    };
    let (score_bytes, venues) = read(&machine);
    if end.score[0] == end.score[1] {
        return Err("native shootout did not settle the cup tie".into());
    }
    let winner = usize::from(end.score[1] > end.score[0]);
    let expected_scores = [
        end.match_score[0] | (end.match_score[1] << 4),
        end.match_score[1] | (end.match_score[0] << 4),
    ];
    if score_bytes != expected_scores
        || venues[winner] & 0x80 == 0
        || venues[1 - winner] & 0x80 != 0
    {
        return Err("season cup calendar does not record the native score and winner".into());
    }
    menu::return_to_menu(&mut machine.world);
    let saved = machine.world.to_save_bytes();
    let save_sha256 = format!("{:x}", Sha256::digest(&saved));
    let reloaded = Machine::load(exe, league, saved)?;
    if read(&reloaded) != (score_bytes, venues) {
        return Err("cup results differ after reloading the disposable season image".into());
    }
    let draws = rng.take_trace().ok_or("missing native draw trace")?;
    let mut draw_digest = Sha256::new();
    for d in &draws {
        draw_digest.update(
            json!([d.index, d.site, d.n, d.value, d.seed_before, d.seed_after]).to_string(),
        );
        draw_digest.update(b"\n");
    }
    Ok(json!({
        "start_sha256": start_digest, "week": week, "clubs": clubs, "human": human,
        "parts": trace.parts, "pre_shootout_sha256": trace.pre_shootout,
        "trace_sha256": format!("{:x}", trace.trace.clone().finalize()),
        "order": trace.order, "result": {"score": end.match_score, "shootout": end.score,
            "goals": end.goals.iter().map(|g| json!({"side":g.side, "player":g.player,
                "minute":g.minute, "flagged":g.flagged})).collect::<Vec<_>>()},
        "publication": {"score_bytes": score_bytes, "venues": venues,
            "winner": clubs[winner], "reloaded": true, "save_sha256": save_sha256},
        "draw_count": draws.len(),
        "draws_sha256": format!("{:x}", draw_digest.finalize()),
    }))
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag, root, profile, order] = args.as_slice() else {
        return Err(
            "usage: debug_cup --debug <One-Nil96-dir> <original|expanded> <native|comma-separated-order-keys>"
                .into(),
        );
    };
    if flag != "--debug" {
        return Err("explicit --debug is required".into());
    }
    let rules = match profile.as_str() {
        "original" => SubstitutionRules::Original,
        "expanded" => SubstitutionRules::Expanded,
        _ => return Err("unknown substitution profile".into()),
    };
    println!("{}", run(Path::new(root), order, rules)?);
    Ok(())
}
