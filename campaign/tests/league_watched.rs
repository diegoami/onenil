//! [T121] The watched 2-1 commits through its own transaction, once, with the
//! T102 gate totals and the T104 model's watched table; the quick 2-0 stays.
use onenil_campaign::league_campaign::{LeagueSeed, WATCHED_SCORE};
use onenil_campaign::{Campaign, MatchTicket};

const WITNESSED_RETURN: &str = "0AB9:EBE2";

fn pre_week() -> Campaign {
    Campaign::initial_league().expect("the seed's pre-week machine is admitted")
}

fn record(
    campaign: &mut Campaign,
    score: [u16; 2],
    total_in: i32,
    total_out: i32,
    following: &str,
) -> Result<(), String> {
    let ticket: MatchTicket = campaign.match_ticket()?;
    campaign.record_league_watched(
        &ticket,
        score,
        WITNESSED_RETURN,
        total_in,
        total_out,
        0,
        103,
        0,
        following,
        &[],
    )
}

#[test]
fn the_watched_two_one_commits_once_and_reloads() {
    let seed = LeagueSeed::pinned().expect("the league seed is pinned");
    assert_eq!(WATCHED_SCORE, [1, 2]);
    let mut campaign = pre_week();
    record(
        &mut campaign,
        WATCHED_SCORE,
        seed.cash.total_in,
        seed.cash.total_out,
        "Chelsea",
    )
    .expect("the watched result completes the week");
    assert_eq!(campaign.cash, 1_691_393);
    let played = campaign
        .league_played
        .as_ref()
        .expect("the result is recorded");
    assert_eq!(played.score, [1, 2]);
    assert_eq!(played.native_return, WITNESSED_RETURN);
    assert_eq!(played.prepared.name, "Newcastle Utd");
    let bytes = campaign.encode().expect("the watched state encodes");
    let reloaded = Campaign::decode(&bytes).expect("the watched state reloads");
    assert_eq!(reloaded, campaign);
}

#[test]
fn a_second_watched_completion_is_refused() {
    let seed = LeagueSeed::pinned().unwrap();
    let mut campaign = pre_week();
    record(
        &mut campaign,
        WATCHED_SCORE,
        seed.cash.total_in,
        seed.cash.total_out,
        "Chelsea",
    )
    .unwrap();
    assert!(record(
        &mut campaign,
        WATCHED_SCORE,
        seed.cash.total_in,
        seed.cash.total_out,
        "Chelsea"
    )
    .is_err());
}

#[test]
fn a_tampered_watched_score_or_movement_is_refused() {
    let seed = LeagueSeed::pinned().unwrap();
    let mut campaign = pre_week();
    assert!(record(
        &mut campaign,
        [0, 2],
        seed.cash.total_in,
        seed.cash.total_out,
        "Chelsea"
    )
    .is_err());
    assert!(record(
        &mut campaign,
        WATCHED_SCORE,
        seed.cash.total_in + 1,
        seed.cash.total_out,
        "Chelsea"
    )
    .is_err());
    assert!(record(
        &mut campaign,
        WATCHED_SCORE,
        seed.cash.total_in,
        seed.cash.total_out,
        "Wimbledon"
    )
    .is_err());
    assert!(campaign.league_played.is_none());
}

#[test]
fn the_quick_witnessed_two_nil_still_commits() {
    let seed = LeagueSeed::pinned().unwrap();
    let mut campaign = pre_week();
    let ticket = campaign.match_ticket().unwrap();
    campaign
        .record_league_week(
            &ticket,
            [0, 2],
            WITNESSED_RETURN,
            seed.cash.total_in,
            seed.cash.total_out,
            0,
            103,
            0,
            "Chelsea",
            &[],
        )
        .expect("the quick witnessed result still completes");
    assert_eq!(campaign.league_played.unwrap().score, [0, 2]);
}
