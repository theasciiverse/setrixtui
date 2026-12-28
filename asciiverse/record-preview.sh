#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/setrixtui.cast
# (hub/RECORDING.md): the menu, the autopilot switched on, then its game.
# asciinema records a tmux pane (own socket, no status line, no user config),
# so the recording ends on the game. castthin.py keeps the file small. Needs
# asciinema 3 and tmux. Every game is different: record until one looks good.
#   asciiverse/record-preview.sh target/release/setrixtui [out.cast] [seconds]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=${2:-$here/setrixtui.cast}
seconds=${3:-42}
home=$(mktemp -d)
sock=avrec$$
trap 'tmux -L $sock kill-server 2>/dev/null; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/setrixtui"
cd "$home"  # nothing in the recording names a local path
export HOME="$home" XDG_STATE_HOME="$home/state" PATH="$home/bin:$PATH" \
  USER=player LOGNAME=player TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8
unset XDG_CONFIG_HOME
tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 \
  "setrixtui" \; set -g status off \; set -g escape-time 0 \; \
  set -ga terminal-overrides ",*:Tc"
sleep 0.7
(sleep 1.5
 for key in Down Down Enter Down Enter; do
   tmux -L "$sock" send-keys -t rec "$key"
   sleep 0.4
 done
 sleep "$seconds"
 tmux -L "$sock" kill-server) &
drive=$!
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "Setrixtui" \
  --command "tmux -L $sock attach -t rec" "$home/raw.cast" || true
wait "$drive" || true
python3 -I "$here/castthin.py" "$home/raw.cast" "$out"
