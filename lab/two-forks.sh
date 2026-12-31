#!/usr/bin/env bash
# The claim this project stands on, shown with nothing of ours: only Virtax's command line, and Redis's own client in
# the machines. Two living copies of one machine hold the same memory, what happens in one is not seen in the other,
# and the same disk without its memory has lost everything that waited.
#
#   . ~/.turning-point/env && lab/two-forks.sh        # half a minute; removes what it made
set -euo pipefail
: "${TP_GUEST_IMAGE:?source the env file of lab/up.sh first: . ~/.turning-point/env}"
name=two-forks-$$
machines=() point='' image=''
id() { jq -er .id; }
in_redis() { local machine=$1; shift; timeout 30 vx machine exec "$machine" -- redis-cli -s /run/tp/redis/redis.sock "$@" | tr -d '\r'; }
answers() { for _ in $(seq 100); do [ "$(in_redis "$1" PING 2>/dev/null)" = PONG ] && return; sleep 0.2; done; echo "$1 does not answer" >&2; return 1; }
waiting() { in_redis "$1" LLEN queue; }
process() { in_redis "$1" INFO server | sed -n 's/^run_id://p'; }
away() {
  for machine in "${machines[@]}"; do
    vx machine stop "$machine" --force --wait >/dev/null 2>&1 || vx machine stop "$machine" --wait >/dev/null 2>&1 || true
    vx machine remove "$machine" --disks all >/dev/null || echo "left behind: $machine"
  done
  [ -z "$point" ] || vx point remove "$point" >/dev/null || echo "left behind: $point"
}
trap away EXIT

# Whole-host changes include Virtax background activity and filesystem caching.
sample() {
  [ -n "${TP_SAMPLES:-}" ] || return 0
  printf '%s,%s,%s,%s\n' "$(date +%s)" "$1" "$(awk '/^MemAvailable:/{print $2}' /proc/meminfo)" "$(df -k --output=avail /var/lib | tail -1 | tr -d ' ')" >>"$TP_SAMPLES"
}
if [ -n "${TP_SAMPLES:-}" ]; then
  (set -C; echo 'unix_s,phase,available_kib,free_var_lib_kib' >"$TP_SAMPLES")
fi

image=$(vx disk from-image "$TP_GUEST_IMAGE" --name "$name" --json | id)
timeout 300 vx disk wait "$image" >/dev/null
original=$(vx machine create "$image" --name "$name" --json | id); machines+=("$original")
answers "$original"
in_redis "$original" RPUSH queue 05 03 06 07 08 08 09 10 >/dev/null # in memory only: this Redis saves nothing

sample original
point=$(vx machine capture "$original" --name "$name" --json | id)
timeout 120 vx point wait "$point" >/dev/null
sample captured
frozen=$(vx point get "$point" --json | jq -er '.disks[] | select(.name=="boot") | .disk')
copy() { # name, and what to start from besides the disk
  local label=$1 disk; shift
  disk=$(vx disk copy "$frozen" --name "$name-$label" --json | id)
  timeout 120 vx disk wait "$disk" >/dev/null
  vx machine create "$disk" --name "$name-$label" "$@" --json | id
}
a=$(copy a --point "$point"); machines+=("$a")
answers "$a"; sample fork_one
b=$(copy b --point "$point"); machines+=("$b")
answers "$b"; sample fork_two
cold=$(copy cold); machines+=("$cold")
for machine in "$a" "$b" "$cold"; do answers "$machine"; done

sample cold
digest_queue() { in_redis "$1" LRANGE queue 0 -1 | sha256sum | cut -d' ' -f1; }
original_digest=$(digest_queue "$original")
echo "Queue SHA-256: $original_digest"
for machine in "$a" "$b"; do
  [ "$(digest_queue "$machine")" = "$original_digest" ] || { echo "queue contents differ"; exit 1; }
done
before="$(waiting "$original") $(waiting "$a") $(waiting "$b") $(waiting "$cold")"
in_redis "$a" LPOP queue >/dev/null
[ "$(digest_queue "$original")" = "$original_digest" ] && [ "$(digest_queue "$b")" = "$original_digest" ] || { echo "queue isolation failed"; exit 1; }
after="$(waiting "$original") $(waiting "$a") $(waiting "$b") $(waiting "$cold")"
printf '\n%-38s %-28s %-14s %s\n' "" "machine" "waiting" "Redis process"
row() { printf '%-38s %-28s %-14s %s\n' "$1" "$2" "$(cut -d' ' -f"$3" <<<"$before"), then $(cut -d' ' -f"$3" <<<"$after")" "$(process "$2" | cut -c1-16)"; }
row "the original" "$original" 1
row "a living copy, one taken from its queue" "$a" 2
row "a living copy" "$b" 3
row "the same disk, booted" "$cold" 4
[ "$before" = "8 8 8 0" ] && [ "$after" = "8 7 8 0" ] || { echo "NOT as it must be: $before, then $after"; exit 1; }
[ "$(process "$original")" = "$(process "$a")" ] && [ "$(process "$a")" = "$(process "$b")" ] && [ "$(process "$b")" != "$(process "$cold")" ] || { echo "NOT the same process"; exit 1; }
echo "As it must be: the memory went into both living copies, and each has its own from then on."
