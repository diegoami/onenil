//! [confirmed: archaeology F160 §1, `runtime/emul/oracle.py`; F03; F167, F175] The machine: the whole data
//! segment after boot and load, carried from week to week (T240).
//!
//! [confirmed: F160 §1] After a load, memory is the league file overlaid by the save's blocks, on a start
//! state the original reached by booting. The data segment (`DS = 0x2864`, 64 K) of that state is, byte for
//! byte (`tools/machine_check.py`):
//! 1. the executable's initialised data, `DS:0000-A52F` (T237: read from the player's `1-0.EXE`, never embedded);
//! 2. the league file's blocks that live in the segment itself (R04 `D790`, R05 `DCE6`, R16 `D886`, R18 `DA96`);
//! 3. the save's blocks that live in the segment itself (R24 `DCD8`, R25 `DCDA`, R33 `D7D6`, R34 `DCA6`, R35
//!    `DCAE`, R37 `DCBA`, R47 `D936`, R48 `D9E6`, R50 `DCE0`) and the RNG seed word at `DS:A51C` (R38, `[DS:DE84]`
//!    points there);
//! 4. the boot path's own writes, which this crate has not ported: `docs/season/T240.md` lists each region with
//!    what it is and the archaeology prerequisite that reads its writer. They read as zero here.
//!
//! The far blocks (`[DS:xxxx]` cells: players, clubs, calendar ...) are `GuestWorld`'s regions; the heap
//! addresses the original gave them are not kept (a region is addressed by its key).
//! [designed] A save block of the segment is read and written *through* the world's region, so the world stays
//! the one authority for a save (T166's writer) and the machine cannot drift from it.

use crate::{GameRng, Inputs, Unported, WeekReport};
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};
use onenil_campaign::world::League;
use std::sync::Arc;

/// The data segment is 64 K.
pub const DS_SIZE: usize = 0x10000;
/// The executable's initialised part of it.
pub const DS_INIT: usize = 0xA530;
/// `DS:A51C`: the RNG seed word (`[DS:DE84]` points at it).
pub const SEED_AT: usize = 0xA51C;

/// The save blocks that live in the data segment: `(DS offset, region)`.
const SAVE_DIRECT: [(usize, Region); 9] = [
    (0xDCD8, Region::HeaderByte),
    (0xDCDA, Region::HeaderYear),
    (0xD7D6, Region::TableOrder),
    (0xDCA6, Region::Dca6),
    (0xDCAE, Region::Dcae),
    (0xDCBA, Region::HumanClubs),
    (0xD936, Region::D936),
    (0xD9E6, Region::D9e6),
    (0xDCE0, Region::Dce0),
];

/// The league blocks that live in the data segment: `(DS offset, block)`.
const LEAGUE_DIRECT: [(usize, LeagueRegion); 4] = [
    (0xD790, LeagueRegion::PoolSize),
    (0xDCE6, LeagueRegion::DivisionNames),
    (0xD886, LeagueRegion::ClubBlockC),
    (0xDA96, LeagueRegion::ClubBlock528),
];

/// The league blocks a week reads.
const WEEK_BLOCKS: [LeagueRegion; 9] = [
    LeagueRegion::PoolSize,
    LeagueRegion::DivisionNames,
    LeagueRegion::ClubNames,
    LeagueRegion::ClubBlockA,
    LeagueRegion::NamePool,
    LeagueRegion::NameOffsets,
    LeagueRegion::PlayerBlockB,
    LeagueRegion::ClubBlockC,
    LeagueRegion::ClubBlock528,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// The world: a save's far blocks and its blocks of the segment (the authority for both).
    pub world: GuestWorld,
    ds: Vec<u8>,
}

impl Machine {
    /// Boot state, then the league file, then the save (F160 §1). Refuses what `GuestWorld::load` refuses, and
    /// an executable whose image does not hold the initialised segment.
    pub fn load(exe: Arc<Exe>, league: League, save: Vec<u8>) -> Result<Self, String> {
        let init = exe
            .ds(0, DS_INIT)
            .ok_or("the executable's image does not hold the initialised data segment")?
            .to_vec();
        let world = GuestWorld::load(save, league)?.with_exe(exe);
        // [designed: T240] every block a week reads must be there: a damaged file is refused, not met by a panic.
        // R20 is read by a new game only, which asks for it itself.
        if WEEK_BLOCKS
            .iter()
            .any(|&block| world.try_league_region(block).is_none())
        {
            return Err("the league file is cut short".into());
        }
        // [designed: T207] the screen pages follow the segment (`native::run`): the watched match reads its pitch
        let mut ds = vec![0u8; DS_SIZE + onenil_engine::watched_compiled::native::SCREENS_LEN];
        ds[..DS_INIT].copy_from_slice(&init);
        for (at, block) in LEAGUE_DIRECT {
            let bytes = world.league_region(block);
            ds[at..at + bytes.len()].copy_from_slice(bytes);
        }
        Ok(Self { world, ds })
    }

    /// The save block of the segment that holds `offset`, if it is one: its region and the offset inside.
    fn route(offset: usize) -> Option<(Region, usize)> {
        for (at, region) in SAVE_DIRECT {
            if (at..at + region.size()).contains(&offset) {
                return Some((region, offset - at));
            }
        }
        (SEED_AT..SEED_AT + 2)
            .contains(&offset)
            .then(|| (Region::Seed, offset - SEED_AT))
    }

    pub fn u8(&self, offset: usize) -> u8 {
        match Self::route(offset) {
            Some((region, at)) => self.world.u8(region, at),
            None => self.ds[offset],
        }
    }

    pub fn set_u8(&mut self, offset: usize, value: u8) {
        match Self::route(offset) {
            Some((region, at)) => self.world.set_u8(region, at, value),
            None => self.ds[offset] = value,
        }
    }

    pub fn u16(&self, offset: usize) -> u16 {
        u16::from_le_bytes([self.u8(offset), self.u8(offset + 1)])
    }

    pub fn set_u16(&mut self, offset: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.set_u8(offset, lo);
        self.set_u8(offset + 1, hi);
    }

    pub fn i16(&self, offset: usize) -> i16 {
        self.u16(offset) as i16
    }

    /// The whole segment as the machine holds it (the world's blocks read through).
    pub fn ds_image(&self) -> Vec<u8> {
        (0..DS_SIZE).map(|at| self.u8(at)).collect()
    }

    /// One week of the original (`01EF:4D08`), the machine carried: what a week leaves in the segment is
    /// there for the next one.
    pub fn advance(&mut self, rng: &mut GameRng, inputs: &Inputs) -> Result<WeekReport, Unported> {
        self.advance_with_substitution_rules(rng, inputs, crate::SubstitutionRules::Original)
    }

    /// One week using the selected substitution rules.
    pub fn advance_with_substitution_rules(
        &mut self,
        rng: &mut GameRng,
        inputs: &Inputs,
        substitutions: crate::SubstitutionRules,
    ) -> Result<WeekReport, Unported> {
        let mut hooks = crate::week::hooks::MachineHooks {
            ds: &mut self.ds,
            shown: false,
            substitutions,
        };
        let report = crate::week::advance_with(&mut self.world, rng, inputs, &mut hooks)?;
        if let Some(skills) = crate::ask::shown_player_panel() {
            self.set_u8(0x9A2A, u8::from(skills));
        }
        Ok(report)
    }
}
