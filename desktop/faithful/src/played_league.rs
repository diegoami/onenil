//! [confirmed:archaeology T102/T103/T104] The played round-28 league table and
//! results: T104's captured rows/order and T103's eight results.
//! [designed] Read-only presentation; no new comparator or week.
use onenil_campaign::{league_table, Campaign};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct PlayedRow {
    pub position: u8,
    pub club: String,
    pub row: league_table::Row,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct PlayedLeague {
    pub rows: Vec<PlayedRow>,
    pub results: Vec<league_table::Score>,
}

/// The league campaign after its witnessed week; the unplayed or friendly
/// campaigns return None and keep the T116 screens.
pub fn played_league(campaign: &Campaign) -> Option<PlayedLeague> {
    if !crate::week::is_league(campaign) || campaign.league_played.is_none() {
        return None;
    }
    let round = league_table::LeagueRound::captured().ok()?;
    let order = league_table::OrderWeek::captured(round.match_no).ok()?;
    let rows: std::collections::BTreeMap<String, league_table::Row> =
        round.apply_round().into_iter().collect();
    let mut table = vec![];
    for (club, position) in order.displayed() {
        table.push(PlayedRow {
            position,
            club: club.to_owned(),
            row: rows.get(club)?.clone(),
        });
    }
    Some(PlayedLeague {
        rows: table,
        results: round.results,
    })
}

/// [T121] The watched 2-1 table: the T104 model's projection for the T124
/// witnessed result, shown only when that result is the one recorded.
pub fn played_league_watched(campaign: &Campaign) -> Option<PlayedLeague> {
    if !crate::week::is_league(campaign) {
        return None;
    }
    let played = campaign.league_played.as_ref()?;
    if played.score != onenil_campaign::league_campaign::WATCHED_SCORE {
        return None;
    }
    let watched = league_table::Score {
        home: "Newcastle Utd".into(),
        away: "Blackburn R".into(),
        home_goals: 2,
        away_goals: 1,
    };
    let round = league_table::LeagueRound::captured().ok()?;
    let results = round.watched_results(&watched).ok()?;
    let rows: std::collections::BTreeMap<String, league_table::Row> =
        round.apply_results(&results).into_iter().collect();
    let table = round.watched_table(&watched).ok()?;
    let rows = table
        .iter()
        .map(|(club, position)| {
            Some(PlayedRow {
                position: *position,
                club: club.clone(),
                row: rows.get(club)?.clone(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(PlayedLeague { rows, results })
}

/// [T122] The played round's screens: the watched projection when the watched
/// 2-1 is the recorded result, otherwise the captured quick round. The quick
/// 2-0 campaigns keep the T119/T120 presentation unchanged.
pub fn for_campaign(campaign: &Campaign) -> Option<PlayedLeague> {
    played_league_watched(campaign).or_else(|| played_league(campaign))
}
