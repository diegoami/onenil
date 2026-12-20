//! [designed:T80] The authenticated friendly-week receipt (research T81/T82),
//! pinned by digest: the one observed week's cash movement, transfer rows and
//! following fixture. No value here generalises beyond that week.
use onenil_campaign::{
    exe::Exe,
    guest::{GuestWorld, Region},
    world::World,
};
use onenil_season::{guest_rng, week::advance, Inputs};
use serde::Deserialize;
use sha2::{Digest, Sha256};

fn pinned_receipt(text: &str, sha: &str) -> WeekReceipt {
    let digest = format!("{:x}", Sha256::digest(text.as_bytes()));
    assert_eq!(digest, sha, "week receipt identity differs");
    serde_json::from_str(text).expect("the pinned week receipt parses")
}

pub const WEEK_RECEIPT: &str = include_str!("../assets/week-receipt.json");
pub const WEEK_RECEIPT_SHA256: &str =
    "821dd0c1fce2dd5024ec332aa3a3ff7c02bfb53cd37978f9b1991aa958536332";

/// [confirmed:archaeology T102] The witnessed week-28 cash flow and transfer
/// news of the late-season league campaign.
pub const LEAGUE_RECEIPT: &str = include_str!("../assets/league-week-receipt.json");
pub const LEAGUE_RECEIPT_SHA256: &str =
    "f4445d243e67e3bcc1ed693658831bd604bcd5567b9aa29b8edc51d0957b16a3";

/// [confirmed:archaeology T125] The purchase week's own statement: the
/// friendly week with the witnessed purchase staged and completed.
pub const PURCHASE_RECEIPT: &str = include_str!("../assets/purchase-week-receipt.json");
pub const PURCHASE_RECEIPT_SHA256: &str =
    "4237936ae289b562c1ecde3bb766175aeab59c6db1337f12cef31a0c84f6c5ad";

/// [confirmed:archaeology T129] The hire week's own statement: the friendly
/// week with the witnessed scout hire staged and completed (staff salaries
/// 4,236 per F129's rule).
pub const HIRE_RECEIPT: &str = include_str!("../assets/hire-week-receipt.json");
pub const HIRE_RECEIPT_SHA256: &str =
    "cd157fa80015f6a266622f84eec547a19ecfddb3e9d73fb6d1e3970d8a8fc165";

/// The late-season league campaign (prepared or played week 28).
pub fn is_league(campaign: &onenil_campaign::Campaign) -> bool {
    campaign.prepared_fixture.is_some() || campaign.league_played.is_some()
}

pub fn league_receipt() -> WeekReceipt {
    let digest = format!("{:x}", Sha256::digest(LEAGUE_RECEIPT.as_bytes()));
    assert_eq!(
        digest, LEAGUE_RECEIPT_SHA256,
        "league receipt identity differs"
    );
    serde_json::from_str(LEAGUE_RECEIPT).expect("the league receipt parses")
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferRow {
    pub player: String,
    pub from: String,
    pub to: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FollowingFixture {
    pub competition: u8,
    pub opponent: u16,
    pub flags: u8,
    pub name: String,
    pub manager: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceResearch {
    pub session: String,
    pub session_sha256: String,
    pub fixtures: String,
    pub fixtures_sha256: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekReceipt {
    pub schema: String,
    pub source_research: SourceResearch,
    pub club: u16,
    pub manager: u8,
    pub week: WeekIndex,
    pub cash: WeekCash,
    pub transfer_rows: Vec<TransferRow>,
    pub following_fixture: FollowingFixture,
    pub roster_unchanged: bool,
    pub interpretation: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekIndex {
    pub index_before: u8,
    pub index_after: u8,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekCash {
    pub before: i32,
    pub gate_receipts: i32,
    pub prize_money: i32,
    #[serde(default)]
    pub tv_coverage: i32,
    #[serde(default)]
    pub radio_coverage: i32,
    #[serde(default)]
    pub players_sold: i32,
    #[serde(default)]
    pub sponsorship: i32,
    #[serde(default)]
    pub directors_handout: i32,
    pub total_in: i32,
    pub player_salaries: i32,
    pub win_bonuses: i32,
    pub staff_salaries: i32,
    pub ground_maintenance: i32,
    #[serde(default)]
    pub players_bought: i32,
    #[serde(default)]
    pub contracts: i32,
    #[serde(default)]
    pub interest: i32,
    #[serde(default)]
    pub sundries: i32,
    pub total_out: i32,
    pub after: i32,
    pub overdraft_facility: i32,
}
impl WeekReceipt {
    /// [confirmed:archaeology 788b833 T93] Choose the completed match's week
    /// receipt. A persisted second result retains its own receipt after advance.
    /// A staged or posted witnessed purchase makes this the purchase week and a
    /// staged or posted witnessed hire the hire week (T125/T129); both staged
    /// together is unwitnessed, so the plain week's receipt stands and the
    /// campaign's own completion refuses the movement.
    pub fn for_campaign(campaign: &onenil_campaign::Campaign) -> Self {
        if is_league(campaign) {
            league_receipt()
        } else if campaign.second_fixture.is_some() {
            let receipt = onenil_campaign::sevilla_week::SevillaWeek::pinned()
                .expect("the pinned Sevilla week receipt authenticates");
            serde_json::from_value(receipt.presentation).expect("the pinned presentation parses")
        } else if campaign.purchase.is_some() && campaign.scout.is_none() {
            Self::purchase()
        } else if campaign.scout.is_some() && campaign.purchase.is_none() {
            Self::hire()
        } else {
            Self::pinned()
        }
    }

    /// Panic-free construction: the pinned digest guards every field, so a
    /// mismatch is a build/runtime invariant, not a recoverable error.
    pub fn pinned() -> Self {
        let digest = format!("{:x}", Sha256::digest(WEEK_RECEIPT.as_bytes()));
        assert_eq!(digest, WEEK_RECEIPT_SHA256, "week receipt identity differs");
        serde_json::from_str(WEEK_RECEIPT).expect("the pinned week receipt parses")
    }

    /// [confirmed:archaeology T125] The purchase week's own receipt, bound to
    /// the campaign's pinned purchase week (funds 13,751).
    pub fn purchase() -> Self {
        let receipt = pinned_receipt(PURCHASE_RECEIPT, PURCHASE_RECEIPT_SHA256);
        let pinned = onenil_campaign::purchase::PurchaseWeek::pinned()
            .expect("the pinned purchase week authenticates");
        assert_eq!(
            receipt.cash.after, pinned.cash.funds,
            "the purchase receipt's funds differ from the pinned purchase week"
        );
        receipt
    }

    /// [confirmed:archaeology T129] The hire week's own receipt, bound to the
    /// campaign's pinned scout week (funds 391,527).
    pub fn hire() -> Self {
        let receipt = pinned_receipt(HIRE_RECEIPT, HIRE_RECEIPT_SHA256);
        let pinned = onenil_campaign::staff::ScoutWeek::pinned()
            .expect("the pinned scout week authenticates");
        assert_eq!(
            receipt.cash.after, pinned.cash.funds,
            "the hire receipt's funds differ from the pinned scout week"
        );
        receipt
    }
}

/// [designed:T199] PLAY NEXT GAME in a world session: the native week (`season::week::advance`) on a copy of the
/// session's guest image, with the player's own `1-0.EXE` attached when it can be found (the tables of the week are read
/// from it, rule 17). The session's world is replaced only by a week that ran to its end: a week that stops at a routine
/// not ported yet leaves it exactly as it was, and the stop is a stated refusal, never a panic.
/// A second human manager is refused first (owner decision O5: two-manager paths are out of this prototype).
pub fn play_world_week(world: &World, exe: Option<Exe>) -> Result<World, String> {
    let (first, second) = world.humans();
    if first != 0 && second != 0 {
        return Err(
            "Two-manager weeks are not played in this prototype (owner decision O5); nothing changed."
                .into(),
        );
    }
    let mut guest = GuestWorld::load(world.save_bytes().to_vec(), world.league.clone())?;
    if let Some(exe) = exe {
        guest = guest.with_exe(std::sync::Arc::new(exe));
    }
    let mut rng = guest_rng();
    let inputs = Inputs {
        watch_match: false,
        answers: Vec::new(),
    };
    match advance(&mut guest, &mut rng, &inputs) {
        Ok(_) => World::new(guest.image().to_vec(), world.league.clone()),
        Err(stop) => Err(format!(
            "The week stops at {}, which is not ported yet; nothing changed.",
            stop.0
        )),
    }
}

/// [designed:T199] The player's own `1-0.EXE` from the private cache, when there is one.
pub fn cached_exe() -> Option<Exe> {
    Exe::find_cached().and_then(|path| Exe::load(path).ok())
}

/// [designed:T199, owner decision O3] F7 in a world session: the player's DOS `.1-0` written byte for byte from the world's
/// guest image (T166's writer: the 28 blocks in F03's order, which is the image as it stands), through a temporary file and a
/// rename so a failed write leaves the old file whole. The league file is never written (T166's hazard).
pub fn write_world_save(world: &World, path: &std::path::Path) -> Result<(), String> {
    use std::io::Write;
    let bytes = world.save_bytes();
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".new");
    let temporary = std::path::PathBuf::from(temporary);
    let written = std::fs::File::create(&temporary)
        .and_then(|mut file| file.write_all(bytes).and_then(|_| file.sync_all()))
        .and_then(|_| std::fs::rename(&temporary, path));
    written.map_err(|error| {
        let _ = std::fs::remove_file(&temporary);
        format!("cannot write {}: {error}", path.display())
    })
}

/// [confirmed: F248 item 2, `0006:1D1C-1D2A`] after the advance the game saves itself when the byte `+0xF4` of the week-state
/// record `[DS:D7D2]` (the setting Auto save game, F229) is not 0.
pub fn auto_save_on(world: &World) -> bool {
    world
        .save_bytes()
        .get(Region::State.offset() + 0xF4)
        .is_some_and(|&setting| setting != 0)
}
