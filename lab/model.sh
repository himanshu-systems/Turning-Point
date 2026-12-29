#!/usr/bin/env bash
# An open-weight model served on this computer, for whoever has no key: llama.cpp in its own container and one file
# from Hugging Face. `tp run --model local` then finds it on port 8091.
#   MODEL_REPO  the repository on Hugging Face
#   MODEL_FILE  the file in it, or a part of its name
#   MODEL_NAME  what the journal calls it
#   MODEL_ARGS  more arguments for llama-server
set -euo pipefail
: "${MODEL_REPO:=unsloth/Qwen3.5-4B-GGUF}" "${MODEL_FILE:=Q4_K_M}" "${MODEL_NAME:=local}"
# llama.cpp's image `server` of 29 December 2026.
: "${LLAMA:=ghcr.io/ggml-org/llama.cpp@sha256:f4f011fbe563d864a1cac994d9f12962c58ce6b2cc62eaf75da758a85e2fb6b2}"
hub=https://huggingface.co
place=${TP_LAB:-$HOME/.turning-point}/model
mkdir -p "$place" && cd "$place"
get() { curl -fsSL --retry 5 --retry-all-errors "$@"; }
docker=docker; docker info >/dev/null 2>&1 || docker="sudo docker"

files=$(get "$hub/api/models/$MODEL_REPO" | jq -r '.siblings[].rfilename')
MODEL_FILE=$(grep -iF -- "$MODEL_FILE" <<<"$files" | grep '\.gguf$' | grep -v mmproj | head -1) || {
  echo "lab: $MODEL_REPO has no such file, but:" >&2; echo "$files" >&2; exit 1; }
kept=${MODEL_FILE##*/}
[ -f "$kept" ] || { get -o part "$hub/$MODEL_REPO/resolve/main/$MODEL_FILE" && mv part "$kept"; }
echo "model: $MODEL_REPO $MODEL_FILE, $(du -h "$kept" | cut -f1), sha-256 $(sha256sum "$kept" | cut -d' ' -f1)"

$docker rm -f tp-model >/dev/null 2>&1 || true
$docker run -d --name tp-model --network host -v "$place:/model:ro" "$LLAMA" -m "/model/$kept" --alias "$MODEL_NAME" \
  --jinja -c 16384 -np 1 -t "$(nproc)" --host 127.0.0.1 --port 8091 ${MODEL_ARGS:-} >/dev/null 2>pull.log || { tail -3 pull.log >&2; exit 1; }
for _ in $(seq 300); do
  curl -sf -m 2 http://127.0.0.1:8091/health >/dev/null && { echo "it answers on port 8091"; exit 0; }
  sleep 1
done
$docker logs --tail 20 tp-model; echo "lab: the model does not answer" >&2; exit 1
