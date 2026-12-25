//! [confirmed:archaeology F147, `runs/T147/check.py`] The decoded
//! team-statistics walk reproduces the eight recorded W056 rows exactly from
//! the evidence fixture's results grids, walked in the league table's
//! position order (the campaign's own decoded comparator sorts them, and its
//! order matches the witnessed automatic table). The naive rule - the
//! results-appearance order with first-extreme ties and the draws column
//! read as defeats, the evidence fixture's old computed artifact - diverges
//! in exactly the three rows the artifact recorded; that failure is the
//! before-state the decoded walk fixes.
use onenil_campaign::league_table::{self, OrderRow, Row};
use onenil_campaign::statistics::{
    form_round_order, form_statistics, team_statistics, TeamStatRow,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Evidence {
    rounds: Vec<Round>,
    recorded_statistics: Recorded,
}

#[derive(Deserialize)]
struct Round {
    results: Vec<Score>,
}

#[derive(Deserialize)]
struct Score {
    home: String,
    away: String,
    home_goals: u8,
    away_goals: u8,
}

#[derive(Deserialize)]
struct Recorded {
    #[serde(rename = "PREMIER LEAGUE")]
    premier: Panels,
}

#[derive(Deserialize)]
struct Panels {
    team_stats: Vec<RecordedRow>,
    form: Vec<RecordedRow>,
}

#[derive(Deserialize)]
struct RecordedRow {
    stat: String,
    club: String,
    count: u32,
}

const EVIDENCE: &str = include_str!("../../desktop/faithful/fixtures/statistics-evidence.json");

/// The witnessed table order (archaeology T54 step-0118, the automatic
/// table after league four, positions 1..=16).
const WITNESSED_ORDER: [&str; 16] = [
    "Liverpool",
    "Q.P.R",
    "Manchester Utd",
    "Newcastle Utd",
    "Leeds Utd",
    "Wimbledon",
    "Nottingham F",
    "Coventry City",
    "Tottenham H",
    "Blackburn R",
    "Southampton",
    "Chelsea",
    "Everton",
    "Sheffield Wed",
    "West Ham Utd",
    "Arsenal",
];

/// The fixture's old computed artifact (the naive rule): the three rows it
/// recorded as diverging from the screen. The import's computed dict read
/// both defeat categories over the draws columns ('hd'/'ad') and tied in
/// the results-appearance order.
const NAIVE_DIVERGENCES: [(&str, &str, u32); 3] = [
    ("Worst attack", "Arsenal", 2),
    ("Most home defeats", "Chelsea", 2),
    ("Most away defeats", "Nottingham F", 2),
];

fn evidence() -> Evidence {
    serde_json::from_str(EVIDENCE).unwrap()
}

/// The per-club league rows from the four rounds' grids: played, the home
/// and away win/draw/loss counts, goals for and against.
fn accumulate(rounds: &[Round]) -> Vec<(String, Row)> {
    let mut order: Vec<String> = Vec::new();
    let mut rows: std::collections::BTreeMap<String, Row> = std::collections::BTreeMap::new();
    for round in rounds {
        for score in &round.results {
            for club in [&score.home, &score.away] {
                if !rows.contains_key(club) {
                    order.push(club.clone());
                    rows.insert(
                        club.clone(),
                        Row {
                            played: 0,
                            points: 0,
                            home: [0; 3],
                            away: [0; 3],
                            goals_for: 0,
                            goals_against: 0,
                        },
                    );
                }
            }
            let (home, away) = (score.home.clone(), score.away.clone());
            {
                let row = rows.get_mut(&home).unwrap();
                row.played += 1;
                row.goals_for += u16::from(score.home_goals);
                row.goals_against += u16::from(score.away_goals);
                match score.home_goals.cmp(&score.away_goals) {
                    std::cmp::Ordering::Greater => row.home[0] += 1,
                    std::cmp::Ordering::Equal => row.home[1] += 1,
                    std::cmp::Ordering::Less => row.home[2] += 1,
                }
            }
            {
                let row = rows.get_mut(&away).unwrap();
                row.played += 1;
                row.goals_for += u16::from(score.away_goals);
                row.goals_against += u16::from(score.home_goals);
                match score.away_goals.cmp(&score.home_goals) {
                    std::cmp::Ordering::Greater => row.away[0] += 1,
                    std::cmp::Ordering::Equal => row.away[1] += 1,
                    std::cmp::Ordering::Less => row.away[2] += 1,
                }
            }
        }
    }
    order
        .into_iter()
        .map(|club| {
            let row = rows.get(&club).unwrap().clone();
            (club, row)
        })
        .collect()
}

#[test]
fn the_decoded_walk_reproduces_the_recorded_team_statistics() {
    let evidence = evidence();
    let accumulation = accumulate(&evidence.rounds);
    // The decoded comparator sorts the standings; its order must be the
    // witnessed automatic table's.
    let order_rows: Vec<OrderRow> = accumulation
        .iter()
        .map(|(club, row)| OrderRow {
            club: club.clone(),
            pts: u8::from(row.home[0]) * 2
                + u8::from(row.home[1])
                + u8::from(row.away[0]) * 2
                + u8::from(row.away[1]),
            goals_for: row.goals_for,
            goals_against: row.goals_against,
            position: 0,
        })
        .collect();
    let order = league_table::order_division(&order_rows);
    let derived: Vec<&str> = order.iter().map(|(club, _)| *club).collect();
    assert_eq!(
        derived, WITNESSED_ORDER,
        "the decoded order differs from the witnessed table"
    );
    // The walk in that order reproduces the recorded panel exactly.
    let ordered: Vec<(String, Row)> = order
        .iter()
        .map(|(club, _)| {
            let (_, row) = accumulation.iter().find(|(name, _)| name == club).unwrap();
            ((*club).to_string(), row.clone())
        })
        .collect();
    let got = team_statistics(&ordered);
    let recorded = &evidence.recorded_statistics.premier.team_stats;
    assert_eq!(got.len(), recorded.len(), "the row count differs");
    for (got_row, want) in got.iter().zip(recorded.iter()) {
        assert_eq!(got_row.stat, want.stat, "the category differs");
        assert_eq!(got_row.club, want.club, "{}: the club differs", want.stat);
        assert_eq!(
            u32::from(got_row.count),
            want.count,
            "{}: the count differs",
            want.stat
        );
    }
}

#[test]
fn the_naive_walk_diverges_exactly_as_the_old_artifact_recorded() {
    // The evidence fixture's old computed artifact: the results-appearance
    // order, first-extreme ties kept, and the home-defeats category reading
    // the draws column. It diverges from the recorded panel in exactly the
    // three rows NAIVE_DIVERGENCES pins - the before-state the decoded walk
    // fixes.
    let evidence = evidence();
    let accumulation = accumulate(&evidence.rounds); // results-appearance order
    let recorded = &evidence.recorded_statistics.premier.team_stats;
    let mut divergences: Vec<(String, String, u32)> = Vec::new();
    for (stat, sense, field, draws_bug) in [
        ("Best attack", "max", "goals_for", false),
        ("Worst attack", "min", "goals_for", false),
        ("Best defence", "min", "goals_against", false),
        ("Worst defence", "max", "goals_against", false),
        ("Most home wins", "max", "home0", false),
        ("Most home defeats", "max", "home1", true), // the draws column read as defeats
        ("Most away wins", "max", "away0", false),
        ("Most away defeats", "max", "away1", true), // the draws column read as defeats
    ] {
        let value = |row: &Row| match field {
            "goals_for" => row.goals_for,
            "goals_against" => row.goals_against,
            "home0" => u16::from(row.home[0]),
            "home1" => u16::from(row.home[1]), // the bug: draws for defeats
            "away0" => u16::from(row.away[0]),
            _ => u16::from(row.away[1]), // the bug: draws for defeats
        };
        let mut best: Option<(&String, u16)> = None;
        for (club, row) in &accumulation {
            let v = value(row);
            let better = match best {
                None => match sense {
                    "max" => v > 0,
                    _ => true,
                },
                Some((_, current)) => {
                    if draws_bug {
                        v > current
                    } else {
                        match sense {
                            "max" => v > current,
                            _ => v < current,
                        }
                    }
                }
            };
            if better {
                best = Some((club, v));
            }
        }
        let (club, count) = best.unwrap();
        let want = recorded.iter().find(|row| row.stat == stat).unwrap();
        if *club != want.club || u32::from(count) != want.count {
            divergences.push((stat.to_string(), club.clone(), u32::from(count)));
        }
    }
    let divergences: Vec<(String, String, u32)> = divergences
        .into_iter()
        .map(|(stat, club, count)| (stat, club, count))
        .collect();
    let want: Vec<(String, String, u32)> = NAIVE_DIVERGENCES
        .iter()
        .map(|(s, c, n)| (s.to_string(), c.to_string(), *n))
        .collect();
    assert_eq!(divergences, want, "the naive divergence set differs");
}

type Fixture = (String, String, u8, u8);

/// The evidence fixture's rounds as `(home, away, home_goals, away_goals)`.
fn rounds_of(evidence: &Evidence) -> Vec<Vec<Fixture>> {
    evidence
        .rounds
        .iter()
        .map(|round| {
            round
                .results
                .iter()
                .map(|res| {
                    (
                        res.home.clone(),
                        res.away.clone(),
                        res.home_goals,
                        res.away_goals,
                    )
                })
                .collect()
        })
        .collect()
}

/// [confirmed:archaeology T54 step-0090] The round-3 table: the order
/// (`DS:D7D6`, F41) in which round 4's fixtures are listed, by home club.
const ROUND_3_TABLE: [&str; 16] = [
    "Newcastle Utd",
    "Liverpool",
    "Q.P.R",
    "Manchester Utd",
    "Nottingham F",
    "Wimbledon",
    "Leeds Utd",
    "Chelsea",
    "Blackburn R",
    "Tottenham H",
    "Southampton",
    "Coventry City",
    "West Ham Utd",
    "Arsenal",
    "Everton",
    "Sheffield Wed",
];

/// T54's managed club: byte 0x3A of its record is set every week (F158).
const HUMAN: &str = "Blackburn R";

fn rows_as_tuples(rows: &[TeamStatRow]) -> Vec<(String, String, u32)> {
    rows.iter()
        .map(|row| (row.stat.to_string(), row.club.clone(), u32::from(row.count)))
        .collect()
}

#[test]
fn the_form_rows_follow_the_originals_fixture_order() {
    // [confirmed:archaeology F158, F159] round 4's rows are rebuilt from
    // cleared during the round: the flagged fixture (Coventry City v
    // Blackburn R, the human club's) first, then the rest by the home club's
    // round-3 table position; per fixture both counters, then the rows for
    // the home club and the away club, strictly. The ties: Liverpool and
    // Q.P.R (4 wins), Liverpool and Manchester Utd (4 unbeaten), Arsenal,
    // Chelsea and West Ham Utd (4 without a win) - each resolved by the
    // fixture processed first.
    let evidence = evidence();
    let rounds = rounds_of(&evidence);
    let (earlier, last) = rounds.split_at(3);
    let earlier: Vec<Fixture> = earlier.concat();
    let ordered = form_round_order(&last[0], &ROUND_3_TABLE, |club| club == HUMAN);
    let homes: Vec<&str> = ordered.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(
        homes,
        [
            "Coventry City",
            "Liverpool",
            "Q.P.R",
            "Manchester Utd",
            "Leeds Utd",
            "Southampton",
            "West Ham Utd",
            "Sheffield Wed"
        ],
        "the processing order differs"
    );
    let got = form_statistics(&earlier, &ordered);
    let want: Vec<(String, String, u32)> = evidence
        .recorded_statistics
        .premier
        .form
        .iter()
        .map(|row| (row.stat.clone(), row.club.clone(), row.count))
        .collect();
    assert_eq!(
        rows_as_tuples(&got),
        want,
        "the form rows differ from the screen's"
    );
}

#[test]
fn the_flagged_fixture_is_processed_first() {
    // [confirmed:archaeology F158, `0AB9:EAB6`] the self-test of T158: two
    // home wins from level counters; the flagged club's match is processed
    // first although its home club is listed later.
    let round: Vec<Fixture> = vec![
        ("A".into(), "B".into(), 1, 0),
        (HUMAN.into(), "C".into(), 1, 0),
    ];
    let table = ["A", "B", HUMAN, "C"];
    let split = form_statistics(&[], &form_round_order(&round, &table, |c| c == HUMAN));
    let plain = form_statistics(&[], &form_round_order(&round, &table, |_| false));
    assert_eq!(split[0].stat, "Consecutive wins");
    assert_eq!(split[0].club, HUMAN);
    assert_eq!(plain[0].club, "A");
}

#[test]
fn the_club_id_order_would_give_manchester_utd_the_unbeaten_row() {
    // #295: in the clubs' id order Manchester Utd (11) precedes Liverpool
    // (107); both reach 4 games without defeat in round 4, so that order
    // gives the row to Manchester Utd, which the screen gives Liverpool.
    let evidence = evidence();
    let rounds = rounds_of(&evidence);
    let earlier: Vec<Fixture> = rounds[..3].concat();
    let mut ordered = form_round_order(&rounds[3], &ROUND_3_TABLE, |club| club == HUMAN);
    let liverpool = ordered.iter().position(|f| f.0 == "Liverpool").unwrap();
    let united = ordered
        .iter()
        .position(|f| f.0 == "Manchester Utd")
        .unwrap();
    let fixture = ordered.remove(united);
    ordered.insert(liverpool, fixture);
    let got = form_statistics(&earlier, &ordered);
    let unbeaten = got
        .iter()
        .find(|row| row.stat == "Games without defeat")
        .unwrap();
    assert_eq!(unbeaten.club, "Manchester Utd");
    assert_eq!(unbeaten.count, 4);
}

#[test]
fn the_witnessed_counters_and_ties_match_f153s_record() {
    // archaeology F153's recorded counters after round four: Liverpool
    // [4, 0, 0, 4] (consecutive wins, consecutive defeats, games without a
    // win, games without defeat), Arsenal [0, 3, 4, 0]. The witnessed
    // state's form ties: Q.P.R also holds a 4-win streak and a 4-match
    // unbeaten run - the recorded rows hold Liverpool, the position order's
    // incumbent.
    let evidence: Evidence = serde_json::from_str(EVIDENCE).unwrap();
    let results: Vec<(String, String, u8, u8)> = evidence
        .rounds
        .iter()
        .flat_map(|round| {
            round
                .results
                .iter()
                .map(|res| {
                    (
                        res.home.clone(),
                        res.away.clone(),
                        res.home_goals,
                        res.away_goals,
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let counters = onenil_campaign::statistics::form_counters(&results);
    let find = |name: &str| {
        counters
            .iter()
            .find(|(club, _)| club == name)
            .map(|(_, c)| c.clone())
            .unwrap()
    };
    let liverpool = find("Liverpool");
    assert_eq!(liverpool.consecutive_wins, 4);
    assert_eq!(liverpool.consecutive_defeats, 0);
    assert_eq!(liverpool.games_without_a_win, 0);
    assert_eq!(liverpool.games_without_defeat, 4);
    let arsenal = find("Arsenal");
    assert_eq!(arsenal.consecutive_wins, 0);
    assert_eq!(arsenal.consecutive_defeats, 3);
    assert_eq!(arsenal.games_without_a_win, 4);
    assert_eq!(arsenal.games_without_defeat, 0);
    // the witnessed ties: Q.P.R's 4-win streak and 4-match unbeaten run
    let qpr = find("Q.P.R");
    assert_eq!(qpr.consecutive_wins, 4);
    assert_eq!(qpr.games_without_defeat, 4);
}
