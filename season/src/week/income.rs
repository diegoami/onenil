//! [designed: T177] Match income: TV, radio, sponsorship, ground maintenance, the prize at the season's end
//! (`06E8:0278`, `0596`, `04DB`, `051B`; F202, `runs/T205`), the attendance and the gate (`1B55:284E`; F205,
//! `runs/T208`) and the cup appearance money (`1B55:34B1`; F206, `runs/T209`). Owner: T177.
//!
//! The rows of the weekly statement run through [`weekly_rows`], the hook of `finance::run_with` (T176), in the
//! original's order `0596`, `0278`, `04DB`, then `051B` in the week 58 (`051B` adds to the pending prize only, so
//! its place before `0380` changes nothing). The gate is posted once per shown match ([`post_match`]), the appearance
//! money when a round is drawn or a final won ([`cup_appearance`]): their callers are the match day and the cups.
//!
//! [designed] The tables are the executable's data segment, read through `GuestWorld::ds` (T237, rule 17).
//! [designed, F205 limits] the supporters byte `DS:D936` and the stadium byte `DS:D9E6` are state as saved.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T177";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:0D36";

/// The step's own stop: the match income is posted by the match day and the cups (their ports), not by a step of
/// its own; the weekly rows are `finance`'s hook.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The tables the rules read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    /// `DS:02E8`, `DS:02E2`: the TV and radio chances by division (5 each).
    pub tv_n: [u8; 5],
    pub radio_n: [u8; 5],
    /// `DS:02FE`: the sponsorship base by division (thousands, 5).
    pub sponsor: [u8; 5],
    /// `DS:02ED`: the prize by `3 * division + place`, thousands (16).
    pub prize: [u8; 16],
    /// `DS:1022`: the support table, two rows of twelve (24).
    pub support: [u8; 24],
    /// `DS:1086`: the neutral-ground limit in thousands, league then cup kinds (2).
    pub limit: [u8; 2],
    /// `DS:1074`, `DS:107C`: the gate price by division (8) and its adjustment by kind (10, signed).
    pub price: [u8; 8],
    pub adjustment: [i8; 10],
    /// `DS:108A`: the cup appearance money by kind, words in thousands (9).
    pub cup: [u16; 9],
}

impl Tables {
    /// Read the tables from the executable attached to the world; `None` without one.
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let mut t = Self {
            tv_n: [0; 5],
            radio_n: [0; 5],
            sponsor: [0; 5],
            prize: [0; 16],
            support: [0; 24],
            limit: [0; 2],
            price: [0; 8],
            adjustment: [0; 10],
            cup: [0; 9],
        };
        t.tv_n.copy_from_slice(world.ds(0x2E8, 5)?);
        t.radio_n.copy_from_slice(world.ds(0x2E2, 5)?);
        t.sponsor.copy_from_slice(world.ds(0x2FE, 5)?);
        t.prize.copy_from_slice(world.ds(0x2ED, 16)?);
        t.support.copy_from_slice(world.ds(0x1022, 24)?);
        t.limit.copy_from_slice(world.ds(0x1086, 2)?);
        t.price.copy_from_slice(world.ds(0x1074, 8)?);
        for (i, b) in world.ds(0x107C, 10)?.iter().enumerate() {
            t.adjustment[i] = *b as i8;
        }
        let words = world.ds(0x108A, 18)?;
        for (i, w) in t.cup.iter_mut().enumerate() {
            *w = u16::from_le_bytes([words[2 * i], words[2 * i + 1]]);
        }
        Some(t)
    }
}

const RECORD: usize = 0x5E;
const TV: usize = 0x06;
const RADIO: usize = 0x0A;
const SPONSOR: usize = 0x0E;
const PENDING_GATE: usize = 0x1A;
const PENDING_PRIZE: usize = 0x22;
const GROUND: usize = 0x46;
/// [confirmed: F201 item 3] the week of the season's end.
const SEASON_END_WEEK: u8 = 58;

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

fn manager_club(world: &GuestWorld, m: usize) -> usize {
    usize::from(world.u8(Region::HumanClubs, m - 1))
}

fn add(world: &mut GuestWorld, m: usize, field: usize, value: i32) {
    let at = RECORD * (m - 1) + field;
    let v = world.i32(Region::Managers, at).wrapping_add(value);
    world.set_i32(Region::Managers, at, v);
}

fn set(world: &mut GuestWorld, m: usize, field: usize, value: i32) {
    world.set_i32(Region::Managers, RECORD * (m - 1) + field, value);
}

/// The club's calendar entry of a week (kind, opponent, flags), 3 bytes a week (`DS:D7CA`).
fn entry(world: &GuestWorld, club: usize, week: u8) -> [u8; 3] {
    let cal = world.region(Region::Clubs174);
    match ((club - 1) * 174 + 3 * usize::from(week)).checked_sub(3) {
        Some(at) if at + 3 <= cal.len() => [cal[at], cal[at + 1], cal[at + 2]],
        _ => [0; 3],
    }
}

/// [confirmed: F202 item 1, `06E8:0278`] TV and radio of manager `m`'s club for the week.
fn tv_radio(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, m: usize) {
    let club = manager_club(world, m);
    let week = world.u8(Region::State, 0);
    set(world, m, TV, 0);
    set(world, m, RADIO, 0);
    let [kind, opponent, _] = entry(world, club, week);
    if opponent == 0 || matches!(kind, 1 | 2) {
        return;
    }
    let level = usize::from(world.u8(Region::Clubs62, rec(club, 0x37))).min(4);
    let mut tv = kind != 0;
    if kind == 0 {
        tv = rng.chance(world.image_mut(), u16::from(t.tv_n[level]), "06E8:0325");
    }
    if tv {
        set(world, m, TV, 10_000);
    }
    if tv || kind != 0 || rng.chance(world.image_mut(), u16::from(t.radio_n[level]), "06E8:036B") {
        set(world, m, RADIO, 1_000);
    }
}

/// [confirmed: F202 item 2, `06E8:0596`] sponsorship every sixth week.
fn sponsorship(world: &mut GuestWorld, t: &Tables, m: usize) {
    let club = manager_club(world, m);
    let week = world.u8(Region::State, 0);
    let value = if week % 6 == 0 {
        let level = usize::from(world.u8(Region::Clubs62, rec(club, 0x37))).min(4);
        let place = i32::from(world.u8(Region::Clubs62, rec(club, 0x36)));
        i32::from(t.sponsor[level]) * 1000 + (((17 - place) * 1000) & 0xFFFF)
    } else {
        0
    };
    set(world, m, SPONSOR, value);
}

/// [confirmed: F202 item 3, `06E8:04DB`] ground maintenance: a quarter of the stadium.
fn ground(world: &mut GuestWorld, m: usize) {
    let club = manager_club(world, m);
    let thousands = i32::from(world.u8(Region::D9e6, club - 1));
    set(world, m, GROUND, thousands * 1000 / 4);
}

/// [confirmed: F202 item 4, `06E8:051B`] the places 0 to 3 of a division are paid in the season's last week.
fn season_prize(world: &mut GuestWorld, t: &Tables, m: usize) {
    let club = manager_club(world, m);
    let level = usize::from(world.u8(Region::Clubs62, rec(club, 0x37))).min(4);
    let place = usize::from(world.u8(Region::Clubs62, rec(club, 0x36)));
    if place <= 3 {
        add(
            world,
            m,
            PENDING_PRIZE,
            i32::from(t.prize[3 * level + place]) * 1000,
        );
    }
}

/// The hook of `finance::run_with`: the statement rows of manager `m`, in the original's order.
pub fn weekly_rows(world: &mut GuestWorld, rng: &mut GameRng, m: u8) -> Result<(), Unported> {
    let t = Tables::from_world(world).ok_or(Unported("DS:02E8 (no 1-0.EXE attached)"))?;
    rows_with(world, rng, &t, usize::from(m));
    Ok(())
}

/// [designed] [`weekly_rows`] with explicit tables.
pub fn rows_with(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, m: usize) {
    sponsorship(world, t, m);
    tv_radio(world, rng, t, m);
    ground(world, m);
    if world.u8(Region::State, 0) == SEASON_END_WEEK {
        season_prize(world, t, m);
    }
}

/// [confirmed: F205 item 2, `1B55:2735`] a club's support: the draw first, then
/// `trunc((31 - place) * table * fans * factor / 30)`. `d6dd` is the friendly flag (`DS:D6DD`, F161).
fn support(world: &mut GuestWorld, rng: &mut GameRng, t: &Tables, club: usize, d6dd: bool) -> i32 {
    let week = world.u8(Region::State, 0);
    let draw = rng.draw(world.image_mut(), 999, "1B55:27B1");
    let [kind, _, flags] = entry(world, club, week);
    let fans = i32::from(world.u8(Region::D936, club - 1));
    let venue = flags & 0xF;
    let row = if venue != 0 { 12 } else { 0 };
    let g = i32::from(t.support[row + ((fans / 18).min(11)) as usize]);
    let factor = if !d6dd {
        8
    } else if kind == 0 {
        12
    } else {
        15
    };
    let place = i32::from(world.u8(Region::Clubs62, rec(club, 0x36)));
    (31 - place) * g * fans * factor / 30 + i32::from(draw)
}

/// [confirmed: F205 items 3-4, `1B55:284E`] the attendance of a shown match between `away` (`DS:D6E4`) and `home`
/// (`DS:D6E6`), the gate posted to the human clubs and the attendance history. Returns the attendance.
pub fn post_match(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    away: usize,
    home: usize,
    d6dd: bool,
) -> i32 {
    let week = world.u8(Region::State, 0);
    let mut attendance = support(world, rng, t, away, d6dd) + support(world, rng, t, home, d6dd);
    let [kind, _, flags] = entry(world, home, week);
    if flags & 0xF == 1 {
        let cap = i32::from(world.u8(Region::D9e6, home - 1)) * 1000;
        if cap < attendance {
            attendance = cap + 1 - i32::from(rng.draw(world.image_mut(), 50, "1B55:28C2"));
        }
    } else {
        let limit = i32::from(t.limit[usize::from(matches!(kind, 3 | 4))]);
        if limit < attendance / 1000 {
            attendance = limit * 1000 - i32::from(rng.draw(world.image_mut(), 500, "1B55:294F"));
        }
    }
    let level = usize::from(world.u8(Region::Clubs62, rec(home, 0x37))).min(7);
    for m in 1..=2usize {
        let club = manager_club(world, m);
        if club != 0 && (club == home || club == away) {
            let price =
                i32::from(t.price[level]) + i32::from(t.adjustment[usize::from(kind).min(9)]);
            set(world, m, PENDING_GATE, attendance * price / 2);
            let at = 0xE8 * (m - 1) + 4 * usize::from(week.wrapping_sub(1));
            world.set_u8(Region::Dcdc, at, (attendance / 1000) as u8);
            world.set_u16(Region::Dcdc, at + 1, (attendance % 1000) as u16);
            world.set_u8(Region::Dcdc, at + 3, club as u8);
        }
    }
    attendance
}

/// [confirmed: F206 item 1, `1B55:34B1`] the appearance money of a cup round for manager `m`: nothing without a club,
/// without an opponent in the club's entry of `week`, or when its kind differs from `kind`.
pub fn cup_appearance(world: &mut GuestWorld, t: &Tables, m: usize, week: u8, kind: u8) {
    let club = manager_club(world, m);
    if club == 0 {
        return;
    }
    let [entry_kind, opponent, _] = entry(world, club, week);
    if opponent == 0 || entry_kind != kind {
        return;
    }
    add(
        world,
        m,
        PENDING_PRIZE,
        i32::from(t.cup[usize::from(kind).min(8)]) * 1000,
    );
}

/// The synthetic tables of the differential (a formula both sides compute; no original byte).
pub fn diff_tables() -> Tables {
    let mut t = Tables {
        tv_n: [3, 7, 11, 19, 29],
        radio_n: [1, 3, 5, 9, 13],
        sponsor: [60, 44, 28, 12, 4],
        prize: [0; 16],
        support: [0; 24],
        limit: [70, 100],
        price: [6, 5, 5, 4, 4, 4, 5, 0],
        adjustment: [-1, -2, -2, 0, 0, 0, 2, 1, 1, 0],
        cup: [8, 31, 53, 21, 38, 0, 90, 70, 70],
    };
    for (i, v) in t.prize.iter_mut().enumerate() {
        *v = (97 - 6 * i) as u8;
    }
    for (i, v) in t.support.iter_mut().enumerate() {
        *v = if i < 12 { 1 + i as u8 / 2 } else { 9 + i as u8 };
    }
    t
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T177.py`). Tags:
/// `tvr kind opponent level seed`, `spon week level place`, `ground stadium`, `prize level place`,
/// `att week kind venue_away fans_away place_away fans_home place_home stadium level seed manager`,
/// `cup kind opponent entry_kind`.
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    let v: Vec<i64> = it.map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let t = diff_tables();
    let mut w = super::blank_world();
    w.set_u8(Region::State, 3, 1);
    w.set_u8(Region::HumanClubs, 0, 1);
    match tag {
        "tvr" if v.len() == 4 => {
            w.set_u8(Region::State, 0, 9);
            let at = 3 * 9 - 3;
            w.set_u8(Region::Clubs174, at, v[0] as u8);
            w.set_u8(Region::Clubs174, at + 1, v[1] as u8);
            w.set_u8(Region::Clubs62, rec(1, 0x37), v[2] as u8);
            let mut rng = crate::guest_rng();
            rng.set_seed(w.image_mut(), v[3] as u16);
            rows_with(&mut w, &mut rng, &t, 1);
            Some(format!(
                "{} {} {}",
                w.i32(Region::Managers, TV),
                w.i32(Region::Managers, RADIO),
                rng.seed(w.image())
            ))
        }
        "spon" if v.len() == 3 => {
            w.set_u8(Region::State, 0, v[0] as u8);
            w.set_u8(Region::Clubs62, rec(1, 0x37), v[1] as u8);
            w.set_u8(Region::Clubs62, rec(1, 0x36), v[2] as u8);
            rows_with(&mut w, &mut crate::guest_rng(), &t, 1);
            Some(w.i32(Region::Managers, SPONSOR).to_string())
        }
        "ground" if v.len() == 1 => {
            w.set_u8(Region::D9e6, 0, v[0] as u8);
            rows_with(&mut w, &mut crate::guest_rng(), &t, 1);
            Some(w.i32(Region::Managers, GROUND).to_string())
        }
        "prize" if v.len() == 2 => {
            w.set_u8(Region::State, 0, SEASON_END_WEEK);
            w.set_u8(Region::Clubs62, rec(1, 0x37), v[0] as u8);
            w.set_u8(Region::Clubs62, rec(1, 0x36), v[1] as u8);
            rows_with(&mut w, &mut crate::guest_rng(), &t, 1);
            Some(w.i32(Region::Managers, PENDING_PRIZE).to_string())
        }
        "att" if v.len() == 11 => {
            let (week, kind, venue_a) = (v[0] as u8, v[1] as u8, v[2] as u8);
            w.set_u8(Region::State, 0, week);
            let (away, home) = (2usize, 1usize);
            for (club, venue, fans, place) in [(away, venue_a, v[3], v[4]), (home, 1u8, v[5], v[6])]
            {
                let at = (club - 1) * 174 + 3 * usize::from(week) - 3;
                w.set_u8(Region::Clubs174, at, kind);
                w.set_u8(Region::Clubs174, at + 1, 9);
                w.set_u8(
                    Region::Clubs174,
                    at + 2,
                    if club == home { 1 } else { venue },
                );
                w.set_u8(Region::D936, club - 1, fans as u8);
                w.set_u8(Region::Clubs62, rec(club, 0x36), place as u8);
            }
            w.set_u8(Region::D9e6, home - 1, v[7] as u8);
            w.set_u8(Region::Clubs62, rec(home, 0x37), v[8] as u8);
            let mut rng = crate::guest_rng();
            rng.set_seed(w.image_mut(), v[9] as u16);
            let d6dd = !matches!(kind, 1 | 2 | 9);
            // the home side's venue nibble is 1 unless the payload asks for neutral ground (v[10] = 1)
            if v[10] == 1 {
                let at = (home - 1) * 174 + 3 * usize::from(week) - 3 + 2;
                w.set_u8(Region::Clubs174, at, 2);
            }
            let attendance = post_match(&mut w, &mut rng, &t, away, home, d6dd);
            let hist = (0..4)
                .map(|i| {
                    w.u8(Region::Dcdc, 4 * usize::from(week - 1) + i)
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(" ");
            Some(format!(
                "{attendance} {} {hist} {}",
                w.i32(Region::Managers, PENDING_GATE),
                rng.seed(w.image())
            ))
        }
        "cup" if v.len() == 3 => {
            let at = 3 * 9 - 3;
            w.set_u8(Region::Clubs174, at, v[2] as u8);
            w.set_u8(Region::Clubs174, at + 1, v[1] as u8);
            cup_appearance(&mut w, &t, 1, 9, v[0] as u8);
            Some(w.i32(Region::Managers, PENDING_PRIZE).to_string())
        }
        _ => None,
    }
}
