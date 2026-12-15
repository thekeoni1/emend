#!/usr/bin/env bash
# Milestone 11 part 6 P3 (specs/0066-excel-check-and-release-0-3-0.md, "The
# maintainer's check and the record (P3)", "P3: the maintainer's steps" and
# planning's ruling F), the record of round 1. It pushes nothing, builds
# nothing and changes nothing in the stage: it reads <repo> and the stage,
# writes under <run>, and copies the seven files brought back and the
# comparison's rows file into <dest>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m11p6-p3-run.sh record <head> <stage> <dest>
#
# <stage> is the stage directory P2 wrote (excel-check-m11-2026-12-14), its
# zip beside it, with the seven files the maintainer brought back. <dest> is
# the directory the record's files are written in: the record directory
# records/logs/m11p6-p3 for the logged run, a directory under <run> for a dry
# run. It must not exist.
#
# It covers ruling F 11 and planning's brief: the doc commit on ab76df2 by
# rule GN; the stage's files still the zip's, byte for byte, and beside them
# exactly the seven files brought back, each hashed against ruling F's table
# (a planted copy differing by one byte is caught); the stage's tables the P2
# record's, its two scripts the repository's at HEAD; each brought-back file
# scanned (ASCII but for CR, no U+2014, no home path, no Windows user path, no
# address) and printed in full but for the two results files; the seven copied
# into <dest>; the comparison's own test and set11-controls; the comparison
# in mode set11 from the tree at HEAD with --read11, its rows file into <dest>;
# its two printed lines against planning's figures (ruling F's text) figure by
# figure, with a planted control that the assertion fails on a changed
# results file; the rows file recounted by class; every excel11 row outside
# the agreeing classes and the open errors printed in full (the set is
# generated and fictional), the open errors counted by file; the stage
# unchanged, the privacy scan over ab76df2..HEAD, the tree at the end.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script; "# info: ..." gates nothing. The roots <run>, <phase>, <repo>,
# <stage>, <dest> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat

USAGE="usage: RUN_DIR=<run> m11p6-p3-run.sh record <head> <stage> <dest>"
[ "$#" -eq 4 ] && [ "$1" = record ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
STAGE=$(readlink -f "$3")
[ -d "$STAGE" ] || { echo "the stage is not a directory" >&2; exit 2; }
DEST=$(readlink -m "$4")
[ ! -e "$DEST" ] || { echo "the destination exists; it is written once" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p6-p3
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN STAGE DEST
SELF=$(readlink -f "$0")
readonly ZIP="$STAGE.zip"
readonly STAGE_NAME=${STAGE##*/}
cd "$REPO" || exit 2

readonly BASE=ab76df23b699c0405d0ea604e62a1b084e582677
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly WINUSER_RE='[A-Za-z]:\\+(Users|Documents and Settings)\\'
readonly DOC_SUBJECT="M11 part 6 P3: commit planning docs (0066 ruling E, P2 verification, P3 steps, ruling F; ROADMAP)"
readonly DOC_FILES="ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "
readonly GN="ROADMAP.md 6e2a753a8cf19fa7fd409e879e0cf737248fa46741d63b120f124ffcaf0192c2|specs/0066-excel-check-and-release-0-3-0.md afbd524da29ebb870ed3f1cb2847e296db1d372b00a915df64f7ec5398a52028"
# Ruling F's table: the seven files brought back.
readonly BACK=(
  "results-read11.txt 65c88c90bfe62461c27ec6cb652cdbe1da29b6cda461df0df69a74220dd98926"
  "results-excel11.txt b8bd1abc5b44bfeeb47e519ec7d44860439260fea029a9bd03b9d120311558f3"
  "cycles-read11.txt 34e03d285176fe4f93982c8163fc8c7da0a38d4c91389cd2dc5905dfa0425e29"
  "cycles-excel11.txt 05256956ab564a52a5a89930e5a8b991aa5c807135ceb827deab8880e58a4dac"
  "machine-read11.txt 459f9811c5cbdb61dd39e917c753e90ff5753c3b8beda59f1317e1a0ee33d47c"
  "machine-excel11.txt b0c4b97e600191d65849a32ade94d079c44c7d719347e53ef746a252b6d8b3bc"
  "checklist-filled.txt a9015184934600e2b53f658474660be53343f1ec9ccf85b95cdd02117059ff7f"
)
# The stage's tables and the P2 record's copies of them.
readonly TABLES="manifest.tsv:stage-manifest.txt cases.tsv:stage-cases.txt edits.tsv:stage-edits.txt carried.tsv:stage-carried.txt results-emend.txt:stage-results-emend.txt checklist.txt:stage-checklist.txt"
# Planning's figures (ruling F's text), as the comparison prints them.
readonly CLASSES="same_double digits_15 same differ_value differ_kind missing error not_calculated control_differ recalc_differ pre_differ array refused after_pre_differ eye"
readonly WANT_EXCEL="rows 1341|same_double 511|digits_15 125|same 9|differ_value 3|differ_kind 4|missing 2|error 614|not_calculated 5|control_differ 0|recalc_differ 0|pre_differ 25|array 0|refused 10|after_pre_differ 28|eye 5|gate 653"
readonly WANT_READ="rows 1003|same_double 360|digits_15 0|same 13|differ_value 0|differ_kind 0|missing 0|error 614|not_calculated 0|control_differ 0|recalc_differ 0|pre_differ 0|array 0|refused 11|after_pre_differ 0|eye 5|gate 0"
readonly ROWS_NAME=rows-set11.txt
EMDASH=$(printf '\342\200\224')
readonly EMDASH

FAILS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local desc=$1; shift; if "$@"; then ok "$desc"; else bad "$desc"; fi; }
accept() { local desc=$1; shift; if "$@"; then ok "control: $desc"; else bad "control: $desc"; fi; }
not() { ! "$@"; }
same() { [ "$1" = "$2" ]; }
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
SHOW=""
bytes_of() { if [ -f "$1" ]; then wc -c <"$1" | tr -d ' '; else echo missing; fi; }
sha_of() { if [ -f "$1" ]; then sha256sum <"$1" | cut -d' ' -f1; else echo missing; fi; }
# Bytes outside tab, LF, CR and printable ASCII.
nonascii_bytes() { tr -d '\t\n\r -~' <"$1" | wc -c | tr -d ' '; }
cr_bytes() { tr -cd '\r' <"$1" | wc -c | tr -d ' '; }
text_clean() {
  [ "$(nonascii_bytes "$1")" = 0 ] && ! grep -q -F "$EMDASH" "$1" && ! grep -q -F "/home/" "$1" &&
    ! grep -q -E "$WINUSER_RE" "$1" && ! grep -q -E "$EMAIL_RE" "$1"
}
trailers_ok() {
  [ "$(grep -c '^Co-Authored-By:' "$1")" = 1 ] &&
    [ "$(grep -c '^Claude-Session:' "$1")" = 0 ] &&
    [ "$(sed -e '/^$/d' "$1" | tail -n 1)" = "$COAUTH" ]
}
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}
# fig <printed file> <source> <key>: the figure the comparison printed.
fig() {
  grep "^$2 rows " "$1" | sed -e "s/^$2 //" -e 's/; /\n/g' -e 's/, /\n/g' | awk -v k="$3" '$1 == k { print $2 }'
}
# figs_match <printed file> <source> <want>: every figure as wanted, and no other key.
figs_match() {
  local printed=$1 src=$2 want=$3 pair key val n
  n=$(grep "^$src rows " "$printed" | sed -e "s/^$src //" -e 's/; /\n/g' -e 's/, /\n/g' | grep -c .)
  [ "$n" = 17 ] || return 1
  IFS='|' read -r -a pairs <<<"$want"
  for pair in "${pairs[@]}"; do
    key=${pair% *}; val=${pair#* }
    [ "$(fig "$printed" "$src" "$key")" = "$val" ] || return 1
  done
}
# The stage's listing: every file's sha256 and relative path, sorted.
listing() { (cd "$STAGE" && find . -type f -printf '%P\n' | sort | while IFS= read -r p; do printf '%s  %s\n' "$(sha256sum <"$p" | cut -d' ' -f1)" "$p"; done); }

header() {
  note "M11 part 6 P3, run log (specs/0066-excel-check-and-release-0-3-0.md, P3, ruling F)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p6-p3"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <stage> stands for the stage directory $STAGE_NAME under the corpus's work directory; its zip is <stage>.zip"
  note "root: <dest> stands for the directory the record's files are written in"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p6-p3-run.sh record $HEAD_ARG <stage> <dest>"
  case "$DEST" in
    "$REPO"/*) note "info: <dest> is <repo>/${DEST#"$REPO"/}" ;;
    "$RUN"/*) note "info: <dest> is <run>/${DEST#"$RUN"/}" ;;
    *) note "info: <dest> is outside <repo> and <run>" ;;
  esac
  note "script sha256: $(sha_of "$SELF")"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'python3 --version; git --version'
  SHOW="df -BG --output=avail <home>"
  run "$RUN/df" df -BG --output=avail "$HOME"
  note "info: this phase builds nothing; no cargo command runs"
}

commits() {
  note "## HEAD and the doc commit on ab76df2"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --format='%H %P %s' "$BASE..$TOP"
  check "one commit on ab76df2, its parent ab76df2" same "$(cat "$RUN/range")" "$TOP $BASE $DOC_SUBJECT"
  git show -s --format=%B "$TOP" >"$RUN/msg"
  run "$RUN/files" git diff-tree --no-commit-id --name-only -r "$TOP"
  check "the doc commit touches the two docs alone" same "$(tr '\n' ' ' <"$RUN/files")" "$DOC_FILES"
  local pair f h
  IFS='|' read -r -a pairs <<<"$GN"
  for pair in "${pairs[@]}"; do
    f=${pair% *}; h=${pair#* }
    check "$f at HEAD has the brief's sha256 $h" same "$(git show "$TOP:$f" | sha256sum | cut -d' ' -f1)" "$h"
    check "the message names $f's sha256 (rule GN)" gn_ok "$TOP" "$f"
  done
  check "the message ends with the Co-Authored-By line alone" trailers_ok "$RUN/msg"
  check "the message: no non-ASCII byte" same "$(nonascii_bytes "$RUN/msg")" 0
  check "<dest> does not exist at the start" not test -e "$DEST"
}

stage_run() {
  note "## the stage, its zip, the files brought back"
  listing >"$RUN/stage-before"
  note "info: the stage holds $(wc -l <"$RUN/stage-before") files"
  SHOW="python3 -I -B -c '<the zip check>' <stage>.zip <stage>"
  run "$RUN/zipcheck" python3 -I -B -c '
import sys, zipfile, os
z = zipfile.ZipFile(sys.argv[1]); root = sys.argv[2]; name = os.path.basename(root)
n = same = 0
names = []
for i in z.infolist():
    if i.is_dir(): continue
    n += 1
    rel = i.filename[len(name) + 1:] if i.filename.startswith(name + "/") else None
    names.append(rel)
    if rel is not None and os.path.isfile(os.path.join(root, rel)):
        with open(os.path.join(root, rel), "rb") as f:
            same += f.read() == z.read(i)
print("entries %d; under %s/: %d; entries whose bytes are the stage file'"'"'s: %d; testzip: %s" % (n, name, sum(r is not None for r in names), same, "ok" if z.testzip() is None else "bad"))
for r in sorted(r for r in names if r is not None): print("entry " + r)
' "$ZIP" "$STAGE"
  local nz
  nz=$(grep -c '^entry ' "$RUN/zipcheck")
  check "every zip entry is under the stage's name and is the stage file, byte for byte; the zip tests clean" same "$(head -n 1 "$RUN/zipcheck")" "entries $nz; under $STAGE_NAME/: $nz; entries whose bytes are the stage file's: $nz; testzip: ok"
  check "the zip holds 64 entries (P2's stage)" same "$nz" 64
  { sed -n 's/^entry //p' "$RUN/zipcheck"; for e in "${BACK[@]}"; do echo "${e%% *}"; done; } | sort >"$RUN/want-names"
  cut -c67- "$RUN/stage-before" >"$RUN/have-names"
  check "the stage holds the zip's files and the seven brought back, nothing else" cmp -s "$RUN/want-names" "$RUN/have-names"
  local e f h
  for e in "${BACK[@]}"; do
    f=${e%% *}; h=${e#* }
    check "$f has ruling F's sha256 $h" same "$(sha_of "$STAGE/$f")" "$h"
  done
  mkdir -p "$RUN/planted"
  cp "$STAGE/checklist-filled.txt" "$RUN/planted/checklist-filled.txt"
  printf 'x' >>"$RUN/planted/checklist-filled.txt"
  accept "a copy of checklist-filled.txt with one byte added fails the same hash check" not same "$(sha_of "$RUN/planted/checklist-filled.txt")" "${BACK[6]#* }"
  local t s r
  for t in $TABLES; do
    s=${t%%:*}; r=${t#*:}
    check "the stage's $s is records/logs/m11p6-p2/$r at HEAD, byte for byte" same "$(sha_of "$STAGE/$s")" "$(git show "$TOP:records/logs/m11p6-p2/$r" | sha256sum | cut -d' ' -f1)"
  done
  for s in excel-check-compare.py excel-check-open.ps1; do
    check "the stage's $s is scripts/$s at HEAD" same "$(sha_of "$STAGE/$s")" "$(git show "$TOP:scripts/$s" | sha256sum | cut -d' ' -f1)"
  done
  note "## each file brought back"
  for e in "${BACK[@]}"; do
    f=${e%% *}
    note "info: $f: $(bytes_of "$STAGE/$f") bytes, $(wc -l <"$STAGE/$f" | tr -d ' ') lines, $(cr_bytes "$STAGE/$f") CR bytes"
    check "$f: ASCII but for CR, no U+2014, no home path, no Windows user path, no address" text_clean "$STAGE/$f"
  done
  for f in results-read11.txt results-excel11.txt; do
    check "$f's header is the opener's" same "$(head -n 1 "$STAGE/$f" | tr -d '\r')" "$(printf 'case\tfile\tsheet\tcell\tphase\tkind\tvalue\tformula\tformula2\thasarray\thasspill\tmessage')"
  done
  for f in machine-read11.txt machine-excel11.txt cycles-read11.txt cycles-excel11.txt checklist-filled.txt; do
    SHOW="cat <stage>/$f"
    run "$RUN/show-$f" cat "$STAGE/$f"
  done
}

copy_run() {
  note "## the seven files into <dest>"
  mkdir -p "$DEST" || { bad "<dest> is made"; return 1; }
  local e f h
  for e in "${BACK[@]}"; do
    f=${e%% *}; h=${e#* }
    cp "$STAGE/$f" "$DEST/$f"
    check "<dest>/$f has ruling F's sha256" same "$(sha_of "$DEST/$f")" "$h"
  done
}

compare_run() {
  note "## the comparison's own test and its controls"
  SHOW="python3 -I -B scripts/excel-check-compare-test.py"
  run "$RUN/test-compare" python3 -I -B scripts/excel-check-compare-test.py
  check "the comparison's test exits 0, PASS, 46 ok and no FAIL" same "$RC $(tail -n 1 "$RUN/test-compare") $(grep -c '^ok ' "$RUN/test-compare") $(grep -c '^FAIL ' "$RUN/test-compare")" "0 excel-check-compare-test: PASS 46 0"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11-controls <stage>/results-emend.txt --manifest <stage>/manifest.tsv --cases <stage>/cases.tsv"
  run "$RUN/controls" python3 -I -B scripts/excel-check-compare.py set11-controls "$STAGE/results-emend.txt" --manifest "$STAGE/manifest.tsv" --cases "$STAGE/cases.tsv"
  check "set11-controls exits 0 with eight controls, each yes" same "$RC $(grep -c '^control [1-8] .*: yes$' "$RUN/controls") $(grep -c ': no$' "$RUN/controls")" "0 8 0"
  note "## the comparison, mode set11, from the tree at HEAD"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <stage>/results-emend.txt <stage>/results-excel11.txt --manifest <stage>/manifest.tsv --cases <stage>/cases.tsv --out <dest>/$ROWS_NAME --read11 <stage>/results-read11.txt"
  run "$RUN/compare" python3 -I -B scripts/excel-check-compare.py set11 "$STAGE/results-emend.txt" "$STAGE/results-excel11.txt" --manifest "$STAGE/manifest.tsv" --cases "$STAGE/cases.tsv" --out "$DEST/$ROWS_NAME" --read11 "$STAGE/results-read11.txt"
  check "the comparison exits 0 and prints two lines" same "$RC $(wc -l <"$RUN/compare" | tr -d ' ')" "0 2"
  local pair key val
  IFS='|' read -r -a pairs <<<"$WANT_EXCEL"
  for pair in "${pairs[@]}"; do
    key=${pair% *}; val=${pair#* }
    check "excel11 $key $val (ruling F)" same "$(fig "$RUN/compare" excel11 "$key")" "$val"
  done
  IFS='|' read -r -a pairs <<<"$WANT_READ"
  for pair in "${pairs[@]}"; do
    key=${pair% *}; val=${pair#* }
    check "read11 $key $val (ruling F)" same "$(fig "$RUN/compare" read11 "$key")" "$val"
  done
  check "each line holds rows, the fifteen classes and gate, no other key" eval 'figs_match "$RUN/compare" excel11 "$WANT_EXCEL" && figs_match "$RUN/compare" read11 "$WANT_READ"'
  # Control: the same assertion over a results file with one agreeing row removed.
  mkdir -p "$RUN/planted-compare"
  awk -v skip=0 'NR > 1 && skip == 0 && $0 ~ /^R/ && $6 == "n" { skip = 1; next } { print }' FS='\t' "$STAGE/results-excel11.txt" >"$RUN/planted-compare/results-excel11.txt"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <stage>/results-emend.txt <run>/planted-compare/results-excel11.txt --manifest <stage>/manifest.tsv --cases <stage>/cases.tsv --out <run>/planted-compare/rows.txt --read11 <stage>/results-read11.txt"
  run "$RUN/planted-compare/printed" python3 -I -B scripts/excel-check-compare.py set11 "$STAGE/results-emend.txt" "$RUN/planted-compare/results-excel11.txt" --manifest "$STAGE/manifest.tsv" --cases "$STAGE/cases.tsv" --out "$RUN/planted-compare/rows.txt" --read11 "$STAGE/results-read11.txt"
  accept "a copy of results-excel11.txt with one number row removed: $(( $(wc -l <"$STAGE/results-excel11.txt") - $(wc -l <"$RUN/planted-compare/results-excel11.txt") )) line fewer, and the figure assertion fails on it" eval '[ "$(( $(wc -l <"$STAGE/results-excel11.txt") - $(wc -l <"$RUN/planted-compare/results-excel11.txt") ))" = 1 ] && ! figs_match "$RUN/planted-compare/printed" excel11 "$WANT_EXCEL"'
  note "## the rows file"
  local rows=$DEST/$ROWS_NAME
  note "info: <dest>/$ROWS_NAME: $(bytes_of "$rows") bytes, sha256 $(sha_of "$rows")"
  check "the rows file holds a header and 1341 + 1003 rows" same "$(wc -l <"$rows" | tr -d ' ')" 2345
  check "its header is set11's" same "$(head -n 1 "$rows")" "$(printf 'source\tcase\titem\tfile\tsheet\tcell\tphase\tclass\tgate\temend_kind\temend_value\temend_class\texcel_kind\texcel_value\texcel_formula\texcel_formula2\tnote')"
  check "<dest>/$ROWS_NAME: ASCII, no U+2014, no home path, no Windows user path, no address" text_clean "$rows"
  awk -F '\t' 'NR > 1 { c[$1 " " $8]++; if ($9 == "yes") g[$1]++; n[$1]++ } END { for (k in c) print k, c[k]; for (s in n) print s, "rows", n[s]; for (s in n) print s, "gate", g[s] + 0 }' "$rows" | sort >"$RUN/recount"
  SHOW="awk '<count rows by source and class, and gate yes>' <dest>/$ROWS_NAME | sort"
  run "$RUN/recount-shown" cat "$RUN/recount"
  local src k want
  for src in excel11 read11; do
    for k in rows $CLASSES gate; do
      want=$(fig "$RUN/compare" "$src" "$k")
      check "the rows file's $src $k is the printed $want" same "$(awk -v s="$src" -v k="$k" '$1 == s && $2 == k { print $3 }' "$RUN/recount")" "$( [ "$want" = 0 ] && [ "$k" != rows ] && [ "$k" != gate ] && echo "" || echo "$want")"
    done
  done
  note "## the excel11 rows outside same_double, digits_15, same and error, in full"
  SHOW="awk -F '\\t' '\$1 == \"excel11\" && \$8 !~ /^(same_double|digits_15|same|error)\$/' <dest>/$ROWS_NAME"
  run "$RUN/apart" awk -F '\t' '$1 == "excel11" && $8 !~ /^(same_double|digits_15|same|error)$/' "$rows"
  check "they are 3 + 4 + 2 + 5 + 25 + 10 + 28 + 5 = 82 rows" same "$(wc -l <"$RUN/apart" | tr -d ' ')" 82
  note "## the read11 rows outside same_double and same and error, in full"
  SHOW="awk -F '\\t' '\$1 == \"read11\" && \$8 !~ /^(same_double|same|error)\$/' <dest>/$ROWS_NAME"
  run "$RUN/apart-read" awk -F '\t' '$1 == "read11" && $8 !~ /^(same_double|same|error)$/' "$rows"
  check "they are 11 + 5 = 16 rows" same "$(wc -l <"$RUN/apart-read" | tr -d ' ')" 16
  note "## the error rows by source, file and note"
  SHOW="awk -F '\\t' '\$8 == \"error\" { print \$1, \$4, \$17 }' <dest>/$ROWS_NAME | sort | uniq -c"
  run "$RUN/errors" bash -c 'awk -F "\t" '"'"'$8 == "error" { print $1 "\t" $4 "\t" $17 }'"'"' "$1" | sort | uniq -c' _ "$rows"
  check "error rows: functions.xlsx 448 and rules.xlsx 166 in each source, no other file" same "$(awk -F '\t' '$8 == "error" { c[$1 " " $4]++ } END { for (k in c) print k, c[k] }' "$rows" | sort | tr '\n' ' ')" "excel11 functions.xlsx 448 excel11 rules.xlsx 166 read11 functions.xlsx 448 read11 rules.xlsx 166 "
}

scans() {
  note "## the end: the stage, the privacy scan over ab76df2..HEAD, the tree"
  listing >"$RUN/stage-after"
  check "the stage is unchanged, file by file" cmp -s "$RUN/stage-before" "$RUN/stage-after"
  SHOW="scripts/privacy.sh --range ab76df2..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE..$TOP"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$RUN/privacy")" "0:PASS privacy"
  check "it scanned 1 commit with 0 findings" grep -q -E '^privacy: 1 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$RUN/privacy"
  SHOW="git grep -c -F '<U+2014>' HEAD"
  run "$RUN/emdash" git grep -c -F "$EMDASH" "$TOP"
  check "the tree at HEAD holds no U+2014 (exit 1, no output)" same "$RC:$(bytes_of "$RUN/emdash")" "1:0"
  run "$RUN/status-end" git status --porcelain
  case "$DEST" in
    "$REPO"/*) check "the tree at the end: <dest> alone is new" same "$(cat "$RUN/status-end")" "?? ${DEST#"$REPO"/}/" ;;
    *) check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0 ;;
  esac
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  check "no target directory was made under <run>" not test -e "$RUN/target"
  SHOW="ls <dest>"
  run "$RUN/dest-list" ls "$DEST"
  check "<dest> holds the seven files and the rows file" same "$(tr '\n' ' ' <"$RUN/dest-list")" "checklist-filled.txt cycles-excel11.txt cycles-read11.txt machine-excel11.txt machine-read11.txt results-excel11.txt results-read11.txt $ROWS_NAME "
}

main() {
  header
  commits || return 1
  stage_run
  copy_run || return 1
  compare_run
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$DEST#<dest>#g" -e "s#$RUN#<run>#g" -e "s#$STAGE#<stage>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
