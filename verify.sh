#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
  ""|--rust|--live) ;;
  *) echo "usage: ./verify.sh [--rust|--live]" >&2; exit 2 ;;
esac
python3 -I evidence/check.py
python3 -I evidence/check.py --tamper
python3 -I evidence/check.py --times
if [[ ${1:-} == --rust || ${1:-} == --live ]]; then
  cargo test --workspace --locked
fi
if [[ ${1:-} == --live ]]; then
  : "${TP_GUEST_IMAGE:?source the Virtax lab environment first}"
  cargo build --release --locked -p tp
  lab/two-forks.sh
  out=$(mktemp -d)
  echo "Live records in $out"
  target/release/tp --runs "$out" selftest
  target/release/tp --runs "$out" demo split --controls --finish --clean
  target/release/tp --runs "$out" demo split --without S2 --finish --clean
  python3 -I evidence/check.py "$out"
fi
