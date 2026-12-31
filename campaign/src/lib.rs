//! [confirmed] Research T65 at39e289a: coherent96 SAVE1/ENGL-95 club130, week0.
//! [designed] Native owned state schema; no engine formulas or week progression.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path};
pub mod exe;
pub mod guest;
pub mod league_campaign;
pub mod league_display;
pub mod league_table;
pub mod purchase;
mod result;
pub mod sevilla_week;
pub mod staff;
pub mod statistics;
pub mod storage;
pub mod world;
pub use league_campaign::{CupPlayed, CupScorer, MatchGoal};
pub use result::{
    MatchTicket, PlayedFixture, AUTHENTICATED_WEEK_TOTAL_IN, AUTHENTICATED_WEEK_TOTAL_OUT,
};
const SOURCE_SHA: &str = "ebafc57db43544adcf13d3c002f372e587d8cc201e4a1ae8aa1a74dd37e31483";
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Namespace {
    pub edition: u16,
    pub league: String,
    pub league_year: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Season {
    pub counter: u8,
    pub start_year: u16,
    pub end_year: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manager {
    pub slot: u8,
    pub name_id: u16,
    pub name: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub slot: u8,
    pub club: u16,
    pub opponent: u16,
    pub opponent_name: String,
    pub competition_code: u8,
    pub flags: u8,
    pub venue_code: u8,
    pub opponent_flags: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Availability {
    pub condition_signed: i8,
    pub status_bits: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    pub id: u16,
    pub name: String,
    pub age: u8,
    pub current_position: u8,
    pub club_position: u8,
    pub individual_instructions: u8,
    pub availability: Availability,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Club {
    pub id: u16,
    pub name: String,
    pub first_team: [Option<u16>; 20],
    pub reserves: [Option<u16>; 20],
    pub team_instructions: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    pub research_commit: String,
    pub record_sha256: String,
    pub save_sha256: String,
    pub league_sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub schema: String,
    pub version: u32,
    pub origin: Origin,
    pub revision: u64,
    pub namespace: Namespace,
    pub season: Season,
    pub week_index: u8,
    pub manager: Manager,
    pub club: Club,
    pub cash: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub played_fixture: Option<PlayedFixture>,
    /// [designed:T91] The witnessed Sevilla friendly's recorded result, bound
    /// to its week-one context, retained after the witnessed week transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_fixture: Option<PlayedFixture>,
    /// [designed:T108, archaeology T101/T105] The original's pre-advanced
    /// preparation row: the fixture the machine is about to play, published
    /// only in the fields the receipts carry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepared_fixture: Option<crate::league_campaign::PreparedRow>,
    /// [designed:T108] The witnessed league week's recorded result, bound to
    /// its prepared row; the league analogue of played_fixture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub league_played: Option<crate::league_campaign::LeaguePlayed>,
    /// [designed:T109] The second witnessed league result, bound to its own
    /// prepared fixture; the league analogue of second_fixture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_league_played: Option<crate::league_campaign::LeaguePlayed>,
    /// [designed:T113] The third witnessed league result; its week leaves
    /// `next_fixture` without an opponent (the 16-club schedule is complete).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub third_league_played: Option<crate::league_campaign::LeaguePlayed>,
    /// [designed:T127] The one witnessed transfer purchase (archaeology
    /// T125/T126): its terms and whether its week has posted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase: Option<crate::purchase::Purchase>,
    /// [designed:T129] The one witnessed staff hire (archaeology T52).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scout: Option<crate::staff::StaffHire>,
    /// [designed:T144, archaeology T143] The witnessed League Cup Round 1
    /// result: the campaign's fourth played fixture, the statistics unlock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cup_played: Option<crate::league_campaign::CupPlayed>,
    pub next_fixture: Fixture,
    pub players: Vec<Player>,
    /// [designed:T165, rule 17] A loaded original world is the campaign's
    /// authority. The other fields are its checked active-manager projection.
    /// Native JSON never serialises the original files; world export is refused.
    #[serde(skip)]
    world: Option<world::World>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SourceClub {
    pub(crate) id: u16,
    pub(crate) name: String,
    pub(crate) first_team: [u16; 20],
    pub(crate) reserves: [u16; 20],
    pub(crate) team_instructions: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
    pub(crate) schema: String,
    pub(crate) namespace: Namespace,
    pub(crate) season: Season,
    pub(crate) week_index: u8,
    pub(crate) manager: Manager,
    pub(crate) club: SourceClub,
    pub(crate) cash: i32,
    pub(crate) next_fixture: Fixture,
    pub(crate) players: Vec<Player>,
}
fn source_record() -> Result<Value, String> {
    let raw = include_bytes!("../fixtures/research-seed.json");
    if format!("{:x}", Sha256::digest(raw)) != SOURCE_SHA {
        return Err("original seed source identity differs".into());
    }
    serde_json::from_slice(raw).map_err(|e| e.to_string())
}
fn initial_source() -> Result<Source, String> {
    serde_json::from_value(source_record()?["initial"].clone()).map_err(|e| e.to_string())
}
fn origin() -> Origin {
    Origin {
        research_commit: "39e289a393d12ce562ee8b9fba16b413fa17647e".into(),
        record_sha256: SOURCE_SHA.into(),
        save_sha256: "6ef61bcf78af17a78cbbdc50b68839be169552464b4f2ee9eec5ea9b3740bc36".into(),
        league_sha256: "fc4bfa045b71ddede9692f40d6a4c0e3b29cc7334c1ec6e910c275f63f714352".into(),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    First(usize),
    Reserve(usize),
}
impl Campaign {
    /// [designed:T165, rule 17] Replace the seeded state with a player's own
    /// 96 save and matching league. The world remains the authority for every
    /// club and player; these fields project its active manager for old callers.
    pub fn from_world(world: world::World) -> Result<Self, String> {
        let campaign = Self::project_world(world)?;
        campaign.validate()?;
        Ok(campaign)
    }

    fn project_world(world: world::World) -> Result<Self, String> {
        let manager_slot = world.manager_slot();
        let club_id = if manager_slot == 0 {
            0
        } else {
            let humans = world.humans();
            [humans.0, humans.1]
                .get(usize::from(manager_slot - 1))
                .copied()
                .ok_or("active manager is outside the two manager slots")?
        };
        let league_name = world
            .league
            .name()
            .ok_or("the world was not loaded from a named league file")?
            .to_owned();
        let league_year = world.league.year();
        let season_counter = world.season_counter();
        let start_year = league_year
            .checked_add(u16::from(season_counter))
            .and_then(|year| year.checked_sub(2))
            .ok_or("the save's season year is outside the supported domain")?;
        let next = world.next_fixture(club_id);
        let players = if club_id == 0 {
            Vec::new()
        } else {
            world
                .members(club_id)
                .into_iter()
                .map(|id| Player {
                    id,
                    name: world.label(id),
                    age: world.age(id),
                    current_position: world.current_position(id),
                    club_position: world.group(id),
                    individual_instructions: world.individual_instructions(id),
                    availability: Availability {
                        condition_signed: world.condition(id),
                        status_bits: world.status_bits(id),
                    },
                })
                .collect()
        };
        let slots = |words: Vec<u16>| {
            <[Option<u16>; 20]>::try_from(
                words
                    .into_iter()
                    .map(|id| if id == 0 { None } else { Some(id) })
                    .collect::<Vec<_>>(),
            )
            .map_err(|_| "a club list does not hold twenty slots".to_owned())
        };
        Ok(Self {
            schema: "onenil-campaign".into(),
            version: 1,
            origin: Origin {
                research_commit: "runtime:F03/F126/F156/F158/F159".into(),
                record_sha256: String::new(),
                save_sha256: format!("{:x}", Sha256::digest(world.save_bytes())),
                league_sha256: format!("{:x}", Sha256::digest(world.league.bytes())),
            },
            revision: 0,
            namespace: Namespace {
                edition: 96,
                league: league_name,
                league_year,
            },
            season: Season {
                counter: season_counter,
                start_year,
                end_year: start_year + 1,
            },
            week_index: world.week(),
            manager: Manager {
                slot: manager_slot,
                name_id: world.manager_name_id(),
                name: world.manager_name(),
            },
            club: Club {
                id: u16::from(club_id),
                name: if club_id == 0 {
                    String::new()
                } else {
                    world.club_name(club_id)
                },
                first_team: if club_id == 0 {
                    [None; 20]
                } else {
                    slots(world.squad_list(club_id))?
                },
                reserves: if manager_slot == 0 {
                    [None; 20]
                } else {
                    slots(world.human_list(usize::from(manager_slot - 1)))?
                },
                team_instructions: if club_id == 0 {
                    0
                } else {
                    world.team_instructions(club_id)
                },
            },
            cash: if manager_slot == 0 { 0 } else { world.cash() },
            played_fixture: None,
            second_fixture: None,
            prepared_fixture: None,
            league_played: None,
            second_league_played: None,
            third_league_played: None,
            purchase: None,
            scout: None,
            cup_played: None,
            next_fixture: next.map_or_else(
                || Fixture {
                    slot: world.week().saturating_add(1),
                    club: u16::from(club_id),
                    opponent: 0,
                    opponent_name: String::new(),
                    competition_code: 0,
                    flags: 0,
                    venue_code: 0,
                    opponent_flags: 0,
                },
                |(slot, kind, opponent, flags, opponent_flags)| Fixture {
                    slot,
                    club: u16::from(club_id),
                    opponent: u16::from(opponent),
                    opponent_name: world.club_name(opponent),
                    competition_code: kind,
                    flags,
                    venue_code: flags & 0x0F,
                    opponent_flags,
                },
            ),
            players,
            world: Some(world),
        })
    }

    /// The loaded original world, absent for the two legacy native seed lines.
    pub fn world(&self) -> Option<&world::World> {
        self.world.as_ref()
    }

    pub fn is_original_world(&self) -> bool {
        self.world.is_some()
    }

    fn validate_original_world(&self) -> Result<(), String> {
        let world = self.world.as_ref().ok_or("missing original world")?.clone();
        let expected = Self::project_world(world)?;
        if expected == *self {
            Ok(())
        } else {
            Err("the active campaign projection differs from its original world".into())
        }
    }

    pub fn initial() -> Result<Self, String> {
        let s = initial_source()?;
        let c = Self {
            schema: "onenil-campaign".into(),
            version: 1,
            origin: origin(),
            revision: 0,
            cup_played: None,
            namespace: s.namespace,
            season: s.season,
            week_index: s.week_index,
            manager: s.manager,
            club: Club {
                id: s.club.id,
                name: s.club.name,
                first_team: s
                    .club
                    .first_team
                    .map(|id| if id == 0 { None } else { Some(id) }),
                reserves: s
                    .club
                    .reserves
                    .map(|id| if id == 0 { None } else { Some(id) }),
                team_instructions: s.club.team_instructions,
            },
            cash: s.cash,
            next_fixture: s.next_fixture,
            played_fixture: None,
            second_fixture: None,
            prepared_fixture: None,
            league_played: None,
            second_league_played: None,
            third_league_played: None,
            purchase: None,
            scout: None,
            players: s.players,
            world: None,
        };
        c.validate()?;
        Ok(c)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != "onenil-campaign" || self.version != 1 {
            return Err("unsupported native campaign schema/version".into());
        }
        if self.world.is_some() {
            return self.validate_original_world();
        }
        // [designed:T108, archaeology T105 3a0f14d] Two authenticated source
        // lines: the Sevilla research seed and the late-season league seed.
        // The origin identifies the line; everything else is pinned inside its
        // own branch, and neither branch loosens the other's pins.
        if self.origin == crate::league_campaign::league_origin() {
            if self.purchase.is_some() {
                return Err("the witnessed purchase belongs to the friendly line".into());
            }
            return self.validate_league_line();
        }
        let source = initial_source()?;
        if self.origin != origin() || self.namespace != source.namespace {
            return Err("campaign source/league namespace differs".into());
        }
        // [designed:T108] The Sevilla line carries no league field: a save
        // presenting one is a state no native API produced.
        if self.prepared_fixture.is_some()
            || self.league_played.is_some()
            || self.second_league_played.is_some()
            || self.third_league_played.is_some()
        {
            return Err("recorded result has a foreign or invalid fixture/request context".into());
        }
        // [designed:T80, research T82 c13195a] The supported context is the
        // source week and, after the researched friendly-week completion, the
        // authenticated week-one state. [review #176 F1] Both contexts bind
        // every value the research recorded: the source week binds the source
        // cash and fixture whole; the week-one state binds the moved funds
        // (421,491; T81 dc54fe9, the receipt's cash.after) and the complete
        // following fixture (slot 2, Blackburn R, opponent 176, Sevilla,
        // competition 1, flags 0, away; T82 c13195a and the original's W030
        // "away" advertisement). Anything else refuses.
        let week_one_fixture = Fixture {
            slot: 2,
            club: source.club.id,
            opponent: 176,
            opponent_name: "Sevilla".to_owned(),
            competition_code: 1,
            flags: 0,
            venue_code: 0,
            opponent_flags: 0,
        };
        let week_zero = self.week_index == source.week_index
            && self.cash == source.cash
            && self.next_fixture == source.next_fixture;
        // [designed:T129] The same week, its witnessed hire movement.
        let week_one_hired = self.week_index == 1
            && self.scout.as_ref().is_some_and(|h| h.posted)
            && self.cash == crate::staff::ScoutWeek::pinned()?.cash.funds
            && self.next_fixture == week_one_fixture
            && self.played_fixture.is_some();
        // [designed:T127] The same week, its witnessed purchase movement.
        let week_one_purchased = self.week_index == 1
            && self.purchase.as_ref().is_some_and(|p| p.posted)
            && self.cash == crate::purchase::PurchaseWeek::pinned()?.cash.funds
            && self.next_fixture == week_one_fixture
            && self.played_fixture.is_some();
        let week_one = self.week_index == 1
            && self.purchase.as_ref().is_none_or(|p| !p.posted)
            && self.cash == crate::result::WEEK_ONE_CASH
            && self.next_fixture == week_one_fixture
            // [designed:T95; #204] The week-one cash/fixture state is only
            // reachable through the week completion, which requires the recorded
            // first result; a save without it is a state no API produced.
            && self.played_fixture.is_some();
        // [confirmed:archaeology 788b833 T93] The complete week-2 projection.
        let receipt = crate::sevilla_week::SevillaWeek::pinned()?;
        let week_two = self.week_index == 2
            && self.cash as i64
                == receipt.presentation["cash"]["after"]
                    .as_i64()
                    .ok_or("missing week cash")?
            && self.next_fixture == receipt.following_fixture
            && self.played_fixture.is_some()
            && self.second_fixture.is_some()
            && receipt.conditions_match(self);
        if self.season != source.season
            || self.manager != source.manager
            || self.club.id != source.club.id
            || self.club.name != source.club.name
            || !(week_zero || week_one || week_one_purchased || week_one_hired || week_two)
        {
            return Err("campaign context outside the supported saved club/fixture".into());
        }
        if let Some(result) = &self.played_fixture {
            result.validate(self)?;
        }
        if let Some(second) = &self.second_fixture {
            // [designed:T93] History retains the played week-one context after
            // the authenticated transition to management week 2.
            if !matches!(self.week_index, 1 | 2) || self.played_fixture.is_none() {
                return Err(
                    "recorded result has a foreign or invalid fixture/request context".into(),
                );
            }
            second.validate_second(self)?;
            // [designed:T95; #204] The recorded history chain, not just each
            // entry: the second result follows the first, the week transaction's
            // increment is present (week one holds the second result's own
            // increment, week two one more for the completion), and the
            // caller's witnessed conditions are unchanged. Edits before or
            // between the matches raise the revisions legitimately, so these
            // are lower bounds, never equalities.
            let first = self
                .played_fixture
                .as_ref()
                .ok_or("the second result has no preceding result")?;
            if first.request_revision >= second.request_revision {
                return Err("the recorded results are out of their original order".into());
            }
            let week_increment = if self.week_index == 2 { 2 } else { 1 };
            if self.revision < second.request_revision.saturating_add(week_increment) {
                return Err("the completed week's revision is missing".into());
            }
            if !crate::result::witnessed_conditions_match(self)? {
                return Err("the witnessed Sevilla condition outcomes differ".into());
            }
        }
        self.validate_roster_and_players(&source)?;
        self.validate_purchase()?;
        self.validate_staff()
    }

    /// [designed:T127] The shipped source line's own player ids.
    pub(crate) fn source_player_ids() -> Result<Vec<u16>, String> {
        Ok(initial_source()?.players.iter().map(|p| p.id).collect())
    }
    /// The roster and player-record identity checks, shared by both source
    /// lines: the roster carries exactly the source's ids, and every player
    /// record keeps its canonical name and club position.
    fn validate_roster_and_players(&self, source: &Source) -> Result<(), String> {
        let mut expected: BTreeSet<_> = source.players.iter().map(|p| p.id).collect();
        // [designed:T127, archaeology T126] Exactly one witnessed addition:
        // the recorded purchase's own id, and nothing else.
        if let Some(purchase) = self.purchase.as_ref() {
            expected.insert(purchase.player_id);
        }
        let roster: Vec<_> = self
            .club
            .first_team
            .iter()
            .chain(&self.club.reserves)
            .copied()
            .flatten()
            .collect();
        let ids: BTreeSet<_> = roster.iter().copied().collect();
        if roster.len() != ids.len() || ids != expected {
            return Err("duplicate, missing or foreign roster identity".into());
        }
        let player_ids: BTreeSet<_> = self.players.iter().map(|p| p.id).collect();
        if self.players.len() != player_ids.len() || player_ids != expected {
            return Err("duplicate, missing or foreign player record".into());
        }
        for player in &self.players {
            if Some(player.id) == self.purchase.as_ref().map(|p| p.player_id) {
                continue;
            }
            let original = source
                .players
                .iter()
                .find(|p| p.id == player.id)
                .ok_or("unknown player")?;
            if player.name != original.name || player.club_position != original.club_position {
                return Err("canonical player/club-position identity differs".into());
            }
            if player.current_position > 13 {
                return Err("position outside the14 observed role codes".into());
            }
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        if self.world.is_some() {
            return Err("an original-world session has no native JSON export".into());
        }
        self.validate()?;
        serde_json::to_vec_pretty(self).map_err(|e| e.to_string())
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > 1024 * 1024 {
            return Err("campaign file exceeds native size limit".into());
        }
        let c: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        c.validate()?;
        Ok(c)
    }
    pub fn replace_from_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let candidate = Self::decode(bytes)?;
        *self = candidate;
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        storage::load(path)
    }
    pub fn save(&self, path: &Path) -> Result<storage::SaveOutcome, String> {
        storage::save(self, path)
    }
    pub fn at(&self, location: Location) -> Result<Option<u16>, String> {
        match location {
            Location::First(i) => self.club.first_team.get(i),
            Location::Reserve(i) => self.club.reserves.get(i),
        }
        .copied()
        .ok_or_else(|| "roster location outside20slots".into())
    }
    fn put(&mut self, location: Location, value: Option<u16>) {
        match location {
            Location::First(i) => self.club.first_team[i] = value,
            Location::Reserve(i) => self.club.reserves[i] = value,
        }
    }
    fn transaction(
        &mut self,
        edit: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        if self.world.is_some() {
            return Err("an original-world session is read-only in T165".into());
        }
        self.validate()?;
        let mut next = self.clone();
        edit(&mut next)?;
        if next == *self {
            return Ok(());
        }
        next.revision = self
            .revision
            .checked_add(1)
            .ok_or("campaign revision exhausted")?;
        next.validate()?;
        *self = next;
        Ok(())
    }
    pub fn exchange(&mut self, source: Location, destination: Location) -> Result<(), String> {
        self.transaction(|next| {
            let a = next.at(source)?;
            let b = next.at(destination)?;
            if a.is_none() {
                return Err("empty move source".into());
            }
            next.put(source, b);
            next.put(destination, a);
            Ok(())
        })
    }
    pub fn set_position(&mut self, player: u16, position: u8) -> Result<(), String> {
        self.transaction(|next| {
            next.players
                .iter_mut()
                .find(|p| p.id == player)
                .ok_or("unknown player")?
                .current_position = position;
            Ok(())
        })
    }
    pub fn set_instructions(&mut self, player: u16, value: u8) -> Result<(), String> {
        self.transaction(|next| {
            next.players
                .iter_mut()
                .find(|p| p.id == player)
                .ok_or("unknown player")?
                .individual_instructions = value;
            Ok(())
        })
    }
    /// [confirmed] Original96 0AB9:ABD9,232A:0EC4,24BC:042B; W016.
    /// Eligibility is the original club role, not the mutable current role.
    pub fn reposition(&mut self, player: u16) -> Result<(), String> {
        self.transaction(|next| {
            let p = next
                .players
                .iter_mut()
                .find(|p| p.id == player)
                .ok_or("unknown player")?;
            if p.club_position == 0 {
                return Err("Reposition unavailable for a club goalkeeper".into());
            }
            p.current_position = (p.current_position + 1) % 14;
            Ok(())
        })
    }
    /// [confirmed] Original96 0AB9:AC52/C4CD; W016. Under18s cannot restore.
    pub fn restore_club_position(&mut self, player: u16) -> Result<(), String> {
        self.transaction(|next| {
            let p = next
                .players
                .iter_mut()
                .find(|p| p.id == player)
                .ok_or("unknown player")?;
            if p.age < 18 {
                return Err("Club position unavailable below age18".into());
            }
            p.current_position = p.club_position;
            Ok(())
        })
    }
    /// [confirmed] Original96 0AB9:B271,232A:00D5/00F8/011D; W015.
    /// [designed] Only the exercised goalkeeper Positioning action is admitted here.
    pub fn cycle_goalkeeper_positioning(&mut self, player: u16) -> Result<(), String> {
        self.transaction(|next| {
            let club_choice = next.club.team_instructions & 1;
            let p = next
                .players
                .iter_mut()
                .find(|p| p.id == player)
                .ok_or("unknown player")?;
            if p.current_position != 0 {
                return Err("Positioning editor unavailable for this role in this slice".into());
            }
            let bits = p.individual_instructions;
            p.individual_instructions = if bits & 0x10 == 0 {
                (bits | 0x10) & !1
            } else if bits & 1 == 0 {
                bits | 1
            } else {
                (bits & !0x11) | club_choice
            };
            Ok(())
        })
    }
    pub fn source_projection(&self) -> Result<Value, String> {
        self.validate()?;
        let mut players = self.players.clone();
        players.sort_by_key(|p| p.id);
        Ok(
            serde_json::json!({"schema":"original-club-seed/1","namespace":self.namespace,"season":self.season,"week_index":self.week_index,"manager":self.manager,"club":{"id":self.club.id,"name":self.club.name,"first_team":self.club.first_team.map(|p|p.unwrap_or(0)),"reserves":self.club.reserves.map(|p|p.unwrap_or(0)),"team_instructions":self.club.team_instructions},"cash":self.cash,"next_fixture":self.next_fixture,"players":players}),
        )
    }
}
