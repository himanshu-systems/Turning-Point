#!/usr/bin/env bash
# picture.sh <out dir> <scale> <workers>   the picture of the whole film, in short pieces made side by side
set -eu; cd "$(dirname "$0")"; o=$1; s=$2; n=$3; mkdir -p "$o"
for ((a=0;a<5400;a+=180)); do echo $a; done | xargs -P "$n" -I{} sh -c 'f=$(printf "%s/%04d.mp4" "'"$o"'" {}); [ -s "$f" ] || { ${PY:-work/env/bin/python} compose.py {} $(({}+180)) "$f.tmp.mp4" '"$s"' && mv "$f.tmp.mp4" "$f"; }'
