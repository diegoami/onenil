//! [WIP, not for merge] T182 Done-when 2: a synthetic league week, every value invented. It stops at `Unported("0AB9:DBC6")`.
//! Still to add: the assertions (steps, fixtures marked, table and money, the same digest twice).
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::Region;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::{guest_rng, Inputs};
use std::sync::Arc;

const HUMAN: u8 = 1;

/// Every value is invented: 80 clubs of 16 players, two league fixtures in week 5.
fn league_week() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    let exe = Exe::synthetic(&[
        (0, &[0u8; 0xA530][..]),
        (0xA26A + 5, &[0]),
        (0xBF0, &[0, 16, 32, 48, 64]),
        (0x12BE, &[0, 1, 2, 3, 2]),
        (0x12CC, &[4, 4]),
        (0x0D1A, &[1; 16]),
        (0x0D72, &[50, 50]),
        (
            0x0D74,
            &[
                1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0,
                1, 0, 1, 0,
            ],
        ),
        (0x0D90, &[3]),
    ]);
    let mut m = Machine::load(Arc::new(exe), League::new(data).unwrap(), save).unwrap();
    let w = &mut m.world;
    w.set_u8(Region::State, 0, 4);
    w.set_u8(Region::HumanClubs, 0, HUMAN);
    for i in 0..176 {
        w.set_u8(Region::TableOrder, i, i as u8 + 1);
    }
    for club in 1..=176usize {
        let base = 62 * (club - 1);
        for slot in 0..16usize {
            let id = 20 * (club - 1) + slot + 1;
            w.set_u16(Region::Clubs62, base + 2 * slot, id as u16);
            // one goalkeeper first, then four outfield classes in turn (`D29E` refuses more than three of one)
            let class = if slot == 0 {
                0u8
            } else {
                1 + (slot as u8 - 1) % 4
            };
            let p8 = [1u8, 24, 1, 2, 50, 20, class, class];
            for (k, v) in p8.iter().enumerate() {
                w.set_u8(Region::Players8, 8 * id + k, *v);
            }
            w.set_u8(Region::Players15, 15 * id + 8, 100);
        }
    }
    // the shown fixture's clubs carry the flag the menu and the season start set
    for club in [1usize, 2] {
        w.set_u8(Region::Clubs62, 62 * (club - 1) + 0x3A, 1);
    }
    for (home, away) in [(1usize, 2usize), (3, 4)] {
        for (club, opp, venue) in [(home, away, 1u8), (away, home, 0)] {
            let at = 174 * (club - 1) + 3 * 4;
            w.set_u8(Region::Clubs174, at + 1, opp as u8);
            w.set_u8(Region::Clubs174, at + 2, venue);
        }
    }
    m
}

#[test]
fn draft() {
    let mut m = league_week();
    let mut rng = guest_rng();
    let r = m.advance(&mut rng, &Inputs::default()).map(|r| r.steps_run);
    println!("league week: {r:?}");
    println!("cell {} before {}", m.u8(0x0D90), league_week().u8(0x0D90));
    rng.attach_trace();
    let mut m2 = league_week();
    let mut rng2 = guest_rng();
    rng2.attach_trace();
    let _ = m2.advance(&mut rng2, &Inputs::default());
    let trace = rng2.take_trace().unwrap();
    let mut sites = std::collections::BTreeMap::new();
    for d in &trace {
        *sites.entry(d.site.clone()).or_insert(0) += 1;
    }
    println!("draws {} {:?}", trace.len(), sites);
    for club in 1..=4usize {
        let at = 174 * (club - 1) + 3 * 4;
        let e: Vec<u8> = (0..3)
            .map(|k| m2.world.u8(Region::Clubs174, at + k))
            .collect();
        println!("club {club} entry {e:?}");
    }
}
