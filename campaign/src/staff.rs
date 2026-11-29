//! [confirmed:archaeology T52 W049/W050] The one witnessed staff hire: Z Szulc
//! as the club's scout. The bonus posts as Contracts at the week's completion
//! and the staff line moves by 36 - the displayed "cost per game" 516 is not
//! that delta and is not treated as a rule.
use crate::{Campaign, Fixture};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const SCOUT_HIRE_SHA: &str = "f0086e5f3199e045f5aae6f8ba2e2bd23431a4e6b805ad708490ab53908f19ae";
pub const SCOUT_WEEK_SHA: &str = "584750f558052c2500fd70489e7f786b9adbcc89ec0de9db3b93cea78fdb34c4";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub name: String,
    pub country: String,
    pub rating: String,
    pub from_team: String,
    pub to_team: String,
    pub replaces: String,
    pub cost_per_game: u16,
    pub signing_on_fee: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    pub name: String,
    pub answer: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoutHire {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub source_sha256: BTreeMap<String, String>,
    pub candidate: Candidate,
    pub refusals: Vec<Refusal>,
    pub confirmation: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekCash {
    pub before: i32,
    pub gate_receipts: i32,
    pub player_salaries: i32,
    pub staff_salaries: i32,
    pub ground_maintenance: i32,
    pub players_bought: i32,
    pub contracts: i32,
    pub total_in: i32,
    pub total_out: i32,
    pub funds: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoutWeek {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub source_sha256: BTreeMap<String, String>,
    pub cash: WeekCash,
    pub following_fixture: Value,
    pub evidence: String,
}

/// The committed hire: who, on what terms, and whether the week has posted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StaffHire {
    pub name: String,
    pub signing_on_fee: i32,
    pub cost_per_game: u16,
    pub posted: bool,
}

fn pinned<T: for<'de> Deserialize<'de>>(
    raw: &'static [u8],
    digest: &str,
    what: &str,
) -> Result<T, String> {
    if format!("{:x}", Sha256::digest(raw)) != digest {
        return Err(format!("{what} identity differs"));
    }
    serde_json::from_slice(raw).map_err(|e| e.to_string())
}

impl ScoutHire {
    pub fn pinned() -> Result<Self, String> {
        pinned(
            include_bytes!("../fixtures/scout-hire.json"),
            SCOUT_HIRE_SHA,
            "scout hire",
        )
    }
}

impl ScoutWeek {
    pub fn pinned() -> Result<Self, String> {
        pinned(
            include_bytes!("../fixtures/scout-week.json"),
            SCOUT_WEEK_SHA,
            "scout week",
        )
    }

    /// The statement's own arithmetic, and the bonus the hire carries.
    pub fn reconciled(&self) -> Result<(), String> {
        let c = &self.cash;
        let out = c.player_salaries
            + c.staff_salaries
            + c.ground_maintenance
            + c.players_bought
            + c.contracts;
        if out != c.total_out {
            return Err("the hire week's out lines do not sum to the total".into());
        }
        if c.gate_receipts != c.total_in {
            return Err("the hire week's only cash in is the gate".into());
        }
        if c.before + c.total_in - c.total_out != c.funds {
            return Err("the hire week's totals do not reconcile".into());
        }
        Ok(())
    }
}

impl Campaign {
    /// [confirmed:archaeology T52] Record exactly the witnessed scout hire.
    pub fn record_scout_hire(
        &mut self,
        name: &str,
        country: &str,
        rating: &str,
        cost_per_game: u16,
        signing_on_fee: i32,
    ) -> Result<(), String> {
        self.validate()?;
        let receipt = ScoutHire::pinned()?;
        let week = ScoutWeek::pinned()?;
        week.reconciled()?;
        if self.scout.is_some() {
            return Err("the witnessed scout hire is already recorded".into());
        }
        if self.purchase.is_some() {
            return Err(
                "a purchase already modifies this week; the combined case is unwitnessed".into(),
            );
        }
        if name != receipt.candidate.name
            || country != receipt.candidate.country
            || rating != receipt.candidate.rating
            || cost_per_game != receipt.candidate.cost_per_game
            || signing_on_fee != receipt.candidate.signing_on_fee
        {
            return Err("the hire differs from the witnessed candidate".into());
        }
        if self.week_index != 0 || self.cash != week.cash.before {
            return Err("the witnessed hire is the shipped first week".into());
        }
        self.transaction(|next| {
            next.scout = Some(StaffHire {
                name: name.to_owned(),
                signing_on_fee,
                cost_per_game,
                posted: false,
            });
            Ok(())
        })
    }

    /// [confirmed:archaeology T52] The hire week: the same friendly, its
    /// witnessed movement, with the bonus posted once.
    pub(crate) fn complete_scout_week(
        &mut self,
        total_in: i32,
        total_out: i32,
        competition: u8,
        opponent: u16,
        flags: u8,
        name: &str,
    ) -> Result<(), String> {
        let week = ScoutWeek::pinned()?;
        week.reconciled()?;
        match self.scout.as_ref() {
            Some(hire) if hire.posted => return Err("the hire week is already posted".into()),
            Some(_) => {}
            None => return Err("no witnessed scout hire is staged".into()),
        }
        if total_in != week.cash.total_in
            || total_out != week.cash.total_out
            || competition != 1
            || opponent != 176
            || flags != 0
            || name != "Sevilla"
        {
            return Err("the hire week's authenticated movement differs".into());
        }
        let slot = self
            .played_fixture
            .as_ref()
            .ok_or("the friendly result must be recorded before the week completes")?
            .fixture
            .slot
            .checked_add(1)
            .ok_or("fixture slot exhausted")?;
        self.transaction(|next| {
            next.cash = next
                .cash
                .checked_add(total_in)
                .and_then(|v| v.checked_sub(total_out))
                .ok_or("cash overflow")?;
            next.week_index = next
                .week_index
                .checked_add(1)
                .ok_or("week index exhausted")?;
            next.next_fixture = Fixture {
                slot,
                club: next.club.id,
                opponent,
                opponent_name: name.to_owned(),
                competition_code: competition,
                flags,
                venue_code: 0,
                opponent_flags: 0,
            };
            if let Some(hire) = next.scout.as_mut() {
                hire.posted = true;
            }
            Ok(())
        })
    }

    /// The recorded hire's own invariants, re-derived from the pinned fixtures.
    pub(crate) fn validate_staff(&self) -> Result<(), String> {
        let Some(hire) = self.scout.as_ref() else {
            return Ok(());
        };
        let receipt = ScoutHire::pinned()?;
        let week = ScoutWeek::pinned()?;
        week.reconciled()?;
        if hire.name != receipt.candidate.name
            || hire.signing_on_fee != receipt.candidate.signing_on_fee
            || hire.cost_per_game != receipt.candidate.cost_per_game
        {
            return Err("the recorded hire differs from the witnessed candidate".into());
        }
        if self.purchase.is_some() {
            return Err("a hire and a purchase in one campaign are unwitnessed".into());
        }
        if hire.posted {
            if self.week_index < 1 {
                return Err("the posted hire has no week".into());
            }
        } else if self.week_index != 0 || self.cash != week.cash.before {
            return Err("the staged hire is outside the shipped first week".into());
        }
        Ok(())
    }
}
