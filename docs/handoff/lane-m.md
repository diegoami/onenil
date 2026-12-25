# Handoff, lane M (the newgame stops), 2026-12-25 ~08:20 UTC

[designed: T252] Written to be read without the session that did the work. The repository's rules are in `CLAUDE.md`
(nothing of the original game in git; PRs only with the owner's approval; merge commits, pinned to the full sha).

## The problem

A new game with Watch match on could stop in week 1 or later: `0AB9:1AE2` adds to a local nothing has set, and the
engine refused callers whose value it did not know (archaeology F544, F701, T709). Before the work 18 of 200 new games
stopped in week 1; on 6bf94f09, 13 of 200, about half within a season (only 27CE, 2BDF, 2F4C left refusing).

## Branches (no PR is open for any of them)

| Branch | Head | What | Gates on exactly that head |
| --- | --- | --- | --- |
| `task/T252-newgame-frame-word` | `91c7fd1f2687156036cb8571eb9a31469f60a5cf` | THE FIX for the owner: callers let through, stack depth, T712's dismissal byte, sweep tool, tests. Holds everything on main (`ad5362ac` merged into it would change nothing) | engine fmt; `cargo check` with `-Dwarnings`, all targets, and release tests for engine, campaign, season, desktop: all pass. NOT run on it: the sweeps (last run on 6bf94f09) |
| `task/handoff-lane-m` | this commit | the above plus this file, `season/examples/newgame_week.rs`, `tools/t709_compare.py`, `docs/handoff/way-a-experiment.patch`. Not for merging as it is | the example built and run; nothing else |
| `task/T692-blind-weeks` | `b715c988341ba1a8c76e343a8a574e82722b13c7` | records of native values stored before the original's were read (`records/`). Keep; not for merging whole | original-file check only |
| `task/T712-dismissal-byte` | `bf9498ee130b28292f00e531beb2f0464d34c611` | T712 alone; already merged into the newgame branch, so no PR of its own is needed | only `t181_managers` |
| `task/T694-position-keys` | `4e7e82c6e1eec5696534de9caf0de906c9be1a03` | obsolete (cherry-picked and merged through T202) | none |
| `task/T704-script-player` | `aa80ac83c04f6c9b6b01b240e3ce9da58c90fb72` | obsolete first player (superseded by main's `t704_player`) | none |
| `task/T252-mid-sale-values` | `412395cd3824035f783ba5464f196dc21990c468` | T698's values record, unmerged | none |
| `spike/T207-chain` / `-handover` / `-on-main` | `537a438f` / `64c47bef` / `e0684a60` | old throwaway spikes, pushed only so nothing is lost | original-file check only |
| `spike/cupwt-wip` | `8e9543d854cd276f4f56c54c62064ffd46079787` | unfinished instrumentation from an old worktree | original-file check only |

Merged and done: #537 to #542 (among them the T704 player and the records as compared).

## `1AE2`'s unset word on the newgame branch

`engine/src/watched_compiled/compiled.rs`, `fn unset_word` (the `match ret` from about line 700; `ret` is the return
address of the call, the word is at stack offset `at = BP - 4`).

- Let through, confirmed by runs: `150C`, `DC7D` (second call of a pair), `37BC`, `37D1`, `37E5`, `37FA`, `1C00`,
  `41A7` (the stack stands at the original's base).
- Let through with a value typed for the harness's load base [designed]: `DC71`, `41F8`, `14FF` (docs/season/T174.md).
- Let through as [derived: F701]: `4877`, `48B1`, `4889`, `48C3`, `49A5`, `49F3`, `55CE`. Since then `48B1`, `48C3` and
  `49F3` were seen in the original's run of new game 6: their comments and docs/season/T174.md can say [confirmed].
- Refused: `27CE`, `2BDF`, `2F4C`, `497A`, `82DA`, `8302`, `8256`, anything else.
- Per the planning session (07:20, from the run of game 6): `27CE`, `2F4C` and `2BDF` by way B are CONFIRMED as the
  engine's stack holds them, with the depth per half. They are not let through yet.

Stack depth at `7C3F`'s entry against the first half: second half -6 (confirmed, game 93), extra time +4 both halves
(derived, T268, measured with Watch off; a watched extra time was never run). In `engine/src/watched_compiled/native.rs`,
`run_observed`, `let base`.

## Next steps, in order

1. `2BDF` way A (`2BC6` reached through `5D4D`'s call; the call chain holds `0x5D50`). The word is a saved `BP`, in every
   recorded case the slot's address + 34 (`3E70h` first half, `3E6Ah` second). PROVEN as an experiment: with
   `docs/handoff/way-a-experiment.patch` and `WAYA=1`, games 93 and 176 equal the original to the image, and game 93's
   3,181 match entries are equal one by one. Missing: WHICH routine pushes that BP (a write hook in archaeology; planning
   suspects a routine called under `734C` or its caller whose frame the engine does not push). The honest fix is to push
   that frame in the engine; the rule `at + 34` in `unset_word` would be [derived] and needs the owner's or planning's word.
2. Then in `unset_word`: let `27CE`, `2F4C` through (add to the `return Ok(())` arm) and `2BDF`: way B as the stack
   holds it, way A as step 1 decides. Update the test `a_caller_with_no_checked_word_stops_the_run_with_its_return_address`
   (same file, about line 1570) and docs/season/T174.md; note `497A`, `82DA`, `8302`, `8256` as never met and refusing.
3. Full gates; then the sweeps without the survey: week 1 of 200 new games and 40 seasons. Nothing may stop but
   `0AB9:D29E` (a refused line-up asks the player: headless only, the window shows the screen).
4. Compare games 1 and 2 when the original's land: native's values are on `task/T692-blind-weeks`,
   `records/T709/native-newgame-week1-r0004.json` (m = 1: 177,340 draws, `0fddc825…`; m = 2: 194,467, `098b379b…`).

## Private inputs (never in git)

- `.cache/One-Nil96/` (`1-0.EXE`, `ENGL-95.DAT`, `SAVE1.1-0`): `python3 tools/artifacts.py pull` (rclone `onenildrive`).
- `.cache/saves/new-season/`, `.cache/saves/league8/`: the corpus saves.
- Drive `onenildrive:oracle/career-r0004/week-N.1-0` (N = 1 to 58): the committed career's saves, digests in
  `records/T210/career-r0004.jsonl`.
- Drive `onenildrive:oracle/T709/`: start images of new games 1, 2, 6, 93, 176 and the two budget-stop weeks.
- Drive `onenildrive:oracle/lane-m-scratch/`: the session's throwaway analysis scripts and patches (not needed).
- The original's logs: onenil-archaeology branch `task/T709-weeks-T267`, `runs/T709/newgame-m{06,93,176}-r0001.json`.
  Do not open its values for a game whose native values are not yet stored.

## Commands

From the repository root; `O=$PWD/.cache`.

    # week 1 of new game m, or the next week of a save (Watch on)
    (cd season && cargo run --release --locked --example newgame_week -- $O 93)
    (cd season && cargo run --release --locked --example newgame_week -- $O save <week-(N-1).1-0>)
    #   the committed weeks: for N = 2..58 the printed image must equal week N's digest

    # the way-A experiment and the entry-by-entry comparison
    git apply docs/handoff/way-a-experiment.patch
    (cd season && WAYA=1 ENTRIES=1 cargo run --release --locked --example newgame_week -- $O 93 2>/tmp/e93.err)
    python3 tools/t709_compare.py <archaeology>/runs/T709/newgame-m93-r0001.json /tmp/e93.err
    git checkout -- engine

    # sweeps: <first m> <last m> <weeks>; --survey goes on past refusals and counts every unwritten word per caller
    cd season
    cargo run --release --locked --example newgame_sweep -- $O/One-Nil96/ENGL-95.DAT $O/One-Nil96/1-0.EXE 0 199 1
    cargo run --release --locked --example newgame_sweep -- $O/One-Nil96/ENGL-95.DAT $O/One-Nil96/1-0.EXE 0 39 58
    cargo run --release --locked --example newgame_sweep -- $O/One-Nil96/ENGL-95.DAT $O/One-Nil96/1-0.EXE 40 51 232 --survey

    # the gates CI runs
    cargo fmt --manifest-path engine/Cargo.toml -- --check
    for c in engine campaign season desktop/faithful; do
      RUSTFLAGS=-Dwarnings cargo check --manifest-path $c/Cargo.toml --locked --all-targets
      (cd $c && ONENIL_ORIGINALS=$O cargo test --release --locked)
    done
    python3 tools/check_originals.py --research-root <onenil-archaeology>

A full week-1 sweep of 200 takes about 5 minutes, 40 seasons about an hour, on 4 cores. The build directories of the
four crates take about 20 GB; a full disk once made the sweeps end silently with empty output.

## Uncertain

- Extra time's +4 has not been compared with a watched extra time of the original. The committed weeks with extra time
  and shoot-outs stay equal with it, but none of them may read an unwritten stack address there.
- The values for `14FF`, `41F8`, `DC71` depend on where DOS loaded the game; another PC's original may differ.
- `compiled procedure budget exhausted` cannot happen with a player at the keys; an unattended run at a refused line-up
  stops with "the team screen waits for a key" (more than 12 `PLAY GAME` presses in one engine run; the number is a
  [designed] guess that no legitimate half reaches in any test or sweep so far).
- The planning session's T710/T712 account of the dismissal byte is ported; games 21 and 29 pass week 58 with the
  survey on, but were not compared with the original.
