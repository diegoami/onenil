//! [confirmed:archaeology T125/T126] The one witnessed transfer purchase.
//!
//! The purchase posts at the week's completion, never at the contract: the
//! statement's **Players bought** row is the fee, **Contracts** is the
//! signing-on fee, and the player's wage enters **Player salaries**. The
//! player's identity is the original's own record (save id 2118), and the
//! club's roster slot 18 is the one the original filled.
use crate::{Campaign, Fixture, Player};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const PURCHASED_PLAYER_SHA: &str =
    "9efd395f1bb79faa89975674261b231cf5f705d19641010f3e8746475cbf5dd3";
pub const PURCHASE_WEEK_SHA: &str =
    "c5190c6a1306d00fd0cc70181e70d695b0d1950ce54d6eb3d251458c9e506be8";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub fee: i32,
    pub signing_on_fee: i32,
    pub length: u8,
    pub wage: u16,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PurchasedPlayer {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub source_sha256: BTreeMap<String, String>,
    pub player: Player,
    pub contract: Contract,
    pub from_club: u16,
    pub to_club: u16,
    pub roster_slot: usize,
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
pub struct PurchaseWeek {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub source_sha256: BTreeMap<String, String>,
    pub cash: WeekCash,
    pub following_fixture: Value,
    pub evidence: String,
}

/// The committed purchase: the terms and whether its week has posted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Purchase {
    pub player_id: u16,
    pub fee: i32,
    pub signing_on_fee: i32,
    pub length: u8,
    pub wage: u16,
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

impl PurchasedPlayer {
    pub fn pinned() -> Result<Self, String> {
        pinned(
            include_bytes!("../fixtures/purchased-player.json"),
            PURCHASED_PLAYER_SHA,
            "purchased player",
        )
    }
}

impl PurchaseWeek {
    pub fn pinned() -> Result<Self, String> {
        pinned(
            include_bytes!("../fixtures/purchase-week.json"),
            PURCHASE_WEEK_SHA,
            "purchase week",
        )
    }
}

impl PurchaseWeek {
    /// The four witnessed out lines sum to the total, and the before/funds
    /// pair is the week's movement: a fixture that stops adding up is refused
    /// before any transaction reads it.
    pub fn reconciled(&self) -> Result<(), String> {
        let c = &self.cash;
        let out = c.player_salaries
            + c.staff_salaries
            + c.ground_maintenance
            + c.players_bought
            + c.contracts;
        if out != c.total_out {
            return Err("the purchase week's out lines do not sum to the total".into());
        }
        if c.gate_receipts != c.total_in {
            return Err("the purchase week's only cash in is the gate".into());
        }
        if c.before + c.total_in - c.total_out != c.funds {
            return Err("the purchase week's totals do not reconcile".into());
        }
        Ok(())
    }
}

impl Campaign {
    /// [confirmed:archaeology T125/T126] Record exactly the witnessed
    /// purchase. Anything else - another player, price, contract or slot,
    /// a second purchase, or a state the original's capture does not have -
    /// refuses before any state change.
    pub fn record_purchase(
        &mut self,
        player: &Player,
        fee: i32,
        signing_on_fee: i32,
        length: u8,
        wage: u16,
    ) -> Result<(), String> {
        self.validate()?;
        let receipt = PurchasedPlayer::pinned()?;
        let week = PurchaseWeek::pinned()?;
        week.reconciled()?;
        if self.purchase.is_some() {
            return Err("the witnessed purchase is already recorded".into());
        }
        if self.scout.is_some() {
            return Err(
                "a scout hire already modifies this week; the combined case is unwitnessed".into(),
            );
        }
        if player != &receipt.player
            || fee != receipt.contract.fee
            || signing_on_fee != receipt.contract.signing_on_fee
            || length != receipt.contract.length
            || wage != receipt.contract.wage
        {
            return Err("the purchase differs from the witnessed contract".into());
        }
        if self.club.id != receipt.to_club {
            return Err("the purchase's club is not the managed club".into());
        }
        if self.week_index != 0 || self.cash != week.cash.before {
            return Err("the witnessed purchase is the shipped first week".into());
        }
        if self.players.iter().any(|p| p.id == receipt.player.id) {
            return Err("the purchased player is already in the squad".into());
        }
        let slot = receipt.roster_slot;
        if slot >= self.club.first_team.len() || self.club.first_team[slot].is_some() {
            return Err("the witnessed roster slot is occupied".into());
        }
        let row = receipt.player.clone();
        let id = row.id;
        self.transaction(|next| {
            next.club.first_team[slot] = Some(id);
            next.players.push(row.clone());
            next.players.sort_by_key(|p| p.id);
            next.purchase = Some(Purchase {
                player_id: id,
                fee,
                signing_on_fee,
                length,
                wage,
                posted: false,
            });
            Ok(())
        })
    }

    /// [confirmed:archaeology T125] The purchase week's completion: the same
    /// friendly, its witnessed movement, with the charge posted once.
    pub(crate) fn complete_purchase_week(
        &mut self,
        total_in: i32,
        total_out: i32,
        competition: u8,
        opponent: u16,
        flags: u8,
        name: &str,
    ) -> Result<(), String> {
        let week = PurchaseWeek::pinned()?;
        week.reconciled()?;
        let staged = match self.purchase.as_ref() {
            Some(purchase) if purchase.posted => {
                return Err("the purchase week is already posted".into())
            }
            Some(_) => true,
            None => false,
        };
        if !staged {
            return Err("no witnessed purchase is staged".into());
        }
        if total_in != week.cash.total_in
            || total_out != week.cash.total_out
            || competition != 1
            || opponent != 176
            || flags != 0
            || name != "Sevilla"
        {
            return Err("the purchase week's authenticated movement differs".into());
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
            if let Some(purchase) = next.purchase.as_mut() {
                purchase.posted = true;
            }
            Ok(())
        })
    }

    /// The recorded purchase's own invariants, re-derived from the pinned
    /// fixtures: the row, the roster slot, the week it can still post in.
    pub(crate) fn validate_purchase(&self) -> Result<(), String> {
        let Some(purchase) = self.purchase.as_ref() else {
            return Ok(());
        };
        let receipt = PurchasedPlayer::pinned()?;
        let week = PurchaseWeek::pinned()?;
        week.reconciled()?;
        if purchase.player_id != receipt.player.id
            || purchase.fee != receipt.contract.fee
            || purchase.signing_on_fee != receipt.contract.signing_on_fee
            || purchase.length != receipt.contract.length
            || purchase.wage != receipt.contract.wage
        {
            return Err("the recorded purchase differs from the witnessed contract".into());
        }
        if self.club.first_team[receipt.roster_slot] != Some(purchase.player_id) {
            return Err("the purchased player is not in the witnessed roster slot".into());
        }
        let row = self
            .players
            .iter()
            .find(|p| p.id == purchase.player_id)
            .ok_or("the purchased player's record is missing")?;
        if row != &receipt.player {
            return Err("the purchased player's record differs".into());
        }
        if purchase.posted {
            if self.week_index < 1 {
                return Err("the posted purchase has no week".into());
            }
        } else if self.week_index != 0 || self.cash != week.cash.before {
            return Err("the staged purchase is outside the shipped first week".into());
        }
        if self.players.len() != crate::Campaign::source_player_ids()?.len() + 1 {
            return Err("the squad carries entries beyond the source and the purchase".into());
        }
        Ok(())
    }
}
