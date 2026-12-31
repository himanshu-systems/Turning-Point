#!/usr/bin/env bash
# Journals in and out of a job's log, so that anybody can check them against what a workflow really printed.
#   records.sh pack <runs>          prints every journal and summary below <runs>, packed
#   records.sh unpack <log> <to>    takes them out of a saved log again
set -euo pipefail
case ${1:-} in
  pack)
    cd "$2" 2>/dev/null || { echo "no records"; exit 0; }
    echo "records: $(find . -name journal.jsonl -not -path './.sim/*' | wc -l) journals"
    find . -not -path './.sim/*' \( -name journal.jsonl -o -name selftest.json -o -name challenge.json \
        -o -name plan.json -o -name attempts.jsonl -o -path '*/recovered/*' \) -print0 | sort -z \
      | tar --null -T - --mtime=@0 --owner=0 --group=0 -cJf - | base64 -w 160 | sed 's/^/REC|/' ;;
  unpack)
    grep -q 'REC|' "$2" || { echo "records: $2 holds none" >&2; exit 1; }
    mkdir -p "$3"
    sed -n 's/^.*REC|//p' "$2" | tr -d '\r' | base64 -d | tar -xJf - -C "$3" --no-same-owner
    find "$3" -name journal.jsonl | wc -l ;;
  *) sed -n 2,4p "$0"; exit 2 ;;
esac
