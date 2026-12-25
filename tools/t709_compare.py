#!/usr/bin/env python3
"""[designed: T709] Compare the engine's unwritten entries of `1AE2` with a run of the original, entry by entry.

    python3 tools/t709_compare.py <archaeology runs/T709/newgame-mNN-r0001.json> <engine stderr>

The engine's lines come from `ENTRIES=1` with docs/handoff/way-a-experiment.patch applied:
`E <return> <draws> <word> <slot> <chain>`. Only the match's entries (chain through `7C76`) are compared: the entries
before kick-off are the season crate's own. The draw offset is taken from the first pair.
"""
import json
import sys

original = [h for h in json.load(open(sys.argv[1]))['hits'] if any('7C76' in c for c in h['chain'])]
engine = [line.split() for line in open(sys.argv[2]) if line.startswith('E ')]
engine = [(x[1], int(x[2]), int(x[3])) for x in engine]
offset = original[0]['draw'] - engine[0][1]
print(f'entries: original {len(original)}, engine {len(engine)}; draw offset {offset}')
differing = [
    (i + 1, (a['from'], a['draw'], a['value']), (b[0], b[1] + offset, b[2]))
    for i, (a, b) in enumerate(zip(original, engine))
    if (a['from'], a['draw'], a['value']) != (b[0], b[1] + offset, b[2])
]
print(f'differing: {len(differing)}')
for entry, a, b in differing[:10]:
    print(f'entry {entry}: original {a}, engine {b}')
sys.exit(1 if differing or len(original) != len(engine) else 0)
