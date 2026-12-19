//! [designed: T167] Verification transport for tools/rng_oracle.py: one `seed n` per input line,
//! one `after value` per output line, through `GameRng` on a plain image.
use onenil_engine::rng::{GameRng, ENGINE_SEED};
use std::io::{self, BufRead, Write};
fn main() {
    let mut image = vec![0u8; ENGINE_SEED + 2];
    let mut rng = GameRng::engine();
    let out = io::stdout();
    let mut out = out.lock();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace().map(|v| v.parse::<u16>().unwrap());
        let (seed, n) = (it.next().unwrap(), it.next().unwrap());
        rng.set_seed(image.as_mut_slice(), seed);
        let value = rng.draw(image.as_mut_slice(), n, "probe");
        writeln!(out, "{} {}", rng.seed(image.as_slice()), value).unwrap();
    }
}
