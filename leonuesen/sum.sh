#!/usr/bin/env bash
# Per-5s windows from larp's play.log: time, fps, draws, median/p95/p99/longest frame gap (ms).
sed 's/\x1b\[[0-9;]*m//g' "${1:-home/play.log}" | awk '
/times between presents over/ { match($0,/median [0-9.]+/); med=substr($0,RSTART+7,RLENGTH-7);
  match($0,/95th percentile [0-9.]+/); p95=substr($0,RSTART+16,RLENGTH-16);
  match($0,/99th [0-9.]+/); p99=substr($0,RSTART+5,RLENGTH-5);
  match($0,/longest [0-9.]+/); lg=substr($0,RSTART+8,RLENGTH-8) }
/ fps, / { match($0,/[0-9.]+ fps/); f=substr($0,RSTART,RLENGTH-4); match($0,/[0-9]+ draws/); d=substr($0,RSTART,RLENGTH-6);
  if (d+0 > 300) printf "%s fps=%5s draws=%5s med=%5s p95=%5s p99=%5s max=%6s\n", substr($1,12,8), f, d, med, p95, p99, lg }'
