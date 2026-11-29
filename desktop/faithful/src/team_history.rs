//! [confirmed:archaeology T53 W043/W044/W045, `runs/T53/session-r0001`] The
//! history chapter's recorded screens: the two refusal notices, the empty
//! PLAYER TRANSFER HISTORY page and the three recorded team-history panels.
//! Every league counter and NOW value is 0 because the supplied save has
//! played no league match, so the browser is only admitted at that witnessed
//! state; movement turns recorded screen to recorded screen and never draws a
//! panel the capture does not show.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const SCREENS_SHA: &str = "2ea62e315ba6a0585996e5240e27f6d7cf677a1a8378b0a533e17a030883d593";
pub const STATISTICS_REFUSAL: &str = "Not available until after league match #4 : hit any key";
pub const SEASONAL_REFUSAL: &str =
    "No history available until a full season is completed : hit any key";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedScreen {
    pub id: String,
    pub division: String,
    pub club: String,
    pub lines: Vec<String>,
    /// The capture's own moves: Down Blackburn→Manchester Utd and Right
    /// Manchester Utd→Aston Villa. The reverse directions are derived here,
    /// never stored as if they had been captured.
    #[serde(default)]
    pub down: Option<String>,
    #[serde(default)]
    pub right: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedPage {
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screens {
    pub schema: String,
    pub research_commit: String,
    pub source_sha256: BTreeMap<String, String>,
    pub statistics_refusal: String,
    pub seasonal_refusal: String,
    pub transfer_history: RecordedPage,
    pub team_screens: Vec<RecordedScreen>,
    pub evidence: String,
}

impl Screens {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/history-screens.json");
        if format!("{:x}", Sha256::digest(raw)) != SCREENS_SHA {
            return Err("history screens identity differs".into());
        }
        let screens: Screens = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        screens.validate()?;
        Ok(screens)
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema != "history-screens/1" {
            return Err("history screens schema differs".into());
        }
        if self.statistics_refusal != STATISTICS_REFUSAL {
            return Err("the statistics refusal notice differs".into());
        }
        if self.seasonal_refusal != SEASONAL_REFUSAL {
            return Err("the seasonal refusal notice differs".into());
        }
        if self.source_sha256.len() != 6 {
            return Err("history screens source records differ".into());
        }
        if self.transfer_history.lines.is_empty()
            || !self
                .transfer_history
                .lines
                .iter()
                .any(|line| line.contains("PLAYER TRANSFER HISTORY"))
        {
            return Err("the transfer-history page differs".into());
        }
        let clubs = ["Blackburn R", "Manchester Utd", "Aston Villa"];
        let divisions = ["PREMIER LEAGUE", "PREMIER LEAGUE", "DIVISION ONE"];
        if self.team_screens.len() != 3 {
            return Err("three team-history panels are recorded".into());
        }
        for (index, screen) in self.team_screens.iter().enumerate() {
            if screen.club != clubs[index] || screen.division != divisions[index] {
                return Err("the recorded team-history panels differ".into());
            }
            if screen.lines.is_empty() {
                return Err(format!("{} draws no recorded panel", screen.id));
            }
        }
        let markers = [
            ("A Shearer", "N Marker"),
            ("B McLair", "B McLair"),
            ("D Atkinson", "P McGrath"),
        ];
        for (screen, (scorer, games)) in self.team_screens.iter().zip(markers) {
            let joined = screen.lines.join("\n");
            if !joined.contains(scorer) || !joined.contains(games) {
                return Err(format!("{} is not the recorded panel", screen.id));
            }
        }
        for screen in &self.team_screens {
            for target in [&screen.down, &screen.right].into_iter().flatten() {
                if !self.team_screens.iter().any(|s| &s.id == target) {
                    return Err(format!("{} moves to an unrecorded screen", screen.id));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// The recorded empty PLAYER TRANSFER HISTORY page.
    TransferHistory,
    /// The recorded team histories browser.
    TeamBrowse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Leave,
}

pub struct Browser {
    screens: Screens,
    pub stage: Stage,
    pub screen: usize,
}

impl Browser {
    pub fn new() -> Self {
        let screens = Screens::pinned().unwrap_or_else(|_| empty());
        Self {
            screens,
            stage: Stage::TransferHistory,
            screen: 0,
        }
    }

    pub fn screens(&self) -> &Screens {
        &self.screens
    }

    fn current(&self) -> Option<&RecordedScreen> {
        self.screens.team_screens.get(self.screen)
    }

    /// The club and division whose recorded panel is drawn, if any.
    pub fn club(&self) -> Option<&str> {
        self.current().map(|screen| screen.club.as_str())
    }

    pub fn division(&self) -> Option<&str> {
        self.current().map(|screen| screen.division.as_str())
    }

    /// The recorded lines now on screen: the page or the panel, verbatim.
    pub fn page(&self) -> &[String] {
        match self.stage {
            Stage::TransferHistory => &self.screens.transfer_history.lines,
            Stage::TeamBrowse => self
                .current()
                .map(|screen| screen.lines.as_slice())
                .unwrap_or(&[]),
        }
    }

    fn index_of(&self, id: &str) -> Option<usize> {
        self.screens.team_screens.iter().position(|s| s.id == id)
    }

    /// Move to the recorded target, or stay: an unrecorded direction clamps
    /// the way the staff browser turns recorded page to recorded page.
    fn step(&mut self, target: Option<&String>) {
        if let Some(index) = target.and_then(|id| self.index_of(id)) {
            self.screen = index;
        }
    }

    /// The reverse of a recorded move: the screen that moves to mine.
    fn reverse(&self, edge: &dyn Fn(&RecordedScreen) -> &Option<String>) -> Option<String> {
        let mine = self.current().map(|screen| screen.id.clone())?;
        self.screens
            .team_screens
            .iter()
            .find(|screen| edge(screen).as_deref() == Some(mine.as_str()))
            .map(|screen| screen.id.clone())
    }

    pub fn key(&mut self, key: crate::controller::Key) -> Action {
        use crate::controller::Key;
        match self.stage {
            // [confirmed:T53 W044] Down left an empty page; the recorded
            // movement is Enter to the team histories and Esc-exit.
            Stage::TransferHistory => match key {
                Key::Enter => self.stage = Stage::TeamBrowse,
                Key::Escape => return Action::Leave,
                _ => (),
            },
            Stage::TeamBrowse => match key {
                Key::Down => {
                    let down = self.current().and_then(|screen| screen.down.clone());
                    self.step(down.as_ref());
                }
                Key::Up => {
                    let back = self.reverse(&|screen| &screen.down);
                    self.step(back.as_ref());
                }
                Key::Right => {
                    let right = self.current().and_then(|screen| screen.right.clone());
                    self.step(right.as_ref());
                }
                Key::Left => {
                    let back = self.reverse(&|screen| &screen.right);
                    self.step(back.as_ref());
                }
                // [confirmed:T53 W044] Escape returns directly to management.
                Key::Escape => return Action::Leave,
                _ => (),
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

fn empty() -> Screens {
    Screens {
        schema: "history-screens/1".into(),
        research_commit: String::new(),
        source_sha256: BTreeMap::new(),
        statistics_refusal: STATISTICS_REFUSAL.into(),
        seasonal_refusal: SEASONAL_REFUSAL.into(),
        transfer_history: RecordedPage { lines: Vec::new() },
        team_screens: Vec::new(),
        evidence: String::new(),
    }
}
