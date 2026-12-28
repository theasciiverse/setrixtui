# Setrixtui (Asciiverse packaging)

Mjoyufull's falling sand puzzle (Rust, Ratatui, GPL-3.0-or-later), packaged
for the Asciiverse catalog (id `setrixtui`, kind `game`, genre `puzzle`). Not
our code: keep our changes small and separate, and list every one in
PATCHES.md. In our own texts never call it Tetris.

- `upstream` is github.com/Mjoyufull/Setrixtui (branch `main`, tags `0.4.x`,
  which we never push); ours is branch `asciiverse`, `origin`
  github.com/theasciiverse/setrixtui.
- Build: `cargo build --release --locked`; test: `cargo test --locked`.
- Release: tag `v<version>+<date of upstream's last commit>-av.<n>`, push it.
- State is in `$XDG_STATE_HOME/setrixtui`. Scripted runs set a scratch
  `HOME` and `XDG_STATE_HOME` in the same command.
- The grain size is global (`game::set_grain_scale`): set it only right before
  a new `GameState`.
- Keys work in two ways, with and without key releases (`App::key_releases`;
  the `start` line of `LOG_LEVEL=info` says which): test both. tmux has none.
- Preview: `asciiverse/record-preview.sh target/release/setrixtui`.
- Catalog drafts: `asciiverse/setrixtui.toml` and `.md`, copied to hub.
