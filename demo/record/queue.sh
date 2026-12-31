#!/usr/bin/env bash
# The right-hand window of the recording: what waits in the memory of the machine, read several times a second with nothing
# but Virtax's own command line and Redis's own client. It takes the machine from what `tp` printed: the agent's machine first,
# and the one that is handed back once there is one.
log=$1; g=$'\e[38;5;79m'; r=$'\e[38;5;203m'; d=$'\e[38;5;244m'; w=$'\e[1;38;5;255m'; o=$'\e[0m'; last=
look() {
  if [ -n "${REHEARSE:-}" ]; then # only to practise where there is no Virtax; never in the film
    tail -n +1 "$RUNS"/*/journal.jsonl 2>/dev/null | jq -rs 'if any(.[]; .event=="finished") then empty else ([.[]|select(.event=="saved" or .event=="candidate_made")]|last|(.save//.candidate).manifest.pending[]?|{receipt:.,item:.[11:13],units:"?"}) end' 2>/dev/null
  else timeout 5 vx machine exec "$1" -- redis-cli -s /run/tp/redis/redis.sock LRANGE intake:pending 0 -1 2>/dev/null; fi
}
printf '\e[?25l\e[2J'
while :; do
  mch=$(sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' "$log" 2>/dev/null | tr -d '\r' | sed -nE 's/^ *\+ ([^ ]+) for (source|open),.*/\1/p' | tail -1)
  if [ -z "$mch" ]; then sleep .2; continue; fi
  if rows=$(look "$mch"); then
    n=$(grep -c receipt <<<"$rows"); out=$'\n'"  ${w}IN MEMORY RIGHT NOW${o}"$'\n\n'"  ${d}\$ vx machine exec ${mch:0:14}… --"$'\n'"      redis-cli LRANGE intake:pending 0 -1${o}"$'\n\n'
    while read -r receipt item units; do [ -n "$receipt" ] && out+=$(printf '  %s%-20s%s  item %-3s %5s' "$g" "$receipt" "$o" "$item" "$units")$'\n\n'; done < <(jq -r '[.receipt,.item,.units]|join(" ")' <<<"$rows" 2>/dev/null)
    [ "$n" = 0 ] && out+="  ${r}empty${o}"$'\n\n'
    if [ "$n" = 0 ]; then out+="  ${r}0 waiting${o}"; else out+="  ${w}$n waiting${o}"; fi
    [ "$out" != "$last" ] && { printf '\e[H%s\e[K' "${out//$'\n'/$'\e[K\n'}"; printf '\e[J'; echo "$(date +%s.%N) $mch $n" >>"${log%.log}.queue"; last=$out; }
  fi
  sleep .15
done
