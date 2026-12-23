# The human centre forward in watched matches

The owner reported that their centre forward never scored (CLAUDE.md, rule 18, departure 2). This page records what
the native watched match showed on that. Record: `records/centre-forward/isolating-r0002.json`, all 275 matches
(counts and digests only); `isolating-r0001.json` is the 260-match cut of the same runs.

## Result

[confirmed: `records/centre-forward/isolating-r0002.json`] Nothing measured shows the shot or what stops the ball
treating the two sides differently: the goals per marked shot show no difference.

[confirmed: the record; archaeology F20 and F334 for the routine] The one difference found in play that depends on who
is human is in the match's own decisions. After a goal `0AB9:A4F2` re-picks a computer side's strategy and skips a human
side (`A51A`). In the record's runs no key was pressed, so the human side never changed its strategy by hand.

[derived: the listing of `AEB8`, no finding cited yet] A replacement also does some things for a computer side only.

## Design

275 matches: 11 saves, 25 match seeds each, Watch match on. The match seed is overridden because the original seeds
every match from the game record (`0AB9:19CA`, F02 item 6).

- **A**: the save as it is.
- **B**: the same line-ups; from the match routines on, the club is not human and its opponent is.
- **C**: as B, but the read at `A51A` answers as in A.

The set-piece taker (`5902`) takes its computer path in every arm. The two counts were fixed before the run. The build
that does this is a local test build and is not in this repository.

## Counts

For the club that is human in A. Intervals are 95%, with the save as the cluster.

| | A | B | C |
| --- | --- | --- | --- |
| **All 275 matches** | | | |
| Marked shots by places 12 and 13, per match | 1.295 | 1.600 | 1.444 |
| Goals per marked shot | 0.326 | 0.354 | 0.336 |
| *The 260 with a goal in A* | | | |
| Marked shots by places 12 and 13, per match | 1.315 | 1.646 | 1.492 |
| Goals per marked shot | 0.344 | 0.372 | 0.353 |

Over all 275, A minus B: -0.46 to -0.12 (marked shots), -0.06 to +0.00 (goals per marked shot). A minus C: -0.31 to
+0.03, and -0.05 to +0.02.

The 275 are the main figures. The 260 were chosen by what happened in A (a goal was scored), which favours A a little.

So about half of the forwards' extra marked shots for a computer side go with `A4F2`. What is left is not
distinguishable from chance.

## Limits

- **Attribution is not a proof per match.** The first differing draw is set against the reads of the human flag that
  had answered differently before it. A read can change a state that shows many draws later.
  [confirmed: the record] In B, 197 of the 270 matches that differ have the read at `A51F` last. In C the first
  differences follow reads at `6B2F` and its callees, `1539` and the replacement.
- Reads of `DS:DCB9`-`DCBB` through a pointer would not be seen.
- The matches are states the original can play, under seeds these saves would not give them.
- Only the clubs of these saves, and weeks as they stand in them.

## Withdrawn numbers

Earlier figures from this work that must not be quoted:

- The first study of 1,300 runs varied the seed word of the save, which the original overwrites. It was 16 distinct
  matches repeated, not 25 per save.
- "A marked shot goes in as often: 44% against 43%, 48% against 54%" divided all goals by marks. With goals from marked
  shots only the rates over 230 seeded matches were 33% (human) and 35% (computer).
- The first flag test moved the human flag in the save, which also changed the club's line-up. It did not isolate the
  flag.
