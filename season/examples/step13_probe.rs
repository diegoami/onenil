//! [designed: T169] Reads step-13 states from stdin, one per line, and prints each answer
//! (`onenil_season::week::diff`), for `tools/step13_oracle.py`.
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines() {
        println!(
            "{}",
            onenil_season::week::diff(&line.unwrap()).expect("a step-13 state")
        );
    }
}
