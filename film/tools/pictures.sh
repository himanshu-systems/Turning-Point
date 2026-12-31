#!/usr/bin/env bash
# Every 3D picture of the film. About an hour and a half on 4 CPUs. Pictures that exist are kept.
cd "$(dirname "$0")/.."; P=${BLENDER_PYTHON:-../bpy/env/bin/python}
still() { [ -f raw/$1/layers.npz ] || nice -n 12 $P tools/render.py out=$PWD/raw/$1 size=2016x1134 spp=44 view=$2 ${@:3} 2>&1 | grep -E "Error|error:|groups"; echo "$1 $(date +%T)"; }
still hero hero; still hero-gone hero gone=1; still plan plan; still side side; still side-gone side gone=1
still twins twins; still seal seal; still box box; still three three
# a camera move: the first and the last picture stand still, so they are made finer than those that rush past
move() { d=$PWD/raw/pub/$1; n=$2; nice -n 12 $P tools/render.py view=$1 out=$d size=1920x1080 spp=40 frames=$n part=1/$((n-1)) 2>&1 | grep -E "Error|error:"; echo "$1 ends $(date +%T)"; }
rest() { nice -n 12 $P tools/render.py view=$1 out=$PWD/raw/pub/$1 size=1440x810 spp=16 frames=$2 2>&1 | grep -E "Error|error:|frame .*[05] "; echo "$1 $(date +%T)"; }
move fake 78; move split 40; rest fake 78; rest split 40; echo "ALL $(date +%T)"
