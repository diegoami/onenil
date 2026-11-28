//! [designed:T121] Print the watched 2-1 table projected from T104's captured round.
use onenil_campaign::league_table::{LeagueRound, Score};

fn main() -> Result<(), String> {
    let round = LeagueRound::captured()?;
    let watched = Score {
        home: "Newcastle Utd".into(),
        away: "Blackburn R".into(),
        home_goals: 2,
        away_goals: 1,
    };
    let rows: std::collections::BTreeMap<String, _> = round
        .apply_results(&round.watched_results(&watched)?)
        .into_iter()
        .collect();
    let table = round.watched_table(&watched)?;
    let rows: Vec<_> = table
        .iter()
        .map(|(club, position)| {
            let row = rows.get(club).ok_or("missing watched row")?;
            Ok(serde_json::json!({
                "position": position,
                "club": club,
                "row": row,
            }))
        })
        .collect::<Result<Vec<_>, &str>>()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "schema": "league-watched-table/1",
            "score": watched,
            "rows": rows,
        }))
        .map_err(|error| error.to_string())?
    );
    Ok(())
}
