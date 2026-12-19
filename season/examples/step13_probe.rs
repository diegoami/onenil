//! [designed: T169] Reads states from stdin and prints step 13's flags, for `tools/step13_oracle.py`.
//! A line: `week human1 human2 k1..k176 s1..s176`, where `k<c>` is club c's calendar kind at the
//! byte step 13 reads and `s<c>` its stale flag byte. Output: the 176 flag bytes.
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::week::step13_flags;
use std::io::BufRead;

fn world() -> GuestWorld {
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    GuestWorld::load(save, League::new(data).unwrap()).unwrap()
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let v: Vec<u8> = line
            .split_whitespace()
            .map(|t| t.parse().unwrap())
            .collect();
        let mut w = world();
        let week = v[0];
        w.set_u8(Region::State, 0, week);
        w.set_u8(Region::HumanClubs, 0, v[1]);
        w.set_u8(Region::HumanClubs, 1, v[2]);
        for c in 0..176 {
            let at = 174 * c + 3 * usize::from(week);
            if at < Region::Clubs174.size() {
                w.set_u8(Region::Clubs174, at, v[3 + c]);
            }
            w.set_u8(Region::Clubs62, 62 * c + 0x3A, v[3 + 176 + c]);
        }
        step13_flags(&mut w);
        let out: Vec<String> = (0..176)
            .map(|c| w.u8(Region::Clubs62, 62 * c + 0x3A).to_string())
            .collect();
        println!("{}", out.join(" "));
    }
}
