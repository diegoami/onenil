//! [confirmed:archaeology T139, F132] The Other-teams browser. Both walked
//! divisions' club lists hold sixteen clubs and wrap at the Down-16 list end
//! (witnessed by the confirming no-key polls); the witnessed Right/Left
//! division switch preserves each division's cursor (Left from Division One
//! lands the Premier at Blackburn R); per selection the middle panel records
//! the club's information (formation, the FIRST TEAM AVERAGES, the RATINGS
//! bars, the TEAM VALUE digits, the full TACTICS block) and the right panel
//! its full squad (FIRST TEAM and SUBS with position letters) — thirty-two
//! walked clubs; `Esc-exit` returns to the management menu. The Insert's
//! club view is witnessed for Manchester City only (the recorded fields:
//! Name, Strips, Country, League, League position, Stadium capacity,
//! Support). Everything unwitnessed refuses: further Rights (the four
//! divisions beyond the two walked), Left at the Premier, the club view
//! elsewhere, and the Space skills route (the named follow-up).
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const RECORD_SHA: &str = "a7d86507c9972a178e169a73f98dd1a4251807fc4cdcc4f690aa8a5720b93e65";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SquadPlayer {
    pub name: String,
    pub letter: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Club {
    pub name: String,
    pub info: BTreeMap<String, String>,
    pub ratings: BTreeMap<String, usize>,
    pub tactics: BTreeMap<String, String>,
    pub first: Vec<SquadPlayer>,
    pub subs: Vec<SquadPlayer>,
}

impl Club {
    /// The RATINGS bar's recorded block count, rendered verbatim.
    pub fn rating(&self, line: &str) -> usize {
        self.ratings.get(line).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Division {
    pub name: String,
    pub clubs: Vec<Club>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub divisions: Vec<Division>,
    pub club_views: BTreeMap<String, BTreeMap<String, String>>,
    pub evidence: String,
}

impl Record {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/other-teams.json");
        if format!("{:x}", Sha256::digest(raw)) != RECORD_SHA {
            return Err("the other-teams record's identity differs".into());
        }
        let record: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if record.schema != "other-teams/1" {
            return Err("the other-teams record's schema differs".into());
        }
        if record.divisions.len() != 2
            || record.divisions.iter().any(|d| d.clubs.len() != 16)
        {
            return Err("the other-teams record's extents differ".into());
        }
        Ok(record)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// The browser view: the division list, the club's information panel and
    /// its squad.
    Browser,
    /// The Insert's club view — witnessed for Manchester City only.
    Club,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Leave,
}

#[derive(Debug, Clone)]
pub struct Browser {
    pub record: Record,
    pub division: usize,
    cursors: [usize; 2],
    pub view: View,
    pub message: String,
}

impl Browser {
    pub fn new() -> Self {
        let record = Record::pinned().unwrap_or_else(|_| Record {
            schema: "other-teams/1".into(),
            research_commit: String::new(),
            sources: BTreeMap::new(),
            divisions: Vec::new(),
            club_views: BTreeMap::new(),
            evidence: String::new(),
        });
        Self {
            record,
            division: 0,
            cursors: [0, 0],
            view: View::Browser,
            message: String::new(),
        }
    }

    pub fn division_name(&self) -> String {
        self.record
            .divisions
            .get(self.division)
            .map(|d| d.name.clone())
            .unwrap_or_default()
    }

    pub fn clubs(&self) -> &[Club] {
        static EMPTY: [Club; 0] = [];
        self.record
            .divisions
            .get(self.division)
            .map(|d| d.clubs.as_slice())
            .unwrap_or(&EMPTY)
    }

    pub fn cursor(&self) -> usize {
        self.cursors
            .get(self.division)
            .copied()
            .unwrap_or(0)
    }

    pub fn selected(&self) -> Option<&Club> {
        self.clubs().get(self.cursor())
    }

    /// The Insert's club view: witnessed for Manchester City only (the
    /// recorded fields); everywhere else it refuses.
    pub fn club_view(&self) -> Result<&BTreeMap<String, String>, String> {
        let club = self.selected().ok_or("no club is selected")?;
        self.record.club_views.get(&club.name).ok_or_else(|| {
            format!(
                "the club view is unwitnessed for {}",
                club.name
            )
        })
    }

    pub fn key(&mut self, key: crate::controller::Key) -> Action {
        use crate::controller::Key;
        match key {
            Key::Up => {
                // [designed] mirrors the witnessed Down wrap: the list is a
                // cycle, so Up at the first club returns to the last.
                let len = self.clubs().len();
                if len > 0 {
                    self.cursors[self.division] =
                        (self.cursors[self.division] + len - 1) % len;
                }
                self.message.clear();
                Action::None
            }
            Key::Down => {
                // [confirmed:T139 F132] the list wraps: the Down at the last
                // club returns to the first (the confirming no-key poll).
                let len = self.clubs().len();
                if len > 0 {
                    self.cursors[self.division] = (self.cursors[self.division] + 1) % len;
                }
                self.message.clear();
                Action::None
            }
            Key::Right => {
                // [confirmed:T139 F132] Right switches Premier → Division
                // One. The further Rights (the four divisions beyond the two
                // walked) are unwitnessed.
                if self.division == 0 {
                    self.division = 1;
                    self.view = View::Browser;
                    self.message.clear();
                } else {
                    self.message = "unwitnessed division".into();
                }
                Action::None
            }
            Key::Left => {
                // [confirmed:T139 F132] the probe's witnessed reverse: Left
                // returns to the Premier, each division's cursor preserved.
                // Left at the Premier is unwitnessed.
                if self.division == 1 {
                    self.division = 0;
                    self.view = View::Browser;
                    self.message.clear();
                } else {
                    self.message = "unwitnessed division".into();
                }
                Action::None
            }
            Key::Insert => {
                // [confirmed:T139 F132] the club view is witnessed for
                // Manchester City only.
                match self.club_view() {
                    Ok(_) => {
                        self.view = View::Club;
                        self.message.clear();
                    }
                    Err(error) => self.message = error,
                }
                Action::None
            }
            Key::Space => {
                // The skills route is the named follow-up: only Manchester
                // City's six sampled players are recorded (T139's fragment).
                self.message = "unwitnessed: the skills route is a named follow-up".into();
                Action::None
            }
            Key::Escape => {
                // [confirmed:T139 F132] Esc-exit returns to the management
                // menu.
                Action::Leave
            }
            _ => Action::None,
        }
    }
}
