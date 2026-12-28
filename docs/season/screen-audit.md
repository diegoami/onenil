# Screen audit: every show, ask, tell and key wait, against the window (T204)

`onenil` `e592121e` (after #581–#608), 2026-12-28. No code was changed. The table is [screen-audit.tsv](screen-audit.tsv), one row per call site.

## Method

- Call sites come from the 95 source (`openonenil95` `fd90f73`, `src/tp7`), mapped to 96 addresses by its `edition-delta.tsv`. 96 decides: a difference rests on archaeology's findings where there is one, else on the 95 source, and the row says which.
- The window was the real binary under Xvfb, driven by real X key events. The 80×25 cells were read back from the window's pixels.
- The `checked` column says how far each row got. `window` was seen there. `by reading` and `page only` were not.

## What the table holds

331 rows.

| Verdict | Rows | Of which seen in the window |
| --- | --- | --- |
| same | 227 | 138 |
| differs | 33 | 22 |
| missing | 14 | 8 |
| not reachable by design (O5, F5 print, sound, DOS errors, T203) | 16 | 3 |
| see rows (covered by the rows named in `note`) | 7 | — |
| not a screen (listed in the task, shows and asks nothing) | 2 | — |
| not checked (internal steps with no row of their own) | 32 | — |

Several rows are one fault seen from several call sites; the lists below count each fault once.

## Takes a decision or information from the player

| | Fault | 96 | Checked |
| --- | --- | --- | --- |
| 1 | **Auto player select off: a watched match cannot be played.** The week stops with "0AB9:7C3F, which is not ported yet". The takers and the captain are never asked. With Watch match off the match plays. | `0AB9:B6BD` | window |
| 2 | A saved game cannot be chosen: `Y` loads the one `--save` file, whatever else the folder holds. The list exists only behind `--choose-save`. | `1B55:03A5` | window |
| 3 | "Match stats" on the team screen shows nothing, and the next key is swallowed. | `1998:045C` | window |
| 4 | Space during play does not open the commentary list, though the footer offers it. | `0AB9:78B7` | window |
| 5 | `R` during play shows a statistics screen that waits, and the half-time score board is then skipped. | `0AB9:DB62` | window |
| 6 | "Your chairman overrules you" is not said: the player refuses a bid and the man is sold. | `06E8:36EA` | by reading |
| 7 | The computer side's "comes on for" line is not shown. The commentary box may still say it. | `0AB9:ADD0` | by reading |
| 8 | The substitution or no-goalkeeper notice of a watched match waits for a key; the original goes on by itself. | `0AB9:6A7A` | by reading |
| 9 | Choosing two players in a new game does nothing visible: the refusal (O5) is not drawn. | `1B55:0BA1` | window |
| 10 | The start screen says New game is not implemented (`N` opens it), and Escape does not answer "No". | `1B55:0CF2` | window |
| — | The job offer's announcement, already open as #606. | `01EF:39F7` | by reading |

## The rest

Keys:

- A "press any key" or "hit any key" screen drops the keys the window does not map (letters, digits). Window.
- Backspace does not step back in League tables, Cup results and New staff. Window.
- Insert alone is ignored on the manager of the month (window), the two dismissal screens and "your assistant has joined" (reading).
- Team and player histories have no Tab for the points for a win. Reading.
- The contract screen's internationals line flips on fewer keys. Reading.
- The full-time line ignores Left, Right and F9. Window.
- The window adds End in play (skip to the result); after it the footer offers the bench, which Return does not open. Window and reading.
- F10 in play returns to the menu with a false "not ported yet" message; the original ends the program. Window.
- On the main menu a key the original ignores (Escape, letters) puts "This action is outside the desktop feasibility slice." on row 25. Window.

Missing or different text and screens:

- "penalty shoot out: hit any key" before a watched shoot-out. Reading.
- "HANG ON" when `R` is pressed with the ball out of play. Reading.
- No live board for a goal while the result is computed. Window after `R`; reading with Watch off.
- The "Calculating results" bar, the "loading", "Saving....." and "Loading....." lines and the "hang on" screen. Window and reading.
- The start question is on a plain page, not the stored title. Window.
- The saved-game list (behind `--choose-save`) shows `SAVE1.1-0` for `SAVE1`, and an empty folder is worded differently. Window.
- A manager without a club is told why an item is refused, where the original is silent (designed). Reading.
- A past season is loaded without the game being saved first. Reading.

Noticed on the way, not a call site: with `1-0.EXE` beside a save and no `1-0.PAL`, the loaded game silently shows a reduced main menu. Window.

## Not covered

- Cup draws, contract and trial questions, bids for the player's own men and the dismissal were not reached in the window by any save used; their rows say `by reading` or `page only`.
- The substitution notice did not come up in the ten watched matches driven.
- "Match stats" was tried before the match and at full time, not at half time or in play.
- Two human managers (O5).
