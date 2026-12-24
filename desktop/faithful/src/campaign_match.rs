//! [derived:T65/T66/T68] The exact supplied campaign owns this fresh match request.
//! [designed] Supported profile chosen from owned campaign; foreign edits refuse before a worker.
use onenil_campaign::Campaign;
use onenil_engine::watched_compiled::prepared::Input;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// The week-0 fresh friendly (research T66/T88), computed live.
    Original,
    /// The week-0 edited friendly (T68/T69), computed live.
    Edited,
    /// [T91] The week-1 witnessed Sevilla friendly: the pinned evidence plays.
    Sevilla,
    /// [T119] The week-54 league machine's Newcastle fixture: the T119
    /// preparation admission, played by the native quick engine (Watch off).
    League,
}

pub const REFUSAL: &str = "Use original team or swap Pearce and Hendry. Reload the original save.";

pub fn profile(campaign: &Campaign) -> Result<Profile, String> {
    campaign.validate()?;
    if campaign.week_index == 2 {
        return Err(onenil_campaign::sevilla_week::THIRD_MATCH_REFUSAL.into());
    }
    if campaign.played_fixture.is_some() {
        if campaign.week_index >= 1 {
            if campaign.second_fixture.is_some() {
                // [T91] The completed fixture replays nothing: the accurate
                // recorded-result refusal before the week transaction.
                return Err("This fixture already has a result.".into());
            }
            // [confirmed:archaeology 3d41a0db T89] The advertised following
            // fixture IS the witnessed Sevilla friendly; validate has already
            // pinned the complete week-one context (cash 421,491, the Sevilla
            // fixture whole). Week 2 is refused above before a worker starts.
            // [designed:T94; #202] Share ticket admission's unchanged-setup
            // gate before any witnessed playback or child process is created.
            // Keep the recorded-result and Celtic refusals above unchanged.
            campaign.match_ticket()?;
            return Ok(Profile::Sevilla);
        }
        return Err("This fixture already has a result.".into());
    }
    // [confirmed:archaeology T100/T119] The league machine's pre-advanced
    // preparation row exists only for the one witnessed week-28 fixture. Other
    // league states have their own transactions and are not admitted here.
    if campaign.prepared_fixture.is_some() {
        if campaign == &Campaign::initial_league()? && campaign.league_played.is_none() {
            return Ok(Profile::League);
        }
        return Err("This league fixture is outside the witnessed week-28 admission.".into());
    }
    let mut initial = Campaign::initial()?;
    if campaign == &initial {
        return Ok(Profile::Original);
    }
    // [confirmed:T69 original keys;T68 full parity] One exact owned edit.
    initial.exchange(
        onenil_campaign::Location::First(1),
        onenil_campaign::Location::First(2),
    )?;
    if campaign == &initial {
        return Ok(Profile::Edited);
    }
    Err(REFUSAL.into())
}

pub fn validate(campaign: &Campaign) -> Result<(), String> {
    profile(campaign).map(|_| ())
}

pub fn metadata() -> Result<Value, String> {
    let raw = include_bytes!("../assets/campaign-match-names.json");
    if format!("{:x}", Sha256::digest(raw))
        != "a9100aabe62c67162a717864392fd8a7c30dd40b4032d5c2665a1253bd6f1d6c"
    {
        return Err("campaign match name identity differs".into());
    }
    serde_json::from_slice(raw).map_err(|error| error.to_string())
}

/// [confirmed:archaeology T117 display-name milestone] The league fixture's
/// club and display names: save id = 1995 league pool index + 1.
pub fn league_metadata() -> Result<Value, String> {
    let raw = include_bytes!("../assets/league-match-names.json");
    if format!("{:x}", Sha256::digest(raw))
        != "9584ca69d01b50c29fa4d1e4e48115aab58a585cc61e5129cff4a4ba6b97c221"
    {
        return Err("league match name identity differs".into());
    }
    let value: Value = serde_json::from_slice(raw).map_err(|error| error.to_string())?;
    if value["schema"] != "league-match-names/1" {
        return Err("league match name schema differs".into());
    }
    Ok(value)
}

/// [T122] The watched league route's display identities: the campaign's own
/// witnessed Blackburn names (the pinned T100 seed) plus the six T117 board
/// names; the club pair follows the prepared fixture, not the following slot.
/// Unwitnessed players stay unnamed here and render by their witnessed ids.
pub fn league_display(campaign: &Campaign) -> Result<(Value, [String; 2]), String> {
    let metadata = league_metadata()?;
    let prepared = campaign
        .prepared_fixture
        .as_ref()
        .ok_or("the league campaign has no prepared fixture")?;
    let club_names = [
        metadata["clubs"][campaign.club.id.to_string()]
            .as_str()
            .ok_or("missing league club name")?
            .to_owned(),
        metadata["clubs"][prepared.opponent.to_string()]
            .as_str()
            .ok_or("missing league opponent name")?
            .to_owned(),
    ];
    let mut players = serde_json::Map::new();
    for player in &campaign.players {
        players.insert(player.id.to_string(), json!(player.name.clone()));
    }
    if let Some(named) = metadata["players"].as_object() {
        for (id, name) in named {
            players.insert(id.clone(), name.clone());
        }
    }
    Ok((Value::Object(players), club_names))
}

/// [T145] The league route's player display names: the campaign's own
/// players, then the witnessed league metadata overlay — the timeline's own
/// naming sources ([T122]), without the prepared-fixture dependency (the
/// prepared fixture may be consumed by full time). An unwitnessed identity
/// stays unnamed and records by its id; fabricated names would be dishonest.
pub fn league_player_names(
    campaign: &Campaign,
) -> Result<std::collections::BTreeMap<u16, String>, String> {
    let metadata = league_metadata()?;
    let mut names = std::collections::BTreeMap::new();
    for player in &campaign.players {
        names.insert(player.id, player.name.clone());
    }
    if let Some(named) = metadata["players"].as_object() {
        for (id, name) in named {
            let id: u16 = id.parse().map_err(|_| "unparsable metadata player id")?;
            let name = name
                .as_str()
                .ok_or("metadata player name is not a string")?
                .to_owned();
            names.insert(id, name);
        }
    }
    Ok(names)
}

pub fn admission(campaign: &Campaign) -> Result<Input, String> {
    let profile = profile(campaign)?;
    // [confirmed:archaeology T100/T119] The league preparation is the whole
    // admitted machine; the campaign must be the pinned pre-week seed, so no
    // campaign edit is applied to the exact fixture.
    if profile == Profile::League {
        if campaign != &Campaign::initial_league()? {
            return Err("the league campaign differs from the pinned pre-week seed".into());
        }
        let source: Value = serde_json::from_str(include_str!(
            "../../../engine/tests/fixtures/league_preparation/admission.json"
        ))
        .map_err(|error| error.to_string())?;
        let support: Value = serde_json::from_str(include_str!(
            "../../../engine/tests/fixtures/league_watched/incoming.json"
        ))
        .map_err(|error| error.to_string())?;
        return serde_json::from_value(json!({
            "preparation": source["input"],
            "support": support["support"],
            "no_pending_key": true
        }))
        .map_err(|error| error.to_string());
    }
    let (source_raw, support_raw) = match profile {
        Profile::Original => (
            include_str!("../../../engine/tests/fixtures/fresh_preparation/admission.json"),
            include_str!("../../../engine/tests/fixtures/fresh_watched/incoming.json"),
        ),
        Profile::Edited => (
            include_str!("../../../engine/tests/fixtures/edited_preparation/admission.json"),
            include_str!("../../../engine/tests/fixtures/edited_watched/incoming.json"),
        ),
        // [designed:T91] The witnessed Sevilla route presents the pinned
        // evidence through the live witnessed session; no preparation input
        // exists for it and none may be synthesized.
        Profile::Sevilla => {
            return Err("the witnessed Sevilla route has no computed preparation".into())
        }
        Profile::League => unreachable!("the league admission returned above"),
    };
    let source: Value = serde_json::from_str(source_raw).map_err(|e| e.to_string())?;
    let support: Value = serde_json::from_str(support_raw).map_err(|e| e.to_string())?;
    let mut input: Input = serde_json::from_value(json!({
        "preparation":source["input"], "support":support["support"], "no_pending_key":true
    }))
    .map_err(|error| error.to_string())?;
    let setup = &mut input.preparation.setup;
    let legacy = &mut setup.legacy;
    let roster = campaign.club.first_team.map(|id| id.unwrap_or(0));
    let club = legacy
        .substitution
        .context
        .clubs
        .iter_mut()
        .find(|club| club.id == campaign.club.id)
        .ok_or("missing active campaign club")?;
    club.roster = roster;
    legacy.history.club = campaign.club.id;
    // [confirmed:T65 fixture layout;T66 E24C] The next fixture slot is the
    // watched preparation week. Other setup scalars remain authenticated inputs.
    legacy.config[0] = campaign.next_fixture.slot;
    for player in &campaign.players {
        let row = legacy
            .players
            .iter_mut()
            .find(|row| row.id == player.id)
            .ok_or("campaign player lacks original preparation input")?;
        row.p8[0] = campaign.club.id as u8;
        row.p8[1] = player.age;
        row.p8[6] = player.current_position;
        row.p8[7] = player.club_position;
        row.p15[8] = player.availability.condition_signed as u8;
        row.p15[10] = player.individual_instructions;
        row.p15[11] = player.availability.status_bits;
    }
    for row in &mut setup.income {
        if row.club == campaign.club.id {
            row.fixture = campaign.next_fixture.competition_code;
            row.fixture_flags = campaign.next_fixture.flags;
        } else if row.club == campaign.next_fixture.opponent {
            row.fixture = campaign.next_fixture.competition_code;
            row.fixture_flags = campaign.next_fixture.opponent_flags;
        } else {
            return Err("foreign campaign fixture preparation input".into());
        }
    }
    let names = metadata()?;
    for player in &campaign.players {
        if names["players"][player.id.to_string()] != player.name {
            return Err("active campaign player/name namespace differs".into());
        }
    }
    Ok(input)
}
