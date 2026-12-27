//! [confirmed: archaeology F01, F02, `static/1-0-exe/`, `tools/static/unlzexe.py` at `0b8565b1`] The
//! player's own `1-0.EXE`, read at runtime (CLAUDE.md rule 17, the owner's decision of 2026-12-19).
//!
//! `1-0.EXE` is LZEXE 0.91 (`LZ91` at 0x1C). [`Exe::from_packed`] unpacks it in memory, as
//! archaeology's `unlzexe.py` does (the format's public description; no code of any unpacker).
//! The unpacked file is never written to disk. Addresses are `SEG:OFF` in the **load image**
//! (the unpacked file after its MZ header), at `SEG * 16 + OFF`; the data segment is `DS = 0x2864`
//! (F02), so `DS:offset` is image offset `0x28640 + offset`. The image holds the data segment's
//! initialised part (its first 0xA530 bytes, `static/1-0-exe/data/ds_2864_*.hex`); `ds` reads it.
//! [designed] The rules of the week read their tables of that segment through [`Exe::ds`]; no table
//! of it is embedded in this repository (rule 14, `tools/check_originals.py`).

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// [confirmed: F02] The data segment's paragraph in the load image.
pub const DS_PARAGRAPH: usize = 0x2864;

/// [confirmed: archaeology `static/1-0-exe/README.md`] The unpacked file of One-Nil 96: its sha256.
pub const UNPACKED_SHA256_96: &str =
    "887ed2a92767950e5309b2052409f875668605939b69e00737aa3047022b9f51";
/// The size of that unpacked file.
pub const UNPACKED_LEN_96: usize = 218_480;
/// The packed file of One-Nil 96: its sha256 (archaeology `records/T01/inventory.json`).
pub const PACKED_SHA256_96: &str =
    "89ff9c5f238f24e81a0c2440a46cdd8997280a65fc3cc3d97cb974f55280a80a";

const STUB_RELOC_OFFSET: usize = 0x158;

/// The unpacked executable: its load image (and, when unpacked from a file, the MZ file's digest).
#[derive(Clone, PartialEq, Eq)]
pub struct Exe {
    image: Vec<u8>,
    unpacked_len: Option<usize>,
    unpacked_sha256: Option<String>,
}

impl std::fmt::Debug for Exe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Exe({} image bytes)", self.image.len())
    }
}

struct Stream<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Stream<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let v = *self
            .data
            .get(self.pos)
            .ok_or("the compressed stream ends early")?;
        self.pos += 1;
        Ok(v)
    }
    fn word(&mut self) -> Result<u16, String> {
        let lo = u16::from(self.byte()?);
        Ok(lo | u16::from(self.byte()?) << 8)
    }
}

/// The bit-stream that begins at `start`: its bytes and the position after it.
fn decompress(data: &[u8], start: usize) -> Result<(Vec<u8>, usize), String> {
    let mut s = Stream { data, pos: start };
    let mut bits = s.word()?;
    let mut count = 16u32;
    let mut out: Vec<u8> = Vec::new();
    macro_rules! getbit {
        () => {{
            let b = bits & 1;
            count -= 1;
            if count == 0 {
                bits = s.word()?;
                count = 16;
            } else {
                bits >>= 1;
            }
            b
        }};
    }
    loop {
        if getbit!() == 1 {
            out.push(s.byte()?);
            continue;
        }
        let (span, length): (i32, usize);
        if getbit!() == 0 {
            let l = (getbit!() << 1) | getbit!();
            let off = s.byte()?;
            span = i32::from(0xFF00u16 | u16::from(off)) - 0x10000;
            length = usize::from(l) + 2;
        } else {
            let lo = s.byte()?;
            let hi = s.byte()?;
            let sp = u16::from(lo) | ((u16::from(hi) & !7) << 5) | 0xE000;
            span = i32::from(sp) - 0x10000;
            let mut l = usize::from(hi & 7) + 2;
            if l == 2 {
                l = usize::from(s.byte()?);
                if l == 0 {
                    break;
                }
                if l == 1 {
                    continue;
                }
                l += 1;
            }
            length = l;
        }
        if out.len() as i32 + span < 0 {
            return Err("a match reaches before the start of the output".into());
        }
        for _ in 0..length {
            let at = (out.len() as i32 + span) as usize;
            out.push(out[at]);
        }
    }
    Ok((out, s.pos))
}

/// The packed relocation table at `pos`: (segment, offset) pairs.
fn read_relocations(data: &[u8], mut pos: usize) -> Result<Vec<(u16, u16)>, String> {
    let early = || "the relocation table ends early".to_string();
    let (mut off, mut seg) = (0u32, 0u32);
    let mut relocs = Vec::new();
    loop {
        let mut span = u32::from(*data.get(pos).ok_or_else(early)?);
        pos += 1;
        if span == 0 {
            let lo = u32::from(*data.get(pos).ok_or_else(early)?);
            let hi = u32::from(*data.get(pos + 1).ok_or_else(early)?);
            pos += 2;
            span = lo | hi << 8;
            if span == 0 {
                seg += 0x0FFF;
                continue;
            }
            if span == 1 {
                break;
            }
        }
        off += span;
        seg += (off & !0x0F) >> 4;
        off &= 0x0F;
        relocs.push(((seg & 0xFFFF) as u16, off as u16));
    }
    Ok(relocs)
}

/// The plain MZ file archaeology's `build_mz` writes (its sha256 is the pinned digest).
#[allow(clippy::too_many_arguments)]
fn build_mz(
    image: &[u8],
    relocs: &[(u16, u16)],
    ip: u16,
    cs: u16,
    sp: u16,
    ss: u16,
    minalloc: u16,
    maxalloc: u16,
) -> Vec<u8> {
    let hdr_len = (0x1C + 4 * relocs.len() + 0x1FF) & !0x1FF;
    let total = hdr_len + image.len();
    let words: [u16; 14] = [
        0x5A4D,
        (total % 512) as u16,
        total.div_ceil(512) as u16,
        relocs.len() as u16,
        (hdr_len / 16) as u16,
        minalloc,
        maxalloc,
        ss,
        sp,
        0,
        ip,
        cs,
        0x1C,
        0,
    ];
    let mut out: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    for &(seg, off) in relocs {
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&seg.to_le_bytes());
    }
    out.resize(hdr_len, 0);
    out.extend_from_slice(image);
    out
}

fn le(data: &[u8], at: usize) -> Result<u16, String> {
    data.get(at..at + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .ok_or_else(|| "the file ends inside its header".to_string())
}

impl Exe {
    /// Unpack the bytes of an LZEXE 0.91 file, refusing anything inconsistent.
    pub fn from_packed(data: &[u8]) -> Result<Self, String> {
        if data.len() < 0x20 || !(data.starts_with(b"MZ") || data.starts_with(b"ZM")) {
            return Err("not an MZ executable".into());
        }
        if &data[0x1C..0x20] != b"LZ91" {
            return Err("no LZEXE 0.91 signature at 0x1c".into());
        }
        let cparhdr = usize::from(le(data, 8)?);
        let minalloc = le(data, 10)?;
        let maxalloc = le(data, 12)?;
        let cs = usize::from(le(data, 22)?);
        let stub = (cs + cparhdr) << 4;
        if stub + 16 > data.len() {
            return Err("the stub lies beyond the end of the file".into());
        }
        let w = |i: usize| le(data, stub + 2 * i);
        let (ip0, cs0, sp0, ss0) = (w(0)?, w(1)?, w(2)?, w(3)?);
        let (packed_paras, growth) = (usize::from(w(4)?), w(5)?);
        let start = (cs + cparhdr)
            .checked_sub(packed_paras)
            .map(|p| p << 4)
            .ok_or("inconsistent compressed size in the stub")?;
        if start == 0 || start >= stub {
            return Err("inconsistent compressed size in the stub".into());
        }
        let (image, end) = decompress(data, start)?;
        if end > stub {
            return Err("the bit-stream runs into the stub".into());
        }
        let relocs = read_relocations(data, stub + STUB_RELOC_OFFSET)?;
        let out_min = minalloc.saturating_sub(growth);
        let out_max = if maxalloc == 0xFFFF {
            maxalloc
        } else {
            out_min.max(maxalloc.saturating_sub(minalloc - out_min))
        };
        let mz = build_mz(&image, &relocs, ip0, cs0, sp0, ss0, out_min, out_max);
        Ok(Self {
            image,
            unpacked_len: Some(mz.len()),
            unpacked_sha256: Some(format!("{:x}", Sha256::digest(&mz))),
        })
    }

    /// Read and unpack the player's `1-0.EXE`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let data = std::fs::read(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        Self::from_packed(&data).map_err(|error| format!("{}: {error}", path.display()))
    }

    /// [designed: T237 follow-up] The player's `1-0.EXE` for tools and differentials: the path in the
    /// environment variable `ONENIL_EXE`, else `One-Nil96/1-0.EXE` under `.cache` found from the crate's
    /// parent or from the current directory upwards. None when there is none (rule 14: nothing is kept in git).
    pub fn find_cached() -> Option<PathBuf> {
        if let Some(path) = std::env::var_os("ONENIL_EXE") {
            return Some(PathBuf::from(path));
        }
        Self::cache_paths().into_iter().find(|p| p.is_file())
    }

    /// The cache paths in search order, available for diagnostics when the file is absent.
    pub fn cache_paths() -> Vec<PathBuf> {
        let mut roots = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("..")];
        if let Ok(cwd) = std::env::current_dir() {
            roots.extend(cwd.ancestors().map(Path::to_path_buf));
        }
        roots
            .iter()
            .map(|d| d.join(".cache/One-Nil96/1-0.EXE"))
            .collect()
    }

    /// The player's `1-0.EXE` beside a file of the same game (the save, the league file), found
    /// case-insensitively as the league file is.
    pub fn find_beside(file: impl AsRef<Path>) -> Option<PathBuf> {
        let dir = file.as_ref().parent()?;
        let dir = if dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            dir
        };
        std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("1-0.exe"))
                    && p.is_file()
            })
    }

    /// [designed: T237 follow-up] An executable whose initialised data segment is rebuilt from
    /// archaeology's committed listing of it (`static/1-0-exe/data/ds_2864_*.hex` in the research
    /// checkout): the rule differentials run where the player's own `1-0.EXE` is not (CI). No byte of it is
    /// kept in this repository.
    pub fn from_research(root: impl AsRef<Path>) -> Option<Self> {
        let dir = root.as_ref().join("static/1-0-exe/data");
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "hex"))
            .collect();
        files.sort();
        let texts: Vec<String> = files
            .iter()
            .map(std::fs::read_to_string)
            .collect::<Result<_, _>>()
            .ok()?;
        Self::from_hex_listings(&texts)
    }

    /// The data segment from the text of archaeology's hex listings (rows `OFFSET  bb bb ..  |text|`, a
    /// `*` row repeating the one above, `;` comments); the bytes of a gap read as 0.
    pub fn from_hex_listings(texts: &[String]) -> Option<Self> {
        let mut ds = vec![0u8; 0xA530];
        let mut previous: Option<(usize, Vec<u8>)> = None;
        let mut repeat = false;
        let mut seen = 0usize;
        for text in texts {
            for line in text.lines() {
                if line.starts_with(';') || line.trim().is_empty() {
                    continue;
                }
                if line.trim() == "*" {
                    repeat = true;
                    continue;
                }
                let Some((addr, rest)) = line.split_once(' ') else {
                    continue; // the closing offset line
                };
                let at = usize::from_str_radix(addr, 16).ok()?;
                let hex = rest.split('|').next()?;
                let row: Vec<u8> = hex
                    .split_whitespace()
                    .map(|b| u8::from_str_radix(b, 16).ok())
                    .collect::<Option<_>>()?;
                if row.is_empty() {
                    continue; // the closing offset line
                }
                if repeat {
                    if let Some((from, bytes)) = &previous {
                        let mut to = from + bytes.len();
                        while to < at {
                            let n = bytes.len().min(at - to);
                            ds.get_mut(to..to + n)?.copy_from_slice(&bytes[..n]);
                            to += n;
                        }
                    }
                    repeat = false;
                }
                ds.get_mut(at..at + row.len())?.copy_from_slice(&row);
                seen += row.len();
                previous = Some((at, row));
            }
        }
        if seen == 0 {
            return None;
        }
        let mut image = vec![0u8; DS_PARAGRAPH * 16];
        image.extend_from_slice(&ds);
        Some(Self::from_image(image))
    }

    /// [designed: T237 follow-up] **For the rule differentials and tests only, never the game** (rule 17: the
    /// product path, `load` and `find_beside`, reads the player's own file and nothing else). The executable for
    /// the rule differentials: the player's own
    /// (`find_cached`), else the data segment rebuilt from the research checkout's listing
    /// (`ONENIL_RESEARCH`, else `.cache/research` from the crate's parent or the current directory up).
    pub fn for_differential() -> Option<Self> {
        if let Some(path) = Self::find_cached() {
            if let Ok(exe) = Self::load(path) {
                return Some(exe);
            }
        }
        let mut roots: Vec<PathBuf> = std::env::var_os("ONENIL_RESEARCH")
            .map(PathBuf::from)
            .into_iter()
            .collect();
        roots.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache/research"));
        if let Ok(cwd) = std::env::current_dir() {
            roots.extend(cwd.ancestors().map(|d| d.join(".cache/research")));
        }
        roots.iter().find_map(Self::from_research)
    }

    /// [designed] An executable from an already unpacked load image: a synthetic one for the tests
    /// of the rules that read the data segment (no original byte is needed to build one).
    pub fn from_image(image: Vec<u8>) -> Self {
        Self {
            image,
            unpacked_len: None,
            unpacked_sha256: None,
        }
    }

    /// [designed] A synthetic executable for tests: a data segment of the initialised part's size filled
    /// with 0xEE, with the given spans written at `DS:offset`. Tests state the few bytes they read; no
    /// table of the original is needed (rule 17).
    pub fn synthetic(spans: &[(usize, &[u8])]) -> Self {
        let mut image = vec![0xEEu8; DS_PARAGRAPH * 16 + 0xA530];
        for &(offset, bytes) in spans {
            let at = DS_PARAGRAPH * 16 + offset;
            image[at..at + bytes.len()].copy_from_slice(bytes);
        }
        Self::from_image(image)
    }

    /// The load image: the unpacked file after its MZ header.
    pub fn image(&self) -> &[u8] {
        &self.image
    }

    /// The unpacked MZ file's size and sha256 (None for a synthetic image).
    pub fn unpacked(&self) -> Option<(usize, &str)> {
        Some((self.unpacked_len?, self.unpacked_sha256.as_deref()?))
    }

    /// Whether this is One-Nil 96's executable as archaeology pins it.
    pub fn is_96(&self) -> bool {
        self.unpacked() == Some((UNPACKED_LEN_96, UNPACKED_SHA256_96))
    }

    /// `len` bytes of the initialised data segment from `DS:offset`; None when the span lies beyond
    /// the image (the segment's uninitialised part is not in the file).
    pub fn ds(&self, offset: usize, len: usize) -> Option<&[u8]> {
        let at = (DS_PARAGRAPH * 16).checked_add(offset)?;
        self.image.get(at..at.checked_add(len)?)
    }
}
