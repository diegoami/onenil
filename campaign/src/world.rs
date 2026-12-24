//! [confirmed:archaeology F156, F03 R01-R51, F05] The world of a One-Nil 96
//! save, read from the player's own files: every club and every player
//! (rule 17, iteration 1). Nothing is fitted; every offset is F03's.
//!
//! The league file (read in order; N is the word at 4):
//! - R06: 176 club names, string[15] at 118 (a length byte, then the text).
//! - R12: the surname pool, N + 1 bytes at 16299.
//! - R13: 3922 offset words, so player k's surname is `pool[w[k]..w[k + 1]]`
//!   (`1B55:44DC`).
//!
//! The save (194,426 bytes, fixed offsets):
//! - R26 `[DS:D7BA]`: 3921 × 8 at 3. Byte 0 is the club id (the name index +
//!   1), byte 7 the position group (0 the goalkeeper, F152).
//! - R27 `[DS:D7BE]`: 3921 × 15 at 31371. Byte 5 is the count: goals scored,
//!   or for a goalkeeper conceded (`0AB9:5083`).
//! - R28 `[DS:D7C2]`: 176 × 62 at 90186. Words 0-19 are the squad, byte 0x37
//!   the division.
//! - R32 `[DS:D7D2]` at 144042: byte 0 is the week; +0x58 and +0x80 are the
//!   human managers' twenty-word lists.
//! - R33 `DS:D7D6` at 144289: the 176 clubs in table order.
//! - R37 `DS:DCBA` at 144577: the human clubs.
//! - R46 `[DS:D7AA]` at 171652: the initials.
//!
//! The save names its league file by the header bytes it carries (R24/R25 are
//! the league file's R01/R02).
//!
//! [confirmed:archaeology `docs/campaign-seed.md`, F159] The typed campaign
//! and league accessors below use the same fixed records as the original.

use crate::guest::GuestWorld;
use crate::league_table::Row;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Player ids run 1..PLAYERS; entry 0 is unused (F03 item 4).
pub const PLAYERS: u16 = 3921;
pub const CLUBS: u8 = 176;
pub const SAVE_SIZE: usize = 194_426;

const DIVISION_NAMES: usize = 6;
const CLUB_NAMES: usize = 118;
const POOL: usize = 16_299;
const R26: usize = 3;
const R27: usize = 31_371;
const R28: usize = 90_186;
const R29: usize = 101_098;
const R30: usize = 103_210;
const R31: usize = 133_834;
const R32: usize = 144_042;
const R33: usize = 144_289;
const R37: usize = 144_577;
const R40: usize = 146_351;
const R41: usize = 154_447;
const R44: usize = 159_640;
const R46: usize = 171_652;
const R50: usize = 176_389;
const WEEKS: u8 = 58;
/// The bytes a save shares with its league file (F156: `save[..3]`).
const HEADER: usize = 3;

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// A league file (`ENGL-95.DAT` for every 96 save of the corpus).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct League {
    data: Vec<u8>,
    offsets_at: usize,
    name: Option<String>,
}

impl League {
    pub fn new(data: Vec<u8>) -> Result<Self, String> {
        if data.len() < 6 {
            return Err("a league file holds at least its header".into());
        }
        let n = usize::from(u16::from_le_bytes([data[4], data[5]]));
        let offsets_at = POOL + n + 1;
        if data.len() < offsets_at + 2 * (usize::from(PLAYERS) + 1) {
            return Err("the league file is shorter than its player names".into());
        }
        Ok(Self {
            data,
            offsets_at,
            name: None,
        })
    }

    /// Read a league file, retaining its filename as its namespace identity.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let data = std::fs::read(path)
            .map_err(|error| format!("cannot read league {}: {error}", path.display()))?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned);
        let mut league = Self::new(data)?;
        league.name = name;
        Ok(league)
    }

    /// The file as read (for its digest).
    pub fn bytes(&self) -> &[u8] {
        &self.data
    }

    /// One byte of the file's image in memory; the file itself is never written.
    pub(crate) fn set_byte(&mut self, at: usize, value: u8) {
        self.data[at] = value;
    }

    pub fn sha256(&self) -> String {
        sha256(&self.data)
    }

    /// R02: the league file's saved year.
    pub fn year(&self) -> u16 {
        u16::from_le_bytes([self.data[1], self.data[2]])
    }

    /// The basename supplied to `load`; `new` has no path identity.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// R05: a division name. Division numbers index these names directly:
    /// English division 0 is SUPER LEAGUE and division 1 PREMIER LEAGUE.
    pub fn division_name(&self, division: u8) -> String {
        let at = DIVISION_NAMES + 16 * usize::from(division);
        let len = usize::from(self.data[at]);
        latin1(&self.data[at + 1..at + 1 + len])
    }

    /// R06: the club's name (`club` is 1-based).
    pub fn club_name(&self, club: u8) -> String {
        let at = CLUB_NAMES + 16 * (usize::from(club) - 1);
        let len = usize::from(self.data[at]);
        latin1(&self.data[at + 1..at + 1 + len])
    }

    fn offset(&self, k: u16) -> usize {
        let at = self.offsets_at + 2 * usize::from(k);
        usize::from(u16::from_le_bytes([self.data[at], self.data[at + 1]]))
    }

    /// R12/R13: the player's surname, `pool[w[id]..w[id + 1]]`.
    pub fn surname(&self, player: u16) -> String {
        let (from, to) = (self.offset(player), self.offset(player + 1));
        if to <= from {
            return String::new();
        }
        latin1(&self.data[POOL + from..POOL + to])
    }
}

/// A 96 save read with its league file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    guest: GuestWorld,
    pub league: League,
}

impl World {
    /// Refuses a save of another size, and a league file whose header the
    /// save does not carry.
    pub fn new(save: Vec<u8>, league: League) -> Result<Self, String> {
        if save.len() != SAVE_SIZE {
            return Err(format!(
                "a 96 save is {} bytes, not {}",
                SAVE_SIZE,
                save.len()
            ));
        }
        if save[..HEADER] != league.data[..HEADER] {
            return Err("the league file is not the one the save names".into());
        }
        let guest = GuestWorld::load(save, league.clone())?;
        Ok(Self { guest, league })
    }

    /// Load the player's save and league without changing either file.
    pub fn load(
        save_path: impl AsRef<Path>,
        league_path: impl AsRef<Path>,
    ) -> Result<Self, String> {
        let save_path = save_path.as_ref();
        let save = std::fs::read(save_path)
            .map_err(|error| format!("cannot read save {}: {error}", save_path.display()))?;
        Self::new(save, League::load(league_path)?)
    }

    /// The original save bytes, retained as the world session's authority.
    pub fn save_bytes(&self) -> &[u8] {
        self.guest.image()
    }

    pub fn save_sha256(&self) -> String {
        sha256(self.guest.image())
    }

    pub fn league_sha256(&self) -> String {
        self.league.sha256()
    }

    pub fn week(&self) -> u8 {
        self.guest.image()[R32]
    }

    /// Game-state byte 4: the active manager slot (1 or 2).
    pub fn manager_slot(&self) -> u8 {
        self.guest.image()[R32 + 4]
    }

    /// The active manager's club, or 0 when that manager has no club.
    pub fn managed_club(&self) -> u8 {
        match self.manager_slot() {
            1 => self.humans().0,
            2 => self.humans().1,
            _ => 0,
        }
    }

    /// Game-state word `2 * manager + 3`: the manager's name-pool identity.
    pub fn manager_name_id(&self) -> u16 {
        let at = R32 + 2 * usize::from(self.manager_slot()) + 3;
        u16::from_le_bytes([self.guest.image()[at], self.guest.image()[at + 1]])
    }

    /// R44: an eleven-byte Pascal entry. An empty name is a valid loaded value.
    pub fn manager_name(&self) -> String {
        let at = R44 + 11 * usize::from(self.manager_name_id());
        let len = usize::from(self.guest.image()[at]);
        latin1(&self.guest.image()[at + 1..at + 1 + len])
    }

    /// Game-state byte 1: the saved season counter.
    pub fn season_counter(&self) -> u8 {
        self.guest.image()[R32 + 1]
    }

    /// [confirmed:`docs/campaign-seed.md`] The displayed season is league year
    /// plus counter - 2 through league year plus counter - 1.
    pub fn season_years(&self) -> (u16, u16) {
        let counter = u16::from(self.season_counter());
        (
            self.league.year().wrapping_add(counter).wrapping_sub(2),
            self.league.year().wrapping_add(counter).wrapping_sub(1),
        )
    }

    /// R41: the active manager's signed 32-bit cash field.
    pub fn cash(&self) -> i32 {
        let manager = match self.manager_slot() {
            1 => 0,
            2 => 1,
            slot => panic!("invalid active manager slot {slot}"),
        };
        let at = R41 + manager * 94 + 82;
        i32::from_le_bytes(self.guest.image()[at..at + 4].try_into().unwrap())
    }

    pub fn club_of(&self, player: u16) -> u8 {
        self.guest.image()[R26 + 8 * usize::from(player)]
    }

    pub fn age(&self, player: u16) -> u8 {
        self.guest.image()[R26 + 8 * usize::from(player) + 1]
    }

    pub fn current_position(&self, player: u16) -> u8 {
        self.guest.image()[R26 + 8 * usize::from(player) + 6]
    }

    /// F152's position group; 0 is the goalkeeper. This is also the club position.
    pub fn group(&self, player: u16) -> u8 {
        self.guest.image()[R26 + 8 * usize::from(player) + 7]
    }

    /// Goals scored, or for a goalkeeper conceded, in all competitions.
    pub fn count(&self, player: u16) -> u8 {
        self.guest.image()[R27 + 15 * usize::from(player) + 5]
    }

    pub fn condition(&self, player: u16) -> i8 {
        self.guest.image()[R27 + 15 * usize::from(player) + 8] as i8
    }

    pub fn individual_instructions(&self, player: u16) -> u8 {
        self.guest.image()[R27 + 15 * usize::from(player) + 10]
    }

    pub fn status_bits(&self, player: u16) -> u8 {
        self.guest.image()[R27 + 15 * usize::from(player) + 11]
    }

    pub fn initial(&self, player: u16) -> char {
        char::from(self.guest.image()[R46 + usize::from(player)])
    }

    pub fn surname(&self, player: u16) -> String {
        self.league.surname(player)
    }

    /// The label the screens show: the initial, a space, the surname.
    pub fn label(&self, player: u16) -> String {
        format!("{} {}", self.initial(player), self.surname(player))
    }

    pub fn club_name(&self, club: u8) -> String {
        self.league.club_name(club)
    }

    fn words(&self, at: usize) -> Vec<u16> {
        (0..20)
            .map(|k| {
                u16::from_le_bytes([
                    self.guest.image()[at + 2 * k],
                    self.guest.image()[at + 2 * k + 1],
                ])
            })
            .collect()
    }

    /// The club's twenty squad words (0 is an empty slot).
    pub fn squad_list(&self, club: u8) -> Vec<u16> {
        self.words(R28 + 62 * (usize::from(club) - 1))
    }

    pub fn division(&self, club: u8) -> u8 {
        self.guest.image()[R28 + 62 * (usize::from(club) - 1) + 0x37]
    }

    /// R28 byte 57: the club's packed team instructions.
    pub fn team_instructions(&self, club: u8) -> u8 {
        self.guest.image()[R28 + 62 * (usize::from(club) - 1) + 57]
    }

    /// R28 byte 0x36: the club's saved position in its division.
    pub fn position(&self, club: u8) -> u8 {
        self.guest.image()[R28 + 62 * (usize::from(club) - 1) + 0x36]
    }

    /// The human clubs (`DCBA`, `DCBB`); 0 for no second manager.
    pub fn humans(&self) -> (u8, u8) {
        (self.guest.image()[R37], self.guest.image()[R37 + 1])
    }

    /// The human manager's twenty-word list at game state +0x58 or +0x80.
    pub fn human_list(&self, which: usize) -> Vec<u16> {
        self.words(R32 + [0x58, 0x80][which])
    }

    /// `DS:D7D6`: the 176 clubs in table order, sixteen per division block.
    pub fn table_order(&self) -> &[u8] {
        &self.guest.image()[R33..R33 + usize::from(CLUBS)]
    }

    /// [confirmed:archaeology `docs/campaign-seed.md`] The current week's next
    /// calendar slot and its reciprocal opponent row. No club, an exhausted
    /// calendar, or no opponent yields no fixture rather than an indexed panic.
    pub fn next_fixture(&self, club: u8) -> Option<(u8, u8, u8, u8, u8)> {
        let week = self.week();
        if club == 0 || club > CLUBS || week >= WEEKS {
            return None;
        }
        let slot = week + 1;
        let at = Self::calendar_offset(club, slot)?;
        let opponent = self.guest.image()[at + 1];
        if opponent == 0 || opponent > CLUBS {
            return None;
        }
        let reverse = Self::calendar_offset(opponent, slot)?;
        Some((
            slot,
            self.guest.image()[at],
            opponent,
            self.guest.image()[at + 2],
            self.guest.image()[reverse + 2],
        ))
    }

    fn calendar_offset(club: u8, week: u8) -> Option<usize> {
        if club == 0 || club > CLUBS || week == 0 || week > WEEKS {
            return None;
        }
        Some(R30 + 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1))
    }

    /// R30: `(kind, opponent, venue, status)` for a one-based calendar week.
    pub fn calendar_entry(&self, club: u8, week: u8) -> Option<(u8, u8, u8, u8)> {
        let at = Self::calendar_offset(club, week)?;
        let flags = self.guest.image()[at + 2];
        Some((
            self.guest.image()[at],
            self.guest.image()[at + 1],
            flags & 0x0F,
            flags >> 4,
        ))
    }

    /// R31: the listed (home) club's packed score, low nibble its own goals.
    pub fn score(&self, club: u8, week: u8) -> Option<u8> {
        if club == 0 || club > CLUBS || week == 0 || week > WEEKS {
            return None;
        }
        Some(self.guest.image()[R31 + 58 * (usize::from(club) - 1) + usize::from(week) - 1])
    }

    /// R29 decoded into the campaign's existing league-table row shape.
    pub fn league_row(&self, club: u8) -> Row {
        let at = R29 + 12 * (usize::from(club) - 1);
        Row {
            played: self.guest.image()[at],
            points: self.guest.image()[at + 1],
            home: [
                self.guest.image()[at + 2],
                self.guest.image()[at + 4],
                self.guest.image()[at + 6],
            ],
            away: [
                self.guest.image()[at + 3],
                self.guest.image()[at + 5],
                self.guest.image()[at + 7],
            ],
            goals_for: u16::from_le_bytes([self.guest.image()[at + 8], self.guest.image()[at + 9]]),
            goals_against: u16::from_le_bytes([
                self.guest.image()[at + 10],
                self.guest.image()[at + 11],
            ]),
        }
    }

    /// R50: the points added for a league win.
    pub fn points_per_win(&self) -> u8 {
        self.guest.image()[R50]
    }

    /// R40, in the form panel's order: consecutive wins, consecutive defeats,
    /// games without a win, games without defeat.
    pub fn form_counters(&self, club: u8) -> [u8; 4] {
        let at = R40 + 46 * (usize::from(club) - 1);
        [0xD, 0xF, 0x11, 0x13].map(|offset| self.guest.image()[at + offset])
    }

    /// R40: the four season-best counters, one byte before each current value.
    pub fn form_bests(&self, club: u8) -> [u8; 4] {
        let at = R40 + 46 * (usize::from(club) - 1);
        [0xC, 0xE, 0x10, 0x12].map(|offset| self.guest.image()[at + offset])
    }

    /// R32: the division's four saved `(club, count)` form rows.
    pub fn form_rows(&self, division: u8) -> [(u8, u8); 4] {
        let division = usize::from(division);
        [1, 2, 3, 4].map(|row| {
            (
                self.guest.image()[R32 + 0x2F + 4 * division + row],
                self.guest.image()[R32 + 0x43 + 4 * division + row],
            )
        })
    }

    /// [confirmed:archaeology F133/F159] Played fixtures of any competition,
    /// including cups: an opponent and calendar status nibble 4.
    pub fn played_fixture_count(&self, club: u8) -> usize {
        if club == 0 || club > CLUBS {
            return 0;
        }
        (1..=WEEKS)
            .filter(|&week| {
                let at = Self::calendar_offset(club, week).unwrap();
                self.guest.image()[at + 1] != 0 && self.guest.image()[at + 2] >> 4 == 4
            })
            .count()
    }

    /// The players whose byte 0 is the club.
    pub fn members(&self, club: u8) -> Vec<u16> {
        (1..PLAYERS).filter(|&p| self.club_of(p) == club).collect()
    }

    /// Every player with a club.
    pub fn players(&self) -> Vec<u16> {
        (1..PLAYERS).filter(|&p| self.club_of(p) != 0).collect()
    }

    /// [confirmed:archaeology F156 item 1] The clubs whose squad list (with
    /// a human club's game-state list) is not exactly their members.
    pub fn membership_mismatches(&self) -> Vec<u8> {
        let (human, human2) = self.humans();
        (1..=CLUBS)
            .filter(|&club| {
                let mut listed: Vec<u16> = self.squad_list(club);
                if club == human {
                    listed.extend(self.human_list(0));
                } else if club == human2 && human2 != 0 {
                    listed.extend(self.human_list(1));
                }
                listed.retain(|&p| p != 0);
                listed.sort_unstable();
                listed.dedup();
                listed != self.members(club)
            })
            .collect()
    }

    /// [confirmed:archaeology F156 item 5, `1B55:4694`] The top-scorers table
    /// of the sixteen clubs at table positions `block_start..block_start + 16`
    /// (1-based): each club's squad list, and a human club's game-state list,
    /// pushed without goalkeepers (`sub_463B`), sorted by `sub_455D` and cut
    /// to twenty. Returns the block's division and the player ids.
    pub fn top_scorers(&self, block_start: usize) -> (u8, Vec<u16>) {
        let order = self.table_order();
        let (human, human2) = self.humans();
        let mut rows: Vec<u16> = Vec::new();
        let mut push = |words: Vec<u16>| {
            rows.extend(words.into_iter().filter(|&p| p != 0 && self.group(p) != 0));
        };
        for i in block_start..block_start + 16 {
            let club = order[i - 1];
            push(self.squad_list(club));
            if club == human {
                push(self.human_list(0));
            } else if club == human2 && human2 != 0 {
                push(self.human_list(1));
            }
        }
        if rows.len() > 1 {
            let hi = rows.len() as isize - 1;
            self.quicksort(&mut rows, 0, hi);
        }
        rows.truncate(20);
        (self.division(order[block_start - 1]), rows)
    }

    /// `sub_455D`: Hoare's quicksort with the middle pivot, descending on
    /// the count, strict comparisons (its ties fall where the swaps leave
    /// them).
    fn quicksort(&self, a: &mut [u16], lo: isize, hi: isize) {
        let (mut i, mut j) = (lo, hi);
        let pivot = self.count(a[((lo + hi) >> 1) as usize]);
        loop {
            while self.count(a[i as usize]) > pivot {
                i += 1;
            }
            while self.count(a[j as usize]) < pivot {
                j -= 1;
            }
            if i <= j {
                a.swap(i as usize, j as usize);
                i += 1;
                j -= 1;
            }
            if i > j {
                break;
            }
        }
        if lo < j {
            self.quicksort(a, lo, j);
        }
        if i < hi {
            self.quicksort(a, i, hi);
        }
    }
}
