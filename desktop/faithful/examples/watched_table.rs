//! [designed:T121] Print the watched 2-1 table model for its fixture.
fn main() -> Result<(), String> {
    let mut campaign = onenil_campaign::Campaign::initial_league()?;
    let ticket = campaign.match_ticket()?;
    campaign.record_league_watched(
        &ticket,
        onenil_campaign::league_campaign::WATCHED_SCORE,
        "0AB9:EBE2",
        726_972,
        80_639,
        0,
        103,
        0,
        "Chelsea",
        &[],
    )?;
    let played = onenil_desktop::played_league::played_league_watched(&campaign)
        .ok_or("missing the watched league model")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&played).map_err(|error| error.to_string())?
    );
    Ok(())
}
