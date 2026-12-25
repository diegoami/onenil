//! [confirmed:archaeology T52 W049] The staff browser's recorded pages and the
//! one witnessed hire. The capture scrolled past the rows between its two
//! scouts pages; the browser therefore turns recorded page to recorded page
//! and never draws a name the screenshots do not show.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const PAGES_SHA: &str = "df88aaa009148048679da815b180dff45146bd4b68713093989f918dafbee777";
pub const POOL_SHA: &str = "cb585687e149b40d089bbc24d9fc16134293326515024ef990955c0537ade0ff";
pub const ASSISTANTS_POOL_SHA: &str =
    "dfb3e9d55f6900570ba2c10cbed773e50d3ec646bcfda2a2f787b2865bebc305";
pub const PHYSIOS_POOL_SHA: &str =
    "a2e7c6be4b1313ebe4eb7525cf100a44258e3ae3b9cc29f3e03a556658a3b5bb";

/// [confirmed:archaeology T132, F128] The whole Scouts pool: 200 candidates,
/// walked one Down per stabilized step to its clamp. Z Szulc, the recorded
/// candidate, is row 50; W Salvioni row 11; the incumbent T Parkes row 38.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub entries: Vec<String>,
    pub evidence: String,
}

impl Pool {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/scouts-pool.json");
        if format!("{:x}", Sha256::digest(raw)) != POOL_SHA {
            return Err("scouts pool identity differs".into());
        }
        let pool: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if pool.schema != "scouts-pool/1" {
            return Err("the scouts pool's schema differs".into());
        }
        let pages = Pages::pinned()?;
        let at = |index: usize, name: &str| {
            if pool.entries.get(index).map(|s| s.as_str()) != Some(name) {
                return Err(format!("{name} is not at the record's row {}", index + 1));
            }
            Ok(())
        };
        at(0, "A Cuccureddu")?;
        at(10, "W Salvioni")?;
        at(37, "T Parkes")?;
        at(49, &pages.candidate.name)?;
        Ok(pool)
    }
}

/// [corrected:archaeology T137, F131 per review finding #302] The Assistants
/// and Physios pools: 200 candidates each, walked one Down per stabilized
/// step to their clamps in the same session that walked the Scouts pool
/// (T132). The membership is boot-stable across the two boots that have read
/// it (T52's recorded page and T137's walk are identical name-for-name — the
/// earlier per-boot randomisation claim is withdrawn): the fixtures pin the
/// game's pools.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RolePool {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub role: String,
    pub entries: Vec<String>,
    pub evidence: String,
}

impl RolePool {
    /// The witnessed pools by role. `include_bytes!` needs literals, so the
    /// three reads are spelled out.
    pub fn pinned(role: &str) -> Result<Self, String> {
        let (raw, sha) = match role {
            "Assistants" => (
                include_bytes!("../fixtures/assistants-pool.json") as &[u8],
                ASSISTANTS_POOL_SHA,
            ),
            "Physios" => (
                include_bytes!("../fixtures/physios-pool.json") as &[u8],
                PHYSIOS_POOL_SHA,
            ),
            other => return Err(format!("the {other} role has no witnessed pool")),
        };
        if format!("{:x}", Sha256::digest(raw)) != sha {
            return Err("staff pool identity differs".into());
        }
        let pool: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if pool.schema != "staff-pool/1" || pool.role != role {
            return Err("the staff pool's schema or role differs".into());
        }
        if pool.entries.len() != 200 {
            return Err("the staff pool's extent differs".into());
        }
        let pages = Pages::pinned()?;
        let page = pages
            .pages
            .iter()
            .find(|p| p.role == role)
            .ok_or_else(|| format!("the {role} role has no recorded page"))?;
        // [corrected:F131, review finding #302] the pool membership is
        // boot-stable: T52's recorded page and T137's walk are identical
        // name-for-name (the earlier per-boot randomisation claim is
        // withdrawn), so the whole recorded page is asserted against the
        // pinned pool, not just the first name.
        let head = pool
            .entries
            .get(..page.names.len())
            .ok_or_else(|| format!("the {role} pool is shorter than the recorded page"))?;
        if head != page.names.as_slice() {
            return Err(format!(
                "the {role} pool's first {} entries differ from the recorded page",
                page.names.len()
            ));
        }
        Ok(pool)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub role: String,
    pub source: String,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub name: String,
    pub country: String,
    pub rating: String,
    pub from_team: String,
    pub to_team: String,
    pub cost_per_game: u16,
    pub signing_on_fee: i32,
    pub replaces: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sack {
    pub question: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pages {
    pub schema: String,
    pub research_commit: String,
    pub source_sha256: BTreeMap<String, String>,
    pub pages: Vec<Page>,
    pub answers: BTreeMap<String, String>,
    pub candidate: Candidate,
    pub sack: Sack,
    pub evidence: String,
}

impl Pages {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/staff-pages.json");
        if format!("{:x}", Sha256::digest(raw)) != PAGES_SHA {
            return Err("staff pages identity differs".into());
        }
        serde_json::from_slice(raw).map_err(|e| e.to_string())
    }

    /// The role names in the order the browser cycles them: Insert forwards,
    /// Delete back, and the scouts carry two recorded pages.
    pub fn roles(&self) -> Vec<String> {
        let mut roles: Vec<String> = Vec::new();
        for page in &self.pages {
            if !roles.contains(&page.role) {
                roles.push(page.role.clone());
            }
        }
        roles
    }

    pub fn pages_of(&self, role: &str) -> Vec<&Page> {
        self.pages.iter().filter(|p| p.role == role).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Browsing,
    Confirm,
    SackConfirm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    None,
    Leave,
    Hire(String),
}

pub struct Browser {
    pages: Pages,
    pub role: usize,
    pub page: usize,
    pub row: usize,
    pub stage: Stage,
    pub message: String,
    pub hired: bool,
}

impl Browser {
    pub fn new() -> Self {
        let pages = Pages::pinned().unwrap_or_else(|_| empty());
        Self {
            pages,
            role: 0,
            page: 0,
            row: 0,
            stage: Stage::Browsing,
            message: String::new(),
            hired: false,
        }
    }

    pub fn pages(&self) -> &Pages {
        &self.pages
    }

    pub fn role_name(&self) -> String {
        let roles = self.pages.roles();
        roles.get(self.role).cloned().unwrap_or_default()
    }

    fn role_pages(&self) -> usize {
        let role = self.role_name();
        self.pages.pages_of(&role).len().max(1)
    }

    pub fn names(&self) -> Vec<String> {
        let role = self.role_name();
        // [confirmed:archaeology T132+T137, F128/F131] all three pools are
        // witnessed end to end; the recorded pages were windows of these lists
        let from_pool = match role.as_str() {
            "Assistants" => RolePool::pinned("Assistants").ok().map(|p| p.entries),
            "Physios" => RolePool::pinned("Physios").ok().map(|p| p.entries),
            "Scouts" => Pool::pinned().ok().map(|p| p.entries),
            _ => None,
        };
        if let Some(entries) = from_pool {
            return entries;
        }
        // the recorded pages remain as the fallback: never an invented name
        self.pages
            .pages_of(&role)
            .get(self.page.min(self.role_pages().saturating_sub(1)))
            .map(|page| page.names.clone())
            .unwrap_or_default()
    }

    /// The window's first row: the cursor trails the window's bottom edge the
    /// way the capture's own page followed the cursor (T132).
    pub fn window_start(&self) -> usize {
        let len = self.names().len();
        self.row.saturating_sub(19).min(len.saturating_sub(20))
    }

    /// The incumbent the recorded candidate replaces.
    pub fn incumbent(&self) -> Option<&str> {
        let replaces = self.pages.candidate.replaces.as_str();
        (!replaces.is_empty()).then_some(replaces)
    }

    /// The browser's own footer. T130's strings stand; the sack advertisement
    /// extends to the incumbent's row, where the original's footer reads
    /// `<- SACK Parkes` (T132, S054-scouts-down-37).
    pub fn footer(&self) -> String {
        if self.hired {
            "INS-Assistants   DEL-Physios   Enter: SACK Szulc   Esc-exit".into()
        } else if self.incumbent() == self.selected().as_deref() {
            format!(
                "INS-Assistants   DEL-Physios   Enter: SACK {}   Esc-exit",
                self.pages.candidate.replaces
            )
        } else {
            "INS-Assistants   DEL-Physios   Enter: Hire   Esc-exit".into()
        }
    }

    pub fn selected(&self) -> Option<String> {
        self.names().get(self.row).cloned()
    }

    /// The displayed panel: the recorded candidate's own fields, and the
    /// incumbent/team lines the capture shows for him.
    pub fn panel(&self) -> Option<(Candidate, String, String)> {
        let name = self.selected()?;
        if name != self.pages.candidate.name {
            return None;
        }
        let (current, previous) = if self.hired {
            (
                self.pages.candidate.to_team.clone(),
                self.pages.candidate.from_team.clone(),
            )
        } else {
            (self.pages.candidate.from_team.clone(), "None".to_string())
        };
        Some((self.pages.candidate.clone(), current, previous))
    }

    pub fn key(&mut self, key: crate::controller::Key) -> Action {
        use crate::controller::Key;
        match self.stage {
            Stage::Browsing => match key {
                Key::Up => {
                    self.row = self.row.saturating_sub(1);
                    self.message.clear();
                }
                Key::Down => {
                    let len = self.names().len();
                    if self.row + 1 < len {
                        self.row += 1;
                    } else if self.role_name() != "Scouts" && self.page + 1 < self.role_pages() {
                        // the capture's own movement: the next recorded page,
                        // never an invented row in between. The Scouts pool is
                        // witnessed end to end, so its window simply clamps.
                        self.page += 1;
                        self.row = 0;
                    }
                    self.message.clear();
                }
                Key::Insert => {
                    self.role = (self.role + 1) % self.pages.roles().len().max(1);
                    self.page = 0;
                    // [confirmed:archaeology T137, F128] the slot cursor is
                    // carried across roles: the witnessed carried position
                    // clamped to the new pool's end (T137's first session),
                    // and the reset route witnessed the preserved index.
                    // Clamp to the entered pool's end, as the records show.
                    self.row = self.row.min(self.names().len().saturating_sub(1));
                    self.message.clear();
                }
                Key::Delete => {
                    let roles = self.pages.roles().len().max(1);
                    self.role = (self.role + roles - 1) % roles;
                    self.page = 0;
                    self.row = 0;
                    self.message.clear();
                }
                Key::Enter => {
                    let Some(name) = self.selected() else {
                        return Action::None;
                    };
                    if self.hired && name == self.pages.candidate.name {
                        self.stage = Stage::SackConfirm;
                        self.message = self.pages.sack.question.clone();
                        return Action::None;
                    }
                    // [confirmed:archaeology T132, S054-scouts-down-37] the
                    // footer advertises the sack on the incumbent's own row,
                    // but no incumbent dismissal is recorded: the question is
                    // unwitnessed and the browser refuses before any change.
                    if self.incumbent() == Some(name.as_str()) {
                        self.message =
                            "The incumbent's sack question is not recorded; no dismissal is possible."
                                .into();
                        return Action::None;
                    }
                    match self.pages.answers.get(&name) {
                        Some(answer) if answer.starts_with("Szulc agrees") => {
                            self.stage = Stage::Confirm;
                            self.message = answer.clone();
                        }
                        Some(answer) => self.message = answer.clone(),
                        None => {
                            self.message =
                                "This candidate's answer is not recorded; no hire is possible."
                                    .into()
                        }
                    }
                }
                Key::Escape => return Action::Leave,
                _ => (),
            },
            Stage::Confirm => match key {
                Key::Y => {
                    let name = self.pages.candidate.name.clone();
                    self.stage = Stage::Browsing;
                    self.hired = true;
                    self.message.clear();
                    return Action::Hire(name);
                }
                Key::N => {
                    self.stage = Stage::Browsing;
                    self.message.clear();
                }
                Key::Enter => {
                    // the capture's second Enter asks again
                    self.message = self.pages.answers[&self.pages.candidate.name].clone();
                }
                Key::Escape => {
                    self.stage = Stage::Browsing;
                    self.message.clear();
                }
                _ => (),
            },
            Stage::SackConfirm => match key {
                Key::N | Key::Escape => {
                    self.stage = Stage::Browsing;
                    self.message.clear();
                }
                _ => {
                    self.message =
                        "No affirmative staff dismissal is recorded; N keeps the scout.".into()
                }
            },
        }
        Action::None
    }
}

impl Default for Browser {
    fn default() -> Self {
        Self::new()
    }
}

fn empty() -> Pages {
    Pages {
        schema: "staff-pages/1".into(),
        research_commit: String::new(),
        source_sha256: BTreeMap::new(),
        pages: Vec::new(),
        answers: BTreeMap::new(),
        candidate: Candidate {
            name: String::new(),
            country: String::new(),
            rating: String::new(),
            from_team: String::new(),
            to_team: String::new(),
            cost_per_game: 0,
            signing_on_fee: 0,
            replaces: String::new(),
        },
        sack: Sack {
            question: String::new(),
        },
        evidence: String::new(),
    }
}
