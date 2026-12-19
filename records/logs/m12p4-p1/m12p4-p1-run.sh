#!/usr/bin/env bash
# Milestone 12 part 4 P1 (specs/0071-excel-check-and-release-0-4-0.md, "The
# tool and the set (P1)", planning's ruling A): the phase driver, made from
# specs/0070 P3's (records/logs/m12p3-p3/m12p3-p3-run-dry2.sh), whose
# environment, gate, tests, budget and --whole sections it keeps as they
# were, with its commit chain, its expected figures and its last sections
# changed. It checks the chain from main as pushed (specs/0070's
# close-out) to the opener's commit: the doc commits of specs/0071 and of
# ruling A with planning's sha256, the cases tool's commit (four files) and
# the opener's (one). It runs the gate, the tests on both targets, the
# core's budget and the counts over the 39 (byte for byte P2's logged
# --whole output). Then the three case files: each workbook written by
# --cases-write with its sha256 (0068's and 0069's beside the logged
# runs'), recalculated by the pinned LibreOffice image and compared by
# --cases-compare, keyed by case id now, each file's figures beside its
# logged run's. Then the Excel route without Excel (ruling A 8): the
# manifest from --cases-manifest, a results file from --cases-results,
# emend-calc's own values with one case planted, and --cases-excel on each
# file, with its controls. Then the opener's change 3 (ruling A 3): each
# function lifted for the new mode has its body at 7c9b5fd, and the five
# modes it had are the file at 7c9b5fd once change 3 is taken out. Then the
# stage and its zip, with each staged file's sha256 and the zip's bytes
# and sha256.
#
# Dry run 2 (ruling B 2): dry run 1's driver with two named fixes, the
# cases module's test count 27 and the third file's four figures passed
# to its check as named variables; with the chain gaining the doc commit
# of ruling B (HEAD; the code commit is its parent and the argument); and
# with the parser of ruling B 4 stated as not run.
#
# Usage: RUN_DIR=<dir> bash m12p4-p1-run.sh <dry|run> <code commit>
#
# dry stages under <run>/stage; run stages under <work>, the work directory
# beside the corpus (ruling A 8: the logged run's stage is the one that
# goes to the maintainer, after its record). RUN_DIR must not exist and
# must be under the phase directory. <code commit> must be HEAD with the
# tree clean. Builds go into RUN_DIR/target and RUN_DIR/size-target,
# removed last. The script changes no file of the repository.
#
# The corpus is read by calc-survey --whole alone. The script counts the
# corpus directory's files with find | wc -l and never prints a file name;
# --whole's output goes to a file, and the log prints its sha256, its
# summary lines and the lines the comparison takes out or finds different
# (workbook ids, keys and counts alone). Every value the cases print is a
# case's, and fictional.
#
# There is no zip program here: the zip is made with Python's standard
# zipfile module (python3 -m zipfile -c), and listed back with -l.
# PowerShell is not run: the opener is checked as text. Ruling B 4 allows
# the host's Windows PowerShell to parse it if no file is written on the
# Windows side; Windows PowerShell 5.1 writes its startup profile file
# (StartupProfileData-NonInteractive) under the account's local
# application data each time it starts, so that limit cannot hold and the
# check is recorded as not run.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output and nothing else, except where a line says the
# output went to a file; every line the script itself prints begins "# ".
# A check prints "# <what>: as-expected" or "# <what>: no"; a control
# "# control: <what>: ..."; a result that is not a failure of the run
# prints "# FINDING: ...". The roots <target-root>, <size-root>, <run>,
# <phase>, <build>, <repo>, <corpus>, <work> and <home> stand in for the
# paths. The home-path check reads the whole log once it is written and its
# count is the log's last line.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m12p4-p1-run.sh <dry|run> <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp diff env bash cargo rustc rustup find df rm size podman timeout cp comm python3 stat"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly BUILD=$HOME/.cache/emend-build
readonly PHASE=$BUILD/m12p4-p1
readonly CORPUS=$HOME/emend-testing/corpus
readonly WORK=$HOME/emend-testing/work
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly W=$RUN/work
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2
if [ "$MODE" = dry ]; then STAGE_PARENT=$RUN/stage; else STAGE_PARENT=$WORK; fi
readonly STAGE_PARENT
STAGE_NAME=excel-check-m12-$(date -u +%Y-%m-%d)
readonly STAGE_NAME
readonly STAGE=$STAGE_PARENT/$STAGE_NAME
readonly ZIP=$STAGE_PARENT/$STAGE_NAME.zip

# main as pushed (specs/0070's close-out, ruling L), the phase's base; the
# doc commit of specs/0071 and of ruling A with their files and planning's
# sha256; the cases tool's commit and the opener's (the code commit).
readonly PUSHED=6f23cdd5033b986a6c17baca896d732e1b6a1f19
readonly DOC1=7c9b5fd
readonly DOC1_FILES="ROADMAP.md specs/0070-calc-functions-fifth-set.md specs/0071-excel-check-and-release-0-4-0.md "
readonly DOC1_SHAS="81d00ce37c81cccb6060177c1e4de7a8457430ba6be89360676be498d8045dd8 df7239fec6c31a046e83f0cb1feefaaec63218c6966866190d2eb47819127b88 778b9ebf0d5650b5a9330221dd7685fcb6d5bdd38e9660e8bb96c29309c23b09 "
readonly DOC2=39e8464
readonly DOC2_FILES="specs/0071-excel-check-and-release-0-4-0.md "
readonly DOC2_SHAS="33e04ee69d3fef6ab99aed0d48eeaa0ff29c8ce0c0df8620e964651f05a108d6 "
readonly TOOL=6a11143
readonly TOOL_FILES="tools/calc-survey/cases/0070.txt tools/calc-survey/src/cases.rs tools/calc-survey/src/cases/tests.rs tools/calc-survey/src/main.rs "
readonly OPENER=scripts/excel-check-open.ps1
readonly CODE_FILES="$OPENER "
readonly AHEAD=4
# The doc commit of ruling B: HEAD, its parent the code commit.
readonly DOC3=58b7fcf
readonly DOC3_FILES="specs/0071-excel-check-and-release-0-4-0.md "
readonly DOC3_SHAS="d8ae92e14eacf10d0e73fc25e4833210cd0773f438ff5f7c4b82092fb27379f3 "
# The opener as it stood before change 3 (the doc commit of specs/0071).
readonly OPENER_BASE=$DOC1
# The functions change 3 lifts (ruling A 3).
readonly LIFTED="Escape Unescape Kind-Value Prop Machine-Line"
# The three case files, their workbook names on the stage, and their
# logged reference runs' figures: written agree differ refused, untagged
# differ and refused 0 (records/logs/m12p1-p3/run.log lines 1958-1968,
# records/logs/m12p2-p4/run.log lines 2024-2034,
# records/logs/m12p3-p3/run.log lines 2213-2223).
readonly FILES="0068 0069 0070"
declare -rA WANT_LO=([0068]="387 317 68 0" [0069]="281 224 44 11" [0070]="136 79 46 9")
# The workbooks the logged runs wrote (records/logs/m12p3-p3/run.log lines
# 2192, 2187 and 2204); 0070's changes with irr-18 (ruling A 6).
declare -rA WANT_SHA=([0068]=6da751d4a27c3927fda329226f79b51a26623e120ca3940038961b85484666a4 [0069]=73b15d3b67e34bc1480118474f885e5b59725d714c30955b2734ee57736b93fd [0070]=56c1c94e501a4d02958e7b481b06285feef95a6c7c6e5f47bf0c5a20c6dcb75b)
# The case ruling A 6 adds.
readonly NEW_CASE=irr-18
readonly NEW_LINE="irr-18	IRR	IRR(TRUE)	-	E5-irr-text"
# The LibreOffice plant (P3's) and the Excel route's plant: an untagged
# case whose value is a number, SUMSQ(3,4).
readonly LO_PLANT_FILE=0070
readonly LO_PLANT_ID=npv-9
readonly XL_PLANT_FILE=0068
readonly XL_PLANT_ID=sumsq-1
# The date the cases are given (specs/0069 ruling J 3).
readonly WANT_DATE=2027-03-09T14:25:36.000
# The base of the line comparison: P2's logged --whole output, sha256 as
# records/logs/m12p3-p2/run.log line 1837 prints it.
readonly BASE_WHOLE=$BUILD/m12p3-p2/logged/whole.txt
readonly BASE_WHOLE_SHA=02ff07cf2fec38cdfe680dc4cb9a527120438b3c71dc499b8bc27467883dde29
# The counts over the 39: records/compare-ironcalc-2026-12-17-f7d5939.md,
# the emend-calc rows (equal through specs/0070 P3).
readonly RECORD=records/compare-ironcalc-2026-12-17-f7d5939.md
readonly WANT_BOOKS=39
# The core's budget: records/logs/m12p3-p3/run.log (456344).
readonly BUDGET_WANT=456344
# emend-calc's tests: P3's 343, unchanged; calc-survey's: P3's 133 and the
# tool commit's 12, 24 in the cases module; ref-survey's 31, untouched.
readonly CALC_TESTS=343
readonly CALC_MODS="eval:34 eval::aggregate:22 eval::area:7 eval::criteria:11 eval::database:20 eval::dates:38 eval::financial:15 eval::functions:17 eval::information:7 eval::lookup:22 eval::math:13 eval::names:17 eval::numeric:9 eval::statistics:6 eval::table:6 eval::text:26 graph:18 parser:17 recalc:28 value:10"
readonly TOOL_TESTS=145
readonly CASES_TESTS=27
readonly SURVEY_TESTS=31
# The pinned LibreOffice image and its run, as specs/0065 P4b
# (records/logs/m11p5-p4b/m11p5-p4b-run.sh lines 185-187 and 712-729).
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1
readonly LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"


FAILS=0
OKS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
sub() { ( eval "$1" ); }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
same() { [ "$1" = "$2" ]; }
digits() { [[ "$1" =~ ^[0-9]+$ ]]; }
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
# quiet: as run, but stdout kept in the file and stderr in <file>.err, not
# printed.
quiet() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  note "(output to a file, not printed)"
  "$@" >"$f" 2>"$f.err"
  RC=$?
  SHOW=""
}
SHOW=""
EMDASH=$(printf '\342\200\224')
blob_sha() { git show "$1:$2" | sha256sum | cut -d' ' -f1; }
names_of() { git show --name-only --format= "$1" | sort | tr '\n' ' '; }
tot() { awk -F '\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
totsum() { awk -F '\t' -v p="$2" '$1 == "total" && index($2, p) == 1 { s += $3; f = 1 } END { if (f) print s + 0; else print "none" }' "$1"; }
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }
# The record's emend-calc row for a set ("written by Excel" or "all"):
# read agree differ kept refused stale, as the table prints them.
record_row() { awk -F' [|] ' -v set="$2" '$1 == "| " set && $3 == "emend-calc" { print $4, $5, $6, $9, $10, substr($11, 1, length($11) - 2) }' "$1"; }

message_ok() {
  local m=$1 last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  [ "$(printf "%s\n" "$last" | grep -c -x -F "$COAUTH")" = 1 ] || return 1
  [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || return 1
  ! printf "%s\n" "$m" | grep -q -i -E "^Claude-Session:"
}

env_check() {
  note "## the environment"
  SHOW="df -B1 --output=avail <phase>"
  run "$W/free" df -B1 --output=avail "$PHASE"
  local free
  free=$(tail -n 1 "$W/free" | tr -d ' ')
  digits "$free" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under 40 GiB"
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building"; return 1; fi
  ok "at least 40 GiB free before building"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; return 1; fi
  ok "ANTHROPIC_API_KEY is unset"
  local v
  for v in CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_CRATES_IO_TOKEN; do
    if [ -n "${!v+set}" ]; then bad "$v is absent"; else ok "$v is absent"; fi
  done
  run "$W/rustup" rustup --version
  run "$W/rustc" rustc --version
  check "rustc is the pinned 1.98.1 (rust-toolchain.toml)" grep -q -E '^rustc 1\.98\.1 ' "$W/rustc"
  SHOW="find <corpus> -maxdepth 1 -type f | wc -l"
  run "$W/corpus-files" bash -c 'find "$1" -maxdepth 1 -type f | wc -l' _ "$CORPUS"
  SHOW="find <corpus> -maxdepth 1 -type f -regextype posix-extended -regex '.*/[0-9a-f]{12}\\.(xlsx|xlsm|xltx)' | wc -l"
  run "$W/corpus-books" bash -c 'find "$1" -maxdepth 1 -type f -regextype posix-extended -regex ".*/[0-9a-f]{12}\\.(xlsx|xlsm|xltx)" | wc -l' _ "$CORPUS"
  check "the corpus directory directly holds $WANT_BOOKS files, each named as a corpus workbook" same "$(tr -d ' ' <"$W/corpus-files"):$(tr -d ' ' <"$W/corpus-books")" "$WANT_BOOKS:$WANT_BOOKS"
}


commits() {
  note "## the commits"
  local code f i
  code=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  CODE=$code
  run "$W/log" git log -5 --format='%H %P %s' "$CODE"
  check "HEAD is ${DOC3} (the doc commit of ruling B) and its parent the code commit" sub 'same "$(git rev-parse HEAD)" "$(git rev-parse "$DOC3")" && same "$(git rev-parse HEAD^1)" "$CODE"'
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$(git rev-parse HEAD^1)" = "$CODE" ] && [ ! -s "$W/status" ] || return 1
  check "the doc commit ${DOC3} holds exactly $DOC3_FILES with ruling B's sha256, so HEAD's tree is the code commit's but for the spec" sub 'same "$(names_of "$DOC3")" "$DOC3_FILES" && same "$(blob_sha "$DOC3" specs/0071-excel-check-and-release-0-4-0.md)" "$(echo $DOC3_SHAS | cut -d" " -f1)" && same "$(git diff --name-only "$CODE" HEAD | tr "\n" " ")" "$DOC3_FILES"'
  check "each message of ${DOC3} is ASCII alone with the one trailer" sub 'message_ok "$(git log -1 --format=%B "$DOC3")"' 
  check "the code commit's parent is ${TOOL} (the cases tool's commit)" same "$(git rev-parse "$CODE^1")" "$(git rev-parse "$TOOL")"
  check "${TOOL}'s parent is ${DOC2} (the doc commit of ruling A)" same "$(git rev-parse "$TOOL^1")" "$(git rev-parse "$DOC2")"
  check "${DOC2}'s parent is ${DOC1} (the doc commit of specs/0071)" same "$(git rev-parse "$DOC2^1")" "$(git rev-parse "$DOC1")"
  check "${DOC1}'s parent is ${PUSHED:0:7} (main as pushed)" same "$(git rev-parse "$DOC1^1")" "$PUSHED"
  check "${PUSHED:0:7} is $AHEAD commits behind the code commit, none of them a merge" sub 'same "$(git rev-list --count "$PUSHED..$CODE")" "$AHEAD" && same "$(git rev-list --min-parents=2 --count "$PUSHED..$CODE")" 0'
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is ${PUSHED:0:7}" same "$(cat "$W/remote")" "$PUSHED"
  check "each message from ${PUSHED:0:7} to the code commit is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line" sub '
    for c in $(git rev-list "$PUSHED..$CODE"); do message_ok "$(git log -1 --format=%B "$c")" || exit 1; done'
  accept "the same test over a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  accept "the same test over a planted message with a body line \"Changed: x\" in its last paragraph fails" not message_ok "$(printf 'x\n\nChanged: x\n%s\n' "$COAUTH")"
  check "the doc commit ${DOC1} holds exactly $DOC1_FILES" same "$(names_of "$DOC1")" "$DOC1_FILES"
  i=0; for f in $DOC1_FILES; do i=$((i + 1)); check "$f at ${DOC1} has planning's sha256" same "$(blob_sha "$DOC1" "$f")" "$(echo $DOC1_SHAS | cut -d' ' -f$i)"; done
  check "the doc commit ${DOC2} holds exactly $DOC2_FILES" same "$(names_of "$DOC2")" "$DOC2_FILES"
  check "specs/0071 at ${DOC2} has ruling A's sha256" same "$(blob_sha "$DOC2" specs/0071-excel-check-and-release-0-4-0.md)" "$(echo $DOC2_SHAS | cut -d' ' -f1)"
  check "the tool commit ${TOOL} holds exactly $TOOL_FILES" same "$(names_of "$TOOL")" "$TOOL_FILES"
  check "the code commit holds exactly $CODE_FILES" same "$(names_of "$CODE")" "$CODE_FILES"
  SHOW="git diff -U0 $DOC2 $TOOL -- tools/calc-survey/cases"
  run "$W/case-diff" git diff -U0 "$DOC2" "$TOOL" -- tools/calc-survey/cases
  check "the case files change by one added line, ruling A 6's irr-18, after irr-17" sub '
    same "$(grep -c -E "^[-+][^-+]" "$W/case-diff")" 1 && same "$(grep -E "^\+[^+]" "$W/case-diff" | cut -c2-)" "$NEW_LINE" &&
    same "$(git show "$TOOL:tools/calc-survey/cases/0070.txt" | grep -B1 -x -F "$NEW_LINE" | head -n 1 | cut -f1)" irr-17'
  SHOW="git diff --name-only $PUSHED $CODE -- crates Cargo.lock Cargo.toml tools scripts"
  run "$W/changed" git diff --name-only "$PUSHED" "$CODE" -- crates Cargo.lock Cargo.toml tools scripts
  check "from ${PUSHED:0:7} to the code commit no crate, manifest or lock file changes; of the tools and scripts the tool commit's four and the opener alone" same "$(sort "$W/changed" | tr '\n' ' ')" "$(echo $OPENER $TOOL_FILES | tr ' ' '\n' | sort | tr '\n' ' ')"
  SHOW="git grep -n -E 'unsafe' $CODE -- tools/calc-survey/src/cases.rs tools/calc-survey/src/cases"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- tools/calc-survey/src/cases.rs tools/calc-survey/src/cases
  check "no mention of unsafe in the cases module" same "$(wc -c <"$W/unsafe" | tr -d ' ')" 0
  check "no U+2014 and no byte outside printable ASCII, tab and newline in the files the four commits hold" sub '
    for f in $(echo $TOOL_FILES $CODE_FILES $DOC1_FILES $DOC2_FILES | tr " " "\n" | sort -u); do
      git show "$CODE:$f" >"$W/blob" || exit 1
      [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1
      [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1
    done'
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
  SHOW="git grep -n -F -e 'FUNCTIONS: [(&str, Function, usize, usize); 141]' -e 'pub const ALL: [Class; 21]' $CODE -- crates/emend-calc/src"
  run "$W/counts" git grep -n -F -e 'FUNCTIONS: [(&str, Function, usize, usize); 141]' -e 'pub const ALL: [Class; 21]' "$CODE" -- crates/emend-calc/src
  check "the code commit has 141 functions and 21 classes, each declared once" sub '[ "$(wc -l <"$W/counts" | tr -d " ")" = 2 ] && grep -q "/functions\.rs:" "$W/counts" && grep -q "/eval\.rs:" "$W/counts"'
  for f in $FILES; do
    SHOW="git check-ignore -v --no-index tools/calc-survey/cases/$f.txt"
    run "$W/ignored-$f" git check-ignore -v --no-index "tools/calc-survey/cases/$f.txt"
    check "the case file $f.txt is not ignored (no line)" same "$(wc -c <"$W/ignored-$f" | tr -d ' ')" 0
  done
}

gate() {
  note "## the gate, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
  SHOW="CARGO_TARGET_DIR=<target-root> cargo tree --locked -p emend-calc -e normal --depth 1 --prefix none"
  run "$W/tree" env CARGO_TARGET_DIR="$TR" cargo tree --locked -p emend-calc -e normal --depth 1 --prefix none
  check "emend-calc depends on emend alone" sub 'same "$RC" 0 && same "$(sed -n "2,\$p" "$W/tree" | sed "/^$/d" | cut -d" " -f1 | tr "\n" " ")" "emend "'
}

passed() { awk '/^test result: ok\./ { s += $4 } END { print s + 0 }' "$1"; }
failed_any() { grep -q -E '^test result: FAILED|^error' "$1"; }

tests() {
  note "## the tests on both targets"
  local spec label want args tgt f m mod n
  for tgt in host "$I686"; do
    for spec in "emend-calc|$CALC_TESTS|-p emend-calc --lib" "calc-survey|$TOOL_TESTS|-p calc-survey" "ref-survey|$SURVEY_TESTS|-p ref-survey"; do
      label=${spec%%|*}; want=${spec#*|}; want=${want%%|*}; args=${spec##*|}
      f="$W/test-$label-$tgt"
      if [ "$tgt" = host ]; then
        SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked $args"
        # shellcheck disable=SC2086
        run "$f" env CARGO_TARGET_DIR="$TR" cargo test --locked $args
      else
        SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked --target $I686 $args"
        # shellcheck disable=SC2086
        run "$f" env CARGO_TARGET_DIR="$TR" cargo test --locked --target "$I686" $args
      fi
      check "$label's tests on $tgt pass, $want of them" sub 'same "$RC" 0 && not failed_any "$f" && same "$(passed "$f")" "$want"'
    done
    check "calc-survey on $tgt: the cases module ran $CASES_TESTS tests, each ok" same "$(grep -c -E "^test cases::tests::[a-z0-9_]+ \.\.\. ok$" "$W/test-calc-survey-$tgt")" "$CASES_TESTS"
    f="$W/test-emend-calc-$tgt"
    for m in $CALC_MODS; do
      mod=${m%:*}; n=${m##*:}
      check "emend-calc on $tgt: module $mod ran $n tests, each ok" same "$(grep -c -E "^test ${mod}::(tests::)?[a-z0-9_]+ \.\.\. ok$" "$f")" "$n"
    done
  done
  printf 'test result: ok. 5 passed; 0 failed\ntest result: ok. 2 passed; 0 failed\n' >"$RUN/ctl-passed"
  accept "the passed count over a planted output of two result lines is 7" same "$(passed "$RUN/ctl-passed")" 7
  printf 'test eval::tests::a ... ok\ntest eval::aggregate::tests::b ... ok\ntest eval::tests::c ... FAILED\n' >"$RUN/ctl-mod"
  accept "the module count over a planted output counts eval's ok line alone (1), not its submodule's or a failed one" same "$(grep -c -E "^test eval::(tests::)?[a-z0-9_]+ \.\.\. ok$" "$RUN/ctl-mod")" 1
}

sizes() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
    # shellcheck disable=SC2086
    set -- $b; label=$1; bin=$2; feat=$3
    SHOW="CARGO_TARGET_DIR=<size-root> cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
    run "$W/build-$label" env CARGO_TARGET_DIR="$SR" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    check "the $label build exits 0 with no warning" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$label")" 0'
    SHOW="size -A <size-root>/$I686/size/$bin"
    run "$W/size-$label" size -A "$SR/$I686/size/$bin"
    f="$W/size-$label"; SECT[$label]=$(total_of "$f")
    check "the $label figure was read (digits) and the binary is stripped" sub 'digits "${SECT[$label]}" && same "$(unstripped_of "$f")" 0'
  done
  printf 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n' >"$RUN/ctl-size"
  accept "the readers take exactly 12345 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 1"
  BUDGET=$(( ${SECT[format]:-0} - ${SECT[zipxml]:-0} ))
  note "the budget: probe-emend-format-write-xml ${SECT[format]} - probe-zip-xml ${SECT[zipxml]} = $BUDGET"
  check "the core's budget is unchanged at $BUDGET_WANT" same "$BUDGET" "$BUDGET_WANT"
}

whole() {
  note "## the counts over the 39 (the spec's acceptance)"
  local cs=$TR/release/calc-survey wh=$RUN/whole.txt ex al rex ral
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  mkdir -p "$RUN/emend-values"
  : >"$RUN/cells.tsv"
  SHOW="CALC_SURVEY_VALUES=<run>/emend-values CALC_SURVEY_CELLS=<run>/cells.tsv <target-root>/release/calc-survey --whole <corpus>"
  quiet "$wh" env CALC_SURVEY_VALUES="$RUN/emend-values" CALC_SURVEY_CELLS="$RUN/cells.tsv" "$cs" --whole "$CORPUS"
  note "exit $RC; $(wc -l <"$wh") lines; stderr bytes $(wc -c <"$wh.err"); sha256 $(sha256sum <"$wh" | cut -d' ' -f1)"
  check "--whole exits 0 with nothing on stderr" same "$RC:$(wc -c <"$wh.err" | tr -d ' ')" "0:0"
  grep -E '^summary	' "$wh"
  check "--whole read $WANT_BOOKS workbooks, none unreadable, and its summary says whole yes" same "$(tot "$wh" workbook.read) $(tot "$wh" workbook.unreadable) $(awk -F'\t' '$1 == "summary" && $2 == "whole" { print $3 }' "$wh")" "$WANT_BOOKS 0 yes"
  ex="$(tot "$wh" by.whole.excel.read) $(totsum "$wh" by.whole.excel.agree.) $(tot "$wh" by.whole.excel.differ) $(tot "$wh" by.whole.excel.kept) $(totsum "$wh" by.whole.excel.refused.) $(tot "$wh" by.whole.excel.stale)"
  al="$(tot "$wh" whole.read) $(totsum "$wh" whole.agree.) $(tot "$wh" whole.differ) $(tot "$wh" whole.kept) $(totsum "$wh" whole.refused.) $(tot "$wh" whole.stale)"
  note "written by Excel (read agree differ kept refused stale): $ex"
  note "all (read agree differ kept refused stale): $al"
  SHOW="grep -n -E '^[|] (written by Excel|all) [|] [0-9]+ [|] emend-calc [|]' $RECORD"
  run "$W/record-rows" grep -n -E '^[|] (written by Excel|all) [|] [0-9]+ [|] emend-calc [|]' "$RECORD"
  rex=$(record_row "$RECORD" "written by Excel"); ral=$(record_row "$RECORD" all)
  note "the record's emend-calc rows: written by Excel $rex; all $ral"
  accept "the record reader takes six figures for each row (1640 1633 3 2 2 0 and 263528 263043 175 277 3 30, as the record was read when this script was written)" same "$rex|$ral" "1640 1633 3 2 2 0|263528 263043 175 277 3 30"
  check "the Excel-written counts are the record's" same "$ex" "$rex"
  check "the counts over all are the record's" same "$al" "$ral"
  [ "$ex|$al" = "$rex|$ral" ] || finding "the counts over the 39 changed against $RECORD (ruling A 5 / the spec's acceptance)"

  note "### the comparison with P2's logged --whole output"
  SHOW="sha256sum <build>/m12p3-p2/logged/whole.txt"
  run "$W/base-sha" sha256sum "$BASE_WHOLE"
  check "the base is P2's logged output (sha256 ${BASE_WHOLE_SHA:0:8}..., records/logs/m12p3-p2/run.log line 1837)" same "$(cut -d' ' -f1 "$W/base-sha")" "$BASE_WHOLE_SHA"
  SHOW="cmp <build>/m12p3-p2/logged/whole.txt <the fresh output>"
  run "$W/whole-cmp" cmp "$BASE_WHOLE" "$wh"
  check "the fresh output is P2's, byte for byte (the corpus calls none of the five database functions, so ruling H 2 changes no corpus value, and the phase changes no --whole code)" same "$RC" 0
  [ "$RC" = 0 ] || finding "the --whole output differs from P2's"
}


lo_copy() {
  local label=$1 indir=$2 base=$3 copy=$4 name other
  name=emend-lo-m12p4p1-$$-$label
  SHOW="timeout --signal=KILL $LO_TIMEOUT_S podman run --rm --name <name> --network=none --userns=keep-id -v <in>:/in:ro -v <run>/copies:/out $LO_IMAGE_ID 'macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")'"
  run "$W/lo-$label" timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id \
    -v "$indir":/in:ro -v "$RUN/copies":/out "$LO_IMAGE_ID" \
    "macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")"
  LO_RC=$RC
  if [ "$RC" -eq 124 ] || [ "$RC" -ge 128 ]; then podman rm -f --time 0 "$name" </dev/null >"$W/lo-$label.rm" 2>&1; fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$W/lo-$label" | grep -c .)
  check "LibreOffice on $label: exit 0, the copy written, no output line but the javaldx warning" sub 'same "$LO_RC" 0 && [ -s "$RUN/copies/$copy" ] && same "$other" 0'
}


# A compare output's summary value.
summ() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
# A case's state in a comparison: differ, refused or agree.
state_of() { awk -F '\t' -v id="$2" '($1 == "differ" || $1 == "refused") && $2 == id { print $1; f = 1 } END { if (!f) print "agree" }' "$1"; }
# The counts that must be 0 for a comparison to be whole, beside the stale
# count (ruling A 1).
zeros() { echo "$(summ "$1" stale) $(summ "$1" not_read) $(summ "$1" mismatched) $(summ "$1" not_reported) $(summ "$1" cases_missing)"; }

cases() {
  note "## the reference runs of the three case files (LibreOffice, keyed by case id)"
  local cs=$TR/release/calc-survey f c cmp lines written want ag df rf l
  mkdir -p "$RUN/cases" "$RUN/copies"
  for f in $FILES; do
    c=tools/calc-survey/cases/$f.txt; cmp=$RUN/compare-$f.txt
    note "### $f.txt"
    check "the case file read is the committed one" same "$(sha256sum <"$c" | cut -d' ' -f1)" "$(blob_sha "$CODE" "$c")"
    lines=$(grep -c -v -E '^#' "$c")
    note "case lines in $f.txt (comments not counted): $lines"
    SHOW="<target-root>/release/calc-survey --cases-write $c <run>/cases/cases-$f.xlsx"
    run "$W/write-$f" "$cs" --cases-write "$c" "$RUN/cases/cases-$f.xlsx"
    written=$(awk -F '\t' '$1 == "cases" && $2 == "written" { print $3 }' "$W/write-$f")
    check "the generator exits 0 and writes as many cases as the file's case lines ($lines)" sub 'same "$RC" 0 && same "$written" "$lines"'
    SHOW="sha256sum <run>/cases/cases-$f.xlsx"
    run "$W/sha-$f" sha256sum "$RUN/cases/cases-$f.xlsx"
    if [ "$f" = 0070 ]; then
      note "0070's workbook beside P3's logged run's (${WANT_SHA[$f]:0:8}..., records/logs/m12p3-p3/run.log line 2204): it gains irr-18, so it differs"
      check "0070's workbook is not P3's (irr-18 is in it)" not same "$(cut -d' ' -f1 "$W/sha-$f")" "${WANT_SHA[$f]}"
    else
      check "$f's workbook is the one the logged run wrote (${WANT_SHA[$f]:0:8}...): ruling J 2's literal point changes none" same "$(cut -d' ' -f1 "$W/sha-$f")" "${WANT_SHA[$f]}"
    fi
    lo_copy "$f" "$RUN/cases" "cases-$f.xlsx" "cases-$f.xlsx"
    SHOW="<target-root>/release/calc-survey --cases-compare $c <run>/cases/cases-$f.xlsx <run>/copies/cases-$f.xlsx"
    run "$cmp" "$cs" --cases-compare "$c" "$RUN/cases/cases-$f.xlsx" "$RUN/copies/cases-$f.xlsx"
    check "the comparison exits 0: whole" same "$RC" 0
    check "the cases read equal the cases written ($lines)" same "$(summ "$cmp" cases_read):$(summ "$cmp" cases_written)" "$lines:$lines"
    check "stale, not read, mismatched, not reported and missing are each 0 (ruling A 1)" same "$(zeros "$cmp")" "0 0 0 0 0"
    check "each control, stored as 999, came back 6" sub 'same "$(summ "$cmp" controls_right)" 2 && same "$(grep -c -E "^control	ctl-[12]	6\.0	yes$" "$cmp")" 2'
    check "the comparison names the date the cases were given ($WANT_DATE)" same "$(summ "$cmp" date)" "$WANT_DATE"
    ag=$(summ "$cmp" agree); df=$(summ "$cmp" differ); rf=$(summ "$cmp" refused)
    note "the totals: agree $ag, differ $df, refused $rf; untagged differ $(summ "$cmp" untagged_differ), refused $(summ "$cmp" untagged_refused); tagged agree $(summ "$cmp" tagged_agree)"
    check "agree, differ and refused are the cases read less the two controls" same "$(( ag + df + rf ))" "$(( lines - 2 ))"
    # shellcheck disable=SC2086
    read -r LW LA LD LR <<<"${WANT_LO[$f]}"
    if [ "$f" = 0070 ]; then
      note "irr-18 (ruling A 6): $(state_of "$cmp" "$NEW_CASE")"
      awk -F '\t' -v id="$NEW_CASE" '($1 == "differ" || $1 == "refused") && $2 == id { printf "#   %s\n", $0 }' "$cmp"
      check "0070's figures are P3's logged run's ($LW $LA $LD $LR) and irr-18, one more case in agree or differ, none untagged" sub '
        st=$(state_of "$cmp" "$NEW_CASE")
        case $st in agree) w="$(( LA + 1 )) $LD $LR" ;; differ) w="$LA $(( LD + 1 )) $LR" ;; *) exit 1 ;; esac
        same "$ag $df $rf $(summ "$cmp" untagged_differ):$(summ "$cmp" untagged_refused)" "$w 0:0" && same "$lines" "$(( LW + 1 ))"'
    else
      check "$f's figures are its logged run's: written $LW, agree $LA, differ $LD, refused $LR, none untagged" same "$lines $ag $df $rf $(summ "$cmp" untagged_differ):$(summ "$cmp" untagged_refused)" "$LW $LA $LD $LR 0:0"
    fi
    note "a case tagged with a cause in LibreOffice that agrees: $(summ "$cmp" cause_tagged_agree)"
    [ "$(summ "$cmp" cause_tagged_agree)" = 0 ] || finding "$f: a case tagged with a cause in LibreOffice agrees: $(summ "$cmp" cause_tagged_agree)"
    while IFS= read -r l; do
      finding "$f: an untagged case: $l"
    done < <(awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 == "-"' "$cmp")
  done
  note "### the spec's control: a planted copy of $LO_PLANT_FILE, one reference value changed"
  c=tools/calc-survey/cases/$LO_PLANT_FILE.txt; cmp=$RUN/compare-$LO_PLANT_FILE.txt
  SHOW="<target-root>/release/calc-survey --cases-plant $c <run>/copies/cases-$LO_PLANT_FILE.xlsx $LO_PLANT_ID <run>/copies/planted.xlsx"
  run "$W/plant" "$cs" --cases-plant "$c" "$RUN/copies/cases-$LO_PLANT_FILE.xlsx" "$LO_PLANT_ID" "$RUN/copies/planted.xlsx"
  check "the plant exits 0" same "$RC" 0
  SHOW="<target-root>/release/calc-survey --cases-compare $c <run>/cases/cases-$LO_PLANT_FILE.xlsx <run>/copies/planted.xlsx (output to a file, its lines that differ from the comparison's below)"
  quiet "$RUN/compare-planted.txt" "$cs" --cases-compare "$c" "$RUN/cases/cases-$LO_PLANT_FILE.xlsx" "$RUN/copies/planted.xlsx"
  diff "$cmp" "$RUN/compare-planted.txt"
  accept "the planted copy's differences are the comparison's plus exactly one, $LO_PLANT_ID" sub 'same "$(summ "$RUN/compare-planted.txt" differ)" "$(( $(summ "$cmp" differ) + 1 ))" && same "$(grep -c -E "^differ	$LO_PLANT_ID	" "$RUN/compare-planted.txt")" 1'
}

excel_route() {
  note "## the Excel route without Excel (ruling A 8): emend-calc's own values stand in for Excel's"
  local cs=$TR/release/calc-survey f c x out rf lo plant n
  mkdir -p "$RUN/excel"
  printf '# set m12\ncase\tfile\trow\n' >"$RUN/excel/manifest.tsv"
  for f in $FILES; do
    c=tools/calc-survey/cases/$f.txt
    SHOW="<target-root>/release/calc-survey --cases-manifest $c cases-$f.xlsx >> <run>/excel/manifest.tsv"
    run "$W/manifest-$f" "$cs" --cases-manifest "$c" "cases-$f.xlsx"
    check "the manifest lines of $f exit 0, one a case" sub 'same "$RC" 0 && same "$(wc -l <"$W/manifest-$f" | tr -d " ")" "$(grep -c -v -E "^#" "$c")"'
    cat "$W/manifest-$f" >>"$RUN/excel/manifest.tsv"
  done
  n=$(( $(wc -l <"$RUN/excel/manifest.tsv") - 2 ))
  note "manifest.tsv: $n case lines, sha256 $(sha256sum <"$RUN/excel/manifest.tsv" | cut -d' ' -f1)"
  printf 'case\tfile\trow\tid_read\tkind\tvalue\tformula\tformula2\thasarray\thasspill\tmessage\n' >"$RUN/excel/results-cases12.txt"
  for f in $FILES; do
    c=tools/calc-survey/cases/$f.txt; plant=""
    [ "$f" = "$XL_PLANT_FILE" ] && plant=$XL_PLANT_ID
    SHOW="<target-root>/release/calc-survey --cases-results $c <run>/cases/cases-$f.xlsx cases-$f.xlsx $plant >> <run>/excel/results-cases12.txt (output to the file)"
    # shellcheck disable=SC2086
    quiet "$W/results-$f" "$cs" --cases-results "$c" "$RUN/cases/cases-$f.xlsx" "cases-$f.xlsx" $plant
    check "the results of $f exit 0 with nothing on stderr" same "$RC:$(wc -c <"$W/results-$f.err" | tr -d ' ')" "0:0"
    cat "$W/results-$f" >>"$RUN/excel/results-cases12.txt"
  done
  note "results-cases12.txt: $(( $(wc -l <"$RUN/excel/results-cases12.txt") - 1 )) lines, sha256 $(sha256sum <"$RUN/excel/results-cases12.txt" | cut -d' ' -f1)"
  check "the results lines name the manifest's (case, file, row), in its order" same "$(sed 1d "$RUN/excel/results-cases12.txt" | cut -f1-3)" "$(sed 1,2d "$RUN/excel/manifest.tsv")"
  for f in $FILES; do
    c=tools/calc-survey/cases/$f.txt; x=$RUN/excel-$f.txt; lo=$RUN/compare-$f.txt
    note "### --cases-excel, $f"
    SHOW="<target-root>/release/calc-survey --cases-excel $c <run>/cases/cases-$f.xlsx cases-$f.xlsx <run>/excel/results-cases12.txt"
    run "$x" "$cs" --cases-excel "$c" "$RUN/cases/cases-$f.xlsx" "cases-$f.xlsx" "$RUN/excel/results-cases12.txt"
    check "the comparison exits 0: whole, and its first line names the source excel" sub 'same "$RC" 0 && same "$(head -n 1 "$x")" "summary	source	excel"'
    check "stale, not read, mismatched, not reported and missing are each 0; no line of another case" same "$(zeros "$x") $(summ "$x" unknown_lines)" "0 0 0 0 0 0"
    check "each control came back 6" same "$(summ "$x" controls_right)" 2
    check "two_step, implicit and array are each 0" same "$(summ "$x" two_step) $(summ "$x" implicit) $(summ "$x" array)" "0 0 0"
    rf=$(summ "$lo" refused)
    check "the refusals are the LibreOffice run's ($rf): emend-calc's side alone decides a refusal" same "$(summ "$x" refused)" "$rf"
    if [ "$f" = "$XL_PLANT_FILE" ]; then
      check "one difference, the planted $XL_PLANT_ID, untagged" sub 'same "$(summ "$x" differ):$(summ "$x" untagged_differ)" "1:1" && grep -q -E "^differ	$XL_PLANT_ID	SUMSQ	-	25\.0	26\.0$" "$x"'
    else
      check "no difference" same "$(summ "$x" differ)" 0
    fi
    check "agree is the cases less the controls, the refusals and the differences" same "$(summ "$x" agree)" "$(( $(summ "$x" cases_written) - 2 - $(summ "$x" refused) - $(summ "$x" differ) ))"
    out=$(awk -F '\t' '$1 == "refused" && $4 ~ /^LO-/' "$x" | wc -l | tr -d ' ')
    note "cases tagged with a cause in LibreOffice that agree on this route: $(summ "$x" cause_tagged_agree) (expected: the two sides are one; not a finding here)"
    check "every case tagged with a cause in LibreOffice and not refused agrees on this route" same "$(summ "$x" cause_tagged_agree)" "$(( $(grep -c -E '	LO-[a-z-]+$' "$c") - out ))"
  done
  note "### the route's control: the results without $XL_PLANT_ID's line"
  grep -v -E "^$XL_PLANT_ID	" "$RUN/excel/results-cases12.txt" >"$RUN/excel/ctl-dropped.txt"
  c=tools/calc-survey/cases/$XL_PLANT_FILE.txt
  SHOW="<target-root>/release/calc-survey --cases-excel $c <run>/cases/cases-$XL_PLANT_FILE.xlsx cases-$XL_PLANT_FILE.xlsx <run>/excel/ctl-dropped.txt (output to a file)"
  quiet "$RUN/excel-dropped.txt" "$cs" --cases-excel "$c" "$RUN/cases/cases-$XL_PLANT_FILE.xlsx" "cases-$XL_PLANT_FILE.xlsx" "$RUN/excel/ctl-dropped.txt"
  accept "a case with no results line is missing, and the comparison is not whole (exit 1)" same "$RC:$(summ "$RUN/excel-dropped.txt" cases_missing):$(summ "$RUN/excel-dropped.txt" differ)" "1:1:0"
}

# A function's text in a PowerShell file: from the line "  function NAME("
# to the first line "  }" after it.
fn_body() { awk -v n="$2" 'index($0, "  function " n "(") == 1 { f = 1 } f { print } f && $0 == "  }" { exit }' "$1"; }

opener_check() {
  note "## the opener's change 3 (ruling A 3); PowerShell is not run here"
  local old=$RUN/opener-base.ps1 new=$RUN/opener-code.ps1 fn
  SHOW="git show $OPENER_BASE:$OPENER > <run>/opener-base.ps1"
  run "$W/show-base" bash -c 'git show "$1:$2" >"$3"' _ "$OPENER_BASE" "$OPENER" "$old"
  SHOW="git show <code commit>:$OPENER > <run>/opener-code.ps1"
  run "$W/show-code" bash -c 'git show "$1:$2" >"$3"' _ "$CODE" "$OPENER" "$new"
  note "the opener: $(wc -l <"$old") lines at ${OPENER_BASE}, $(wc -l <"$new") at the code commit; sha256 $(sha256sum <"$new" | cut -d' ' -f1)"
  for fn in $LIFTED; do
    fn_body "$old" "$fn" >"$W/fn-old-$fn"; fn_body "$new" "$fn" >"$W/fn-new-$fn"
    check "the function $fn is defined once in each, and its body at the code commit is its body at ${OPENER_BASE} ($(wc -l <"$W/fn-old-$fn" | tr -d ' ') lines)" sub '
      [ -s "$W/fn-old-$fn" ] && cmp -s "$W/fn-old-$fn" "$W/fn-new-$fn" &&
      same "$(grep -c -F "  function $fn(" "$old")" 1 && same "$(grep -c -F "  function $fn(" "$new")" 1'
  done
  printf '  function Prop($cell, [string]$name) {\n    try { return 1 } catch { return "" }\n  }\n' >"$RUN/ctl-fn.ps1"
  accept "the body reader over a planted function with one line changed does not match Prop's" not cmp -s "$W/fn-old-Prop" <(fn_body "$RUN/ctl-fn.ps1" Prop)
  cat >"$RUN/undo-change3.py" <<'PY'
import sys
new = open(sys.argv[1], encoding="ascii").read().split("\n")
# Change 3's comment, before param.
a = new.index("# Change 3 (specs/0071-excel-check-and-release-0-4-0.md, \"The tool and the") - 1
p = next(i for i, l in enumerate(new) if l.startswith("param([ValidateSet("))
assert new[a] == "#"
del new[a:p]
p = next(i for i, l in enumerate(new) if l.startswith("param([ValidateSet("))
new[p] = new[p].replace(', "cases12")', ")")
# The block of shared functions: two comment lines, the if, the chunk, the }.
b = new.index('if ($Mode -in "read11", "excel11", "cases12") {')
assert new[b - 3] == "" and new[b - 2].startswith("# The functions")
e = new.index("}", b)
chunk = new[b + 1:e]
del new[b - 3:e + 1]
# The chunk back after the m11 block's edits line, with its blank line.
k = new.index('  $edits = @(Import-Csv -Delimiter "`t" -LiteralPath $editsPath)')
new[k + 1:k + 1] = chunk + [""]
# The cases12 block, up to the blank line before the older modes.
c = new.index('if ($Mode -eq "cases12") {')
d = new.index('if ($Mode -ne "open") {')
assert new[d - 1] == ""
del new[c:d]
sys.stdout.write("\n".join(new))
PY
  SHOW="python3 -I <run>/undo-change3.py <run>/opener-code.ps1 > <run>/opener-undone.ps1"
  run "$W/undo" bash -c 'python3 -I "$1" "$2" >"$3"' _ "$RUN/undo-change3.py" "$new" "$RUN/opener-undone.ps1"
  SHOW="cmp <run>/opener-base.ps1 <run>/opener-undone.ps1"
  run "$W/undo-cmp" cmp "$old" "$RUN/opener-undone.ps1"
  check "the code commit's opener with change 3 taken out (its comment, the sixth mode's name, the shared block moved back, the cases12 block) is the opener at ${OPENER_BASE}, byte for byte: the five modes are unchanged" same "$RC" 0
  check "the sixth mode is in the ValidateSet, and the cases12 block reads a manifest whose first line is # set m12" sub '
    grep -q -x -F "param([ValidateSet(\"open\", \"read\", \"excel\", \"read11\", \"excel11\", \"cases12\")][string]\$Mode = \"open\")" "$new" &&
    grep -q -F "\$text[0] -ne \"# set m12\"" "$new"'
  check "the opener holds no byte outside printable ASCII, tab and newline" same "$(LC_ALL=C tr -d '\n\t -~' <"$new" | wc -c | tr -d ' ')" 0
  note "the parser (ruling B 4): not run. Windows PowerShell 5.1 writes its startup profile file (StartupProfileData-NonInteractive) under the account's local application data each time it starts, so ruling B 4's limit of no file written on the Windows side cannot hold; the README's request for the script's messages stands"
}

stage() {
  note "## the stage and its zip ($MODE: under $( [ "$MODE" = dry ] && echo "<run>/stage" || echo "<work>"))"
  local f p
  if [ -e "$STAGE" ] || [ -e "$ZIP" ]; then bad "the stage and its zip are not there yet"; return 1; fi
  ok "the stage and its zip are not there yet"
  mkdir -p "$STAGE/files" || { bad "the stage is made"; return 1; }
  git show "$CODE:$OPENER" >"$STAGE/excel-check-open.ps1"
  cp "$RUN/excel/manifest.tsv" "$STAGE/manifest.tsv"
  for f in $FILES; do cp "$RUN/cases/cases-$f.xlsx" "$STAGE/files/cases-$f.xlsx"; done
  cat >"$STAGE/checklist.txt" <<'TXT'
Fill the ____ on each line; send this file back as checklist-filled.txt.

start: the local time when the script was started (date and time): ____
messages: any message the script printed before Excel started (quote it all): ____
every file: did a workbook open with a repair prompt or a message (name the file, quote it)? ____
questions: did Excel ask anything during the run (quote it)? ____
machine: does machine-cases12.txt say iteration False? ____

H2 cycle: in a new blank workbook type A1 =INDIRECT("B1") and B1 =A1+1. Did Excel warn of a circular reference (quote it)? What do A1 and B1 show? (emend-calc gives neither cell a value: A1 kept for the order, B1 stale; specs/0069 ruling H 2) ____
H3 table: in a new blank workbook type A1 p, B1 q, A2 1, B2 2, A3 3, B3 4; select A1:B3, Insert > Table, "My table has headers" ticked; Table Design > Table Name: Tbl; then D1 =SUM(INDIRECT("Tbl")). What does D1 show? (emend-calc: 10; specs/0069 ruling H 3) ____
I2 name: in a new blank workbook type A1 k, B1 v, A2 a, B2 1, A3 b, B3 2, A4 a, B4 3, D1 k, D2 a; Formulas > Define Name: name DB, refers to =Sheet1!$A$1:$B$4 (the sheet's own name if it is not Sheet1); then F1 =DSUM(DB,"v",D1:D2). What does F1 show? (emend-calc: 4; specs/0070 ruling G 4) ____

Close each blank workbook without saving.
TXT
  cat >"$STAGE/README.txt" <<'TXT'
emend Excel check, Milestone 12 (specs/0071). Every value in the three
workbooks is fictional.

1. Close Excel. Unzip this folder anywhere.
2. In PowerShell, from this folder, run:
   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode cases12
   Excel opens each workbook under files\, calculates it and closes it
   without saving. Nothing is saved.
3. If the script prints anything before Excel starts, copy it all into
   the checklist's "messages" line: the script could not be run before it
   came to you.
4. Fill checklist.txt and save it as checklist-filled.txt.
5. Send back: results-cases12.txt, machine-cases12.txt and
   checklist-filled.txt.
TXT
  SHOW="(cd <stage> && find . -type f | sort | xargs sha256sum)"
  run "$W/staged" bash -c 'cd "$1" && find . -type f | sort | while read -r p; do sha256sum "$p"; done' _ "$STAGE"
  check "the stage holds exactly the opener, the manifest, the checklist, the README and the three workbooks" same "$(cut -d' ' -f3 "$W/staged" | tr '\n' ' ')" "./README.txt ./checklist.txt ./excel-check-open.ps1 ./files/cases-0068.xlsx ./files/cases-0069.xlsx ./files/cases-0070.xlsx ./manifest.tsv "
  check "the staged workbooks are the ones the reference runs compared" sub 'for f in $FILES; do cmp -s "$RUN/cases/cases-$f.xlsx" "$STAGE/files/cases-$f.xlsx" || exit 1; done'
  check "the staged opener is the code commit's" same "$(sha256sum <"$STAGE/excel-check-open.ps1" | cut -d' ' -f1)" "$(blob_sha "$CODE" "$OPENER")"
  check "the staged text files are ASCII alone" same "$(cat "$STAGE"/*.txt "$STAGE/manifest.tsv" | LC_ALL=C tr -d '\n\t -~' | wc -c | tr -d ' ')" 0
  SHOW="(cd <stage-parent> && python3 -I -m zipfile -c $STAGE_NAME.zip $STAGE_NAME)"
  run "$W/zip" bash -c 'cd "$1" && python3 -I -m zipfile -c "$2.zip" "$2"' _ "$STAGE_PARENT" "$STAGE_NAME"
  check "the zip is made (exit 0)" sub 'same "$RC" 0 && [ -s "$ZIP" ]'
  SHOW="python3 -I -m zipfile -l <stage-parent>/$STAGE_NAME.zip"
  run "$W/zip-list" python3 -I -m zipfile -l "$ZIP"
  check "the zip lists the stage's seven files (directory entries not counted)" same "$(awk -v n="$STAGE_NAME/" 'index($1, n) == 1 && $1 !~ /\/$/' "$W/zip-list" | wc -l | tr -d " ")" 7
  note "the zip: $STAGE_NAME.zip, $(stat -c %s "$ZIP") bytes, sha256 $(sha256sum <"$ZIP" | cut -d' ' -f1)"
}

remove_targets() {
  local d
  for d in "$TR" "$SR"; do [ -e "$d" ] && rm -rf "$d"; done
  if [ -e "$TR" ] || [ -e "$SR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}


header() {
  note "M12 part 4 P1 run log (specs/0071-excel-check-and-release-0-4-0.md, the tool and the set; planning's rulings A and B)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory"
  note "root: <size-root> stands for <run>/size-target, the size builds' directory"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <build>/m12p4-p1, the phase's directory"
  note "root: <build> stands for <home>/.cache/emend-build, the phases' directories"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <work> stands for <home>/emend-testing/work, where a logged run's stage goes"
  note "root: <stage-parent> stands for <run>/stage in a dry run and <work> in a logged run; <stage> for <stage-parent>/$STAGE_NAME"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m12p4-p1-run.sh $MODE $AT_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

main() {
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  gate
  tests
  sizes
  whole
  cases
  excel_route
  opener_check
  stage
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "FINDING lines: $FINDINGS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] || rc=1
  remove_targets
  return "$rc"
}

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$STAGE#<stage>#g" -e "s#$STAGE_PARENT#<stage-parent>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$WORK#<work>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
