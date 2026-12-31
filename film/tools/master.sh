#!/usr/bin/env bash
# master.sh <mix.wav> <out.wav>   brings the sound to -15.5 LUFS with peaks under -1 dB
L=$(ffmpeg -hide_banner -nostats -i "$1" -af ebur128=framelog=quiet -f null - 2>&1 | awk '/I:/{x=$2} END{print x}'); G=$(python3 -c "print(-15.5-($L)+${EXTRA:-0})")
ffmpeg -y -v error -i "$1" -af "volume=${G}dB,aresample=192000,alimiter=limit=0.80:attack=4:release=90:level=disabled,aresample=48000" -c:a pcm_s24le "$2"
ffmpeg -hide_banner -nostats -i "$2" -af ebur128=peak=true:framelog=quiet -f null - 2>&1 | grep -E " I:| LRA:|Peak:" | tr '\n' ' '; echo
