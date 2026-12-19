#!/usr/bin/env python3
"""[designed: T167] Differential check of engine GameRng against the original's 24BC:0CDC.

[confirmed: archaeology F02, F175] The routine is run as machine code, rebuilt from the bytes of
archaeology's committed listing (`static/1-0-exe/code/seg_24BC_02.asm`, 0CDC..0D00) in Unicorn's
16-bit real mode (the method of archaeology's `runs/T256/oracle.py`): nothing of the executable is read.
The same (seed, n) pairs go through the engine's `rng_probe` example; seed after and value must agree.

  python3 tools/rng_oracle.py --research-root .cache/research --check [--mutate]
"""
import argparse
import random
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CODE_SEG, DS_SEG, SS_SEG, SENTINEL_SEG = 0x24BC, 0x2864, 0x9000, 0xF000
ENTRY, END, SEED_AT = 0x0CDC, 0x0D00, 0xA51C
LISTING = 'static/1-0-exe/code/seg_24BC_02.asm'
_INSTR = re.compile(r'^([0-9A-F]{4})  ((?:[0-9A-F]{2} )+)')


def routine_bytes(research_root):
    """{offset: byte} of 24BC:0CDC..0D00 from the committed listing."""
    out = {}
    for line in (research_root / LISTING).read_text().splitlines():
        m = _INSTR.match(line)
        if not m:
            continue
        off = int(m.group(1), 16)
        if ENTRY <= off <= END:
            for i, b in enumerate(bytes.fromhex(m.group(2))):
                out[off + i] = b
    if sorted(out) != list(range(ENTRY, END + 1)):
        raise SystemExit('listing does not hold 24BC:0CDC..0D00 contiguously')
    return bytes(out[a] for a in range(ENTRY, END + 1))


class Original:
    """24BC:0CDC run as machine code: `retf 6` on (far seed pointer, n)."""

    def __init__(self, research_root):
        import unicorn
        from unicorn import x86_const as X
        self.u, self.X = unicorn, X
        self.uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        self.uc.mem_map(0, 0x100000)
        self.uc.mem_write(CODE_SEG * 16 + ENTRY, routine_bytes(research_root))
        self.uc.mem_write(SENTINEL_SEG * 16, b'\xf4')  # hlt: the far return lands here

    def draw(self, seed, n):
        uc, X = self.uc, self.X
        uc.mem_write(DS_SEG * 16 + SEED_AT, seed.to_bytes(2, 'little'))
        sp = 0x8000
        for word in (DS_SEG, SEED_AT, n, SENTINEL_SEG, 0):  # seg, off, n, far return address
            sp -= 2
            uc.mem_write(SS_SEG * 16 + sp, word.to_bytes(2, 'little'))
        for reg, value in ((X.UC_X86_REG_SS, SS_SEG), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, 0),
                           (X.UC_X86_REG_CS, CODE_SEG), (X.UC_X86_REG_ES, 0)):
            uc.reg_write(reg, value)
        uc.emu_start(CODE_SEG * 16 + ENTRY, SENTINEL_SEG * 16, count=200)
        after = int.from_bytes(uc.mem_read(DS_SEG * 16 + SEED_AT, 2), 'little')
        return after, uc.reg_read(X.UC_X86_REG_AX)


def cases(count):
    rng = random.Random(167)
    edges = [(s, n) for s in (0, 1, 0xFFFF, 0x7ABD, 0x8000) for n in (0, 1, 2, 0xFFFF)]
    return edges + [(rng.randrange(65536), rng.choice([rng.randrange(65536), rng.randrange(1, 200), 2, 100]))
                    for _ in range(count - len(edges))]


def engine(cases_, mutate):
    probe = ROOT / 'engine/target/release/examples/rng_probe'
    subprocess.run(['cargo', 'build', '--manifest-path', str(ROOT / 'engine/Cargo.toml'), '--release',
                    '--locked', '--example', 'rng_probe'], check=True, capture_output=True)
    text = ''.join(f'{s} {n}\n' for s, n in cases_)
    out = subprocess.run([str(probe)], input=text, capture_output=True, text=True, check=True).stdout.split('\n')
    got = [tuple(map(int, line.split())) for line in out if line]
    if mutate:  # a deliberately wrong engine: the range of 0 ... n-1 that F175 corrects
        got = [(a, v - 1) for a, v in got]
    return got


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--research-root', type=Path, required=True)
    p.add_argument('--check', action='store_true')
    p.add_argument('--mutate', action='store_true')
    p.add_argument('--count', type=int, default=10000)
    a = p.parse_args()
    cs = cases(a.count)
    oracle = Original(a.research_root.resolve())
    want = [oracle.draw(s, n) for s, n in cs]
    got = engine(cs, a.mutate)
    bad = [(c, w, g) for c, w, g in zip(cs, want, got) if w != g]
    if bad or len(got) != len(want):
        print('FAIL', len(bad), 'of', len(cs), 'first (seed, n), original, engine:', bad[:1])
        sys.exit(1)
    print(f'PASS 24BC:0CDC and GameRng agree on {len(cs)} seeds and bounds')


if __name__ == '__main__':
    main()
