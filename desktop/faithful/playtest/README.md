# One-Nil Linux playtest

Use Debian 13 on x86-64 with an X11 desktop and the `libx11-6` and `libxcursor1`
packages. Extract the archive and run the launcher from a terminal. The game
itself needs no Rust toolchain, repository checkout, or Python.

```sh
tar -xzf onenil-linux-x86_64.tar.gz
./onenil-linux-x86_64/onenil
```

Press **Y** at the opening question. The first launch opens a supplied Blackburn
campaign with a friendly against PSG. Press **Enter** on **Play next game**, then
**Enter** on the team screen to start. At half time, press **Enter** to open the
bench and **Enter** again to continue. At full time, press **Enter** to record
the result, then **Space** through cash flow and transfer news.

Press **F7** to save. **F10**, **Y**, **N** quits after that save. Relaunch and
press **Y** to resume. After the PSG week, the next fixture is against Sevilla.
The default save is `$XDG_DATA_HOME/onenil/SAVE1.json` when `XDG_DATA_HOME` is an
absolute path. Otherwise it is `~/.local/share/onenil/SAVE1.json`.

The supplied campaign is a short playtest. For the full single-manager career,
use your own One-Nil 96 files. Keep `1-0.EXE`, `1-0.PAL`, and the league file
beside a writable copy of your `.1-0` save. F7 saves to that copy.
If the menu reports fallback colors, the terminal shows the palette path
and what went wrong.

```sh
./onenil-linux-x86_64/onenil --load --save "/path/to/One-Nil96/SAVE1.1-0" \
  --league "/path/to/One-Nil96/ENGL-95.DAT"
```

The archive includes **PxPlus IBM VGA 8x16** from VileR's [Ultimate Oldschool PC
Font Pack v2.2](https://int10h.org/oldschool-pc-fonts/), redistributed unchanged
under CC BY-SA 4.0. See [the font license](share/FONT-LICENSE.TXT).
