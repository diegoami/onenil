# Native campaign state

[designed: owner continuation after desktop inspection,2026-11-06] T55 implements
the toolkit-independent B1 save core. T56 connects it to the existing prototype.
Continuing that prototype does not close owner toolkit decision#103 or waive the
milestone118 review. No production toolkit choice is inferred from "looks good".

[confirmed] Source is research T65 at39e289a393d12ce562ee8b9fba16b413fa17647e,
`runs/T65/seed-r0001.json`, producer4189661. `campaign/fixtures/source.json` pins
save/league/record/projection identities. `campaign/import_seed.py` compares the
tracked decoded source with the exact upstream object; no private bytes are
required for native checks. Record SHA256 ebafc57db43544adcf13d3c002f372e587d8cc201e4a1ae8aa1a74dd37e31483.

The initial state is the actual supplied96 SAVE1 Blackburn130, Dalglish130,
season1994/95, current week0, cash452000 and its next home friendly against
P St Germain17. Twenty first-team and twenty reserve slots retain18 real player
IDs, names/current and club positions/packed instructions/observed availability.
This namespace is ENGL-95; the later Sheffield exhibition must not borrow these
identities/names merely because numeric IDs coincide. The source changed-save
projection is a test assertion only; initialization reads the initial projection.

[designed] Native JSON schema `onenil-campaign`, version1, is independent of both
DOS `.1-0` saves and the old `onenil-captured-editor` experiment. All nested objects
reject unknown fields. Source/namespace/club/manager/season/week/pending fixture
are validated against this bounded profile. Player records and first/reserve
slots must contain exactly the source player set, without duplicate/foreign IDs;
canonical names/club positions remain identified. Current positions use the14
observed role codes. Packed instructions/availability are persisted observations,
not a newly simulated tactics or eligibility model. Incomplete first elevens can
be saved; match admission is a later engine guard, not an invented save refusal.

Exchanges/position/instruction changes validate a candidate before commit and
advance the native revision once per actual change. Cancellation belongs to the
UI/controller; a pending carried player is not part of saved campaign state.
Decoding validates everything before replacing live state. State/result/week
progression outside the one pending fixture is unsupported rather than fabricated.

Saving validates first, writes a new exclusive file in the target directory,
flushes/syncs, then atomically renames it over the target. Pre-rename failure leaves
the committed save unchanged. RAII cancels an abandoned staged write. A killed
process may leave a staged file: loading never promotes that orphan automatically.
A post-rename directory-sync failure is reported as committed with a durability
warning; it is not reported as preserving the old file. Linux interruption and
failure controls are checked; other platform/power-loss guarantees remain unproved.

Commands (Rust required):

```sh
cargo test --manifest-path campaign/Cargo.toml --locked
cargo run --manifest-path campaign/Cargo.toml -- new /tmp/blackburn.json
cargo run --manifest-path campaign/Cargo.toml -- inspect /tmp/blackburn.json
cargo run --manifest-path campaign/Cargo.toml -- swap /tmp/blackburn.json first:0 first:17
```

The headless app also has `position FILE ID VALUE`, `instruction FILE ID VALUE`,
`project FILE` and validated `load FILE CANDIDATE`. `stage FILE SOURCE DEST` is an
explicit persistence diagnostic, waiting for `commit` on stdin after sync; normal
saves do not pause. Fresh-process proof: `python3 campaign/verify.py --record
records/T55/<new-name>.json`. It checks complete original initial/changed projections,
invalid-file preservation and a killed process before replacement.

T55 does not yet change the displayed desktop editor, admit an edited campaign XI,
play the PSG fixture, update finances/week/table, migrate old files or provide DOS
save compatibility. T56's bounded UI bridge comes next; B4/B5 remain engine and
campaign transitions requiring their own original evidence.

## T56 desktop bridge

[designed] The existing software-window prototype now owns T55 state directly.
Its first/reserve lists contain20slots each and the actual original player IDs;
there is no parallel synthetic roster. F7 saves the complete campaign; F9 opens
the native load route (T57 adds a chooser when multiple saves exist). Default native path is `.cache/desktop-campaign/SAVE1.json`. Old experiment
saves remain separate and are refused by the campaign loader. `--save <path>` and
`--load` select/reopen a native file. Startup load refusal shows the initial state
with an explicit error; active F9 refusal preserves the complete active state.

[confirmed UI read map: research static004fb87b] Position strings at8724+19×role,
role glyph table8716, instruction alternatives85E8+32×row+16×choice and goalkeeper
alternatives0B70/0B90 supply bounded decoded labels. The lower instruction bits
and upper override markers follow0AB9:8B0B. Their public listing hashes and pinned
listing comparison are retained in assets/campaign-labels.json. Independent font
and custom role appearance remain proposed departures. No original font/template
buffers are embedded.

Cards follow the highlighted real ID. Captured extra detail/skill values are shown
only for the same source player/state; changed or unobserved cards show owned
name/age/current and club position/instructions and explicitly unavailable remaining
data. Changes invalidate captured team averages rather than displaying stale ones.
The application still lacks complete player models and management calculations.

PLAY NEXT GAME now opens the saved PSG preparation. PLAY GAME there reports that
campaign engine admission is pending and does not launch the Sheffield match.
The additional prototype key **E** opens a clearly separate reference64 exhibition;
it leaves every campaign field unchanged, including after full-time. This is a
working saved-club editor plus the accepted exhibition, not a played campaign week.
Original contextual move/cancel/card/return controls stay in place. The tactics
and reposition editors remain subsequent B3 work; the graphical proof explicitly
uses headless native commands to establish the recorded instruction/position values
before reopening the desktop, rather than claiming those UI editors exist.

Actual native-input/restart proof uses `desktop/faithful/campaign_window_check.py`;
`check_campaign_records.py <record>` verifies real IDs, complete original initial/
changed projections, invalid loads, distinct desktop process IDs, images and
unchanged campaign through exhibition, rejecting four corrupted records. Earlier
T52–T54 graphical records/checkers remain historical evidence for their producers.


## T57 saved-game chooser

[confirmed] Research W001/W006 at 68cd3396: the one-save case loads directly;
multiple saves start at the first filename. Up/Down moves the highlight; Escape
keeps the list and selected row; Enter loads. The decoded list/title layout comes
from authenticated T43/session-r0003 step13 at the T51 source pin6aca98ca.

[designed] F9 now discovers regular `.json` files beside the configured `--save`
path. With multiple files it opens that original-led list. Enter validates the
complete candidate before replacing the campaign, game name and F7 target together.
Invalid files preserve all three and keep the list open. F9 again returns from
this native shortcut; Escape follows the original observed self-loop. One file
loads directly, no files reports a message. Native discovery sorts case-insensitive
stems then paths, refuses more than1024 files, ignores symlinks, and scrolls nine
visible rows. Up at the first row and Down at the last row clamp in place: this
is also native design; W006 does not establish the original list-edge behaviour.
Those filesystem/navigation choices are not claimed as DOS behaviour. The list
shows18 filename characters and the original game-name box shows8; diagnostics
retain the full native target. Use a dedicated directory for native campaign JSON.

`--choose-save` explicitly enters this chooser on startup. `--load` still restores
the exact configured file directly; combining both options is refused. The default
prototype entry still opens the supplied saved-club seed. The original Y/N startup,
N/new-game filename/league/manager/club setup, club creation and DOS-save loading
remain B2 work. No final toolkit choice or campaign progression is implied.

## T114 startup load question

[confirmed: W001, runs/T41/T41-r0002] The original opens on S001, "Do you want
to load a saved game? (Y/N)"; `y` opens the supplied `SAVE1.1-0` directly at the
weekly menu. [confirmed: W002, runs/T42/session-r0003] `N` continues to new-game
setup, which this rebuild does not implement.

[designed] The default launch now enters a startup screen that renders that
question in the native font; no original title art or bytes are used. `Y` loads
the configured native save when it exists and validates; **when no native save
exists it opens the supplied-campaign seed**, the native analogue of the shipped
`SAVE1.1-0`. That is a native design choice, not a DOS claim: the original always
finds its supplied save in the game folder, while the native app ships the seed
as code. An existing but invalid save is refused with a useful reason and is
neither replaced nor silently superseded by the seed. `N` states that new-game
setup (W002-W004) is not implemented and leaves the state unchanged; any other
key is ignored because the original's invalid-key behaviour is unvisited.
`--load` and `--choose-save` keep bypassing the question as explicit entry and
test modes, which is how the T56/T57 window records keep their route.

## T116 the unplayed league display

[confirmed: W033, runs/T49/session-r0002 steps 23-28] After a friendly the
original's League tables screen shows the two divisions with every counter on
zero and the league file's own club order (Blackburn R first, Manchester City
first in Division One); Down/Up switch division and Escape exits. League
results reports "No league results to see : hit any key" over the menu, and the
next key only dismisses it.

[designed] The desktop now renders that captured display: menu item 6 opens the
table, item 7 the notice. The data is derived by `campaign/import_league_display.py`
from the pinned committed records (three step files at research commit
`16029c0`), not from modern tables or from a played state. No match, table
update, tie-break or scheduling rule is implied; those remain B6 work.

## T115 the edited XI's campaign fixture in the window

[confirmed:T69/T80] The one witnessed edit (Pearce/Hendry swapped) is the
supported `Profile::Edited`: its admission equals the pinned edited preparation;
the owned worker computes 3970 frames to [0, 2] with native return
`0AB9:EBE2`; Enter at full time records exactly one result; the W030 tail
advances to week 1 (cash 421,491, Sevilla next); a fresh process reloads both.

[confirmed:T115 record] `records/T115/window-r0006.json` drives that route
through the real X11 window: the original keys make the swap, PLAY GAME opens
the campaign preparation (not the separate exhibition), the match runs through
half time to full time, the recorded state shows revision 2 with the played
fixture, a second Enter at CashFlow changes nothing, and the F7 save reloaded
in a new process still has the result and the advanced week. This is the
product-level route behind the controller tests; arbitrary edited XIs remain
outside it.

## T58 original player controls

[confirmed] Research W015–W017 at68cd3396 and the original handlers/listings
identified by `records/T58/source-r0001.json` govern the bounded controls. From
Players, Space opens player options in Details, remembering the option highlight.
Reposition immediately cycles current role through all14 codes; a club goalkeeper
cannot use it. The guard checks club role, so a repositioned outfield player can
cycle through goalkeeper and onward to sweeper. Club position restores the stored
club role for age18 and above, leaving every other field unchanged. An already
restored position is a no-op, including the native revision.

Change tactics displays five instruction rows in Details, including Mark. The
selection among the first four rows is remembered; Up/Down selects, Enter changes the
supported goalkeeper Positioning row. W015's displayed cycle is `come out of box P`
→ `come out of box` → `stay in box P` → `come out of box P`. The original B271
handler changes only choice bit0/override bit4; on returning to inherited it also
copies choice bit0 from club instructions. Other packed bits are preserved.
Escape returns to options, then Players. Insert from instructions returns to
options in Skills; Insert within options toggles the card without changing state.
The P marker is presentation evidence, not a claim about match effects.

[designed] Only this exercised goalkeeper instruction action is enabled; other
instruction rows and Sell/Take off T.M/New contract/Fire report unavailable. The
availability column shows supported prototype actions, so those original actions
have x marks here. The fifth Mark row always shows `unavailable`, including on an
unchanged captured card; this explicit marker is native design. It remains outside
the four selectable management rows (original B271 disables Mark when0D91=0).
Mark targets, complete skills/details, team instructions and
management calculations remain missing. F7 saves changed positions/instructions;
F9 or startup --load/--choose-save restores them. The keyboard proof performs all
edits in the window; no headless campaign editing is used. Original changed-save
projection equality and a fresh desktop restore are checked.

This reaches a saved-squad editing checkpoint, not the full first management week
in #104. B2's original new-game/club selection and B3's unavailable/incomplete XI
admission still need their own accepted source/implementation. B4 requires the
actual PSG campaign's prepared engine state and result transaction; the separate
Sheffield exhibition still consumes its fixed source and posts no campaign result.
Toolkit decision #103 remains open.


## Milestone126 review clarifications (T59)

[confirmed] Research68cd3396 T46/session-r0001 steps44–46 already show the
current-role label edge on Pearce's Details card. His club role remains centre
back throughout: striker displays `stay back P` / `short passes`, goalkeeper
shows `stay in box P` / `throw the ball`, then sweeper returns to `stay back P` /
`short passes`. Original0AB9:8B0B tests player+6 (current position) and substitutes
tables0B70/0B90; the instruction editor calls the same Details presenter. These
existing observations corroborate label selection without claiming unobserved
outfield instruction edits or broadening their admission. T59's source checker
pins the capture/image/listing identities and verifies these named observations.

[designed] Headless `position`/`instruction` commands are diagnostic native
representation edits. The instruction command accepts any u8, including packed
patterns not established as reachable through the original UI. Packed availability
fields likewise are representation data. Neither those commands nor native JSON
validation establish original-UI reachability or DOS-save-format compatibility;
the desktop's bounded controls retain their separately verified transitions.


## Fresh supplied-campaign preparation (T60)

[confirmed] Archaeology T66, source record committed at dc9fa85 and independent
repeat at daf061a, captures the actual supplied SAVE1 preparation through watched
kickoff. `tools/replay_fresh_preparation.py` pins the unchanged original decoded
leaf and incoming supplement; import also authenticates the independent repeat.
The incoming projection uses source-owned scalar values and has no expected
kickoff state. Its adapter quick-contest count is zero because that unrelated API
parameter is unused by watched preparation; zero is not an observed chance count.

[designed] `NativeFreshWatchedPreparation` admits precisely this authenticated
incoming profile. It loads empty incoming scenes separately from the established
completed-match constructor, then computes preparation into a tracked continuing
image. Arbitrary edited XIs or changed source fields refuse. The legacy exhibition
constructor keeps its existing checks. This bounded entry does not expose a
campaign match button, full native PSG completion, result posting or week changes.

[confirmed] Original96 `seg_0AB9_14.asm:86E9..86FA` assigns D0C0 to DCC0+23.
T66 observes a different incoming mode byte before that assignment. Native loading
therefore preserves the incoming view until the native initialization boundary,
then selects the supplied configuration cell. Expected boundary outputs never
supply either value. Run the source/input check and the full preparation comparison:

```sh
python3 tools/replay_fresh_preparation.py --check
python3 tools/replay_fresh_preparation.py --replay
```

[confirmed] Original D5D6 chooses the displayed managed club by membership, while
1B55:321F calls50EB with display column1 and bonus flag0. Selected-side identity
and display column are distinct. Native editor preparation now derives that club
before computing display ratings; the old exhibition's displayed side is retained.
The public replay compares seeding/selectors at the two early career boundaries,
then every named preparation projection from pre86E9 onward, every ordered draw
and every watched first-entry field. Supplied career selection remains input;
this is not a port of the whole management-screen workflow.

## Continuing fresh watched caller (T61)

[confirmed] Accepted archaeology T67 at430e99223341082d550ade2246f050b33affe120
retains two independent original executions through all 3,825 ticks, 158,992
ordered draws, 748 player actions and actual 0AB9:EBE2 return. T68 at9a74b4f
authenticates the incoming support separately. The native reference under
`records/T61/reference-r0001` transports unchanged decoded leaves and all 60
independent chunk receipts; its checker needs no private bytes or game runtime.

[designed] `NativePreparedWatchedSession.fresh(input_json)` retains the exact
T60 preparation profile and moves its tracked image into the compiled caller.
It admits only support matching the unchanged incoming witnesses retained in
`records/T61/incoming-r0001`; a missing subset still refuses at its first unknown
read. `tools/fresh_watched_inputs.py` pins ten original T68 leaves, authenticates
each independent pair, reconciles overlapping requests and derives the incoming
fixture. No expected tick, action, score or final state seeds native memory.

[confirmed: T66 income inputs; original1998:0299] Current fixture kind is a
typed incoming field separate from raw fixture flags. The continuing image loads
both from preparation inputs and rejects conflicting support. [derived: original
1B55:142B..153F] The exact fresh week1/stage1 title path uses the existing
output-only string helpers; week<23 excludes its special1334 branch. The
presentation projection admits this case with the same caller, stack and output
address guards as the independently measured week6/stage0 case.

[designed] `tools/replay_fresh_watched.py` imports T67 only after archaeology's
full public checker accepts the independently repeated original return. Its
public reference checker pins the complete indexed stream, both observer starts,
the repeated completion and every chunk receipt. The replay compares all named
ticks (including phase/clock fields), ordered RNG draws, numeric player actions,
final state and actual return. Python API replay also checks that observations
do not mutate state and that finished sessions reject further execution.

```sh
python3 tools/fresh_watched_inputs.py --check
python3 tools/test_fresh_watched_inputs.py
python3 tools/test_fresh_watched_reference.py
python3 tools/replay_fresh_watched.py --check
python3 tools/replay_fresh_watched.py --replay --python
```

These checks establish the bounded caller contract. Campaign result persistence,
week advancement, arbitrary edited lineups and desktop campaign-match wiring
remain separate work.

## Actual campaign match in the desktop candidate (T62)

[designed] The desktop candidate now sends the active supplied campaign to a
separate owned worker. PLAY GAME admits only the unchanged initial campaign;
edits, pending moves and foreign fixtures refuse before execution. Its request
projects owned roster/player/fixture fields into T61's exact fresh preparation
input and retains the authenticated supplement. This is the supplied original
match stream, not general seed or edited-XI support. Existing exhibition controls
remain separate. Cancellation kills and reaps the worker; generation checks
discard stale completion. A refusal or cancelled preparation does not change the campaign or its save.
[designed: T65] Full-time acknowledgement records the computed result in memory; F7 saves it.

[confirmed: T65 accepted decoders; T62 display-name export] The campaign match
uses 36 narrowly decoded player names from the supplied SAVE1 and ENGL-95 data,
authenticated against the exact historical T65 decoder versions. The older
exhibition metadata belongs to another league file and cannot identify PSG.
`desktop/faithful/export_match_names.py --check` authenticates the public catalog
and joins managed player names to the owned campaign without private bytes.

[derived: T67 numeric goal events] Preparation order does not identify the live
score columns. The display maps computed native event club/side identities to
the managed-club-first header; per-goal tests verify score changes against their
scorers. Native snapshots, draws, actions and final state remain unchanged.

The prototype presents pitch positions, detailed named actions, commentary
history, bench pause, halftime and full time. [designed: T65] Full-time acknowledgement records the actual managed-club-first score
against the exact pre-match campaign request. The main status line shows the recorded result.
F7 saves it, and a fresh-process native reload retains it. The completed fixture refuses a
second launch. Weekly progression and additional match admissions remain open. Both desktop candidates retain their shared controller/renderer; this
does not select the production toolkit.

## Native result transaction API

[designed: T64] `Campaign::match_ticket` captures a validated campaign request. A terminal
native result can be recorded with `record_match(ticket, score, "0AB9:EBE2")` only while the
live campaign exactly matches that request and the fixture has no result. The score is ordered
managed club first, as in T61/T62's accepted native presentation. Recording increments the
revision once and retains fixture/season/week identity, request revision/digest, score and actual
return in `played_fixture`. Duplicate/stale/foreign/unfinished completions refuse atomically.
The optional field is omitted for unplayed campaigns, preserving earlier native saves.
Existing atomic storage preserves this receipt across reload, including in a fresh process.

This API stores native output; it does not implement original save-format writeback or original
post-match/week effects. Cash, players, fixture scheduling and week remain unchanged.

[designed: T65] The desktop captures the ticket before spawning its campaign worker.
Foreign clubs, incomplete output and stale generations refuse. Cancellation discards the
ticket; exhibition has none. Only completed native playback acknowledgement can post a result,
and the live campaign must still equal the request. Returning to the menu records the score;
F7 persists it through the existing atomic native save. The full-time screen distinguishes
this acknowledgement from saving, and the main status line retains the recorded score after
a fresh-process reload. Loading clears old playback/request state. Recorded fixtures refuse
replay with a complete bounded message; advancing to a new fixture awaits week progression.

[confirmed: archaeology T69/T72@f646ac2; native T66] The exact original keyboard exchange of
Pearce/Hendry has a separate pinned preparation API, `NativeEditedWatchedPreparation`.
Its importer authenticates both original preparation captures and both repeated incoming-witness
groups before retaining the decoded evidence. Public byte pins and the catalog manifest preserve
that proof. Only the three eligible before values enter preparation; later computed income is
an assertion. The existing supplied career-data boundary remains supplied data, not a newly
implemented career selector. Native preparation compares all eleven original boundaries, all258
ordered RNG draws and every first watched-entry field in one computed image.

[designed] This API has no step/run/full-match method. The unchanged/exhibition constructors,
continuing fresh caller and desktop campaign admission retain their existing guards. The exact
edited case is explicitly tested to refuse continuing caller and desktop admission. Full original
completion, independent repeat and native full-match parity are separate gates; this task does not
enable edited lineups in the desktop or advance a week.

Public checks: `python3 tools/test_edited_preparation.py` and
`python3 tools/replay_edited_preparation.py --replay` (release PyO3 build). Original re-import uses
`python3 tools/replay_edited_preparation.py --import-from <accepted-archaeology-checkout>` under
an environment with the research dependencies; existing source/fixture paths refuse overwrite.

[confirmed: archaeology T71@011a341,T73@230f8f1; native T68 verification-r0001]
The separate `NativePreparedWatchedSession.edited` now continues the exact edited preparation
through the complete original match:3,970 ticks,170,212 ordered draws,869 actions,all final
fields and actual return0AB9:EBE2 match the independently reproduced source. The133 selected
decoded reference leaves retain byte pins and all63 independent chunk receipts. Accepted source
merge identities are required before official import/verification; candidate mode stays explicitly
provisional. Engine observations remain assertions,never imported state.

[designed] This bounded profile uses2,059 independently witnessed before bytes,including the
complete declared32-byte character-classification bitmap. Five overlaps match T72;27 additional
T73 bytes close the reached lookup gap. Owned state domains and unknown-read refusal stay
strict. The old fresh/exhibition constructors retain their exact guards. Ended/failed sessions
refuse further execution;read-only inspection preserves state. Desktop edited admission and
week/cash/table progression remain separate tasks. T66's preparation-only API remains available.

Public checks: `python3 tools/test_edited_watched_reference.py` and
`python3 tools/replay_edited_watched.py --check`; replay uses the release PyO3 build with
`python3 tools/replay_edited_watched.py --replay`. Neither needs original game assets. Official
immutable verification requires a clean committed producer and a new `--record` directory.

## T118 the quick-result match engine

[confirmed: archaeology F07/F12–F23, T12/T13/T16/T21/T36; T100/T119; T123 and T102]
The prepared quick match now runs from the same admission as the watched session. Watch off is
the admitted setting: the league preparation already carries `CONFIG+0xF2=0`, while the supplied
fresh preparation was captured with Watch on, so the quick constructor clears only that gate
before setup; every other supplied byte is retained. Setup performs the original 258/259-draw
bootstrap (255 `1A01`, one `8750`, two `1B55:27B1`, plus the `1B55:28C2` week draw when present),
writes the quick-start `D074/D075/D0B8` state and enters DD02. The 0CFE chance count is the T12
reference datum 8; the preparation snapshot does not export the cell.

[confirmed] The friendly admission (T66 fresh preparation, final setup seed 49333) plays 92 steps,
5,595 DD02 draws and 258 setup draws — the T06 match span of 5,853. It ends Blackburn130 0
P St Germain17 2 with goals at 27 and 45 scored by player records 333 and 325, exactly the T12/T13
step corpus for that match; its four minute-57 substitutions produce the corpus's step-58 player
set. The T49 screen shows the same 0-2 at 27/45 (D Bravo, J Cobos).

[confirmed] The league admission (T100/T119, final setup seed 18521, 259 setup draws) plays 92
steps and 5,493 step draws. It ends Newcastle122 2 Blackburn130 0 with goals at 29 and 33 by
players 2429 and 2426, and substitutions 2434 for 2427 and 2423 for 2435 at minute 57 — the exact
player records in T123's original league action stream; the match-relative draw cursor is 5,493 at
full time in both. T102's board names those records R Fox, S Howey and the substitutions Clark
for Venison and Watson for Albert; player *names* are the renderer's lookup, not engine state, so
the engine check compares the original player records and minutes.

Public checks: `python3 tools/replay_quick_match.py --check` prints `PASS`;
`--replay` prints both results, scorers and substitutions. The Rust tests are
`engine/tests/quick_match.rs`. The watched caller/session, the week transaction, table/cash
progression and the desktop flow remain outside this engine.

## T119 the desktop quick-result league week

[confirmed:archaeology T100/T102/T123; native T117/T118] The committed late-season league save
(`Campaign::initial_league`, `desktop/faithful/fixtures/league-week28.json`) loads through the
ordinary path. Game configuration (management item15) exposes the original's six switches; only
Watch match changes, and the league preparation refuses while it is on (the watched league match
is not presented in this build). With Watch off, the desktop computes the T118 quick match in
process and stops at the game's own halftime boundary: Newcastle Utd 2 Blackburn R 0, R Fox 29,
S Howey 33, 36,986. Space resumes to full time; the substitution panel shows Clark on for Venison
and Watson on for Albert (player records 2434/2427 and 2423/2435). Enter posts the witnessed T108
week: cash 1,691,393, week 54, the recorded result bound to Newcastle Utd and the following Chelsea
fixture slot 55.

[confirmed] The display names are the archaeology T117 display-name milestone, save id = 1995
league pool index +1, committed as `desktop/faithful/assets/league-match-names.json`. The played
league table/results *display* remains T116/T104's unplayed/played screen integration; the table
row itself is T104's model, already reproduced by T108's week.

Public checks: `python3 desktop/faithful/check_quick_week_records.py records/T119/window-r0007.json`
and `python3 desktop/faithful/quick_window_check.py ...` under a real X11 display. Engine tests:
`desktop/faithful/tests/league_quick_match.rs`.

## T120 the played league table and results

[confirmed:archaeology T102/T103/T104] After the T119 league week, management item 6 shows the
played round-28 table in T104's captured order: Newcastle Utd 45, Blackburn R 2nd with P28,
home 8/3/3, away 9/1/4, 60/35 and 38 points; item 7 shows the round's eight results, including
Newcastle Utd 2v0 Blackburn R. The rows come from `league_table::LeagueRound` and
`OrderWeek::captured(28)`; nothing is hardcoded and no other week or points rule is claimed.
Division One and the unplayed campaign keep T116's zero rows and empty-results notice unchanged.

The committed post-week save (`desktop/faithful/fixtures/league-week28-played.json`) is produced by
`campaign/examples/league_played_save.rs` through T108's transaction. Public check:
`python3 desktop/faithful/check_played_league_records.py records/T120/window-r0003.json`; the
real-X11 harness is `desktop/faithful/played_window_check.py`. Engine tests:
`desktop/faithful/tests/league_quick_match.rs`.

## The watched league match is faithful (T124)

[confirmed:archaeology T124, 2026-11-28] The original watched league match is now
captured in full and agrees with the native watched session on **every action and the
final score**. The capture (T100 preparation state, `config+F2` watch flag, the watched
match PIT divisor 1024) runs to `0AB9:E1F2` with **3,880 ticks, 170,933 draws and 839
accepted actions**, final score **`[2, 1]`**. The native watched session emits 839
events over the same 3,880 ticks, returns `0AB9:EBE2` and finishes `[2, 1]`.

Every action matches on code, player, secondary, side, club, minute and tick, from the
tick-11 kickoff to the tick-3826 full time; the draw cursors differ by a constant 259,
the setup-draw offset. The goals are identical — 56' player 2584 (club 130, side 0),
79' player 2426 (122, 1) and 83' player 2436 (122, 1) — and **neither watched stream
has a substitution action**. The quick path's 57' substitutions (2434 for 2427, 2423
for 2435) are quick-only. The final D086/D087 pair is `[2, 1]`; the native `live_goals
[1,2]` is the per-tick D0C4/C5 order, not the scoreboard order.

T123/T102 are the **quick (Watch-off)** path: 7 dispatcher actions, 2-0 and 20,734
draws. The earlier "2-1 against 2-0" was therefore a quick-vs-watched path difference,
not a watched-engine divergence. The watched league presentation's evidence gap is
closed; the desktop still refuses it in `controller.rs`/`timeline.rs`, and delivering
that presentation is a bounded native follow-up, not a fidelity investigation. The
watched result is **2-1**, in the final board's order.

[review #244] `python3 tools/compare_league_actions.py` remains the quick-vs-watched
gate: it aligns the T123 quick dispatcher record with the native watched match and
`--check` pins the first path difference (score change 0: quick `[1,2]` at 29' against
watched `[1,0]` at 56'). The watched-vs-watched parity is archaeology T124's
(`runs/T124/**`, `traces/T124/**`, `findings/F124.md`).

## The witnessed purchase and its week (T127/T128)

[confirmed:archaeology T125/T126; `findings/F125.md`, `F126.md`] The original's one recorded
purchase is **J Gould**, save id **2118**: age 26, current/club position 0/0, condition 20,
individual instructions 17, status 0, from Coventry City (club 106) into Blackburn's first-team
roster **slot 18** (0-based; Coventry's slot 17). Only the club byte changes in his record. T50
shows the contract's terms — fee **370,000**, signing-on fee **37,000**, wage **740**, length
**1** — and a bid of **70,000** refused.

`record_purchase` accepts exactly that row and those terms on the shipped state (week 0, 452,000
available, the player absent, slot 18 empty) and **changes no cash**. The charge posts at the
week's **completion**, as the original's statement does: Players bought 370,000, Contracts
37,000, Player salaries 58,060 (740 over the no-purchase 57,320), Staff salaries 4,200, Ground
maintenance 7,750, Gate receipts 38,761 → total out **477,010**, funds **13,751**. The three
purchase lines are the whole difference: `477,010 − (370,000 + 37,000 + 740) = 69,270`, the
plain week.

The roster/player invariant is extended by exactly that one id and no other. A foreign id, a
missing source id, another player, price, signing-on fee, wage, length or slot, a second
purchase, a purchase beside a scout hire, or a week completed without the staged charge all
refuse before any state change; `validate_purchase` re-derives the row, the slot and the posting
from the pinned fixtures on every decode. Recorded and left unexplained: after the purchase,
Coventry's vacated slot 17 holds id **3455**, which appears in no baseline roster (`F126`); it is
not modelled.

## The witnessed scout hire and its week (T129/T130)

[confirmed:archaeology T52 `runs/T52/session-r0001`, W049/W050] The one recorded staff hire is
**Z Szulc** of Katowice, Poland, rating Vigilant, cost per game **516**, signing-on bonus
**29,928**, replacing **T Parkes** as the scout. The browser's other scouts are recorded only as
refusals — `Pezzotti is not interested in joining you : hit any key`, and the same text for
Cuccureddu and Salvioni — so no willingness rule is inferred.

The hire itself changes **no cash** (funds stay 452,000); the week then posts the bonus as
**Contracts 29,928** and the staff line as **4,236** (T125's no-hire baseline is 4,200, so the
hire adds 29,928 + 36), giving total out **99,234** and funds **391,527**, once. Another
candidate, other terms, a second hire, a hire beside a staged purchase, the plain week (69,270),
the purchase week (477,010) and a foreign following fixture all refuse with no state change; the
recorded hire is re-derived from the pinned fixtures on decode.

The displayed **cost per game 516** is not the +36 staff delta. Both are witnessed; their
relation is not, and nothing treats 516 as the weekly charge. Establishing it needs a second hire
week or the static wage routine — an open research question, not a native rule.

### The staged week completes with its own receipt (T135)

[designed:T135] `WeekReceipt::for_campaign` in `desktop/faithful/src/week.rs` gained the staged
branches: a witnessed purchase staged or posted makes the week return the **purchase week's own
receipt** (players bought 370,000, contracts 37,000, player salaries 58,060, staff salaries
4,200, ground 7,750, gate 38,761, total out 477,010, funds 13,751) and a witnessed hire the
**hire week's own receipt** (contracts 29,928, staff salaries 4,236, total out 99,234, funds
391,527) — each digest-pinned in `assets/purchase-week-receipt.json` /
`assets/hire-week-receipt.json` and bound to the campaign's `PurchaseWeek`/`ScoutWeek` fixtures.
The window's completion therefore posts the witnessed movement (`record_week_completion`'s
staged dispatch accepts exactly it) and the full witnessed campaign line completes end to end.
The plain week, the Sevilla week and the league receipts are unchanged; both modifications
staged together remains unwitnessed (the plain receipt stands and the campaign refuses the
movement), and the purchase/hire weeks' transfer-news rows are unwitnessed (T125/T129 recorded
no news screen) so the receipts carry none.

## The history chapter's recorded screens (T131)

[confirmed:archaeology T53 `runs/T53/session-r0001`, W043/W044/W045] The management menu's three
history entries render what the supplied save witnesses. **Statistics** and **Seasonal history**
open their recorded refusal notices — `Not available until after league match #4 : hit any key`
(step-0013) and `No history available until a full season is completed : hit any key` (step-0023)
— dismissed by the next key with the item still selected. Both texts stay true in every state the
campaign can reach: its league counts never reach match #4 (the witnessed weeks complete the
schedule) and no completed season is reachable.

**Player/team history** opens the recorded empty `PLAYER TRANSFER HISTORY` page (step-0016, footer
`↑↓-more   ◄┘-team histories   Esc-exit`); Down leaves it empty. Enter opens the team histories
browser, which draws the three recorded panels verbatim — Blackburn R, Manchester Utd (Down),
Aston Villa (Right, DIVISION ONE) — with the career values the capture shows (A Shearer 33,
N Marker 111; B McLair 121 and 204; D Atkinson 57, P McGrath 184) and zeros everywhere else,
because the supplied save has played no league match. Movement follows the capture's own moves and
their reverses; every other direction and club clamps, and Escape returns to management with the
item selected.

The page and browser are admitted only at the capture's state — week 0 with no purchase and no
hire staged; a played week or a staged modification refuses with a stated reason. The panels'
season values after a played week and the transfer row of the witnessed purchase are unwitnessed,
and the fixture's zeros are the recorded pre-season values, not derived season state.
`fixtures/history-screens.json` is pinned line for line to the six T53 records by
`desktop/faithful/import_history_screens.py --check` at b815a52.

## The full lists in the window (T133)

[confirmed:archaeology T132 `runs/T132/session-r0003`, F127/F128] The market's DOMESTIC list and
the staff browser's Scouts pool render their whole witnessed extents. The market scrolls its
window over all **77 rows** (T128's recorded twenty are the first, unchanged; the window trails
the cursor's bottom edge the way the capture's viewport followed it) and clamps at both ends; a
bid on any row but Gould's still refuses — only his terms are recorded. The Scouts pool browses
all **200 entries** (A Cuccureddu…D Harmon, twenty to a window): Szulc keeps his recorded answer
and the hire at row 50, and the footer advertises `Enter: SACK T Parkes` on the incumbent's own
row, where the original's footer reads `◄┘ - SACK Parkes` (T132, S054-scouts-down-37); the
incumbent's dismissal question itself is unwitnessed and Enter refuses. The role keys stay as
T130 modelled them: Insert forwards with wrap is witnessed on all four of its edges; Delete
backwards is [designed], matching T132's Scouts→Physios edge but not T52's Physios→Scouts edge —
the divergence is recorded in F128 rather than re-modelled.

`fixtures/market-domestic.json` and `fixtures/scouts-pool.json` are pinned to the T132 session at
`004e051` by `desktop/faithful/import_full_lists.py --check`, which re-verifies the walks'
continuity and cross-checks T128's viewport and T130's candidate before writing. CI fetches the
pinned commit and re-derives both.

## The FOREIGN tab and the full staff pools in the window (T138)

[confirmed:archaeology T137 `runs/T137/session-r0003`, F131] The market's \`←→-leagues\` switch
is delivered: Right enters the **FOREIGN tab's 94-row list** (M Lipcak…P V Hooydonk — T50's
witnessed twenty-row fragment is its first viewport), Left returns to DOMESTIC, the window
scrolls one row per Down with both ends clamping, and further leagues stay refused as
unwitnessed; a bid on a FOREIGN row refuses (only Gould's terms are recorded). The staff
browser browses all three pools at their full witnessed extents — **Assistants 200**
(N Pezzotti…M Tero), **Physios 200** (S Giunta…A Marshall), **Scouts 200** (A Cuccureddu…
D Harmon; Szulc's hire at row 50 and the incumbent's sack advertisement at row 38 stand) —
every list scrolling one row per Down with both ends clamping. The role switch keeps T130's
model (Insert forwards with wrap; Delete backwards) with the **slot cursor carried across
roles**, as T137's records witness, and its unwitnessed edges stay as F128 recorded them.

`fixtures/market-foreign.json`, `fixtures/assistants-pool.json` and `fixtures/physios-pool.json`
are pinned to the T137 session by `desktop/faithful/import_foreign_and_pools.py --check`. The
staff pools' membership randomises per game boot (F131): the fixtures pin the witnessed boot's
instance, and a member present in one boot (V Di Palma, Assistants index 10) can be absent in
another (T52's recorded page) — the extents are the stable witnessed quantities.

## The Other-teams browser in the window (T140)

[confirmed:archaeology T139 `runs/T139/session-r0010`, F132] The management menu's Other-teams
slot opens the browser (the witnessed fourteen-Down route) on the Premier division at Blackburn
R. Both walked divisions' club lists hold **sixteen clubs** and **wrap at the Down-16 list
ends** (the Down at the last club returns to the first — the confirming no-key polls); the
witnessed Right/Left switch moves between the divisions **preserving each division's cursor**
(Left from Division One lands the Premier at Blackburn R); further Rights and Left at the
Premier refuse as unwitnessed. Per selection the middle panel renders the club's information
(formation, the FIRST TEAM AVERAGES, the RATINGS bars, the TEAM VALUE digits, the TACTICS
block) and the right panel its **full squad** (FIRST TEAM and SUBS with position letters) —
the thirty-two walked clubs. The Insert's club view renders Manchester City's recorded fields
(Name, Strips, Country, League, League position 1, Stadium capacity 28000, Support huge) and
refuses elsewhere; the Space skills route stays the named follow-up (only City's six sampled
players are recorded); `Esc-exit` returns to the menu.

`fixtures/other-teams.json` is pinned to the T139 session at `fbf5cfc6` by
`desktop/faithful/import_other_teams.py --check`, which re-verifies the walks' continuity and
the two wraps and cross-checks the Premier list against the committed T53 fragment before
writing. CI fetches the pinned commit and re-derives it.

## The statistics screen and the cup week (T144)

[confirmed:archaeology T143 `cup-week-r0001.json`, F133] The campaign's schedule gains the
League Cup Round 1 after the third league week (the witnessed sequence: three league weeks,
then the cup as the fourth played fixture - F133's unlock condition). `record_cup_week` pins
the witnessed 3-0 (T Gale 5', M Atkins 13', T Sherwood 47') and refuses deviations. The
Statistics menu slot shows the W043 prerequisite before the fourth played fixture (Space
dismisses) and the populated screen after it: the top scorers (the recorded goal events - the
cup's three; the league scorer attribution is the named follow-up), the team league statistics
and the current form rendered from the pinned evidence (the recorded rows; the naive Worst
attack tie recorded as the G12 quirk). Down/Enter advance the division, Up/Delete return,
Escape exits.

## The watched route's goal-event capture (T145)

[T145] The watched league route now records its result's goal events. At full time the league
branch of the result record harvests the playback timeline's `goal` events: the scorer's
display name resolved through the campaign's players and the witnessed league metadata (an
unwitnessed identity records by its id — `#2436`, the timeline's own fallback; fabricated
names would be dishonest), the minute from the engine event, the scoring club from the
scorer's own timeline club (the campaign id space; the view constructor enforces it), and the
events pass to `record_league_watched`. The witnessed watched match commits G Le Saux 56/130,
S Howey 79/122 and `#2436` 83/122 on `league_played.scorers` — the league matches' goal
events join the cup's in the campaign's records. The capture is mutation-proven (minutes +1
refused) and shown to fail against the delivered empty capture. The top-scorers panel's data
source (the recorded evidence rows versus the campaign's own goal events) stays the owner's
design question.

