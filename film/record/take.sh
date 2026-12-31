#!/usr/bin/env bash
# take.sh <directory>   one take: a real screen (Xvfb), two real terminals, keys pressed one by one, recorded as it happens.
#   on the left  `tp break`: a person plays the agent, makes a mistake and repairs it; Turning Point does the rest
#   on the right queue.sh: what waits in the memory of that machine
# Needs a Virtax lab (. ~/.turning-point/env), Xvfb, xterm, xdotool, ffmpeg and jq. REHEARSE=1 uses the simulator instead.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(cd "$here/../.." && pwd); mkdir -p "$1"; out=$(cd "$1" && pwd)
export LC_ALL=C.UTF-8 DISPLAY=${SCREEN:-:9} RUNS=$out/runs TP_COLOR=1 PATH=$repo/target/release:$PATH; mkdir -p "$RUNS" ~/.fonts; cp "$here"/fonts/*.ttf ~/.fonts/; fc-cache -f
started=(); trap 'kill "${started[@]}" 2>/dev/null || true' EXIT
Xvfb "$DISPLAY" -screen 0 2560x1440x24 >/dev/null 2>&1 & started+=($!); sleep 1.5
look=(-fa 'Geist Mono' -fs 21 -bg '#0b0f0e' -fg '#d6dedb' -bw 0 -b 26 +sb -u8 -xrm 'xterm*color1:#ff6b6b' -xrm 'xterm*color2:#3ddc97' -xrm 'xterm*color9:#ff8080' -xrm 'xterm*color10:#3ddc97' -xrm 'xterm*scaleHeight:1.12' -xrm 'xterm*pointerMode:3' -xrm 'xterm*cursorBlink:false' -xrm 'xterm*cursorColor:#3ddc97' -xrm 'xterm*boldColors:false' -xrm 'xterm*allowTitleOps:false')
cd "$out"; : >left.log
printf 'PS1="\\[\\e[1;38;5;79m\\]\\$\\[\\e[0m\\] "; cd %q; clear\n' "$out" >rc
sim=; [ -z "${REHEARSE:-}" ] || sim=' --backend sim'
xterm "${look[@]}" -geometry 98x37+0+0 -e script -qf --log-timing left.timing --log-out left.log -c "bash --noprofile --rcfile $out/rc" & started+=($!)
xterm "${look[@]}" -geometry 48x37+1744+0 -e "$here/queue.sh" "$out/left.log" & started+=($!)
sleep 2; xdotool mousemove 300 700; sleep .5
ffmpeg -y -v error -f x11grab -framerate 30 -video_size 2560x1440 -draw_mouse 0 -i "$DISPLAY" -c:v libx264 -preset ultrafast -crf 8 -g 60 -pix_fmt yuv420p raw.mkv & film=$!
at() { echo "$(date +%s.%N) $*" >>marks; }
at film; sleep 2
plain() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' left.log | tr -d '\r'; }
type_it() { at "type $1"; local i; for ((i = 0; i < ${#1}; i++)); do xdotool type --clearmodifiers --delay 0 -- "${1:$i:1}"; sleep ".0$((RANDOM % 5 + 5))"; done; sleep "${2:-.7}"; xdotool key Return; at "enter $1"; }
asks() { until [ "$(plain | grep -c '^you>')" -ge "$1" ]; do sleep .1; done; at "asks $1"; sleep "$2"; }
until_seen() { local n=0; until plain | grep -qE "$1"; do sleep .1; n=$((n + 1)); [ $n -lt 900 ] || { echo "never seen: $1" >&2; plain | tail -20 >&2; exit 1; }; done; at "seen $1"; }
type_it "tp --runs runs break --seed ${SEED:-2027} --model script --controls$sim" 1
asks 1 6.5; type_it "wrong 2"; asks 2 3; type_it "test"; asks 3 5
type_it "restart" 1.4; asks 4 6.5
type_it "right"; asks 5 3; type_it "test"; asks 6 4.5
type_it "submit" 1.2; until_seen '^what broke:'; sleep 6
run=$(basename "$(ls -d runs/by-hand-*)")
type_it "tp --runs runs finish $run" 1.4; until_seen '^finished:'; sleep 6
at end; kill -INT $film; wait $film || true
ffprobe -v error -show_entries format=duration,size -of csv=p=0 raw.mkv; cat marks
