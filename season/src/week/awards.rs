//! [designed: T190] The manager of the month and the staff exchange (`1B55:7164`, `01EF:37A6`). Owner: T190.
//!
//! [confirmed: archaeology F221, `runs/T224`] in nine weeks of the season (9, 18, 25, 31, 37, 43, 48, 53, 57) the club of each
//! of the five leagues with the highest byte `+0x35` (the first of equals, the maximum from 0) is the manager of the month:
//! the ratings of its first two staff entries rise by 4 (within 1 ... 0xB0) and the clubs' byte `+0x35` starts again at 0.
//! [confirmed: F222, `runs/T225`] in the weeks 10 ... 47 that follow, six attempts of two draws each exchange a better staff
//! member of a higher league's lower half for one of the next league's upper half, and a club's two staff members are put
//! in order (`23B9`).
//!
//! [designed] The human manager's messages are data for the shell, not shown here. The tables (`DS:02AD`, `DS:0272`) are the
//! executable's data segment, read through `GuestWorld::ds` (T237); the weeks' set is the finding's (`cs:4CE8`: code, not data).
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T190";
/// The routine the first call reaches.
pub const ROUTINE: &str = "1B55:7164";

/// [confirmed: F221 item 1] the weeks of the award.
pub const MONTH_WEEKS: [u8; 9] = [9, 18, 25, 31, 37, 43, 48, 53, 57];
/// [confirmed: F222 item 1] the exchange runs in the weeks above 9 and below 0x30.
const FIRST_WEEK: u8 = 9;
const LAST_WEEK: u8 = 0x30;
const REWARD: i32 = 4;
const RATING_MAX: i32 = 0xB0;
/// [confirmed: F222 item 4] the pool's window is 0xC7 + 1 entries wide.
const WINDOW: usize = 0xC7;

/// The tables of the exchange (`DS` offsets in the comments).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    /// `DS:02AD`: the offset of the slots of each league (4).
    pub slot_base: [u8; 4],
    /// `DS:0272`: the pool's first entry for each kind of staff, words (5).
    pub windows: [u16; 5],
}

impl Tables {
    /// Read the tables from the executable attached to the world; `None` without one.
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let mut t = Self {
            slot_base: [0; 4],
            windows: [0; 5],
        };
        t.slot_base.copy_from_slice(world.ds(0x2AD, 4)?);
        let words = world.ds(0x272, 10)?;
        for (i, w) in t.windows.iter_mut().enumerate() {
            *w = u16::from_le_bytes([words[2 * i], words[2 * i + 1]]);
        }
        Some(t)
    }
}

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

/// The club of a slot (1-based) of the clubs in the leagues' order (`DS:D7D5`, `Region::TableOrder`).
fn slot(world: &GuestWorld, i: usize) -> usize {
    usize::from(world.u8(Region::TableOrder, i - 1))
}

/// The club's staff word of a kind: `+0x28` the manager, `+0x2A` the assistant (F183).
pub(crate) fn word(world: &GuestWorld, club: usize, kind: usize) -> usize {
    usize::from(world.u16(Region::Clubs62, rec(club, 0x28 + 2 * kind)))
}

fn set_word(world: &mut GuestWorld, club: usize, kind: usize, id: usize) {
    world.set_u16(Region::Clubs62, rec(club, 0x28 + 2 * kind), id as u16);
}

fn rating(world: &GuestWorld, id: usize) -> u8 {
    world.u8(Region::Dcc8, 4 * id + 2)
}

fn is_human(world: &GuestWorld, club: usize) -> bool {
    (0..2).any(|k| usize::from(world.u8(Region::HumanClubs, k)) == club)
}

/// [confirmed: F186, F221 item 3, `1B55:4A8F`] the first two staff entries of the club gain `by`, within 1 ... 0xB0.
fn raise(world: &mut GuestWorld, club: usize, by: i32) {
    for kind in 0..2 {
        let id = word(world, club, kind);
        if id != 0 {
            let r = (i32::from(rating(world, id)) + by).clamp(1, RATING_MAX);
            world.set_u8(Region::Dcc8, 4 * id + 2, r as u8);
        }
    }
}

/// [confirmed: F221 items 2-4, `1B55:7164`] the manager of the month of each league, the reward and the reset.
pub fn month_award(world: &mut GuestWorld) {
    for k in 0..5usize {
        let mut best = 0u8;
        for s in 1..=16usize {
            let club = slot(world, 16 * k + s);
            if club == 0 || club > 0xB0 {
                continue;
            }
            let score = world.u8(Region::Clubs62, rec(club, 0x35));
            if score > best {
                best = score;
                world.set_u8(Region::State, 0x21 + k, club as u8);
                let manager = world.u16(Region::Clubs62, rec(club, 0x28));
                world.set_u16(Region::State, 0x26 + 2 * k, manager);
            }
        }
        let shown = usize::from(world.u8(Region::State, 0x21 + k));
        if shown != 0 {
            raise(world, shown, REWARD);
        }
    }
    for club in 1..=0xB0usize {
        world.set_u8(Region::Clubs62, rec(club, 0x35), 0);
    }
    crate::ask::notice(crate::ask::Question::MonthAward, world);
}

fn excluded(world: &GuestWorld) -> [usize; 2] {
    [
        usize::from(world.u16(Region::State, 5)),
        usize::from(world.u16(Region::State, 7)),
    ]
}

/// [confirmed: F222 item 3, `01EF:2DDA`] sack: an entry other than 0 remembers its club and goes to the pool; the club's word of its kind clears.
pub(crate) fn sack(world: &mut GuestWorld, id: usize, club: usize) {
    if id == 0 {
        return;
    }
    let team = world.u8(Region::Dcc8, 4 * id);
    world.set_u8(Region::Dcc8, 4 * id + 1, team);
    world.set_u8(Region::Dcc8, 4 * id, 0);
    let kind = usize::from(world.u8(Region::Dcc8, 4 * id + 3));
    set_word(world, club, kind, 0);
}

/// [confirmed: F222 item 3, `01EF:2E1C`] hire: the entry takes the club (the club it had is remembered) and is the club's word of its kind.
pub(crate) fn hire(world: &mut GuestWorld, id: usize, club: usize) {
    let team = world.u8(Region::Dcc8, 4 * id);
    if team != 0 {
        world.set_u8(Region::Dcc8, 4 * id + 1, team);
    }
    world.set_u8(Region::Dcc8, 4 * id, club as u8);
    let kind = usize::from(world.u8(Region::Dcc8, 4 * id + 3));
    set_word(world, club, kind, id);
}

/// [confirmed: F222 item 4, `01EF:2E68(kind)`] the pool entry: from `window + draw - 1` the first entry with no club that is
/// neither of the two human managers' entries; past the window it starts again at its first entry.
pub(crate) fn pool(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, kind: usize) -> usize {
    let draw = usize::from(rng.draw(world.image_mut(), 0xC7, "01EF:2E7E"));
    let base = usize::from(t.windows[kind]);
    let ex = excluded(world);
    let mut i = base + draw - 1;
    for _ in 0..=WINDOW {
        if world.u8(Region::Dcc8, 4 * i) == 0 && !ex.contains(&i) {
            return i;
        }
        i += 1;
        if base + WINDOW < i {
            i = base;
        }
    }
    0
}

/// [confirmed: F222 item 5, `01EF:23B9`] a computer club with both words set puts the better of its two staff members first: the
/// 4-byte entries, the names and the two other tables' bytes are exchanged, the first's kind byte is 0, the second's 1.
pub(crate) fn order(world: &mut GuestWorld, club: usize) {
    if is_human(world, club) {
        return;
    }
    let (a, b) = (word(world, club, 0), word(world, club, 1));
    if a == 0 || b == 0 || rating(world, b) <= rating(world, a) {
        return;
    }
    let dcc8 = world.region_mut(Region::Dcc8);
    for k in 0..4 {
        dcc8.swap(4 * a + k, 4 * b + k);
    }
    let names = world.region_mut(Region::Names11);
    for k in 0..11 {
        names.swap(11 * a + k, 11 * b + k);
    }
    for r in [Region::Dcd0, Region::Dcd4] {
        world.region_mut(r).swap(a, b);
    }
    world.set_u8(Region::Dcc8, 4 * a + 3, 0);
    world.set_u8(Region::Dcc8, 4 * b + 3, 1);
}

/// [confirmed: F222 item 3, `01EF:36E5`] the event: A's staff member of the kind goes to the pool, B's comes to A; a computer B
/// hires a pool entry (a human B is only told: data for the shell); then the order of A's two and, for a computer B, of B's.
fn event(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, a: usize, b: usize, kind: usize) {
    // [confirmed: F649] a human's club is told before the staff move
    if is_human(world, b) {
        let question = crate::ask::Question::AssistantLeaves {
            from: b as u8,
            to: a as u8,
        };
        crate::ask::notice(question, world);
    }
    let (wa, wb) = (word(world, a, kind), word(world, b, kind));
    sack(world, wa, a);
    sack(world, wb, b);
    hire(world, wb, a);
    let human_b = is_human(world, b);
    if !human_b {
        let entry = pool(world, rng, t, kind);
        hire(world, entry, b);
    }
    order(world, a);
    if !human_b {
        order(world, b);
    }
}

/// [confirmed: F222 item 2, `01EF:37A6`] the six attempts: leagues 1 ... 3 outer, kinds 0 ... 1 inner, two draws of 1 ... 8 each.
pub fn staff_exchange(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables) {
    for league in 1..=3usize {
        for kind in 0..2usize {
            let r1 = usize::from(rng.draw(world.image_mut(), 8, "01EF:37C3"));
            let r2 = usize::from(rng.draw(world.image_mut(), 8, "01EF:37E8"));
            let base = usize::from(t.slot_base[league]);
            let a = slot(world, base + 8 + r1);
            let b = slot(world, base + 16 + r2);
            if a == 0 || b == 0 {
                continue;
            }
            let (wa, wb) = (word(world, a, kind), word(world, b, kind));
            if rating(world, wa) < rating(world, wb)
                && !is_human(world, a)
                && (!is_human(world, b) || kind == 1)
            {
                event(world, rng, t, a, b, kind);
            }
        }
    }
}

/// Step 12: the weeks' award, then the exchange in the weeks 10 ... 47.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    let week = world.u8(Region::State, 0);
    if !MONTH_WEEKS.contains(&week) {
        return Ok(());
    }
    month_award(world);
    if week > FIRST_WEEK && week < LAST_WEEK {
        let t = Tables::from_world(world).ok_or(Unported("DS:02AD (no 1-0.EXE attached)"))?;
        staff_exchange(world, rng, &t);
    }
    Ok(())
}

/// The synthetic tables of the differential (no original byte).
pub fn diff_tables() -> Tables {
    Tables {
        slot_base: [0, 16, 32, 48],
        windows: [1, 201, 401, 601, 801],
    }
}

fn nums(input: &str) -> Option<(&str, Vec<i64>)> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    Some((
        tag,
        it.map(|x| x.parse().ok()).collect::<Option<Vec<i64>>>()?,
    ))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T190.py`). Tags:
/// `month shown score1..score16 rating1 rating2`: league 0, clubs 101 ... 116 in its slots, the shown club's staff ratings;
/// `exchange seed human1 human2 ex1 ex2 salt` : the six attempts over synthetic leagues (slot i holds club 96 + i; club c's
/// manager is entry 1 + c, its assistant entry 201 + c; every other entry of the windows is free).
pub fn diff(input: &str) -> Option<String> {
    let (tag, v) = nums(input)?;
    let mut w = super::blank_world();
    match tag {
        "month" if v.len() == 19 => {
            for (i, s) in v[1..17].iter().enumerate() {
                let club = 101 + i;
                w.set_u8(Region::TableOrder, i, club as u8);
                w.set_u8(Region::Clubs62, rec(club, 0x35), *s as u8);
                w.set_u16(Region::Clubs62, rec(club, 0x28), (500 + club) as u16);
            }
            let shown = v[0] as usize;
            w.set_u8(Region::State, 0x21, shown as u8);
            if shown != 0 {
                w.set_u16(Region::Clubs62, rec(shown, 0x28), 7);
                w.set_u16(Region::Clubs62, rec(shown, 0x2A), 8);
            }
            // the staff of every league-0 club: entries 7 and 8 for the shown club only matter when it wins
            for club in 101..=116usize {
                if club != shown {
                    w.set_u16(Region::Clubs62, rec(club, 0x28), 7);
                    w.set_u16(Region::Clubs62, rec(club, 0x2A), 8);
                }
            }
            w.set_u8(Region::Dcc8, 4 * 7 + 2, v[17] as u8);
            w.set_u8(Region::Dcc8, 4 * 8 + 2, v[18] as u8);
            month_award(&mut w);
            Some(format!(
                "{} {} {}",
                w.u8(Region::State, 0x21),
                w.u8(Region::Dcc8, 4 * 7 + 2),
                w.u8(Region::Dcc8, 4 * 8 + 2)
            ))
        }
        "exchange" if v.len() == 6 => {
            let t = diff_tables();
            let salt = v[5] as usize;
            let rate = |id: usize| ((id * 37 + salt) % 100 + 1) as u8;
            for i in 1..=80usize {
                w.set_u8(Region::TableOrder, i - 1, (96 + i) as u8);
            }
            for club in 97..=176usize {
                for (kind, id) in [(0usize, 1 + club), (1, 201 + club)] {
                    set_word(&mut w, club, kind, id);
                    w.set_u8(Region::Dcc8, 4 * id, club as u8);
                    w.set_u8(Region::Dcc8, 4 * id + 3, kind as u8);
                }
            }
            for id in 1..=420usize {
                w.set_u8(Region::Dcc8, 4 * id + 2, rate(id));
                w.set_u8(Region::Dcd0, id, (id % 256) as u8);
                w.set_u8(Region::Dcd4, id, ((id * 3) % 256) as u8);
                for k in 0..11 {
                    w.set_u8(Region::Names11, 11 * id + k, (id % 251 + 1 + k) as u8);
                }
            }
            for id in 1..=420usize {
                let assigned = (98..=177).contains(&id) || (298..=377).contains(&id);
                if !assigned {
                    w.set_u8(Region::Dcc8, 4 * id, 0);
                    w.set_u8(Region::Dcc8, 4 * id + 3, u8::from(id > 200));
                }
            }
            w.set_u8(Region::HumanClubs, 0, v[1] as u8);
            w.set_u8(Region::HumanClubs, 1, v[2] as u8);
            w.set_u16(Region::State, 5, v[3] as u16);
            w.set_u16(Region::State, 7, v[4] as u16);
            let before = w.clone();
            let mut rng = crate::guest_rng();
            rng.set_seed(w.image_mut(), v[0] as u16);
            staff_exchange(&mut w, &mut rng, &t);
            let mut out = Vec::new();
            for id in 1..=420usize {
                let cell = |x: &GuestWorld| {
                    (
                        x.u8(Region::Dcc8, 4 * id),
                        x.u8(Region::Dcc8, 4 * id + 1),
                        x.u8(Region::Dcc8, 4 * id + 2),
                        x.u8(Region::Dcc8, 4 * id + 3),
                        x.u8(Region::Names11, 11 * id),
                        x.u8(Region::Dcd0, id),
                        x.u8(Region::Dcd4, id),
                    )
                };
                if cell(&w) != cell(&before) {
                    let c = cell(&w);
                    out.push(format!(
                        "{id}:{}.{}.{}.{}.{}.{}.{}",
                        c.0, c.1, c.2, c.3, c.4, c.5, c.6
                    ));
                }
            }
            for club in 97..=176usize {
                for kind in 0..2 {
                    if word(&w, club, kind) != word(&before, club, kind) {
                        out.push(format!("w{club}.{kind}={}", word(&w, club, kind)));
                    }
                }
            }
            out.push(format!("s{}", rng.seed(w.image())));
            Some(out.join(" "))
        }
        _ => None,
    }
}
