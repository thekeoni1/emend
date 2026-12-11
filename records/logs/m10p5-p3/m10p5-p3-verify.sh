#!/usr/bin/env bash
# Milestone 10 part 5 P3 (specs/0058-excel-check-and-release-0-2-0.md, "The
# maintainer's check and the record (P3)" and "P3: the brief's points", point
# 3; planning's ruling E 3), the report on the results the maintainer brought
# back from the Excel machine. Helpers carried from P2's driver
# (records/logs/m10p5-p2/m10p5-p2-verify.sh). It pushes nothing and changes
# nothing in the repository or the stage: it reads <repo> and the stage, and
# writes under <run> alone.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m10p5-p3-verify.sh results <head> <stage1> <checklist1> <machine1> <stage2> <checklist2> <machine2>
#
# Two rounds (ruling K 2). Round 1: <stage1> is the stage directory P2 wrote
# (excel-check-m10-2026-12-11), the round that found the gate items. Round 2:
# <stage2> is the stage directory P3a wrote (excel-check-m10-p3a-2026-12-11),
# the round that answers them. Each has its zip beside it. <checklistN> and
# <machineN> are the names, relative to that stage, of the checklist as the
# maintainer filled it and of the machine section the maintainer brought
# back. results-read.txt and results-excel.txt are read from each stage under
# those names. Every check and control below runs once per round, its files
# under <run>/r1 or <run>/r2; the machine section is printed once, from round
# 1, and round 2's is checked to be the same bytes (ruling K: the first
# round's file, the machine being the same).
#
# It covers point 3: the free space first (ruling E 3: under 40 GB it stops
# before anything else); HEAD the argument, the tree clean, the opener and
# the comparison unchanged since 9ff0c89; then for each round: the stage's
# opener the repository's; the stage's generated files
# still the zip's, byte for byte, and the files beside them exactly the ones
# brought back; each brought-back file's sha256, bytes and line count, ASCII
# alone, no U+2014, no home path, no Windows user path, no address; the
# results files' headers; every results line with a message printed in full;
# the comparison's own test; the comparison by scripts/excel-check-compare.py;
# counts by result and by kind; every line not equal printed in full (the set
# is fictional); the checklist, each of its lines the blank checklist's line
# followed by a filling, printed in full; the machine section printed in
# full, each registered sign written (R) and the text check run on that text
# (ruling G 5); the tree clean at the end. It builds nothing, so it leaves no
# target (ruling E 3), which the log checks.
#
# A difference between the two modes is no failure of this script: the
# script reports it and planning classes it (point 4). A check prints
# "# <what>: as-expected" or "# <what>: no"; a control "# control: <what>:
# ..."; "# FINDING: ..." is a result to report, not a failure of the script.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". The roots
# <run>, <phase>, <repo>, <stage1>, <stage2> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat

USAGE="usage: RUN_DIR=<run> m10p5-p3-verify.sh results <head> <stage1> <checklist1> <machine1> <stage2> <checklist2> <machine2>"
[ "$#" -eq 8 ] && [ "$1" = results ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
STAGE1=$(readlink -f "$3")
CHECKLIST1=$4
MACHINE1=$5
STAGE2=$(readlink -f "$6")
CHECKLIST2=$7
MACHINE2=$8
readonly STAGE1 CHECKLIST1 MACHINE1 STAGE2 CHECKLIST2 MACHINE2
[ -d "$STAGE1" ] || { echo "the first stage is not a directory" >&2; exit 2; }
[ -d "$STAGE2" ] || { echo "the second stage is not a directory" >&2; exit 2; }
[ "$STAGE1" != "$STAGE2" ] || { echo "the two stages are one directory" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p5-p3
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly TOOLS_AT=9ff0c89
# Each round's constants: the zip as its log prints it (P2: records/logs/
# m10p5-p2; P3a: records/logs/m10p5-p3a/gate.log), its generated files, the
# blank checklist's record and that record's sha256, the lines to fill.
readonly R1_ZIP_SHA=f02a675d24741a69baed9d475646fa10012c2d2bc2a0adcfdc38331d517b7307
readonly R1_ZIP_BYTES=131652
readonly R1_N_STAGED=24
readonly R1_N_CHECKLIST=24
readonly R1_BLANK=records/logs/m10p5-p2/checklist.txt
readonly R1_BLANK_SHA=5eb230106867899d1c67e36d96a3abe7688e03c1f4b0a3125f9e7c455933c269
readonly R2_ZIP_SHA=a9632da284a32eabe572542bd1b72289b76b4d90f9926e9b6456df014f3ca365
readonly R2_ZIP_BYTES=137785
readonly R2_N_STAGED=24
readonly R2_N_CHECKLIST=25
readonly R2_BLANK=records/logs/m10p5-p3a/checklist.txt
readonly R2_BLANK_SHA=d9de2822c35cac0a67336c7aaf45116eed69c2c9f153cd87b6c35b3e1cf2261f
# set_round <1|2>: points the round's names (STAGE, SR its root name, ZIP,
# ZIP_SHA, ZIP_BYTES, N_STAGED, N_CHECKLIST, CHECKLIST_NAME, MACHINE_NAME,
# BLANK, BLANK_SHA, RD the round's run directory) at that round.
set_round() {
  ROUND=$1
  if [ "$1" = 1 ]; then
    STAGE=$STAGE1; CHECKLIST_NAME=$CHECKLIST1; MACHINE_NAME=$MACHINE1
    ZIP_SHA=$R1_ZIP_SHA; ZIP_BYTES=$R1_ZIP_BYTES; N_STAGED=$R1_N_STAGED
    N_CHECKLIST=$R1_N_CHECKLIST; BLANK=$R1_BLANK; BLANK_SHA=$R1_BLANK_SHA
  else
    STAGE=$STAGE2; CHECKLIST_NAME=$CHECKLIST2; MACHINE_NAME=$MACHINE2
    ZIP_SHA=$R2_ZIP_SHA; ZIP_BYTES=$R2_ZIP_BYTES; N_STAGED=$R2_N_STAGED
    N_CHECKLIST=$R2_N_CHECKLIST; BLANK=$R2_BLANK; BLANK_SHA=$R2_BLANK_SHA
  fi
  SR="<stage$1>"
  ZIP="$STAGE.zip"
  RD="$RUN/r$1"
  mkdir "$RD"
}
readonly AT='@'
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly WINPATH_RE='[A-Za-z]:\\|\\Users\\|\\\\[A-Za-z0-9]'
readonly RESULTS_HEAD='case	file	sheet	kind	item	text	shown	stored	fitted	message'
EMDASH=$(printf '\342\200\224')
REG=$(printf '\302\256')
NULWARN="ignored null"
NULWARN="$NULWARN byte"
readonly NULWARN

FAILS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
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

# ascii_text <file>: prints "ok" when the file is non-empty and holds only
# tab, carriage return, line feed and the printable ASCII range; else the
# count of other bytes (or "empty or missing").
ascii_text() {
  [ -s "$1" ] || { echo "empty or missing"; return; }
  local n
  n=$(tr -d '\t\r\n -~' <"$1" | wc -c | tr -d ' ')
  if [ "$n" = 0 ]; then echo ok; else echo "$n"; fi
}
# clean_text <file>: true when ascii_text says ok and the file holds no
# U+2014, no home path, no Windows user or drive path and no address.
clean_text() {
  [ "$(ascii_text "$1")" = ok ] || return 1
  grep -q -F "$EMDASH" "$1" && return 1
  grep -q -F "/home/" "$1" && return 1
  grep -q -E "$WINPATH_RE" "$1" && return 1
  grep -q -E "$EMAIL_RE" "$1" && return 1
  return 0
}
# reg_text <in> <out>: writes <in> with each registered sign (U+00AE)
# written (R) (ruling G 5); the machine section's text checks and its
# printing use that text.
reg_text() { sed "s/$REG/(R)/g" "$1" >"$2"; }
# filled_ok <blank> <filled>: true when both have the same number of lines
# and each filled line, carriage return removed, begins with the blank
# line, carriage return removed.
filled_ok() {
  python3 -I -B - "$1" "$2" <<'EOF'
import sys
a = open(sys.argv[1], "rb").read().decode("ascii").replace("\r", "").split("\n")
b = open(sys.argv[2], "rb").read().decode("ascii").replace("\r", "").split("\n")
while a and a[-1] == "":
    a.pop()
while b and b[-1] == "":
    b.pop()
sys.exit(0 if len(a) == len(b) and all(y.startswith(x.rstrip(" ")) for x, y in zip(a, b)) else 1)
EOF
}
# zip_same <zip> <stage> <skip>: prints the count of zip members whose bytes
# equal the stage file of the same path (the folder name stripped), the
# member named <skip> left out; then the members compared.
# msg_lines <results file>: its lines after the header, carriage returns
# removed, whose tenth column, the message, is not empty.
msg_lines() { tail -n +2 "$1" | tr -d '\r' | awk -F '\t' '$10 != ""'; }
# fill_counts <blank> <filled>: the blank's lines ending in a colon (with or
# without one space) are the lines to fill; prints their count and how many
# of them the filled file carries text after.
fill_counts() {
  python3 -I -B - "$1" "$2" <<'EOF'
import sys
a = open(sys.argv[1], "rb").read().decode("ascii").replace("\r", "").split("\n")
b = open(sys.argv[2], "rb").read().decode("ascii", "replace").replace("\r", "").split("\n")
todo = [i for i, x in enumerate(a) if x.rstrip(" ").endswith(":")]
filled = sum(1 for i in todo if i < len(b) and b[i][len(a[i].rstrip(" ")):].strip() != "")
print("lines to fill %d" % len(todo))
print("lines filled %d" % filled)
EOF
}
zip_same() {
  python3 -I -B - "$1" "$2" "$3" <<'EOF'
import os, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
same = seen = 0
for i in z.infolist():
    if i.is_dir():
        continue
    rel = i.filename.split("/", 1)[1]
    if rel == sys.argv[3]:
        continue
    seen += 1
    p = os.path.join(sys.argv[2], rel)
    if os.path.isfile(p) and open(p, "rb").read() == z.read(i):
        same += 1
print("compared %d; equal %d" % (seen, same))
EOF
}

header() {
  note "M10 part 5 P3, results log (specs/0058-excel-check-and-release-0-2-0.md, P3 point 3, ruling E 3)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p5-p3"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <stage1> stands for the stage directory P2 wrote under the corpus's work directory (round 1), its zip <stage1>.zip beside it"
  note "root: <stage2> stands for the stage directory P3a wrote under the corpus's work directory (round 2), its zip <stage2>.zip beside it"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m10p5-p3-verify.sh results $HEAD_ARG <stage1> $CHECKLIST1 $MACHINE1 <stage2> $CHECKLIST2 $MACHINE2"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "## the environment"
  SHOW="df -B1 --output=avail <phase>"
  run "$RUN/free" df -B1 --output=avail "$PHASE"
  FREE=$(tail -n 1 "$RUN/free" | tr -d ' ')
  note "free space of the file system holding <phase>: $FREE bytes ($((FREE / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  case "$FREE" in ''|*[!0-9]*) bad "the free space is a number"; return 1 ;; esac
  if [ "$FREE" -lt "$MIN_FREE" ]; then
    bad "at least 40 GiB free (ruling E 3)"
    return 1
  fi
  ok "at least 40 GiB free (ruling E 3)"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" python3 --version
}

repo() {
  note "## HEAD, the tree, the tools"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  local f
  for f in scripts/excel-check-open.ps1 scripts/excel-check-compare.py scripts/excel-check-compare-test.py; do
    check "$f at HEAD is the file at $TOOLS_AT, which P2's and P3a's stages and logs used" same "$(git rev-parse "$TOP:$f")" "$(git rev-parse "$TOOLS_AT:$f")"
  done
}

stage() {
  note "## round $ROUND: the stage as written, and the files brought back"
  check "round $ROUND: the stage's opener is the repository's at HEAD" same "$(sha256sum <"$STAGE/excel-check-open.ps1" | cut -d' ' -f1)" "$(git show "$TOP:scripts/excel-check-open.ps1" | sha256sum | cut -d' ' -f1)"
  check "round $ROUND: the zip is $ZIP_BYTES bytes, sha256 as its log prints it" same "$(stat -c %s "$ZIP") $(sha256sum <"$ZIP" | cut -d' ' -f1)" "$ZIP_BYTES $ZIP_SHA"
  local skip=-
  [ "$CHECKLIST_NAME" = checklist.txt ] && skip=checklist.txt
  SHOW="python3 -I -B -c '<each zip member against the stage file of its path, the filled checklist left out when it replaced the blank one>' $SR.zip $SR $skip"
  run "$RD/zipsame" zip_same "$ZIP" "$STAGE" "$skip"
  local want=$N_STAGED
  [ "$skip" = - ] || want=$((N_STAGED - 1))
  check "round $ROUND: every generated file of the stage is still the zip's, byte for byte" same "$(cat "$RD/zipsame")" "compared $want; equal $want"
  mkdir "$RD/ctl-stage" && cp -r "$STAGE/." "$RD/ctl-stage/" && printf 'x' >>"$RD/ctl-stage/manifest.tsv"
  SHOW="python3 -I -B -c '<the same comparison>' $SR.zip <run>/r$ROUND/ctl-stage $skip"
  run "$RD/ctl-zipsame" zip_same "$ZIP" "$RD/ctl-stage" "$skip"
  accept "round $ROUND: the same comparison on a copy of the stage with one byte added to manifest.tsv counts exactly that file not equal" same "$(cat "$RD/ctl-zipsame")" "compared $want; equal $((want - 1))"
  SHOW="(cd $SR && find . -type f | sort)"
  run "$RD/stage-files" bash -c 'cd "$1" && find . -type f | sort' _ "$STAGE"
  python3 -I -B -c '
import sys, zipfile
names = sorted("./" + i.filename.split("/", 1)[1] for i in zipfile.ZipFile(sys.argv[1]).infolist() if not i.is_dir())
print("\n".join(names))' "$ZIP" >"$RD/zip-files"
  comm -23 "$RD/stage-files" "$RD/zip-files" >"$RD/extra-files"
  comm -13 "$RD/stage-files" "$RD/zip-files" >"$RD/absent-files"
  printf '%s\n' "./results-excel.txt" "./results-read.txt" "./$MACHINE_NAME" >"$RD/want-extra-0"
  [ "$CHECKLIST_NAME" = checklist.txt ] || echo "./$CHECKLIST_NAME" >>"$RD/want-extra-0"
  sort -u "$RD/want-extra-0" >"$RD/want-extra"
  note "files beside the generated ones:"
  sed 's/^/#   /' "$RD/extra-files"
  check "round $ROUND: the files beside the generated ones are exactly the results files, the machine section and the checklist as named" cmp -s "$RD/extra-files" "$RD/want-extra"
  check "round $ROUND: no generated file is absent from the stage" same "$(bytes_of "$RD/absent-files")" 0
}

brought() {
  note "## round $ROUND: the files brought back: sha256, bytes, lines, text"
  local f n p
  for n in results-read.txt results-excel.txt "$CHECKLIST_NAME" "$MACHINE_NAME"; do
    p="$STAGE/$n"
    if [ ! -f "$p" ]; then
      bad "round $ROUND: $n is there"
      continue
    fi
    note "$n: sha256 $(sha256sum <"$p" | cut -d' ' -f1), $(bytes_of "$p") bytes, $(wc -l <"$p" | tr -d ' ') lines, carriage returns $(tr -cd '\r' <"$p" | wc -c | tr -d ' ')"
    if [ "$n" = "$MACHINE_NAME" ]; then
      reg_text "$p" "$RD/machine-text"
      note "$n: each registered sign (U+00AE; $(grep -o -F "$REG" "$p" | wc -l | tr -d ' ') in the file) is written (R) in $RUN/machine-text (ruling G 5); the text check below and the printing in the machine section run on that text"
      check "round $ROUND: $n, each registered sign written (R), holds ASCII alone, no U+2014, no home path, no Windows user or drive path, no address" clean_text "$RD/machine-text"
    else
      check "round $ROUND: $n holds ASCII alone, no U+2014, no home path, no Windows user or drive path, no address" clean_text "$p"
    fi
  done
  printf 'line one\nmaker%s name\n' "$REG" >"$RD/ctl-reg"
  accept "round $ROUND: the text test refuses a planted registered sign" not clean_text "$RD/ctl-reg"
  reg_text "$RD/ctl-reg" "$RD/ctl-reg-text"
  accept "round $ROUND: the replacement writes the planted sign (R) and the text then passes" eval '[ "$(sed -n 2p "$RD/ctl-reg-text")" = "maker(R) name" ] && clean_text "$RD/ctl-reg-text"'
  printf 'line one\nC:%sUsers%sx\n' '\' '\' >"$RD/ctl-winpath"
  accept "round $ROUND: the same test refuses a planted Windows user path" not clean_text "$RD/ctl-winpath"
  printf 'line one\nx control%sexample.invalid y\n' "$AT" >"$RD/ctl-email"
  accept "round $ROUND: the same test refuses a planted address" not clean_text "$RD/ctl-email"
  printf 'line one\nplain text\n' >"$RD/ctl-plain"
  accept "round $ROUND: the same test passes plain ASCII text" clean_text "$RD/ctl-plain"
  for n in results-read.txt results-excel.txt; do
    check "round $ROUND: $n has the header the comparison reads" same "$(head -n 1 "$STAGE/$n" | tr -d '\r')" "$RESULTS_HEAD"
    note "$n: lines after the header $(($(wc -l <"$STAGE/$n") - 1)); manifest lines after its header $(($(wc -l <"$STAGE/manifest.tsv") - 1))"
  done
}

messages() {
  note "## round $ROUND: results lines with a message, in full (the set is fictional)"
  local n
  for n in results-read.txt results-excel.txt; do
    if not clean_text "$STAGE/$n"; then
      note "$n: not printed, it failed the text check above"
      continue
    fi
    SHOW="msg_lines $SR/$n (the lines after the header, carriage returns removed, whose message column is not empty)"
    run "$RD/msg-$n" msg_lines "$STAGE/$n"
    note "$n: lines with a message $(wc -l <"$RD/msg-$n" | tr -d ' ')"
  done
}

compare() {
  note "## round $ROUND: the comparison (scripts/excel-check-compare.py) and its own test"
  SHOW="python3 -I -B scripts/excel-check-compare-test.py"
  run "$RD/compare-test" python3 -I -B scripts/excel-check-compare-test.py
  check "round $ROUND: the comparison's test exits 0 and ends PASS" same "$RC:$(tail -n 1 "$RD/compare-test")" "0:excel-check-compare-test: PASS"
  SHOW="python3 -I -B scripts/excel-check-compare.py $SR/results-read.txt $SR/results-excel.txt --out <run>/r$ROUND/compare.tsv"
  run "$RD/compare-out" python3 -I -B scripts/excel-check-compare.py "$STAGE/results-read.txt" "$STAGE/results-excel.txt" --out "$RD/compare.tsv"
  check "round $ROUND: the comparison exits 0" same "$RC" 0
  [ -f "$RD/compare.tsv" ] || return 0
  SHOW="tail -n +2 <run>/r$ROUND/compare.tsv | cut -f5 | sort | uniq -c"
  run "$RD/by-result" bash -c 'tail -n +2 "$1" | cut -f5 | sort | uniq -c' _ "$RD/compare.tsv"
  SHOW="tail -n +2 <run>/r$ROUND/compare.tsv | cut -f3,5 | sort | uniq -c"
  run "$RD/by-kind" bash -c 'tail -n +2 "$1" | cut -f3,5 | sort | uniq -c' _ "$RD/compare.tsv"
  check "round $ROUND: the comparison's rows equal the manifest's items" same "$(($(wc -l <"$RD/compare.tsv") - 1))" "$(($(wc -l <"$STAGE/manifest.tsv") - 1))"
  check "round $ROUND: the comparison wrote ASCII alone" same "$(ascii_text "$RD/compare.tsv")" ok
  SHOW="awk -F '\\t' 'NR == 1 || \$5 != \"equal\"' <run>/r$ROUND/compare.tsv"
  run "$RD/not-equal" awk -F '\t' 'NR == 1 || $5 != "equal"' "$RD/compare.tsv"
  NOT_EQUAL=$(($(wc -l <"$RD/not-equal") - 1))
  note "round $ROUND: lines not equal, printed above in full under the header: $NOT_EQUAL (planning classes them, point 4)"
  eval "NE$ROUND=\$NOT_EQUAL"
  check "round $ROUND: the lines not equal and the equal ones add up to the comparison's rows" same "$((NOT_EQUAL + $(awk -F '\t' 'NR > 1 && $5 == "equal"' "$RD/compare.tsv" | wc -l)))" "$(($(wc -l <"$RD/compare.tsv") - 1))"
}

checklist() {
  note "## round $ROUND: the checklist as filled, in full"
  local p="$STAGE/$CHECKLIST_NAME"
  [ -f "$p" ] || { bad "round $ROUND: the filled checklist is there"; return 0; }
  git show "$TOP:$BLANK" >"$RD/blank-checklist"
  note "round $ROUND: the blank checklist is $BLANK at HEAD"
  check "round $ROUND: the blank checklist read for the comparison is the record's (sha256 $BLANK_SHA)" same "$(sha256sum <"$RD/blank-checklist" | cut -d' ' -f1)" "$BLANK_SHA"
  if clean_text "$p"; then
    SHOW="tr -d '\\r' < $SR/$CHECKLIST_NAME"
    run "$RD/checklist-filled" bash -c 'tr -d "\r" <"$1"' _ "$p"
  else
    note "the checklist is not printed: it failed the text check above"
  fi
  check "round $ROUND: each line of the filled checklist begins with the blank checklist's line, the same number of lines" filled_ok "$RD/blank-checklist" "$p"
  local cl
  cl=$(grep -n -m 1 '^case' "$RD/blank-checklist" | cut -d: -f1)
  note "the first line of the blank checklist that begins 'case', found at run time (ruling G 5): line ${cl:-none}"
  if [ -n "$cl" ]; then
    sed "${cl}s/^case/kase/" "$RD/blank-checklist" >"$RD/ctl-checklist"
  else
    cp "$RD/blank-checklist" "$RD/ctl-checklist"
  fi
  accept "round $ROUND: the planted change altered exactly one byte of the blank checklist" same "$(cmp -l "$RD/blank-checklist" "$RD/ctl-checklist" | wc -l | tr -d ' ')" 1
  accept "round $ROUND: the same test refuses a checklist with one line's start changed" not filled_ok "$RD/blank-checklist" "$RD/ctl-checklist"
  accept "round $ROUND: the same test passes the blank checklist against itself" filled_ok "$RD/blank-checklist" "$RD/blank-checklist"
  SHOW="fill_counts <blank checklist> $SR/$CHECKLIST_NAME"
  run "$RD/fill-counts" fill_counts "$RD/blank-checklist" "$p"
  check "round $ROUND: the blank checklist has $N_CHECKLIST lines to fill" grep -q -x -F "lines to fill $N_CHECKLIST" "$RD/fill-counts"
}

machine() {
  note "## the machine section, in full, once (ruling K 2)"
  local p="$STAGE1/$MACHINE1"
  [ -f "$p" ] || { bad "the machine section of round 1 is there"; return 0; }
  check "round 2's machine section is round 1's, byte for byte (ruling K: the first round's file)" cmp -s "$p" "$STAGE2/$MACHINE2"
  reg_text "$p" "$RUN/machine-text"
  note "printed from round 1 with each registered sign written (R) (ruling G 5)"
  if clean_text "$RUN/machine-text"; then
    SHOW="tr -d '\\r' < <run>/machine-text"
    run "$RUN/machine" bash -c 'tr -d "\r" <"$1"' _ "$RUN/machine-text"
  else
    note "the machine section is not printed: it failed the text check above"
  fi
}

ending() {
  note "## the scans of this script, the tree at the end, no target"
  check "this script's text holds no address" not grep -q -E "$EMAIL_RE" "$SELF"
  check "this script's text: ASCII alone, no U+2014" eval '[ "$(ascii_text "$SELF")" = ok ] && ! grep -q -F "$EMDASH" "$SELF"'
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  check "the run built nothing: no target under <run> or <phase> (ruling E 3)" same "$(find "$RUN" "$PHASE" -maxdepth 3 -name target -type d | wc -l | tr -d ' ')" 0
  SHOW="grep -r -l -F '<the NUL warning>' <run>"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN"
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
}

NE1="none counted"
NE2="none counted"
main() {
  header || { note "## summary"; note "stopped: under 40 GiB free"; return 1; }
  repo || return 1
  local r
  for r in 1 2; do
    set_round "$r"
    NOT_EQUAL="none counted"
    stage
    brought
    messages
    compare
    checklist
  done
  machine
  ending
  note "## summary"
  note "round 1: lines not equal between the two modes (reported, not failures): $NE1"
  note "round 2: lines not equal between the two modes (reported, not failures): $NE2"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "results log checks all as expected: yes"; else note "results log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$STAGE1#<stage1>#g" -e "s#$STAGE2#<stage2>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/results.log"
exit "${PIPESTATUS[0]}"
