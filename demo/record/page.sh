#!/usr/bin/env bash
# film.sh <page.html> <out.mp4> <steps file>   a real Chromium on a real screen (Xvfb), the pointer and the wheel moved with xdotool
# steps: "move x y seconds", "wheel n seconds" (n>0 down), "click", "wait seconds"; x and y in page pixels of a 1463 x 823 window
set -eu
page=$1 out=$2 steps=$3; here=$(cd "$(dirname "$0")" && pwd); export DISPLAY=${SCREEN:-:21} XCURSOR_THEME=DMZ-White XCURSOR_SIZE=40; t=$(mktemp -d); pids=()
trap 'kill "${pids[@]}" 2>/dev/null || true; rm -rf "$t"' EXIT
Xvfb $DISPLAY -screen 0 2560x1440x24 >/dev/null 2>&1 & pids+=($!); sleep 1
/opt/pw-browsers/chromium --no-sandbox --no-first-run --user-data-dir="$t" --kiosk --force-device-scale-factor=1.75 --force-dark-mode --hide-scrollbars --enable-smooth-scrolling --disable-infobars --test-type --window-size=1463,823 --disable-background-networking --disable-component-update --disable-sync --disable-default-apps --no-pings --window-position=0,0 --app="file://$page" >/dev/null 2>&1 & pids+=($!); sleep 4
X=1280 Y=1500; xdotool mousemove $X $Y
ffmpeg -y -v error -f x11grab -framerate 30 -video_size 2560x1440 -draw_mouse 1 -i $DISPLAY -c:v libx264 -preset ultrafast -crf 10 -pix_fmt yuv420p "$out" & f=$!; s=$(date +%s.%N)
while read -r c a b d; do case $c in
  move) xdotool $(python3 -c "
import sys,math
x0,y0,x1,y1,s=$X,$Y,$a*1.75,$b*1.75,$d
n=max(2,int(s*60))
for i in range(1,n+1):
    k=i/n; k=k*k*k*(k*(6*k-15)+10); print('mousemove',round(x0+(x1-x0)*k),round(y0+(y1-y0)*k-math.sin(math.pi*k)*14),'sleep','0.0145')"); X=$(python3 -c "print(round($a*1.75))"); Y=$(python3 -c "print(round($b*1.75))");;
  wheel) xdotool $(python3 -c "
import math
n=abs($a); b='5' if $a>0 else '4'
w=[1/(.25+math.sin(math.pi*(i+.5)/n)) for i in range(n)]; t=sum(w)
for x in w: print('click',b,'sleep',round(max(.004,$b*x/t-.002),4))");;
  click) xdotool click 1;; wait) sleep $a;; esac; printf '%.2f %s %s %s\n' "$(echo "$(date +%s.%N)-$s" | bc)" "$c" "${a:-}" "${b:-}"; done < "$steps"
kill -INT $f; wait $f || true
