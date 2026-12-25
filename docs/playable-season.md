# The next product milestone: a playable season

[designed: proposal, 2026-12-19, a planning session; the owner answered O1-O6 the same day
(last section), and the gates below include those answers] After the
[first playable](first-playable.md) (one watched match) and the world loader (T164/T165), the
next product target is **one season of One-Nil 96 played natively from the player's own save**:
the weekly loop (fixtures, results, tables, injuries and form, transfers and contracts,
finances, cups) and the season's end, each step the original's general rule (CLAUDE.md rule 16),
checked against runs of the original. This page sets its gates, the dependency graph and the
task list T166-T212. Milestone issue: [#303](https://github.com/diegoami/onenil/issues/303); one issue per task.

## Where onenil stands (2026-12-19, `main` at `c202e1ae`)

**Status, 2026-12-25** (the table below is the plan's starting point): every lane F page is built and compared with the
original; `F5`'s print is not built. Open for Gate F: T204's acceptance.

**Without the player's files.** The game reads the player's own `1-0.EXE` and `1-0.PAL` (rule 17). Without `1-0.EXE` the
window shows its own panels over a loaded game, refuses a week ("The week needs your 1-0.EXE, which was not found;
nothing changed.") and starts no new game. With it but without `1-0.PAL` beside it the original's screens are not drawn:
the window keeps its own panels and the week asks nothing, each question declined as an unasked week declines it.

| Area | What exists | Archaeology findings consumed |
| --- | --- | --- |
| Match engine (`engine/`) | The quick (Watch off) path and the watched path, from **captured** preparation images (T60/T66 friendly, T100 league; four watched sessions, T45/T46/T124) | F02-F41 (contests, ratings, step tail, events, substitutions, scenes, caches, watched actions), F124 |
| Campaign (`campaign/`) | The T65 Blackburn seed and its witnessed edits; witnessed weeks only (`sevilla_week.rs`, `league_campaign.rs`, `purchase.rs`, `staff.rs`, the cup week); `league_table.rs`, `statistics.rs` (F41, F147, F153, F158); `world.rs`: every club and player of a 96 save, read-only (T164/T165) | F41, F125-F133, F146-F159 |
| Desktop (`desktop/faithful/`) | The faithful prototype: main menu, Players, preparation, pitch, result, history, market, staff, other teams, statistics; world-backed read-only screens (T165) | through the campaign |

[confirmed: `grep -rhoE 'F[0-9]{2,3}'` over onenil's code and docs] onenil cites nothing after
**F159**. [confirmed: T165's task file] a world session refuses match and week play. Every week the
campaign plays today is a witnessed record, not a rule.

Archaeology has meanwhile read, at `0b8565b1b31432bd286cd6d908b0e7c960b02b8e` (T160-T295,
F160-F290; F282, F286 and F293 on unmerged branches):

- **The week oracle** (F160, F163, F166-F168): the original's weeks from any 96 save under the
  Unicorn harness; [confirmed: `runs/T167/watch-r0001.jsonl`] with Watch match off the shipped
  save plays weeks 1-4 **byte for byte** to the human's target; [confirmed: `runs/T168/chain-r0001.jsonl`]
  fifteen pairs whose oracle week images cover weeks 1-57 and 0.
- **The season's rules** (F161-F162, F169-F209, F221-F223, F240, F247-F248): substitutions,
  international duty, the season end (ageing, retirement, ratings, levels, promotion and
  relegation, calendar, cups, history), the squads (fitness, form, the computer's eleven), the
  computer market and contracts, the statement and every income row, the human's contracts,
  transfers and log, the awards and the staff exchange.
- **The screens** (F210-F220, F224-F259): every season screen's layout and keys.
- **The match engines' routines run as machine code** (F260-F293): the watched engine's
  remaining cluster, still with 151 uncited match routines (`static/1-0-exe/week.md`).

**Every archaeology finding is `proposed`** (none accepted under its rule 10). [designed: owner,
2026-12-19, O4] onenil goes on porting proposed findings; the differential checks and the oracle's
byte-for-byte weeks are the independent check, and acceptance in archaeology can follow.

## The method: the original's week is the acceptance test

[derived: F08, F160] A week is a function of the game state, and the whole week is one RNG
stream: a missing draw anywhere shifts everything after it. So the season is built in the
original's own order (`01EF:4D08`, archaeology `static/1-0-exe/week.md`) and checked three ways:

1. **The rule** — each port has a Rust test that fails before (the step is a stub) and passes
   after, and a differential against archaeology's own rule: the `runs/T<nn>/check.py` or
   `model.py` functions, or the routine run from the committed listing bytes under Unicorn
   (archaeology `docs/handover.md`), on seeded states. Runs in CI, no original bytes.
2. **The draws** — with `ONENIL_ORIGINALS`, `tools/compare_week.py` (T168) runs the original's
   week through archaeology's oracle and the native week side by side and reports the first
   divergence: draw index, site, owning task, block. A port passes when no draw or written field
   of its routines differs before that point (`--owner T<nn>`).
3. **The image** — each gate ends when whole week images equal the oracle's digests in
   archaeology's T167/T168 records. Records hold digests and counts only (rule 14).

[designed: owner, 2026-12-19, O2, O5, O6] The milestone plays **with Watch match off and on**
(off: the shown match takes the quick path, F07, F167; on: the watched engine from any state,
Gate G), with **one human manager** (two-manager paths refuse with a stated reason), from the
player's save **and from a new game** (Gate N). Gates B-E are reached with Watch off first,
because their oracle records are Watch-off weeks.

## The gates

| Gate | Exit evidence (end to end) | Tasks |
| --- | --- | --- |
| **A. The week runs on the world** | `advance` runs on the guest image of any 96 save and stops at a named `Unported` step; a save round-trips byte for byte; the oracle bridge reproduces T167's four digests | T166, T167, T169, T168 |
| **B. The first four weeks** | From the shipped `SAVE1.1-0`, Watch off: the native weeks 1-4 equal T167's images `c453de8d…`, `f087121f…`, `cff8e924…`, `8d326ad4…` and draw counts 23,006 / 22,554 / 22,643 / 22,695 | T170-T182 |
| **C. The first league weeks** | Weeks 5 and 6-9 (league rounds, League Cup round 1, the week-6 call-up) equal T168's oracle images | T183-T187 |
| **D. The whole season** | Weeks 10-56 (European rounds and groups, awards, staff exchange, the human's contracts and transfers) equal archaeology's week records (T619; T193 as amended 2026-12-22) | T188-T193 |
| **E. The season's end** | Weeks 57 and 0 equal T168's post-league30 row; season two's weeks 1-4 play without `Unported` | T194-T198 |
| **G. Watch match on** | The shipped save's weeks 1-4 with Watch on equal T160's images `f3aa2e4f…`, `c0c3a6a3…`, `cc464890…`, `7cc8b1ba…` (176,134 / 187,221 / 183,207 / 188,948 draws); archaeology's recorded watched weeks equal native in draws and image: T478's weeks 1-9, T494's six saves, T638's weeks 24, 37 and 41 (T210 as amended 2026-12-23) | T205, T207, the ports T205 lists (T213, T216, …), T210 |
| **N. A new game** | A new game from `ENGL-95.DAT` with declared answers equals the original's week-0 image, and its weeks 1-4 equal the original's | T206, T209, T212 |
| **F. The playable shell** | In the faithful prototype: scripted sessions play the season from the shipped save with Watch off and on, and a new game to week 4, with world-backed week, cup, decision and new-game screens; F7 writes the player's `.1-0` byte for byte; save and reload mid-season reach the same week-58 image; the owner-run milestone review | T199-T204, T209 |

Only Gate F is called "a playable season"; the others are engine-ready steps, as gate 3 of the
first playable was. G and N can start once their dependencies merge, in parallel with C-E.

## The dependency graph

```mermaid
graph LR
  T166[T166 guest image] --> T167[T167 RNG] --> T169[T169 week pipeline] --> T168[T168 oracle bridge]
  T169 --> T170[T170 matchday] --> T171[T171 headless] --> T184[T184 league tail]
  T169 --> T172[T172 computer XI] --> T173[T173 preparation] --> T174[T174 human quick match] --> T175[T175 squad pass]
  T170 --> T174
  T169 --> T176[T176 statement] --> T177[T177 match income]
  T169 --> T178[T178 computer contracts] --> T179[T179 computer market]
  T167 --> T180[T180 new players] --> T179
  T169 --> T181[T181 manager checks]
  T175 & T177 & T179 & T181 & T171 --> T182{{T182 Gate B}}
  T169 --> T183[T183 league round] ; T169 --> T185[T185 eligibility, duty]
  T171 --> T186[T186 domestic cups]
  T182 & T183 & T184 & T185 & T186 --> T187{{T187 Gate C}}
  T171 --> T188[T188 European ties] --> T189[T189 European groups]
  T169 --> T190[T190 awards, exchange]
  T178 --> T191[T191 human contracts] ; T180 --> T192[T192 human transfers]
  T187 & T189 & T190 & T191 & T192 --> T193{{T193 Gate D}}
  T180 --> T194[T194 season-end players] ; T183 --> T195[T195 season-end clubs] --> T197[T197 history, saves]
  T186 & T188 --> T196[T196 new season head]
  T193 & T194 & T196 & T197 --> T198{{T198 Gate E}}
  T182 --> T199[T199 world plays in window] --> T200[T200 week screens] --> T201[T201 cup screens]
  T185 & T191 & T192 --> T202[T202 decisions] ; T197 & T199 --> T203[T203 season end in window]
  T198 & T201 & T202 & T203 --> T204{{T204 Gate F}}
  T205[T205 watched coverage] --> T207[T207 watched native] --> T210{{T210 Gate G}}
  T174 --> T207
  T173 --> T207 ; T198 --> T210
  T166 & T180 & T196 --> T206[T206 new game world] --> T209[T209 new-game prompts]
  T199 --> T209 ; T182 --> T212{{T212 Gate N}} ; T206 --> T212 ; T209 --> T204
  T210 & T212 --> T204
  T207 --> T249[T249 watched match as output] --> T250[T250 watch in window] --> T253[T253 act in window] --> T204
  T200 --> T250 ; T249 & T210 --> T252[T252 keys in a match] --> T253 ; T202 --> T253
  T254[T254 stadium work] --> T257[T257 menu actions] --> T260[T260 manager's screens] --> T204
```

## The tasks

Sizes: **S** about an hour; **M** one to two hours, split at freeze if it grows; **L** split before
it starts. Each task file is in [tasks/](tasks/README.md); each keeps its notes in its own
`docs/season/T<nn>.md` (not in `campaign-state.md`, so parallel tasks do not conflict).

| Task | Gate | Lane | Size | After | Rests on (archaeology) | Thin (see A1-A8) |
| --- | --- | --- | --- | --- | --- | --- |
| [T166](tasks/T166.md) guest image, byte-exact writer | A | main | M | T165 | F03, F05, F156, F160 §1 | |
| [T167](tasks/T167.md) game RNG and trace | A | main | S | T166 | F02, F175, F06 | |
| [T169](tasks/T169.md) week pipeline, `season/` crate | A | main | M | T166, T167 | week.md, F252, F158 | |
| [T168](tasks/T168.md) oracle bridge, rule differential | A | main | M | T169 | F160, F167, F168 | |
| [T237](tasks/T237.md) the player's `1-0.EXE` at runtime (added 2026-12-19) | A | main | M | T168 | F01, F02 | |
| [T240](tasks/T240.md) the machine after boot and load (added 2026-12-19) | A | main | L | T237 | F160 §1 | boot writes |
| [T170](tasks/T170.md) matchday passes | B | M | M | T169, T168 | week.md, F158, F196 | |
| [T171](tasks/T171.md) computer fixtures (E8F3) | B | M | M | T170 | F196, F07, F11 | `022B` |
| [T172](tasks/T172.md) computer eleven | B | M | M | T169 | F200, F178, F170 | `9EF3`, `53FB` |
| [T173](tasks/T173.md) match preparation (E5EF) | B | M | M | T172 | F161, F09, F15, F07, F21 | |
| [T174](tasks/T174.md) human quick match, result | B | M | M | T173, T170 | F07, F10-F23, F161 | |
| [T175](tasks/T175.md) squad pass, human squads | B | M | M | T174 | F195, F194 | `ED56` |
| [T176](tasks/T176.md) weekly statement | B | E | M | T169 | F129, F201, F203, F204 | |
| [T177](tasks/T177.md) match income | B | E | M | T176 | F202, F205, F206 | `D936` |
| [T178](tasks/T178.md) computer contracts, list | B | E | M | T169 | F193 | mark clearing |
| [T180](tasks/T180.md) new and replacement players | B | E | M | T167 | F130, F187-F189 | age source |
| [T179](tasks/T179.md) computer market | B | E | M | T178, T180 | F190, F191, F192 | `D686` |
| [T181](tasks/T181.md) debt, board, job offers | B | E | S | T169 | F204, F208, F255, F271, F280 | **A1, A2, A3** |
| [T182](tasks/T182.md) **Gate B** weeks 1-4 | B | main | M | T170-T181 | F167 | |
| [T183](tasks/T183.md) league round end | C | S | M | T169 | F41, F147, F153, F155, F158, F159 | |
| [T184](tasks/T184.md) league tail, staff ratings | C | M | M | T171 | F199, F223 | **A4** |
| [T185](tasks/T185.md) eligibility, international duty | C | S | M | T169 | F160 §3, F162, F163 | |
| [T186](tasks/T186.md) domestic cups | C | M | M | T171 | F186, F196, F206 | **A6** |
| [T187](tasks/T187.md) **Gate C** weeks 5-9 | C | main | M | T182-T186 | F168 | |
| [T188](tasks/T188.md) European ties and rounds | D | S | M | T171 | F197, F198 | `DCAE` order |
| [T189](tasks/T189.md) European groups and final | D | S | S | T188 | F198, F217, F259 | **A5** |
| [T190](tasks/T190.md) manager of the month, staff exchange | D | E | M | T169 | F221, F222 | |
| [T191](tasks/T191.md) human contracts | D | E | M | T178 | F207 | `0000` mark 2 |
| [T192](tasks/T192.md) human transfers and log | D | E | M | T180 | F208, F209, F125, F126 | **A7** |
| [T193](tasks/T193.md) **Gate D** weeks 10-56 | D | main | L | T187-T192 | F168 | |
| [T194](tasks/T194.md) season-end players | E | M | M | T180 | F169-F172, F176, F177 | |
| [T195](tasks/T195.md) season-end clubs | E | S | M | T183 | F173, F174, F179, F180, F185, F191 | **A6** |
| [T196](tasks/T196.md) new season head | E | S | M | T186, T188 | F181, F184, F186 | `3F0F` order |
| [T197](tasks/T197.md) history, question, autosave | E | S | M | T195 | F182, F240, F247, F248, F250 | cup-winner byte |
| [T198](tasks/T198.md) **Gate E** weeks 57, 0 | E | main | M | T193-T197 | F168 | |
| [T199](tasks/T199.md) the world plays in the window | F | F | M | T182 | F239, F248 | **O3** |
| [T200](tasks/T200.md) week screens from the world | F | F | M | T199 | F201, F219, F220, F224-F228, F231, F252 | |
| [T201](tasks/T201.md) cup screens from the world | F | F | M | T200 | F216, F256-F259 | |
| [T202](tasks/T202.md) the human's decisions | F | F | M | T185, T191, T192 | F160 §3, F207, F208, F254 | |
| [T203](tasks/T203.md) season end in the window | F | F | M | T197, T199 | F240-F247 | |
| [T204](tasks/T204.md) **Gate F** a season in the window | F | main | M | T198-T203, T210, T212, T250, T253, T254, T257, T260 | | review |
| [T249](tasks/T249.md) the watched match as an output | F | M | M | T207 | F364, F282, F287, F327, F276 | |
| [T250](tasks/T250.md) watch it in the window | F | F | M | T249, T200 | | |
| [T252](tasks/T252.md) the human's keys in a match | F | M | L | T249, T210 | F285, F279 | `0AB9:78B7`'s key loop |
| [T253](tasks/T253.md) act during a match in the window | F | F | M | T250, T252, T202 | F624 | the match's screens |
| [T254](tasks/T254.md) the stadium work | F | main | S | none | F490, F643, F204 | |
| [T257](tasks/T257.md) the menu's own actions as rules | F | main | L | T254 | F207, F218, F255, F333, F377, F623, F624 | the audit names it |
| [T260](tasks/T260.md) the manager's screens in the window | F | main | L | T257 | F624, F639, F640, F652, F653, F657, F658, F662, F676, F680-F683 | |
| [T205](tasks/T205.md) watched coverage map | G | M | S | none | F260-F293 | **A8** |
| [T213](tasks/T213.md)-[T234](tasks/T234.md) the watched ports T205 wrote (T213 kit colours before T207; T216 managed side; T219 extra time and shoot-out; T222/T225/T228 conformance; T231 projections; T234 stubs) | G | M | S-M | T205 | F260-F293 | T219: `E094-E18B`, `8434` |
| [T207](tasks/T207.md) watched match from a native preparation | G | M | M | T173, T205 | F39, F40, F124, F160 | **A8** |
| T213, T216, … the watched ports T205 lists | G | M | ? | T205 | F260-F293 | **A8** |
| [T210](tasks/T210.md) **Gate G** Watch on, byte for byte | G | main | L | T207, the ports, T198 | F160 | **A8** |
| [T206](tasks/T206.md) the new game's world (01EF:3CDA) | N | S | M | T166, T180, T196 | F179, F181, F183, F184, F186, F187 | **A9, A11** |
| [T209](tasks/T209.md) new-game prompts and club choice | N | F | M | T206, T199 | F233-F238, F319 | |
| [T212](tasks/T212.md) **Gate N** a new game byte for byte | N | main | M | T206, T182 | F318, F319, F415 | |

## Findings still too thin to port: archaeology tasks first

[confirmed: archaeology `static/areas.tsv`, `docs/handover.md`, the findings' Limits sections]
A routine with only T157's one-line anchor, or named unread in a finding, is an open archaeology
task, not a port (rule 16: "a rule not read yet is an open task, not behaviour").

| # | Routine / question | Blocks | Why |
| --- | --- | --- | --- |
| A1 | `01EF:29CE` the board's verdict, and `1B55:26BD` the expectation | T181 → Gate B if the shipped save reaches it, else Gate E (sacking at week 58) | anchor only; `26BD` unread (handover) |
| A2 | `01EF:3A66` job offers per human manager | T181 → Gate B (runs every week) | anchor only; its callees are F271's |
| A3 | `1B55:378A` the forced sale over the debt limit | T181 (not reached by the shipped save) | anchor only |
| A4 | `0AB9:E87A` the cup tail; the second suspension path | T184, T186 | F199 limits |
| A5 | `06E8:117C` the European final's draw and its payments | T189 | F197 limits |
| A6 | `1B55:1735`, `1ADA` the finalists; `1B55:6B5A` the list's order at the season end; the tie-break flag's writer | T186, T195, T197 | F182, F185, F186 limits |
| A7 | the callers of `1B55:36EA`: who makes offers for the human's players | T192's sales | F190, F208 limits |
| A8 | the watched engine's 151 uncited routines; F282 (the match clock chain) and F293 merged | Gate G (now in the milestone) | week.md counts; unmerged branches |
| A9 | the new-game builder `01EF:3CDA` end to end (corrected 2026-12-20: F315 places `1B55:0BA1` as F235's players box): its unread callees `232A:0085`, `0006:0AA0`, and the routines behind F318's 3,028-iteration loops | T206 | F315 (proposed); F318 unmapped |
| A10 | `0006:07A1(0)` the club browser in the new-game mode | T209 | done: F319 |
| A11 | an oracle record of new games: the original's week-0 image for declared prompt answers, and its weeks 1-4 | T206, T212 | done: F318 |

The draw-order questions the findings leave open (F177, F180, F181, F205, F222: "checked for
their range only") need no archaeology task first: `compare_week.py` settles them against the
oracle trace, and a divergence it cannot explain becomes one.

## Changes after the backlog merged (2026-12-19)

- **The whole data segment.** [derived: lane M, T173] the match setups read the original's whole
  data segment (about 170 KB of state), not only the save's blocks; [confirmed: archaeology F160 §1]
  the oracle itself runs on one machine after boot and load. Two Gate A tasks are added: T237 (the
  player's `1-0.EXE` at runtime, the owner's decision) and T240 (the machine). T171, T173 and T174
  merge after T240; T170 and T175 merge without their with-originals line until then.
- **No embedded data-segment tables** ([designed: owner, 2026-12-19], CLAUDE.md rule 17): T172, T194,
  T195 and T196 read their tables through T237's reader before they merge; T237 replaces T169's
  schedule constant.
- **New archaeology prerequisites**, from the lanes' stops (each port refuses there):

| # | Routine | Blocks | Found by |
| --- | --- | --- | --- |
| A12 | `1B55:4E0C` and the library `24BC:04C0` (bits 0x80/0x08 of `p15[0xA]` through `53FB`, every computer club) | T172 → Gate B | lane M |
| A13 | `1998:16B1`, the human managers' weekly squad pass | T175 → Gate B | lane M |
| A14 | (dropped: `0AB9:ED56` is read by F199 and the listing) | | |
| A15 | `06E8:3082`, the human's contract decision at the season end | T194 | lane M |
| A16 | `1B55:3D6D(week)`: draws and writes calendar entries (not a screen); reached at the cup draws of weeks 8, 14, 18, 23, 29, 35 and by `4A8F` in week 12 | T186, T188 → Gates C, D | lane M |
| A17 | `1B55:68EB`, via `01EF:291E` → `368A` when a human club is at level 5 or below at the season end | T196 | lane M |

  A5 is no longer a blocker: F198 reads `117C`, ported by T189. Corrections the lanes found for
  archaeology's findings (the listing over the prose): F195 (the empty-slot skip, signed byte
  arguments, `random(0) = 1`), F186/F198 (`1B55:34B1` pays a prize, not a screen), F191 item 1,
  F182 items 6 and 7.
- **The season end's order** is the original's (`docs/season/T195.md`): `01EF:25FD` first, `4019`
  between the reorder and the levels, the ageing inside the head; T196 and T198 follow it.

## Parallel sessions

[derived: the owns lists above] After Gate A, which one session runs in order, the tasks fall into
three lanes that touch disjoint files, and the Gate F lane runs after Gate B:

| Lane | Tasks | Its files |
| --- | --- | --- |
| main (the main session) | T166-T169, then the gate integrations T182, T187, T193, T198, T210, T212, T204 | `campaign/src/guest.rs`, `engine/src/rng.rs`, `season/` skeleton, `tools/*week*`, `tools/diff_rules.py`, `records/T<gate>/` |
| M (match day) | T170-T175, T184, T186, T194, T205, T207, the watched ports | `season/src/week/{matchday,headless,computer_team,prepare,shown,result,squad_pass,human_squads,league_tail,staff_ratings,cups}.rs`, `season/src/season_end/players.rs`, `engine/src/{preparation,quick_match}.rs` |
| E (money and market) | T176-T181, T190-T192 | `season/src/week/{finance,income,contracts,market,new_players,managers,awards,human_contracts}.rs`, `season/src/transfers.rs` |
| S (league and season) | T183, T185, T188, T189, T195-T197, T206 | `season/src/week/{league_round,eligibility,duty,european,european_groups}.rs`, `season/src/season_end/{clubs,head,history}.rs` |
| F (the shell, one session) | T199-T203, T209, T250, T253 | `desktop/faithful/**` |

The files that conflict in onenil, and how the backlog keeps them out of the lanes:

- `campaign/src/lib.rs`, `engine/src/lib.rs` (module lists): only T166, T167, T173 and T174 add a
  line; the week's modules are pre-declared by T169 in `season/src/week/mod.rs`, with one stub
  file per later task, so a port edits only its own file.
- `.github/workflows/ci.yml`: only T167, T168 and T169 add lines; every later rule check runs
  through `cargo test` (new test files need no line) and `diff_rules.py --all` (a new spec file,
  `tools/diff/T<nn>.py`, needs no line). T244 splits it into parallel jobs, every check kept.
- `docs/tasks/README.md`: this backlog adds all its lines now; tasks do not edit it (the watched
  ports T205 lists add theirs, one session at a time).
- `docs/campaign-state.md`: tasks write `docs/season/T<nn>.md` instead.
- `season/Cargo.lock` and `tools/diff/owners.json`: one line or entry per task; on a conflict keep
  both and rerun `cargo test` (the archaeology rule for its CI tail and index).
- `desktop/faithful/src/controller.rs` and `render.rs`: Gate F only, one session.

**Number blocks.** [designed: proposal, after archaeology `docs/process.md` §6] T166-T212 are
assigned above and are not renumbered. A task a session discovers takes a number from its lane's
residue, from T213 on: lane M `T mod 3 = 0` (T213, T216, …; the watched ports first), lane E `= 1`
(T214, T217, …), lane S `= 2` (T215, T218, …); the main session and lane F take the next free
number of the lane they work in. (T206-T212 already follow the residues: T207, T210 lane M's
block; T206, T209, T212 lane S's; T208 and T211 are left free for lane E.) Issue and PR numbers are GitHub's own counter (onenil's is at #302). onenil and
archaeology share task numbers' shape: always write "archaeology T<nn>" for the other repository.

## What blocks the first task

Nothing in archaeology: T166 rests on F03/F05/F156/F160, all read. It needs the backlog merged
and, for its with-originals line, the private cache (`ONENIL_ORIGINALS`,
`tools/artifacts.py pull` through rclone, which this planning session did not have). A1 and A2
are the first archaeology prerequisites on the critical path: whether the shipped save's first
four weeks reach `29CE` or `3A66`'s drawing paths decides whether Gate B waits for them. For the
milestone as answered, A8 (Gate G) and A9-A11 (Gate N) are the longest archaeology chains: they
are worth starting in archaeology now, beside Gate A.

## The owner's answers (2026-12-19)

- **O1** [designed: owner] Gate F builds on the existing faithful prototype, with the season
  loop's screens; the toolkit decision (#103) stays open and separate.
- **O2** [designed: owner] **Watch match on is required**: Gate G (the watched match from any
  state) is part of this milestone.
- **O3** [designed: owner] A world session saves to the player's DOS `.1-0`, written byte for
  byte through T166's writer (T199).
- **O4** [designed: owner] onenil goes on porting archaeology findings that are `proposed`.
- **O5** [designed: owner] One human manager; two-manager paths refuse with a stated reason.
- **O6** [designed: owner] **A new game is part of this milestone** (Gate N).
- **O7** Iteration 2's data source stays the owner's decision when iteration 1 is complete
  (CLAUDE.md rule 17); this backlog does not touch it.
- **O8** [designed: owner, 2026-12-20] **The human club's team-selection repair** uses archaeology's
  `first-eligible-remaining-v2` (`runtime/emul/team_selection.py`, `POLICY_V2`): when the original
  refuses the human's first team ("has an ineligible player in the first team"), the first
  eligible remaining player replaces each ineligible starter, and an empty starter slot is filled
  too. It is a declared input of every oracle run that reaches such a refusal (first met at the
  shipped save's week 7, T187), named in its record, and the rule a headless native week applies
  for the human club.
- **O9** [designed: owner, 2026-12-21] **The human club's penalty shoot-out order**, when no human
  is choosing (oracle runs and a headless native week), is the original's default answer to the
  order screen: Return, which takes the first-team list from the top, in order. It picks an order
  and makes no draw. It is a declared input of every oracle run that reaches a shoot-out of the
  human club (first met in the shipped save's week 25, archaeology F426), named in its record.
- **O10** [designed: owner, 2026-12-21] **The human's team screen before a match**
  (`0AB9:D5D6(1)`, the "PLAY GAME … Change tactics" menu), when no human is choosing (oracle runs
  and a headless native week), is answered "play without changes": Down until PLAY GAME is
  highlighted, then Return; Change tactics and the side view are never opened. It is the rule of
  archaeology's `runtime/emul/match.py` `Week` loop, which every week oracle uses (T167, T168,
  T423, T444); a native port answers `Unported` on any other key path.
- **O11** [designed: owner, 2026-12-22] **A computer club's offer for one of the human's players**
  (`06E8:36EA`, "Do you agree to sell ... (Y/N) ?"), when no human is choosing (oracle runs and a
  headless native week), is always answered N. It is the key archaeology's `runtime/emul/match.py`
  `Week` loop presses (its "(y/n)" branch; the shipped save's week 6, player 2590, kept). N does
  not mean "never sold": the original's rule still sells a player with no contract left, and the
  chairman overrules N when the debt is beyond the overdraft limit (`1B55:36B5`; F208 item 4). In
  the played game the question is the player's.
- **O12** [designed: owner, 2026-12-22] **Another club's job offer to the human manager**
  (`01EF:3A66`, "Do you want to join (Y/N)"), when no human is choosing (oracle runs and a headless
  native week), is always answered N, the key archaeology's `runtime/emul/match.py` `Week` loop
  presses at any "(y/n)". In the played game the question is the player's.
- **O13** [designed: owner, 2026-12-22] **When no human is choosing, the week declines.** In oracle
  runs and in a headless native week, every "(Y/N)" question is answered N (the general rule of O11
  and O12; archaeology's `Week` loop presses n at any "(y/n)"), and the wage screen of a human
  club's player of 17 or less whose contract has run out (`06E8:3B6B`, "TRIAL PERIOD IS NOW OVER")
  is left with Esc. What follows is the original's: N at the 10-week notice `06E8:3082` changes
  nothing; N at the youth player's question `06E8:30CB` and Esc at `3B6B` release him
  (`1B55:67BD`). No recorded week of the original reached `3B6B` (F426, F507, F519), so its key is
  this decision, not an observation. The PLAYER CONTRACT screen `0AB9:C0A3` is not a (Y/N)
  question: it keeps the oracle's Return. In the played game every question is the player's.
- **O14** [designed: owner, 2026-12-23] **Acting during a watched match is in the milestone.** In the window the
  human watches a match and acts in it where the original lets them: tactics and strategy, substitutions, the
  set-piece taker, the kick order (T249, T250, T252, T253). The human's side never changes its strategy by itself
  after a goal: an option for that was mentioned and is not decided.
- **O15** [designed: owner, 2026-12-23] **A line-up the original still refuses after O8.** O8 replaces who cannot play and
  doesn't look at positions, so `0AB9:D29E` can refuse its result. A native test season then gets a declared pick for
  that week, as a player would make it at the screen, named in its record. It is no general rule and no change to O8;
  in the played game the player picks. First met in the watched career's week 26 (T210).
- **O16** [designed: owner, 2026-12-25] **A mouse is always present.** The original's mouse poll leaves words on its
  stack that the match later reads (archaeology T709), and it polls only where a mouse driver answers. The game takes
  one to be there, as in every run of the original it has been compared with.
