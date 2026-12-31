#!/usr/bin/env bash
# make.sh <kokoro.onnx> <voices.bin> <parakeet folder>   the film, out of the recordings and the 3D shots. Needs ffmpeg with libx264.
# work/ must hold: take/ (one take of record/take.sh: film.mp4, left.log, left.timing, marks), pages/<name>.mp4 (record/page.sh with the steps of
# record/pages/, and chk.mp4 from record/check.sh), shots/ (shots.py). PY is a Python with numpy, scipy, soundfile, pillow, opencv; VOICE_PY one with
# kokoro-onnx, soundfile and sherpa-onnx.
set -euo pipefail
cd "$(dirname "$0")"; export PY=${PY:-python3}; V=${VOICE_PY:-python3}; mkdir -p work/lines work/sound work/clips
[ -d work/clips/take ] || $PY prep.py work/take/film.mp4 take
for p in work/pages/*.mp4; do n=$(basename "$p" .mp4); [ -d "work/clips/$n" ] || $PY prep.py "$p" "$n"; done
if [ "$(ls work/lines | grep -c wav)" -lt 28 ]; then $V voice/say.py "$1" "$2" work/lines mp 0 1; $V voice/words.py "$3" work/lines; fi
$PY keys.py; $PY sound/music.py; $PY sound/mix.py work/sound/mix.wav; $PY srt.py Turning-Point.srt; $PY shotlist.py script.md
./picture.sh work/final 1 "$(nproc)"
for f in work/final/*.mp4; do echo "file '$PWD/$f'"; done >work/list.txt
# Two passes for a file of about 80 MB: GitHub takes nothing over 100.
enc() { ffmpeg -y -v error -f concat -safe 0 -i work/list.txt -i work/sound/mix.wav -map 0:v -c:v libx264 -preset slow -tune film -b:v "${RATE:-3400k}" -maxrate 12M -bufsize 24M -pass "$1" -passlogfile work/x264 -pix_fmt yuv420p \
  -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv -t 180 "${@:2}"; }
enc 1 -an -f null -; enc 2 -map 1:a -c:a aac -b:a 256k -ar 48000 -movflags +faststart Turning-Point.mp4
$PY check.py Turning-Point.mp4 work
$V heard.py "$3" Turning-Point.mp4
