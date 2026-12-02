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
