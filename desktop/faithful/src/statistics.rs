//! [confirmed:archaeology T54, W056/F133] The statistics screen. The
//! prerequisite: before the campaign's fourth played fixture the screen
//! refuses with the witnessed message ("Not available until after league
//! match #4 : hit any key"), and a key dismisses it back to the menu. After
//! it - the League Cup Round 1 is the campaign's fourth fixture (F133) -
//! the populated screen renders the recorded panels from the pinned
//! evidence: the top scorers (the league and cups), the team league
//! statistics and the current form for the Premier division and Division
//! One. Down/Enter advance the division, Up/Delete return, Escape exits
//! (the witnessed edges). The team-statistics rows the screen renders are
//! the recorded evidence; the campaign's own computation follows the decoded
//! walk (archaeology F147 - the league table's position order, strict
//! extremes, ties to the first-encountered club) and reproduces all eight
//! recorded rows, the Worst attack tie (Sheffield Wed over Arsenal, both 2)
//! included; the old naive artifact's divergences are gone (T148).
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const EVIDENCE_SHA: &str = "d47a3ea24e89ffd864fe5dec07d2b03d070df361e61d408c74627758e04b6040";

/// [confirmed:T54 W043] The witnessed prerequisite message, shown before the
/// campaign's fourth played fixture.
pub const PREREQUISITE: &str = "Not available until after league match #4 : hit any key";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopScorer {
    pub role_glyph: String,
    pub name: String,
    pub team: String,
    pub goals: u8,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatRow {
    pub stat: String,
    pub club: String,
    pub count: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DivisionPanels {
    pub top_scorers: Vec<TopScorer>,
    pub team_stats: Vec<StatRow>,
    pub form: Vec<StatRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub schema: String,
    pub research_commit: String,
    pub club_view_commit: Option<String>,
    pub sources: BTreeMap<String, String>,
    pub rounds: Vec<LeagueRound>,
    pub cup: LeagueCup,
    pub blackburn_goal_events: Vec<GoalEvent>,
    pub team_stats_computed: Vec<ComputedRow>,
    pub team_stats_note: String,
    pub recorded_statistics: BTreeMap<String, DivisionPanels>,
    pub evidence: String,
}

/// The league round's recorded full results grid.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeagueRound {
    pub match_no: u8,
    pub results: Vec<MatchResult>,
}

/// One match result: the home club, the away club, the goals.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchResult {
    pub home: String,
    pub away: String,
    pub home_goals: u8,
    pub away_goals: u8,
}

/// The League Cup Round 1's recorded results and Blackburn's fixture.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeagueCup {
    pub results: Vec<MatchResult>,
    pub blackburn: CupBlackburn,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CupBlackburn {
    pub opponent: String,
    pub venue: String,
    pub score: [u8; 2],
    pub scorers: Vec<CupScorerEvent>,
    pub attendance: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CupScorerEvent {
    pub name: String,
    pub minute: u8,
}

/// The campaign's recorded goal event (the competition, the match, the
/// scorer).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalEvent {
    pub competition: String,
    #[serde(default)]
    pub match_no: Option<u8>,
    pub name: String,
}

/// The computed row (the recorded rows are the evidence; the computation
/// follows the decoded walk - archaeology F147 - and every row matches the
/// recorded one, T148).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComputedRow {
    pub stat: String,
    pub club: String,
    pub count: u32,
    pub matches_recorded: bool,
}

impl Evidence {
    pub fn pinned() -> Result<Self, String> {
        let raw = include_bytes!("../fixtures/statistics-evidence.json");
        if format!("{:x}", Sha256::digest(raw)) != EVIDENCE_SHA {
            return Err("the statistics evidence's identity differs".into());
        }
        let evidence: Self = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        if evidence.schema != "statistics-evidence/1" {
            return Err("the statistics evidence's schema differs".into());
        }
        Ok(evidence)
    }
}

/// The populated statistics screen: the recorded panels per division.
#[derive(Debug, Clone)]
pub struct Statistics {
    pub evidence: Evidence,
    /// 0 = the Premier division's panels, 1 = Division One's (the witnessed
    /// Down/Enter advance and Up/Delete return).
    pub page: usize,
    world: Option<WorldPanels>,
}

#[derive(Debug, Clone)]
struct WorldPanels {
    names: Vec<String>,
    panels: Vec<DivisionPanels>,
}

impl Default for Statistics {
    fn default() -> Self {
        Self::new()
    }
}

impl Statistics {
    pub fn new() -> Self {
        let evidence = Evidence::pinned().unwrap_or_else(|_| Evidence {
            schema: "statistics-evidence/1".into(),
            research_commit: String::new(),
            club_view_commit: None,
            sources: BTreeMap::new(),
            rounds: Vec::new(),
            cup: LeagueCup {
                results: Vec::new(),
                blackburn: CupBlackburn {
                    opponent: String::new(),
                    venue: String::new(),
                    score: [0; 2],
                    scorers: Vec::new(),
                    attendance: 0,
                },
            },
            blackburn_goal_events: Vec::new(),
            team_stats_computed: Vec::new(),
            team_stats_note: String::new(),
            recorded_statistics: BTreeMap::new(),
            evidence: String::new(),
        });
        Self {
            evidence,
            page: 0,
            world: None,
        }
    }

    /// [designed:T165] A loaded world renders its own five league divisions.
    /// The two pinned native pages remain byte-for-byte the old evidence path.
    pub fn for_campaign(campaign: &onenil_campaign::Campaign) -> Self {
        let mut statistics = Self::new();
        statistics.world = campaign.world().map(|world| {
            let mut names = Vec::new();
            let mut panels = Vec::new();
            for division in 1..=5u8 {
                names.push(world.league.division_name(division));
                let block_start = 1 + 16 * usize::from(division - 1);
                let (_, scorers) = world.top_scorers(block_start);
                let top_scorers = scorers
                    .into_iter()
                    .map(|player| TopScorer {
                        role_glyph: String::new(),
                        name: world.label(player),
                        team: world.club_name(world.club_of(player)),
                        goals: world.count(player),
                    })
                    .collect();
                let ordered: Vec<_> = world.table_order()[block_start - 1..block_start + 15]
                    .iter()
                    .map(|&club| (world.club_name(club), world.league_row(club)))
                    .collect();
                let team_stats = onenil_campaign::statistics::team_statistics(&ordered)
                    .into_iter()
                    .map(|row| StatRow {
                        stat: row.stat.into(),
                        club: row.club,
                        count: u32::from(row.count),
                    })
                    .collect();
                let form = world
                    .form_rows(division)
                    .into_iter()
                    .zip([
                        "Consecutive wins",
                        "Consecutive defeats",
                        "Games without a win",
                        "Games without defeat",
                    ])
                    .filter(|((club, _), _)| *club != 0)
                    .map(|((club, count), stat)| StatRow {
                        stat: stat.into(),
                        club: world.club_name(club),
                        count: u32::from(count),
                    })
                    .collect();
                panels.push(DivisionPanels {
                    top_scorers,
                    team_stats,
                    form,
                });
            }
            WorldPanels { names, panels }
        });
        statistics
    }

    pub fn division_name(&self) -> &str {
        if let Some(world) = &self.world {
            return world
                .names
                .get(self.page)
                .map_or("PREMIER LEAGUE", String::as_str);
        }
        let names = ["PREMIER LEAGUE", "DIVISION ONE"];
        names.get(self.page).copied().unwrap_or("PREMIER LEAGUE")
    }

    pub fn panels(&self) -> Option<&DivisionPanels> {
        if let Some(world) = &self.world {
            return world.panels.get(self.page);
        }
        let names = ["PREMIER LEAGUE", "DIVISION ONE"];
        let key = names.get(self.page).copied().unwrap_or("PREMIER LEAGUE");
        self.evidence.recorded_statistics.get(key)
    }

    pub fn key(&mut self, key: crate::controller::Key) -> crate::other_teams::Action {
        use crate::controller::Key;
        match key {
            // [confirmed:T54 W056] Down/Enter advance the division; Up/Delete
            // return; Escape exits.
            Key::Down | Key::Enter => {
                let divisions = self.world.as_ref().map_or(2, |world| world.panels.len());
                if self.page + 1 < divisions {
                    self.page += 1;
                }
                crate::other_teams::Action::None
            }
            Key::Up | Key::Delete => {
                self.page = self.page.saturating_sub(1);
                crate::other_teams::Action::None
            }
            Key::Escape => crate::other_teams::Action::Leave,
            _ => crate::other_teams::Action::None,
        }
    }
}
