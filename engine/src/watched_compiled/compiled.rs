//! [designed] Arithmetic/ABI support for compiled native Rust procedures.
//! No opcode decoding,original executable or instruction stream exists here.
use super::cells;
use super::native::{Keys, Observer, Seen};
use crate::{Draw, Engine};
use std::cell::Cell;
#[derive(Clone, Copy, Debug, serde::Serialize, PartialEq, Eq)]
pub struct Missing {
    pub scratch: bool,
    pub address: usize,
    pub writing: bool,
    pub pc: (u16, u16),
}
pub(super) type Proc = fn(&mut Cpu) -> Result<(), String>;
#[derive(Clone)]
pub(super) struct Cpu {
    pub r: [u16; 12],
    pub upper: [u16; 8],
    pub pc: (u16, u16),
    pub cf: bool,
    pub z: bool,
    pub sf: bool,
    pub of: bool,
    pub pf: bool,
    pub e: Engine,
    pub draws: Vec<Draw>,
    /// [designed: T174] Label a draw with the innermost return address outside the runtime's wrappers (the
    /// listing's call of the generator), as the season crate and the archaeology's census name it.
    pub inner_sites: bool,
    pub post_writes: Option<Vec<super::post_match::Write>>,
    pub(super) post_reads: Option<Vec<super::post_match::Read>>,
    pub known: Vec<bool>,
    pub missing: Cell<Option<Missing>>,
    pub require_write_baseline: bool,
    pub flat_memory: bool,
    pub code_base: u16,
    /// [designed: F544] See `native::Cells::load_base`.
    pub load_base: u16,
    pub stack_bounds: Option<(usize, usize)>,
    pub df: bool,
    pub track_events: bool,
    pub events: Vec<serde_json::Value>,
    pub presentation: Vec<serde_json::Value>,
    pub watch_trace: Option<Vec<serde_json::Value>>,
    pub watch_pending: Option<serde_json::Value>,
    pub debug_sample_next: bool,
    pub debug_readbacks: Option<Vec<serde_json::Value>>,
    pub debug_prompts: Option<Vec<serde_json::Value>>,
    pub debug_notice_exchanges: Vec<super::prepared::debug::NoticeExchange>,
    pub debug_notice_receipts: Vec<serde_json::Value>,
    pub debug_keeper_injury: Option<super::prepared::debug::KeeperInjury>,
    pub debug_applied_injury: Option<super::prepared::debug::KeeperInjury>,
    pub watch_tick: usize,
    pub watch_entry_yield: bool,
    pub watch_entry_yielded: bool,
    pub replacement: Option<super::interval_replacement::Intent>,
    pub watch_interval_yield: bool,
    pub watch_interval_yielded: bool,
    pub watch_live_goals: Vec<[u16; 2]>,
    pub watch_clocks: Option<Vec<serde_json::Value>>,
    pub last_return: Option<(u16, u16)>,
    /// [designed: T249] See `native::run_observed`.
    pub observer: Option<Observer>,
    /// [designed: T252] See `native::Keys`.
    pub keys: Option<Keys>,
    /// [designed: T252] The team screen was opened from a key point and reads its keys from `keys`.
    pub in_screen: bool,
    /// [designed: T252] Times the stand-in for an absent human has pressed `PLAY GAME` in this run.
    pub(super) play_pressed: u32,
    /// [designed: T252] Whether the human opened this half of extra time's team screen; `None` before it is asked.
    pub extra_screen: Option<bool>,
    /// [designed: T252] The rows a question or message was drawn over, and the pitch's row under a question, each put
    /// back after the next key.
    pub asked_rows: Vec<((u16, u16), (u16, [u8; 160]))>,
    /// The slot whose turn is running, and the officials as last told: the observer's own, read by nothing else.
    turn: Option<u8>,
    officials: Option<([[u8; 7]; 3], [u8; 7])>,
    stack: Vec<u8>,
    stack_known: Vec<bool>,
    frames: Vec<(u16, u16)>,
    fuel: usize,
}
impl Cpu {
    pub fn new(e: Engine) -> Self {
        let n = e.image.len();
        let mut c = Self {
            r: [0; 12],
            upper: [0; 8],
            pc: (0, 0),
            cf: false,
            z: false,
            sf: false,
            of: false,
            pf: false,
            e,
            draws: vec![],
            inner_sites: false,
            post_writes: None,
            post_reads: None,
            known: vec![false; n],
            missing: Cell::new(None),
            require_write_baseline: false,
            flat_memory: false,
            load_base: 0,
            code_base: 0,
            stack_bounds: None,
            df: false,
            track_events: false,
            events: vec![],
            presentation: vec![],
            watch_trace: None,
            watch_pending: None,
            debug_sample_next: false,
            debug_readbacks: None,
            debug_prompts: None,
            debug_notice_exchanges: Vec::new(),
            debug_notice_receipts: Vec::new(),
            debug_keeper_injury: None,
            debug_applied_injury: None,
            watch_tick: 0,
            watch_entry_yield: false,
            watch_entry_yielded: false,
            replacement: None,
            watch_interval_yield: false,
            watch_interval_yielded: false,
            watch_live_goals: vec![],
            watch_clocks: None,
            last_return: None,
            observer: None,
            keys: None,
            in_screen: false,
            play_pressed: 0,
            extra_screen: None,
            asked_rows: Vec::new(),
            turn: None,
            officials: None,
            stack: vec![0; 65540],
            stack_known: vec![false; 65540],
            frames: vec![],
            fuel: 1_000_000,
        };
        c.r[4] = 0xFF00;
        c.r[9] = 0x0AB9;
        c.r[10] = 0xF000;
        c
    }
    pub fn get32(&self, index: usize) -> u32 {
        u32::from(self.r[index]) | (u32::from(self.upper[index]) << 16)
    }
    pub fn set32(&mut self, index: usize, value: u32) {
        self.r[index] = value as u16;
        self.upper[index] = (value >> 16) as u16;
    }
    fn status32(&mut self, v: u32) {
        self.z = v == 0;
        self.sf = v & 0x80000000 != 0;
        self.pf = (v as u8).count_ones() % 2 == 0;
    }
    pub fn shl32(&mut self, value: u32, count: u16) -> u32 {
        let n = count & 31;
        if n == 0 {
            return value;
        }
        let v = value << n;
        self.cf = value & (1u32 << (32 - n)) != 0;
        self.status32(v);
        if n == 1 {
            self.of = self.sf ^ self.cf;
        }
        v
    }
    pub fn double_shift32(&mut self, left: bool, value: u32, source: u32, count: u16) -> u32 {
        let n = count & 31;
        if n == 0 {
            return value;
        }
        let v = if left {
            self.cf = value & (1u32 << (32 - n)) != 0;
            (value << n) | (source >> (32 - n))
        } else {
            self.cf = value & (1u32 << (n - 1)) != 0;
            (value >> n) | (source << (32 - n))
        };
        self.status32(v);
        if n == 1 {
            self.of = (value ^ v) & 0x80000000 != 0;
        }
        v
    }
    pub fn multiply_signed32(&mut self, value: u32) {
        let v = i64::from(self.get32(0) as i32) * i64::from(value as i32);
        self.set32(0, v as u32);
        self.set32(2, (v >> 32) as u32);
        self.cf = v != i64::from(v as i32);
        self.of = self.cf;
    }
    pub fn divide_signed32(&mut self, value: u32) -> Result<(), String> {
        let dividend = ((u64::from(self.get32(2)) << 32) | u64::from(self.get32(0))) as i64;
        let divisor = i64::from(value as i32);
        let quotient = dividend
            .checked_div(divisor)
            .ok_or("signed32 divide zero/overflow")?;
        let q = i32::try_from(quotient).map_err(|_| "signed32 quotient overflow")?;
        let remainder = dividend % divisor;
        self.set32(0, q as u32);
        self.set32(2, remainder as u32);
        Ok(())
    }
    pub fn rcl(&mut self, value: u16, count: u16, width: u8) -> u16 {
        let n = (count & 31) % (u16::from(width) + 1);
        let mask = Self::mask(width) as u16;
        let mut v = value & mask;
        for _ in 0..n {
            let carry = self.cf;
            self.cf = v & (1u16 << (width - 1)) != 0;
            v = ((v << 1) | u16::from(carry)) & mask;
        }
        if n == 1 {
            self.of = (v & (1u16 << (width - 1)) != 0) ^ self.cf;
        }
        v
    }
    pub fn exchange_registers(&mut self, first: usize, second: usize) {
        self.r.swap(first, second);
    }
    fn string_advance(&mut self, register: usize, width: u8) {
        let n = u16::from(width / 8);
        self.r[register] = if self.df {
            self.r[register].wrapping_sub(n)
        } else {
            self.r[register].wrapping_add(n)
        };
    }
    pub fn load_string(&mut self, width: u8) -> Result<(), String> {
        let v = self.read(self.r[11], self.r[6], width)?;
        self.r[0] = if width == 8 {
            (self.r[0] & 0xFF00) | (v & 255)
        } else {
            v
        };
        self.string_advance(6, width);
        Ok(())
    }
    pub fn store_string(&mut self, width: u8) -> Result<(), String> {
        self.write(self.r[8], self.r[7], width, self.r[0])?;
        self.string_advance(7, width);
        Ok(())
    }
    pub fn move_string(&mut self, width: u8) -> Result<(), String> {
        if width != 8 && width != 16 {
            return Err("unsupported string move width".into());
        }
        let value = self.read(self.r[11], self.r[6], width)?;
        self.write(self.r[8], self.r[7], width, value)?;
        self.string_advance(6, width);
        self.string_advance(7, width);
        Ok(())
    }
    pub fn repeat_movs(&mut self, width: u8) -> Result<(), String> {
        if width != 8 && width != 16 {
            return Err("unsupported string move width".into());
        }
        while self.r[1] != 0 {
            self.step()?;
            let v = self.read(self.r[11], self.r[6], width)?;
            self.write(self.r[8], self.r[7], width, v)?;
            self.string_advance(6, width);
            self.string_advance(7, width);
            self.r[1] = self.r[1].wrapping_sub(1);
        }
        Ok(())
    }
    pub fn repeat_stos(&mut self, width: u8) -> Result<(), String> {
        if width != 8 && width != 16 {
            return Err("unsupported string store width".into());
        }
        while self.r[1] != 0 {
            self.step()?;
            self.store_string(width)?;
            self.r[1] = self.r[1].wrapping_sub(1);
        }
        Ok(())
    }
    // [confirmed] Original26C9:0BFE/0C44 use conditional byte comparisons.
    // CX=0 leaves flags and addresses untouched; flags come from the last subtraction.
    pub fn repeat_compare(&mut self, width: u8, scan: bool, equal: bool) -> Result<(), String> {
        if width != 8 && width != 16 {
            return Err("unsupported string comparison width".into());
        }
        while self.r[1] != 0 {
            self.step()?;
            let left = if scan {
                self.r[0]
            } else {
                self.read(self.r[11], self.r[6], width)?
            };
            let right = self.read(self.r[8], self.r[7], width)?;
            self.sub(left, right, width);
            if !scan {
                self.string_advance(6, width);
            }
            self.string_advance(7, width);
            self.r[1] = self.r[1].wrapping_sub(1);
            if self.z != equal {
                break;
            }
        }
        Ok(())
    }
    pub fn segment_const(&self, value: u16) -> u16 {
        value.wrapping_add(self.code_base)
    }
    #[inline(never)]
    pub fn invoke_entry(&mut self, f: Proc, caller_cs: u16, ret: u16) -> Result<(), String> {
        self.frames.push((caller_cs, ret));
        let result = f(self);
        // Failed nested invocations retain their frames for diagnostics. Do not
        // pop the failing leaf in place of this entry frame when unwinding.
        if result.is_ok() {
            self.frames.pop();
        }
        result
    }
    // Resume a guest call already present at the explicit watched-entry yield.
    // No duplicate metadata frame or guest return address is constructed.
    pub(super) fn resume_frame(&mut self, f: Proc, caller_cs: u16, ret: u16) -> Result<(), String> {
        let expected = (caller_cs, ret);
        if self.frames.last() != Some(&expected) {
            return Err("native retained caller frame differs".into());
        }
        self.last_return = None;
        f(self)?;
        if self.last_return != Some(expected) {
            return Err("native retained guest return differs".into());
        }
        if self.frames.last() != Some(&expected) {
            return Err("native retained caller frame did not unwind cleanly".into());
        }
        self.frames.pop();
        Ok(())
    }
    pub(super) fn watched_clock(&self) -> Result<serde_json::Value, String> {
        let mut clock = serde_json::json!({});
        for (name, offset, width) in [
            ("active", 0xD0B8, 8),
            ("counter", 0xD0B0, 16),
            ("remaining", 0xD0AE, 16),
            ("stoppage", 0xD0B4, 16),
            ("elapsed", 0xD0B2, 16),
            ("phase", 0xD0AC, 8),
            ("hold", 0xD0B9, 8),
        ] {
            clock[name] = serde_json::json!(self.peek(self.r[11], offset, width)?);
        }
        Ok(clock)
    }
    /// Pure read without the post-span read audit; read-only observers use
    /// this so no observation can mutate a session.
    pub fn peek(&self, s: u16, o: u16, w: u8) -> Result<u16, String> {
        let mut value = 0u16;
        for i in 0..usize::from(w / 8) {
            let at = usize::from(o) + i;
            let b = if !self.flat_memory && s == 0xF000 {
                if !self.stack_known.get(at).copied().unwrap_or(false) {
                    self.missing.set(Some(Missing {
                        scratch: true,
                        address: at,
                        writing: false,
                        pc: self.pc,
                    }));
                    return Err(format!(
                        "uninitialized native scratch at {:04X}:{:04X} SS:{at:04X}",
                        self.pc.0, self.pc.1
                    ));
                }
                self.stack[at]
            } else {
                let a = 16 * usize::from(s) + at;
                if !self.known.get(a).copied().unwrap_or(false) {
                    let scratch = self
                        .stack_bounds
                        .map(|(lo, hi)| lo <= a && a < hi)
                        .unwrap_or(false);
                    self.missing.set(Some(Missing {
                        scratch,
                        address: a,
                        writing: false,
                        pc: self.pc,
                    }));
                    return Err(format!(
                        "missing reached native data at {:04X}:{:04X} {s:04X}:{o:04X}",
                        self.pc.0, self.pc.1
                    ));
                }
                self.e.image[a]
            };
            value |= u16::from(b) << (8 * i);
        }
        Ok(value)
    }
    /// Audited read: identical to [`Cpu::peek`] plus the ordered observable
    /// read record when armed across the post-match span.
    pub fn read(&mut self, s: u16, o: u16, w: u8) -> Result<u16, String> {
        let value = self.peek(s, o, w)?;
        // [designed:T89] Optional ordered observable-read audit, mirroring the
        // store audit; armed only across the observed span and never in
        // scratch/stack segments, like the original observer's bounds.
        let a = 16 * usize::from(s) + usize::from(o);
        let scratch = self
            .stack_bounds
            .map(|(lo, hi)| lo <= a && a < hi)
            .unwrap_or(false);
        if self.flat_memory && !scratch && self.post_reads.is_some() {
            self.post_reads
                .as_mut()
                .unwrap()
                .push(super::post_match::Read {
                    address: a,
                    size: w / 8,
                    value,
                    site: format!("{:04X}:{:04X}", self.pc.0, self.pc.1),
                    draw: self.draws.len(),
                });
        }
        Ok(value)
    }
    pub fn far(&self, s: u16, o: u16) -> Result<(u16, u16), String> {
        let first = self.peek(s, o, 16)?;
        let at = usize::from(o) + 2;
        let mut second = 0;
        for i in 0..2 {
            let a = at + i;
            let b = if !self.flat_memory && s == 0xF000 {
                if !self.stack_known[a] {
                    self.missing.set(Some(Missing {
                        scratch: true,
                        address: a,
                        writing: false,
                        pc: self.pc,
                    }));
                    return Err("uninitialized far scratch".into());
                }
                self.stack[a]
            } else {
                let a = 16 * usize::from(s) + a;
                if !self.known.get(a).copied().unwrap_or(false) {
                    let scratch = self
                        .stack_bounds
                        .map(|(lo, hi)| lo <= a && a < hi)
                        .unwrap_or(false);
                    self.missing.set(Some(Missing {
                        scratch,
                        address: a,
                        writing: false,
                        pc: self.pc,
                    }));
                    return Err("missing reached far-pointer data".into());
                }
                self.e.image[a]
            };
            second |= u16::from(b) << (8 * i)
        }
        Ok((first, second))
    }
    pub fn write(&mut self, s: u16, o: u16, w: u8, v: u16) -> Result<(), String> {
        if self.require_write_baseline && (self.flat_memory || s != 0xF000) {
            for i in 0..usize::from(w / 8) {
                let a = 16 * usize::from(s) + usize::from(o) + i;
                let scratch = self
                    .stack_bounds
                    .map(|(lo, hi)| lo <= a && a < hi)
                    .unwrap_or(false);
                if a >= self.e.image.len() {
                    return Err("unsupported native data write".into());
                }
                if !scratch && !self.known[a] {
                    self.missing.set(Some(Missing {
                        scratch: false,
                        address: a,
                        writing: true,
                        pc: self.pc,
                    }));
                    return Err(format!(
                        "missing initial native write baseline at {:04X}:{:04X} {a:05X}",
                        self.pc.0, self.pc.1
                    ));
                }
            }
        }
        // [designed:T83] Optional ordered observable-store audit. Scratch is
        // excluded by the same declared bounds as the original observer.
        let a = 16 * usize::from(s) + usize::from(o);
        let scratch = self
            .stack_bounds
            .map(|(lo, hi)| lo <= a && a < hi)
            .unwrap_or(false);
        if self.flat_memory && !scratch && self.post_writes.is_some() {
            let before = self.read(s, o, w)?;
            self.post_writes
                .as_mut()
                .unwrap()
                .push(super::post_match::Write {
                    address: a,
                    size: w / 8,
                    before,
                    value: if w == 8 { v & 255 } else { v },
                    site: format!("{:04X}:{:04X}", self.pc.0, self.pc.1),
                    draw: self.draws.len(),
                });
        }
        for i in 0..usize::from(w / 8) {
            let at = usize::from(o) + i;
            let b = (v >> (8 * i)) as u8;
            if !self.flat_memory && s == 0xF000 {
                self.stack[at] = b;
                self.stack_known[at] = true
            } else {
                let a = 16 * usize::from(s) + at;
                if a >= self.e.image.len() {
                    return Err("unsupported native data write".into());
                }
                self.e.image[a] = b;
                self.known[a] = true;
            }
        }
        Ok(())
    }
    pub(super) fn call_chain(&self) -> Vec<(u16, u16)> {
        self.frames.clone()
    }
    pub fn reset_root_budget(&mut self) {
        self.fuel = 1_000_000;
    }
    fn shown_message(&mut self) -> Result<(), String> {
        let (offset, segment) = self.far(self.r[10], self.r[4])?;
        let text = cells::pascal(self, segment, offset);
        let shown = self.far(self.r[11], 0xDD5C)?;
        let held = cells::message_row(self, shown, &text);
        self.asked_rows.push((shown, held));
        Ok(())
    }
    fn see(&self, seen: Seen) {
        if let Some(observer) = &self.observer {
            // a poisoned observer is one that already panicked: nothing more is shown to it
            if let Ok(mut f) = observer.lock() {
                f(seen);
            }
        }
    }
    fn record<const N: usize>(&self, at: u16) -> Result<[u8; N], String> {
        let mut bytes = [0u8; N];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = self.peek(self.r[11], at.wrapping_add(i as u16), 8)? as u8;
        }
        Ok(bytes)
    }
    /// What the observer is told when a call returns.
    fn see_drawn(&mut self, cs: u16, ip: u16) -> Result<(), String> {
        if (cs, ip) == (0x0AB9, 0x78B7) {
            if let Some(slot) = self.turn.take() {
                let player = self.record(0xCCEFu16.wrapping_add(25 * u16::from(slot)))?;
                let ball = self.record(0xCF46)?;
                let actor = self.record::<1>(0xD09F)?[0];
                self.see(Seen::Turn {
                    tick: self.watch_tick,
                    slot,
                    actor,
                    player,
                    ball,
                });
            }
        } else if (cs, ip) == (0x1998, 0x02DF) {
            // [confirmed: F638 §2] the score is drawn again, at a goal and where one is taken back: `DS:D0C4`, `D0C5`
            let score = [self.record::<1>(0xD0C4)?[0], self.record::<1>(0xD0C5)?[0]];
            self.see(Seen::Mark(serde_json::json!({
                "site": "1998:02DF",
                "kind": "score",
                "tick": self.watch_tick,
                "score": score,
            })));
        } else if cs == 0x1998 && matches!(ip, 0x087B | 0x09A3 | 0x093F) {
            let officials = [
                self.record(0xCF2E)?,
                self.record(0xCF35)?,
                self.record(0xCF3C)?,
            ];
            let mark = self.record(0xCF56)?;
            if self.officials != Some((officials, mark)) {
                self.officials = Some((officials, mark));
                self.see(Seen::Officials {
                    tick: self.watch_tick,
                    officials,
                    mark,
                });
            }
        }
        Ok(())
    }
    // [confirmed: F276] The marked screens are the extra-time D5D6 callers.
    // These cells are read only and include both clubs in native scene order.
    pub(super) fn see_extra_time_boundary(&self, phase: &str, edge: &str) -> Result<(), String> {
        let ds = self.r[11];
        let word = |at| self.peek(ds, at, 16);
        let mut pitch = [0; 22];
        for (index, player) in pitch.iter_mut().enumerate() {
            *player = word(0xCCEF + 25 * (index as u16 + 1) + 14)?;
        }
        let bytes = |at| self.record::<2>(at);
        self.see(Seen::Mark(serde_json::json!({
            "kind": "extra_time_team_boundary",
            "phase": phase,
            "edge": edge,
            "clubs": [word(0xD6E4)?, word(0xD6E6)?],
            "remaining": bytes(0xD6E0)?,
            "keeper_used": bytes(0xD6DE)?,
            "separate_keeper": self.peek(ds, 0xD6DD, 8)? != 0,
            "clock": [word(0xD0B2)?, word(0xD0AE)?],
            "pitch": pitch,
        })));
        Ok(())
    }

    // [confirmed: F279 §5, F689 §3] The foul dispatcher can injure
    // either participant. The keeper scene indices are 1 and 12.
    fn see_keeper_foul(&self, return_ip: u16) -> Result<(), String> {
        let ds = self.r[11];
        let slots = [self.peek(ds, 0xD09F, 8)?, self.peek(ds, 0xD0A0, 8)?];
        let [keeper_actor, keeper_target] = slots.map(|slot| matches!(slot, 1 | 12));
        if keeper_actor || keeper_target {
            let player = |slot| self.peek(ds, 0xCCEF + 25 * slot + 14, 16);
            self.see(Seen::Mark(serde_json::json!({
                "kind": "keeper_foul",
                "tick": self.watch_tick,
                "minute": self.peek(ds, 0xD0B2, 16)?,
                "return_ip": return_ip,
                "actor": player(slots[0])?,
                "target": player(slots[1])?,
                "keeper_actor": keeper_actor,
                "keeper_target": keeper_target,
            })));
        }
        Ok(())
    }

    // [confirmed: 0AB9:6849, F689 §3] Match injury events are posted before
    // the player is taken off. Sample the live role from that player's row.
    fn see_injury_role(&self, player: u16, minute: u16) -> Result<(), String> {
        let (base, segment) = self.far(self.r[11], 0xD7BA)?;
        let row = base.wrapping_add(player.wrapping_mul(8));
        self.see(Seen::Mark(serde_json::json!({
            "kind": "injury_role",
            "tick": self.watch_tick,
            "minute": minute,
            "player": player,
            "club": self.peek(segment, row, 8)?,
            "position": self.peek(segment, row.wrapping_add(6), 8)?,
        })));
        Ok(())
    }

    /// The presentation boundaries reached since the last call, handed to the observer.
    pub(super) fn see_marks(&mut self) {
        if self.observer.is_some() {
            for mark in std::mem::take(&mut self.presentation) {
                self.see(Seen::Mark(mark));
            }
        }
    }
    pub fn step(&mut self) -> Result<(), String> {
        if self.observer.is_some() && !self.presentation.is_empty() {
            self.see_marks();
        }
        if self.watch_trace.is_some() {
            // the capture-bound replay only: the season machine's match goes on unwatched after `R`
            if !self.inner_sites
                && matches!(self.pc, (0x0AB9, 0x7C67) | (0x0AB9, 0x7A02))
                && self.read(self.r[11], 0xD074, 8)? != 0
            {
                return Err("watched match requested unsupported quick fallback".into());
            }
            if self.pc == (0x0AB9, 0x7C67) && self.watch_entry_yield {
                self.watch_entry_yielded = true;
                return Err("native watched entry yield".into());
            }
            // [confirmed:011a341,7DD3/7E4A] Statistics have returned and
            // the original bench call has not yet pushed its argument.
            if self.pc == (0x0AB9, 0x7E4A) && self.watch_interval_yield {
                if self.watch_pending.is_some()
                    || self.watch_tick == 0
                    || self.call_chain() != [(0x0AB9, 0xE435), (0x0AB9, 0xE064)]
                    || self.read(self.r[11], 0xD0BA, 8)? != 1
                    || self.read(self.r[11], 0xD0AE, 16)? == 0
                {
                    return Err("native interval yield outside owned halftime caller".into());
                }
                self.watch_interval_yielded = true;
                return Err("native halftime yield".into());
            }
            if self.pc == (0x0AB9, 0x7A02) {
                if self.watch_pending.is_some() || self.watch_tick >= 10000 {
                    return Err("watched match tick nesting/bound exceeded".into());
                }
                self.fuel = 1_000_000;
                let before = super::watched_match::snapshot(self)?;
                self.watch_tick += 1;
                self.watch_pending = Some(
                    serde_json::json!({"tick":self.watch_tick,"draw_start":self.draws.len(),"before":before}),
                );
            } else if self.pc == (0x0AB9, 0x7B79) {
                let after = super::watched_match::snapshot(self)?;
                let mut tick = self
                    .watch_pending
                    .take()
                    .ok_or("watched match return without entry")?;
                tick["draw_end"] = serde_json::json!(self.draws.len());
                let shown = self.observer.is_some().then(|| after.clone());
                tick["after"] = after;
                self.watch_trace.as_mut().unwrap().push(tick);
                // [confirmed] Original live counters;D086/87 are scratch during play.
                let live0 = self.read(self.r[11], 0xD0C4, 8)?;
                let live1 = self.read(self.r[11], 0xD0C5, 8)?;
                self.watch_live_goals.push([live0, live1]);
                if self.debug_sample_next {
                    self.debug_sample_next = false;
                    let teams = super::prepared::debug::teams(self)?;
                    if let Some(readbacks) = &mut self.debug_readbacks {
                        readbacks
                            .push(serde_json::json!({"tick": self.watch_tick, "teams": teams}));
                    }
                }
                if let Some(snapshot) = shown {
                    self.see(Seen::Tick {
                        tick: self.watch_tick,
                        snapshot,
                        score: [live0 as u8, live1 as u8],
                    });
                }
            }
        }
        if self.pc == (0x0AB9, 0x7C94) && self.watch_clocks.is_some() {
            let clock = self.watched_clock()?;
            self.watch_clocks
                .as_mut()
                .unwrap()
                .push(serde_json::json!({"tick":self.watch_tick,"clock":clock}));
        }
        // [confirmed: the listing 7B10-7B19] the turn's slot is read from the order `DS:0B17 + k` into `AL`
        if self.pc == (0x0AB9, 0x7B19) && self.observer.is_some() {
            self.turn = Some(self.r[0] as u8);
        }
        if self.pc == (0x0AB9, 0x7C94) && self.observer.is_some() {
            let clock = self.watched_clock()?;
            self.see(Seen::Clock {
                tick: self.watch_tick,
                clock,
            });
        }
        // [confirmed: the listing `24BC:0660`] the message box draws its row (`05C8`): where a player looks it is drawn
        // on the shown page as well, and put back after its key
        if self.keys.is_some() && self.pc == (0x24BC, 0x0660) {
            self.shown_message()?;
        }
        if self.inner_sites && self.pc == (0x0AB9, 0x1B34) {
            self.unset_word()?;
        }
        if self.fuel == 0 {
            return Err("compiled procedure budget exhausted".into());
        }
        self.fuel -= 1;
        Ok(())
    }
    /// [confirmed: F544] `1AE2` is about to add 0x20 to `[BP-4]`, which nothing of its own has set: it holds what the
    /// path to the call last stored there, told apart by the return address.
    ///
    /// Where that is a value the path has just computed, the generated routines keep a stack and have stored the same
    /// word, so it is read as it stands: the second call of a pair finds the first one's `v`; [confirmed: T709, runs of
    /// the original] `3663`'s four calls find its record's offset, the call before's `v`, result and `v`, and `1BD6` the
    /// draw it has just made; [derived: F701] `47F1`'s and `54E2`'s calls likewise. Three callers of F544 have the original's
    /// word written for them. Any other caller stops the
    /// run by name.
    fn unset_word(&mut self) -> Result<(), String> {
        let at = self.r[5].wrapping_sub(4);
        let ret = self.frames.last().map_or(0, |f| f.1);
        // [designed: T252] a sweep's count of the callers, with what the engine's stack holds
        let surveying = crate::watched_compiled::survey::count(ret, self.read(self.r[10], at, 16)?);
        let value = match ret {
            0xDC71 => self.load_base.wrapping_add(0x24BC), // `DBC6`, first: `push cs` of `0D3F`
            // `4180`, second: [confirmed: F701] with `DS:CF54` 0 the `push cs` of `1F3C` (`41C3` calls `1F33`)
            0x41F8 if self.read(self.r[11], 0xCF54, 8)? == 0 => self.load_base.wrapping_add(0x0AB9),
            // else `1F33` is skipped and the word is the draw just made at `41A8`, as at `1BD6`
            0x41F8 => return Ok(()),
            0x14FF => self.load_base.wrapping_add(0x58A5), // `1455`, first: the club table's segment
            0x150C | 0xDC7D | 0x37BC | 0x37D1 | 0x37E5 | 0x37FA | 0x1C00 => return Ok(()),
            // [confirmed: F701, runs of the original] `2625`, `2EFE` and `2BC6`: what the path left, which the engine's
            // stack holds. `2BC6`'s way A reads the mouse poll's `BP`, which the delay writes (see `sound_delay`); at delay 0
            // there is no poll and the older word stands, as in the original's first such entry of a run at delay 0
            0x27CE | 0x2BDF | 0x2F4C => return Ok(()),
            // `4180`, first: a stack address, which the engine's stack holds (its base is the original's)
            0x41A7 => return Ok(()),
            // [derived: archaeology F701, the listing; runs have since shown `48B1`, `48C3` and `49F3`] `47F1`'s returns: the
            // scene index `1E9F` gave (`4877`, `48B1`), a saved `BP` (`4889`, `48C3`), the number 3 (`49A5`), the draw
            // at `49D2` (`49F3`); `54E2`'s: a saved `BP` (`55CE`). Each is what the path left on the stack
            0x4877 | 0x48B1 | 0x4889 | 0x48C3 | 0x49A5 | 0x49F3 | 0x55CE => return Ok(()),
            // the sweep goes on past a caller it counted; the game never does
            _ if surveying => return Ok(()),
            _ => {
                return Err(format!(
                    "0AB9:1AE2 (the frame word) is unchecked for the call returning to {ret:04X}"
                ))
            }
        };
        self.write(self.r[10], at, 16, value)
    }
    pub fn push(&mut self, v: u16) -> Result<(), String> {
        self.r[4] = self.r[4].wrapping_sub(2);
        self.write(self.r[10], self.r[4], 16, v)
    }
    pub fn pop(&mut self) -> Result<u16, String> {
        let v = self.read(self.r[10], self.r[4], 16)?;
        self.r[4] = self.r[4].wrapping_add(2);
        Ok(v)
    }
    pub fn enter(&mut self, n: u16) -> Result<(), String> {
        self.push(self.r[5])?;
        self.r[5] = self.r[4];
        self.r[4] = self.r[4].wrapping_sub(n);
        Ok(())
    }
    pub fn ret(&mut self, far: bool, n: u16) -> Result<(), String> {
        let return_ip = self.pop()?;
        if far {
            self.r[9] = self.pop()?
        }
        self.r[4] = self.r[4].wrapping_add(n);
        self.last_return = Some((self.r[9].wrapping_sub(self.code_base), return_ip));
        Ok(())
    }
    #[inline(never)]
    pub fn invoke(&mut self, f: Proc, far: bool, cs: u16, ip: u16, ret: u16) -> Result<(), String> {
        let caller = self.r[9].wrapping_sub(self.code_base);
        if far {
            self.push(self.r[9])?;
            self.r[9] = cs.wrapping_add(self.code_base)
        }
        self.push(ret)?;
        self.frames.push((caller, ret));
        let rng = (cs, ip) == (0x24BC, 0x0CDC);
        let n = if rng {
            self.read(self.r[10], self.r[4].wrapping_add(4), 16)?
        } else {
            0
        };
        let seed_pointer = if rng {
            Some(self.far(self.r[10], self.r[4].wrapping_add(6))?)
        } else {
            None
        };
        let before = if let Some((offset, segment)) = seed_pointer {
            self.read(segment, offset, 16)?
        } else {
            0
        };
        let commentary = if self.track_events && (cs, ip) == (0x0AB9, 0x0F94) {
            Some(self.commentary_entry(caller, ret)?)
        } else {
            None
        };
        if (caller, cs, ip, ret) == (0x0AB9, 0x1B55, 0x4F89, 0x6B6D)
            && self.debug_keeper_injury.is_some()
        {
            let keeper = self.peek(self.r[10], self.r[4].wrapping_add(4), 16)?;
            super::prepared::debug::apply_keeper_injury(self, keeper)?;
        }
        let debug_notice =
            if (cs, ip, ret) == (0x0AB9, 0x6A7A, 0x6BB7) && self.debug_prompts.is_some() {
                let at = self.r[4];
                Some((
                    self.peek(self.r[10], at.wrapping_add(2), 8)?,
                    self.peek(self.r[10], at.wrapping_add(4), 8)? != 0,
                ))
            } else {
                None
            };
        if self.observer.is_some() && (caller, cs, ip) == (0x0AB9, 0x0AB9, 0x69B8) {
            let _ = self.see_keeper_foul(ret);
        }
        let extra_phase = match (self.observer.is_some(), caller, cs, ip, ret) {
            (true, 0x0AB9, 0x0AB9, 0xD5D6, 0x7EA7) => Some("ExtraFirst"),
            (true, 0x0AB9, 0x0AB9, 0xD5D6, 0x7ED2) => Some("ExtraSecond"),
            _ => None,
        };
        if let Some(phase) = extra_phase {
            let _ = self.see_extra_time_boundary(phase, "before");
        }
        if (cs, ip) == (0x232A, 0x0098) && self.replacement.is_some() {
            super::projections::replacement_guard_message(self)?;
        } else if (cs, ip) == (0x1B55, 0x44DC) && self.replacement.is_some() {
            super::projections::replacement_warning_name(self)?;
        } else if (cs, ip) == (0x26C9, 0x0BD2) && self.replacement.is_some() {
            super::projections::replacement_warning_suffix(self)?;
        } else if (cs, ip) == (0x24BC, 0x19A6)
            && (self.inner_sites || (self.debug_prompts.is_some() && ret == 0x6AFE))
        {
            // [designed] the season machine holds no clock: the delay returns at once (`projections::delay_wait`)
            super::projections::delay_wait(self)?;
        } else {
            f(self)?;
        }
        if let Some(phase) = extra_phase {
            let _ = self.see_extra_time_boundary(phase, "after");
        }
        if let Some((side, forced)) = debug_notice {
            super::prepared::debug::apply_notice(self, side, forced)?;
        }
        if let Some(mut event) = commentary {
            let head = self.peek(self.r[11], 0x380, 16)?;
            if event["head_before"].as_u64() != Some(u64::from(head)) {
                let a = 0xA52Au16.wrapping_add(6 * head);
                let ds = self.r[11];
                event["queue"] = serde_json::json!({"index":head,"code":self.peek(ds,a,8)?,"player":self.peek(ds,a.wrapping_add(1),16)?,"secondary":self.peek(ds,a.wrapping_add(3),16)?,"side":self.peek(ds,a.wrapping_add(5),8)?});
                event["draw_end"] = serde_json::json!(self.draws.len());
                event["seed_after"] = serde_json::json!(self.peek(ds, crate::SEED, 16)?);
                if self.watch_trace.is_some() {
                    event["tick"] = serde_json::json!(self.watch_tick);
                }
                if self.observer.is_some() {
                    let n = |v: &serde_json::Value| v.as_u64().unwrap_or(0);
                    let code = n(&event["queue"]["code"]) as u8;
                    let player = n(&event["queue"]["player"]) as u16;
                    let minute = n(&event["minute"]) as u16;
                    self.see(Seen::Event {
                        tick: self.watch_tick,
                        code,
                        side: n(&event["queue"]["side"]) as u8,
                        player,
                        secondary: n(&event["queue"]["secondary"]) as u16,
                        minute,
                    });
                    if code == 52 && player != 0 {
                        let _ = self.see_injury_role(player, minute);
                    }
                }
                if self.debug_readbacks.is_some()
                    && self.watch_pending.is_some()
                    && matches!(event["queue"]["code"].as_u64(), Some(51 | 52))
                {
                    self.debug_sample_next = true;
                }
                self.events.push(event);
            }
        }
        if self.observer.is_some() {
            self.see_drawn(cs, ip)?;
        }
        if rng {
            let count = self.frames.len();
            let site = if self.inner_sites {
                *self
                    .frames
                    .iter()
                    .rev()
                    .find(|f| f.0 != 0x24BC && **f != (0x232A, 0x0779))
                    .ok_or("a draw with no caller")?
            } else if self.frames[count - 1] == (0x24BC, 0x0D4F) {
                self.frames[count - 2]
            } else {
                self.frames[count - 3]
            };
            let (offset, segment) = seed_pointer.unwrap();
            let seed_after = self.read(segment, offset, 16)?;
            self.draws.push(Draw {
                site: format!("{:04X}:{:04X}", site.0, site.1),
                n,
                seed_before: before,
                seed_after,
                value: self.r[0],
            });
        }
        self.frames.pop();
        Ok(())
    }
    fn commentary_entry(&self, caller: u16, ret: u16) -> Result<serde_json::Value, String> {
        let ss = self.r[10];
        let sp = self.r[4];
        let ds = self.r[11];
        let code = self.peek(ss, sp.wrapping_add(2), 8)?;
        let actor = self.peek(ss, sp.wrapping_add(6), 16)?;
        let secondary = self.peek(ss, sp.wrapping_add(4), 16)?;
        let side = self.peek(ss, sp.wrapping_add(8), 8)?;
        let club = self.peek(ds, 0xD6E4u16.wrapping_add(2 * side), 16)?;
        let (off, seg) = self.far(ds, 0xD7C2)?;
        let player = |slot: u16| -> Result<u16, String> {
            if slot == 0 {
                Ok(0)
            } else {
                self.peek(
                    seg,
                    off.wrapping_add(62u16.wrapping_mul(club.wrapping_sub(1)))
                        .wrapping_add(2u16.wrapping_mul(slot.wrapping_sub(1))),
                    16,
                )
            }
        };
        Ok(
            serde_json::json!({"code":code,"actor_slot":actor,"secondary_slot":secondary,"side":side,"club":club,"player":player(actor)?,"secondary":player(secondary)?,"minute":self.peek(ds,0xD0B2,16)?,"head_before":self.peek(ds,0x380,16)?,"caller":format!("{caller:04X}:{ret:04X}"),"draw_start":self.draws.len(),"seed_before":self.peek(ds,crate::SEED,16)?}),
        )
    }
    fn mask(w: u8) -> u32 {
        if w == 8 {
            255
        } else {
            65535
        }
    }
    fn status(&mut self, v: u16, w: u8) {
        let sign = 1u16 << (w - 1);
        self.z = v == 0;
        self.sf = v & sign != 0;
        self.pf = (v as u8).count_ones() % 2 == 0;
    }
    pub fn add(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.add_carry(x, y, w, 0)
    }
    fn add_carry(&mut self, x: u16, y: u16, w: u8, carry: u32) -> u16 {
        let m = Self::mask(w);
        let x = u32::from(x) & m;
        let y = u32::from(y) & m;
        let sum = x + y + carry;
        let v = (sum & m) as u16;
        self.cf = sum > m;
        self.of = (!(x ^ y) & (x ^ u32::from(v)) & (1 << (w - 1))) != 0;
        self.status(v, w);
        v
    }
    pub fn sub(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.sub_borrow(x, y, w, 0)
    }
    fn sub_borrow(&mut self, x: u16, y: u16, w: u8, borrow: u32) -> u16 {
        let m = Self::mask(w);
        let x = u32::from(x) & m;
        let y = u32::from(y) & m;
        let v = (x.wrapping_sub(y + borrow) & m) as u16;
        self.cf = x < y + borrow;
        self.of = ((x ^ y) & (x ^ u32::from(v)) & (1 << (w - 1))) != 0;
        self.status(v, w);
        v
    }
    pub fn adc(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.add_carry(x, y, w, u32::from(self.cf))
    }
    pub fn sbb(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.sub_borrow(x, y, w, u32::from(self.cf))
    }
    pub(super) fn logic(&mut self, v: u16, w: u8) -> u16 {
        let v = v & (Self::mask(w) as u16);
        self.cf = false;
        self.of = false;
        self.status(v, w);
        v
    }
    pub fn and(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.logic(x & y, w)
    }
    pub fn or(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.logic(x | y, w)
    }
    pub fn xor(&mut self, x: u16, y: u16, w: u8) -> u16 {
        self.logic(x ^ y, w)
    }
    pub fn rol(&mut self, value: u16, count: u16, width: u8) -> u16 {
        let n = (count & 31) % u16::from(width);
        let mask = Self::mask(width) as u16;
        let mut v = value & mask;
        for _ in 0..n {
            let carry = v & (1u16 << (width - 1)) != 0;
            v = ((v << 1) | u16::from(carry)) & mask;
            self.cf = carry;
        }
        if count & 31 == 1 {
            self.of = (v & (1u16 << (width - 1)) != 0) ^ self.cf;
        }
        v
    }
    pub fn shl(&mut self, x: u16, y: u16, w: u8) -> u16 {
        let n = y & 31;
        let mut v = x & (Self::mask(w) as u16);
        for _ in 0..n {
            self.cf = v & (1 << (w - 1)) != 0;
            v = v.wrapping_shl(1) & (Self::mask(w) as u16)
        }
        if n > 0 {
            self.status(v, w);
            if n == 1 {
                self.of = self.sf ^ self.cf
            }
        }
        v
    }
    pub fn shr(&mut self, x: u16, y: u16, w: u8) -> u16 {
        let n = y & 31;
        let mut v = x & (Self::mask(w) as u16);
        for _ in 0..n {
            self.cf = v & 1 != 0;
            v >>= 1
        }
        if n > 0 {
            self.status(v, w);
            if n == 1 {
                self.of = x & (1 << (w - 1)) != 0
            }
        }
        v
    }
    #[cfg(test)] // [T107] exercised by the arithmetic test below
    pub fn sar(&mut self, x: u16, y: u16, w: u8) -> u16 {
        let n = y & 31;
        let mut v = x & (Self::mask(w) as u16);
        for _ in 0..n {
            self.cf = v & 1 != 0;
            v = (v >> 1) | (v & (1 << (w - 1)))
        }
        if n > 0 {
            self.status(v, w);
            if n == 1 {
                self.of = false
            }
        }
        v
    }
    pub fn inc(&mut self, x: u16, w: u8) -> u16 {
        let old = self.cf;
        let v = self.add(x, 1, w);
        self.cf = old;
        v
    }
    pub fn dec(&mut self, x: u16, w: u8) -> u16 {
        let old = self.cf;
        let v = self.sub(x, 1, w);
        self.cf = old;
        v
    }
    pub fn neg(&mut self, x: u16, w: u8) -> u16 {
        self.sub(0, x, w)
    }
    pub fn not(&mut self, x: u16, w: u8) -> u16 {
        !x & (Self::mask(w) as u16)
    }
    pub fn imul3(&mut self, x: u16, y: u16) -> u16 {
        let v = i32::from(x as i16) * i32::from(y as i16);
        self.cf = v != i32::from(v as i16);
        self.of = self.cf;
        v as u16
    }
    pub fn multiply(&mut self, v: u16, signed: bool) {
        let product = if signed {
            (i32::from(self.r[0] as i16) * i32::from(v as i16)) as u32
        } else {
            u32::from(self.r[0]) * u32::from(v)
        };
        self.r[0] = product as u16;
        self.r[2] = (product >> 16) as u16;
        self.cf = if signed {
            (product as i32) != i32::from(self.r[0] as i16)
        } else {
            self.r[2] != 0
        };
        self.of = self.cf;
    }
    pub fn divide(&mut self, v: u16, signed: bool) -> Result<(), String> {
        if v == 0 {
            return Err("native integer division by zero".into());
        }
        let bits = (u32::from(self.r[2]) << 16) | u32::from(self.r[0]);
        let (q, r) = if signed {
            let x = i64::from(bits as i32);
            let d = i64::from(v as i16);
            (x / d, x % d)
        } else {
            (
                i64::from(bits / u32::from(v)),
                i64::from(bits % u32::from(v)),
            )
        };
        if (signed && !(-32768..=32767).contains(&q)) || (!signed && !(0..=65535).contains(&q)) {
            return Err("native integer division overflow".into());
        }
        self.r[0] = q as u16;
        self.r[2] = r as u16;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cpu() -> Cpu {
        Cpu::new(crate::role_scores::image(Default::default()))
    }
    #[test]
    fn retained_frame_resumes_once_and_requires_an_actual_guest_return() {
        fn leave(c: &mut Cpu) -> Result<(), String> {
            c.ret(false, 0)
        }
        let mut c = cpu();
        c.push(0x1234).unwrap();
        c.frames.push((0x0AB9, 0x1234));
        c.resume_frame(leave, 0x0AB9, 0x1234).unwrap();
        assert!(c.call_chain().is_empty());
        assert_eq!(c.last_return, Some((0x0AB9, 0x1234)));
        fn stub(_: &mut Cpu) -> Result<(), String> {
            Ok(())
        }
        c.frames.push((0x0AB9, 0x1234));
        assert!(c.resume_frame(stub, 0x0AB9, 0x1234).is_err());
        assert_eq!(c.call_chain(), vec![(0x0AB9, 0x1234)]);
    }
    #[test]
    fn retained_frame_resume_rejects_a_changed_guest_return() {
        fn leave(c: &mut Cpu) -> Result<(), String> {
            c.ret(false, 0)
        }
        let mut c = cpu();
        c.push(0x1235).unwrap();
        c.frames.push((0x0AB9, 0x1234));
        assert!(c.resume_frame(leave, 0x0AB9, 0x1234).is_err());
        assert_eq!(c.call_chain(), vec![(0x0AB9, 0x1234)]);
    }
    #[test]
    fn watched_lifecycle_rejects_nested_ticks_tick_limit_and_exhausted_fuel() {
        for nested in [false, true] {
            let mut c = cpu();
            c.watch_trace = Some(vec![]);
            c.pc = (0x0AB9, 0x7A02);
            let quick = usize::from(c.r[11]) * 16 + 0xD074;
            c.known[quick] = true;
            c.e.image[quick] = 0;
            if nested {
                c.watch_pending = Some(serde_json::json!({"tick":1}));
            } else {
                c.watch_tick = 10000;
            }
            assert_eq!(
                c.step().unwrap_err(),
                "watched match tick nesting/bound exceeded"
            );
            assert!(c.watch_trace.as_ref().unwrap().is_empty());
            assert!(c.draws.is_empty());
        }
        let mut c = cpu();
        c.fuel = 0;
        assert_eq!(c.step().unwrap_err(), "compiled procedure budget exhausted");
    }
    #[test]
    fn add_and_sub_signed_unsigned_boundaries() {
        let mut c = cpu();
        assert_eq!(c.add(0x7FFF, 1, 16), 0x8000);
        assert!(c.of && c.sf && !c.cf);
        assert_eq!(c.add(255, 1, 8), 0);
        assert!(c.cf && c.z && !c.of);
        assert_eq!(c.sub(0, 1, 16), 65535);
        assert!(c.cf && c.sf && !c.of);
        assert_eq!(c.sub(128, 1, 8), 127);
        assert!(c.of && !c.sf);
    }
    #[test]
    fn inc_dec_preserve_carry_and_logic_clear_it() {
        let mut c = cpu();
        c.cf = true;
        assert_eq!(c.inc(65535, 16), 0);
        assert!(c.cf && c.z);
        assert_eq!(c.dec(0, 8), 255);
        assert!(c.cf && c.sf);
        assert_eq!(c.or(128, 1, 8), 129);
        assert!(!c.cf && !c.of && c.sf);
    }
    #[test]
    fn shifts_mask_counts_and_signed_extension() {
        let mut c = cpu();
        assert_eq!(c.sar(0x8001, 1, 16), 0xC000);
        assert!(c.cf && c.sf);
        assert_eq!(c.shr(0x8001, 1, 16), 0x4000);
        assert!(c.cf && !c.sf && c.of);
        assert_eq!(c.shl(1, 33, 16), 2);
        assert_eq!(c.shr(255, 8, 16), 0);
    }
    #[test]
    fn missing_engine_and_scratch_reads_diagnose() {
        let mut c = cpu();
        assert!(c.read(0, 1, 8).is_err());
        assert!(c.read(0xF000, 100, 16).is_err());
        c.write(0xF000, 100, 16, 42).unwrap();
        assert_eq!(c.read(0xF000, 100, 16).unwrap(), 42);
    }
    #[test]
    fn far_and_near_frames_have_original_pascal_argument_offsets() {
        fn child(c: &mut Cpu) -> Result<(), String> {
            c.enter(2)?;
            let arg = c.read(c.r[10], c.r[5] + 6, 16)?;
            c.r[0] = arg;
            c.r[4] = c.r[5];
            c.r[5] = c.pop()?;
            c.ret(true, 2)
        }
        fn parent(c: &mut Cpu) -> Result<(), String> {
            c.enter(2)?;
            c.push(42)?;
            c.push(c.r[9])?;
            c.invoke(child, false, 0x0AB9, 0x1234, 0x5678)?;
            assert_eq!(c.r[0], 42);
            c.r[4] = c.r[5];
            c.r[5] = c.pop()?;
            c.ret(true, 0)
        }
        let mut c = cpu();
        let sp = c.r[4];
        c.invoke(parent, true, 0x0AB9, 0x9999, 0).unwrap();
        assert_eq!((c.r[4], c.r[5], c.r[9]), (sp, 0, 0x0AB9));
    }
    #[test]
    fn word_crosses_segment_end_after_effective_offset_wrap() {
        let mut c = cpu();
        c.write(0x1000, 65535, 16, 0x1234).unwrap();
        c.write(0x1000, 0, 8, 0x56).unwrap();
        assert_eq!(c.read(0x1000, 65535, 16).unwrap(), 0x1234);
        c.write(0x1000, 65533, 16, 42).unwrap();
        assert_eq!(c.far(0x1000, 65533).unwrap(), (42, 0x1234));
    }
    #[test]
    fn division_signed_word_and_overflow() {
        let mut c = cpu();
        c.r[0] = 65529;
        c.r[2] = 65535;
        c.divide(3, true).unwrap();
        assert_eq!(c.r[0], 65534);
        assert_eq!(c.r[2], 65535);
        c.r[0] = 1;
        c.r[2] = 1;
        assert!(c.divide(1, false).is_err());
        assert!(c.divide(0, false).is_err());
    }
    #[test]
    fn missing_diagnostics_identify_actual_data_and_scratch_bytes() {
        let mut c = cpu();
        assert!(c.read(0, 42, 8).is_err());
        assert_eq!(c.missing.get().unwrap().address, 42);
        assert!(!c.missing.get().unwrap().scratch);
        assert!(c.read(0xF000, 99, 8).is_err());
        assert!(c.missing.get().unwrap().scratch);
        assert_eq!(c.missing.get().unwrap().address, 99);
    }
    #[test]
    fn strict_first_write_requires_original_baseline_even_for_zero() {
        let mut c = cpu();
        c.require_write_baseline = true;
        assert!(c.write(0, 0xCF46, 8, 0).is_err());
        let m = c.missing.get().unwrap();
        assert!(m.writing && !m.scratch);
        assert_eq!(m.address, 0xCF46);
        c.require_write_baseline = false;
        c.write(0, 0xCF46, 8, 7).unwrap();
        c.require_write_baseline = true;
        c.write(0, 0xCF46, 8, 0).unwrap();
        assert_eq!(c.read(0, 0xCF46, 8).unwrap(), 0);
        c.write(0xF000, 42, 8, 1).unwrap();
    }

    #[test]
    fn flat_memory_preserves_segment_aliases_for_stack_data() {
        let mut e = crate::role_scores::image(Default::default());
        let mut image = e.image.to_vec();
        image.resize(0x110000, 0);
        e.image = image.into_boxed_slice().into();
        let mut c = Cpu::new(e);
        c.flat_memory = true;
        c.stack_bounds = Some((0xFF000, 0x100000));
        c.write(0xF000, 0xFF00, 16, 0x8123).unwrap();
        assert_eq!(c.e.image[0xFFF00], 0x23);
        assert_eq!(c.read(0xFFF0, 0, 16).unwrap(), 0x8123);
    }
    #[test]
    fn relocated_calls_keep_real_cs_words_and_logical_procedure_names() {
        fn child(c: &mut Cpu) -> Result<(), String> {
            c.r[0] = c.r[9];
            c.ret(true, 0)
        }
        let mut c = cpu();
        c.code_base = 0x1000;
        c.r[9] = 0x1AB9;
        c.invoke(child, true, 0x24BC, 0x100, 0x1234).unwrap();
        assert_eq!(c.r[0], 0x34BC);
        assert_eq!(c.r[9], 0x1AB9);
    }
    #[test]
    fn exchange_preserves_flags_and_unrelated_registers() {
        let mut c = cpu();
        c.r[0] = 0x8000;
        c.r[2] = 0xFFFF;
        c.r[1] = 0x55;
        c.cf = true;
        c.z = false;
        c.sf = true;
        c.of = true;
        c.pf = false;
        c.exchange_registers(0, 2);
        assert_eq!((c.r[0], c.r[2], c.r[1]), (0xFFFF, 0x8000, 0x55));
        assert_eq!(
            (c.cf, c.z, c.sf, c.of, c.pf),
            (true, false, true, true, false)
        );
    }
    #[test]
    fn rng_trace_uses_actual_seed_parameter_not_unrelated_global() {
        fn inner(c: &mut Cpu) -> Result<(), String> {
            c.enter(0)?;
            c.push(0xF000)?;
            c.push(0x100)?;
            c.push(2)?;
            c.invoke(
                crate::watched_compiled::adjustment::p_24bc_0cdc,
                true,
                0x24BC,
                0x0CDC,
                0x3333,
            )?;
            c.r[4] = c.r[5];
            c.r[5] = c.pop()?;
            c.ret(true, 0)
        }
        fn outer(c: &mut Cpu) -> Result<(), String> {
            c.enter(0)?;
            c.invoke(inner, true, 0x0AB9, 0x100, 0x1111)?;
            c.r[4] = c.r[5];
            c.r[5] = c.pop()?;
            c.ret(true, 0)
        }
        let mut c = cpu();
        let global_before = c.e.word(crate::SEED);
        c.write(0xF000, 0x100, 16, 7).unwrap();
        c.invoke(outer, true, 0x0AB9, 0x200, 0x2222).unwrap();
        assert_eq!(c.draws[0].seed_before, 7);
        assert_eq!(c.draws[0].seed_after, 30266);
        assert_eq!(c.read(0xF000, 0x100, 16).unwrap(), 30266);
        assert_eq!(c.e.word(crate::SEED), global_before);
    }

    #[test]
    fn failed_entry_preserves_the_actual_leaf_call_chain() {
        fn leaf(_c: &mut Cpu) -> Result<(), String> {
            Err("leaf failure".into())
        }
        fn outer(c: &mut Cpu) -> Result<(), String> {
            c.invoke(leaf, true, 0x0AB9, 0x1234, 0x1111)
        }
        let mut c = cpu();
        c.invoke_entry(outer, 0x0AB9, 0x2222).unwrap_err();
        assert_eq!(c.call_chain(), vec![(0x0AB9, 0x2222), (0x0AB9, 0x1111)]);
        let mut c = cpu();
        c.invoke_entry(|_c| Ok(()), 0x0AB9, 0x2222).unwrap();
        assert!(c.call_chain().is_empty());
    }

    #[test]
    fn original_byte_swap_preserves_sequential_overlap_and_far_abi() {
        let mut c = cpu();
        c.r[11] = 0x2000;
        c.r[0] = 0xABCD;
        c.cf = true;
        for (index, byte) in [1, 2, 3, 4].into_iter().enumerate() {
            c.write(0x2000, 0x100 + index as u16, 8, byte).unwrap();
        }
        let regs = c.r;
        for value in [0x2000, 0x100, 0x2000, 0x101, 3] {
            c.push(value).unwrap();
        }
        c.invoke(
            crate::watched_compiled::action_graph::p_24bc_0203,
            true,
            0x24BC,
            0x0203,
            0x6CA8,
        )
        .unwrap();
        for (index, byte) in [2, 3, 4, 1].into_iter().enumerate() {
            assert_eq!(c.read(0x2000, 0x100 + index as u16, 8).unwrap(), byte);
        }
        assert_eq!((c.r[4], c.r[5], c.r[11]), (regs[4], regs[5], regs[11]));
        assert_eq!((c.r[0], c.r[1], c.r[6], c.r[7]), (0xAB01, 0, 0x103, 0x104));
        assert!(c.cf && !c.z && !c.sf && !c.of && c.pf && !c.df);
    }

    #[test]
    fn original_pascal_search_retries_and_includes_zero_characters() {
        let mut c = cpu();
        for (offset, value) in [
            (0x100, 2),
            (0x101, 7),
            (0x102, 0),
            (0x200, 5),
            (0x201, 7),
            (0x202, 3),
            (0x203, 7),
            (0x204, 0),
            (0x205, 8),
        ] {
            c.write(0x2000, offset, 8, value).unwrap();
        }
        let (sp, bp, ds) = (c.r[4], c.r[5], c.r[11]);
        for (length, expected) in [(2, 3), (1, 1), (0, 0)] {
            c.write(0x2000, 0x100, 8, length).unwrap();
            for value in [0x2000, 0x100, 0x2000, 0x200] {
                c.push(value).unwrap();
            }
            c.invoke(
                crate::watched_compiled::action_graph::p_26c9_0bfe,
                true,
                0x26C9,
                0x0BFE,
                0x3333,
            )
            .unwrap();
            assert_eq!(c.r[0], expected);
            assert_eq!((c.r[4], c.r[5], c.r[11]), (sp, bp, ds));
        }
        c.write(0x2000, 0x100, 8, 1).unwrap();
        c.write(0x2000, 0x101, 8, 0).unwrap();
        for value in [0x2000, 0x100, 0x2000, 0x200] {
            c.push(value).unwrap();
        }
        c.invoke(
            crate::watched_compiled::action_graph::p_26c9_0bfe,
            true,
            0x26C9,
            0x0BFE,
            0x3333,
        )
        .unwrap();
        assert_eq!(c.r[0], 4);
    }

    #[test]
    fn conditional_comparisons_stop_on_match_mismatch_and_zero_count() {
        let mut c = cpu();
        c.r[11] = 0x2000;
        c.r[8] = 0x2000;
        for (offset, value) in [(0x100, 2), (0x101, 7), (0x102, 9), (0x200, 7), (0x201, 8)] {
            c.write(0x2000, offset, 8, value).unwrap();
        }
        c.r[0] = 0xAB07;
        c.r[6] = 0x200;
        c.r[7] = 0x100;
        c.r[1] = 3;
        c.repeat_compare(8, true, false).unwrap();
        assert_eq!((c.r[0], c.r[6], c.r[7], c.r[1]), (0xAB07, 0x200, 0x102, 1));
        assert!(c.z && !c.cf);
        c.r[7] = 0x101;
        c.r[1] = 2;
        c.repeat_compare(8, false, true).unwrap();
        assert_eq!((c.r[6], c.r[7], c.r[1]), (0x202, 0x103, 0));
        assert!(!c.z && c.cf && c.sf);
        c.r[11] = 0xFFFF;
        c.r[8] = 0xFFFF;
        c.repeat_compare(8, false, true).unwrap();
        assert!(!c.z && c.cf && c.sf);
        c.r[11] = 0x2000;
        c.r[8] = 0x2000;
        c.r[6] = 0x201;
        c.r[7] = 0x102;
        c.r[1] = 2;
        c.df = true;
        c.repeat_compare(8, false, true).unwrap();
        assert_eq!((c.r[6], c.r[7], c.r[1]), (0x200, 0x101, 1));
        assert!(!c.z && c.cf);
    }

    #[test]
    fn repeated_move_honors_reverse_overlap_and_preserves_flags() {
        let mut c = cpu();
        c.r[11] = 0x2000;
        c.r[8] = 0x2000;
        c.r[6] = 0x1004;
        c.r[7] = 0x1006;
        c.r[1] = 3;
        c.df = true;
        for (o, v) in [(0x1000, 1), (0x1002, 2), (0x1004, 3)] {
            c.write(0x2000, o, 16, v).unwrap();
        }
        c.cf = true;
        c.z = true;
        c.sf = false;
        c.of = true;
        c.pf = false;
        c.repeat_movs(16).unwrap();
        for (o, v) in [(0x1000, 1), (0x1002, 1), (0x1004, 2), (0x1006, 3)] {
            assert_eq!(c.read(0x2000, o, 16).unwrap(), v);
        }
        assert_eq!((c.r[6], c.r[7], c.r[1]), (0xFFE, 0x1000, 0));
        assert_eq!(
            (c.cf, c.z, c.sf, c.of, c.pf),
            (true, true, false, true, false)
        );
        c.r[11] = 0xFFFF;
        c.r[6] = 0xFFFF;
        c.r[8] = 0xFFFF;
        c.r[7] = 0xFFFF;
        c.missing.set(None);
        c.repeat_movs(16).unwrap();
        assert!(c.missing.get().is_none());
    }

    #[test]
    fn thirty_two_bit_pair_multiply_keeps_carries_sign_and_word_aliases() {
        let mut c = cpu();
        c.r[0] = 0xFFFF;
        c.r[2] = 0x1234;
        c.r[1] = 3;
        c.r[3] = 1;
        let ax = c.shl32(c.get32(0), 16);
        c.set32(0, ax);
        let ax = c.double_shift32(false, c.get32(0), c.get32(2), 16);
        c.set32(0, ax);
        let cx = c.shl32(c.get32(1), 16);
        c.set32(1, cx);
        let cx = c.double_shift32(false, c.get32(1), c.get32(3), 16);
        c.set32(1, cx);
        assert_eq!(c.get32(0), 0x1234FFFF);
        assert_eq!(c.get32(1), 0x00010003);
        c.multiply_signed32(c.get32(1));
        let product = 0x1234FFFFi64 * 0x10003i64;
        assert_eq!(c.get32(0), product as u32);
        assert_eq!(c.get32(2), (product >> 32) as u32);
        let dx = c.double_shift32(true, c.get32(2), c.get32(0), 16);
        c.set32(2, dx);
        assert_eq!(
            (u32::from(c.r[2]) << 16) | u32::from(c.r[0]),
            product as u32
        );
        c.set32(0, (-7i32) as u32);
        c.multiply_signed32(9);
        assert_eq!(c.get32(0), (-63i32) as u32);
        assert_eq!(c.get32(2), u32::MAX);
        assert!(!c.cf && !c.of);
        c.set32(0, 0x7FFFFFFF);
        c.multiply_signed32(2);
        assert!(c.cf && c.of);
        c.cf = true;
        c.z = false;
        assert_eq!(c.double_shift32(true, 42, 3, 0), 42);
        assert!(c.cf && !c.z);
    }

    #[test]
    fn wide_divide_has_signed_remainder_and_rejects_zero_overflow() {
        let mut c = cpu();
        c.set32(0, (-63i32) as u32);
        c.set32(2, u32::MAX);
        c.divide_signed32(10).unwrap();
        assert_eq!(c.get32(0), (-6i32) as u32);
        assert_eq!(c.get32(2), (-3i32) as u32);
        let before = c.r;
        assert!(c.divide_signed32(0).is_err());
        assert_eq!(c.r, before);
        c.set32(0, 0x80000000);
        c.set32(2, u32::MAX);
        assert!(c.divide_signed32(u32::MAX).is_err());
        c.cf = true;
        assert_eq!(c.rcl(0x8000, 1, 16), 1);
        assert!(c.cf && c.of);
        c.cf = false;
        assert_eq!(c.rcl(0xFFFF, 0, 16), 0xFFFF);
        assert!(!c.cf);
    }
    #[test]
    fn rotate_left_forms_original_membership_bits_without_changing_status_flags() {
        let mut c = cpu();
        c.z = true;
        c.sf = true;
        c.pf = false;
        assert_eq!(c.rol(1, 2, 8), 4);
        assert!(c.z && c.sf && !c.pf);
        c.cf = true;
        c.of = true;
        assert_eq!(c.rol(0x1234, 0, 16), 0x1234);
        assert!(c.cf && c.of);
        assert_eq!(c.rol(0x80, 1, 8), 1);
        assert!(c.cf && c.of);
        assert_eq!(c.rol(0x8000, 1, 16), 1);
        assert!(c.cf && c.of);
    }
}

#[cfg(test)]
mod unset_word_tests {
    use super::*;

    fn at(ret: u16) -> (Cpu, Result<(), String>) {
        at_with(ret, 0, 0)
    }

    /// `1B34` reached from the call returning to `ret`, with the delay byte `delay` and `DS:CF54` `keeper`.
    fn at_with(ret: u16, delay: u16, keeper: u16) -> (Cpu, Result<(), String>) {
        let mut c = Cpu::new(crate::role_scores::image(Default::default()));
        c.inner_sites = true;
        c.flat_memory = true;
        c.load_base = 0x0823;
        c.r[10] = 0x5000;
        c.r[5] = 0x8000;
        c.known = vec![true; c.e.image.len()];
        c.frames.push((0x0AB9, ret));
        // the delay's block, `[DS:D7D2]`, at a segment of its own
        c.write(c.r[11], 0xD7D2, 16, 0).unwrap();
        c.write(c.r[11], 0xD7D4, 16, 0x4000).unwrap();
        c.write(0x4000, 2, 8, delay).unwrap();
        c.write(c.r[11], 0xCF54, 8, keeper).unwrap();
        c.write(0x5000, 0x8000 - 4, 16, 0x1234).unwrap();
        c.pc = (0x0AB9, 0x1B34);
        let r = c.step();
        (c, r)
    }

    #[test]
    fn a_caller_with_no_checked_word_stops_the_run_with_its_return_address() {
        // `47F1`'s data segment, `8256`
        for ret in [0x497A, 0x82DA, 0x8302] {
            let e = at(ret).1.unwrap_err();
            assert!(e.contains(&format!("{ret:04X}")), "{e}");
        }
    }

    /// [confirmed: F701] `4180`'s second call: with `DS:CF54` not 0 the draw's result stands; `2BC6` reads what stands
    /// there, the mouse poll's `BP` or an older word.
    #[test]
    fn the_word_left_by_the_path_stands_where_nothing_wrote_over_it() {
        for (ret, delay, keeper) in [(0x41F8, 0, 1), (0x2BDF, 0, 0), (0x2BDF, 7, 0)] {
            let (mut c, r) = at_with(ret, delay, keeper);
            r.unwrap();
            assert_eq!(c.read(0x5000, 0x8000 - 4, 16).unwrap(), 0x1234, "{ret:04X}");
        }
    }

    #[test]
    fn the_checked_callers_run_on() {
        for (ret, word) in [
            (0xDC71u16, Some(0x2CDFu16)),
            (0x14FF, Some(0x60C8)),
            (0x41F8, Some(0x12DC)),
            (0x41A7, None),
            (0xDC7D, None),
            (0x150C, None),
            (0x1C00, None),
            (0x27CE, None),
            (0x2F4C, None),
            (0x2BDF, None),
            (0x4877, None),
            (0x48B1, None),
            (0x4889, None),
            (0x48C3, None),
            (0x49A5, None),
            (0x49F3, None),
            (0x55CE, None),
            (0x37BC, None),
            (0x37D1, None),
            (0x37E5, None),
            (0x37FA, None),
        ] {
            let (mut c, r) = at(ret);
            r.unwrap();
            if let Some(word) = word {
                assert_eq!(c.read(0x5000, 0x8000 - 4, 16).unwrap(), word, "{ret:04X}");
            }
        }
    }
}
