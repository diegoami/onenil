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
    ("Most home defeats", Sense::Max, |row| {
        u16::from(row.home[2])
    }),
    ("Most away wins", Sense::Max, |row| u16::from(row.away[0])),
    ("Most away defeats", Sense::Max, |row| {
        u16::from(row.away[2])
    }),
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
/// both streaks' resets ([derived] from the witnessed rows).
///
/// `results` is the played matches in round order, as `(home, away,
/// home_goals, away_goals)`. The panel's rows are rebuilt each league round
/// in the original's fixture order: `form_round_order` and `form_statistics`.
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

/// [confirmed:archaeology F158, `runs/T158/check.py`; F159] A league round's
/// fixtures in the matchday's processing order. `1B55:421A` lists the home
/// clubs in the round-start table order (`DS:D7D6`, F41: `table_order`).
/// `0AB9:EAB6` walks that list twice: first the fixtures with a flagged club
/// (byte 0x3A of its record: the human club every week, a finalist in the
/// week before a final), then the rest. A fixture whose home club is not in
/// `table_order` is listed after the others, in its given order.
pub fn form_round_order<S: AsRef<str>>(
    round: &[(String, String, u8, u8)],
    table_order: &[S],
    flagged: impl Fn(&str) -> bool,
) -> Vec<(String, String, u8, u8)> {
    let position = |club: &str| {
        table_order
            .iter()
            .position(|listed| listed.as_ref() == club)
            .unwrap_or(table_order.len())
    };
    let mut listed: Vec<&(String, String, u8, u8)> = round.iter().collect();
    listed.sort_by_key(|fixture| position(&fixture.0));
    let (shown, rest): (Vec<_>, Vec<_>) = listed
        .into_iter()
        .partition(|fixture| flagged(&fixture.0) || flagged(&fixture.1));
    shown.into_iter().chain(rest).cloned().collect()
}

/// [confirmed:archaeology F158, F159] The form panel's rows after a league
/// round. The rows are cleared at the week's start (`01EF:4D34–4D53`). The
/// counters run over `earlier` (every result before the round, in round
/// order: `form_counters`). Then, for each of the round's fixtures in
/// processing order (`round_in_order`, from `form_round_order`), `1B55:2301`
/// updates both clubs' counters. `sub_210F` then offers each category's
/// row to the home club and then to the away club, and a row is taken only
/// by a strictly greater count. A category whose count stays zero draws no
/// row, as the original's zero-club slot skips the draw.
pub fn form_statistics(
    earlier: &[(String, String, u8, u8)],
    round_in_order: &[(String, String, u8, u8)],
) -> Vec<TeamStatRow> {
    let mut counters: Vec<(String, FormCounter)> = form_counters(earlier);
    let mut rows: [Option<(String, u16)>; 4] = [None, None, None, None];
    for fixture in round_in_order {
        for (club, counter) in form_counters(std::slice::from_ref(fixture)) {
            let entry = match counters.iter().position(|(name, _)| *name == club) {
                Some(index) => &mut counters[index].1,
                None => {
                    counters.push((club.clone(), zero_counter()));
                    &mut counters.last_mut().unwrap().1
                }
            };
            *entry = step(entry, &counter);
        }
        for club in [&fixture.0, &fixture.1] {
            let counter = &counters.iter().find(|(name, _)| name == club).unwrap().1;
            for (row, (_, field)) in rows.iter_mut().zip(FORM_CATEGORIES.iter()) {
                let value = field(counter);
                if value > row.as_ref().map_or(0, |(_, count)| *count) {
                    *row = Some((club.clone(), value));
                }
            }
        }
    }
    rows.into_iter()
        .zip(FORM_CATEGORIES.iter())
        .filter_map(|(row, (stat, _))| row.map(|(club, count)| TeamStatRow { stat, club, count }))
        .collect()
}

fn zero_counter() -> FormCounter {
    FormCounter {
        consecutive_wins: 0,
        consecutive_defeats: 0,
        games_without_a_win: 0,
        games_without_defeat: 0,
    }
}

/// One match's effect on a club's counters: a counter the match increments
/// (1 in `one`, the counters of that match alone) grows, every other resets.
fn step(before: &FormCounter, one: &FormCounter) -> FormCounter {
    let next = |count: u16, hit: u16| if hit > 0 { count + 1 } else { 0 };
    FormCounter {
        consecutive_wins: next(before.consecutive_wins, one.consecutive_wins),
        consecutive_defeats: next(before.consecutive_defeats, one.consecutive_defeats),
        games_without_a_win: next(before.games_without_a_win, one.games_without_a_win),
        games_without_defeat: next(before.games_without_defeat, one.games_without_defeat),
    }
}
