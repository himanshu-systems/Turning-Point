#!/usr/bin/env bash
# From the words to the finished film. FROM and TO (seconds) render a part.
set -e; cd "$(dirname "$0")/.."; PY=${VOICE_PYTHON:-python3}; BP=${BLENDER_PYTHON:-../bpy/env/bin/python}; OUT=${OUT:-renders/Turning-Point}; T0=$(date +%s)
python3 tools/timeline.py > raw/timeline.txt; head -1 raw/timeline.txt; $BP tools/light_frames.py | tail -1
($PY tools/mix.py voice/lines raw/mix.wav && bash tools/master.sh raw/mix.wav raw/sound.wav) & node tools/render.mjs film raw/mute.mp4 $FROM $TO 2>&1 | grep -E "frames|done|rror"; wait
ffmpeg -y -v error -i raw/mute.mp4 ${FROM:+-ss $FROM} -i raw/sound.wav -map 0:v -map 1:a -c:v libx264 -preset slow -crf 19 -pix_fmt yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 256k -shortest -movflags +faststart -map_metadata -1 "$OUT.mp4"
python3 - "$OUT.vtt" <<'P'
import json,sys
f=lambda s: f"{int(s//3600):02}:{int(s//60)%60:02}:{s%60:06.3f}"
open(sys.argv[1],'w').write('WEBVTT\n\n'+'\n'.join(f"{f(c['from'])} --> {f(c['to'])}\n{c['text']}\n" for c in json.load(open('scenes/timeline.json'))['captions']))
P
ls -la "$OUT".*; echo "$(( $(date +%s)-T0 )) s"
