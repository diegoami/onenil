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
- In a cloud session: create the remote with a token from a configured machine, kept in a secret,
  never committed.

[designed: owner, 2026-12-06] **The folder moved** to a Google account dedicated to this project
(folder ID `1e8GNGG5W3XQXqm9-wh1r2dmaj_A92Ndw`, the rclone remote's `root_folder_id`). Run
records written before then cite the old folder ID `1IyIUQBE_Clkv6aBizULKIymRzHBLd4U8`; they
are immutable (rule 13), and their files are in the new folder under the same names.

**What the login can reach.** A remote created with `scope=drive` holds a login to the whole
Google Drive account: `root_folder_id` only sets where rclone starts, it is no security boundary.
[designed: owner, 2026-12-06] The account holding `1-0` is dedicated to this project, so that
whole-account token may be given to the owner's own cloud sessions (as a session secret, never
committed). CI still uses no token: its checks skip without `.cache`.

**For a cloud session** (Claude Code on the web). On the owner's machine, upload the whole private
cache, keeping its directory layout. `artifacts.py push` flattens paths, so use rclone directly:
`rclone copy .cache onenildrive: --exclude "venv/**" --exclude "**/__pycache__/**" --exclude capture.lock`
(about 113 MiB, 260 files, on 2026-12-06). The cloud environment, set up once at claude.ai/code
(environment selector, New environment):

- **Network access**: Limited, with package managers allowed. The default list already holds
  `*.googleapis.com`, `accounts.google.com`, PyPI and Ubuntu's mirrors.
- **Setup script** (root, before Claude starts, cached): `apt-get update && apt-get install -y
  rclone python3-venv`. onenil also needs Rust there if the image lacks `cargo`. No token goes
  in the script: it cannot read the variables, and its disk is snapshotted.
- **Environment variables**: the remote, with no config file (rclone reads
  `RCLONE_CONFIG_<REMOTE>_<KEY>`). Set `RCLONE_CONFIG_ONENILDRIVE_TYPE=drive`,
  `RCLONE_CONFIG_ONENILDRIVE_SCOPE=drive`, `RCLONE_CONFIG_ONENILDRIVE_ROOT_FOLDER_ID=<the folder
  ID>` and `RCLONE_CONFIG_ONENILDRIVE_TOKEN='<the token JSON from the owner's rclone.conf>'`.
  Everyone using the environment can read them.

At each session start, `.claude/settings.json`'s SessionStart hook runs `tools/cloud-setup.sh`.
Locally it does nothing; in the cloud it pulls `.cache` from the folder when missing (and, in
archaeology, builds `.cache/venv` from `requirements.txt`). Repository hooks run only in a session
opened on **one** repository. In a two-repository session, run `bash tools/cloud-setup.sh` in each
by hand, with `CLAUDE_CODE_REMOTE=true`. onenil's tests that read the originals use
`ONENIL_ORIGINALS`, or else the repository's own `.cache`.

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
