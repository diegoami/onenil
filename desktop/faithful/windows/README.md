# One-Nil for Windows

Run the x64 setup file, then open **One-Nil** from the Start menu. Setup installs for your account.
Press **Y** at the opening question to play the supplied Blackburn campaign, starting with a friendly
against PSG. Choose **Play next game** and press **Enter** to start. **F7** saves to
`%LOCALAPPDATA%\One-Nil\SAVE1.json`. Uninstalling leaves that save available for a later install.

To play a full single-manager career, keep your own One-Nil 96 `1-0.EXE`, `1-0.PAL`, league data and a
writable copy of your `.1-0` save in the same game folder. In PowerShell, replace the game folder below
and adjust the application path if you changed the installation folder.

```powershell
$oneNil = "$env:LOCALAPPDATA\Programs\One-Nil\onenil-desktop.exe"
$game = 'C:\Games\One-Nil96'
& $oneNil --load --save "$game\SAVE1.1-0" --league "$game\ENGL-95.DAT"
```

Choose **Play next game** and press **Enter**. **F7** saves to the loaded file. To start a new career,
omit `--load` and choose **N** at the opening question.

Both your team and the computer can make five substitutions in competitive matches, including
goalkeeper changes and extra time. In friendlies they can use every eligible reserve. To play under
the original One-Nil 96 rules, set `$env:ONENIL_EXPANDED_SUBSTITUTIONS = '0'` before launch.

The installer includes **PxPlus IBM VGA 8x16** from VileR's [Ultimate Oldschool PC Font Pack v2.2](https://int10h.org/oldschool-pc-fonts/),
redistributed unchanged under CC BY-SA 4.0. [Font licence](share/FONT-LICENSE.TXT)
