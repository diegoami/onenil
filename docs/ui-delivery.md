# UI delivery comparison

[designed: owner, 2026-11-06; updated 2026-11-29 after the transfer and staff slices] **Desktop
primary; browser secondary.** The selected production toolkit is the **software window** (`minifb` +
`fontdue`, #103). The native Rust engine, campaign and desktop deliver B1–B9; the T48
Electron/browser spike below is retained as superseded historical comparison, not the delivery.

## Delivered: the native software window (B1–B9)

| Gate | Delivered | Evidence |
| --- | --- | --- |
| B1 persisted state, save/load, invalid-load atomicity | T55 #122, T56 #123 | fresh-process campaign records, four corrupted records rejected |
| B2 club load route (original W001/W002 load) | T114 #226 → `442260f` | `records/T114/startup-r0005.json` (41 steps, 24 images, 4 negative controls), `check_campaign_records.py` |
| B3 squad/detail/pick/move/cancel and player controls | T56/T58 #125, T113 #217/#223, T114 #226, T115 #227 | T114/T115 records; arbitrary-XI admission is #228, outside this milestone |
| B4 edited XI feeds preparation and posts once | T115 #227 → `db727dd` | `records/T115/window-r0006.json` (58 steps, 33 images), fresh-process reload |
| B5 one complete friendly week | PR #175 → `efd7fc5` | settled full time, exactly-once result, cash flow (38,761 / 69,270), transfer news |
| B6 one league result/table/next fixture | T116 #229, T117 #231, T118 #233, T119 #235, T120 #237 | `records/T119/window-r0007.json`, `records/T120/window-r0003.json`, `tools/replay_quick_match.py --check` |
| The watched league presentation (Watch on) | T121 #248, T122 #249 → `d9e4401` | `records/T122/window-r0003.json`: 2-1 with the three goals, committed once, watched table |
| Transfer market: recorded bid, contract and purchase | T127 #252, T128 #254 | 20-row recorded viewport, 70,000 refusal, 370,000 contract → the campaign's purchase; cash unchanged at the contract |
| Staff browser and the witnessed hire | T129 #256, T130 #258 | recorded Assistants/Physios/Scouts pages, the three refusal texts, `Okay? (Y/N)`, Z Szulc hired with cash still 452,000 |
| The history chapter's recorded screens | T131 #260 | the two recorded refusal notices, the empty transfer-history page and the three recorded team panels verbatim from the T53 records; the page and browser refuse once a week is played or a purchase/hire is staged |
| The full lists in the window | T133 #262 | the market scrolls all 77 DOMESTIC rows and the staff browser browses all 200 Scouts entries from the T132 records; the sack advertisement extends to the incumbent's row and his dismissal refuses |
| The Other-teams browser | T140 #276 | both walked divisions' sixteen-club lists wrap at the Down-16 list ends; the Right/Left division switch preserves each division's cursor; the thirty-two walked clubs' information panels and full squads render from the T139 records; Manchester City's club view is the recorded fields and INS refuses elsewhere |
| The statistics screen and the cup week | T144 | the W043 prerequisite before the campaign's fourth played fixture; after the pinned cup week (Blackburn R 3-0 Portsmouth) the populated screen renders the recorded panels - the top scorers (Cole 7), the team league statistics and the current form - with the division switching; the naive Worst attack tie recorded as G12's quirk |
| The watched route's goal-event capture | T145 #287 | the playback timeline's goals resolve to the scorer names (the campaign's players and the witnessed metadata; an unwitnessed identity by its id) and record with the watched result - the witnessed match commits Le Saux 56/130, Howey 79/122, `#2436` 83/122; the league matches' goal events join the cup's, the top-scorers panel's data source stays the owner's question |
| The Other-teams skills route | T151 #291 | Space in Manchester City's club view opens the witnessed skills screen - M Bosnich's 22 decoded values (F150) rendered as proportional block glyphs beside the recorded squad list; Escape returns; Space elsewhere and the further selection refuse as unwitnessed |

The product runs the Rust engine and campaign in the native window, loads the original **load**
route, edits the real squad, plays the computed match, posts the result exactly once and persists
cash/week/result/table/next fixture across a fresh process. The witnessed league week has both
paths: Watch off is the quick 2-0 (T119/T120), and Watch on now plays the original **watched** match
(T122) — the session matches archaeology T124 exactly (839 actions, the 56'/79'/83' goals, final 2-1,
no watched substitutions; `campaign-state.md`, `findings/F124.md`) and commits once to the watched
table. Browser delivery remains a separate later track.

The management breadth beyond the squad is three more witnessed screens: the **Transfer market**
(the recorded 20-row domestic viewport, J Gould's details and offer, the 70,000 refusal, the 370,000
contract into T127's purchase), **New staff** (the recorded Assistants/Physios/Scouts pages, the
three `is not interested` texts, Z Szulc's `Okay? (Y/N)` into T129's hire) and the **history
chapter's routes** (the two recorded refusal notices, the empty transfer-history page and the three
recorded team panels, T131). Each stops where the capture stops: the rows between the two Scout
pages, the other market players' terms, the other market tabs, hiring an assistant or physio,
affirmative sacking, the unrecorded clubs' panels and any transfer-history row are unwitnessed and
refuse with a stated reason. The purchase and hire post at the **week's completion** (13,751 and
391,527), and the window completes those weeks with their own receipts (T135): the staged week's
cash flow shows the witnessed movement — players bought 370,000 with contracts 37,000, or
contracts 29,928 with staff salaries 4,236 — instead of the plain week's. The market's
`←→-leagues` switch is witnessed and delivered (T138): Right enters the FOREIGN tab's 94-row
list (T137's walked extent), Left returns to DOMESTIC's 77, and further leagues stay refused
as unwitnessed. The staff browser browses all three pools at their full witnessed extents —
Assistants 200, Physios 200, Scouts 200 (T132/T137) — with the role switch carrying the slot
cursor across roles as the records witness.

## Historical: the T48 spike (superseded)

[designed: owner clarification, 2026-11-06] **Desktop primary; browser secondary.**
The owner rejected the browser-first recommendation and requested an original-led,
faithful UI, following goal2's design method rather than its technology stack.
The [desktop fidelity contract](desktop-fidelity/README.md) now governs #103.
T48/#105 remains a technical comparison of two disposable candidates. Its synthetic
editor is not an approved visual design and its Electron wrapper is not a selected
desktop architecture. No toolkit has been chosen. Immutable measurements below
remain valid within their stated scope; the recommendation is superseded.

## What actually runs

[confirmed: designed spike measurements] The same 24-player sample squad runs
directly from local HTML in Chromium and inside a **packaged Linux x64 Electron
application**. Both provide a scrolling table, player details, arrow/Home/End
navigation, move preview/commit/cancel, sample instructions, real JSON file
save/load, invalid-file refusal without replacing state, and fixture paging.
The data, positions, skill values and finances are deliberately synthetic;
they are not extracted game assets or a port of management rules. The spike's
versioned JSON is not a proposed production campaign schema.

[confirmed: T48] [ui-r0001](../records/T48/ui-r0001.json) is the pre-implementation
failure (missing UI). [ui-r0002](../records/T48/ui-r0002.json) retains an assertion
that ran before the dialog close handler committed the move; the test now waits
for the visible committed position without removing the assertion.
[ui-r0003](../records/T48/ui-r0003.json) passes both file paths and offline browser
reopening. [ui-r0004](../records/T48/ui-r0004.json) adds live exhibition and package
source verification. [ui-r0005](../records/T48/ui-r0005.json) is the final acceptance
run, including desktop file-dialog cancellation and networking-disabled desktop
save/load and fresh-process reload. Its `sources` map hashes every producer file;
the packaged ASAR UI/main/preload contents are checked against those exact sources.
Original engine sources and earlier records remain unchanged.

| Evidence | Browser | Packaged desktop |
| --- | --- | --- |
| Squad after confirmed move | [Screenshot](../records/T48/ui-r0005-browser-squad.png) | [Screenshot](../records/T48/ui-r0005-desktop-squad.png) |
| Reopened state | [Mobile, offline](../records/T48/ui-r0005-browser-mobile-offline-reopened.png) | [Fresh desktop process, offline](../records/T48/ui-r0005-desktop-reopened.png) |
| Existing native exhibition | [Pitch and commentary](../records/T48/ui-r0005-browser-native-exhibition.png) | [Pitch and commentary](../records/T48/ui-r0005-desktop-native-exhibition.png) |

## Delivery results and costs

[confirmed: ui-r0005] Runtime versions are Node24.22.0 for the harness,
Playwright1.65.0, Chromium145.0.7632.6 for browser acceptance, and Electron45.2.3
(Chromium156.0.8078.80) for desktop acceptance. The shared HTML/CSS/JavaScript
totals **15,452 bytes**. The uncompressed Linux package totals **287,145,955 bytes**
(about274MiB), including Electron and the spike assets. These are file sizes,
not memory, startup or performance measurements. They exclude the existing Rust
extension, Python runtime, engine fixtures and match service. Browser delivery
also needs those engine/runtime dependencies for a live match;15KB is not the
size of a complete browser game.

| Concern | Local browser | Electron desktop |
| --- | --- | --- |
| Current build | Shared files open directly; no frontend build step | Node24+, npm lockfile, Electron download, staging and Linux packaging verified |
| Real file persistence | Download exported JSON; explicitly choose file to reload | Restricted preload bridge opens native save/open dialogs and reads/writes chosen file |
| Offline | New browser context with networking disabled loads exported file | Packaged process with networking disabled saves/loads and fresh process reloads file |
| Existing Rust integration | Current local Python/PyO3 match server reused | Same server is embedded as a view; service is **not bundled or supervised** by this package |
| Distribution | Requires browser plus separately installed local service for matches | Includes browser engine, but still requires separate service; Windows installer/signing/update/sidecar packaging untested |
| Automation | Browser keyboard/file/download cases verified | Same cases plus packaged process and main-process file bridge verified; Playwright Electron support is experimental |
| Accessibility | HTML labels, table headers, focus styles, keyboard navigation and live status provided | Same UI; native menu/shortcut conventions not yet designed |
| Maintenance | Existing simple frontend pattern; supported-browser matrix still needed | Chromium/Node/Electron updates and packaging dependencies added; pinned lockfile with fixed glob/minimatch overrides builds successfully |

[confirmed: test limits] Native Electron file-dialog **results** are supplied by
main-process test doubles selecting real temporary paths. Real disk I/O and
cancellation handlers execute; actual OS dialog appearance, focus, overwrite
confirmation and assistive-technology behavior are not demonstrated. Desktop
automation used Xvfb and `--no-sandbox` because of the development environment;
this is **not a validated production sandbox configuration**. The application
configures context isolation, renderer sandboxing and no Node integration, and
acceptance verifies renderer `require` is absent, but production launch without
that test flag still needs checking. No Windows/macOS build, installer, signing,
update, screen reader, full keyboard audit, startup time or RAM benchmark is
claimed. Browser input-picker cancellation is not automated.

## Traceability to the accepted original workflow requirements

[derived] Requirements come from research
[`6aca98caeebc1b9b5410852139fa305462224a05`](https://github.com/diegoami/onenil-archaeology/blob/6aca98caeebc1b9b5410852139fa305462224a05/docs/manual/native-gaps.md),
accepted by owner-run milestone135 review. Tests here assess delivery capability,
not original management fidelity.

| Accepted requirement | Observed in both candidates | Remaining production boundary |
| --- | --- | --- |
| Dense squad and linked details, W010–W017 |24 rows; selected player identity follows keyboard and committed move; details survive fixture navigation | Original XI/sub/reserve categories, role restrictions and admission validation must be connected in B3; screen-reader table interaction untested |
| Transactions/cancellation, W014/W025/W036–W042/W048/W049/W068 | Swap is previewed in modal, Escape/cancel preserves state, confirm changes once; desktop file-dialog cancellation preserves state | No contract/dismissal/listing lifecycle implemented; cannot generalize move cancellation to those screens |
| File persistence/offline, W005/W006/W017/W057/W083 | Real save, reopen and load; malformed JSON, unsupported version, duplicate roster IDs and unexpected club value rejected atomically | Synthetic schema only; production state/migrations/atomic writes/backups belong to B1 |
| Match preparation/return, W019/W024–W030/N1/N2 | Existing Rust exhibition runs inside each candidate;22 player circles/named pass, Pause, return preserves sample state | Edited squad does **not** feed the fixed admitted exhibition; results do **not** update campaign state. B4 must implement that bridge; no new responsiveness benchmark claimed |
| Long competition/history views, W033–W035/W044/W056/W082 | Three pages of sample fixture rows navigate without losing selection | Populated league table/history, category/year contexts and original pagination not implemented |
| Conditional availability/accounting, W023/W050/W054/W061/W067/W073 | Sample injury marker and cash are visible; refused file load gives status without mutation | Original first-XI refusal reasons and actual weekly/tribunal postings absent; reuse guard in B3, accounting in B5/B7 |
| Normal save vs seasonal archive, W081–W083/G13 | Spike-only normal save purpose explicitly identified | No seasonal archive implementation; retain original .95 deeper-view unknown; production dual-purpose export remains design work |

## Superseded recommendation and corrected next work

[designed: superseded T48 proposal] The earlier local-browser-first recommendation
was based on reusing the current exhibition service and reducing packaging work.
It did not satisfy the owner's desktop and original-UI priority and must not drive
the game architecture or B1–B6. The measurements did not test faithful original
screens or a desktop-owned Rust lifecycle, so they cannot settle that choice.

[designed: corrected sequence] First design One-Nil's screens from its own manual,
with explicit original-to-desktop mappings and departures. Then test representative
faithful screens and engine/save ownership in desktop candidates, choose a toolkit
with the owner, and implement B1–B6. A usable desktop launch owns the application
lifecycle; opening a browser or manually starting a web server is not its acceptance
path. Direct Rust calls or a locally owned worker/IPC are candidates, not a selected
implementation. Browser publication is a later track, not a reason to reshape the
desktop game. Tauri/other native toolkits have not been measured by T48.

## Reproduce

```sh
# Browser UI alone; direct local file navigation also works.
python3 -m http.server 8042 --bind 127.0.0.1 --directory web/spike
# Open http://127.0.0.1:8042

# Existing live Rust match service; build release extension as in README first.
.cache/venv/bin/python tools/play_watched.py --port 8041

# Candidate desktop build (Node24+). Runtime/downloads stay ignored.
npm ci --prefix desktop/spike
node desktop/spike/node_modules/electron/install.js
npm run package:linux --prefix desktop/spike
.cache/T48-packages/OneNilUISpike-linux-x64/OneNilUISpike

# Interactive acceptance: requires a display for Electron and running service8041.
npx --prefix desktop/spike playwright install chromium
node tools/smoke_ui_spike.mjs records/T48
```

[designed] In headless development, provide a display with Xvfb. `CHROMIUM_PATH`
may point to an existing Chromium executable; the recorded browser run did so.
The harness currently passes `--no-sandbox` only to its Electron test launches;
do not add that flag to a release launcher. Each acceptance invocation allocates
a new immutable numbered JSON record and screenshot set, including failures.
Commit producer files first. Native test file paths are injected from the main
process, not exposed as an arbitrary renderer filesystem API.

[reference] Official documentation consulted for delivery/automation boundaries:
[Electron introduction](https://www.electronjs.org/docs/latest/),
[Electron security](https://www.electronjs.org/docs/latest/tutorial/security),
[Playwright Electron automation](https://playwright.dev/docs/api/class-electron).
