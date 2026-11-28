#!/usr/bin/env bash
# Fails when a dated advisory exception ("expires YYYY-MM-DD") is past its date,
# so an exception is re-checked instead of outliving its reason.
set -euo pipefail
today=$(date -u +%F)
expired=0
while IFS=: read -r file line date; do
  if [[ "$date" < "$today" ]]; then
    echo "::error file=$file,line=$line::exception expired on $date: re-check the advisory, then remove or re-date it" >&2
    expired=1
  fi
done < <(grep -Hno 'expires [0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}' deny.toml .cargo/audit.toml | sed 's/:expires /:/')
[ "$expired" = 0 ] && echo "no expired advisory exception (today $today)"
exit "$expired"
