//! SPIKE (T207), local only: the generated 7C3F run over a machine's data segment and far blocks.
use super::{compiled::Cpu, match_graph};
use crate::{Draw, Engine};

const LEN: usize = 0x110000;
const BASE: usize = 0x10000;
const SCREENS: [(u16, usize); 8] = [
    (0xD08A, 0x90000), (0xD08E, 0x91000), (0xD092, 0x92000), (0xD096, 0x93000),
    (0xD09A, 0xB8000), (0xDD58, 0x90000), (0xDD5C, 0x91000), (0xDD60, 0x93000),
];

pub struct Block {
    /// The DS offset of the far pointer cell.
    pub slot: u16,
    pub bytes: Vec<u8>,
}

pub struct Report {
    pub result: Result<(), String>,
    pub draws: Vec<Draw>,
    /// (address, writing, cs, ip, scratch) of every unknown byte reached (read as zero after being noted).
    pub unknown: Vec<(usize, bool, u16, u16, bool)>,
    pub runs: usize,
}

pub fn run(
    routine: u16,
    ds: &mut [u8],
    blocks: &mut [Block],
    mode: (u16, usize),
    unported: &[(usize, usize)],
) -> Report {
    let mut allowed: Vec<usize> = vec![];
    let mut unknown = vec![];
    let mut runs = 0;
    loop {
        runs += 1;
        let mut image = vec![0u8; LEN];
        let mut known = vec![false; LEN];
        image[..0x10000].copy_from_slice(&ds[..0x10000]);
        known[..0x10000].fill(true);
        for &(lo, hi) in unported {
            known[lo..hi].fill(false);
        }
        let mut at = BASE;
        let mut places = vec![];
        for b in blocks.iter() {
            image[at..at + b.bytes.len()].copy_from_slice(&b.bytes);
            known[at..at + b.bytes.len()].fill(true);
            places.push(at);
            at = (at + b.bytes.len() + 15) & !15;
        }
        assert!(at <= 0x90000);
        for base in [0x90000, 0x91000, 0x92000, 0x93000, 0xB8000] {
            for i in 0..2000 {
                image[base + 2 * i] = 32;
                image[base + 2 * i + 1] = 7;
            }
            image[base + 0x90E] = 9;
            known[base..base + 4000].fill(true);
        }
        let mut injected = vec![];
        let mut put = |image: &mut Vec<u8>, known: &mut Vec<bool>, off: usize, v: &[u8]| {
            image[off..off + v.len()].copy_from_slice(v);
            known[off..off + v.len()].fill(true);
            injected.push((off, v.len()));
        };
        let far = |a: usize| {
            let mut v = [0u8; 4];
            v[..2].copy_from_slice(&((a & 15) as u16).to_le_bytes());
            v[2..].copy_from_slice(&((a >> 4) as u16).to_le_bytes());
            v
        };
        for (b, &a) in blocks.iter().zip(&places) {
            put(&mut image, &mut known, usize::from(b.slot), &far(a));
        }
        for (slot, a) in SCREENS {
            put(&mut image, &mut known, usize::from(slot), &far(a));
        }
        // the mode byte D0C0 names, and the seed pointer
        let m = blocks
            .iter()
            .position(|b| b.slot == mode.0)
            .map(|i| places[i] + mode.1)
            .expect("mode block");
        put(&mut image, &mut known, 0xD0C0, &far(m));
        let mut seed = [0u8; 4];
        seed[..2].copy_from_slice(&0xA51Cu16.to_le_bytes());
        put(&mut image, &mut known, 0xDE84, &seed);
        for off in [0xDD64, 0xDE8C, 0xDE8E] {
            put(&mut image, &mut known, off, &[0, 0]);
        }
        put(&mut image, &mut known, 0xF91F, &[0]);
        for &a in &allowed {
            known[a] = true;
        }
        let e = Engine {
            image: image.into_boxed_slice().into(),
        };
        let mut c = Cpu::new(e);
        c.known = known;
        c.flat_memory = true;
        c.code_base = 0xD79C;
        c.r[9] = c.code_base.wrapping_add(0x0AB9);
        c.r[11] = 0;
        c.r[10] = 0xB000;
        c.r[5] = 0xFE00;
        c.r[4] = 0xFDF4;
        c.stack_bounds = Some((0xBEDF4, 0xBFE0A));
        c.watch_trace = Some(vec![]);
        c.set_fuel(usize::MAX);
        let proc: super::compiled::Proc = match routine {
            0x7C3F => match_graph::p_0ab9_7c3f,
            0x7D53 => match_graph::p_0ab9_7d53,
            0x7CD4 => match_graph::p_0ab9_7cd4,
            0xB42E => match_graph::p_0ab9_b42e,
            _ => panic!("no entry"),
        };
        let result = c.invoke(proc, false, 0x0AB9, routine, 0x7E69);
        if result.is_err() {
            if let Some(miss) = c.missing.get() {
                if !miss.scratch && !allowed.contains(&miss.address) {
                    unknown.push((miss.address, miss.writing, miss.pc.0, miss.pc.1, miss.scratch));
                    allowed.push(miss.address);
                    continue;
                }
                unknown.push((miss.address, miss.writing, miss.pc.0, miss.pc.1, miss.scratch));
            }
        }
        // write back, the pointer and injected cells keeping the machine's own bytes
        let keep: Vec<(usize, Vec<u8>)> = injected
            .iter()
            .map(|&(o, n)| (o, ds[o..o + n].to_vec()))
            .collect();
        ds[..0x10000].copy_from_slice(&c.e.image[0..0x10000]);
        for (o, v) in keep {
            ds[o..o + v.len()].copy_from_slice(&v);
        }
        for (b, &a) in blocks.iter_mut().zip(&places) {
            let n = b.bytes.len();
            b.bytes.copy_from_slice(&c.e.image[a..a + n]);
        }
        let result = result.map_err(|e| format!("{e}; pc={:04X}:{:04X}; tick={}", c.pc.0, c.pc.1, c.watch_tick));
        return Report {
            result,
            draws: std::mem::take(&mut c.draws),
            unknown,
            runs,
        };
    }
}
