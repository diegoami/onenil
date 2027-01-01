//! [designed: #632] Local readonly experiment over T210's watched cup week.
use onenil_campaign::{exe::Exe, guest::Region, world::League};
use onenil_season::{
    guest_rng,
    machine::Machine,
    watch::{self, At, Key, MatchEnd, Moment, Seen},
    week::{cups, menu},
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
    extra_remaining: usize,
    extra_players: Option<[u16; 2]>,
    extra_boundaries: Vec<Value>,
    extra_first_tick: Option<Value>,
    extra_reentered: bool,
    pre_extra_sha256: Option<String>,
}

fn run(
    root: &Path,
    order: &str,
    rules: SubstitutionRules,
    extra: Option<(usize, usize)>,
) -> Result<Value, String> {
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
    let mut extra_keys = VecDeque::new();
    if let Some((out, incoming)) = extra {
        extra_keys.extend([Key::Space, Key::Home]);
        extra_keys.extend(std::iter::repeat_n(Key::Down, out - 1));
        extra_keys.push_back(Key::Return);
        extra_keys.extend(std::iter::repeat_n(Key::Down, incoming - out));
        extra_keys.extend([Key::Return, Key::Esc, Key::Return]);
    }
    trace.lock().unwrap().extra_remaining = extra_keys.len();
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
                    if part == "ExtraFirst" {
                        t.pre_extra_sha256 = Some(format!("{:x}", t.trace.clone().finalize()));
                    }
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
                    let phase = t.parts.last().map(String::as_str);
                    if matches!(phase, Some("ExtraFirst" | "ExtraSecond")) {
                        let scenes = snapshot["scenes"].as_array().unwrap();
                        if t.extra_first_tick.is_none() {
                            let pitch: Vec<_> = scenes.iter().map(|scene| &scene["word14"]).collect();
                            t.extra_first_tick = Some(json!({"tick": tick, "pitch": pitch}));
                        }
                        if let Some([out, _]) = t.extra_players {
                            t.extra_reentered |= scenes.iter().any(|scene| scene["word14"] == out);
                        }
                    }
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
                Moment::Seen(Seen::Mark(mark)) if mark["kind"] == "extra_time_team_boundary" => {
                    t.extra_boundaries.push(mark);
                }
                Moment::End(end) => t.end = Some(end),
                _ => {}
            }
        },
        || {
            // The original native defaults are used for every other key point.
            watch::keys(
                move |point| {
                    let mut trace = scripted.lock().unwrap();
                    if let Some((out, incoming)) = extra.filter(|_| {
                        trace.parts.last().is_some_and(|part| part == "ExtraFirst")
                            && matches!(point.poll.at, At::Interval | At::Screen)
                    }) {
                        let action = extra_keys.pop_front();
                        trace.extra_remaining = extra_keys.len();
                        if point.poll.at == At::Screen && trace.extra_players.is_none() {
                            let squad = watch::screen_squad();
                            trace.extra_players = squad.get(out - 1).zip(squad.get(incoming - 1))
                                .map(|(out, incoming)| [out.id, incoming.id]);
                        }
                        return action;
                    }
                    if point.poll.at != At::Order {
                        return None;
                    }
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
        || trace.script_remaining != 0
        || trace.extra_remaining != 0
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
    let shootout = trace.pre_shootout.is_some().then_some(end.score);
    let deciding_score = shootout.unwrap_or(end.match_score);
    if deciding_score[0] == deciding_score[1] {
        return Err("native result did not settle the cup tie".into());
    }
    let winner = usize::from(deciding_score[1] > deciding_score[0]);
    let expected_scores = [
        end.match_score[0] | (end.match_score[1] << 4),
        end.match_score[1] | (end.match_score[0] << 4),
    ];
    if score_bytes != expected_scores
        || (shootout.is_some() && (venues[winner] & 0x80 == 0 || venues[1 - winner] & 0x80 != 0))
    {
        return Err("season cup calendar does not record the native score and winner".into());
    }
    verify_extra_time(&trace, extra.is_some())?;
    menu::return_to_menu(&mut machine.world);
    let saved = machine.world.to_save_bytes();
    let save_sha256 = format!("{:x}", Sha256::digest(&saved));
    let reloaded = Machine::load(exe, league, saved)?;
    if read(&reloaded) != (score_bytes, venues)
        || !cups::won(&reloaded.world, clubs[winner], week)
        || cups::won(&reloaded.world, clubs[1 - winner], week)
    {
        return Err("cup result or advancement differs after reloading the season image".into());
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
        "pre_extra_sha256": trace.pre_extra_sha256, "extra_boundaries": trace.extra_boundaries,
        "extra_players": trace.extra_players, "extra_first_tick": trace.extra_first_tick,
        "trace_sha256": format!("{:x}", trace.trace.clone().finalize()),
        "order": trace.order, "result": {"score": end.match_score, "shootout": shootout,
            "goals": end.goals.iter().map(|g| json!({"side":g.side, "player":g.player,
                "minute":g.minute, "flagged":g.flagged})).collect::<Vec<_>>()},
        "publication": {"score_bytes": score_bytes, "venues": venues,
            "winner": clubs[winner], "reloaded": true, "save_sha256": save_sha256},
        "draw_count": draws.len(),
        "draws_sha256": format!("{:x}", draw_digest.finalize()),
    }))
}

fn verify_extra_time(trace: &Trace, scripted: bool) -> Result<(), String> {
    let boundary = |phase: &str, edge: &str| {
        trace
            .extra_boundaries
            .iter()
            .find(|mark| mark["phase"] == phase && mark["edge"] == edge)
            .ok_or_else(|| format!("missing {phase} {edge} allowance"))
    };
    let regulation = boundary("SecondHalf", "after")?;
    let before = boundary("ExtraFirst", "before")?;
    let after = boundary("ExtraFirst", "after")?;
    let second_extra = boundary("ExtraSecond", "before")?;
    let resumed = trace
        .extra_first_tick
        .as_ref()
        .ok_or("no first extra-time frame")?;
    for field in ["remaining", "keeper_used", "separate_keeper"] {
        if regulation[field] != before[field] {
            return Err(format!("extra time reset the regulation {field}"));
        }
    }
    if let Some([out, incoming]) = trace.extra_players {
        let has_player =
            |state: &Value, id| state["pitch"].as_array().unwrap().contains(&json!(id));
        if !has_player(before, out)
            || has_player(before, incoming)
            || has_player(after, out)
            || !has_player(after, incoming)
            || has_player(resumed, out)
            || !has_player(resumed, incoming)
            || trace.extra_reentered
            || after["remaining"][0]
                .as_u64()
                .zip(before["remaining"][0].as_u64())
                .is_none_or(|(after, before)| after + 1 != before)
            || after["remaining"][1] != before["remaining"][1]
            || after["keeper_used"] != before["keeper_used"]
            || second_extra["remaining"][0] != after["remaining"][0]
        {
            return Err(format!(
                "native extra-time exchange {out} to {incoming} was not confirmed"
            ));
        }
    } else if scripted {
        return Err("extra-time screen did not show the requested squad".into());
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag, root, profile, order, trailing @ ..] = args.as_slice() else {
        return Err(
            "usage: debug_cup --debug <One-Nil96-dir> <original|expanded> <native|comma-separated-order-keys> [outfield-slot:reserve-slot]"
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
    let extra = match trailing {
        [] => None,
        [slots] => {
            let (out, incoming) = slots
                .split_once(':')
                .ok_or("use outfield-slot:reserve-slot")?;
            let out: usize = out.parse().map_err(|_| "invalid starter slot")?;
            let incoming: usize = incoming.parse().map_err(|_| "invalid reserve slot")?;
            if !(2..=11).contains(&out) || !(12..=17).contains(&incoming) {
                return Err("extra-time starter or reserve slot out of range".into());
            }
            Some((out, incoming))
        }
        _ => return Err("at most one extra-time exchange is accepted".into()),
    };
    println!("{}", run(Path::new(root), order, rules, extra)?);
    Ok(())
}
