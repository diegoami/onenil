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
