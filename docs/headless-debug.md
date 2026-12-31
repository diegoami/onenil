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

[derived: F335/F373] At the zero-tick preparation boundary, a script can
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
