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

pub struct DebugSession(Session, Option<u16>);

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
        session.cpu.debug_readbacks = Some(Vec::new());
        session.cpu.debug_prompts = Some(Vec::new());
        session.cpu.debug_sample_next = true;
        Ok(Self(session, None))
    }

    pub fn set_start_seed(&mut self, seed: u16) -> Result<(), String> {
        self.setup_stop()?;
        // [derived: prepared_choices/initial_static-r0002] Alternate seeds
        // can reach numeric lookups the captured opening did not read.
        // Fill only unknown cells from the existing static witness.
        let witness: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/prepared_choices/initial_static-r0002.json"
        ))
        .map_err(|error| error.to_string())?;
        let facts: Vec<crate::watched_compiled::action::ByteFact> =
            serde_json::from_value(witness["facts"].clone()).map_err(|error| error.to_string())?;
        let cells = super::support_cells(&facts)?;
        let c = &mut self.0.cpu;
        for (address, value) in cells {
            if !c.known[address] {
                c.e.image[address] = value;
                c.known[address] = true;
            }
        }
        let (offset, segment) = c.far(0, 0xDE84)?;
        c.write(segment, offset, 16, seed)
    }

    pub fn set_unfit_starting_keeper(&mut self, club: u16, player: u16) -> Result<Value, String> {
        self.setup_stop()?;
        if self.1.is_some() || self.0.profile != super::Profile::Fresh {
            return Err(
                "synthetic keeper injury requires a fresh fixture with no existing keeper injury"
                    .into(),
            );
        }
        let c = &mut self.0.cpu;
        let side = club_side(c, club)?;
        let scene = c.peek(0, 0x0D56 + side, 8)? + 1;
        if player == 0
            || c.peek(0, 0xCCEF + 25 * scene + 14, 16)? != player
            || !eligible(c, player)?
        {
            return Err("synthetic injury must name the available starting goalkeeper".into());
        }
        // [derived: F395] The synthetic starting keeper is already injured.
        // Set the condition field without injecting a live event or a draw.
        let (base, segment) = c.far(0, 0xD7BE)?;
        c.write(segment, base.wrapping_add(15 * player + 8), 8, 0)?;
        self.1 = Some(player);
        Ok(json!({"club": club, "player": player, "condition": 0, "source": "synthetic-setup"}))
    }

    pub fn select_reserve(
        &mut self,
        club: u16,
        outgoing: u16,
        incoming: u16,
    ) -> Result<Value, String> {
        self.setup_stop()?;
        let mut trial = self.0.clone();
        let c = &mut trial.cpu;
        let side = club_side(c, club)?;
        let before = teams(c)?;
        let (base, segment) = c.far(0, 0xD7C2)?;
        let roster = base.wrapping_add(62 * (club - 1));
        let end = bench_end(c)?;
        let find_slot = |id, range: std::ops::RangeInclusive<u16>| {
            range
                .into_iter()
                .find(|&slot| id != 0 && c.peek(segment, roster + 2 * (slot - 1), 16) == Ok(id))
        };
        let out_slot =
            find_slot(outgoing, 12..=end).ok_or("outgoing player is outside the match bench")?;
        let in_slot = find_slot(incoming, (end + 1)..=20)
            .ok_or("incoming player is outside the club's remaining reserve places")?;
        if !eligible(c, incoming)? {
            return Err("incoming reserve is unavailable".into());
        }

        // [derived: F335] Change two existing club places at setup. The
        // clubs' first elevens and live records do not move.
        let (p15, p15_segment) = c.far(0, 0xD7BE)?;
        for (slot, id) in [(out_slot, incoming), (in_slot, outgoing)] {
            c.write(segment, roster + 2 * (slot - 1), 16, id)?;
            let strength = c.peek(p15_segment, p15.wrapping_add(15 * id + 6), 8)?;
            c.write(0, 0xD197 + 20 * side + slot, 8, strength)?;
        }
        let competitive = c.peek(0, 0xD6DD, 8)? != 0;
        // [derived: F380/F673/T292] The original competitive counter excludes
        // the additional keeper place. Expanded uses all six eligible places.
        let expanded = competitive && !keeper_bonus(c, side)?;
        let counted_end = end - u16::from(competitive && !expanded);
        let mut count = 0u8;
        for slot in 12..=counted_end {
            count += u8::from(eligible(c, c.peek(segment, roster + 2 * (slot - 1), 16)?)?);
        }
        let remaining = if expanded {
            expanded_allowance(count, true)
        } else {
            count
        };
        c.write(0, 0xD6E0 + side, 8, u16::from(remaining))?;
        let after = teams(c)?;
        if after[(1 - side) as usize] != before[(1 - side) as usize]
            || after[side as usize]["xi"] != before[side as usize]["xi"]
        {
            return Err("reserve selection moved a starting lineup or the other club".into());
        }
        self.0 = trial;
        Ok(
            json!({"club": club, "outgoing": outgoing, "incoming": incoming,
            "slot": out_slot, "remaining": remaining, "teams": after}),
        )
    }

    pub fn select_starter(
        &mut self,
        club: u16,
        outgoing: u16,
        incoming: u16,
    ) -> Result<Value, String> {
        self.setup_stop()?;
        let mut trial = self.0.clone();
        let c = &mut trial.cpu;
        let side = club_side(c, club)?;
        let before = teams(c)?;
        let team = &before[side as usize];
        let out_slot = team["xi"]
            .as_array()
            .unwrap()
            .iter()
            .position(|row| row["selection"]["id"] == outgoing && row["live_player"] == outgoing)
            .ok_or("outgoing player is not in this club's XI")? as u16
            + 1;
        let in_slot = team["bench"]
            .as_array()
            .unwrap()
            .iter()
            .position(|row| row["id"] == incoming && row["eligible"] == true)
            .ok_or("incoming player is outside the eligible bench")? as u16
            + 12;
        let injury_cover = self.1 == Some(outgoing) && !eligible(c, outgoing)?;
        if !injury_cover && !eligible(c, outgoing)? {
            return Err("setup starter choice requires both players to be available".into());
        }
        let role = team["xi"][(out_slot - 1) as usize]["selection"]["role"]
            .as_u64()
            .unwrap() as u16;
        let reserve = &team["bench"][(in_slot - 12) as usize];
        if (role == 0) != (reserve["club_role"] == 0) {
            return Err(
                "setup starter choice requires corresponding goalkeeper or outfield cover".into(),
            );
        }
        // [derived: F324/F335] Retain the selected slot's role when the
        // script chooses its occupant. The native scene rebuild reads it.
        let (p8, p8_segment) = c.far(0, 0xD7BA)?;
        c.write(p8_segment, p8.wrapping_add(8 * incoming + 6), 8, role)?;
        let (base, segment) = c.far(0, 0xD7C2)?;
        let roster = base.wrapping_add(62 * (club - 1));
        c.write(segment, roster + 2 * (out_slot - 1), 16, incoming)?;
        c.write(segment, roster + 2 * (in_slot - 1), 16, outgoing)?;
        if injury_cover {
            // Moving the unavailable goalkeeper to the friendly bench
            // removes one fit reserve. No live substitution has taken place.
            let reserves = c.peek(0, 0xD6E0 + side, 8)?;
            c.write(
                0,
                0xD6E0 + side,
                8,
                reserves.checked_sub(1).ok_or("no setup reserve")?,
            )?;
        }
        let (p15, p15_segment) = c.far(0, 0xD7BE)?;
        for (slot, id) in [(out_slot, incoming), (in_slot, outgoing)] {
            let at = p15.wrapping_add(15 * id + 6);
            let flags = c.peek(p15_segment, at, 8)?;
            c.write(0, 0xD197 + 20 * side + slot, 8, flags)?;
        }
        let scene = c.peek(0, 0x0D56 + side, 8)? + out_slot;
        let record = 0xCCEF + 25 * scene;
        // [derived: F335/F373] Swap the selected club words, then let the
        // engine build the new scene from the selected player at 8663.
        c.push(scene)?;
        c.push(0)?;
        c.push(record)?;
        c.push(c.r[9])?;
        c.invoke(
            action_graph::p_0ab9_8663,
            false,
            0x0AB9,
            0x8663,
            self.0.cpu.pc.1,
        )
        .map_err(|error| format!("{error}; pc={:?}; missing={:?}", c.pc, c.missing.get()))?;
        let old = &self.0.cpu;
        if c.r[4] != old.r[4]
            || c.call_chain() != old.call_chain()
            || c.draws != old.draws
            || c.peek(0, record + 14, 16)? != incoming
        {
            return Err("setup did not confirm the requested starter without advancing".into());
        }
        c.pc = old.pc;
        c.r = old.r;
        c.upper = old.upper;
        (c.cf, c.z, c.sf, c.of, c.pf, c.df) = (old.cf, old.z, old.sf, old.of, old.pf, old.df);
        let after = teams(c)?;
        if after[(1 - side) as usize] != before[(1 - side) as usize]
            || after[side as usize]["remaining"].as_u64().unwrap() + u64::from(injury_cover)
                != team["remaining"].as_u64().unwrap()
        {
            return Err("setup changed the other club or spent a substitution".into());
        }
        trial.validate_abi()?;
        self.0 = trial;
        if injury_cover {
            self.1 = None;
        }
        Ok(
            json!({"club": club, "outgoing": outgoing, "incoming": incoming,
            "scene": scene, "teams": after}),
        )
    }

    pub fn set_starting_role(&mut self, club: u16, player: u16, role: u8) -> Result<Value, String> {
        self.setup_stop()?;
        if !(1..=13).contains(&role) {
            return Err("a starting outfield role is between 1 and 13".into());
        }
        let current = &self.0.cpu;
        let side = club_side(current, club)?;
        let before = teams(current)?;
        let lineup = before[side as usize]["xi"].as_array().unwrap();
        let entry = lineup
            .iter()
            .find(|row| {
                row["selection"]["id"] == player
                    && row["live_player"] == player
                    && row["selection"]["eligible"] == true
            })
            .ok_or("role change requires an available starter on the selected club")?;
        if entry["selection"]["club_role"] == 0 || entry["selection"]["role"] == 0 {
            return Err("a goalkeeper cannot move to an outfield role".into());
        }
        let original = entry["selection"]["role"].as_u64().unwrap();
        if original != u64::from(role)
            && lineup
                .iter()
                .filter(|row| row["selection"]["role"] == role)
                .count()
                >= 3
        {
            return Err("the native lineup rule allows at most three in an outfield role".into());
        }

        // [confirmed: F324/F457] The position editor writes the player's
        // current role. Rebuild the live lineup through the native sorter.
        let mut trial = self.0.clone();
        let c = &mut trial.cpu;
        let (p8, segment) = c.far(0, 0xD7BA)?;
        c.write(segment, p8.wrapping_add(8 * player + 6), 8, u16::from(role))?;
        run_formation_call(current, c, action_graph::p_0ab9_164f, 0x164F)?;
        let after = teams(c)?;
        if selection_without_marking(&after[(1 - side) as usize])
            != selection_without_marking(&before[(1 - side) as usize])
        {
            return Err("role change affected the opposing selection".into());
        }
        let confirmed = after[side as usize]["xi"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["live_player"] == player && row["selection"]["role"] == role)
            .ok_or("native lineup did not confirm the requested live role")?;
        let scene = confirmed["scene"].clone();
        trial.validate_abi()?;
        self.0 = trial;
        Ok(
            json!({"club": club, "player": player, "before": original, "effective": role,
            "scene": scene, "teams": after}),
        )
    }

    pub fn set_marking(
        &mut self,
        club: u16,
        player: u16,
        target: Option<u16>,
    ) -> Result<Value, String> {
        self.tactical_stop()?;
        let current = &self.0.cpu;
        let side = club_side(current, club)?;
        let before = teams(current)?;
        let marker = live_starter(&before[side as usize], player)?;
        if marker["selection"]["role"].as_u64().unwrap() < 2 {
            return Err("this role has no individual marking target".into());
        }
        if let Some(target) = target.filter(|&target| target != 0) {
            let other = live_starter(&before[(1 - side) as usize], target)?;
            if other["selection"]["role"] == 0 {
                return Err("the opposing goalkeeper is not an allowed marking target".into());
            }
        }
        // [confirmed: F283/F382] B0F5 sets the explicit marking flag and
        // scene target, then updates the team's role pairing through 10B9.
        let mut trial = self.0.clone();
        let c = &mut trial.cpu;
        let (p15, segment) = c.far(0, 0xD7BE)?;
        let status_at = p15.wrapping_add(15 * player + 11);
        let status = c.peek(segment, status_at, 8)?;
        c.write(
            segment,
            status_at,
            8,
            (status & !0x40) | if target.is_some() { 0x40 } else { 0 },
        )?;
        let scene = marker["scene"].as_u64().unwrap() as u16;
        c.write(0, 0xCCEF + 25 * scene + 20, 16, target.unwrap_or(0))?;
        run_formation_call(current, c, action_graph::p_0ab9_10b9, 0x10B9)?;
        let after = teams(c)?;
        let confirmed = live_starter(&after[side as usize], player)?;
        if target.is_some_and(|id| confirmed["marking_target"] != id) {
            return Err("native marking assignment did not confirm the requested player".into());
        }
        let effective = confirmed["marking_target"].clone();
        self.0 = trial;
        Ok(
            json!({"club": club, "player": player, "target": target, "effective": effective,
            "teams": after}),
        )
    }

    pub fn set_team_instruction(
        &mut self,
        club: u16,
        item: u8,
        enabled: bool,
    ) -> Result<Value, String> {
        self.tactical_stop()?;
        if !(1..=8).contains(&item) {
            return Err("unsupported team instruction row".into());
        }
        let current = &self.0.cpu;
        club_side(current, club)?;
        let (base, segment) = current.far(0, 0xD7C2)?;
        let at = base.wrapping_add(62 * (club - 1) + 57);
        let before = current.peek(segment, at, 8)?;
        let bit = 1u16 << (item - 1);
        let value = (before & !bit) | (u16::from(enabled) * bit);
        // [confirmed: F230/F550] Team instruction rows are bits of club+57.
        if item == 8 {
            // [confirmed: F647] The team marking row immediately updates
            // the task of pairing players through the native role assignment.
            let mut trial = self.0.clone();
            let c = &mut trial.cpu;
            c.write(segment, at, 8, value)?;
            run_formation_call(current, c, action_graph::p_0ab9_10b9, 0x10B9)?;
            let after = teams(c)?;
            let effective = c.peek(segment, at, 8)?;
            self.0 = trial;
            return Ok(json!({"club": club, "item": item, "enabled": enabled,
                "before": before, "effective": effective, "teams": after}));
        }
        self.0.cpu.write(segment, at, 8, value)?;
        Ok(json!({"club": club, "item": item, "enabled": enabled,
            "before": before, "effective": self.0.cpu.peek(segment, at, 8)?}))
    }

    fn tactical_stop(&self) -> Result<(), String> {
        if self.0.interval {
            self.0.interval_observation().map(|_| ())
        } else {
            self.setup_stop()
        }
    }

    pub fn set_player_instruction(
        &mut self,
        club: u16,
        player: u16,
        item: u8,
        value: Option<bool>,
    ) -> Result<Value, String> {
        self.tactical_stop()?;
        if !(1..=4).contains(&item) {
            return Err("unsupported individual instruction row".into());
        }
        let c = &mut self.0.cpu;
        let side = club_side(c, club)?;
        let team = teams(c)?;
        live_starter(&team[side as usize], player)?;
        let (base, segment) = c.far(0, 0xD7BE)?;
        let at = base.wrapping_add(15 * player + 10);
        let before = c.peek(segment, at, 8)?;
        let bit = 1u16 << (item - 1);
        let own = bit << 4;
        let team_bit = team[side as usize]["team_instructions"].as_u64().unwrap() as u16 & bit;
        // [confirmed: F333] A row may follow its team, or be explicitly on or off.
        let desired = match value {
            Some(on) => own | u16::from(on) * bit,
            None => team_bit,
        };
        c.write(segment, at, 8, (before & !(bit | own)) | desired)?;
        Ok(
            json!({"club": club, "player": player, "item": item, "value": value,
            "before": before, "effective": c.peek(segment, at, 8)?, "teams": teams(c)?}),
        )
    }

    fn setup_stop(&self) -> Result<(), String> {
        if self.0.failed || self.0.finished || self.0.interval || self.0.cpu.watch_tick != 0 {
            return Err("setup is available only before the first live tick".into());
        }
        Ok(())
    }

    pub fn kickoff(&self) -> Result<Value, String> {
        self.setup_stop()?;
        Ok(json!({"state": self.0.snapshot()?, "teams": teams(&self.0.cpu)?}))
    }

    pub fn pause_at_interval(&mut self) -> Result<Value, String> {
        if self.1.is_some() {
            return Err("the injured starting keeper must be replaced before kickoff".into());
        }
        self.0.pause_at_interval()?;
        self.0.cpu.debug_sample_next = true;
        Ok(
            json!({"history": self.0.interval_history()?, "teams": teams(&self.0.cpu)?,
            "first_live": self.0.cpu.debug_readbacks.as_ref().and_then(|v| v.first())}),
        )
    }

    pub fn queue_notice_exchange(
        &mut self,
        club: u16,
        tick: usize,
        outgoing: u16,
        incoming: u16,
    ) -> Result<(), String> {
        self.setup_stop()?;
        let c = &mut self.0.cpu;
        club_side(c, club)?;
        if tick == 0 || tick > 10_000 || outgoing == 0 || incoming == 0 || outgoing == incoming {
            return Err("invalid notice exchange".into());
        }
        if c.debug_notice_exchanges
            .iter()
            .any(|e| e.club == club && e.tick == tick)
        {
            return Err("notice already has a queued exchange for this club and tick".into());
        }
        c.debug_notice_exchanges.push(NoticeExchange {
            club,
            tick,
            outgoing,
            incoming,
        });
        Ok(())
    }

    pub fn queue_keeper_injury(
        &mut self,
        club: u16,
        tick: usize,
        player: u16,
    ) -> Result<(), String> {
        self.setup_stop()?;
        let c = &mut self.0.cpu;
        club_side(c, club)?;
        if tick == 0 || tick > 10_000 || player == 0 || c.debug_keeper_injury.is_some() {
            return Err("invalid synthetic keeper injury".into());
        }
        c.debug_keeper_injury = Some(KeeperInjury { club, tick, player });
        Ok(())
    }

    pub fn exchange(&mut self, club: u16, outgoing: u16, incoming: u16) -> Result<Value, String> {
        self.0.interval_observation()?;
        let (cpu, applied) = trial_exchange(&self.0.cpu, club, outgoing, incoming)?;
        let prior = std::mem::replace(&mut self.0.cpu, cpu);
        if let Err(error) = self.0.interval_observation() {
            self.0.cpu = prior;
            return Err(error);
        }
        Ok(applied)
    }

    pub fn finish(&mut self) -> Value {
        if self.1.is_some() {
            return json!({"error": {"message": "the injured starting keeper must be replaced before kickoff"}});
        }
        match self.0.finish() {
            Ok(ok) => json!({"ok": ok, "readbacks": self.0.cpu.debug_readbacks,
                "final_teams": teams(&self.0.cpu).ok(), "prompts": self.0.cpu.debug_prompts,
                "statistics": statistics(&self.0.cpu).ok(),
                "notice_actions": self.0.cpu.debug_notice_receipts,
                "unreached_notices": self.0.cpu.debug_notice_exchanges,
                "synthetic_keeper_injury": self.0.cpu.debug_applied_injury,
                "unreached_keeper_injury": self.0.cpu.debug_keeper_injury}),
            Err(error) => {
                json!({"error": error, "notice_actions": self.0.cpu.debug_notice_receipts,
                    "stopped_teams": teams(&self.0.cpu).ok(),
                    "stopped_draws": self.0.cpu.draws.len(),
                    "synthetic_keeper_injury": self.0.cpu.debug_applied_injury})
            }
        }
    }
}

#[derive(Clone, serde::Serialize)]
pub(in crate::watched_compiled) struct NoticeExchange {
    club: u16,
    tick: usize,
    outgoing: u16,
    incoming: u16,
}

#[derive(Clone, Copy, serde::Serialize)]
pub(in crate::watched_compiled) struct KeeperInjury {
    club: u16,
    tick: usize,
    player: u16,
}

// [designed: #632] A synthetic interruption of an already-pending native
// stoppage. Only keeper fitness changes. 6B2F still determines the prompt.
pub(in crate::watched_compiled) fn apply_keeper_injury(
    c: &mut Cpu,
    keeper: u16,
) -> Result<(), String> {
    let Some(injury) = c.debug_keeper_injury else {
        return Ok(());
    };
    if keeper != injury.player
        || c.watch_tick != injury.tick
        || c.watch_pending.is_none()
        || c.peek(0, 0xD6E2, 8)? == 0
    {
        return Ok(());
    }
    let side = club_side(c, injury.club)?;
    let scene = c.peek(0, 0x0D56 + side, 8)? + 1;
    if c.peek(0, 0xCCEF + 25 * scene + 14, 16)? != injury.player || !eligible(c, injury.player)? {
        return Err("synthetic injury did not find the available current goalkeeper".into());
    }
    let (base, segment) = c.far(0, 0xD7BE)?;
    c.write(segment, base.wrapping_add(15 * injury.player + 8), 8, 0)?;
    c.debug_keeper_injury = None;
    c.debug_applied_injury = Some(injury);
    Ok(())
}

// [confirmed: F636 §1] 6A7A returns to the native offer decision at 6BB7.
// A queued choice is scoped to the offering club and the exact native tick.
pub(in crate::watched_compiled) fn apply_notice(
    current: &mut Cpu,
    side: u16,
    forced: bool,
) -> Result<(), String> {
    if side > 1 || current.watch_pending.is_none() {
        return Err("notice outside the native live match stop".into());
    }
    let club = current.peek(0, 0xD6E4 + 2 * side, 16)?;
    let observed = json!({"club": club, "tick": current.watch_tick, "forced": forced,
        "clock": [current.peek(0, 0xD0B2, 16)?, current.peek(0, 0xD0AE, 16)?],
        "score": [current.peek(0, 0xD0C4, 8)?, current.peek(0, 0xD0C5, 8)?],
        "draws": current.draws.len(), "events": current.events.len(), "teams": teams(current)?});
    let Some(index) = current
        .debug_notice_exchanges
        .iter()
        .position(|e| e.club == club && e.tick == current.watch_tick)
    else {
        let status = if forced { "required" } else { "hold" };
        current
            .debug_notice_receipts
            .push(json!({"observed": observed, "decision": {"status": status}}));
        return if forced {
            Err("forced goalkeeper replacement requires a legal notice action".into())
        } else {
            Ok(())
        };
    };
    let choice = current.debug_notice_exchanges.remove(index);
    let expected_outgoing = if forced {
        let scene = current.peek(0, 0x0D56 + side, 8)? + 1;
        Some(current.peek(0, 0xCCEF + 25 * scene + 14, 16)?)
    } else {
        None
    };
    let outcome = if expected_outgoing.is_some_and(|id| id != choice.outgoing) {
        Err("the forced notice requires the unavailable keeper".into())
    } else {
        trial_exchange(current, club, choice.outgoing, choice.incoming)
    };
    let decision = match outcome {
        Ok((mut trial, applied)) => {
            // [derived: F636 §1, C866] The native team-screen transaction
            // clears the offer after a completed exchange.
            trial.write(0, 0xD6E2, 8, 0)?;
            trial.debug_sample_next = true;
            *current = trial;
            json!({"status": "accepted", "effective": applied})
        }
        Err(reason) => json!({"status": "rejected", "reason": reason}),
    };
    let rejected = decision["status"] == "rejected";
    current
        .debug_notice_receipts
        .push(json!({"request": choice, "observed": observed, "decision": decision}));
    if forced && rejected {
        return Err("forced goalkeeper replacement rejected".into());
    }
    Ok(())
}

fn trial_exchange(
    current: &Cpu,
    club: u16,
    outgoing: u16,
    incoming: u16,
) -> Result<(Cpu, Value), String> {
    // Execute on a trial so a refusal or a missing native dependency does
    // not spend the stop, alter the trace, or leave partially swapped rows.
    let mut trial = current.clone();
    let c = &mut trial;
    let before = teams(c)?;
    let side = club_side(c, club)?;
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
        return Err("manual exchanges require corresponding goalkeeper or outfield cover".into());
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
    if c.r[4] != current.r[4] || c.call_chain() != current.call_chain() {
        return Err("native exchange did not return to the retained stack".into());
    }
    c.r = current.r;
    c.upper = current.upper;
    (c.cf, c.z, c.sf, c.of, c.pf, c.df) = (
        current.cf, current.z, current.sf, current.of, current.pf, current.df,
    );
    if c.watch_tick != current.watch_tick || c.draws != current.draws {
        return Err("native exchange advanced the stop or random position".into());
    }
    let occupant = c.peek(0, record + 14, 16)?;
    if occupant != incoming {
        return Err(format!(
            "native scene {scene} contains {occupant} after exchange, expected {incoming}"
        ));
    }
    if c.peek(p15_segment, status_at(outgoing), 8)? & 4 == 0 {
        return Err("native exchange did not mark the outgoing player as substituted".into());
    }
    if c.peek(0, 0xD6E0 + side, 8)? != reserves - u16::from(!bonus)
        || (bonus && keeper_bonus(c, side)?)
    {
        return Err("native exchange did not charge the expected allowance".into());
    }
    let after = teams(c)?;
    if selection_without_marking(&after[(1 - side) as usize])
        != selection_without_marking(&before[(1 - side) as usize])
    {
        return Err("native exchange changed the other team's state".into());
    }
    Ok((
        trial,
        json!({"club": club, "outgoing": outgoing, "incoming": incoming,
        "scene": scene, "teams": after}),
    ))
}

fn live_starter(team: &Value, id: u16) -> Result<&Value, String> {
    team["xi"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            id != 0
                && row["selection"]["id"] == id
                && row["live_player"] == id
                && row["selection"]["eligible"] == true
        })
        .ok_or_else(|| "the player is outside the club's available live XI".into())
}

fn run_formation_call(
    current: &Cpu,
    trial: &mut Cpu,
    routine: crate::watched_compiled::compiled::Proc,
    address: u16,
) -> Result<(), String> {
    trial
        .invoke(routine, false, 0x0AB9, address, current.pc.1)
        .map_err(|error| {
            format!(
                "{error}; pc={:?}; missing={:?}",
                trial.pc,
                trial.missing.get()
            )
        })?;
    if trial.r[4] != current.r[4]
        || trial.call_chain() != current.call_chain()
        || trial.watch_tick != current.watch_tick
        || trial.draws != current.draws
    {
        return Err("native lineup update did not preserve the owned frame".into());
    }
    trial.pc = current.pc;
    trial.r = current.r;
    trial.upper = current.upper;
    (trial.cf, trial.z, trial.sf, trial.of, trial.pf, trial.df) = (
        current.cf, current.z, current.sf, current.of, current.pf, current.df,
    );
    Ok(())
}

fn statistics(c: &Cpu) -> Result<Value, String> {
    // [confirmed: F383/F635 §4] The official statistics board's shots and
    // on-target columns, indexed by the same native side as the goal cells.
    let mut rows = Vec::new();
    for side in 0..2 {
        rows.push(json!({"club": c.peek(0, 0xD6E4 + 2 * side, 16)?,
            "attempts": c.peek(0, 0xD0D5 + 10 * side, 8)?,
            "on_target": c.peek(0, 0xD0D6 + 10 * side, 8)?}));
    }
    Ok(json!(rows))
}

fn club_side(c: &Cpu, club: u16) -> Result<u16, String> {
    for side in 0..2 {
        if c.peek(0, 0xD6E4 + 2 * side, 16)? == club {
            return Ok(side);
        }
    }
    Err("club is not in this match".into())
}

fn selection_without_marking(team: &Value) -> Value {
    let mut selection = team.clone();
    for player in selection["xi"].as_array_mut().unwrap() {
        player.as_object_mut().unwrap().remove("marking_target");
    }
    selection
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

pub(in crate::watched_compiled) fn teams(c: &Cpu) -> Result<Value, String> {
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
                    "marking_target": c.peek(0, 0xCCEF + 25 * scene + 20, 16)?,
                    "selection": player}));
            } else {
                bench.push(player);
            }
        }
        teams.push(json!({"club": club, "xi": xi, "bench": bench,
            "team_instructions": c.peek(club_segment, roster + 57, 8)?,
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
            assert_eq!(
                selection_without_marking(&applied["teams"][1 - side]),
                selection_without_marking(&prefix["teams"][1 - side])
            );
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
    fn both_clubs_can_prepare_a_same_role_starter_and_independent_instructions() {
        let mut debug =
            DebugSession::open(friendly(), Fixture::Fresh, SubstitutionRules::Original).unwrap();
        let initial = debug.kickoff().unwrap();
        assert!(debug.select_starter(17, 323, 2592).is_err());
        assert_eq!(debug.kickoff().unwrap(), initial);
        for (club, player, entry, scene) in [(130, 2582, 2592, 2), (17, 323, 335, 14)] {
            let swap = debug.select_starter(club, player, entry).unwrap();
            assert_eq!(swap["scene"], scene);
            let plan = debug.set_team_instruction(club, 2, false).unwrap();
            assert_eq!(plan["enabled"], false);
            let plan = debug
                .set_player_instruction(club, entry, 2, Some(true))
                .unwrap();
            assert_eq!(plan["effective"].as_u64().unwrap() & 0x22, 0x22);
        }
        let setup = debug.kickoff().unwrap();
        assert_eq!(setup["state"]["scenes"][1]["word14"], 2592);
        assert_eq!(setup["state"]["scenes"][13]["word14"], 335);
        assert_eq!(setup["state"]["seed"], initial["state"]["seed"]);
        for team in setup["teams"].as_array().unwrap() {
            assert_eq!(team["remaining"], 7);
        }
    }

    #[test]
    fn both_clubs_prepare_roles_and_native_marking() {
        let mut debug =
            DebugSession::open(friendly(), Fixture::Fresh, SubstitutionRules::Original).unwrap();
        let initial = debug.kickoff().unwrap();
        assert!(debug.set_starting_role(17, 2582, 1).is_err());
        assert!(debug.set_starting_role(130, 2581, 2).is_err());
        assert!(debug.set_marking(130, 2584, Some(2585)).is_err());
        assert_eq!(debug.kickoff().unwrap(), initial);
        assert_eq!(
            debug.set_starting_role(130, 2582, 1).unwrap()["effective"],
            1
        );
        assert_eq!(debug.set_starting_role(17, 323, 5).unwrap()["effective"], 5);
        assert_eq!(
            debug.set_marking(130, 2584, Some(325)).unwrap()["effective"],
            325
        );
        assert_eq!(
            debug.set_marking(17, 324, Some(2585)).unwrap()["effective"],
            2585
        );
        let picked = debug.select_starter(130, 2585, 2594).unwrap();
        let club = &picked["teams"][1];
        assert_eq!(live_starter(club, 2594).unwrap()["selection"]["role"], 4);
        assert_eq!(club["remaining"], 7);
    }

    #[test]
    fn synthetic_starting_keeper_injury_requires_eligible_cover() {
        let mut debug =
            DebugSession::open(friendly(), Fixture::Fresh, SubstitutionRules::Original).unwrap();
        assert!(debug.set_unfit_starting_keeper(17, 2581).is_err());
        debug.set_unfit_starting_keeper(130, 2581).unwrap();
        assert!(debug.pause_at_interval().is_err());
        assert!(debug.select_starter(130, 2581, 2592).is_err());
        let reply = debug.select_starter(130, 2581, 2598).unwrap();
        let blackburn = &reply["teams"][1];
        assert_eq!(blackburn["xi"][0]["live_player"], 2598);
        assert_eq!(blackburn["remaining"], 6);
        assert!(blackburn["bench"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == 2581 && p["fitness"] == 0 && p["eligible"] == false));
        assert!(debug.kickoff().is_ok());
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
        let mut debug = expanded;
        let expanded = debug.kickoff().unwrap();
        assert!(debug.select_reserve(122, 2437, 2598).is_err());
        let change = debug.select_reserve(122, 2437, 2431).unwrap();
        assert_eq!(change["slot"], 17);
        assert_eq!(change["remaining"], 5);
        assert_eq!(change["teams"][1]["bench"][5]["id"], 2431);
        assert_eq!(change["teams"][1]["xi"], expanded["teams"][1]["xi"]);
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
