//! [designed: T167] The game's one RNG stream, held in the image, with a draw trace.
//!
//! [confirmed: archaeology F02, `24BC:0CDC`] The studio's LCG on the seed word: `s' = s * 0x7ABD +
//! 0x1B0F` (mod 2^16, unsigned `MUL`), stored back before the scaling.
//! [confirmed: archaeology F175] `random(n) = (s' * n) >> 16 + 1`, an integer in `1 ..= n`, one step
//! per call whatever `n` is; `n = 0` is the routine's own edge and gives 1 (`mul` by 0, `inc dx`).
//! The seed is the word at `[DS:DE84]`'s far pointer. Two homes, not one:
//! - the engine's own slice image stores the decoded word at `DS:A51C` (`lib.rs`, F02: `24BC:1F1F`-`1F27`);
//! - [confirmed: archaeology F167] in a save the seed is the 2-byte block listed as `[DS:DE84] 2`, which
//!   is what the guest image (T166) connects to, not `A51C`.
//! [confirmed: archaeology F06/F08] The harness traces every draw by its site.

use crate::native_image::Image;

/// The seed word's address in the engine's own image (`DS:A51C`, F02).
pub const ENGINE_SEED: usize = 0xA51C;

/// [confirmed: F02] One step of the generator, wrapping at 16 bits.
pub fn next_seed(seed: u16) -> u16 {
    seed.wrapping_mul(0x7ABD).wrapping_add(0x1B0F)
}

/// [confirmed: F175] The scaled result for a stepped seed: `1 ..= n` (1 when `n` is 0).
pub fn scale(stepped: u16, n: u16) -> u16 {
    (((stepped as u32 * n as u32) >> 16) + 1) as u16
}

/// A little-endian word view of an image, so the engine's tracked image and a plain buffer both serve.
pub trait SeedImage {
    fn seed_word(&self, address: usize) -> u16;
    fn set_seed_word(&mut self, address: usize, value: u16);
}

impl SeedImage for [u8] {
    fn seed_word(&self, address: usize) -> u16 {
        u16::from_le_bytes([self[address], self[address + 1]])
    }
    fn set_seed_word(&mut self, address: usize, value: u16) {
        self[address..address + 2].copy_from_slice(&value.to_le_bytes());
    }
}

impl SeedImage for Image {
    fn seed_word(&self, address: usize) -> u16 {
        u16::from_le_bytes([self[address], self[address + 1]])
    }
    fn set_seed_word(&mut self, address: usize, value: u16) {
        self[address..address + 2].copy_from_slice(&value.to_le_bytes());
    }
}

/// One traced draw: `(draw index, site, n, value)` plus the seed on both sides of the step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawRecord {
    pub index: u64,
    pub site: String,
    pub n: u16,
    pub value: u16,
    pub seed_before: u16,
    pub seed_after: u16,
}

/// The generator: the state is the seed word in the image; only the address and the trace live here.
#[derive(Clone, Debug)]
pub struct GameRng {
    seed_address: usize,
    draws: u64,
    trace: Option<Vec<DrawRecord>>,
}

impl GameRng {
    /// A generator over the seed word at `seed_address` of whichever image it is given.
    pub fn at(seed_address: usize) -> Self {
        Self {
            seed_address,
            draws: 0,
            trace: None,
        }
    }

    /// A generator at the engine's own image's seed (`DS:A51C`).
    pub fn engine() -> Self {
        Self::at(ENGINE_SEED)
    }

    /// SPIKE (local only)
    pub fn count(&self) -> u64 {
        self.draws
    }

    /// Record every following draw.
    pub fn attach_trace(&mut self) {
        self.trace.get_or_insert_with(Vec::new);
    }

    /// [designed: T174] Draws another stepper made over the same seed word join this stream, each as
    /// `(site, n, value, seed_before, seed_after)`.
    pub fn absorb(&mut self, records: impl IntoIterator<Item = (String, u16, u16, u16, u16)>) {
        for (site, n, value, seed_before, seed_after) in records {
            if let Some(trace) = &mut self.trace {
                trace.push(DrawRecord {
                    index: self.draws,
                    site,
                    n,
                    value,
                    seed_before,
                    seed_after,
                });
            }
            self.draws += 1;
        }
    }

    /// Take the recorded draws, leaving an attached empty trace; `None` if none is attached.
    pub fn take_trace(&mut self) -> Option<Vec<DrawRecord>> {
        self.trace.as_mut().map(std::mem::take)
    }

    /// Draws made through this generator (the next record's `index`).
    pub fn draw_count(&self) -> u64 {
        self.draws
    }

    pub fn seed<I: SeedImage + ?Sized>(&self, image: &I) -> u16 {
        image.seed_word(self.seed_address)
    }

    pub fn set_seed<I: SeedImage + ?Sized>(&self, image: &mut I, seed: u16) {
        image.set_seed_word(self.seed_address, seed);
    }

    /// `random(n)`: steps the seed in the image, returns `1 ..= n` (F02, F175).
    pub fn draw<I: SeedImage + ?Sized>(&mut self, image: &mut I, n: u16, site: &str) -> u16 {
        let before = image.seed_word(self.seed_address);
        let after = next_seed(before);
        image.set_seed_word(self.seed_address, after);
        let value = scale(after, n);
        if let Some(trace) = &mut self.trace {
            trace.push(DrawRecord {
                index: self.draws,
                site: site.to_owned(),
                n,
                value,
                seed_before: before,
                seed_after: after,
            });
        }
        self.draws += 1;
        value
    }

    /// [confirmed: F02 `24BC:0D3F`] The coin flip: `random(2) == 1`.
    pub fn coin<I: SeedImage + ?Sized>(&mut self, image: &mut I, site: &str) -> bool {
        self.draw(image, 2, site) == 1
    }

    /// [confirmed: F02 `24BC:0D1C`] The chance: `random(n) == 1`.
    pub fn chance<I: SeedImage + ?Sized>(&mut self, image: &mut I, n: u16, site: &str) -> bool {
        self.draw(image, n, site) == 1
    }
}
