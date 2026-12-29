#!/usr/bin/env bash
# An open-weight model served on this computer, for whoever has no key: llama.cpp and one file from Hugging Face.
# MODEL_REPO, MODEL_FILE and MODEL_NAME say which. `tp run --model local` then finds it on port 8091.
set -euo pipefail
place=${TP_LAB:-$HOME/.turning-point}/model
mkdir -p "$place" && cd "$place"
: "${MODEL_REPO:=unsloth/Qwen3.5-4B-GGUF}" "${MODEL_FILE:=Qwen3.5-4B-Q4_K_M.gguf}" "${MODEL_NAME:=local}" "${LLAMA:=latest}"
get() { curl -fsSL --retry 5 --retry-all-errors "$@"; }

release=https://api.github.com/repos/ggml-org/llama.cpp/releases/$([ "$LLAMA" = latest ] && echo latest || echo "tags/$LLAMA")
[ -n "$(find . -name llama-server -type f | head -1)" ] || {
  url=$(get "$release" | jq -r '.assets[].browser_download_url' | grep -E 'bin-ubuntu-x64\.tar\.gz$' | head -1)
  echo "llama.cpp: $url"
  get "$url" | tar xzf -
}
[ -f "$MODEL_FILE" ] || { get -o part "https://huggingface.co/$MODEL_REPO/resolve/main/$MODEL_FILE" && mv part "$MODEL_FILE"; }
echo "model: $MODEL_REPO $MODEL_FILE sha-256 $(sha256sum "$MODEL_FILE" | cut -d' ' -f1)"

nohup "$(find . -name llama-server -type f | head -1)" -m "$MODEL_FILE" --alias "$MODEL_NAME" --jinja -c 16384 -np 1 \
  -t "$(nproc)" --host 127.0.0.1 --port 8091 >log 2>&1 &
for _ in $(seq 300); do
  curl -sf -m 2 http://127.0.0.1:8091/health >/dev/null && { echo "it answers on port 8091"; exit 0; }
  sleep 1
done
tail -20 log; echo "lab: the model does not answer" >&2; exit 1
