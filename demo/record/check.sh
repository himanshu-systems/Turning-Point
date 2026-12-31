#!/usr/bin/env bash
# check.sh <out.mp4> <command>...   types each command into a real terminal and records the screen until it is done
set -euo pipefail
out=$(realpath -m "$1"); shift; here=$(cd "$(dirname "$0")" && pwd); cd "$here/../.."
export LC_ALL=C.UTF-8 DISPLAY=${SCREEN:-:14}; mkdir -p ~/.fonts; cp "$here"/fonts/*.ttf ~/.fonts/; fc-cache -f; t=$(mktemp -d); started=(); trap 'kill "${started[@]}" 2>/dev/null || true; rm -rf "$t"' EXIT
Xvfb "$DISPLAY" -screen 0 2560x1440x24 >/dev/null 2>&1 & started+=($!); sleep 1
printf 'PS1="\\[\\e[1;38;5;79m\\]\\$\\[\\e[0m\\] "; PROMPT_COMMAND="echo >>%s/prompts"; clear\n' "$t" >"$t/rc"
xterm -fa 'Geist Mono' -fs "${SIZE:-22}" -bg '#0b0f0e' -fg '#d6dedb' -bw 0 -b 26 +sb -u8 -xrm 'xterm*color1:#ff6b6b' -xrm 'xterm*color2:#3ddc97' -xrm 'xterm*scaleHeight:1.12' -xrm 'xterm*pointerMode:3' -xrm 'xterm*cursorColor:#3ddc97' -geometry "${GEOMETRY:-138x29}+0+0" -e bash --noprofile --rcfile "$t/rc" & started+=($!)
sleep 1.5; xdotool mousemove 300 700
ffmpeg -y -v error -f x11grab -framerate 30 -video_size 2560x1440 -draw_mouse 0 -i "$DISPLAY" -c:v libx264 -preset ultrafast -crf 8 -pix_fmt yuv420p "$out" & film=$!; sleep 1.2; n=1
for c; do
  for ((i = 0; i < ${#c}; i++)); do xdotool type --clearmodifiers --delay 0 -- "${c:$i:1}"; sleep ".0$((RANDOM % 5 + 4))"; done; sleep .5; xdotool key Return; n=$((n + 1))
  until [ "$(wc -l <"$t/prompts")" -ge $n ]; do sleep .1; done; sleep "${HOLD:-4}"
done
kill -INT $film; wait $film || true
