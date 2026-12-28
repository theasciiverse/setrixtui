# For upstream

What could go back to [Mjoyufull/Setrixtui](https://github.com/Mjoyufull/Setrixtui).
Nothing has been sent; David decides.

1. The key fix: in every terminal without the kitty keyboard protocol a tapped
   arrow slides the piece to the wall, and in tmux it moves two columns.
2. Smaller blocks on low terminals.
3. The autopilot's `kind.color_index()`, which is not the color of the piece.
4. The clock of a timed game that runs on while paused, and the menu, pause
   and quit boxes with lines cut off or shining through.

Seen and left alone:

- The fade of a cleared band (`clearing_buffer_positions`) mixes up blocks,
  grains and terminal rows, so the band only flashes white.
- `--tick-rate` is lost when the game starts from the menu, and
  `--frame-rate` and `--sand-settle` do nothing.
- The color strip shows six colors; without `--high-color` four are in play.
- `R` after a game keeps the old board size when the terminal has changed.
