# Changes from upstream

This is the Asciiverse packaging of
[Setrixtui](https://github.com/Mjoyufull/Setrixtui) by Mjoyufull, a falling
sand puzzle in Rust with Ratatui (GPL-3.0-or-later, `LICENSE`). Upstream is
the `upstream` remote; this build is `main` at 0bc3a11 (March 13, 2026),
version 0.4.2, which has no tag there. The `asciiverse` branch carries the
changes below, one commit each, so that updates merge easily.

## Code

- **Keys** (`src/app.rs`): the game repeated a held key itself and waited for
  the terminal to say it was let go. Most terminals never say so, and one tap
  slid the piece to the wall (in tmux: two columns). It now asks the terminal.
  Where releases are reported (kitty protocol, Windows) all is as before;
  elsewhere one press is one step and the terminal's key repeat does the rest.
- **Board on low terminals** (`src/game.rs`, `src/ui.rs`, `src/app.rs`): blocks
  are 6x6 grains from 50 rows up, as upstream, and shrink to 5, 4 or 3 grains
  a side below that, until the board is 16 blocks high. At 100x30 that is 18
  rows instead of nine. Pieces fall at the same speed in blocks, and points
  count per block, so scores compare. The sidebar drops its empty lines below
  30 rows.
- **High scores** (`src/highscores.rs`): in `$XDG_STATE_HOME/setrixtui`
  (default `~/.local/state/setrixtui`; Windows `%LOCALAPPDATA%\setrixtui`)
  instead of the config folder. Scores in the old place move over once.
- **Session log** (`src/log.rs`, new): `LOG_LEVEL=info setrixtui
  2>setrixtui.log` has the games, clears and results; `debug` adds keys.
- **Small fixes** (`src/app.rs`, `src/ui.rs`, `src/autoplay.rs`): pausing stops
  the clock; the menu and the pause box show all their lines, and the quit box
  covers what is behind it; the autopilot goes by a piece's real color; its scores are no longer the player's best.

## Packaging

- `.github/workflows/asciiverse-release.yml` (new): av archives for Linux
  (static), macOS and Windows, on x86-64 and ARM64, plus SHA256SUMS, on a
  `*-av.*` tag.
- `.github/workflows/asciiverse-smoke.yml`, `asciiverse/smoke-local.py` (new):
  hub's smoke test against this repo's own release, for the time before the
  title is in the public catalog.
- `asciiverse/record-preview.sh`, `asciiverse/castthin.py` (new): the catalog
  preview.
- `asciiverse/setrixtui.toml`, `.md`, `.cast` (new): the catalog manifest,
  store page and preview.
- `README.md`: board size, keys and the place of the scores.
- `CLAUDE.md`, `PATCHES.md`, `UPSTREAM.md` (new): notes.
