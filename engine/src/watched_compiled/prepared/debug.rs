//! [designed: #632] Local, retained watched-match controls. The prepared
//! browser and desktop callers do not receive this authority.
use super::{Input, Session};
use crate::substitution_rules::{
    expanded_allowance, SubstitutionRules, COMPETITIVE_RESERVE_PLACES,
};
use crate::watched_compiled::{action_graph, compiled::Cpu};
use serde_json::{json, Value};

pub enum Fixture {
    Fresh,
    Edited,
    League,
}

pub struct DebugSession(Session);

impl DebugSession {
    pub fn open(input: Input, fixture: Fixture, rules: SubstitutionRules) -> Result<Self, String> {
        let mut session = match fixture {
            Fixture::Fresh => Session::new_fresh(input)?,
            Fixture::Edited => Session::new_edited(input)?,
            Fixture::League => Session::new_league(input)?,
        };
        // Apply T292 at the owned zero-tick entry, after the caller has
        // selected the bench and before gameplay can spend the allowance.
        if rules == SubstitutionRules::Expanded {
            let c = &mut session.cpu;
            let competitive = c.peek(0, 0xD6DD, 8)? != 0;
            if competitive {
                if c.peek(0, 0xD6DD, 8)? != 1 {
                    return Err("unsupported expanded competitive gate".into());
                }
                c.write(0, 0x0D59, 8, u16::from(COMPETITIVE_RESERVE_PLACES - 1))?;
            }
            for side in 0..2u16 {
                let (base, segment) = c.far(0, 0xD7C2)?;
                let club = c.peek(0, 0xD6E4 + 2 * side, 16)?;
                let roster = base.wrapping_add(62 * (club - 1));
                let mut available = 0;
                for slot in 12..=bench_end(c)? {
                    let id = c.peek(segment, roster + 2 * (slot - 1), 16)?;
                    available += u8::from(eligible(c, id)?);
                }
                c.write(0, 0xD6DE + side, 8, u16::from(competitive))?;
                c.write(
                    0,
                    0xD6E0 + side,
                    8,
                    u16::from(expanded_allowance(available, competitive)),
                )?;
            }
        }
        Ok(Self(session))
    }

    pub fn kickoff(&self) -> Result<Value, String> {
        Ok(json!({"state": self.0.snapshot()?, "teams": teams(&self.0.cpu)?}))
    }

    pub fn pause_at_interval(&mut self) -> Result<Value, String> {
        self.0.pause_at_interval()?;
        Ok(json!({"history": self.0.interval_history()?, "teams": teams(&self.0.cpu)?}))
    }

    pub fn exchange(&mut self, club: u16, outgoing: u16, incoming: u16) -> Result<Value, String> {
        self.0.interval_observation()?;
        // Execute on a trial so a refusal or a missing native dependency does
        // not spend the stop, alter the trace, or leave partially swapped rows.
        let mut trial = self.0.clone();
        let c = &mut trial.cpu;
        let before = teams(c)?;
        let side = (0..2u16)
            .find(|side| before[*side as usize]["club"] == club)
            .ok_or("club is not in this match")?;
        let (base, segment) = c.far(0, 0xD7C2)?;
        let roster = base.wrapping_add((club - 1) * 62);
        let slot = |c: &Cpu, id, first, last| -> Result<u16, String> {
            for slot in first..=last {
                if c.peek(segment, roster + 2 * (slot - 1), 16)? == id && id != 0 {
                    return Ok(slot);
                }
            }
            Err("player is outside the required starting or eligible bench slots".into())
        };
        let out_slot = slot(c, outgoing, 1, 11)?;
        let in_slot = slot(c, incoming, 12, bench_end(c)?)?;
        let scene = c.peek(0, 0x0D56 + side, 8)? + out_slot;
        let record = 0xCCEF + 25 * scene;
        if c.peek(0, record + 14, 16)? != outgoing {
            return Err("outgoing player is absent from the live scene".into());
        }
        let (p8, p8_segment) = c.far(0, 0xD7BA)?;
        let out_role = p8.wrapping_add(8 * outgoing + 6);
        let in_role = p8.wrapping_add(8 * incoming + 6);
        let role = c.peek(p8_segment, out_role, 8)?;
        let keeper = c.peek(p8_segment, in_role.wrapping_add(1), 8)? == 0;
        if (role == 0) != keeper {
            return Err(
                "manual exchanges require corresponding goalkeeper or outfield cover".into(),
            );
        }
        let (p15, p15_segment) = c.far(0, 0xD7BE)?;
        let status_at = |id| p15.wrapping_add(15 * id + 11);
        if c.peek(p15_segment, status_at(outgoing), 8)? & 0x24 != 0 {
            return Err("outgoing player has already left the pitch".into());
        }
        if !eligible(c, incoming)? {
            return Err("incoming player is unavailable or has already played".into());
        }
        let reserves = c.peek(0, 0xD6E0 + side, 8)?;
        let bonus = keeper_bonus(c, side)? && keeper;
        if reserves == 0 && !bonus {
            return Err("side has no remaining allowance for this exchange".into());
        }

        // [derived: F346/F373] The selection is explicit. Carry out A94B's
        // row, score and flag exchange, then hand the actual scene to AEB8.
        c.write(p8_segment, in_role, 8, role)?;
        c.write(segment, roster + 2 * (out_slot - 1), 16, incoming)?;
        c.write(segment, roster + 2 * (in_slot - 1), 16, outgoing)?;
        for (start, width, stride) in [(0xD146 + 40 * side, 16, 2), (0xD197 + 20 * side, 8, 1)] {
            let from = start + stride * out_slot;
            let to = start + stride * in_slot;
            let a = c.peek(0, from, width)?;
            let b = c.peek(0, to, width)?;
            c.write(0, from, width, b)?;
            c.write(0, to, width, a)?;
        }
        let resume = c.pc;
        c.push(side)?;
        c.push(scene)?;
        c.push(in_slot)?;
        c.invoke(action_graph::p_0ab9_aeb8, false, 0x0AB9, 0xAEB8, resume.1)
            .map_err(|error| format!("{error}; pc={:?}; missing={:?}", c.pc, c.missing.get()))?;
        c.pc = resume;
        if c.r[4] != self.0.cpu.r[4] || c.call_chain() != self.0.cpu.call_chain() {
            return Err("native exchange did not return to the retained stack".into());
        }
        c.r = self.0.cpu.r;
        c.upper = self.0.cpu.upper;
        (c.cf, c.z, c.sf, c.of, c.pf, c.df) = (
            self.0.cpu.cf,
            self.0.cpu.z,
            self.0.cpu.sf,
            self.0.cpu.of,
            self.0.cpu.pf,
            self.0.cpu.df,
        );
        if c.watch_tick != self.0.cpu.watch_tick
            || c.draws != self.0.cpu.draws
            || c.peek(0, record + 14, 16)? != incoming
            || c.peek(p15_segment, status_at(outgoing), 8)? & 4 == 0
            || c.peek(0, 0xD6E0 + side, 8)? != reserves - u16::from(!bonus)
            || (bonus && keeper_bonus(c, side)?)
        {
            return Err(
                "native exchange did not preserve the stop or confirm the replacement".into(),
            );
        }
        let after = teams(c)?;
        if after[(1 - side) as usize] != before[(1 - side) as usize] {
            return Err("native exchange changed the other team's state".into());
        }
        trial.interval_observation()?;
        self.0 = trial;
        Ok(
            json!({"club": club, "outgoing": outgoing, "incoming": incoming,
            "scene": scene, "teams": after}),
        )
    }

    pub fn finish(&mut self) -> Value {
        match self.0.finish() {
            Ok(ok) => json!({"ok": ok}),
            Err(error) => json!({"error": error}),
        }
    }
}

fn bench_end(c: &Cpu) -> Result<u16, String> {
    // [confirmed: F324] 1998:0B76.
    let gate = c.peek(0, 0xD6DD, 8)?;
    Ok((11 + gate + c.peek(0, 0x0D58u16.wrapping_add_signed(gate as i8 as i16), 8)?).min(20))
}

fn keeper_bonus(c: &Cpu, side: u16) -> Result<bool, String> {
    Ok(c.peek(0, 0xD6DD, 8)? != 0 && c.peek(0, 0xD6DE + side, 8)? == 0)
}

fn eligible(c: &Cpu, id: u16) -> Result<bool, String> {
    if id == 0 {
        return Ok(false);
    }
    // [confirmed: F160/F162/F200] 1B55:4F89.
    let (base, segment) = c.far(0, 0xD7BE)?;
    let row = base.wrapping_add(15 * id);
    Ok(c.peek(segment, row.wrapping_add(8), 8)? as i8 > 0
        && c.peek(segment, row.wrapping_add(11), 8)? & 0xA6 == 0)
}

fn teams(c: &Cpu) -> Result<Value, String> {
    let (clubs, club_segment) = c.far(0, 0xD7C2)?;
    let (p8, p8_segment) = c.far(0, 0xD7BA)?;
    let (p15, p15_segment) = c.far(0, 0xD7BE)?;
    let last = bench_end(c)?;
    let mut teams = Vec::new();
    for side in 0..2u16 {
        let club = c.peek(0, 0xD6E4 + 2 * side, 16)?;
        let roster = clubs.wrapping_add(62 * (club - 1));
        let scene_base = c.peek(0, 0x0D56 + side, 8)?;
        let mut xi = Vec::new();
        let mut bench = Vec::new();
        for slot in 1..=last {
            let id = c.peek(club_segment, roster + 2 * (slot - 1), 16)?;
            let row = p15.wrapping_add(15 * id);
            let player = json!({"id": id, "eligible": eligible(c, id)?,
                "role": c.peek(p8_segment, p8.wrapping_add(8 * id + 6), 8)?,
                "club_role": c.peek(p8_segment, p8.wrapping_add(8 * id + 7), 8)?,
                "fitness": c.peek(p15_segment, row.wrapping_add(8), 8)? as i8,
                "instructions": c.peek(p15_segment, row.wrapping_add(10), 8)?,
                "status": c.peek(p15_segment, row.wrapping_add(11), 8)?});
            if slot <= 11 {
                let scene = scene_base + slot;
                xi.push(json!({"scene": scene,
                    "live_player": c.peek(0, 0xCCEF + 25 * scene + 14, 16)?,
                    "selection": player}));
            } else {
                bench.push(player);
            }
        }
        teams.push(json!({"club": club, "xi": xi, "bench": bench,
            "remaining": c.peek(0, 0xD6E0 + side, 8)?, "keeper_bonus": keeper_bonus(c, side)?}));
    }
    Ok(json!(teams))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watched_compiled::action::ByteFact;

    fn fixture(preparation: &str, incoming: &str) -> Input {
        let preparation: Value = serde_json::from_str(preparation).unwrap();
        let incoming: Value = serde_json::from_str(incoming).unwrap();
        Input {
            preparation: serde_json::from_value(preparation["input"].clone()).unwrap(),
            support: serde_json::from_value(incoming["support"].clone()).unwrap(),
            no_pending_key: true,
        }
    }

    fn friendly() -> Input {
        let mut input = fixture(
            include_str!("../../../tests/fixtures/fresh_preparation/admission.json"),
            include_str!("../../../tests/fixtures/fresh_watched/incoming.json"),
        );
        let editor: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/halftime_replacement/incoming.json"
        ))
        .unwrap();
        input
            .support
            .extend(serde_json::from_value::<Vec<ByteFact>>(editor["support"].clone()).unwrap());
        input
    }

    #[test]
    fn both_clubs_exchange_in_the_retained_match() {
        let input = friendly();
        let mut stock = Session::new_fresh(input.clone()).unwrap();
        let uninterrupted = stock.finish().map_err(|error| error.fault.message).unwrap();
        let mut hold =
            DebugSession::open(input.clone(), Fixture::Fresh, SubstitutionRules::Original).unwrap();
        let prefix = hold.pause_at_interval().unwrap();
        assert_eq!(hold.finish()["ok"], uninterrupted);

        let n = prefix["history"]["ticks"].as_array().unwrap().len();
        for (club, other_club, side, outgoing, incoming, scene) in
            [(130, 17, 1, 2582, 2592, 2), (17, 130, 0, 323, 335, 14)]
        {
            let mut debug =
                DebugSession::open(input.clone(), Fixture::Fresh, SubstitutionRules::Original)
                    .unwrap();
            assert!(debug.exchange(club, outgoing, incoming).is_err());
            assert_eq!(debug.pause_at_interval().unwrap(), prefix);
            assert!(debug.exchange(other_club, outgoing, incoming).is_err());
            assert!(debug.exchange(club, outgoing, 0).is_err());
            assert_eq!(teams(&debug.0.cpu).unwrap(), prefix["teams"]);

            let applied = debug.exchange(club, outgoing, incoming).unwrap();
            assert_eq!(applied["scene"], scene);
            assert_eq!(applied["teams"][side]["remaining"], 6);
            assert_eq!(applied["teams"][1 - side], prefix["teams"][1 - side]);
            assert_eq!(
                applied["teams"][side]["xi"][(scene - 1) % 11]["live_player"],
                incoming
            );
            assert!(debug.exchange(club, incoming, outgoing).is_err());
            assert_eq!(teams(&debug.0.cpu).unwrap(), applied["teams"]);

            let result = debug.finish();
            let trace = result["ok"]["ticks"].as_array().unwrap();
            assert_eq!(trace[..n], *prefix["history"]["ticks"].as_array().unwrap());
            assert_eq!(trace[n]["after"]["scenes"][scene - 1]["word14"], incoming);
            assert_eq!(result["ok"]["return"], "0AB9:EBE2");
        }
    }

    #[test]
    fn expanded_competitive_caps_each_eligible_bench_independently() {
        let input = fixture(
            include_str!("../../../tests/fixtures/league_preparation/admission.json"),
            include_str!("../../../tests/fixtures/league_watched/incoming.json"),
        );
        let original =
            DebugSession::open(input.clone(), Fixture::League, SubstitutionRules::Original)
                .unwrap();
        let expanded =
            DebugSession::open(input, Fixture::League, SubstitutionRules::Expanded).unwrap();
        let original = original.kickoff().unwrap();
        let expanded = expanded.kickoff().unwrap();
        assert_eq!(original["state"], expanded["state"]);
        for team in expanded["teams"].as_array().unwrap() {
            let bench = team["bench"].as_array().unwrap();
            assert_eq!(bench.len(), 6);
            assert_eq!(
                team["remaining"],
                bench
                    .iter()
                    .filter(|p| p["eligible"] == true)
                    .count()
                    .min(5)
            );
            assert_eq!(team["keeper_bonus"], false);
        }
    }
}
