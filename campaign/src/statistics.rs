//! [confirmed:archaeology F147, `runs/T147/check.py`] The original's
//! team-statistics panel: the division's clubs walked in the roster-slot
//! order - proven by F147's re-derivation to be the league table's position
//! order - each category's extreme kept under strict comparisons, so on a
//! tie the first-encountered club holds the row. The eight recorded W056
//! rows re-derive exactly from the committed automatic table; the witnessed
//! ties (Best attack Liverpool/Manchester Utd 13, Most home wins a
//! four-club tie at 2, Most home defeats Everton/West Ham Utd 2, Worst
//! attack and Most away defeats Sheffield Wed/Arsenal 2) all resolve to the
//! higher position.
use crate::league_table::Row;

/// One derived team-statistics row: the screen's category label, the club
/// holding the extreme, and its count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamStatRow {
    pub stat: &'static str,
    pub club: String,
    pub count: u16,
}

#[derive(Clone, Copy)]
enum Sense {
    Max,
    Min,
}

const CATEGORIES: [(&str, Sense, fn(&Row) -> u16); 8] = [
    ("Best attack", Sense::Max, |row| row.goals_for),
    ("Worst attack", Sense::Min, |row| row.goals_for),
    ("Best defence", Sense::Min, |row| row.goals_against),
    ("Worst defence", Sense::Max, |row| row.goals_against),
    ("Most home wins", Sense::Max, |row| u16::from(row.home[0])),
    ("Most home defeats", Sense::Max, |row| u16::from(row.home[2])),
    ("Most away wins", Sense::Max, |row| u16::from(row.away[0])),
    ("Most away defeats", Sense::Max, |row| u16::from(row.away[2])),
];

/// F147's walk: `ordered` is the division's `(club, row)` pairs in the
/// league table's position order. Maxima start at zero and minima at the
/// word's top - the original's running values - so a maximum registers only
/// a positive value, and each update requires a strictly better one: on a
/// tie the first-encountered club holds the row. A category whose extreme
/// never registers draws no row, exactly as the original's zero-club slot
/// skips the draw.
pub fn team_statistics(ordered: &[(String, Row)]) -> Vec<TeamStatRow> {
    let mut rows = Vec::new();
    for (stat, sense, field) in CATEGORIES.iter() {
        let mut holder: Option<(&String, u16)> = None;
        for (club, row) in ordered {
            let value = field(row);
            let better = match holder {
                None => match sense {
                    Sense::Max => value > 0,
                    Sense::Min => true,
                },
                Some((_, current)) => match sense {
                    Sense::Max => value > current,
                    Sense::Min => value < current,
                },
            };
            if better {
                holder = Some((club, value));
            }
        }
        if let Some((club, count)) = holder {
            rows.push(TeamStatRow {
                stat,
                club: club.clone(),
                count,
            });
        }
    }
    rows
}

/// [confirmed:archaeology F153, `runs/T153/check.py`] The current-form
/// panel's rule: each match updates the two clubs' form counters - the
/// winner's consecutive-wins and games-without-defeat counters increment,
/// its consecutive-defeats and games-without-a-win counters reset to zero,
/// the loser mirrored; a draw pairs the without counters' increments with
/// both streaks' resets ([derived] from the witnessed rows). The panel's
/// four rows take each category's strict maximum - ties keep the
/// incumbent's club.
///
/// `results` is the played matches in round order, as `(home, away,
/// home_goals, away_goals)`; `ordered_clubs` is the division's clubs in the
/// round-end pass's iteration order - the caller's [designed] choice, with
/// the witnessed resolutions matching the clubs' id order (the data file's
/// order): the recorded rows hold Liverpool over Q.P.R (Consecutive wins
/// and Games without defeat, both 4) and Arsenal over Chelsea (Games
/// without a win, both 4). The returned rows carry the screen's labels in
/// the recorded order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormCounter {
    pub consecutive_wins: u16,
    pub consecutive_defeats: u16,
    pub games_without_a_win: u16,
    pub games_without_defeat: u16,
}

pub fn form_counters(results: &[(String, String, u8, u8)]) -> Vec<(String, FormCounter)> {
    let mut order: Vec<String> = Vec::new();
    let mut counters: std::collections::BTreeMap<String, FormCounter> =
        std::collections::BTreeMap::new();
    for (home, away, hg, ag) in results {
        for club in [home, away] {
            if !counters.contains_key(club) {
                order.push(club.clone());
                counters.insert(
                    club.clone(),
                    FormCounter {
                        consecutive_wins: 0,
                        consecutive_defeats: 0,
                        games_without_a_win: 0,
                        games_without_defeat: 0,
                    },
                );
            }
        }
        match hg.cmp(ag) {
            std::cmp::Ordering::Greater => {
                let row = counters.get_mut(home).unwrap();
                row.consecutive_wins += 1;
                row.games_without_defeat += 1;
                row.consecutive_defeats = 0;
                row.games_without_a_win = 0;
                let row = counters.get_mut(away).unwrap();
                row.consecutive_defeats += 1;
                row.games_without_a_win += 1;
                row.consecutive_wins = 0;
                row.games_without_defeat = 0;
            }
            std::cmp::Ordering::Less => {
                let row = counters.get_mut(away).unwrap();
                row.consecutive_wins += 1;
                row.games_without_defeat += 1;
                row.consecutive_defeats = 0;
                row.games_without_a_win = 0;
                let row = counters.get_mut(home).unwrap();
                row.consecutive_defeats += 1;
                row.games_without_a_win += 1;
                row.consecutive_wins = 0;
                row.games_without_defeat = 0;
            }
            std::cmp::Ordering::Equal => {
                // the draw path [derived from the witnessed rows]: both
                // without counters increment; both streaks reset
                for club in [home, away] {
                    let row = counters.get_mut(club).unwrap();
                    row.games_without_a_win += 1;
                    row.games_without_defeat += 1;
                    row.consecutive_wins = 0;
                    row.consecutive_defeats = 0;
                }
            }
        }
    }
    order
        .into_iter()
        .map(|club| {
            let counter = counters[&club].clone();
            (club, counter)
        })
        .collect()
}

const FORM_CATEGORIES: [(&str, fn(&FormCounter) -> u16); 4] = [
    ("Consecutive wins", |c| c.consecutive_wins),
    ("Consecutive defeats", |c| c.consecutive_defeats),
    ("Games without a win", |c| c.games_without_a_win),
    ("Games without defeat", |c| c.games_without_defeat),
];

/// The form panel's rows: each category's strict maximum over the clubs in
/// their first-appearance order - ties keep the incumbent (F153's
/// strict-first rule; the witnessed state carries no category tie). A
/// category whose maximum never leaves zero draws no row, exactly as the
/// original's zero-club slot skips the draw.
pub fn form_statistics<S: AsRef<str>>(
    results: &[(String, String, u8, u8)],
    ordered_clubs: &[S],
) -> Vec<TeamStatRow> {
    let counters = form_counters(results);
    let mut rows = Vec::new();
    for (stat, field) in FORM_CATEGORIES.iter() {
        let mut holder: Option<(&str, u16)> = None;
        for club in ordered_clubs {
            let club = club.as_ref();
            let counter = match counters.iter().find(|(name, _)| name == club) {
                Some((_, counter)) => counter,
                None => continue,
            };
            let value = field(counter);
            let better = match holder {
                None => value > 0,
                Some((_, current)) => value > current,
            };
            if better {
                holder = Some((club, value));
            }
        }
        if let Some((club, count)) = holder {
            rows.push(TeamStatRow {
                stat,
                club: club.to_string(),
                count,
            });
        }
    }
    rows
}
