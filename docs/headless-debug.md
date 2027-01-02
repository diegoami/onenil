# Local watched-match evaluation

[designed: #632] The Python feature exports `NativeDebugWatchedSession` for the
local evaluator. It starts the existing prepared watched caller and retains its
real halftime stack. The original prepared-session constructors still serve the
desktop and web paths. The evaluator takes the existing admitted fixture inputs
and an explicit rules profile. It does not open a campaign or write fixture data.

The bundled friendly fixtures use Blackburn and PSG (club IDs 130 and 17).
The bundled league preparation uses Newcastle and Blackburn (122 and 130).
The lab uses those preparations as self-contained original and expanded watched
routes. They run through the native watched match return, without driving a
season week or requiring a copy of the original executable.

[derived: F346/F373] A halftime request resolves a club ID against the retained
match, checks the live outgoing scene and the admitted bench slots and applies
the native replacement completion routine at `0AB9:AEB8`. It operates on a
trial image until the scene, spent allowance, departed status and opposing
club state check out. It leaves management control with the engine between
decisions. F160/F162/F200 determine eligibility. The original competitive
keeper allowance is reported separately from the outfield counter.

[designed: T292] The season and local evaluator share the competitive reserve
limit and the expanded allowance calculation. The competitive route disables
the original separate keeper allowance. The friendly route counts the eligible
reserves. Native gameplay owns all subsequent decrements.

The evaluator's official result is the prepared caller return `0AB9:EBE2`.
Match-week publication and official shot totals are outside this adapter.

```sh
cargo test --manifest-path engine/Cargo.toml --locked --lib watched_compiled::prepared::debug::tests
cargo test --manifest-path season/Cargo.toml --locked
```

## Setup and tactical reads

[derived: F335/F373] At the initial setup checkpoint, a script can
select an eligible same-role reserve for either club. The engine rebuilds the
scene through `0AB9:8663`, checks that the other club is intact, and keeps
the substitution allowance for play.

[confirmed: F230/F333/F550/F636] The evaluator accepts the native team
instruction rows and the individual instruction rows for players in the live
XI. A player's individual choice is explicit on or off, or follows the team's
instruction. Kickoff, first live tick, interval, first resumed tick and the
native result report effective instructions. CPU play can subsequently
overwrite a value.

[designed] A scenario can explicitly select a synthetic seed at the zero-tick
boundary. All later draws belong to the same native watched engine. The
existing static numeric support witness supplies additional unknown table
cells on the synthetic entry. No scores, event codes or in-progress state are
accepted as input.

[confirmed: F383/F635] Attempts and on-target counts are the watched statistics
board counters. [confirmed: F636] The headless notice lets an offered
substitution expire by default. A refusal to leave a mandatory screen is a
native failure if no valid continuation is available. The lab records such
failures independently of successful results.

## Substitution notices and a synthetic keeper injury

[confirmed: F636 §1] A script can queue a bench exchange for a club at a
specific native substitution notice tick. The hook runs after the
`0AB9:6A7A` notice returns and before `6BB7` processes its answer. The
readback includes the offering club, clock, score, eligibility and allowance.
The exchange uses the same native completion routine as the halftime
transaction. A request at an unreached notice is reported in the receipt.

[derived: F395] The local fresh preparation also admits a declared
already-injured starting goalkeeper. Play waits until a fit keeper is
selected. The unavailable goalkeeper moves to the bench and reduces the
number of eligible reserves. The scenario begins with the injury in place
and does not emit a live injury event.

[confirmed: F636 §1] A required goalkeeper offer stops with a specific
diagnostic if no legal replacement is queued. A rejected action leaves
the native XI and allowance intact. The optional prepared-match fixture
can set the live keeper's fitness at a declared, already-pending native
injury stoppage. The native availability check then decides whether the
offer is mandatory. The fixture does not insert an event or change the
clock. The Lab runner exercises this on Blackburn–PSG seed 17 at tick
3532 with a valid keeper, an outfield replacement, and an unanswered offer.

## Starting roles and marking

[derived: F324/F335/F457] The local setup can assign a current outfield role
and rebuild the lineup through the native sorter. It preserves one keeper
and the native limit of three players in an outfield role. A starter change
from the admitted bench fills the chosen slot's role.

[confirmed: F283/F382/F647] Team instruction row 8 runs the native marking
assignment after a change. Individual marking can follow the team, protect
a zone, or select an eligible opposing outfield player. The setup and
halftime projections include the live target and player status.

[derived: F335/F380/F673/T292] A script can exchange an existing match-bench
slot with an eligible reserve outside the match bench. The selected profile
recalculates the allowance before kickoff. Registration outside the fixture's
club squad remains separate.

## Watched cup week and season publication

[confirmed: T210] The season example replays a watched cup week in memory
after 40 quick weeks from the authorized original save. It traces both
extra-time halves and the shootout. A script can enter the human club's
native penalty-order screen keys. The other club and all other prompts use
native decisions. The worker checks the calendar score and advancing club,
then reloads the serialized season in memory and checks both again.

```sh
cargo build --manifest-path season/Cargo.toml --release --locked --example debug_cup
./season/target/release/examples/debug_cup --debug /path/to/One-Nil96 original native
./season/target/release/examples/debug_cup --debug /path/to/One-Nil96 original down,return,up,return
```

With a configured Cargo target directory, use its `release/examples/debug_cup`
instead. Both `original` and `expanded` run through the season match-week
caller. The source save, league and executable are read only.

[confirmed: F276] The watched extra-time callers use the native team
screen. The cup worker accepts an optional `starter-slot:reserve-slot`
exchange before the first extra-time half. It checks both clubs'
allowances at the end of regulation and on entry, records the pitch on
both sides of the team screen, and reads the first resumed frame. The
normal rules spend one outfield change for an accepted exchange. The
worker checks that the outgoing player stays off through extra time.

```sh
./season/target/release/examples/debug_cup --debug /path/to/One-Nil96 original native 2:13
./season/target/release/examples/debug_cup --debug /path/to/One-Nil96 expanded native 2:15
```

The same worker can act at the second extra-time team screen. Use
`second:starter-slot:reserve-slot` to spend a change there. Add
`second-exhausted:starter-slot:reserve-slot` after a first-half exchange
to exercise the native quota refusal. The exhausted script picks the
starter, acknowledges the quota message, and resumes. The receipt reads
the unchanged XI and allowance at the stop and in the first resumed tick.

```sh
./season/target/release/examples/debug_cup --debug /path/to/One-Nil96 original native second:9:14
./season/target/release/examples/debug_cup --debug /path/to/One-Nil96 original native 2:13 second-exhausted:9:14
```

For keeper-injury discovery, `newgame_sweep` can observe ordinary watched
careers with `--keeper-injuries`. It counts native injury events and reports
candidate replays by new-game clock index, week ordinal, player and match
clock. It reads the player’s live role and club at the native injury event,
before the engine takes the player off. A hit is a candidate until it has been replayed and the injured
keeper verified at the stop.

```sh
cargo run --manifest-path season/Cargo.toml --release --locked --example newgame_sweep -- \
  /path/to/One-Nil96/ENGL-95.DAT /path/to/One-Nil96/1-0.EXE 1 4 15 --keeper-injuries
```


The keeper sweep also counts native foul dispatches that include a keeper
as either participant. This distinguishes matches that never reach a
keeper injury opportunity from matches where the engine encounters a
keeper in a foul and settles it without injuring the keeper.
