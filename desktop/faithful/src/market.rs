//! [confirmed:archaeology T50] The witnessed transfer market viewport and its
//! one recorded player. The screenshot lists twenty names; only Gould's terms
//! are recorded, so only his row can be bid on, and the other league tabs are
//! refused rather than invented.
use onenil_campaign::Player;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const VIEWPORT_SHA: &str = "89370df41df166c7a979e0a75e5544dc6dbb8767d0220712498320374328b4b6";
pub const DOMESTIC_SHA: &str = "1ca2a3e0e9e76faa8ebc448610def41b70c3595c446c7c6db879b69b7d79e737";
pub const FOREIGN_SHA: &str = "258f5e23e9b5feaab64c0ecce328d3b85e1fe01e68b52d7e82bb691ebb33b4c4";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub name: String,
    pub letter: String,
    #[serde(default)]
    pub player_id: Option<u16>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Details {
    pub player_id: u16,
    pub name: String,
    pub age: u8,
    pub team: String,
    pub position: String,
    pub country: String,
    pub height: String,
    pub wage: u16,
    pub value: i32,
    pub games_remaining: u16,
    pub contract_status: String,
    pub club_games: u16,
    pub club_goals: u16,
    pub club_average: String,
    pub rating: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    pub start: i64,
    pub accepted: i64,
    pub refused: i64,
    pub step: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractTerms {
    pub length: u8,
    pub wage: u16,
    pub internationals: bool,
    pub signing_on_fee: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Viewport {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub source_sha256: BTreeMap<String, String>,
    pub tab: String,
    pub rows: Vec<Row>,
    pub details: Details,
    pub offer: Offer,
    pub contract: ContractTerms,
    pub player: Player,
    pub evidence: String,
}

impl Viewport {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/market-viewport.json");
        if format!("{:x}", Sha256::digest(raw)) != VIEWPORT_SHA {
            return Err("market viewport identity differs".into());
        }
        let viewport: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if viewport.player.id != viewport.details.player_id {
            return Err("the market's player and details disagree".into());
        }
        Ok(viewport)
    }
}

/// [confirmed:archaeology T137, F131] The whole FOREIGN list: 94 rows, walked
/// one Down per stabilized step to its clamp, entered and exited by the
/// witnessed Right/Left of the tab switch. T50's witnessed fragment
/// (step-0007: M Lipcak, T Gill, …, H Aune) is the list's first viewport.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Foreign {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub tab: String,
    pub rows: Vec<DomesticRow>,
    pub evidence: String,
}

impl Foreign {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/market-foreign.json");
        if format!("{:x}", Sha256::digest(raw)) != FOREIGN_SHA {
            return Err("market foreign identity differs".into());
        }
        let foreign: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if foreign.schema != "market-foreign/1" || foreign.tab != "FOREIGN" {
            return Err("the foreign list's schema or tab differs".into());
        }
        if foreign.rows.len() != 94
            || foreign.rows.first().map(|r| r.name.as_str()) != Some("M Lipcak")
            || foreign.rows.last().map(|r| r.name.as_str()) != Some("P V Hooydonk")
        {
            return Err("the foreign list's extent or ends differ".into());
        }
        Ok(foreign)
    }
}

pub const TABS: [&str; 2] = ["DOMESTIC", "FOREIGN"];

/// [confirmed:archaeology T132, F127] The whole DOMESTIC list: 77 rows,
/// walked one Down per stabilized step to its clamp. T128's recorded viewport
/// is the list's first twenty rows; the list's letters are the record's own
/// glyphs, including the original's lowercase and symbol codes further down.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomesticRow {
    pub name: String,
    pub letter: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Domestic {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub tab: String,
    pub rows: Vec<DomesticRow>,
    pub evidence: String,
}

impl Domestic {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/market-domestic.json");
        if format!("{:x}", Sha256::digest(raw)) != DOMESTIC_SHA {
            return Err("market domestic identity differs".into());
        }
        let domestic: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if domestic.schema != "market-domestic/1" || domestic.tab != "DOMESTIC" {
            return Err("the domestic list's schema or tab differs".into());
        }
        let viewport = Viewport::pinned()?;
        if domestic.rows.len() < viewport.rows.len()
            || domestic.rows[..viewport.rows.len()]
                .iter()
                .zip(&viewport.rows)
                .any(|(row, recorded)| row.name != recorded.name || row.letter != recorded.letter)
        {
            return Err("the recorded viewport is not the list's first twenty rows".into());
        }
        Ok(domestic)
    }
}

/// The screen's own stage; the list is the entry state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    List,
    Offer,
    Contract,
    Accepted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    None,
    Leave,
    Purchase,
}

#[derive(Debug, Clone)]
pub struct Market {
    pub stage: Stage,
    /// The witnessed tab (T50 step-0007/0008: Right DOMESTIC→FOREIGN, Left
    /// FOREIGN→DOMESTIC; further leagues are unwitnessed).
    pub tab: usize,
    pub index: usize,
    pub offer: i64,
    pub category: usize,
    pub length: u8,
    pub wage: u16,
    pub internationals: bool,
    pub signing_on_fee: i32,
    pub edited: bool,
    pub acquired: bool,
    pub message: String,
}

pub const CATEGORIES: [&str; 5] = [
    "Length",
    "Wage",
    "Allow internationals",
    "Signing on fee",
    "OFFER CONTRACT",
];

impl Market {
    pub fn new() -> Self {
        let viewport = Viewport::pinned().unwrap_or_else(|_| fallback());
        Self {
            stage: Stage::List,
            tab: 0,
            index: 0,
            offer: viewport.offer.start,
            category: 0,
            length: viewport.contract.length,
            wage: viewport.contract.wage,
            internationals: viewport.contract.internationals,
            signing_on_fee: viewport.contract.signing_on_fee,
            edited: false,
            acquired: false,
            message: String::new(),
        }
    }

    /// The active tab's rows. The DOMESTIC list loses the acquired player;
    /// the FOREIGN list is unaffected by a DOMESTIC purchase.
    pub fn rows(&self) -> Vec<DomesticRow> {
        let viewport = Viewport::pinned().unwrap_or_else(|_| fallback());
        if self.tab == 1 {
            return Foreign::pinned()
                .unwrap_or_else(|_| fallback_foreign())
                .rows;
        }
        Domestic::pinned()
            .unwrap_or_else(|_| fallback_domestic())
            .rows
            .into_iter()
            .filter(|row| !(self.acquired && row.name == viewport.details.name))
            .collect()
    }

    pub fn tab_name(&self) -> &'static str {
        TABS[self.tab.min(TABS.len() - 1)]
    }

    /// The window's first row: the cursor trails the window's bottom edge the
    /// way the capture's own viewport followed the cursor (T132).
    pub fn window_start(&self) -> usize {
        let len = self.rows().len();
        self.index.saturating_sub(19).min(len.saturating_sub(20))
    }

    pub fn viewport(&self) -> Viewport {
        Viewport::pinned().unwrap_or_else(|_| fallback())
    }

    /// The one actionable row: the recorded player.
    fn actionable(&self) -> Option<DomesticRow> {
        let viewport = self.viewport();
        self.rows()
            .get(self.index)
            .filter(|row| row.name == viewport.details.name)
            .cloned()
    }

    pub fn key(&mut self, key: crate::controller::Key) -> Action {
        use crate::controller::Key;
        let viewport = self.viewport();
        match self.stage {
            Stage::List => match key {
                Key::Up => {
                    self.index = self.index.saturating_sub(1);
                    self.message.clear();
                }
                Key::Down => {
                    self.index = (self.index + 1).min(self.rows().len().saturating_sub(1));
                    self.message.clear();
                }
                Key::Enter | Key::Insert => match self.actionable() {
                    Some(_) => {
                        self.stage = Stage::Offer;
                        self.offer = viewport.offer.start;
                        self.length = viewport.contract.length;
                        self.wage = viewport.contract.wage;
                        self.internationals = viewport.contract.internationals;
                        self.signing_on_fee = viewport.contract.signing_on_fee;
                        self.category = 0;
                        self.edited = false;
                        self.message.clear();
                    }
                    None => {
                        self.message =
                            "Only the recorded player's terms are known; no bid is possible.".into()
                    }
                },
                // [confirmed:T50 step-0007/0008, T137] Right enters the
                // FOREIGN tab and Left returns to DOMESTIC - the witnessed
                // `←→-leagues` transitions. Right on FOREIGN and Left on
                // DOMESTIC stay: further leagues are unwitnessed.
                Key::Right if self.tab == 0 => {
                    self.tab = 1;
                    self.index = 0;
                    self.message.clear();
                }
                Key::Left if self.tab == 1 => {
                    self.tab = 0;
                    self.index = 0;
                    self.message.clear();
                }
                Key::Left | Key::Right => {
                    self.message =
                        "Only the DOMESTIC and FOREIGN lists are recorded; the other leagues are unwitnessed."
                            .into()
                }
                Key::Escape => return Action::Leave,
                _ => (),
            },
            Stage::Offer => match key {
                Key::Up => self.offer = (self.offer + viewport.offer.step).min(9_999_000),
                Key::Down => self.offer = (self.offer - viewport.offer.step).max(0),
                Key::PageUp => self.offer = (self.offer + viewport.offer.step * 10).min(9_999_000),
                Key::PageDown => self.offer = (self.offer - viewport.offer.step * 10).max(0),
                Key::Home => self.offer = (self.offer + viewport.offer.step * 100).min(9_999_000),
                Key::End => self.offer = (self.offer - viewport.offer.step * 100).max(0),
                Key::Enter => {
                    if self.offer == viewport.offer.accepted {
                        self.stage = Stage::Contract;
                        self.category = 0;
                        self.message.clear();
                    } else if self.offer == viewport.offer.refused {
                        self.message = "BID REFUSED : try again".into();
                    } else {
                        self.message =
                            "Only the recorded offer (370,000) and its refusal (70,000) are known."
                                .into();
                    }
                }
                Key::Escape => {
                    self.stage = Stage::List;
                    self.message.clear();
                }
                _ => (),
            },
            Stage::Contract => match key {
                Key::Enter => {
                    if self.category + 1 < CATEGORIES.len() {
                        self.category += 1;
                    } else if self.edited {
                        self.message =
                            "That contract is not the recorded one; only Length 1, Wage 740, \
                             no international clause and a 37,000 signing fee are known."
                                .into();
                    } else {
                        self.stage = Stage::Accepted;
                        self.message.clear();
                        return Action::Purchase;
                    }
                }
                // the advertised editors change values; this build records
                // only the witnessed terms, so a change is marked and refused
                Key::Up | Key::Right => {
                    self.edited = true;
                    match self.category {
                        0 => self.length = (self.length + 1).min(4),
                        1 => self.wage = self.wage.saturating_add(10),
                        2 => self.internationals = !self.internationals,
                        _ => self.signing_on_fee = self.signing_on_fee.saturating_add(1_000),
                    }
                }
                Key::Down | Key::Left => {
                    self.edited = true;
                    match self.category {
                        0 => self.length = self.length.saturating_sub(1).max(1),
                        1 => self.wage = self.wage.saturating_sub(10),
                        2 => self.internationals = !self.internationals,
                        _ => self.signing_on_fee = self.signing_on_fee.saturating_sub(1_000).max(0),
                    }
                }
                Key::Escape => {
                    self.category = self.category.saturating_sub(1);
                    self.message.clear();
                }
                _ => (),
            },
            Stage::Accepted => {
                if matches!(key, Key::Enter | Key::Space) {
                    self.acquired = true;
                    self.stage = Stage::List;
                    self.index = 0;
                }
            }
        }
        Action::None
    }
}

impl Default for Market {
    fn default() -> Self {
        Self::new()
    }
}

fn fallback_foreign() -> Foreign {
    Foreign {
        schema: "market-foreign/1".into(),
        research_commit: String::new(),
        sources: BTreeMap::new(),
        tab: "FOREIGN".into(),
        rows: Vec::new(),
        evidence: String::new(),
    }
}

fn fallback_domestic() -> Domestic {
    // only reachable if the pinned fixture were damaged; the list is then
    // empty rather than invented
    Domestic {
        schema: "market-domestic/1".into(),
        research_commit: String::new(),
        sources: BTreeMap::new(),
        tab: "DOMESTIC".into(),
        rows: Vec::new(),
        evidence: String::new(),
    }
}

fn fallback() -> Viewport {
    // only reachable if the pinned fixture were damaged; the caller's screen
    // then shows nothing actionable rather than invented rows
    Viewport {
        schema: "market-viewport/1".into(),
        research_commit: String::new(),
        sources: BTreeMap::new(),
        source_sha256: BTreeMap::new(),
        tab: "DOMESTIC".into(),
        rows: Vec::new(),
        details: Details {
            player_id: 0,
            name: String::new(),
            age: 0,
            team: String::new(),
            position: String::new(),
            country: String::new(),
            height: String::new(),
            wage: 0,
            value: 0,
            games_remaining: 0,
            contract_status: String::new(),
            club_games: 0,
            club_goals: 0,
            club_average: String::new(),
            rating: String::new(),
        },
        offer: Offer {
            start: 0,
            accepted: 0,
            refused: 0,
            step: 1,
        },
        contract: ContractTerms {
            length: 1,
            wage: 0,
            internationals: false,
            signing_on_fee: 0,
        },
        player: Player {
            id: 0,
            name: String::new(),
            age: 0,
            current_position: 0,
            club_position: 0,
            individual_instructions: 0,
            availability: onenil_campaign::Availability {
                condition_signed: 0,
                status_bits: 0,
            },
        },
        evidence: String::new(),
    }
}
