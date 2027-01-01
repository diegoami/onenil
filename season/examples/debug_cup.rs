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

const EXTRA_PHASES: [&str; 2] = ["ExtraFirst", "ExtraSecond"];

#[derive(Clone, Copy)]
struct Exchange {
    out: usize,
    incoming: usize,
    exhausted: bool,
}

impl Exchange {
    fn keys(self) -> VecDeque<Key> {
        let mut keys = VecDeque::from([Key::Space, Key::Home]);
        keys.extend(std::iter::repeat_n(Key::Down, self.out - 1));
        keys.push_back(Key::Return);
        if !self.exhausted {
            keys.extend(std::iter::repeat_n(Key::Down, self.incoming - self.out));
        }
        // Confirm the reserve or dismiss the native quota message.
        keys.extend([Key::Return, Key::Esc, Key::Return]);
        keys
    }
}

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
    extra_remaining: [usize; 2],
    extra_players: [Option<[u16; 2]>; 2],
    quota_refused: bool,
    extra_boundaries: Vec<Value>,
    extra_first_tick: [Option<Value>; 2],
    extra_reentered: bool,
    pre_extra_sha256: Option<String>,
    pre_second_extra_sha256: Option<String>,
}

fn run(
    root: &Path,
    order: &str,
    rules: SubstitutionRules,
    extra: [Option<Exchange>; 2],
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
    let mut extra_keys = extra.map(|exchange| exchange.map_or_else(VecDeque::new, Exchange::keys));
    trace.lock().unwrap().extra_remaining = extra_keys.each_ref().map(VecDeque::len);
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
                    if part == "ExtraSecond" {
                        t.pre_second_extra_sha256 = Some(format!("{:x}", t.trace.clone().finalize()));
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
                    if let Some(half) = extra_half(&t) {
                        let scenes = snapshot["scenes"].as_array().unwrap();
                        if t.extra_first_tick[half].is_none() {
                            let pitch: Vec<_> = scenes.iter().map(|scene| &scene["word14"]).collect();
                            t.extra_first_tick[half] = Some(json!({"tick": tick, "pitch": pitch}));
                        }
                        for i in 0..=half {
                            if let Some([out, _]) = t.extra_players[i].filter(|_| extra[i].is_some_and(|e| !e.exhausted)) {
                                t.extra_reentered |= scenes.iter().any(|scene| scene["word14"] == out);
                            }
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
                    if matches!(point.poll.at, At::Interval | At::Screen) {
                        if let Some((half, exchange)) = extra_half(&trace)
                            .and_then(|half| extra[half].map(|exchange| (half, exchange)))
                        {
                            let action = extra_keys[half].pop_front();
                            trace.extra_remaining[half] = extra_keys[half].len();
                            if point.poll.at == At::Screen && trace.extra_players[half].is_none() {
                                let squad = watch::screen_squad();
                                trace.extra_players[half] = squad.get(exchange.out - 1)
                                    .zip(squad.get(exchange.incoming - 1))
                                    .map(|(out, incoming)| [out.id, incoming.id]);
                            }
                            if exchange.exhausted && point.poll.at == At::Screen {
                                let page = watch::screen().unwrap_or_default();
                                let footer: String = page.chunks_exact(2).skip(24 * 80)
                                    .map(|cell| char::from(cell[0]).to_ascii_lowercase()).collect();
                                trace.quota_refused |= footer.contains("final substitute must be a goalkeeper")
                                    || footer.contains("no more substitutes");
                            }
                            return action;
                        }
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
        || trace.extra_remaining != [0, 0]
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
    verify_extra_time(&trace, extra)?;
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
        "extra_players": trace.extra_players[0], "extra_first_tick": trace.extra_first_tick[0],
        "pre_second_extra_sha256": trace.pre_second_extra_sha256,
        "second_extra_players": trace.extra_players[1], "second_extra_first_tick": trace.extra_first_tick[1],
        "second_extra_quota_refused": trace.quota_refused,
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

fn extra_half(trace: &Trace) -> Option<usize> {
    let phase = trace.parts.last()?;
    EXTRA_PHASES.iter().position(|name| phase == name)
}

fn verify_extra_time(trace: &Trace, extra: [Option<Exchange>; 2]) -> Result<(), String> {
    let boundary = |phase: &str, edge: &str| {
        trace
            .extra_boundaries
            .iter()
            .find(|mark| mark["phase"] == phase && mark["edge"] == edge)
            .ok_or_else(|| format!("missing {phase} {edge} allowance"))
    };
    let mut previous = boundary("SecondHalf", "after")?;
    for (half, phase) in EXTRA_PHASES.into_iter().enumerate() {
        let before = boundary(phase, "before")?;
        let after = boundary(phase, "after")?;
        for field in ["remaining", "keeper_used", "separate_keeper"] {
            if previous[field] != before[field] {
                return Err(format!("{phase} did not carry over {field}"));
            }
        }
        previous = after;
        let Some(exchange) = extra[half] else {
            continue;
        };
        let [out, incoming] = trace.extra_players[half].ok_or("extra-time squad unavailable")?;
        let resumed = trace.extra_first_tick[half]
            .as_ref()
            .ok_or("no resumed extra-time frame")?;
        let has_player =
            |state: &Value, id| state["pitch"].as_array().unwrap().contains(&json!(id));
        let unchanged = after["remaining"][1] == before["remaining"][1]
            && after["keeper_used"] == before["keeper_used"];
        let accepted = !exchange.exhausted
            && !has_player(after, out)
            && has_player(after, incoming)
            && !has_player(resumed, out)
            && has_player(resumed, incoming)
            && after["remaining"][0]
                .as_u64()
                .zip(before["remaining"][0].as_u64())
                .is_some_and(|(after, before)| after + 1 == before);
        let refused = exchange.exhausted
            && trace.quota_refused
            && before["remaining"][0] == 0
            && after["remaining"] == before["remaining"]
            && before["pitch"] == after["pitch"]
            && after["pitch"] == resumed["pitch"];
        if !unchanged
            || !has_player(before, out)
            || has_player(before, incoming)
            || trace.extra_reentered
            || !(accepted || refused)
        {
            return Err(format!(
                "{phase} exchange {out} to {incoming} was not confirmed (quota message: {})",
                trace.quota_refused
            ));
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag, root, profile, order, trailing @ ..] = args.as_slice() else {
        return Err(
            "usage: debug_cup --debug <One-Nil96-dir> <original|expanded> <native|comma-separated-order-keys> [outfield-slot:reserve-slot] [second[-exhausted]:outfield-slot:reserve-slot]"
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
    let mut extra = [None; 2];
    for slots in trailing {
        let (half, exhausted, slots) = if let Some(slots) = slots.strip_prefix("second-exhausted:")
        {
            (1, true, slots)
        } else if let Some(slots) = slots.strip_prefix("second:") {
            (1, false, slots)
        } else {
            (0, false, slots.as_str())
        };
        let (out, incoming) = slots
            .split_once(':')
            .ok_or("use outfield-slot:reserve-slot")?;
        let out: usize = out.parse().map_err(|_| "invalid starter slot")?;
        let incoming: usize = incoming.parse().map_err(|_| "invalid reserve slot")?;
        if !(2..=11).contains(&out) || !(12..=17).contains(&incoming) || extra[half].is_some() {
            return Err("invalid or duplicate extra-time exchange".into());
        }
        extra[half] = Some(Exchange {
            out,
            incoming,
            exhausted,
        });
    }
    println!("{}", run(Path::new(root), order, rules, extra)?);
    Ok(())
}
