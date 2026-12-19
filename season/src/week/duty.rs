//! [confirmed: archaeology F162, `runs/T162`; `seg_1B55_10.asm` 6D04-6D01, `seg_1B55_11.asm` 6DE4-6EDE, `seg_01EF_07.asm` 4E5D-4E70]
//! International duty: every sixth week (the week byte a multiple of 6) `1B55:6E74` calls up, for each human
//! manager, up to five of the club's foreign internationals; they miss the club's next match
//! (`eligibility::cannot_play`: bit 2 of `p15[0xB]`).
//!
//! For each manager slot 1 and 2 whose club is not 0, with the club's country (`[DS:D7B6]`, one byte per club) and
//! the count of players called so far (0 at the start, shared by the manager's two lists), `6E40` is run on two
//! 20-word lists, the club's squad (words 0 ..= 19 of its record) and the game state's list at `+0x30 + 40 m`: it
//! shuffles a copy (`6DE4`: ten swaps of two entries chosen by `random(20)`, the first draw first), walks it
//! (`6D04`) and restores it. The walk skips an empty word and stops calling at five; a player is called when his
//! nationality (`[DS:D7AE]`, a byte per player) is not the club's country, his rating byte `p8[4]` exceeds
//! `180 + random(100)` (the draw is made only for a foreign player), his signed fitness `p15[8]` is above 0 and
//! bit 1 of `p15[0xB]` (a capped international) is set; the call-up sets bit 2.
//!
//! [designed] Rule 18's third departure (internationals tired, not absent) is later and separate: this reproduces
//! the absence. The draws' sites are the return addresses of the original's calls.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, LeagueRegion, Region};

/// The task that ports this file.
pub const OWNER: &str = "T185";
/// The routine the first call reaches.
pub const ROUTINE: &str = "1B55:6E74";

const SQUAD_WORDS: usize = 20;
/// The most players of one manager called up.
const LIMIT: u16 = 5;

/// A list of twenty words in the world: a club's squad or a state list.
#[derive(Clone, Copy)]
enum List {
    Club(u8),
    State(usize),
}

fn read_list(world: &GuestWorld, list: List) -> [u16; SQUAD_WORDS] {
    std::array::from_fn(|k| match list {
        List::Club(c) => world.u16(Region::Clubs62, 62 * (usize::from(c) - 1) + 2 * k),
        List::State(at) => world.u16(Region::State, at + 2 * k),
    })
}

/// `1B55:6DE4`: the shuffled copy of a list: ten swaps of two entries picked by `random(20)`.
fn shuffled(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    mut words: [u16; SQUAD_WORDS],
) -> [u16; SQUAD_WORDS] {
    for _ in 0..10 {
        let a = usize::from(rng.draw(world.image_mut(), 20, "1B55:6E0E")) - 1;
        let b = usize::from(rng.draw(world.image_mut(), 20, "1B55:6E22")) - 1;
        words.swap(a, b);
    }
    words
}

/// `1B55:6D04`: the walk of a shuffled list; `count` is the manager's players called so far.
fn walk(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    words: &[u16; SQUAD_WORDS],
    country: u8,
    count: &mut u16,
) {
    for &id in words {
        if id == 0 || *count >= LIMIT {
            continue;
        }
        let nationality = world.league_region(LeagueRegion::PlayerBlockB)[usize::from(id)];
        if nationality == country {
            continue;
        }
        let threshold = 180 + i32::from(rng.draw(world.image_mut(), 100, "1B55:6D92"));
        let rating = i32::from(world.u8(Region::Players8, 8 * usize::from(id) + 4));
        if rating <= threshold {
            continue;
        }
        let at = 15 * usize::from(id);
        if (world.u8(Region::Players15, at + 8) as i8) <= 0 {
            continue;
        }
        let bits = world.u8(Region::Players15, at + 0xB);
        if bits & 0x01 == 0 {
            continue;
        }
        world.set_u8(Region::Players15, at + 0xB, bits | 0x02);
        *count += 1;
    }
}

/// `1B55:6E74`: the call-up of the human managers' clubs.
pub fn call_up(world: &mut GuestWorld, rng: &mut GameRng) {
    for manager in 1..=2usize {
        let club = world.u8(Region::HumanClubs, manager - 1);
        if club == 0 {
            continue;
        }
        let country = world.league_region(LeagueRegion::ClubBlockA)[usize::from(club) - 1];
        let mut count = 0u16;
        for list in [List::Club(club), List::State(0x30 + 40 * manager)] {
            let words = shuffled(world, rng, read_list(world, list));
            walk(world, rng, &words, country, &mut count);
        }
    }
}

/// Step 9 of the week: the call-up on a week that is a multiple of six.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    if world.u8(Region::State, 0) % 6 == 0 {
        call_up(world, rng);
    }
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T185.py`). `play id fitness bits`:
/// `1B55:4F89` (`eligibility::cannot_play`). `duty seed human1 human2 country1 country2`, then four lists of 20 ids (the
/// first manager's squad and state list, the second's), then for the ids 1 ..= 60 the nationality, the rating, the fitness
/// and the bits: the answer is the 60 bits after `1B55:6E74` and the seed.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    let op = words.next()?;
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let nationality_at = 16_299 + pool + 1 + 7_844 + 3_921;
    match op {
        "play" if n.len() == 3 => {
            let mut w = GuestWorld::load(save, League::new(data).ok()?).ok()?;
            let id = n[0] as u16;
            w.set_u8(Region::Players15, 15 * usize::from(id) + 8, n[1] as u8);
            w.set_u8(Region::Players15, 15 * usize::from(id) + 0xB, n[2] as u8);
            Some(u8::from(super::eligibility::cannot_play(&w, id)).to_string())
        }
        "duty" if n.len() == 5 + 80 + 60 * 4 => {
            let (seed, h1, h2) = (n[0] as u16, n[1] as u8, n[2] as u8);
            data[2_934 + usize::from(h1).max(1) - 1] = n[3] as u8;
            data[2_934 + usize::from(h2).max(1) - 1] = n[4] as u8;
            let table = &n[5..];
            // ids 1 ..= 60: nationality, rating, fitness, bits (after the 80 list words)
            for id in 1..=60usize {
                data[nationality_at + id] = table[80 + 4 * (id - 1)] as u8;
            }
            let mut w = GuestWorld::load(save, League::new(data).ok()?).ok()?;
            w.set_u8(Region::HumanClubs, 0, h1);
            w.set_u8(Region::HumanClubs, 1, h2);
            for (m, club) in [(1usize, h1), (2, h2)] {
                for k in 0..20 {
                    let squad = table[40 * (m - 1) + k] as u16;
                    let state = table[40 * (m - 1) + 20 + k] as u16;
                    if club != 0 {
                        w.set_u16(Region::Clubs62, 62 * (usize::from(club) - 1) + 2 * k, squad);
                    }
                    w.set_u16(Region::State, 0x30 + 40 * m + 2 * k, state);
                }
            }
            for id in 1..=60usize {
                let base = 80 + 4 * (id - 1);
                w.set_u8(Region::Players8, 8 * id + 4, table[base + 1] as u8);
                w.set_u8(Region::Players15, 15 * id + 8, table[base + 2] as u8);
                w.set_u8(Region::Players15, 15 * id + 0xB, table[base + 3] as u8);
            }
            w.set_u16(Region::Seed, 0, seed);
            call_up(&mut w, &mut crate::guest_rng());
            let mut out: Vec<u32> = (1..=60)
                .map(|id| u32::from(w.u8(Region::Players15, 15 * id + 0xB)))
                .collect();
            out.push(u32::from(w.u16(Region::Seed, 0)));
            Some(out.iter().map(u32::to_string).collect::<Vec<_>>().join(" "))
        }
        _ => None,
    }
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}
