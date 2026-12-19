//! T237: the player's `1-0.EXE`, unpacked in memory (archaeology F01, F02, `unlzexe.py`).
//!
//! The synthetic tests build an LZEXE 0.91 file by code (an encoder written here from the format's
//! public description) with no original byte, and run everywhere. The corpus test unpacks the
//! player's own file when `ONENIL_ORIGINALS` (else `.cache`) holds `One-Nil96/1-0.EXE`.
use onenil_campaign::exe::{
    Exe, DS_PARAGRAPH, PACKED_SHA256_96, UNPACKED_LEN_96, UNPACKED_SHA256_96,
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// The LZEXE bit-stream writer: flag bits LSB first, 16 to a word; a word's slot is reserved in
/// the stream as the previous word's last bit is written (the decoder fetches it then).
struct Writer {
    out: Vec<u8>,
    slot: usize,
    bits: u16,
    n: u32,
}

impl Writer {
    fn new() -> Self {
        Self {
            out: vec![0, 0],
            slot: 0,
            bits: 0,
            n: 0,
        }
    }
    fn bit(&mut self, b: u16) {
        self.bits |= b << self.n;
        self.n += 1;
        if self.n == 16 {
            self.out[self.slot..self.slot + 2].copy_from_slice(&self.bits.to_le_bytes());
            self.slot = self.out.len();
            self.out.extend_from_slice(&[0, 0]);
            self.bits = 0;
            self.n = 0;
        }
    }
    fn byte(&mut self, b: u8) {
        self.out.push(b);
    }
    fn finish(mut self) -> Vec<u8> {
        self.out[self.slot..self.slot + 2].copy_from_slice(&self.bits.to_le_bytes());
        self.out
    }
}

/// Compress `image` greedily into an LZEXE stream (literals, short and long matches, the extended
/// length, the end marker).
fn compress(image: &[u8]) -> Vec<u8> {
    let mut w = Writer::new();
    let mut i = 0;
    while i < image.len() {
        // the longest match at an offset up to 8192
        let (mut best, mut best_off) = (0usize, 0usize);
        for off in 1..=i.min(8192) {
            let mut l = 0;
            while i + l < image.len() && l < 256 && image[i + l] == image[i + l - off] {
                l += 1;
            }
            if l > best {
                best = l;
                best_off = off;
            }
        }
        if best >= 2 && best <= 5 && best_off <= 256 {
            w.bit(0);
            w.bit(0);
            w.bit(((best - 2) >> 1) as u16);
            w.bit(((best - 2) & 1) as u16);
            w.byte((0x100 - best_off) as u8);
            i += best;
        } else if best >= 3 {
            let len = best.min(255);
            let span = 0x2000 - best_off; // the low 13 bits of the negative offset
            w.bit(0);
            w.bit(1);
            w.byte((span & 0xFF) as u8);
            if len <= 9 {
                w.byte((((span >> 5) & 0xF8) | (len - 2)) as u8);
            } else {
                w.byte(((span >> 5) & 0xF8) as u8);
                w.byte((len - 1) as u8);
            }
            i += len;
        } else {
            w.bit(1);
            w.byte(image[i]);
            i += 1;
        }
    }
    // the end marker: a long match with length 2, then the byte 0
    w.bit(0);
    w.bit(1);
    w.byte(0);
    w.byte(0);
    w.byte(0);
    w.finish()
}

/// A packed file: a 0x20-byte header, the stream, the stub at its paragraph, the packed relocations.
fn pack(image: &[u8], growth: u16) -> Vec<u8> {
    let stream = compress(image);
    let paras = stream.len().div_ceil(16);
    let mut f = vec![0u8; 0x20];
    f[0..2].copy_from_slice(b"MZ");
    let word =
        |f: &mut Vec<u8>, i: usize, v: u16| f[2 * i..2 * i + 2].copy_from_slice(&v.to_le_bytes());
    word(&mut f, 4, 2); // e_cparhdr
    word(&mut f, 5, 0x40); // minalloc
    word(&mut f, 6, 0xFFFF); // maxalloc
    word(&mut f, 11, paras as u16); // e_cs: the stub's paragraph in the load module
    f[0x1C..0x20].copy_from_slice(b"LZ91");
    f.extend_from_slice(&stream);
    f.resize(0x20 + paras * 16, 0);
    let mut stub = vec![0u8; 0x158];
    for (i, v) in [
        0x0010u16,
        0x0200,
        0x0400,
        0x0300,
        paras as u16,
        growth,
        0,
        0,
    ]
    .iter()
    .enumerate()
    {
        stub[2 * i..2 * i + 2].copy_from_slice(&v.to_le_bytes());
    }
    f.extend_from_slice(&stub);
    f.extend_from_slice(&[5, 0, 1, 0]); // a relocation 5 bytes in, then the end
    f
}

fn sample(len: usize) -> Vec<u8> {
    let mut v = Vec::new();
    let mut x = 12345u32;
    while v.len() < len {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        match (x >> 16) % 4 {
            0 => v.extend((0..30).map(|i| (i * 3) as u8)), // a repeated run: long matches
            1 => v.extend_from_slice(&[7, 7, 7, 7, 7]),    // a short match
            _ => v.push((x >> 8) as u8),                   // a literal
        }
    }
    v.truncate(len);
    v
}

#[test]
fn a_synthetic_lz91_stream_unpacks_to_its_known_image() {
    for len in [1usize, 40, 700, 9000] {
        let image = sample(len);
        let exe = Exe::from_packed(&pack(&image, 0x10)).unwrap_or_else(|e| panic!("{len}: {e}"));
        assert_eq!(exe.image(), &image[..], "{len}");
        let (size, sha) = exe.unpacked().unwrap();
        assert_eq!(
            size,
            512 + len,
            "an MZ header of one 512-byte block and the image"
        );
        assert_eq!(sha.len(), 64);
        assert!(!exe.is_96());
    }
}

#[test]
fn the_unpacked_mz_file_is_archaeologys_layout() {
    // the digest of the file the test rebuilds by hand: header (one relocation) padded to 512
    let image = sample(300);
    let exe = Exe::from_packed(&pack(&image, 0x10)).unwrap();
    let mut mz = Vec::new();
    for w in [
        0x5A4Du16,
        (812 % 512) as u16,
        2,
        1,
        32,
        0x30,
        0xFFFF,
        0x0300,
        0x0400,
        0,
        0x0010,
        0x0200,
        0x1C,
        0,
    ] {
        mz.extend_from_slice(&w.to_le_bytes());
    }
    mz.extend_from_slice(&[5, 0, 0, 0]); // relocation: offset 5, segment 0
    mz.resize(512, 0);
    mz.extend_from_slice(&image);
    assert_eq!(
        exe.unpacked().unwrap().1,
        format!("{:x}", Sha256::digest(&mz))
    );
}

#[test]
fn a_corrupted_stream_is_refused() {
    let image = sample(2000);
    let good = pack(&image, 0x10);
    // no signature
    let mut bad = good.clone();
    bad[0x1C] = b'X';
    assert!(Exe::from_packed(&bad).is_err());
    // not an MZ file
    let mut bad = good.clone();
    bad[0] = b'Q';
    assert!(Exe::from_packed(&bad).is_err());
    // truncated before its stub
    assert!(Exe::from_packed(&good[..0x40]).is_err());
    // a stub that claims a compressed size larger than the file holds
    let mut bad = good.clone();
    let stub = 0x20 + (usize::from(u16::from_le_bytes([good[22], good[23]]))) * 16;
    bad[stub + 8..stub + 10].copy_from_slice(&0x7FFFu16.to_le_bytes());
    assert!(Exe::from_packed(&bad).is_err());
    // the first match reaching before the start of the output: a stream of one long match
    let mut w = Writer::new();
    w.bit(0);
    w.bit(1);
    w.byte(0xFF);
    w.byte(0xF8 | 1);
    let mut bad = pack(&image, 0x10);
    let stream = w.finish();
    bad[0x20..0x20 + stream.len()].copy_from_slice(&stream);
    assert!(Exe::from_packed(&bad).is_err());
}

#[test]
fn the_data_segment_reads_the_image_at_ds_2864() {
    let mut image = vec![0u8; DS_PARAGRAPH * 16 + 100];
    for (i, b) in image[DS_PARAGRAPH * 16..].iter_mut().enumerate() {
        *b = i as u8;
    }
    let exe = Exe::from_image(image);
    assert_eq!(exe.ds(0, 4), Some(&[0u8, 1, 2, 3][..]));
    assert_eq!(exe.ds(0x20, 2), Some(&[0x20u8, 0x21][..]));
    assert_eq!(exe.ds(98, 2).map(|b| b.len()), Some(2));
    assert_eq!(exe.ds(99, 2), None, "beyond the image");
    assert_eq!(exe.ds(usize::MAX, 2), None);
}

#[test]
fn find_beside_finds_the_file_case_insensitively() {
    let dir = std::env::temp_dir().join(format!("onenil-t237-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SAVE1.1-0"), b"x").unwrap();
    assert_eq!(Exe::find_beside(dir.join("SAVE1.1-0")), None);
    std::fs::write(dir.join("1-0.exe"), pack(&sample(50), 0)).unwrap();
    let found = Exe::find_beside(dir.join("SAVE1.1-0")).unwrap();
    assert_eq!(Exe::load(found).unwrap().image(), &sample(50)[..]);
    std::fs::remove_dir_all(&dir).unwrap();
}

// --- the player's own file --------------------------------------------------

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| p.join("One-Nil96/1-0.EXE").is_file())
}

#[test]
fn the_players_exe_unpacks_to_archaeologys_pinned_image() {
    let Some(root) = originals() else {
        eprintln!("skipped: no One-Nil96/1-0.EXE");
        return;
    };
    let packed = std::fs::read(root.join("One-Nil96/1-0.EXE")).unwrap();
    assert_eq!(format!("{:x}", Sha256::digest(&packed)), PACKED_SHA256_96);
    let exe = Exe::from_packed(&packed).unwrap();
    assert!(exe.is_96());
    assert_eq!(exe.unpacked(), Some((UNPACKED_LEN_96, UNPACKED_SHA256_96)));
    assert_eq!(exe.ds(0, 4).map(|b| b.len()), Some(4));
}

/// [designed: T237 follow-up] The hex-listing reader: rows, a `*` repeat and the closing offset line.
#[test]
fn the_hex_listing_rebuilds_a_data_segment() {
    let text = "; header\n0000  01 02 03 04  |....|\n*\n0010  09 08  |..|\n0012\n".to_string();
    let exe = Exe::from_hex_listings(&[text]).unwrap();
    assert_eq!(exe.ds(0, 4), Some(&[1u8, 2, 3, 4][..]));
    assert_eq!(
        exe.ds(4, 4),
        Some(&[1u8, 2, 3, 4][..]),
        "the repeat fills the gap"
    );
    assert_eq!(exe.ds(0x10, 2), Some(&[9u8, 8][..]));
    assert!(Exe::from_hex_listings(&["; nothing\n".to_string()]).is_none());
}

/// The research checkout's listing equals the player's own executable's data segment (skips without either).
#[test]
fn the_research_listing_equals_the_players_exe() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache");
    let (Some(from_listing), Ok(real)) = (
        Exe::from_research(root.join("research")),
        Exe::load(root.join("One-Nil96/1-0.EXE")),
    ) else {
        eprintln!("skipped: no research checkout or no 1-0.EXE under .cache");
        return;
    };
    let n = 0xA530;
    assert_eq!(from_listing.ds(0, n), real.ds(0, n));
}

/// Rule 17: the product loader never falls back to the research listing: without the player's file it refuses.
#[test]
fn the_product_loader_refuses_without_the_players_exe() {
    let nowhere = std::env::temp_dir().join("onenil-no-such-dir/1-0.EXE");
    assert!(Exe::load(&nowhere).is_err());
    assert!(Exe::find_beside(nowhere.with_file_name("SAVE1.1-0")).is_none());
}
