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

// --- the original's own page (T200) ----------------------------------------------------------------------------------------

use crate::original_screen::{club_name, right, Page};
use onenil_campaign::{exe::Exe, guest::Region, world::World};

/// [confirmed: F679 section 1, `01EF:1D88`] the screen opens from the week byte 9.
pub fn locked(world: &World) -> bool {
    world.week() < 9
}

/// The notice of a locked screen (`01EF:1D50`, with the routine's own ending).
pub fn notice(exe: &Exe) -> Option<String> {
    let at = 0x01EF0 + 0x1D50;
    let image = exe.image();
    let length = usize::from(*image.get(at)?);
    let message: String = image
        .get(at + 1..at + 1 + length)?
        .iter()
        .map(|&c| char::from(c))
        .collect();
    Some(format!("{message} : hit any key"))
}

/// [confirmed: listing `01EF:1DCD`-`1DFD`; F679] the division the screen opens on: the human's club's, the first without
/// a club.
pub fn opening(world: &World) -> usize {
    let club = world.managed_club();
    if club == 0 {
        1
    } else {
        usize::from(world.division(club)) + 1
    }
}

/// [confirmed: F679 section 1] the division after `key`, wrapping; `None` when the key leaves.
pub fn turned(division: usize, key: crate::controller::Key) -> Option<usize> {
    use crate::controller::Key;
    Some(match key {
        Key::Escape => return None,
        Key::Enter | Key::Down | Key::Right => division % 5 + 1,
        Key::Up | Key::Left => (division + 3) % 5 + 1,
        Key::Home | Key::PageUp => 1,
        Key::End | Key::PageDown => 5,
        _ => division,
    })
}

/// [confirmed: `01EF:1D7A`, `1C5B`, `19B7`, `198E`; F679, F147, F153] one division's page: twenty scorers on the left,
/// the eight team extremes and the four form rows on the right.
pub fn page(exe: &Exe, world: &World, division: usize) -> Option<Page> {
    if !(1..=5).contains(&division) || !crate::original_screen::whole_league(world) {
        return None;
    }
    let image = world.save_bytes();
    let level = division - 1;
    let first = 16 * level + 1;
    let mut screen = Page::default();
    screen.stored(exe, 0x3376)?;
    screen.stored(exe, 0x6322)?;
    let colour = exe.ds(0xA23C + level, 1)?[0];
    // the league file's names are counted from 0, as the levels are
    let name: Vec<u8> = world
        .league
        .division_name(level as u8)
        .chars()
        .map(|c| c as u8)
        .collect();
    screen.print(1, 41, &name, colour);
    let (_, scorers) = world.top_scorers(first);
    for (&player, row) in scorers.iter().zip(4..) {
        let position = usize::from(world.current_position(player));
        let glyph = exe.ds(0x8716 + position, 1)?;
        // [confirmed: `232A:041B` then `039D`, `0283`] the name and the goals are printed in the glyph's colour
        let colour = exe.ds(0x8708 + position, 1)?[0];
        screen.print(row, 4, glyph, colour);
        let surname: Vec<u8> = world.surname(player).chars().map(|c| c as u8).collect();
        screen.print(row, 6, &surname, colour);
        right(
            &mut screen,
            row,
            36,
            world.count(player).to_string().as_bytes(),
            colour,
        );
        club_name(&mut screen, exe, world, world.club_of(player), row, 18)?;
    }
    team_rows(&mut screen, exe, world, first)?;
    let state = &image[Region::State.offset()..];
    for row in 1..=4 {
        let at = 0x2F + 4 * level + row;
        let club = state[at];
        if club == 0 {
            continue;
        }
        let colour = club_name(&mut screen, exe, world, club, 16 + row, 62)?;
        let count = state[0x43 + 4 * level + row].to_string();
        right(&mut screen, 16 + row, 80, count.as_bytes(), colour);
    }
    Some(screen)
}

/// The eight extremes over the sixteen places from `first`, strict, the first met keeping a tie (`19B7`).
fn team_rows(screen: &mut Page, exe: &Exe, world: &World, first: usize) -> Option<()> {
    let image = world.save_bytes();
    let order = world.table_order();
    // value and club of: best and worst attack, best and worst defence, home wins and defeats, away wins and defeats
    let mut best = [(0u16, 0u8); 8];
    best[1].0 = 0xFF;
    best[2].0 = 0xFF;
    for &club in order.get(first - 1..first + 15)? {
        if club == 0 {
            continue;
        }
        let at = Region::Clubs12.offset() + 12 * (usize::from(club) - 1);
        let record = image.get(at..at + 12)?;
        let goals_for = u16::from_le_bytes([record[8], record[9]]);
        let against = u16::from_le_bytes([record[10], record[11]]);
        let values = [
            goals_for,
            goals_for,
            against,
            against,
            u16::from(record[2]),
            u16::from(record[6]),
            u16::from(record[3]),
            u16::from(record[7]),
        ];
        for (category, (&value, held)) in values.iter().zip(best.iter_mut()).enumerate() {
            let better = if category == 1 || category == 2 {
                value < held.0
            } else {
                value > held.0
            };
            if better {
                *held = (value, club);
            }
        }
    }
    for (row, &(value, club)) in (6..).zip(best.iter()) {
        if club == 0 {
            continue;
        }
        let colour = club_name(screen, exe, world, club, row, 62)?;
        let value = value.to_string();
        right(screen, row, 80, value.as_bytes(), colour);
    }
    Some(())
}
