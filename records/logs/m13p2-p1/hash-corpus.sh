#!/usr/bin/env bash
# Every corpus workbook through every one-flag operation of emend-copy: id,
# flag, exit, output bytes, output sha256, stdout sha256, whether the input
# copy was left as it was. Names never.
# The tool NEVER gets a path under the corpus: each run has its own copy
# (--new-sample writes its first path). The corpus is held against its
# manifest before and after; a difference is exit 3.
# usage: hash-corpus.sh <emend-copy> <corpus> <flags file> <out.tsv> [jobs]
set -uo pipefail; umask 077
BIN=$1 C=$2 FLAGS=$3 OUT=$4 JOBS=${5:-10}; W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; export BIN W
intact() { awk -F'\t' -v c="$C/corpus/" 'NR>1{print $2 "  " c $1 "." $4}' "$C/manifest.tsv" | sha256sum -c --quiet >/dev/null 2>&1; }
intact || { echo "the corpus is not its manifest's; nothing run" >&2; exit 3; }
mkdir "$W/in"; cp "$C"/corpus/* "$W/in/"
one() { local id=$1 ext=$2 flag=$3 d x b=- h=- k=changed f=(); [ "$flag" = none ] || f=("$flag")
  d=$(mktemp -d -p "$W"); cp "$W/in/$id.$ext" "$d/in.$ext"
  timeout 120 "$BIN" "$d/in.$ext" "$d/out.$ext" "${f[@]}" >"$d/std" 2>"$d/err"; x=$?
  [ ! -f "$d/out.$ext" ] || { b=$(stat -c %s "$d/out.$ext"); h=$(sha256sum <"$d/out.$ext" | cut -c1-64); }
  cmp -s "$W/in/$id.$ext" "$d/in.$ext" && k=kept
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$flag" "$x" "$b" "$h" "$(sha256sum <"$d/std" | cut -c1-64)" "$k"; rm -rf "$d"; }
export -f one
awk -F'\t' 'NR==FNR{f[++n]=$1;next} FNR>1{for(i=1;i<=n;i++) printf "%s%c%s%c%s%c",$1,0,$4,0,f[i],0}' "$FLAGS" "$C/manifest.tsv" | xargs -0 -n3 -P"$JOBS" bash -c 'one "$@"' _ | sort >"$OUT"
intact || { echo "THE CORPUS CHANGED" >&2; exit 3; }
