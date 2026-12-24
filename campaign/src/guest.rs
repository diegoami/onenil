//! [confirmed:archaeology F03 R01-R51, F05, F156, F160 §1] The guest world: a
//! save and its league file as one mutable memory image, written back byte for
//! byte.
//!
//! [confirmed: F160 §1, `1B55:0CF2`, `0730`, `0C3A`, `091D`] After a load,
//! memory is the league file overlaid by the save's 28 blocks; nothing is
//! derived from them. So the image here is the save's 28 blocks, in F03's
//! order, each at its DS pointer, and the league file's nine blocks the save
//! does not hold (F03 item 8) stay read-only beside it: the league file is
//! never written back.
//! [designed: CLAUDE.md, Architecture] Typed accessors with explicit
//! wrapping, not idiomatic ownership: a week's rules index regions by
//! pointer and record, as the original does.

use crate::exe::Exe;
use crate::world::{League, SAVE_SIZE};
use std::ops::Range;
use std::sync::Arc;

/// The bytes a save shares with its league file (R24/R25 and R03's place).
const HEADER: usize = 3;

/// One of the save's 28 blocks (F03 §"The saved game"), in write order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    /// R24 `DS:DCD8`: the league's first byte (also the league file's R01).
    HeaderByte,
    /// R25 `DS:DCDA`: the year word (the league file's R02).
    HeaderYear,
    /// R26 `[DS:D7BA]`: 3921 players x 8.
    Players8,
    /// R27 `[DS:D7BE]`: 3921 players x 15.
    Players15,
    /// R28 `[DS:D7C2]`: 176 clubs x 62.
    Clubs62,
    /// R29 `[DS:D7C6]`: 176 clubs x 12.
    Clubs12,
    /// R30 `[DS:D7CA]`: 176 clubs x 174 (the calendar).
    Clubs174,
    /// R31 `[DS:D7CE]`: 176 clubs x 58.
    Clubs58,
    /// R32 `[DS:D7D2]`: the game state (byte 0 the week).
    State,
    /// R33 `DS:D7D6`: the clubs in table order.
    TableOrder,
    /// R34 `DS:DCA6`.
    Dca6,
    /// R35 `DS:DCAE`.
    Dcae,
    /// R36 `[DS:DCB6]`.
    Dcb6,
    /// R37 `DS:DCBA`: the human clubs.
    HumanClubs,
    /// R38 `[DS:DE84]`: the RNG seed word (F02 item 4).
    Seed,
    /// R39 `[DS:DCBC]`.
    Dcbc,
    /// R40 `[DS:DCC0]`: 176 clubs x 46.
    Clubs46,
    /// R41 `[DS:DCC4]`: the managers' records.
    Managers,
    /// R42 `[DS:DCC8]`: 1001 x 4.
    Dcc8,
    /// R43 `[DS:DCD4]`: 1001 bytes.
    Dcd4,
    /// R44 `[DS:DCCC]`: 1001 names x 11.
    Names11,
    /// R45 `[DS:DCD0]`: 1001 bytes.
    Dcd0,
    /// R46 `[DS:D7AA]`: the players' initials.
    Initials,
    /// R47 `DS:D936`.
    D936,
    /// R48 `DS:D9E6`.
    D9e6,
    /// R49 `[DS:DCDC]`.
    Dcdc,
    /// R50 `DS:DCE0`: a header byte of the league file (R03).
    Dce0,
    /// R51 `[DS:DCE2]`.
    Dce2,
}

/// The save's blocks in F03's write order (`1B55:091D`).
pub const ORDER: [Region; 28] = [
    Region::HeaderByte,
    Region::HeaderYear,
    Region::Players8,
    Region::Players15,
    Region::Clubs62,
    Region::Clubs12,
    Region::Clubs174,
    Region::Clubs58,
    Region::State,
    Region::TableOrder,
    Region::Dca6,
    Region::Dcae,
    Region::Dcb6,
    Region::HumanClubs,
    Region::Seed,
    Region::Dcbc,
    Region::Clubs46,
    Region::Managers,
    Region::Dcc8,
    Region::Dcd4,
    Region::Names11,
    Region::Dcd0,
    Region::Initials,
    Region::D936,
    Region::D9e6,
    Region::Dcdc,
    Region::Dce0,
    Region::Dce2,
];

impl Region {
    /// The block's size in bytes (F03's table).
    pub const fn size(self) -> usize {
        match self {
            Region::HeaderByte | Region::Dce0 => 1,
            Region::HeaderYear | Region::HumanClubs | Region::Seed => 2,
            Region::Players8 => 31_368,
            Region::Players15 => 58_815,
            Region::Clubs62 => 10_912,
            Region::Clubs12 => 2_112,
            Region::Clubs174 => 30_624,
            Region::Clubs58 => 10_208,
            Region::State => 247,
            Region::TableOrder | Region::D936 | Region::D9e6 => 176,
            Region::Dca6 | Region::Dcae => 8,
            Region::Dcb6 => 96,
            Region::Dcbc => 1_770,
            Region::Clubs46 => 8_096,
            Region::Managers => 188,
            Region::Dcc8 => 4_004,
            Region::Dcd4 | Region::Dcd0 => 1_001,
            Region::Names11 => 11_011,
            Region::Initials => 3_921,
            Region::Dcdc => 464,
            Region::Dce2 => 18_036,
        }
    }

    /// The block's offset in a save: the sum of the sizes before it (F03).
    pub fn offset(self) -> usize {
        let mut at = 0;
        for region in ORDER {
            if region == self {
                return at;
            }
            at += region.size();
        }
        unreachable!("every region is in ORDER")
    }

    /// The block's place in a save.
    pub fn range(self) -> Range<usize> {
        let at = self.offset();
        at..at + self.size()
    }

    /// F03's name for the block ("R26").
    pub fn label(self) -> &'static str {
        match self {
            Region::HeaderByte => "R24",
            Region::HeaderYear => "R25",
            Region::Players8 => "R26",
            Region::Players15 => "R27",
            Region::Clubs62 => "R28",
            Region::Clubs12 => "R29",
            Region::Clubs174 => "R30",
            Region::Clubs58 => "R31",
            Region::State => "R32",
            Region::TableOrder => "R33",
            Region::Dca6 => "R34",
            Region::Dcae => "R35",
            Region::Dcb6 => "R36",
            Region::HumanClubs => "R37",
            Region::Seed => "R38",
            Region::Dcbc => "R39",
            Region::Clubs46 => "R40",
            Region::Managers => "R41",
            Region::Dcc8 => "R42",
            Region::Dcd4 => "R43",
            Region::Names11 => "R44",
            Region::Dcd0 => "R45",
            Region::Initials => "R46",
            Region::D936 => "R47",
            Region::D9e6 => "R48",
            Region::Dcdc => "R49",
            Region::Dce0 => "R50",
            Region::Dce2 => "R51",
        }
    }
}

/// A league-file block the save does not hold (F03 item 8): read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeagueRegion {
    /// R04 `DS:D790`: the pool size N (a word at 4).
    PoolSize,
    /// R05 `DS:DCE6`: seven division names x 16.
    DivisionNames,
    /// R06 `[DS:D7B2]`: 176 club names x 16.
    ClubNames,
    /// R07 `[DS:D7B6]`: 176 bytes.
    ClubBlockA,
    /// R12 `[DS:D7A2]`: the surname pool, N + 1 bytes.
    NamePool,
    /// R13 `[DS:D7A6]`: 3922 offset words.
    NameOffsets,
    /// R15 `[DS:D7AE]`: 3921 bytes.
    PlayerBlockB,
    /// R16 `DS:D886`: 176 bytes.
    ClubBlockC,
    /// R18 `DS:DA96`: 528 bytes.
    ClubBlock528,
    /// R20: 3,920 pairs of bytes (age, base rating), the league file's last 7,840 bytes; the loader `1B55:0730` copies pair `k`
    /// into bytes `+1` and `+3` of the 8-byte record of player `k` [confirmed: archaeology F351, F399 item 4, F411]. R19 (176
    /// bytes) lies between R18 and R20: `R20 = R18 + 528 + 176`, 59,084 in ENGL-94 and 59,114 in ENGL-95 (F03's offset was
    /// ENGL-94's).
    PlayerPairs,
}

const POOL_AT: usize = 16_299;

impl LeagueRegion {
    fn range(self, n: usize) -> Range<usize> {
        let at = match self {
            LeagueRegion::PoolSize => return 4..6,
            LeagueRegion::DivisionNames => return 6..118,
            LeagueRegion::ClubNames => return 118..2_934,
            LeagueRegion::ClubBlockA => return 2_934..3_110,
            LeagueRegion::NamePool => return POOL_AT..POOL_AT + n + 1,
            LeagueRegion::NameOffsets => return POOL_AT + n + 1..POOL_AT + n + 1 + 7_844,
            LeagueRegion::PlayerBlockB => POOL_AT + n + 1 + 7_844 + 3_921,
            LeagueRegion::ClubBlockC => POOL_AT + n + 1 + 7_844 + 3_921 * 2,
            LeagueRegion::ClubBlock528 => POOL_AT + n + 1 + 7_844 + 3_921 * 2 + 176 * 2,
            LeagueRegion::PlayerPairs => POOL_AT + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 176,
        };
        let len = match self {
            LeagueRegion::PlayerBlockB => 3_921,
            LeagueRegion::ClubBlockC => 176,
            LeagueRegion::PlayerPairs => 7_840,
            _ => 528,
        };
        at..at + len
    }
}

/// A save and its league file as one mutable image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestWorld {
    image: Vec<u8>,
    league: League,
    exe: Option<Arc<Exe>>,
}

impl GuestWorld {
    /// Refuses a save of another size, and a league file whose header the save
    /// does not carry (F156).
    pub fn load(save: Vec<u8>, league: League) -> Result<Self, String> {
        if save.len() != SAVE_SIZE {
            return Err(format!(
                "a 96 save is {} bytes, not {}",
                SAVE_SIZE,
                save.len()
            ));
        }
        if save[..HEADER] != league.bytes()[..HEADER] {
            return Err("the league file is not the one the save names".into());
        }
        Ok(Self {
            image: save,
            league,
            exe: None,
        })
    }

    /// [designed: T237, CLAUDE.md rule 17] Attach the player's own `1-0.EXE`: the rules that read
    /// tables of the data segment read them through [`GuestWorld::ds`], never from a copy of theirs.
    pub fn with_exe(mut self, exe: Arc<Exe>) -> Self {
        self.exe = Some(exe);
        self
    }

    /// The executable, when one is attached.
    pub fn exe(&self) -> Option<&Exe> {
        self.exe.as_deref()
    }

    /// `len` bytes of the executable's initialised data segment from `DS:offset` (None without an
    /// executable, or beyond the initialised part).
    pub fn ds(&self, offset: usize, len: usize) -> Option<&[u8]> {
        self.exe.as_deref()?.ds(offset, len)
    }

    /// The league file, read-only.
    pub fn league(&self) -> &League {
        &self.league
    }

    /// The whole image as a save is laid out.
    pub fn image(&self) -> &[u8] {
        &self.image
    }

    /// The whole image, mutable (a game RNG at `Region::Seed.offset()` draws through it).
    pub fn image_mut(&mut self) -> &mut [u8] {
        &mut self.image
    }

    /// A block, read-only.
    pub fn region(&self, region: Region) -> &[u8] {
        &self.image[region.range()]
    }

    /// A block, mutable: the week writes here.
    pub fn region_mut(&mut self, region: Region) -> &mut [u8] {
        &mut self.image[region.range()]
    }

    /// [designed: T240] `league_region`, or `None` when the file ends before the block does (a damaged file).
    pub fn try_league_region(&self, region: LeagueRegion) -> Option<&[u8]> {
        let data = self.league.bytes();
        let n = usize::from(u16::from_le_bytes([data[4], data[5]]));
        data.get(region.range(n))
    }

    /// A league-only block (never written back).
    pub fn league_region(&self, region: LeagueRegion) -> &[u8] {
        let data = self.league.bytes();
        let n = usize::from(u16::from_le_bytes([data[4], data[5]]));
        &data[region.range(n)]
    }

    /// [confirmed: F491 item 3.3, F668] a player's nationality `[DS:D7AE] + id`, which the original changes in memory alone
    /// (a youth hired at a club abroad): it holds until the league file is read again, so a world carried from week to week
    /// keeps it and a save does not hold it.
    pub fn set_nationality(&mut self, id: usize, country: u8) {
        let n = usize::from(u16::from_le_bytes([
            self.league.bytes()[4],
            self.league.bytes()[5],
        ]));
        let region = LeagueRegion::PlayerBlockB.range(n);
        assert!(id < region.len(), "a player past the league's block");
        self.league.set_byte(region.start + id, country);
    }

    pub fn u8(&self, region: Region, at: usize) -> u8 {
        self.region(region)[at]
    }

    pub fn set_u8(&mut self, region: Region, at: usize, value: u8) {
        self.region_mut(region)[at] = value;
    }

    pub fn u16(&self, region: Region, at: usize) -> u16 {
        let b = self.region(region);
        u16::from_le_bytes([b[at], b[at + 1]])
    }

    pub fn set_u16(&mut self, region: Region, at: usize, value: u16) {
        self.region_mut(region)[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }

    pub fn i16(&self, region: Region, at: usize) -> i16 {
        self.u16(region, at) as i16
    }

    pub fn set_i16(&mut self, region: Region, at: usize, value: i16) {
        self.set_u16(region, at, value as u16);
    }

    pub fn i32(&self, region: Region, at: usize) -> i32 {
        let b = self.region(region);
        i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
    }

    pub fn set_i32(&mut self, region: Region, at: usize, value: i32) {
        self.region_mut(region)[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    /// `u8` at `at` wrapping-added with `delta` (the original's byte arithmetic).
    pub fn add_u8(&mut self, region: Region, at: usize, delta: u8) {
        let value = self.u8(region, at).wrapping_add(delta);
        self.set_u8(region, at, value);
    }

    /// `1B55:091D`: the 28 blocks written in F03's order.
    pub fn to_save_bytes(&self) -> Vec<u8> {
        self.to_save_bytes_in(&ORDER)
    }

    /// The same writer with the block order given: the test of the order
    /// (a writer with two blocks swapped differs from the original's).
    pub fn to_save_bytes_in(&self, order: &[Region]) -> Vec<u8> {
        let mut out = Vec::with_capacity(SAVE_SIZE);
        for &region in order {
            out.extend_from_slice(self.region(region));
        }
        out
    }
}
