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

pub const RECORD_SHA: &str = "863edbec9cf7a25950079af03539e1798b8634e119d3ee232ee2bb17525846b9";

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
pub struct Pagination {
    pub division: String,
    pub page: usize,
    pub page_starts: Vec<usize>,
    pub list_extent: usize,
    pub mechanism: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub schema: String,
    pub research_commit: String,
    pub club_view_commit: String,
    pub sources: BTreeMap<String, String>,
    pub divisions: Vec<Division>,
    pub pagination: Pagination,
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
        if record.schema != "other-teams/2" {
            return Err("the other-teams record's schema differs".into());
        }
        let recorded: [(&str, usize); 7] = [
            ("PREMIER LEAGUE", 16),
            ("DIVISION ONE", 16),
            ("DIVISION TWO", 16),
            ("DIVISION THREE", 15),
            ("NON-LEAGUE", 16),
            ("EUROPEAN", 79),
            ("SUPER LEAGUE", 16),
        ];
        if record.divisions.len() != 7
            || record
                .divisions
                .iter()
                .zip(recorded.iter())
                .any(|(d, (name, extent))| &d.name != name || &d.clubs.len() != extent)
        {
            return Err("the other-teams record's extents differ".into());
        }
        Ok(record)
    }
}

/// The witnessed skills screen's category row: the manual's category and
/// M Bosnich's measured value.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillCategory {
    pub category: String,
    pub value: u16,
}

/// [confirmed:archaeology F150, `runs/T150/city-skills-r0001.json`] the
/// Other-teams Space route's witnessed skills screen: M Bosnich (the squad
/// list's first row) with the 22 measured values, decoded by F146's
/// mechanism and verified against the save block (F149's chain). The route's
/// further player selection is unwitnessed.
pub const CITY_SKILLS_SHA: &str =
    "4876b6dcbdcc6633381ae3eb8aba6a94238b51b4e6585828c54e51b33f713b99";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CitySkills {
    pub schema: String,
    pub research_commit: String,
    pub sources: BTreeMap<String, String>,
    pub player: String,
    pub club: String,
    pub categories: Vec<SkillCategory>,
    pub evidence: String,
}

impl CitySkills {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/city-skills.json");
        if format!("{:x}", Sha256::digest(raw)) != CITY_SKILLS_SHA {
            return Err("the city skills fixture's identity differs".into());
        }
        let skills: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if skills.schema != "city-skills/1" {
            return Err("the city skills schema differs".into());
        }
        if skills.categories.len() != 22 {
            return Err("the witnessed skills screen holds 22 categories".into());
        }
        Ok(skills)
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
    cursors: [usize; 7],
    pub view: View,
    /// The club view's witnessed skills screen (M Bosnich, Manchester City):
    /// entered by Space in City's club view, left by Escape. The further
    /// player selection is unwitnessed and refuses.
    pub skills: bool,
    pub message: String,
}

impl Browser {
    pub fn new() -> Self {
        let record = Record::pinned().unwrap_or_else(|_| Record {
            schema: "other-teams/2".into(),
            research_commit: String::new(),
            club_view_commit: String::new(),
            sources: BTreeMap::new(),
            divisions: Vec::new(),
            pagination: crate::other_teams::Pagination {
                division: String::new(),
                page: 0,
                page_starts: Vec::new(),
                list_extent: 0,
                mechanism: String::new(),
            },
            club_views: BTreeMap::new(),
            evidence: String::new(),
        });
        Self {
            record,
            division: 0,
            cursors: [0; 7],
            view: View::Browser,
            skills: false,
            message: String::new(),
        }
    }

    /// EUROPEAN's page starts, when the current division is EUROPEAN.
    fn european_starts(&self) -> Option<&Vec<usize>> {
        if self.record.pagination.division == "EUROPEAN" {
            Some(&self.record.pagination.page_starts)
        } else {
            None
        }
    }

    /// The current page's bounds within EUROPEAN's list: [start, end) per
    /// the recorded page starts (the last page runs to the list's end).
    fn european_page_bounds(&self) -> Option<(usize, usize)> {
        let starts = self.european_starts()?;
        let cursor = self.cursors[self.division];
        let index = starts.iter().rposition(|s| *s <= cursor)?;
        let start = starts[index];
        let end = starts
            .get(index + 1)
            .copied()
            .unwrap_or(self.record.pagination.list_extent);
        Some((start, end))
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

    /// The wrap bounds for Down/Up: EUROPEAN wraps within its current page
    /// (the witnessed page wraps), the other divisions within their list.
    fn wrap_bounds(&self) -> (usize, usize) {
        if let Some((start, end)) = self.european_page_bounds() {
            return (start, end);
        }
        (0, self.clubs().len())
    }

    /// The clubs visible on the one-screen list: EUROPEAN shows its current
    /// page (the witnessed viewport), the other divisions their whole list
    /// (every extent is at most sixteen).
    pub fn visible(&self) -> (&[Club], usize) {
        let all = self.clubs();
        if let Some((start, end)) = self.european_page_bounds() {
            return (&all[start..end], start);
        }
        (all, 0)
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
        if self.skills {
            // [confirmed:T53 step-0031; F150] the witnessed skills screen:
            // M Bosnich's bars. The further player selection is unwitnessed
            // and refuses; Escape returns to the club view [designed, the
            // panel modes' cancel].
            match key {
                Key::Escape => {
                    self.skills = false;
                    self.message.clear();
                    return Action::None;
                }
                _ => {
                    self.message =
                        "unwitnessed: the skills screen's further selection".into();
                    return Action::None;
                }
            }
        }
        match key {
            Key::Up => {
                // [designed] mirrors the witnessed Down wrap: the list (or,
                // in EUROPEAN, the current page) is a cycle, so Up at its
                // first club returns to its last.
                let (start, end) = self.wrap_bounds();
                let span = end - start;
                if span > 0 {
                    let offset = self.cursors[self.division] - start;
                    self.cursors[self.division] =
                        start + (offset + span - 1) % span;
                }
                self.message.clear();
                Action::None
            }
            Key::Down => {
                // [confirmed:T139 F132] the list wraps: the Down at the last
                // club returns to the first (the confirming no-key poll). In
                // EUROPEAN the wrap stays within the page (the witnessed
                // page-1 walk's Down-16 returned to Tirane).
                let (start, end) = self.wrap_bounds();
                let span = end - start;
                if span > 0 {
                    let offset = self.cursors[self.division] - start;
                    self.cursors[self.division] =
                        start + (offset + 1) % span;
                }
                self.message.clear();
                Action::None
            }
            Key::Right => {
                // [confirmed:T141 F130/F132] Right cycles the seven
                // divisions: the further steps reach Division Two, Division
                // Three, NON-LEAGUE, EUROPEAN and SUPER LEAGUE, and the
                // Right at SUPER LEAGUE lands back on the Premier at
                // Blackburn R. Within EUROPEAN the Right flips the
                // viewport: each flip lands at the next page's recorded
                // start, and the last page's Right reaches SUPER LEAGUE.
                if self.division_name() == "EUROPEAN" {
                    if let Some(starts) = self.european_starts() {
                        let cursor = self.cursors[self.division];
                        match starts.iter().position(|s| *s == cursor) {
                            Some(page) if page + 1 < starts.len() => {
                                let next = starts[page + 1];
                                self.cursors[self.division] = next;
                                self.view = View::Browser;
                                self.message.clear();
                                Action::None
                            }
                            Some(_) => {
                                // the last page's Right reaches SUPER LEAGUE
                                self.division = (self.division + 1) % self.record.divisions.len();
                                self.view = View::Browser;
                                self.message.clear();
                                Action::None
                            }
                            None => {
                                self.message = "unwitnessed: the Right flips pages from a page start".into();
                                Action::None
                            }
                        }
                    } else {
                        Action::None
                    }
                } else {
                    // the switch lands the new division at its own
                    // preserved cursor (T141: D1→D2 landed Stoke City, the
                    // cursor Division Two's own walk had left at its start)
                    self.division = (self.division + 1) % self.record.divisions.len();
                    self.view = View::Browser;
                    self.message.clear();
                    Action::None
                }
            }
            Key::Left => {
                // [confirmed:T139 F132] Left retreats one division (the
                // probe's witnessed reverse: Division One → the Premier);
                // the retreat elsewhere is [designed], mirroring that edge.
                // Left at the Premier is unwitnessed.
                if self.division == 0 {
                    self.message = "unwitnessed division".into();
                } else {
                    // the retreat lands the entered division at its own
                    // preserved cursor
                    self.division -= 1;
                    self.view = View::Browser;
                    self.message.clear();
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
                // [confirmed:T53 step-0031; F150] the club view's Space
                // opens the witnessed skills screen - M Bosnich,
                // Manchester City's first squad row, the 22 measured bars
                // (CitySkills). Witnessed for Manchester City's club view
                // only; the browser view's Space refuses.
                if self.view == View::Club
                    && self.selected().map(|c| c.name.as_str())
                        == Some("Manchester City")
                {
                    self.skills = true;
                    self.message.clear();
                } else {
                    self.message =
                        "unwitnessed: the skills route is a named follow-up".into();
                }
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
