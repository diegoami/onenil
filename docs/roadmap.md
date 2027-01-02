# One-Nil roadmap

## 0.2 — Single-manager web application

[designed: owner] Version 0.2 is a single-manager web application. Use the existing Rust game
rules and the 0.1.0 desktop release's gameplay and save behavior as the reference.
The earlier browser spike is a source of technical evidence. [Desktop decision and spike](https://github.com/diegoami/onenil/issues/103)

1. **Establish the browser build.** Compare a local WebAssembly build in a Web Worker with a
   hosted Rust engine. Measure startup size, match speed, responsiveness, and the work needed
   to carry the current save format. Test how each option handles the player's own original files.
2. **Play and save one browser match.** Start the supplied Blackburn campaign, play through
   half time and full time using the keyboard, and save and reopen the same week in a fresh
   tab. Compare the saved state with the desktop run. Check Chrome and Firefox, including
   focus for keyboard shortcuts and export of saves. [Opening-week task](tasks/T295.md)
3. **Connect the single-manager career.** Let players select their own One-Nil 96 files. Define where
   files and saves are kept, how they can be exported, and whether a connection is needed.
   Keep original game files out of the web distribution. Validate a full season and reload
   against the desktop's Gate F records. Test the expanded substitution rules separately.

[derived: T296–T309] The Linux and WSL release candidate can create or import a career,
play quick or watched matches, take weekly decisions, manage squad contracts and releases,
and browse archived seasons. It was tested in Chromium and Firefox ESR. The player supplies
the original files and the loopback host keeps working copies for the session.
[designed: T310] The hosted backend stages the same native engine behind HTTPS,
with independent, temporary browser sessions. [Stage the hosted backend](tasks/T310.md)

[designed: owner, T311] GitHub Pages is the official web delivery target.
Run the same career engine in a WebAssembly worker so players keep their
originals and saves in the browser. [Stage the Pages build](tasks/T311.md)

[designed: owner, T312] Let players start without choosing game files.
The Pages build can read the authorized files from an owner-managed HTTPS
host, following Goal2's data setup. [Stage the data host](tasks/T312.md)
[Build and verify the release candidate](tasks/T309.md)
