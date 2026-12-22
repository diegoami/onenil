#!/usr/bin/env python3
"""T168: the rule differential. A port of a rule of the week against archaeology's own rule.

    python3 tools/diff_rules.py --self-test
    python3 tools/diff_rules.py --all  [--research-root .cache/research]
    python3 tools/diff_rules.py --task T169 [--mutate]

A spec `tools/diff/T<nn>.py` names a task, a rule (the port's module path in `season/examples/diff_rule.rs`),
a seeded generator of payload lines and an `oracle(research_root, payloads)` that answers each payload with
archaeology's rule (a `runs/T<nn>/check.py` or `model.py` function, or the routine run from the committed
listing under Unicorn). The port answers the same lines through `diff_rule.rs`. PASS means every answer
agrees; `--mutate` flips the spec's MUTATION in a copy of the crate and must FAIL. No original byte is read.
"""
import argparse
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
SPECS = REPO / "tools/diff"
NEEDS_PORT = "unported"


def load_spec(path):
    sys.path.insert(0, str(Path(__file__).resolve().parent / "diff"))   # specs import the shared `traps` helper
    spec = importlib.util.spec_from_file_location("spec_" + path.stem, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def build_port(season_dir, target):
    subprocess.run(["cargo", "build", "--manifest-path", str(season_dir / "Cargo.toml"), "--locked", "--release",
                    "--example", "diff_rule"], check=True, env={**os.environ, "CARGO_TARGET_DIR": str(target)},
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return Path(target) / "release/examples/diff_rule"


def mutated_copy(tmp, mutation):
    path, old, new = mutation
    dst = Path(tmp) / "season"
    shutil.copytree(REPO / "season", dst, ignore=shutil.ignore_patterns("target"))
    for crate in ("engine", "campaign"):
        (Path(tmp) / crate).symlink_to(REPO / crate)
    target = Path(tmp) / path
    text = target.read_text()
    if old not in text:
        raise SystemExit(f"diff_rules: the mutation's text is gone from {path}: {old!r}")
    target.write_text(text.replace(old, new))
    return dst


def run_port(exe, rule, payloads):
    lines = "".join(f"{rule}\t{p}\n" for p in payloads)
    out = subprocess.run([str(exe)], input=lines, capture_output=True, text=True, check=True).stdout.splitlines()
    if len(out) != len(payloads):
        raise SystemExit("diff_rules: the port answered a different number of lines")
    return out


def compare(label, rule, exe, oracle_answers, payloads):
    port = run_port(exe, rule, payloads)
    bad = [i for i, (a, b) in enumerate(zip(port, oracle_answers)) if a != b]
    if port and all(a == NEEDS_PORT for a in port):
        # a spec exists only for a ported rule: a port that answers `unported` is a broken check, never a skip
        print(f"FAIL {label}: the port answers `unported` on every state (a spec without a working port)")
        return False
    if bad:
        print(f"FAIL {label}: {len(bad)} of {len(payloads)} states differ (first: state {bad[0]})")
        return False
    print(f"PASS {label}: the port equals the rule on {len(payloads)} seeded states")
    return True


def run_spec(spec, research_root, exe, n, seed, label=None):
    payloads = spec.states(n, seed, research_root) if getattr(spec, "NEEDS_ROOT", False) else spec.states(n, seed)
    return compare(label or spec.TASK, spec.RULE, exe, spec.oracle(research_root, payloads), payloads)


def self_test(exe):
    ident = load_spec(SPECS / "_identity.py")
    ok = run_spec(ident, None, exe, 50, 1, "identity")
    payloads = ident.states(50, 1)
    bad = compare("identity with a deliberate mismatch", ident.RULE, exe, ident.mismatched_oracle(None, payloads), payloads)
    if ok is True and bad is False:
        print("self-test PASS: an identity spec passes and a deliberate mismatch fails")
        return 0
    print("self-test FAIL")
    return 1


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", default=str(REPO / ".cache/research"))
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--task")
    ap.add_argument("--mutate", action="store_true")
    ap.add_argument("--states", type=int, default=600)
    ap.add_argument("--seed", type=int, default=168)
    a = ap.parse_args()
    exe = build_port(REPO / "season", REPO / "season/target")
    if a.self_test:
        return self_test(exe)
    if a.all:
        specs = sorted(p for p in SPECS.glob("T*.py"))
    elif a.task:
        specs = [SPECS / f"{a.task}.py"]
    else:
        ap.error("one of --self-test, --all, --task")
    failed = 0
    for path in specs:
        spec = load_spec(path)
        use = exe
        if a.mutate:
            mutation = getattr(spec, "MUTATION", None)
            if not mutation:
                print(f"SKIP {spec.TASK}: no mutation declared")
                continue
            tmp = tempfile.mkdtemp()
            use = build_port(mutated_copy(tmp, mutation), Path(tmp) / "target")
        result = run_spec(spec, a.research_root, use, a.states, a.seed)
        failed += result is False
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
