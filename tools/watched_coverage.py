#!/usr/bin/env python3
"""[designed: T205] The coverage map of the match engine's routines against onenil's watched engine.

    python3 tools/watched_coverage.py --research-root .cache/research            list every routine
    python3 tools/watched_coverage.py --research-root .cache/research --check    fail on a routine missing
                                                                                 from docs/watched-coverage.md
    python3 tools/watched_coverage.py --research-root .cache/research --write    regenerate the map's blocks

The research root is a checkout of onenil-archaeology (`git rev-parse HEAD` is recorded in the page;
`.cache/research` is a link or a clone). Every routine of segments 0AB9 and 1998 in its
`static/1-0-exe/week-graph.tsv` (the week's call graph, T157) gets one row of the page, with:

  engine    how onenil's watched engine has it: `generated` (a function `p_<seg>_<ip>` that
            tools/compile_watched.py translated from the listing), `adapter` (a presentation
            projection in engine/src/watched_compiled/projections.rs), `partial` (generated with an
            unported instruction), `hand` (hand-written code that names it; the evidence is checked
            in the source), `behind` (only reached through adapters) or `none`.
  reading   the findings that read it: a finding's `[confirmed: seg_SSSS_NN.asm A-B, ...]` listing
            ranges cover the routine's entry, or its title lists it ("read"); a finding that only
            names the address is "named". The week graph's own `uncited` counts full addresses only
            (a finding that writes `0AB9:1C7E, 1CBB` cites 1CBB without the segment), so it
            overstates the unread routines; this table does not.
  verdict   native-read / native-named / native-unread (engine has it; how well a finding backs it),
            adapter, behind-adapter, other-lane (a week task of another lane owns it), or gap-read /
            gap-named / gap-unread (engine does not have it; a port needs its finding first).

Nothing here runs the original: the page reads committed files only (rule 14).
"""
import argparse
import collections
import glob
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOC = ROOT / "docs/watched-coverage.md"
SEGMENTS = ("0AB9", "1998")
COMPILED = ROOT / "engine/src/watched_compiled"
# [designed] archaeology findings that are not on main at the pinned commit: finding -> branch
UNMERGED = {
    282: "claude/t287-unread-routines",
    286: "task/T291-season-comp",
    289: "task/T294-next",
    293: "task/T298-mentioned-unread-4",
}
# [designed] what those branches' findings read, name, and mention by a bare offset (graph routines only),
# taken from the branches on 2026-12-19 by this tool's own parser; used only when a branch is neither
# on the checked-out main nor fetchable, so that `--check` gives the same page on a clone without them.
UNMERGED_TABLE = {
    282: {
        "read": ["0AB9:60CA", "0AB9:72BB", "0AB9:7A02"],
        "named": [],
        "bare": [
            "0AB9:1CA1", "0AB9:1CD6", "0AB9:1DE2", "0AB9:1E4E", "0AB9:1E9F", "0AB9:1ECC",
            "0AB9:1F99", "0AB9:1FB6", "0AB9:207F", "0AB9:21D7", "0AB9:3977", "0AB9:448C",
            "0AB9:4613", "0AB9:46D4", "0AB9:4DFF", "0AB9:4EAA", "0AB9:561E", "0AB9:56EE",
            "0AB9:5728", "0AB9:5BC2", "0AB9:5CA1", "0AB9:5DA3", "0AB9:5EB3", "0AB9:5FAB",
            "0AB9:6E28", "0AB9:6F6E", "0AB9:70D5", "0AB9:7423", "0AB9:78B7", "0AB9:79ED",
            "1998:0A16",
        ],
    },
    286: {
        "read": ["01EF:03BD", "01EF:04A4", "01EF:0572", "01EF:0E7D", "1B55:453D"],
        "named": ["01EF:0EA4", "1B55:3CE5", "1B55:6EDF", "232A:0085", "232A:0FD7"],
        "bare": [],
    },
    289: {
        "read": ["06E8:0596", "1B55:19CD", "1B55:53C6"],
        "named": [
            "0006:0645", "0006:0685", "0006:144B", "01EF:1FF2", "0AB9:BBE2", "232A:00D5",
            "232A:00F8", "26C9:0A2A",
        ],
        "bare": ["0AB9:1000"],
    },
    293: {
        "read": ["0AB9:448C", "0AB9:4BE5"],
        "named": ["0AB9:1AE2", "1998:0B3F", "1998:0F06", "232A:076D", "24BC:0D01", "26C9:0A2A"],
        "bare": [
            "0AB9:0000", "0AB9:0F94", "0AB9:1000", "0AB9:1BD6", "0AB9:1CBB", "0AB9:1D89",
            "0AB9:1E28", "0AB9:1E4E", "0AB9:1E9F", "0AB9:1ECC", "0AB9:1F33", "0AB9:20C5",
            "0AB9:20F5", "0AB9:2129", "0AB9:215D", "0AB9:2ED4", "0AB9:2EEA", "0AB9:3070",
            "0AB9:35F8", "0AB9:3846", "0AB9:3977", "0AB9:3D66", "0AB9:406A", "0AB9:4180",
            "0AB9:4218", "0AB9:4267", "0AB9:43D2", "0AB9:4416", "0AB9:4B4C", "0AB9:4B6B",
            "0AB9:4DFF", "0AB9:6F6E", "1998:0F7E", "1998:10CA",
        ],
    },
}
# [derived: docs/playable-season.md, the task list] week routines of the match area that another
# lane's task ports (they are not watched-match ports)
OTHER_LANE = {
    "0AB9:EAB6": "T170", "0AB9:E479": "T170", "0AB9:E5EF": "T173", "0AB9:E8F3": "T171",
    "0AB9:E87A": "T184", "0AB9:9840": "T184", "0AB9:973E": "T184", "0AB9:9804": "T184",
    "0AB9:97E6": "T184", "0AB9:9CAC": "T172", "0AB9:99C4": "T172", "0AB9:9A67": "T172",
    "0AB9:9B42": "T172", "0AB9:9EF3": "T172", "1998:15FA": "T175", "1998:16B1": "T175",
}
# [designed] hand-written native code that stands for a routine: routine -> (file, text the file
# must hold, what it covers). `--check` fails when the text is gone, so a claim cannot go stale.
HAND = {
    "0AB9:E1F2": ("engine/src/setup.rs", 'self.mark("0AB9:E24C")',
                  "the steps E24C..7C67 of `Setup::prepare` (seed, 255 draws, 86E9, income, editor, E008 entry), "
                  "from supplied `Cells`/`Incomes`; not the screens 1998:00BA/00CD/045C/0C7A, not 88DA/9CAC/9EF3"),
    "0AB9:19CA": ("engine/src/setup.rs", 'e.draw(16, "0AB9:1A01"', "the seed and the 255 draws of `prepare`"),
    "0AB9:86E9": ("engine/src/setup.rs", 'self.mark("0AB9:86E9")', "`initialize_match`"),
    "0AB9:DB68": ("engine/src/neutral_input.rs", "78B7/DB68", "the no-key branch only"),
    "1998:09E9": ("engine/src/setup.rs", "1998:09E9 owns these fields", "the preserved incoming fields"),
    "1998:0987": ("engine/src/setup.rs", "let v = word(e, 0xD32);", "`clear_pair`: word +0 := DS:0D32 (F261 item 3)"),
    "1998:13F9": ("engine/src/condition_refresh.rs", "14A5/11EC/13F9", "the shared fitness algorithm (T83/T84)"),
    "1998:11EC": ("engine/src/condition_refresh.rs", "14A5/11EC/13F9", "the shared fitness algorithm (T83/T84)"),
}
# [designed] routines that only drive the machine (timer, sound, screens); the engine's logical clock
# and its presentation projections stand for them. Same check as HAND.
PRESENTATION = {
    "1998:00BA": ("engine/src/watched_compiled/caller.rs", "7B7B logical clock",
                  "installs the timer interrupt 1998:0000 (F06); the logical clock of T39 stands for it"),
}
# [designed] the watched paths the engine does not take, each with the engine's own refusal (file,
# text; `--check` finds it), the routines the original runs on it, and the task that closes it.
PATHS = [
    dict(id="G1", title="Extra time and the penalty shoot-out after a drawn cup tie",
         refusal=("engine/src/match_session.rs", "unsupported caller clock boundary"),
         routines=["0AB9:E008", "0AB9:D904", "0AB9:7E73", "0AB9:7EBE", "0AB9:8434", "0AB9:8256", "0AB9:8354",
                   "0AB9:95D1", "0AB9:88DA", "0AB9:7CD4"],
         findings=[276, 273], task="T219",
         note="`E008` after full time (E094-E18B): a drawn tie asks `D904`, then `7E73`/`7EBE` start the extra time and "
              "the shoot-out; the session ends at `FullTime` and refuses any other clock result. Cup weeks 8, 14, 18, 23, 25, "
              "29, 31, 35, 41, 46 and the European rounds."),
    dict(id="G2", title="A human club away, and a shown match with no human club",
         refusal=("engine/src/match_session.rs", "unsupported managed side in no-edit continuation"),
         routines=["0AB9:E1F2", "0AB9:E008", "0AB9:D5D6"],
         findings=[], task="T216",
         note="the session admits exactly one managed club and only as home (`D6E4`); the shown matches of the season "
              "include the human away and the finals of two computer clubs (weeks 37, 51, 57: week.md step 13). No "
              "finding reads the editor gate `D1CB` or `D5D6` for those; the compiled code is symmetric."),
    dict(id="G3", title="The halftime editor with the human's changes",
         refusal=("engine/src/match_session.rs", "unsupported halftime editor branch"),
         routines=["0AB9:D5D6", "0AB9:7DD3", "0AB9:7D53"],
         findings=[279], task="T202 (Gate F)",
         note="the engine supports the halftime with no lineup change only. The human's changes are a decision of Gate F "
              "(T202); Gate G's Watch-on weeks press no key, so this path is not on its critical path."),
    dict(id="G4", title="The shown match's screens and their state",
         refusal=("engine/src/watched_compiled/projections.rs", "unsupported external menu cursor"),
         routines=["0AB9:E1F2", "1998:00BA", "1998:00CD", "1998:045C", "1998:0C7A", "0AB9:B570"],
         findings=[], task="T231",
         note="the projections answer the screens the captured sessions showed; any other cursor, name or formation "
              "role is an error. Their bytes in the data segment are part of the week image the oracle digests."),
]
# [designed] the conformance tasks: the findings whose routines each one binds to archaeology's own rule
CLUSTERS = {
    "T222": ("geometry, entity, queue and leaf routines", [260, 261, 262, 278, 281, 283, 284, 287]),
    "T225": ("the action chain", [263, 264, 265, 266, 267, 269, 270, 272, 273, 290, 293]),
    "T228": ("the clock chain, the phases and the roster", [268, 274, 277, 279, 282]),
}

HEX4 = r"[0-9A-F]{4}"


def git(root, *args):
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True)


def load_graph(root):
    path = root / "static/1-0-exe/week-graph.tsv"
    lines = [ln.rstrip("\n").split("\t") for ln in path.read_text().splitlines() if ln and not ln.startswith(";")]
    head = lines[0]
    return {r[0]: dict(zip(head, r)) for r in lines[1:] if r[0][:4] in SEGMENTS}


def load_calls(root):
    callers = collections.defaultdict(set)
    for ln in (root / "static/1-0-exe/calls.tsv").read_text().splitlines():
        if ln.startswith(";") or ln.startswith("caller"):
            continue
        p = ln.split("\t")
        if len(p) >= 2:
            callers[p[1]].add(p[0])
    return callers


def load_routines(root):
    """Every routine entry of the index, by segment: the ranges a finding reads are matched against it."""
    out = collections.defaultdict(list)
    for ln in (root / "static/1-0-exe/index.tsv").read_text().splitlines():
        if ln.startswith(";") or ln.startswith("routine"):
            continue
        seg, off = ln.split("\t")[0].split(":")
        out[seg].append(int(off, 16))
    return out


def load_findings(root):
    """finding number -> (text, source): `main` when the checkout holds it, else its branch, else None."""
    found = {}
    for path in sorted(glob.glob(str(root / "findings/F*.md"))):
        m = re.match(r"F(\d+)", Path(path).name)
        found[int(m[1])] = (Path(path).read_text(), "main")
    for number, branch in UNMERGED.items():
        if number in found:
            continue
        shown = git(root, "show", f"origin/{branch}:findings/F{number}.md")
        found[number] = (shown.stdout, "branch " + branch) if shown.returncode == 0 else (None, "unavailable")
    return found


def title_reads(text):
    """The routines a finding's title lists (the segment carries over to the bare offsets after it)."""
    title = text.splitlines()[0]
    reads, seg = set(), None
    for m in re.finditer(r"(?<![-\w])(?:(" + HEX4 + r"):)?(" + HEX4 + r")(?![-\w])", title):
        if m[1]:
            seg = m[1]
        if seg:
            reads.add(f"{seg}:{m[2]}")
    return reads


def range_reads(text, routines):
    """The routines whose entry lies in a `seg_SSSS_NN.asm A-B, C-D` listing range of the finding."""
    reads = set()
    for m in re.finditer(r"seg_(" + HEX4 + r")_\d+\.asm`?\s*((?:" + HEX4 + r"\s*[\u2013-]\s*" + HEX4 + r"(?:,\s*)?)+)", text):
        for a, b in re.findall(r"(" + HEX4 + r")\s*[\u2013-]\s*(" + HEX4 + r")", m[2]):
            lo, hi = int(a, 16), int(b, 16)
            for off in routines.get(m[1], ()):
                if lo <= off <= hi:
                    reads.add(f"{m[1]}:{off:04X}")
    return reads


def findings_of(root, graph, routines):
    """routine -> {"read": {finding}, "named": {finding}}; the unmerged findings are flagged by UNMERGED."""
    table = collections.defaultdict(lambda: {"read": set(), "named": set(), "bare": set()})
    for number, (text, source) in load_findings(root).items():
        if text is None:
            fixed = UNMERGED_TABLE[number]
            reads, named = set(fixed["read"]), set(fixed["named"])
            for key in fixed["bare"]:
                table[key]["bare"].add(number)
        else:
            reads = title_reads(text) | range_reads(text, routines)
            named = set(re.findall(r"\b(" + HEX4 + ":" + HEX4 + r")\b", text)) - reads
        for r in reads:
            table[r]["read"].add(number)
        for r in named:
            table[r]["named"].add(number)
        if text is not None:
            bare = set(re.findall(r"(?<![\w:.-])(" + HEX4 + r")(?![\w-])", text))
            for key in graph or ():
                if key.split(":")[1] in bare and key not in reads and key not in named:
                    table[key]["bare"].add(number)
    return table


def engine_functions():
    """routine -> (file, kind): the generated functions of engine/src/watched_compiled."""
    out = {}
    for path in sorted(COMPILED.glob("*.rs")):
        text = path.read_text()
        heads = list(re.finditer(r"fn p_([0-9a-f]{4})_([0-9a-f]{4})\(_?c: ?&mut Cpu\)", text))
        for i, m in enumerate(heads):
            end = heads[i + 1].start() if i + 1 < len(heads) else len(text)
            body = text[m.end():end]
            key = f"{m[1]}:{m[2]}".upper()
            if f'Err("unported original {key}' in body and len(body) < 400:
                kind = "stub"
            elif "super::projections::" in body and len(body) < 300:
                kind = "adapter:" + re.search(r"projections::(\w+)", body)[1]
            elif "unported original instruction" in body:
                kind = "partial"
            else:
                kind = "generated"
            out.setdefault(key, (path.name, kind))
    return out


def classify(root):
    graph = load_graph(root)
    routines = load_routines(root)
    funcs = engine_functions()
    refs = findings_of(root, graph, routines)
    callers = load_calls(root)
    rows = {}
    for key, g in graph.items():
        eng_file, eng = funcs.get(key, (None, "none"))
        if key in HAND and eng in ("none", "stub"):
            eng, eng_file = ("hand-partial" if key == "0AB9:E1F2" else "hand"), HAND[key][0]
        if key in PRESENTATION and eng in ("none", "stub"):
            eng, eng_file = "presentation", PRESENTATION[key][0]
        rows[key] = dict(key=key, depth=int(g["depth"]), caller=g["first_caller"], week=g["status"],
                         draws=int(g["draw_sites"]), engine=eng, file=eng_file,
                         read=sorted(refs[key]["read"]), named=sorted(refs[key]["named"]),
                         bare=sorted(refs[key]["bare"]))
    # a routine reached only through adapters and routines behind adapters is covered by the adapter
    changed = True
    while changed:
        changed = False
        for key, r in rows.items():
            if r["engine"] != "none":
                continue
            ups = callers.get(key, set()) & set(rows)
            if ups and all(rows[u]["engine"].startswith("adapter") or rows[u]["engine"] in ("behind", "presentation") for u in ups) \
                    and not (callers.get(key, set()) - set(rows) - {"0AB9:E1F2"}):
                r["engine"], changed = "behind", True
    for key, r in rows.items():
        r["verdict"] = verdict(r)
    return rows


def verdict(r):
    eng = r["engine"]
    backed = "read" if r["read"] else ("named" if r["named"] or r["bare"] else "unread")
    if eng.startswith("adapter") or eng == "presentation":
        return "adapter"
    if eng == "behind":
        return "behind-adapter"
    if r["key"] in OTHER_LANE:
        return "other-lane " + OTHER_LANE[r["key"]]
    if eng in ("generated", "hand", "partial", "hand-partial"):
        return "native-" + backed + (" (partial)" if eng in ("partial", "hand-partial") else "")
    return "gap-" + backed


def fmt_findings(r):
    def one(n):
        return f"F{n}" + ("*" if n in UNMERGED else "")
    if r["read"]:
        return ", ".join(one(n) for n in r["read"])
    if r["named"]:
        return "named: " + ", ".join(one(n) for n in r["named"][:4]) + (" ..." if len(r["named"]) > 4 else "")
    if r["bare"]:
        return "bare offset in: " + ", ".join(one(n) for n in r["bare"][:4]) + (" ..." if len(r["bare"]) > 4 else "")
    return "-"


def render_map(rows):
    out = ["| Routine | Depth | Week graph | Engine | Findings (`*` unmerged) | Verdict |", "| --- | --- | --- | --- | --- | --- |"]
    for key in sorted(rows):
        r = rows[key]
        eng = r["engine"] + (f" ({r['file']})" if r["file"] and r["engine"] in ("generated", "partial", "hand", "hand-partial", "presentation") else "")
        out.append(f"| `{key}` | {r['depth']} | {r['week']} | {eng} | {fmt_findings(r)} | {r['verdict']} |")
    return "\n".join(out)


def counts(rows):
    c = collections.Counter(r["verdict"].split(" ")[0] for r in rows.values())
    names = ["native-read", "native-named", "native-unread", "adapter", "behind-adapter", "other-lane",
             "gap-read", "gap-named", "gap-unread"]
    order = [n for n in names if c[n]] + [n for n in c if n not in names]
    out = ["| Verdict | Routines |", "| --- | --- |"] + [f"| {n} | {c[n]} |" for n in order]
    out.append(f"| **all** | **{len(rows)}** |")
    week = collections.Counter(r["week"] for r in rows.values())
    unread = sum(1 for r in rows.values() if not r["read"])
    unnamed = sum(1 for r in rows.values() if not r["read"] and not r["named"] and not r["bare"])
    out.append("")
    out.append(f"The week graph calls {week['uncited']} of the {len(rows)} routines `uncited` (full address only); "
               f"{sum(1 for r in rows.values() if r['week'] == 'uncited' and r['read'])} of them are read by a finding "
               f"through a listing range or its title. {unread} routines are read by no finding's listing ranges or title, and "
               f"{unnamed} of those are named by no finding at all.")
    return "\n".join(out)


def render_unread(rows):
    out = ["| Routine | Depth | First caller | Engine | Draw sites | Findings naming it | Verdict |", "| --- | --- | --- | --- | --- | --- | --- |"]
    order = sorted(rows, key=lambda k: (bool(rows[k]["named"] or rows[k]["bare"]), k))
    for key in order:
        r = rows[key]
        if r["read"] or r["verdict"] in ("adapter", "behind-adapter") or r["verdict"].startswith("other-lane"):
            continue
        out.append(f"| `{key}` | {r['depth']} | `{r['caller']}` | {r['engine']} | {r['draws']} | "
                   f"{fmt_findings(r)} | {r['verdict']} |")
    return "\n".join(out)


def render_paths(rows):
    out = ["| Path | Engine's own refusal | Routines the original runs on it | Findings | Closed by |", "| --- | --- | --- | --- | --- |"]
    for p in PATHS:
        reads = []
        for key in p["routines"]:
            r = rows.get(key)
            reads.append(f"`{key}` {r['verdict'] if r else 'outside the graph'}")
        out.append(f"| **{p['id']}** {p['title']} | `{p['refusal'][1]}` ({p['refusal'][0]}) | {'; '.join(reads)} | "
                   f"{', '.join('F%d' % n for n in p['findings']) or 'none reads it'} | {p['task']} |")
    return "\n".join(out)


def render_clusters(rows):
    out = ["| Task | Findings (`*` unmerged) | Routines read | Generated | Routines |", "| --- | --- | --- | --- | --- |"]
    for task, (title, numbers) in CLUSTERS.items():
        keys = sorted(k for k, r in rows.items() if set(r["read"]) & set(numbers))
        gen = sum(1 for k in keys if rows[k]["engine"] == "generated")
        names = ", ".join(k.replace("0AB9:", "") if k.startswith("0AB9:") else k for k in keys)
        out.append(f"| {task} {title} | {', '.join('F%d%s' % (n, '*' if n in UNMERGED else '') for n in numbers)} | "
                   f"{len(keys)} | {gen} | {names} (`0AB9:` unless a segment is given) |")
    return "\n".join(out)


def unported_boundaries():
    """The engine's own unported boundaries: stub routines and instructions its generated code returns an error at."""
    stubs, instructions = {}, set()
    for path in sorted(COMPILED.glob("*.rs")):
        text = path.read_text()
        for m in re.finditer(r'Err\("unported original ([0-9A-F]{4}:[0-9A-F]{4})"', text):
            stubs[m[1]] = path.name
        instructions.update(re.findall(r'unported original instruction ([0-9A-F]{4}:[0-9A-F]{4})', text))
    return stubs, sorted(instructions)


def render_boundaries(root):
    stubs, instructions = unported_boundaries()
    refs = findings_of(root, None, load_routines(root))
    callers = load_calls(root)
    out = ["| Unported callee | Engine | Called from | Findings |", "| --- | --- | --- | --- |"]
    for key in sorted(stubs):
        r = refs[key]
        found = ", ".join("F%d" % n for n in sorted(r["read"])) or \
            ("named: " + ", ".join("F%d" % n for n in sorted(r["named"])) if r["named"] else "-")
        up = ", ".join("`%s`" % c for c in sorted(callers.get(key, ()))[:4]) or "-"
        out.append(f"| `{key}` | stub ({stubs[key]}): returns an error | {up} | {found} |")
    out.append("")
    out.append("Instructions the generated code leaves unported (each returns an error when reached): "
               + ", ".join("`%s`" % i for i in instructions) + ".")
    return "\n".join(out)


BLOCKS = {"counts": lambda rows, root: counts(rows), "paths": lambda rows, root: render_paths(rows),
          "map": lambda rows, root: render_map(rows), "unread": lambda rows, root: render_unread(rows),
          "boundaries": lambda rows, root: render_boundaries(root),
          "clusters": lambda rows, root: render_clusters(rows)}


def splice(page, name, body):
    begin, end = f"<!-- coverage:{name} -->", f"<!-- /coverage:{name} -->"
    i, j = page.find(begin), page.find(end)
    if i < 0 or j < 0:
        raise SystemExit(f"docs/watched-coverage.md lacks the block {begin} ... {end}")
    return page[:i + len(begin)] + "\n" + body + "\n" + page[j:]


def verify_claims(root):
    """The hand-written claims and the engine's refusals must still be in the source."""
    problems = []
    for key, (path, needle, _) in {**HAND, **PRESENTATION}.items():
        if needle not in (ROOT / path).read_text():
            problems.append(f"{key}: {path} no longer holds {needle!r}")
    for p in PATHS:
        path, needle = p["refusal"]
        if needle not in (ROOT / path).read_text():
            problems.append(f"{p['id']}: {path} no longer holds {needle!r}")
    return problems


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--research-root", type=Path, required=True)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()
    root = args.research_root.resolve()
    rows = classify(root)
    commit = git(root, "rev-parse", "HEAD").stdout.strip()
    problems = verify_claims(root)
    page = DOC.read_text() if DOC.exists() else ""
    block = re.search(r"<!-- coverage:map -->(.*?)<!-- /coverage:map -->", page, re.S)
    mapped = set(re.findall(r"^\| `((?:0AB9|1998):[0-9A-F]{4})` \|", block[1] if block else "", re.M))
    missing = sorted(set(rows) - mapped)
    extra = sorted(mapped - set(rows))
    for key in sorted(rows):
        r = rows[key]
        print(f"{key}\t{r['engine']}\t{r['verdict']}\t{fmt_findings(r)}")
    print(f"research commit {commit}; {len(rows)} routines of the week graph in 0AB9 and 1998", file=sys.stderr)
    if args.write:
        page = page or "# Watched coverage\n" + "".join(f"\n<!-- coverage:{n} -->\n<!-- /coverage:{n} -->\n" for n in BLOCKS)
        for name, fn in BLOCKS.items():
            page = splice(page, name, fn(rows, root))
        page = re.sub(r"(<!-- coverage:commit -->).*?(<!-- /coverage:commit -->)", r"\1`%s`\2" % commit, page, flags=re.S)
        DOC.write_text(page)
        return 1 if problems else 0
    if args.check:
        for line in problems:
            print("stale claim: " + line, file=sys.stderr)
        if missing:
            print(f"FAIL: {len(missing)} routines of the week graph are missing from the map: {', '.join(missing[:12])}"
                  + (" ..." if len(missing) > 12 else ""), file=sys.stderr)
        if extra:
            print(f"FAIL: {len(extra)} map rows are not in the week graph: {', '.join(extra[:12])}", file=sys.stderr)
        fresh = page
        for name, fn in BLOCKS.items():
            fresh = splice(fresh, name, fn(rows, root))
        fresh = re.sub(r"(<!-- coverage:commit -->).*?(<!-- /coverage:commit -->)", r"\1`%s`\2" % commit, fresh, flags=re.S)
        stale = fresh != page
        if stale:
            print("FAIL: docs/watched-coverage.md differs from the map (run with --write)", file=sys.stderr)
        ok = not (problems or missing or extra or stale)
        print("watched coverage: " + ("ok" if ok else "FAIL"), file=sys.stderr)
        return 0 if ok else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
