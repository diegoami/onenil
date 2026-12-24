"""[designed: T257] The menu's actions against the original's own routines run as machine code.

`0AB9:A0A4` (the release, with `1B55:3875`, `3673`, `6447`, `67BD`), `01EF:311D` and `32DE` (hire and sack, with `2D98`,
`2DDA`, `2E1C`, `2E68`, `06E8:01DF`), `0AB9:CBF0` (the squad screen with its keys: `C3C6`, `ABD9`, `AC52`, `66EE`, `C358`,
`B271`, with `1B55:7777`, `36B5` and `232A:0EC4`) and `0AB9:966F` (the team's tactics), `0AB9:C0A3` (the contract screen, with its keys `BD5B`, the acceptance `BEA4` and `6507`)
and `01EF:2EFA` (the staff list's order) are rebuilt from archaeology's committed
listings and run by Unicorn. Screens, strings and keys are stubbed; the questions `232A:0098`
answer the flag they are given and `06E5` yes; the overdraft `364E`, the wage `483C` and the club's rank `265B` answer the
state's values (the rules of each are checked elsewhere); the draw `232A:076D` is the generator's arithmetic. The role
table is synthetic (`diff_tables`): no original byte is read.

A payload is integers: kind (0 release, 1 staff, 2 squad visit, 3 a squad action, 4 a team tactic, 5 the staff list, 6 the contract screen, 7 the youth hire: `1B55:5E79` with its screen `5A60`, then `0AB9:95D1`,
8 the job application `0006:01D0` with `01EF:38C0`, `368A`, `23B9`, `27E1`; the squad rebuild `68EB` (T198) stubbed, 9 the watch mark `1B55:4119`, 10 the configuration box `0006:10BF`, argument the row, 11 the bid `01EF:0D49` with `0B1F` and `07CC`, the contract screen `C0A3` stubbed; `player count keys seed`, 12 the scout's walk `01EF:13BD`; `table-order*176 country count (player country)*count`, answered `count checksum`; 13 the conditions screen `01EF:1569`, argument the cell, 14 the market's list `01EF:0572`; `table-order*176 half`), the manager, his or her club, the other manager's club,
a count of patches and that many `region offset value` (the blocks of `season/src/menu/mod.rs`'s `diff`), then the
kind's arguments: `row facility`; `member own_rank their_rank window*5 seed`; nothing; `action a b` (0 exchange rows a and
b; 1 reposition, b up; 2 club position; 3 sell; 4 off the market, b the facility; 5 own tactic, b the panel's row); `row`; or `kind base`, answered `8 count checksum`; or `player step leave seed`; or `line period seed` (answered with the initials' checksum too).
The answer: the outcome, a checksum of the seven blocks and the seed.
"""
import importlib.util
import random
import sys
from pathlib import Path

import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T257"
RULE = "menu"
MUTATION = ("season/src/menu/squad.rs", ".wrapping_sub(1);\n    world.set_u8(Region::Clubs62, base + COUNT", ".wrapping_sub(2);\n    world.set_u8(Region::Clubs62, base + COUNT")

# the blocks of the port's list, with the DS cell that points at each and its length
BLOCKS = [(0xD7D2, 247), (0xD7BA, 31368), (0xD7BE, 58815), (0xD7C2, 10912), (0xDCC4, 188), (0xDCC0, 8096),
          (0xDCC8, 4004), (0xD7AA, 3921)]
SEGMENTS = [0x4000, 0x4100, 0x5000, 0x6000, 0x7000, 0x7100, 0x7400, 0x7600]
STATE, P8, P15, CLUBS, MANAGERS, CLUBS46, STAFF, INITIALS = range(8)
ROLE_TABLE, WINDOWS = 0x02DC, (1, 201, 401, 601, 801)
CODE_SEGMENTS = (0x0006, 0x01EF, 0x06E8, 0x0AB9, 0x1998, 0x1B55, 0x24BC, 0x26C9, 0x232A)
STUBS = {
    "ask": (0x232A, 0x0098, b"\xca\x06\x00"), "yes": (0x232A, 0x06E5, b"\xca\x04\x00"),
    "digits": (0x232A, 0x07C9, b"\xca\x04\x00"), "f0b53": (0x26C9, 0x0B53, b"\xca\x04\x00"),
    "f0bd2": (0x26C9, 0x0BD2, b"\xca\x04\x00"),
    "name": (0x1B55, 0x44DC, b"\xca\x02\x00"), "wage": (0x1B55, 0x483C, b"\xca\x02\x00"),
    "overdraft": (0x1B55, 0x364E, b"\xca\x02\x00"), "rank": (0x1B55, 0x265B, b"\xca\x02\x00"),
    "draw": (0x232A, 0x076D, b"\xca\x02\x00"), "wait": (0x24BC, 0x0702, b"\xca\x04\x00"),
    "message": (0x232A, 0x041B, b"\xca\x0e\x00"), "text": (0x232A, 0x052F, b"\xca\x08\x00"),
    "paint": (0x24BC, 0x034B, b"\xca\x08\x00"), "blit": (0x26C9, 0x0A12, b"\xca\x0a\x00"),
    "getkey": (0x232A, 0x099B, b"\xcb"), "list": (0x0AB9, 0xAC87, b"\xca\x06\x00"),
    "rights": (0x1B55, 0x4759, b"\xca\x02\x00"), "panel": (0x0AB9, 0x95B3, b"\xca\x02\x00"),
    "bar": (0x232A, 0x0203, b"\xca\x06\x00"), "menu": (0x232A, 0x0F8B, b"\xca\x06\x00"),
    "mouse": (0x232A, 0x0085, b"\xcb"), "rebuild": (0x1B55, 0x68EB, b"\xca\x02\x00"), "odds": (0x24BC, 0x0D1C, b"\xca\x02\x00"),
    "tactics": (0x1B55, 0x3323, b"\xca\x02\x00"),
}
RETURN, ESCAPE = 2, 1


def wage(code):
    return (min(19000, code + code * code // 7) << 1) & 0xFFFF


def patches(entries):
    return [len(entries)] + [x for entry in entries for x in entry]


def word(region, at, value):
    return [(region, at, value & 255), (region, at + 1, value >> 8 & 255)]


def long(region, at, value):
    return [(region, at + k, value >> (8 * k) & 255) for k in range(4)]


def release_state(rng):
    m, club, other = rng.choice([1, 2]), rng.randrange(1, 177), rng.randrange(1, 177)
    row = rng.choice([0, 21] + [rng.randrange(1, 21)] * 16)
    pid = rng.choice([0] + [rng.randrange(1, 3920)] * 12)
    entries = []
    for k in range(1, 21):
        entries += word(CLUBS, 62 * (club - 1) + 2 * (k - 1), pid if k == row else rng.randrange(0, 3920))
    entries.append((CLUBS, 62 * (club - 1) + 0x32, rng.choice([0, 1, 15, 20])))
    if pid:
        human1 = club if m == 1 else other
        for k, value in ((0, rng.choice([human1, human1, club, other, 0])), (5, rng.randrange(256)),
                         (7, rng.choice([0, 1, 5, 14]))):
            entries.append((P8, 8 * pid + k, value))
        entries += word(P15, 15 * pid, rng.randrange(0, 600)) + word(P15, 15 * pid + 2, rng.randrange(0, 600))
        for k, value in ((5, rng.randrange(256)), (9, rng.randrange(256)),
                         (0xC, rng.choice([0, 0, 1, 2, 5, rng.randrange(256)])), (0xD, rng.choice([0, 1, 2, 3]))):
            entries.append((P15, 15 * pid + k, value))
        entries.append((INITIALS, pid, rng.randrange(256)))
    for at in (0x1C, 0x22, 0x28):
        entries += word(CLUBS46, 46 * (club - 1) + at + 2, rng.choice([0, rng.randrange(0, 600), 65535]))
    cost = wage(entries[0][2]) * 2
    for payer in (0, 1):
        for at, value in ((0x2A, rng.choice([0, rng.randrange(400_000)])), (0x32, rng.choice([0, rng.randrange(400_000)])),
                          (0x3A, rng.choice([0, rng.randrange(400_000)])),
                          (0x52, rng.choice([rng.randrange(-3_000_000, 9_000_000), rng.randrange(-700_000, 100_000)]))):
            entries += long(MANAGERS, 0x5E * payer + at, value)
    facility = rng.choice([0, 100_000, rng.randrange(0, 9_000_000), 2_000_000 + cost])
    return [0, m, club, other, *patches(entries), row, facility]


def staff_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    role = rng.randrange(3)
    base = WINDOWS[role]
    ids = rng.sample(range(base, base + 200), 4)
    member, holder, excluded_a, excluded_b = ids
    team = rng.choice([0, club, other, other])
    previous = rng.choice([0, 0, club, other])
    entries = []
    free = set(rng.sample(range(base, base + 200), rng.choice([1, 2, 5, 30]))) - {member, holder}
    free.add(next(i for i in range(base + 100, base + 200) if i not in ids))
    for i in range(base, base + 200):
        entries.append((STAFF, 4 * i, 0 if i in free else 1 + i % 3))
        entries.append((STAFF, 4 * i + 3, role))
    entries += [(STAFF, 4 * member, team), (STAFF, 4 * member + 1, previous), (STAFF, 4 * member + 2, rng.randrange(256))]
    held = rng.choice([0, holder, holder])
    if held:
        entries += [(STAFF, 4 * held, club), (STAFF, 4 * held + 1, rng.randrange(177))]
    entries += word(CLUBS, 62 * (club - 1) + 0x28 + 2 * role, member if team == club else held)
    if team not in (0, club):
        entries += word(CLUBS, 62 * (team - 1) + 0x28 + 2 * role, member)
    entries += word(STATE, 5, rng.choice([0, excluded_a, min(free)])) + word(STATE, 7, rng.choice([0, excluded_b]))
    entries += long(MANAGERS, 0x5E * (m - 1) + 0x3A, rng.randrange(0, 5_000_000))
    own_rank, their_rank = rng.randrange(-20, 200), rng.randrange(-20, 200)
    return [1, m, club, other, *patches(entries), member, own_rank, rng.choice([their_rank, own_rank]),
            *WINDOWS, rng.randrange(65536)]


def visit_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    ids = rng.sample(range(1, 3920), 40)
    squad = [0 if rng.random() < .2 else ids[k] for k in range(20)]
    second = [0] * 20 if rng.random() < .6 else [0 if rng.random() < .7 else ids[20 + k] for k in range(20)]
    entries = []
    for k in range(20):
        entries += word(CLUBS, 62 * (club - 1) + 2 * k, squad[k]) + word(STATE, 0x28 * m + 0x30 + 2 * k, second[k])
    for i in ids:
        entries.append((P8, 8 * i + 6, rng.randrange(1, 15)))
    entries.append((CLUBS, 62 * (club - 1) + 0x32, rng.randrange(0, 21)))
    return [2, m, club, other, *patches(entries)]


def action_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    action = rng.randrange(6)
    ids = rng.sample(range(1, 3920), 20)
    squad = [0 if rng.random() < .15 else i for i in ids]
    entries = []
    for k in range(20):
        entries += word(CLUBS, 62 * (club - 1) + 2 * k, squad[k])
        i = ids[k]
        position = rng.choice([0, 1, 5, 9, 13, 14])
        entries += [(P8, 8 * i, rng.choice([club] * 8 + [0, other])), (P8, 8 * i + 1, rng.choice([15, 17, 18, 25, 33])),
                    (P8, 8 * i + 6, rng.choice([rng.randrange(15)] * 9 + [rng.randrange(256)])), (P8, 8 * i + 7, position),
                    (P15, 15 * i + 0xA, rng.randrange(256)), (P15, 15 * i + 0xC, rng.choice([0, 1, 3])),
                    (P15, 15 * i + 0xD, rng.choice([0, 1, 2, 3]))]
    entries.append((CLUBS, 62 * (club - 1) + 0x39, rng.randrange(256)))
    a, b = rng.randrange(1, 21), rng.randrange(1, 21)
    facility = rng.choice([0, 100_000, rng.randrange(0, 2_000_000)])
    funds = rng.choice([rng.randrange(-3_000_000, 3_000_000), -facility, -facility - 1])
    entries += long(MANAGERS, 0x5E * (m - 1) + 0x52, funds)
    second = {1: rng.randrange(2), 4: facility, 5: rng.randrange(1, 5)}.get(action, b)
    return [3, m, club, other, *patches(entries), action, a, second]


def team_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    entries = [(CLUBS, 62 * (club - 1) + 0x39, rng.randrange(256))]
    return [4, m, club, 0, *patches(entries), rng.randrange(1, 9)]


def list_state(rng):
    kind = rng.choice([1, 2, 3])
    base = 200 * kind
    ranks = list(range(1, 177))
    rng.shuffle(ranks)
    entries = []
    for club in range(1, 177):
        rank = ranks[club - 1]
        if rng.random() < .02:
            rank = rng.choice(ranks)
        entries.append((CLUBS, 62 * (club - 1) + 0x33, rank))
        entries += word(CLUBS, 62 * (club - 1) + 0x28 + 2 * kind, rng.choice([0, base + club, base + club]))
    for j in range(base + 1, base + 201):
        entries.append((STAFF, 4 * j, rng.choice([0, 5])))
    return [5, 1, 7, 8, *patches(entries), kind, base]


def rank(rec33, rec36):
    return 0xB1 - rec33 + 0x10 - rec36


def contract_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    pid = rng.randrange(1, 3920)
    rec33, rec36 = rng.randrange(1, 177), rng.randrange(1, 25)
    rating, chairman = rng.randrange(256), rng.randrange(1, 40)
    code = rng.choice([rng.randrange(4, 250), rng.randrange(150, 250), 4, 0x50 + rank(rec33, rec36) & 255])
    entries = [(CLUBS, 62 * (club - 1) + 0x33, rec33), (CLUBS, 62 * (club - 1) + 0x36, rec36),
               *word(CLUBS, 62 * (club - 1) + 0x30, chairman), (STAFF, 4 * chairman + 2, rating),
               (P8, 8 * pid, rng.choice([club, club, other])), (P8, 8 * pid + 1, rng.choice([17, 18, 22, 30, 36])),
               (P8, 8 * pid + 2, rng.choice([17, 25, 33, 40])), (P8, 8 * pid + 4, code),
               (P8, 8 * pid + 5, rng.choice([0, 5, 8])), (P15, 15 * pid + 9, rng.randrange(4, 250)),
               (P15, 15 * pid + 0xB, rng.randrange(256)), (P15, 15 * pid + 0xC, rng.choice([0, 5, 10, 11, 57, 58, 200])),
               (P15, 15 * pid + 0xD, rng.randrange(4))]
    entries += long(MANAGERS, 0x5E * (m - 1) + 0x52, rng.choice([rng.randrange(0, 60_000_000), rng.randrange(-500_000, 500_000)]))
    entries += long(MANAGERS, 0x5E * (m - 1) + 0x3A, rng.randrange(0, 500_000))
    return [6, m, club, other, *patches(entries), pid, rng.choice([0, 0, 1, 3, 5]), int(rng.random() < .15),
            rng.randrange(65536)]


# the port's made-up tables (season/src/menu/mod.rs, DIFF_SPANS)
SPANS = [(0xA262, 16, 3, 20, 0), (0x101C, 8, 3, 7, 1), (0x0D9A, 1, 1, 1, 4), (0x0D9B, 4, 3, 13, 1), (0x0DA6, 196, 5, 17, 3), (0x130A, 8, 3, 5, 1),
         (0x12BA, 3, 1, 3, 0), (0x129E, 42, 1, 2, 0), (0x12CE, 2, 3, 40, 20), (0x12E3, 21, 11, 200, 0),
         (0x1312, 7, 5, 30, 10), (0x12E2, 1, 1, 1, 21)]


def youth_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    ids = rng.sample(range(1, 3500), 40)
    fill = rng.choice([.3, .7, 1.0, 1.0])
    club_full, own_full = rng.random() < .1, rng.random() < .3
    entries = []
    for k in range(20):
        first = ids[k] if club_full or rng.random() < fill * .8 else 0
        second = ids[20 + k] if own_full or rng.random() < fill * .5 else 0
        entries += word(CLUBS, 62 * (club - 1) + 2 * k, first) + word(STATE, 0x28 * m + 0x30 + 2 * k, second)
    trial = rng.choice([0, .3, .9])
    for i in ids:
        entries.append((P15, 15 * i + 0xD, 3 if rng.random() < trial else 0))
    for i in rng.sample(range(0xDC1, 0xF51), rng.choice([0, 5, 60])):
        entries.append((P8, 8 * i, 9))
    chairman = rng.randrange(1, 40)
    entries += word(CLUBS, 62 * (club - 1) + 0x2E, chairman) + [(STAFF, 4 * chairman + 2, rng.randrange(1, 256))]
    entries += [(CLUBS, 62 * (club - 1) + 0x32, rng.randrange(21)), (CLUBS, 62 * (club - 1) + 0x33, rng.randrange(1, 177)),
                (CLUBS, 62 * (club - 1) + 0x37, rng.randrange(8))]
    # the game's country: 0 is the clubs' own here (every club's byte is 0), 9 makes the club one abroad
    return [7, m, club, other, *patches(entries), rng.choice([0, 0, 9]), rng.randrange(14), rng.randrange(1, 5),
            rng.randrange(65536)]


def job_state(rng):
    m = rng.choice([1, 2])
    old, other, target = rng.sample(range(1, 177), 3)
    old = rng.choice([0, old, old, old])
    target = rng.choice([target, target, target, other])
    manager, present, spare, excluded = rng.sample(range(1, 200), 4)
    # the two managers' entries stand at the game record's words +5 and +7, which the pool's draw passes over
    entries = word(STATE, 3 + 2 * m, manager) + word(STATE, 3 + 2 * (3 - m), rng.choice([0, excluded]))
    entries += [(STATE, 0, rng.randrange(1, 55)), (STATE, 0x19, rng.choice([0, target])),
                (STATE, 0x1A, rng.choice([0, target]))]
    free = set(rng.sample(range(1, 201), rng.choice([1, 3, 20]))) - {manager, present}
    free.add(spare)
    for i in range(1, 201):
        entries += [(STAFF, 4 * i, 0 if i in free else 1 + i % 3), (STAFF, 4 * i + 2, rng.randrange(256))]
    for club in {old, target} - {0}:
        base = 62 * (club - 1)
        entries += [(CLUBS, base + 0x33, rng.randrange(1, 177)), (CLUBS, base + 0x36, rng.randrange(1, 17)),
                    (CLUBS, base + 0x37, rng.randrange(8)), (CLUBS, base + 0x3A, rng.randrange(2)),
                    (8, club - 1, rng.randrange(256))]
        entries += word(CLUBS, base + 0x30, rng.randrange(1, 40))
    entries += word(CLUBS, 62 * (target - 1) + 0x28, present)
    if old:
        entries += word(CLUBS, 62 * (old - 1) + 0x28, manager)
        second = 201 + rng.randrange(100)
        entries += word(CLUBS, 62 * (old - 1) + 0x2A, rng.choice([0, second]))
        entries += [(STAFF, 4 * second + 2, rng.randrange(256)), (STAFF, 4 * manager, old)]
    ids = rng.sample(range(1, 3920), 20)
    for k, i in enumerate(ids):
        entries += word(CLUBS, 62 * (target - 1) + 2 * k, rng.choice([0, i, i]))
        entries.append((P15, 15 * i + 6, rng.randrange(256)))
    for k in rng.sample(range(188), 12):
        entries.append((MANAGERS, k, rng.randrange(256)))
    entries.append((STAFF, 4 * manager + 1, rng.choice([0, target, 9])))
    return [8, m, old, other, *patches(entries), target, int(rng.random() < .8), rng.randrange(65536)]


def watch_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    week = rng.choice([0, 3, 20, 56, 57])
    target = rng.choice([club, other] + [rng.randrange(1, 177)] * 8)
    opponent = rng.choice([0, club, other, target] + [rng.randrange(1, 177)] * 8)
    entries = [(STATE, 0, week)]
    # the calendar is the tenth block (`DS:D7CA`): the entry's byte +1 is the opponent
    entries += [(9, 174 * (target - 1) + 3 * week + 1, opponent)]
    for c in (target, opponent):
        if c:
            entries.append((CLUBS, 62 * (c - 1) + 0x3A, rng.choice([0, 1, 7])))
    return [9, m, club, other, *patches(entries), target]


def settings_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    entries = [(STATE, 0xF2 + k, rng.choice([0, 0, 1, 1, 7])) for k in range(5)]
    return [10, m, club, 0, *patches(entries), rng.randrange(1, 7)]


def bid_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other, seller, unused = rng.sample([c for c in range(1, 177) if c != club], 3)
    ids = rng.sample(range(1, 3920), 48)
    pid = ids.pop()
    chairman = rng.randrange(1, 40)
    entries = []
    for c in (club, seller):
        base = 62 * (c - 1)
        entries += [(CLUBS, base + 0x33, rng.randrange(1, 177)), (CLUBS, base + 0x36, rng.randrange(1, 17)),
                    (CLUBS, base + 0x37, rng.randrange(16)), (CLUBS, base + 0x32, rng.choice([0, 5, 12, 16, 19, 25]))]
        entries += word(CLUBS, base + 0x30, chairman)
    entries.append((STAFF, 4 * chairman + 2, rng.choice([0, 16, 17, rng.randrange(256)])))
    listed = rng.choice([0, 10, 19, 20, 20])
    second = rng.choice([0, 3, 20]) if listed == 20 else rng.choice([0, 3, 12])
    for k in range(20):
        entries += word(CLUBS, 62 * (club - 1) + 2 * k, ids[k] if k < listed else 0)
        entries += word(STATE, 0x28 * m + 0x30 + 2 * k, ids[20 + k] if k < second else 0)
    for i in ids[:listed] + ids[20:20 + second]:
        entries += [(P8, 8 * i + 1, rng.choice([17, 18] + [25] * 12)), (P15, 15 * i + 0xC, rng.choice([0] + [5] * 12))]
    entries += [(P8, 8 * pid, seller), (P8, 8 * pid + 1, rng.choice([17, 18, 22, 27, 31, 36])),
                (P8, 8 * pid + 2, rng.randrange(17, 34)), (P8, 8 * pid + 4, rng.randrange(4, 256)),
                (P8, 8 * pid + 7, rng.randrange(14)), (P15, 15 * pid + 0xD, rng.choice([0, 0, 2]))]
    entries += word(P15, 15 * pid + 2, rng.randrange(600))
    entries += long(MANAGERS, 0x5E * (m - 1) + 0x52, rng.choice([rng.randrange(-700_000, 100_000), 5_000_000, 90_000_000]))
    keys = [rng.randrange(5, 13) for _ in range(rng.randrange(8))] + rng.choice([[], [9] * 20, [11] * 30])
    return [11, m, club, other, *patches(entries), pid, len(keys), *keys, rng.randrange(65536)]


PRICES = (0, 1_000, 10_000, 50_000, 200_000, 1_000_000, 5_000_000, 10_000_000, 100_000_000, 0x10050102)


def scout_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([0] + [c for c in range(1, 177) if c != club] * 1)
    clubs = rng.sample([c for c in range(1, 177) if c not in (club, other)], 4)
    ids = rng.sample(range(1, 3920), 100)
    entries = word(CLUBS, 62 * (club - 1) + 0x2E, rng.choice([0] + [5] * 8))
    listed = ids[:80]
    for n, c in enumerate(clubs):
        entries.append((CLUBS, 62 * (c - 1) + 0x37, rng.randrange(16)))
        for k in range(20):
            entries += word(CLUBS, 62 * (c - 1) + 2 * k, rng.choice([0, listed[20 * n + k]] + [listed[20 * n + k]] * 5))
    for k in range(20):
        # the other manager's own list
        entries += word(STATE, 0x28 * (3 - m) + 0x30 + 2 * k, rng.choice([0, ids[80 + k]]))
    for i in ids:
        entries += [(P8, 8 * i, rng.choice(clubs + [club])), (P8, 8 * i + 1, rng.randrange(14, 40)),
                    (P8, 8 * i + 2, rng.randrange(17, 34)), (P8, 8 * i + 3, rng.randrange(256)),
                    (P8, 8 * i + 4, rng.randrange(4, 256)), (P8, 8 * i + 5, rng.randrange(20)),
                    (P8, 8 * i + 7, rng.randrange(14)), (P15, 15 * i + 6, rng.choice([0, 16, 17, 200])),
                    (P15, 15 * i + 7, rng.choice([0, 8, 9, 100, 200])), (P15, 15 * i + 8, rng.choice([0, 1, 1]))]
        entries += word(P15, 15 * i + 2, rng.randrange(600))
    often = rng.choice([.6, .85, 1])
    entries += [(STATE, 0x83 + 37 * m + k, int(rng.random() < often)) for k in range(37)]
    order = [club] * 176
    for c, at in zip(clubs, rng.sample(range(176), 4)):
        order[at] = c
    game = 9
    abroad = [x for i in ids for x in (i, rng.choice([9, 9, 3]))]
    return [12, m, club, other, *patches(entries), *order, game, len(ids), *abroad]


def flag_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    entries = word(CLUBS, 62 * (club - 1) + 0x2E, rng.choice([0, 5, 5, 5]))
    entries += [(STATE, 0x83 + 37 * m + k, rng.choice([0, 1])) for k in range(37)]
    return [13, m, club, 0, *patches(entries), rng.choice([c for c in range(1, 38) if c != 29])]


def market_state(rng):
    m, club = rng.choice([1, 2]), rng.randrange(1, 177)
    other = rng.choice([c for c in range(1, 177) if c != club])
    clubs = rng.sample([c for c in range(1, 177) if c not in (club, other)], 6) + [club, other]
    ids = rng.sample(range(1, 3920), 20 * len(clubs) + 40)
    entries = []
    for n, c in enumerate(clubs):
        entries.append((CLUBS, 62 * (c - 1) + 0x37, rng.choice([0, 1, 3, 5, 6, 9])))
        for k in range(20):
            entries += word(CLUBS, 62 * (c - 1) + 2 * k, rng.choice([0] + [ids[20 * n + k]] * 6))
    for k in range(40):
        entries += word(STATE, 0x58 + 2 * k, rng.choice([0, 0, ids[20 * len(clubs) + k]]))
    spread = rng.choice([2, 14, 200])
    often = rng.choice([1, 4, 30])
    for i in ids:
        entries += [(P8, 8 * i, rng.choice([club] + [other] * 4)), (P8, 8 * i + 1, rng.choice([16, 17, 18, 25, 30])),
                    (P8, 8 * i + 7, rng.randrange(spread)), (P15, 15 * i + 0xD, rng.choice([2] + [0] * often)),
                    (P15, 15 * i + 0xC, rng.choice([0] + [9] * often))]
    order = [0] * 176
    for c, at in zip(clubs, rng.sample(range(176), len(clubs))):
        order[at] = c
    # the other places hold a listed club of no squad, so that no place names club 0
    empty = next(c for c in range(1, 177) if c not in clubs)
    order = [c or empty for c in order]
    return [14, m, club, other, *patches(entries), *order, rng.randrange(2)]


# the code segments whose routines are called near: a near return keeps the segment, so each needs a trap of its own
NEAR_SEGMENTS = (0x0006, 0x01EF, 0x0AB9)


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset): the far one the harness pushes (`F000:0`) and one in
    each segment it calls near; `tools/test_diff_traps.py` checks them against the listing."""
    return [traps.far(root), *((seg, traps.near(root, seg)) for seg in NEAR_SEGMENTS)]


def states(n, seed):
    rng = random.Random(seed)
    makers = (release_state, staff_state, visit_state, action_state, action_state, action_state, team_state, list_state, contract_state, contract_state,
              youth_state, youth_state, job_state, job_state, watch_state, settings_state, bid_state, bid_state, scout_state, flag_state, market_state)
    return [" ".join(map(str, makers[i % len(makers)](rng))) for i in range(n)]


def fnv(data):
    h = 0x811C9DC5
    for b in data:
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


class Machine:
    def __init__(self, research_root, extra=None):
        import unicorn
        from unicorn import x86_const as x86

        sys.dont_write_bytecode = True
        root = Path(research_root)
        spec = importlib.util.spec_from_file_location("arch_t256_t257", root / "runs/T256/oracle.py")
        t256 = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(t256)
        self.x86, self.ds, self.ss = x86, t256.DS_SEG, t256.SS_SEG
        self.near = {seg: traps.near(root, seg) for seg in NEAR_SEGMENTS}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for seg in CODE_SEGMENTS:
            parts = sorted(p.name for p in (root / "static/1-0-exe/code").glob(f"seg_{seg:04X}_*.asm"))
            runs = sorted(t256.listing_bytes(seg, parts).items())
            start = 0
            for i in range(1, len(runs) + 1):
                if i == len(runs) or runs[i][0] != runs[i - 1][0] + 1:
                    uc.mem_write(runs[start][0], bytes(b for _, b in runs[start:i]))
                    start = i
        self.stubs = {}
        for name, (seg, offset, code) in {**STUBS, **(extra or {})}.items():
            uc.mem_write(seg * 16 + offset, code)
            self.stubs[seg * 16 + offset] = name
        uc.mem_write(0xF0000, b"\xf4")
        for address in self.stubs:
            uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=address, end=address)
        self.uc = uc

    def _argument(self, k):
        sp = self.uc.reg_read(self.x86.UC_X86_REG_SP)
        return int.from_bytes(self.uc.mem_read(self.ss * 16 + sp + 4 + 2 * k, 2), "little")

    def _answer(self, value):
        self.uc.reg_write(self.x86.UC_X86_REG_AX, value & 0xFFFF)
        self.uc.reg_write(self.x86.UC_X86_REG_DX, (value >> 16) & 0xFFFF)

    def _hook(self, uc, address, size, user):
        name = self.stubs[address]
        if name == "contract":
            # `C0A3(player, bid)`: the call is noted and refused
            self.signed = self._argument(0) | self._argument(1) << 16
            self._answer(0)
        elif name == "ask":
            # the flag was pushed before the message's far pointer
            flag = self._argument(2) & 0xFF
            self.asked.append(flag)
            self._answer(flag)
        elif name == "yes":
            self._answer(self.yes)
        elif name == "wage":
            self._answer(wage(self._argument(0) & 0xFF))
        elif name == "overdraft":
            self._answer(self.facility)
        elif name == "rank" and self.ranks is None:
            # `265B` from the club's record itself (the job's move asks it through `357B`)
            base = SEGMENTS[CLUBS] * 16 + 62 * ((self._argument(0) & 0xFF) - 1)
            record = bytes(uc.mem_read(base, 62))
            first = int.from_bytes(record[:2], "little")
            place = record[0x36] or uc.mem_read(SEGMENTS[P8] * 16 + 8 * first + 5, 1)[0]
            self._answer(rank(record[0x33], place) & 0xFFFF)
        elif name == "rank":
            self._answer(self.ranks[0] if self._argument(0) & 0xFF == self.club else self.ranks[1])
        elif name == "draw":
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            self._answer(((self.seed * self._argument(0)) >> 16) + 1)
        elif name == "odds":
            # `random(n) = 1`
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            self._answer(int(((self.seed * self._argument(0)) >> 16) + 1 == 1))
        elif name == "rights":
            self._answer(0)
        elif name == "getkey":
            key, cursor = self.keys.pop(0) if self.keys else (ESCAPE, None)
            uc.mem_write(self.ds * 16 + 0xDE88, bytes([key]))
            if cursor is not None:
                uc.mem_write(self.ds * 16 + 0x037E, bytes([cursor]))
        elif name == "menu":
            # `0F8B(selection, count)`: the count is on top, then the selection's far pointer
            item, key = self.menu.pop(0) if self.menu else (1, ESCAPE)
            uc.mem_write(self._argument(2) * 16 + self._argument(1), bytes([item]))
            uc.mem_write(self.ds * 16 + 0xDE88, bytes([key]))

    def call(self, segment, offset, words, far):
        uc, x86 = self.uc, self.x86
        sp = 0xFF00
        for value in [*words, *([0xF000, 0] if far else [self.near[segment]])]:
            sp -= 2
            uc.mem_write(self.ss * 16 + sp, (value & 0xFFFF).to_bytes(2, "little"))
        # nothing of the state before carries over: the flags (the string direction) and the free registers
        for register in (x86.UC_X86_REG_AX, x86.UC_X86_REG_BX, x86.UC_X86_REG_CX, x86.UC_X86_REG_DX,
                         x86.UC_X86_REG_SI, x86.UC_X86_REG_DI):
            uc.reg_write(register, 0)
        uc.reg_write(x86.UC_X86_REG_EFLAGS, 2)
        for register, value in ((x86.UC_X86_REG_SS, self.ss), (x86.UC_X86_REG_SP, sp), (x86.UC_X86_REG_DS, self.ds),
                                (x86.UC_X86_REG_ES, self.ds), (x86.UC_X86_REG_CS, segment),
                                (x86.UC_X86_REG_BP, 0x1000)):
            uc.reg_write(register, value)
        # a near call returns to its segment's trap
        stop = 0xF0000 if far else segment * 16 + self.near[segment]
        uc.emu_start(segment * 16 + offset, stop, count=5_000_000)

    def run(self, v):
        kind, m, club, other, count = v[:5]
        entries, rest = v[5:5 + 3 * count], v[5 + 3 * count:]
        uc, ds = self.uc, self.ds * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(self.ss * 16, bytes(0x10000))
        # the screen buffers `DS:DD58` and `DS:DD5C`: scratch memory, never the code at address 0
        for cell, segment in ((0xDD58, 0x8000), (0xDD5C, 0x8200)):
            uc.mem_write(segment * 16, bytes(0x2000))
            uc.mem_write(ds + cell, (0).to_bytes(2, "little") + segment.to_bytes(2, "little"))
        uc.mem_write(0x84000, bytes(30624))
        uc.mem_write(ds + 0xD7CA, (0).to_bytes(2, "little") + (0x8400).to_bytes(2, "little"))
        for (cell, size), segment in zip(BLOCKS, SEGMENTS):
            uc.mem_write(segment * 16, bytes(size))
            uc.mem_write(ds + cell, (0).to_bytes(2, "little") + segment.to_bytes(2, "little"))
        for i in range(0, len(entries), 3):
            region, at, value = entries[i:i + 3]
            # the ninth block, `DS:D936`, stands in the data segment itself
            where = ds + 0xD936 + at if region == 8 else 0x84000 + at if region == 9 else SEGMENTS[region] * 16 + at
            uc.mem_write(where, bytes([value]))
        state = SEGMENTS[STATE] * 16
        uc.mem_write(state + 3, bytes([2, m]))
        uc.mem_write(ds + 0xDCB9 + m, bytes([club]))
        uc.mem_write(ds + 0xDCB9 + 3 - m, bytes([other]))
        uc.mem_write(ds + ROLE_TABLE, bytes((7 * r + 3) & 255 for r in range(256)))
        self.asked, self.seed, self.club, self.facility, self.ranks = [], 0, club, 0, (0, 0)
        self.yes = 1
        self.keys, self.menu = [], []
        uc.mem_write(ds + 0x037E, b"\x01")
        clubs = SEGMENTS[CLUBS]
        if kind == 0:
            row, self.facility = rest
            at = 62 * (club - 1) + 2 * (row - 1)
            who = int.from_bytes(uc.mem_read(clubs * 16 + at, 2), "little") if 1 <= row <= 20 else 0
            if who == 0:
                outcome = 0
            else:
                self.call(0x0AB9, 0xA0A4, [clubs, 62 * (club - 1), row], far=False)
                if uc.mem_read(clubs * 16 + at, 2) == b"\0\0":
                    outcome = 3
                else:
                    outcome = 1 if self.asked[0] else 2
        elif kind == 1:
            member, own, theirs, *windows, seed = rest
            self.ranks, self.seed = (own, theirs), seed
            for k, start in enumerate(windows):
                uc.mem_write(ds + 0x0272 + 2 * k, start.to_bytes(2, "little"))
            if uc.mem_read(SEGMENTS[STAFF] * 16 + 4 * member, 1)[0] == club:
                self.call(0x01EF, 0x32DE, [member, 0], far=False)
                outcome = 4
            else:
                self.call(0x01EF, 0x311D, [member, 0], far=False)
                outcome = 1 if self.asked and self.asked[0] else 3
        elif kind == 2:
            self.call(0x0AB9, 0xCBF0, [1], far=True)
            outcome = 5
        elif kind == 3:
            action, a, b = rest
            letter = {1: "r" if b else "R", 2: "C", 3: "S", 4: "U", 5: "T"}.get(action)
            if action == 0:
                self.keys = [(RETURN, a), (RETURN, b)]
            else:
                self.keys = [(ord(letter), a)]
            if action == 4:
                self.facility = b
            if action == 5:
                self.menu = [(b, RETURN), (b, ESCAPE)]
            self.keys += [(ESCAPE, None), (ESCAPE, None)]
            self.call(0x0AB9, 0xCBF0, [1], far=True)
            outcome = 6
        elif kind == 9:
            self.call(0x1B55, 0x4119, [rest[0]], far=True)
            marks = fnv(bytes(uc.mem_read(SEGMENTS[CLUBS] * 16, 10912)))
            return f"{marks}"
        elif kind == 10:
            # Return on the row, then Escape (the row 6's Return ends the box itself)
            self.menu = [(rest[0], RETURN), (rest[0], ESCAPE)]
            self.call(0x0006, 0x10BF, [], far=False)
            return f"{fnv(bytes(uc.mem_read(SEGMENTS[STATE] * 16, 247)))}"
        elif kind == 11:
            pid, n = rest[:2]
            keys, self.seed = rest[2:2 + n], rest[2 + n]
            self.ranks, self.signed = None, None
            for at, length, step, modulus, plus in SPANS:
                uc.mem_write(ds + at, bytes(((i * step + i // 7) % modulus + plus) & 255 for i in range(length)))
            for code in range(257):
                uc.mem_write(ds + 0x9828 + 2 * code, min(19000, code + code * code // 7).to_bytes(2, "little"))
            uc.mem_write(ds + 0x1274, bytes(((level * 5) % 11 - 5) & 255 for level in range(16)))
            uc.mem_write(ds + 0x1284, bytes([27, 30]))
            for key, amount in zip(range(5, 13), (7, -7, 700, -700, 7000, -7000, 70_000, -70_000)):
                uc.mem_write(ds + 0xEC + 4 * key, (amount & 0xFFFFFFFF).to_bytes(4, "little"))
            record = bytes(uc.mem_read(clubs * 16 + 62 * (club - 1), 62))
            chairman = int.from_bytes(record[0x30:0x32], "little")
            total = uc.mem_read(SEGMENTS[STAFF] * 16 + 4 * chairman + 2, 1)[0] + rank(record[0x33], record[0x36])
            self.facility = (total // 2 if total >= 0 else -(-total // 2)) * 20000
            self.keys = [(k, None) for k in keys] + [(RETURN, None), (ESCAPE, None), (ESCAPE, None)]
            self.call(0x01EF, 0x0D49, [pid], far=False)
            # the gates ask `0098` once (the chairman) or twice (the player too), `3875` a third time
            if self.asked and self.asked[-1] and len(self.asked) <= 2:
                return f"{41 if len(self.asked) == 1 else 42} {rest[2 + n]}"
            if not self.asked:
                return f"40 {rest[2 + n]}"
            if self.signed is not None:
                return f"3 {self.signed} {self.seed}"
            # refused by the chairman (`3875` asks) or by the club
            return f"{1 if len(self.asked) > 2 and self.asked[2] else 2} {self.seed}"
        elif kind == 14:
            order, half = rest[:176], rest[176]
            uc.mem_write(ds + 0xD7D6, bytes(order))
            self.call(0x01EF, 0x0572, [half], far=False)
            count = int.from_bytes(uc.mem_read(ds + 0xD686, 2), "little")
            return f"{count} {fnv(bytes(uc.mem_read(ds + 0xD1DC, 2 * count)))}"
        elif kind in (12, 13):
            uc.mem_write(ds + 0x1E4, bytes([18, 21, 24, 27, 30, 33, 255, 0]))
            uc.mem_write(ds + 0x1EC, b"".join(v.to_bytes(4, "little") for v in PRICES))
            uc.mem_write(ds + 0xA338, bytes([2, 0xFE]))
            if kind == 13:
                cell = rest[0]
                # key 7 steps the cursor by one (`DS:014B`, made up) from the DONE cell to the cell
                uc.mem_write(ds + 0x14B, bytes(c % 37 + 1 for c in range(38)))
                self.keys = [(7, None)] * ((cell - 29) % 37) + [(RETURN, None), (ESCAPE, None)]
                self.call(0x01EF, 0x1569, [], far=True)
                return f"{fnv(bytes(uc.mem_read(SEGMENTS[STATE] * 16, 247)))}"
            order, (game, n), abroad = rest[:176], rest[176:178], rest[178:]
            uc.mem_write(ds + 0xD7D6, bytes(order))
            uc.mem_write(ds + 0xDCD8, bytes([game]))
            uc.mem_write(ds + 0xD7AE, (0).to_bytes(2, "little") + (0x7D00).to_bytes(2, "little"))
            uc.mem_write(0x7D000, bytes(3921))
            for i in range(0, 2 * n, 2):
                uc.mem_write(0x7D000 + abroad[i], bytes([abroad[i + 1]]))
            uc.mem_write(ds + 0x1274, bytes(((level * 5) % 11 - 5) & 255 for level in range(16)))
            uc.mem_write(ds + 0x1284, bytes([27, 30]))
            for code in range(257):
                uc.mem_write(ds + 0x9828 + 2 * code, min(19000, code + code * code // 7).to_bytes(2, "little"))
            # the walk's frame is its caller's: the own club at `[bp - 4]`
            uc.mem_write(self.ss * 16 + 0x2000 - 4, club.to_bytes(2, "little"))
            uc.mem_write(ds + 0xD686, b"\0\0")
            if int.from_bytes(uc.mem_read(clubs * 16 + 62 * (club - 1) + 0x2E, 2), "little"):
                self.call(0x01EF, 0x13BD, [0x2000], far=False)
            count = int.from_bytes(uc.mem_read(ds + 0xD686, 2), "little")
            return f"{count} {fnv(bytes(uc.mem_read(ds + 0xD1DC, 2 * count)))}"
        elif kind == 8:
            target, self.yes, self.seed = rest
            self.ranks = None
            for at, length, step, modulus, plus in SPANS:
                uc.mem_write(ds + at, bytes(((i * step + i // 7) % modulus + plus) & 255 for i in range(length)))
            for k, start in enumerate((1, 201, 401, 601, 801)):
                uc.mem_write(ds + 0x0272 + 2 * k, start.to_bytes(2, "little"))
            for cell, segment in ((0xDCCC, 0x7900), (0xDCD0, 0x7A00), (0xDCD4, 0x7B00), (0xD7B2, 0x7C00)):
                uc.mem_write(segment * 16, bytes(0x2000))
                uc.mem_write(ds + cell, (0).to_bytes(2, "little") + segment.to_bytes(2, "little"))
            self.call(0x0006, 0x01D0, [target], far=False)
            taken = uc.reg_read(self.x86.UC_X86_REG_AX) & 0xFF
            outcome = 30 if self.asked and self.asked[0] else 32 if taken else 31
            sums = [fnv(bytes(uc.mem_read(segment * 16, size))) for (_, size), segment in zip(BLOCKS, SEGMENTS)]
            sums.append(fnv(bytes(uc.mem_read(ds + 0xD936, 176))))
            clubs_now = [uc.mem_read(ds + 0xDCBA + k, 1)[0] for k in range(2)]
            return " ".join(map(str, [outcome, *sums, *clubs_now, self.seed]))
        elif kind == 7:
            game, line, period, self.seed = rest
            uc.mem_write(ds + 0xDCD8, bytes([game]))
            uc.mem_write(ds + 0xD7AE, (0).to_bytes(2, "little") + (0x7D00).to_bytes(2, "little"))
            uc.mem_write(0x7D000, bytes(3921))
            for at, length, step, modulus, plus in SPANS:
                uc.mem_write(ds + at, bytes(((i * step + i // 7) % modulus + plus) & 255 for i in range(length)))
            # every club's country is 0
            uc.mem_write(ds + 0xD7B6, (0).to_bytes(2, "little") + (0x7800).to_bytes(2, "little"))
            uc.mem_write(0x78000, bytes(256))
            uc.mem_write(ds + 0x12E0, bytes([line + 1]))
            uc.mem_write(ds + 0xD684, b"\0\0")
            self.keys = [(RETURN, None)]
            self.call(0x1B55, 0x5E79, [m, club], far=True)
            if int.from_bytes(uc.mem_read(ds + 0xD684, 2), "little"):
                # the trial period's screen (`CBF0` calls it when a player was made)
                self.menu = [(period, RETURN)]
                self.call(0x0AB9, 0x95D1, [], far=False)
                outcome = 23
            elif not self.asked:
                outcome = 21
            else:
                outcome = 22 if self.asked[0] else 20
            sums = [fnv(bytes(uc.mem_read(segment * 16, size))) for (_, size), segment in zip(BLOCKS, SEGMENTS)]
            return " ".join(map(str, [outcome, *sums, self.seed, fnv(bytes(uc.mem_read(0x7D000, 3921)))]))
        elif kind == 6:
            pid, step, leave, self.seed = rest
            for code in range(256):
                uc.mem_write(ds + 0x9828 + 2 * code, min(19000, code + code * code // 7).to_bytes(2, "little"))
            record = bytes(uc.mem_read(clubs * 16 + 62 * (club - 1), 62))
            own = rank(record[0x33], record[0x36])
            chairman = int.from_bytes(record[0x30:0x32], "little")
            rating = uc.mem_read(SEGMENTS[STAFF] * 16 + 4 * chairman + 2, 1)[0]
            total = rating + own
            self.facility = (total // 2 if total >= 0 else -(-total // 2)) * 20000
            self.ranks = (own, own)
            offer = [(RETURN, None)] * 5
            rounds = [[(RETURN, None), *[(5, None)] * step, *offer[1:]], offer, offer, offer, offer]
            self.keys = [(ESCAPE, None)] if leave else [key for r in rounds for key in r]
            age = uc.mem_read(SEGMENTS[P8] * 16 + 8 * pid + 1, 1)[0]
            before = bytes(uc.mem_read(SEGMENTS[P15] * 16 + 15 * pid, 15))
            self.asked = []
            self.call(0x0AB9, 0xC0A3, [pid, 0, 0], far=True)
            if age < 18:
                outcome = 9
            else:
                accepted = uc.reg_read(self.x86.UC_X86_REG_AX) & 0xFF
                outcome = 10 if accepted else 11
                del before
        elif kind == 5:
            member_kind, base = rest
            uc.mem_write(ds + 0x027F, bytes([member_kind]))
            uc.mem_write(ds + 0x027E + 2 * member_kind, base.to_bytes(2, "little"))
            self.call(0x01EF, 0x2EFA, [0], far=False)
            count = int.from_bytes(uc.mem_read(ds + 0xD686, 2), "little")
            # the words are numbered from 1 (`453D`): the first stands at DS:D1DC
            return f"8 {count} {fnv(bytes(uc.mem_read(ds + 0xD1DC, 2 * count)))}"
        else:
            self.menu = [(rest[0], RETURN), (rest[0], ESCAPE)]
            self.call(0x0AB9, 0x966F, [club], far=True)
            outcome = 7
        sums = [fnv(bytes(uc.mem_read(segment * 16, size))) for (_, size), segment in zip(BLOCKS[:7], SEGMENTS)]
        return " ".join(map(str, [outcome, *sums, self.seed]))


def oracle(research_root, payloads):
    # the bid runs with the contract screen stubbed (the screen itself is kind 6), the others with it listed
    machines = {False: Machine(research_root), True: Machine(research_root, {"contract": (0x0AB9, 0xC0A3, b"\xca\x06\x00")})}
    return [machines[p.split()[0] == "11"].run([int(x) for x in p.split()]) for p in payloads]
