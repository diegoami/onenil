//! [designed: T179] The computer clubs' transfer market (`06E8:3A1D`, `06E8:2BA1`). Owner: T179.
//!
//! [confirmed: archaeology F190, `runs/T193`] for each player of the week's sale list: the attempts, one candidate
//! club per attempt (`random(0xB0)`), the buyer's room, the rating window, the country, the formation row and the
//! position quota; [confirmed: F192, `runs/T195`] the arrival (`2CEA`, the new contract, the displaced teammate);
//! [confirmed: F191, `runs/T194`] the seller's three best-player records (`6447`).
//!
//! The sale list is `contracts::weekly_pass`'s return value (T178): its home is T240's `Machine` (`DS:D686`,
//! `DS:D1DA`); that move is a follow-up. The human side (`06E8:36EA`) is not ported here. The news page's lines (`346F`, F220) are
//! returned as data for the screen.
use super::contracts;
use super::new_players::{self, Tables as PlayerTables};
use crate::{GameRng, Inputs, TransferNews, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// The task that ports this file.
pub const OWNER: &str = "T179";
/// The routine the first call reaches.
pub const ROUTINE: &str = "06E8:3A1D";

/// The tables of the market (`DS` offsets in the comments); the formation rows are `new_players::Tables`'.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tables {
    /// `DS:A262`: a club's capacity by level (8).
    pub capacity: [u8; 8],
    /// `DS:0362`: the quota of a position (14).
    pub quota: [u8; 14],
    /// `DS:0378`: the attempts, weeks from 5 then weeks below 5 (2).
    pub attempts: [u8; 2],
}

impl Tables {
    /// Read the tables from the executable attached to the world; `None` without one.
    pub fn from_world(world: &GuestWorld) -> Option<Self> {
        let mut t = Self {
            capacity: [0; 8],
            quota: [0; 14],
            attempts: [0; 2],
        };
        t.capacity.copy_from_slice(world.ds(0xA262, 8)?);
        t.quota.copy_from_slice(world.ds(0x362, 14)?);
        t.attempts.copy_from_slice(world.ds(0x378, 2)?);
        Some(t)
    }
}

/// The league file's bytes the buyer search reads: `DS:D7B6` (a club's country), `DS:D7AE` (a player's nationality) and
/// `DS:D885` (a club's formation), as `GuestWorld::league_region` holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeagueBytes {
    pub country: Vec<u8>,
    pub nationality: Vec<u8>,
    pub formation: Vec<u8>,
}

impl LeagueBytes {
    pub fn from_world(world: &GuestWorld) -> Self {
        Self {
            country: world.league_region(LeagueRegion::ClubBlockA).to_vec(),
            nationality: world.league_region(LeagueRegion::PlayerBlockB).to_vec(),
            formation: world.league_region(LeagueRegion::ClubBlockC).to_vec(),
        }
    }
}

fn p8(id: usize, f: usize) -> usize {
    8 * id + f
}

fn p15(id: usize, f: usize) -> usize {
    15 * id + f
}

fn rec(club: usize, at: usize) -> usize {
    62 * (club - 1) + at
}

fn is_human(world: &GuestWorld, club: usize) -> bool {
    club != 0 && (0..2).any(|k| usize::from(world.u8(Region::HumanClubs, k)) == club)
}

/// [confirmed: F190 item 1, `06E8:3A1D` 3A66-3AB2] a human club's player is offered nine times; any other once, twice in the
/// weeks below 5 (the loop is a do-while: the count is at least one).
pub fn attempts(t: &Tables, human: bool, week: u8) -> usize {
    if human {
        9
    } else {
        usize::from(t.attempts[usize::from(week < 5)]).max(1)
    }
}

/// [confirmed: F190 item 7, `06E8:2B23`] the buyer's players of the position are fewer than the position's quota.
fn quota_free(world: &GuestWorld, t: &Tables, club: usize, position: u8) -> bool {
    let size = usize::from(world.u8(Region::Clubs62, rec(club, 0x32)));
    let count = (0..size.min(20))
        .filter(|&k| {
            let id = usize::from(world.u16(Region::Clubs62, rec(club, 2 * k)));
            world.u8(Region::Players8, p8(id, 7)) == position
        })
        .count();
    usize::from(t.quota[usize::from(position).min(13)]) > count
}

/// [confirmed: F190 items 2-7, F451 item 1 (T456), F400, `06E8:2BA1`] one attempt for `pid`: a candidate club `random(0xB0)`, then the tests in the order of the
/// routine; 0 for no buyer. A read the bytes held cannot answer stops as `Unported` (nothing has been written by then: the routine writes only the draws).
pub fn buyer(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    nt: &PlayerTables,
    league: &LeagueBytes,
    pid: usize,
) -> Result<usize, Unported> {
    let c = usize::from(rng.draw(world.image_mut(), 0xB0, "06E8:2BC4"));
    let own = usize::from(world.u8(Region::Players8, p8(pid, 0)));
    if c == own || is_human(world, c) {
        return Ok(0);
    }
    // 2C01: the room: `ds[0xA262 + level]` (the level byte sign-extended: `cbw`) is at least the squad size (a club at capacity still buys)
    let level = i16::from(world.u8(Region::Clubs62, rec(c, 0x37)) as i8);
    let capacity = match usize::try_from(level) {
        Ok(l) if l < t.capacity.len() => t.capacity[l],
        _ => *world
            .ds((0xA262 + i32::from(level)) as usize & 0xFFFF, 1)
            .and_then(|b| b.first())
            .ok_or(Unported("06E8:2C01 (a level byte outside DS:A262 ..)"))?,
    };
    if capacity < world.u8(Region::Clubs62, rec(c, 0x32)) {
        return Ok(0);
    }
    // 2C11: the rating window
    let rank = i32::from(world.u8(Region::Clubs62, rec(c, 0x33)));
    let rating = i32::from(world.u8(Region::Players8, p8(pid, 4)));
    if (0xB1 - rank - (rating - 0x50)).abs() >= 12 {
        return Ok(0);
    }
    // 2C45: the country: g(x) = [DS:D7B6][x - 1] for the player's club byte, the nationality, or one in ten (only then `0D1C`)
    let country = |club: usize| league.country[club - 1];
    let nationality = league.nationality[pid];
    let same = if own != 0 {
        country(own) == country(c)
    } else if nationality == country(c) {
        false // the answer does not depend on g(0): the nationality passes
    } else {
        // g(0) is the byte before the country block in the game's memory, which the league file does not hold
        return Err(Unported("06E8:2C45 (g(0): the byte before [DS:D7B6])"));
    };
    if !same && nationality != country(c) && !rng.chance(world.image_mut(), 10, "06E8:2CA4") {
        return Ok(0);
    }
    // 2CA8: `Pos(position, formation string)` (F400: `26C9:0BFE`; `0C6F` makes the one-byte string and ignores the stale high byte): the string is
    // `DS:9404 + 14 * formation`, a Pascal string whose length byte is its own (a length above 13 reads on into the next row, as the original does)
    let position = world.u8(Region::Players8, p8(pid, 7));
    let formation = usize::from(league.formation[c - 1]);
    let row = 14 * formation;
    let length = usize::from(
        *world
            .ds(0x9404 + row, 1)
            .or_else(|| nt.rows.get(row..row + 1))
            .and_then(|b| b.first())
            .ok_or(Unported("06E8:2CA8 (a formation row outside DS:9404 ..)"))?,
    );
    let text = world
        .ds(0x9404 + row + 1, length)
        .or_else(|| nt.rows.get(row + 1..row + 1 + length))
        .ok_or(Unported(
            "06E8:2CA8 (a formation string past the bytes held)",
        ))?;
    if !text.contains(&position) {
        return Ok(0);
    }
    // 2CD6: the place
    if !quota_free(world, t, c, position) {
        return Ok(0);
    }
    Ok(c)
}

/// [confirmed: F191 item 1 with its F355 correction, `1B55:6447` (64BB-64DD)] the seller's three records of the best players
/// it has had (the 46-byte club record of `[DS:DCC0]`): the games (`+0x28`), byte `+5` of the player's **15-byte** record
/// (`+0x1C`, not for a goalkeeper) and the second value word (`+0x22`, not for a goalkeeper: F232), each only when strictly
/// above the record.
pub fn best_records(world: &mut GuestWorld, pid: usize, club: usize) {
    let base = 46 * (club - 1);
    let position = world.u8(Region::Players8, p8(pid, 7));
    let class = world.u8(Region::Initials, pid);
    let put = |world: &mut GuestWorld, entry: usize, value: u16| {
        if value > world.u16(Region::Clubs46, base + entry + 2) {
            world.set_u16(Region::Clubs46, base + entry, pid as u16);
            world.set_u16(Region::Clubs46, base + entry + 2, value);
            world.set_u8(Region::Clubs46, base + entry + 4, class);
            world.set_u8(Region::Clubs46, base + entry + 5, position);
        }
    };
    let w0 = world.u16(Region::Players15, p15(pid, 0));
    put(world, 0x28, w0);
    if position != 0 {
        let b5 = u16::from(world.u8(Region::Players15, p15(pid, 5)));
        put(world, 0x1C, b5);
        let w2 = world.u16(Region::Players15, p15(pid, 2));
        put(world, 0x22, w2);
    }
}

/// [confirmed: F192 item 3, `06E8:2CEA`] the arrival: the id in the buyer's slot `size + 1`, the size raised, the club byte,
/// the 15-byte words `+0` and `+2` zeroed.
pub fn arrive(world: &mut GuestWorld, pid: usize, buyer: usize) {
    let size = usize::from(world.u8(Region::Clubs62, rec(buyer, 0x32)));
    if size < 20 {
        world.set_u16(Region::Clubs62, rec(buyer, 2 * size), pid as u16);
    }
    world.set_u8(Region::Clubs62, rec(buyer, 0x32), (size + 1) as u8);
    world.set_u8(Region::Players8, p8(pid, 0), buyer as u8);
    world.set_u16(Region::Players15, p15(pid, 0), 0);
    world.set_u16(Region::Players15, p15(pid, 2), 0);
}

/// [confirmed: F192 item 5, `06E8:3378`] from the buyer's last slot down, the first player other than `pid` with the same
/// position byte `+7` gets the mark 2 (`p15[0xD]`); returns him.
pub fn displace(world: &mut GuestWorld, pid: usize, buyer: usize) -> Option<usize> {
    let size = usize::from(world.u8(Region::Clubs62, rec(buyer, 0x32)));
    let position = world.u8(Region::Players8, p8(pid, 7));
    for k in (1..=size.min(20)).rev() {
        let id = usize::from(world.u16(Region::Clubs62, rec(buyer, 2 * (k - 1))));
        if id == 0 || id == pid {
            continue;
        }
        if world.u8(Region::Players8, p8(id, 7)) == position {
            world.set_u8(Region::Players15, p15(id, 0xD), 2);
            return Some(id);
        }
    }
    None
}

/// [confirmed: F190 item 8, F192, `06E8:3A1D` 3ABA-3B2E] the sale of `pid` to `buyer`: the seller's records, the arrival, the
/// new contract (the mark is cleared), the displaced teammate (a goalkeeper, or a coin flip), the seller's slot (F189), and
/// `p8[6] := p8[7]`. A stop of the seller's refill or closing leaves the world as it was.
pub fn transfer(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    nt: &PlayerTables,
    pid: usize,
    buyer: usize,
) -> Result<(), Unported> {
    let seller = usize::from(world.u8(Region::Players8, p8(pid, 0)));
    let backup = world.clone();
    best_records(world, pid, seller);
    join(world, rng, nt, pid, buyer);
    if let Err(stop) = new_players::leave(world, rng, nt, seller, pid) {
        *world = backup;
        return Err(stop);
    }
    let p7 = world.u8(Region::Players8, p8(pid, 7));
    world.set_u8(Region::Players8, p8(pid, 6), p7);
    Ok(())
}

/// [confirmed: F192, `06E8:3576`] the player at his new club: the arrival, the new contract (the mark is cleared) and the
/// displaced teammate (a goalkeeper, or a coin flip).
pub fn join(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    nt: &PlayerTables,
    pid: usize,
    buyer: usize,
) {
    arrive(world, pid, buyer);
    new_players::renew_contract(world, rng, nt, pid);
    let position = world.u8(Region::Players8, p8(pid, 7));
    if position == 0 || rng.coin(world.image_mut(), "06E8:35ED") {
        displace(world, pid, buyer);
    }
}

/// `06E8:3A1D` for one listed player: the attempts, then the transfer to the first buyer. A human club's player goes to
/// the offer to the human (`36EA`, `transfers::sale`: the headless week answers N, O11).
pub fn sell(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &Tables,
    nt: &PlayerTables,
    league: &LeagueBytes,
    pid: usize,
) -> Result<Option<usize>, Unported> {
    let seller = usize::from(world.u8(Region::Players8, p8(pid, 0)));
    let human = is_human(world, seller);
    let week = world.u8(Region::State, 0);
    let backup = world.clone();
    let mut found = 0;
    for _ in 0..attempts(t, human, week) {
        found = match buyer(world, rng, t, nt, league, pid) {
            Ok(club) => club,
            Err(stop) => {
                // a stop leaves the world as it was (the candidate's draw included)
                *world = backup;
                return Err(stop);
            }
        };
        if found != 0 {
            break;
        }
    }
    if found == 0 {
        return Ok(None);
    }
    if human {
        let prices = crate::transfers::Tables::from_world(world)
            .ok_or(Unported("DS:9828 (no 1-0.EXE attached)"))?;
        let sold = crate::transfers::sale(world, rng, &prices, nt, pid, found)?;
        return Ok(sold.then_some(found));
    }
    transfer(world, rng, nt, pid, found)?;
    Ok(Some(found))
}

/// The market step: the contracts pass builds the list (`01EF:01B2`), then each listed player is offered (`06E8:3A1D`).
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, inputs: &Inputs) -> Result<(), Unported> {
    run_with(world, rng, inputs, [0, 0]).map(drop)
}

/// `run` with `DS:D142[1]` and `[2]`, the managers' best players of their last matches, from the machine's cells.
pub fn run_with(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    _inputs: &Inputs,
    best: [u16; 2],
) -> Result<Vec<TransferNews>, Unported> {
    let nt = PlayerTables::from_world(world).ok_or(Unported("DS:1313 (no 1-0.EXE attached)"))?;
    let t = Tables::from_world(world).ok_or(Unported("DS:A262 (no 1-0.EXE attached)"))?;
    let wages = super::finance::WageTables::from_world(world)
        .ok_or(Unported("DS:9828 (no 1-0.EXE attached)"))?;
    // [confirmed: F193, F207] the human managers' branch `01EF:0000` is `human_contracts::human_branch` (T191)
    let list = contracts::weekly_pass(world, rng, &nt, &mut |w, r, m, list| {
        super::human_contracts::human_branch(w, r, &wages, m, list, best)
    })?;
    let league = LeagueBytes::from_world(world);
    let mut news = Vec::new();
    for pid in list {
        let player = usize::from(pid);
        let seller = world.u8(Region::Players8, p8(player, 0));
        let colour = row_colour(world, player);
        if let Some(buyer) = sell(world, rng, &t, &nt, &league, player)? {
            // [confirmed: F192 item 4, F551] `3576` draws the line for a computer club's transfer and for a sale of a
            // human's player alike
            news.push(TransferNews {
                player: pid,
                seller,
                buyer: buyer as u8,
                colour,
            });
        }
    }
    Ok(news)
}

/// [confirmed: F624, `1B55:724A`] a player row's colour: 6 without fitness (`p15[8]`), 5 with bit 7 or 5 of `p15[0xB]`, 4
/// with bit 1, else the position's (`DS:8708`). Without an executable, the plain text's 7.
pub fn row_colour(world: &GuestWorld, pid: usize) -> u8 {
    let flags = world.u8(Region::Players15, p15(pid, 0xB));
    if world.u8(Region::Players15, p15(pid, 8)) == 0 {
        6
    } else if flags & 0xA0 != 0 {
        5
    } else if flags & 2 != 0 {
        4
    } else {
        let position = usize::from(world.u8(Region::Players8, p8(pid, 7)));
        world.ds(0x8708 + position, 1).map_or(7, |b| b[0])
    }
}

/// The synthetic tables of the differential (a formula both sides compute; no original byte).
pub fn diff_tables() -> Tables {
    Tables {
        capacity: [19, 17, 15, 14, 13, 12, 16, 0],
        quota: [3, 2, 4, 3, 2, 4, 3, 3, 2, 4, 3, 2, 4, 3],
        attempts: [0, 2],
    }
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T179.py`). Tags:
/// `buyer seed level size rank rating nationality country_own country_c formation position count`, `best v28 v1c v22 w0 b5 w2 pos`, `arrive size pid coin p7 p7_1..p7_k`, `attempts week human`.
/// The first draws one candidate among 176 identical clubs but the player's own (club 1) and the human club (club 2).
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    let v: Vec<i64> = it.map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let t = diff_tables();
    let mut nt = new_players::diff_tables();
    // the formation strings of the differential are Pascal strings of 13 bytes (the real rows' length byte), as the oracle's `wanted_position` reads them
    for row in 0..41 {
        nt.rows[14 * row] = 13;
    }
    match tag {
        "attempts" if v.len() == 2 => Some(attempts(&t, v[1] != 0, v[0] as u8).to_string()),
        "buyer" if v.len() == 11 => {
            let mut w = super::blank_world();
            let (own, human) = (1usize, 2usize);
            w.set_u8(Region::HumanClubs, 0, human as u8);
            let pid = 1usize;
            w.set_u8(Region::Players8, p8(pid, 0), own as u8);
            w.set_u8(Region::Players8, p8(pid, 4), v[4] as u8);
            w.set_u8(Region::Players8, p8(pid, 7), v[9] as u8);
            let mut league = LeagueBytes {
                country: vec![0; 176],
                nationality: vec![0; 3921],
                formation: vec![0; 176],
            };
            league.nationality[pid] = v[5] as u8;
            for c in 1..=176usize {
                w.set_u8(Region::Clubs62, rec(c, 0x37), v[1] as u8);
                w.set_u8(Region::Clubs62, rec(c, 0x32), v[2] as u8);
                w.set_u8(Region::Clubs62, rec(c, 0x33), v[3] as u8);
                league.country[c - 1] = if c == own { v[6] as u8 } else { v[7] as u8 };
                league.formation[c - 1] = v[8] as u8;
            }
            // the buyer's squad: `count` players of the position, from id 100 up, on every club but the own and human ones
            let count = v[10] as usize;
            for c in 1..=176usize {
                for k in 0..count.min(20) {
                    let id = 100 + 20 * c + k;
                    w.set_u16(Region::Clubs62, rec(c, 2 * k), id as u16);
                    w.set_u8(Region::Players8, p8(id, 7), v[9] as u8);
                }
            }
            let mut rng = crate::guest_rng();
            rng.set_seed(w.image_mut(), v[0] as u16);
            let b = buyer(&mut w, &mut rng, &t, &nt, &league, pid).ok()?;
            Some(format!("{b} {}", rng.seed(w.image())))
        }
        "best" if v.len() == 7 => {
            let mut w = super::blank_world();
            let (pid, club) = (3usize, 1usize);
            let base = 46 * (club - 1);
            w.set_u16(Region::Clubs46, base + 0x2A, v[0] as u16);
            w.set_u16(Region::Clubs46, base + 0x1E, v[1] as u16);
            w.set_u16(Region::Clubs46, base + 0x24, v[2] as u16);
            w.set_u16(Region::Players15, p15(pid, 0), v[3] as u16);
            w.set_u16(Region::Players15, p15(pid, 2), v[5] as u16);
            // byte +5 of the 15-byte record; the 8-byte record's +5 is another byte, so that reading it shows
            w.set_u8(Region::Players15, p15(pid, 5), v[4] as u8);
            w.set_u8(Region::Players8, p8(pid, 5), (v[4] as u8) ^ 0x5A);
            w.set_u8(Region::Players8, p8(pid, 7), v[6] as u8);
            best_records(&mut w, pid, club);
            let at = |e: usize| {
                format!(
                    "{} {}",
                    w.u16(Region::Clubs46, base + e),
                    w.u16(Region::Clubs46, base + e + 2)
                )
            };
            Some(format!("{} {} {}", at(0x28), at(0x1C), at(0x22)))
        }
        "arrive" if v.len() >= 4 => {
            let mut w = super::blank_world();
            let (size, pid, coin) = (v[0] as usize, v[1] as usize, v[2] != 0);
            let buyer = 5usize;
            w.set_u8(Region::Clubs62, rec(buyer, 0x32), size as u8);
            let p7s = &v[4..];
            let positions: Vec<u8> = p7s.iter().map(|&x| x as u8).collect();
            for (k, id) in (1..=size).enumerate() {
                let id = 200 + id;
                w.set_u16(Region::Clubs62, rec(buyer, 2 * k), id as u16);
                w.set_u8(
                    Region::Players8,
                    p8(id, 7),
                    positions.get(k).copied().unwrap_or(9),
                );
            }
            w.set_u8(Region::Players8, p8(pid, 7), v[3] as u8);
            arrive(&mut w, pid, buyer);
            let marked = if v[3] == 0 || coin {
                displace(&mut w, pid, buyer)
            } else {
                None
            };
            let words: Vec<String> = (0..20)
                .map(|k| w.u16(Region::Clubs62, rec(buyer, 2 * k)).to_string())
                .collect();
            Some(format!(
                "{} {} {}",
                w.u8(Region::Clubs62, rec(buyer, 0x32)),
                marked.unwrap_or(0),
                words.join(" ")
            ))
        }
        _ => None,
    }
}
