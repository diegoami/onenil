"""[designed: the trap hardening] Where a Unicorn oracle's return address halts.

A spec runs one routine of the listing as machine code and ends it on a return address nobody reaches by running the listing:
a *trap*. A trap on a listed byte is a latent hazard (writing the halting byte over it corrupts listed code, and a run that
legitimately reaches that address stops early), so a trap is chosen in a paragraph (16 bytes) that no listing part occupies:

- `near(root, cs)`: the highest such offset in the code segment `cs` (a near return keeps `cs`), below the data segment's start;
- `far()`: the far hole `F000:0`, above the listing image and the data segment;
- `occupied(root)`: every linear address the listing parts hold (the grammar and the loader of archaeology's `runs/T256/oracle.py`,
  the loader every spec uses), the union over all the listing files;
- `check(root, seg, off)`: raises when the paragraph of `seg:off` is occupied.

`tools/test_diff_traps.py` checks the declared traps of every spec against that union.
"""
import glob
import importlib.util
import os
from pathlib import Path

DS_START = 0x2864 * 16          # the data segment's linear start: every listing byte is below it
FAR = (0xF000, 0)
_CACHE = {}


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def occupied(root):
    """The set of linear addresses held by the listing parts (all of `static/1-0-exe/code/seg_*.asm`)."""
    key = str(Path(root).resolve())
    if key not in _CACHE:
        t = _t256(root)
        held = set()
        for path in sorted(glob.glob(str(Path(root) / "static/1-0-exe/code/seg_*.asm"))):
            name = os.path.basename(path)
            held.update(t.listing_bytes(int(name[4:8], 16), [name]))
        paragraphs = {a >> 4 for a in held}
        _CACHE[key] = (held, paragraphs)
    return _CACHE[key][0]


def _paragraphs(root):
    occupied(root)
    return _CACHE[str(Path(root).resolve())][1]


def check(root, seg, off):
    """Raise if `seg:off` lies in a paragraph a listing part occupies (or past the listing image, inside the data segment)."""
    linear = seg * 16 + off
    if (linear >> 4) in _paragraphs(root):
        raise ValueError(f"trap {seg:04X}:{off:04X} (linear {linear:#x}) is in a paragraph a listing part occupies")
    if not (linear < DS_START or linear >= DS_START + 0x10000):
        raise ValueError(f"trap {seg:04X}:{off:04X} is inside the data segment")
    if linear >= 0x100000:
        raise ValueError(f"trap {seg:04X}:{off:04X} is outside the 1 MB the oracles map")
    return off


def near(root, cs):
    """The highest paragraph-aligned offset in `cs` whose paragraph no listing part occupies, below the data segment."""
    paragraphs = _paragraphs(root)
    for off in range(0xFFF0, -1, -16):
        linear = cs * 16 + off
        if linear < DS_START and (linear >> 4) not in paragraphs:
            return off
    raise ValueError(f"no free paragraph in code segment {cs:04X}")


def far(root):
    """The far hole, checked free."""
    check(root, *FAR)
    return FAR
