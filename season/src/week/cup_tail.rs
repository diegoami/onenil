//! [confirmed: archaeology F317 (`0AB9:E87A`, `1B55:73D5`), with the listing `seg_0AB9_22.asm` E87A-E8F0 and `seg_1B55_11.asm` 73D5-742F]
//! The cup weeks' tail `0AB9:E87A`: for each club of the week's fixture list (`DS:D4FB + i`, `i` = 1 ..= `DS:D686`, the list `421A` left, which the matchday walks) whose calendar kind of this week is due
//! (`DS:0D0C[kind]` = the week), `1B55:73D5` runs. `73D5` does something only when the game's week is 0x25, 0x30, 0x33, 0x35 or 0x39: it then calls `72D6`, the final's winner
//! (F206 and F487: the staff raise, byte `+0x38`, the human winner's congratulations and prize; `european::European::final_won`).
use crate::week::european::European;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// [confirmed: F317 item 2] the finals by the game's week: `(week, kind, byte +0x38, staff raise)`.
const FINALS: [(u8, u8, u8, u8); 5] = [
    (0x25, 3, 8, 2),
    (0x33, 4, 7, 2),
    (0x30, 7, 7, 4),
    (0x35, 8, 8, 4),
    (0x39, 6, 6, 6),
];

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:E87A";

/// The clubs of `list` for which `73D5` calls `72D6` in `week`, each with `72D6`'s words `(kind, slot, raise)`.
pub fn finals(
    world: &GuestWorld,
    list: &[u8],
    week: u8,
) -> Result<Vec<(u8, u8, u8, u8)>, Unported> {
    let mut out = Vec::new();
    for &club in list {
        let at = (174 * usize::from(club) + 3 * usize::from(week)).wrapping_sub(177) & 0xFFFF;
        let kind = isize::from(world.u8(Region::Clubs174, at) as i8);
        let due = world
            .ds((0x0D0C + kind) as usize & 0xFFFF, 1)
            .ok_or(Unported("DS:0D0C (no 1-0.EXE attached)"))?[0];
        if due != week {
            continue;
        }
        let state = world.u8(Region::State, 0);
        if let Some(&(_, kind, slot, raise)) = FINALS.iter().find(|f| f.0 == state) {
            out.push((club, kind, slot, raise));
        }
    }
    Ok(out)
}

/// `0AB9:E87A` over the week's fixture list.
pub fn run(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    list: &[u8],
    week: u8,
) -> Result<(), Unported> {
    for (club, kind, slot, raise) in finals(world, list, week)? {
        European::new(world, rng)?.final_won(club, week, kind, slot, raise)?;
    }
    Ok(())
}

/// The rule differential's entry (`tools/diff_rules.py`; the spec is `tools/diff/T174_cup.py`): `cup week state n`, `n` list bytes and each listed club's calendar kind of the week; the answer is `ok`, or `club kind slot raise` for each call of `72D6`.
pub fn diff(input: &str) -> Option<String> {
    use crate::machine::Machine;
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "cup" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let count = *n.get(2)? as usize;
    if n.len() != 3 + 2 * count {
        return None;
    }
    let (week, state) = (n[0] as u8, n[1] as u8);
    let list: Vec<u8> = n[3..3 + count].iter().map(|&v| v as u8).collect();
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = std::sync::Arc::new(onenil_campaign::exe::Exe::for_differential()?);
    let mut m = Machine::load(exe, League::new(data).ok()?, save).ok()?;
    m.world.set_u8(Region::State, 0, state);
    for (&club, &kind) in list.iter().zip(&n[3 + count..]) {
        let at = (174 * usize::from(club) + 3 * usize::from(week)).wrapping_sub(177);
        m.world.set_u8(Region::Clubs174, at, kind as u8);
    }
    let calls = finals(&m.world, &list, week).ok()?;
    if calls.is_empty() {
        return Some("ok".into());
    }
    Some(
        calls
            .iter()
            .map(|c| format!("{} {} {} {}", c.0, c.1, c.2, c.3))
            .collect::<Vec<_>>()
            .join(" "),
    )
}
