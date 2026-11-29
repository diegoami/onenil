//! [confirmed:archaeology T52 W049] The staff browser's recorded pages and the
//! one witnessed hire. The capture scrolled past the rows between its two
//! scouts pages; the browser therefore turns recorded page to recorded page
//! and never draws a name the screenshots do not show.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const PAGES_SHA: &str = "7afd209aa69d090a0f46ce112a2ca9f43a2a9f6f7d3a13ff602ce4aae5f21119";
pub const POOL_SHA: &str = "cb585687e149b40d089bbc24d9fc16134293326515024ef990955c0537ade0ff";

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
        if role == "Scouts" {
            // [confirmed:archaeology T132, F128] the whole pool is witnessed;
            // the recorded pages were windows of this one list
            return Pool::pinned().map(|pool| pool.entries).unwrap_or_default();
        }
        // the Assistants and Physios pools beyond their recorded pages are
        // unwitnessed and stay refused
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
                    self.row = 0;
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
