# Where artifacts live

[designed: owner, 2026-10-29, as in goal2] Everything the project needs is in the repository, so a
fresh clone (a cloud session included) has it, except the original game.

| What | Where |
| --- | --- |
| The project's own outputs: findings, run records, measurements, reports, fixtures holding no original byte | **Committed** |
| The same, over ~50 MB | A **GitHub release**, linked from the document that uses it |
| The original game's bytes: One-Nil 95 and 96 (`1-095.EXE`, `1-0.EXE`, `ALTER.EXE`, `INSTALL.EXE`, `HELP.EXE`, the league data `*.DAT`, `1-0.PAL`, `1-0.TFN`, the saves `SAVE1.1-0`), emulator savestates and anything embedding them | The owner's **private Google Drive folder** `1-0`, pulled into the git-ignored `.cache/` |

The repositories are public and the game is copyrighted: its bytes never enter git or a release
(`tools/check_originals.py` refuses tracked files of its types).

## The Google Drive folder

[The folder](https://drive.google.com/drive/folders/1e8GNGG5W3XQXqm9-wh1r2dmaj_A92Ndw) (`My Drive/1-0`
of a Google account the owner keeps for this work alone) holds `One-Nil95/` and `One-Nil96/`. Its
location is `artifacts.json`.

- With [rclone](https://rclone.org), once per machine: a remote `onenildrive` of type drive whose
  root is that folder (`rclone config create onenildrive drive scope=drive
  root_folder_id=1e8GNGG5W3XQXqm9-wh1r2dmaj_A92Ndw`, a browser login). Then
  `python3 tools/artifacts.py pull` copies the folder into `.cache/`, `pull One-Nil96/1-0.EXE` one
  file, `push .cache/<file>` uploads one, `where` prints the location.
- By hand: copy the folder from Google Drive into `.cache/`.
- In a cloud session: the environment variable `GOAL2_RCLONE_TOKEN` holds that account's token
  (from `rclone authorize "drive"`, signed in as it); define the remote from the environment:
  `RCLONE_CONFIG_ONENILDRIVE_TYPE=drive RCLONE_CONFIG_ONENILDRIVE_ROOT_FOLDER_ID=1e8GNGG5W3XQXqm9-wh1r2dmaj_A92Ndw
  RCLONE_CONFIG_ONENILDRIVE_TOKEN="$GOAL2_RCLONE_TOKEN"`. Never committed.

**What the login can reach.** [designed: owner, 2026-12-06] A remote created with `scope=drive`
holds a login to the whole Drive of the account it signs in as: `root_folder_id` only sets where
rclone starts, it is no security boundary. The folder therefore lives in a Google account kept for
this work alone (its Drive holds only the project's files), so its token can be given to a cloud
session; the owner's own account's token is never used there. Before 2026-12-06 the folder was
`1IyIUQBE_Clkv6aBizULKIymRzHBLd4U8` in the owner's own Drive; earlier run records name it, and stay
as they are. For CI, use a Google service account that the folder alone is shared with.

rclone's shared Google Drive client_id is being retired during 2026: give the remote its own
client_id (`client_id`/`client_secret`, https://rclone.org/drive/#making-your-own-client-id) before then.


## Private recovery and public checkpoints

[designed:T79, following the owner's T75 redaction] Keep private backup transport
identifiers and their metadata in ignored local recovery notes. Public
checkpoints summarize status and link published PRs; they do not copy those
private handles. Scientific record digests remain part of source authentication.
The owner-authorized T75 metadata redaction applied to current files while
preserving history; it is not a general exception to immutable scientific run
records. See [the T75 boundary](../records/T75/README.md).
