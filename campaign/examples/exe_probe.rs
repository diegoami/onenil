//! [designed: T237] For `tools/exe_check.py`: unpack the player's `1-0.EXE` and print the digests of
//! the unpacked file and of `ds(0, len)`. Prints digests only; no byte of the file leaves the process.
//!
//!     exe_probe <1-0.EXE> <ds length>
use onenil_campaign::exe::Exe;
use sha2::{Digest, Sha256};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let exe = Exe::load(&args[0]).expect("an unpacked 1-0.EXE");
    let len: usize = args[1].parse().unwrap();
    let ds = exe.ds(0, len).expect("the data segment's initialised part");
    let (size, sha) = exe.unpacked().unwrap();
    println!("unpacked {size} {sha}");
    println!("ds {len} {:x}", Sha256::digest(ds));
}
