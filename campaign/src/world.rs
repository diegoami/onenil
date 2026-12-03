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

/// Player ids run 1..PLAYERS; entry 0 is unused (F03 item 4).
pub const PLAYERS: u16 = 3921;
pub const CLUBS: u8 = 176;
pub const SAVE_SIZE: usize = 194_426;

const CLUB_NAMES: usize = 118;
const POOL: usize = 16_299;
const R26: usize = 3;
const R27: usize = 31_371;
const R28: usize = 90_186;
const R32: usize = 144_042;
const R33: usize = 144_289;
const R37: usize = 144_577;
const R46: usize = 171_652;
/// The bytes a save shares with its league file (F156: `save[..3]`).
const HEADER: usize = 3;

/// A league file (`ENGL-95.DAT` for every 96 save of the corpus).
pub struct League {
    data: Vec<u8>,
    offsets_at: usize,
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
        Ok(Self { data, offsets_at })
    }

    /// The file as read (for its digest).
    pub fn bytes(&self) -> &[u8] {
        &self.data
    }

    /// R06: the club's name (`club` is 1-based).
    pub fn club_name(&self, club: u8) -> String {
        let at = CLUB_NAMES + 16 * (usize::from(club) - 1);
        let len = usize::from(self.data[at]);
        self.data[at + 1..at + 1 + len]
            .iter()
            .map(|&b| char::from(b))
            .collect()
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
        self.data[POOL + from..POOL + to]
            .iter()
            .map(|&b| char::from(b))
            .collect()
    }
}

/// A 96 save read with its league file.
pub struct World {
    save: Vec<u8>,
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
        Ok(Self { save, league })
    }

    pub fn week(&self) -> u8 {
        self.save[R32]
    }

    pub fn club_of(&self, player: u16) -> u8 {
        self.save[R26 + 8 * usize::from(player)]
    }

    /// F152's position group; 0 is the goalkeeper.
    pub fn group(&self, player: u16) -> u8 {
        self.save[R26 + 8 * usize::from(player) + 7]
    }

    /// Goals scored, or for a goalkeeper conceded, in all competitions.
    pub fn count(&self, player: u16) -> u8 {
        self.save[R27 + 15 * usize::from(player) + 5]
    }

    pub fn initial(&self, player: u16) -> char {
        char::from(self.save[R46 + usize::from(player)])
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
            .map(|k| u16::from_le_bytes([self.save[at + 2 * k], self.save[at + 2 * k + 1]]))
            .collect()
    }

    /// The club's twenty squad words (0 is an empty slot).
    pub fn squad_list(&self, club: u8) -> Vec<u16> {
        self.words(R28 + 62 * (usize::from(club) - 1))
    }

    pub fn division(&self, club: u8) -> u8 {
        self.save[R28 + 62 * (usize::from(club) - 1) + 0x37]
    }

    /// The human clubs (`DCBA`, `DCBB`); 0 for no second manager.
    pub fn humans(&self) -> (u8, u8) {
        (self.save[R37], self.save[R37 + 1])
    }

    /// The human manager's twenty-word list at game state +0x58 or +0x80.
    pub fn human_list(&self, which: usize) -> Vec<u16> {
        self.words(R32 + [0x58, 0x80][which])
    }

    /// `DS:D7D6`: the 176 clubs in table order, sixteen per division block.
    pub fn table_order(&self) -> &[u8] {
        &self.save[R33..R33 + usize::from(CLUBS)]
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
