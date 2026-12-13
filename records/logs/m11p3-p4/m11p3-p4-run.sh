#!/usr/bin/env bash
# Milestone 11 part 3 P4 (specs/0063-calc-functions-first-set.md,
# "Lookup and the comparison (P4)", planning's rulings K and L; P3's driver
# 8f5557dd (the record records/logs/m11p3-p3) with the commits' checks for a doc
# commit and three code commits (two in crates/emend-calc, one in
# tools/calc-survey), the test counts, the named tests, the comparison's
# checks and the size notes changed): the commits, the gate, the tests of
# the lexer, the repair, emend-calc (per module), calc-survey and
# ref-survey on both targets, the parser's corpus proof against
# records/logs/m11p1-p2/proof.txt, the comparison (part 2's cells against
# records/logs/m11p2-p3/compare.txt, changed in the three refused areas
# alone, ruling L 5; the first-set cells beside them), the core's budget,
# and the section bytes of the parser, of the evaluator and of emend-calc
# over emend with refs alone (ruling L 9), for information. Every hash
# below was written by a command (ruling H 8).
#
# For dry5 (ruling P): dry4's driver dcf508e0 with three changes alone: each
# commit message's trailers are read from its last paragraph (one, the
# Co-Authored-By line) and no Claude-Session line is allowed anywhere
# (P 1); every eval check runs in a subshell, so a failing check counts
# one "no" and the run goes on (P 2); and the expectations of P 3 (first
# set, producer other, differ 46 (ruling Q); part 2's Excel-written cells all
# agree; the rest against dry3 under the three-workbook filter).
#
# For dry4 (ruling O): dry3's driver aa9069a0 with the seventh (crates/emend-calc,
# a merged range's top-left cell) and eighth (tools/calc-survey, the filter
# answer named and the merged ranges) code commits' checks, the test
# counts, the named test, and the comparison's expectations: dry3's lines
# but in the three workbooks of the fixed cells (ruling O 3).
#
# For dry3 (ruling N): dry2's driver b4857f03 with the fifth (crates/emend-calc,
# SUBTOTAL and the row question) and sixth (tools/calc-survey, the caller's
# row states and three diag questions) code commits' checks, the test
# counts, the named test, and the comparison's expected counts: dry2's
# lines but for the SUBTOTAL cell of 80adab651c77 (ruling N 6).
#
# For dry2 (ruling M): dry1's driver b86f7f51 with the fourth code commit's
# checks (one round of diagnosis, tools/calc-survey alone), the tool's
# test count and the diag keys alone: diag.* keys are allowed (a listed
# function's name joined by + in d's), dropped from part 2's lines, the
# lines without them are checked equal to dry1's compare.txt (sha256
# 939b489f), and every non-zero diag line is printed.
#
# Usage: RUN_DIR=<dir> bash m11p3-p4-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/proof.txt (the parser's proof) and
# RUN_DIR/compare.txt (the comparison).
# RUN_DIR must not exist and must be under the phase directory. <code
# commit> must be HEAD and the tree clean; its parent is the second code
# commit, whose parent is the first, whose parent is the doc commit.
# Builds go into RUN_DIR/target and RUN_DIR/size-target, removed last; the
# size consumers' package is written into RUN_DIR/calc-size. The script
# changes no file of the repository.
#
# The corpus is read by the proof and the comparison alone. This script
# counts the corpus directory's files with find | wc -l and never prints a
# file name. The proof's and the comparison's outputs go to files; the log
# prints their sha256, the proof's total and summary lines, the
# comparison's totals for the first set and by producer, its summary
# lines, the first set's differences and refusals by workbook id, part 2's
# changed lines (ids, keys and counts alone), and the checks over them.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else, except where a
# line says the output went to a file; every line the script itself prints
# begins "# ". A check prints "# <what>: as-expected" or "# <what>: no"; a
# control "# control: <what>: ..."; a result that is not a failure of the
# run prints "# FINDING: ...". The roots <target-root>, <size-root>, <run>,
# <phase>, <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m11p3-p4-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm env bash cargo rustc rustup find df du rm cp size"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p3-p4
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly W=$RUN/work
readonly CP=$RUN/calc-size
readonly BINS=$RUN/bins
readonly OUT=$RUN/proof.txt
readonly CMPOUT=$RUN/compare.txt
mkdir -p "$W" "$BINS" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main); P3's record commit, the doc commit's
# parent; the doc commit and its two files with the brief's sha256; the
# first code commit (ruling K 1 and 2) and the second (ruling L 3), each
# in crates/emend-calc alone; the third (ruling L 4 and 5) in
# tools/calc-survey alone.
readonly BASE=3c6dc15cb7da52492bc2f249d2cc6117b39307d4
readonly PREV=1f2b4f81498c0d47b1fef92f04d4e3d35d6f76f6
readonly DOC_FULL=3421e2dcf46826b6205ce1398dc324b0099e05b4
readonly FIRST_FULL=b9562f9b4536ee1a34ef29fdf72667657c15bf34
readonly THIRD_FULL=1b68a62fce0da011e3f95b5f69717187176e21fe
readonly SECOND_FULL=c383d8136c40472b1ac8cf8886e614f6601cfe2e
readonly DOC_FILES="ROADMAP.md specs/0063-calc-functions-first-set.md "
readonly DOC_SHAS="78bd0e86c09f9a01cb334126ac03904d3633c6e6ea23da1d0c9ef2c240e5918f 23432473b136572dd64352c0203ae7585a67784d166a444870d433fabd32bfe8 "
readonly FIRST_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/aggregate/tests.rs crates/emend-calc/src/eval/criteria.rs "
readonly CODE_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/aggregate/tests.rs crates/emend-calc/src/eval/area.rs crates/emend-calc/src/eval/criteria.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs crates/emend-calc/src/eval/lookup.rs crates/emend-calc/src/eval/lookup/tests.rs crates/emend-calc/src/eval/tests.rs "
readonly FOURTH_FULL=789bfda0d2740cb3aa4b7248e39f0e647f9931b9
readonly FIFTH_FULL=3f12d4307e0eb00ddb70da4fdb74458b573ee01b
readonly FIFTH_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/aggregate/tests.rs crates/emend-calc/src/eval/tests.rs "
readonly SIXTH_FILES="tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/diag.rs tools/calc-survey/src/compare/tests.rs "
readonly SIXTH_FULL=f7b5c6c57f5d0604066262af71758a0032d0b1ca
readonly SEVENTH_FULL=f8292492da9745e7e89f980f7cf15d169b3e2982
readonly SEVENTH_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/area.rs crates/emend-calc/src/eval/tests.rs "
readonly EIGHTH_FILES="tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/diag.rs tools/calc-survey/src/compare/tests.rs "
readonly DRY3_COMPARE="$HOME/.cache/emend-build/m11p3-p4/dry3/compare.txt"
readonly DRY3_COMPARE_SHA=ab65a15cb79d2ee8d022374199f84ec73c7a2ca44d14c8e0156fc7d65e8d9fb5
# The workbooks of the cells ruling O fixes: the three merged-range cells
# and the two SUBTOTAL cells.
readonly CHANGE_IDS="f3a462783621 80adab651c77 d8245b84086f"
readonly FOURTH_FILES="tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/diag.rs tools/calc-survey/src/compare/tests.rs "
readonly DRY1_COMPARE_SHA=939b489faa0138026c5d3a50ae47d00b3595b2760bed95fb3accfe4470804870
readonly THIRD_FILES="tools/calc-survey/src/byfunction.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/tests.rs tools/calc-survey/src/main.rs "
readonly WANT_KEYS="function name table array area range_operator union_operator intersection_operator cell_refused argument_count unbounded_area array_argument "
readonly P2_PROOF=records/logs/m11p1-p2/proof.txt
readonly P3_COMPARE=records/logs/m11p2-p3/compare.txt
readonly PARSER_WAS=24052
readonly EVAL_WAS=104222
readonly CALC_OVER_REFS_WAS=84934
readonly FIRST_SET_WANT="320:354:274"
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly REFS_TESTS=58
readonly REPAIR_TESTS=31
readonly CALC_TESTS=112
readonly CALC_PARSER=17
readonly CALC_EVAL=32
readonly CALC_AGGREGATE=14
readonly CALC_AREA=7
readonly CALC_CRITERIA=8
readonly CALC_FUNCTIONS=15
readonly CALC_LOOKUP=9
readonly CALC_VALUE=10
readonly TOOL_TESTS=63
readonly SURVEY_TESTS=31
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"

FAILS=0
OKS=0
FINDINGS=0
STOP=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
# A check's shell text, run in a subshell: an exit in it ends the
# subshell alone (planning's ruling P 2).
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
SHOW=""
EMDASH=$(printf '\342\200\224')
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
blob_sha() { git show "$1:$2" | sha256sum | cut -d' ' -f1; }
# total <file> <key>: the count of a "total" line, or "none".
total() { awk -F'\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
summary() { awk -F'\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
# The readers of a `size -A` output: the Total line's figure and the count
# of symbol or debug sections (0 when stripped).
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }

env_check() {
  note "## the environment"
  SHOW="df -B1 --output=avail <phase>"
  run "$W/free" df -B1 --output=avail "$PHASE"
  local free
  free=$(tail -n 1 "$W/free" | tr -d ' ')
  digits "$free" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building"; return 1; fi
  ok "at least 40 GiB free before building"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; return 1; fi
  ok "ANTHROPIC_API_KEY is unset"
  local v
  for v in CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_CRATES_IO_TOKEN; do
    if [ -n "${!v+set}" ]; then note "$v: present"; bad "$v is absent"; else note "$v: absent"; ok "$v is absent"; fi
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

# commits: sets CODE, DOC.
# A commit message: ASCII alone; its last paragraph (after the last blank
# line) holds one line of the form "Name: value", and it is the
# Co-Authored-By line; no line anywhere is a Claude-Session line
# (planning's ruling P 1).
message_ok() {
  local m=$1 last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  [ "$(printf "%s\n" "$last" | grep -c -x -F "$COAUTH")" = 1 ] || return 1
  [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || return 1
  ! printf "%s\n" "$m" | grep -q -i -E "^Claude-Session:"
}

commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOC=$DOC_FULL
  FIRST=$FIRST_FULL
  SECOND=$SECOND_FULL
  THIRD=$THIRD_FULL
  FOURTH=$FOURTH_FULL
  FIFTH=$FIFTH_FULL
  SIXTH=$SIXTH_FULL
  SEVENTH=$SEVENTH_FULL
  run "$W/log" git log -11 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${SEVENTH:0:7} (the seventh code commit; ruling O)" same "$(git rev-parse "$CODE^1")" "$SEVENTH"
  check "the seventh code commit's parent is ${SIXTH:0:7} (the sixth code commit; ruling O)" same "$(git rev-parse "$SEVENTH^1")" "$SIXTH"
  check "the sixth code commit's parent is ${FIFTH:0:7} (the fifth code commit; ruling N)" same "$(git rev-parse "$SIXTH^1")" "$FIFTH"
  check "the fifth code commit's parent is ${FOURTH:0:7} (the fourth code commit; ruling N)" same "$(git rev-parse "$FIFTH^1")" "$FOURTH"
  check "the fourth code commit's parent is ${THIRD:0:7} (the third code commit; ruling M)" same "$(git rev-parse "$FOURTH^1")" "$THIRD"
  check "the third code commit's parent is ${SECOND:0:7} (the second code commit)" same "$(git rev-parse "$THIRD^1")" "$SECOND"
  check "the second code commit's parent is ${FIRST:0:7} (the first code commit)" same "$(git rev-parse "$SECOND^1")" "$FIRST"
  check "the first code commit's parent is ${DOC:0:7} (the doc commit)" same "$(git rev-parse "$FIRST^1")" "$DOC"
  check "the doc commit's parent is ${PREV:0:7} (P3's record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  check "${BASE:0:7} (main, pushed) is an ancestor of P3's record" git merge-base --is-ancestor "$BASE" "$PREV"
  check "each message is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line (ruling P 1)" sub '
    for c in "$CODE" "$SEVENTH" "$SIXTH" "$FIFTH" "$FOURTH" "$THIRD" "$SECOND" "$FIRST" "$DOC"; do
      message_ok "$(git log -1 --format=%B "$c")" || exit 1
    done'
  accept "a planted message with a body line that begins \"word: \" passes" message_ok "$(printf "Subject\n\nA body that wraps so a line\noutcome: begins with a word.\n\n%s\n" "$COAUTH")"
  accept "a planted message with two trailers in its last paragraph fails" not message_ok "$(printf "Subject\n\nBody.\n\nReviewed-by: someone\n%s\n" "$COAUTH")"
  accept "a planted message with a Claude-Session line fails" not message_ok "$(printf "Subject\n\nBody.\nClaude-Session: x\n\n%s\n" "$COAUTH")"
  accept "a failing check in a subshell counts one no and leaves the script running" not sub 'exit 1'
  SHOW="git diff --name-only $PREV $DOC"
  run "$W/doc-names" git diff --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0063 alone (ruling L 1)" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's two files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  check "the doc commit's message names each file with its sha256 (rule GN)" sub '
    m=$(git log -1 --format=%B "$DOC"); i=0
    for f in $DOC_FILES; do i=$((i + 1)); h=$(echo $DOC_SHAS | cut -d" " -f$i)
      printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
  SHOW="git diff --name-only $DOC $FIRST"
  run "$W/first-names" git diff --name-only "$DOC" "$FIRST"
  check "the first code commit names eval.rs, the aggregate and criteria modules and the aggregate tests alone (ruling L 2: K 1 and 2)" same "$(names "$W/first-names")" "$FIRST_FILES"
  SHOW="git diff --stat $DOC $FIRST"
  run "$W/first-stat" git diff --stat "$DOC" "$FIRST"
  check "the first code commit's message names ruling K" sub 'git log -1 --format=%B "$FIRST" | grep -q -F "ruling K"'
  SHOW="git diff --name-only $FIRST $SECOND"
  run "$W/code-names" git diff --name-only "$FIRST" "$SECOND"
  check "the second code commit names eval, its aggregate, area, criteria, functions and lookup modules, and their tests, alone (ruling L 3)" same "$(names "$W/code-names")" "$CODE_FILES"
  SHOW="git diff --name-only $DOC $SECOND -- ':!crates/emend-calc'"
  run "$W/outside" git diff --name-only "$DOC" "$SECOND" -- ':!crates/emend-calc'
  check "no file outside crates/emend-calc changed in the first two code commits (ruling L 2 and 3)" same "$(wc -c <"$W/outside" | tr -d ' ')" 0
  SHOW="git diff --name-only $SECOND $THIRD -- ':!tools/calc-survey'"
  run "$W/outside3" git diff --name-only "$SECOND" "$THIRD" -- ':!tools/calc-survey'
  check "no file outside tools/calc-survey changed in the third code commit (ruling L 4)" same "$(wc -c <"$W/outside3" | tr -d ' ')" 0
  SHOW="git diff --name-only $THIRD $FOURTH -- ':!tools/calc-survey'"
  run "$W/outside4" git diff --name-only "$THIRD" "$FOURTH" -- ':!tools/calc-survey'
  check "no file outside tools/calc-survey changed in the fourth code commit (ruling M)" same "$(wc -c <"$W/outside4" | tr -d ' ')" 0
  SHOW="git diff --name-only $FOURTH $FIFTH -- ':!crates/emend-calc'"
  run "$W/outside5" git diff --name-only "$FOURTH" "$FIFTH" -- ':!crates/emend-calc'
  check "no file outside crates/emend-calc changed in the fifth code commit (ruling N 4)" same "$(wc -c <"$W/outside5" | tr -d ' ')" 0
  SHOW="git diff --name-only $FIFTH $SIXTH -- ':!tools/calc-survey'"
  run "$W/outside6" git diff --name-only "$FIFTH" "$SIXTH" -- ':!tools/calc-survey'
  check "no file outside tools/calc-survey changed in the sixth code commit (ruling N 4 and 5)" same "$(wc -c <"$W/outside6" | tr -d ' ')" 0
  SHOW="git diff --name-only $SIXTH $SEVENTH -- ':!crates/emend-calc'"
  run "$W/outside7" git diff --name-only "$SIXTH" "$SEVENTH" -- ':!crates/emend-calc'
  check "no file outside crates/emend-calc changed in the seventh code commit (ruling O 3)" same "$(wc -c <"$W/outside7" | tr -d ' ')" 0
  SHOW="git diff --name-only $SEVENTH $CODE -- ':!tools/calc-survey'"
  run "$W/outside8" git diff --name-only "$SEVENTH" "$CODE" -- ':!tools/calc-survey'
  check "no file outside tools/calc-survey changed in the eighth code commit (ruling O 3)" same "$(wc -c <"$W/outside8" | tr -d ' ')" 0
  SHOW="git show $CODE:crates/emend-calc/Cargo.toml | sed -n '/^\\[dependencies\\]/,\$p'"
  run "$W/calc-deps" bash -c 'git show "$1:crates/emend-calc/Cargo.toml" | sed -n "/^\[dependencies\]/,\$p"' _ "$CODE"
  check "emend-calc depends on emend with refs alone, and on nothing else (the brief's point 2)" same "$(grep -v -E '^(#|$)' "$W/calc-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../emend", features = ["refs"] }|'
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc
  check "the one mention of unsafe in emend-calc is lib.rs's #![forbid(unsafe_code)]" sub '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -E "^[0-9a-f]+:crates/emend-calc/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$" "$W/unsafe"'
  SHOW="git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' $CODE -- crates/emend-calc"
  run "$W/corpus-grep" git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' "$CODE" -- crates/emend-calc
  grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' "$W/corpus-grep" >"$W/corpus-code"
  note "lines above that are comments: $(( $(wc -l <"$W/corpus-grep") - $(wc -l <"$W/corpus-code") )); code lines: $(wc -l <"$W/corpus-code" | tr -d ' ')"
  check "emend-calc and its tests name no corpus and open no file in a code line (0 code lines)" same "$(wc -c <"$W/corpus-code" | tr -d ' ')" 0
  printf 'abc:crates/x.rs:3://! the corpus\nabc:crates/x.rs:4:    std::fs::read("corpus")\n' | grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' >"$RUN/ctl-corpus"
  accept "the comment filter over a planted grep output keeps exactly the one code line" same "$(wc -l <"$RUN/ctl-corpus" | tr -d ' ')" 1
  # calls <file>: the code lines (not comments) that call eval_one and evaluate.
  calls() { grep -v -E '^[[:space:]]*//' "$1" | awk '/eval_one\(/{a++} /evaluate\(/{b++} END{print a+0, b+0}'; }
  git show "$CODE:crates/emend-calc/src/eval.rs" >"$W/eval.rs"
  note "calls in eval.rs's code lines (eval_one, evaluate): $(calls "$W/eval.rs")"
  check "eval.rs calls eval_one once (from evaluate's loop) and evaluate never: the evaluator does not recurse" same "$(calls "$W/eval.rs")" "1 0"
  local m calls_seen=""
  for m in functions area aggregate criteria lookup; do
    git show "$CODE:crates/emend-calc/src/eval/$m.rs" >"$W/$m.rs"
    calls_seen="$calls_seen$(calls "$W/$m.rs"); "
  done
  note "calls in the code lines of functions.rs, area.rs, aggregate.rs, criteria.rs and lookup.rs (eval_one, evaluate): $calls_seen"
  check "functions.rs, area.rs, aggregate.rs, criteria.rs and lookup.rs call neither eval_one nor evaluate" same "$calls_seen" "0 0; 0 0; 0 0; 0 0; 0 0; "
  check "the second code commit's message names ruling L" sub 'git log -1 --format=%B "$SECOND" | grep -q -F "ruling L"'
  SHOW="git diff --name-only $SECOND $THIRD"
  run "$W/third-names" git diff --name-only "$SECOND" "$THIRD"
  check "the third code commit names calc-survey's byfunction, compare, compare's tests and main alone (ruling L 4)" same "$(names "$W/third-names")" "$THIRD_FILES"
  check "the third code commit's message names ruling L" sub 'git log -1 --format=%B "$THIRD" | grep -q -F "ruling L"'
  SHOW="git diff --name-only $THIRD $FOURTH"
  run "$W/fourth-names" git diff --name-only "$THIRD" "$FOURTH"
  check "the fourth code commit names calc-survey's compare, its new diag module and compare's tests alone (ruling M)" same "$(names "$W/fourth-names")" "$FOURTH_FILES"
  check "the fourth code commit's message names ruling M" sub 'git log -1 --format=%B "$FOURTH" | grep -q -F "ruling M"'
  SHOW="git diff --name-only $FOURTH $FIFTH"
  run "$W/fifth-names" git diff --name-only "$FOURTH" "$FIFTH"
  check "the fifth code commit names eval.rs, the aggregate module, its tests and eval's tests alone (ruling N 4)" same "$(names "$W/fifth-names")" "$FIFTH_FILES"
  check "the fifth code commit's message names ruling N" sub 'git log -1 --format=%B "$FIFTH" | grep -q -F "ruling N"'
  SHOW="git diff --name-only $FIFTH $SIXTH"
  run "$W/sixth-names" git diff --name-only "$FIFTH" "$SIXTH"
  check "the sixth code commit names calc-survey's compare, its diag module and compare's tests alone (ruling N 4 and 5)" same "$(names "$W/sixth-names")" "$SIXTH_FILES"
  check "the sixth code commit's message names ruling N" sub 'git log -1 --format=%B "$SIXTH" | grep -q -F "ruling N"'
  SHOW="git diff --name-only $SIXTH $SEVENTH"
  run "$W/seventh-names" git diff --name-only "$SIXTH" "$SEVENTH"
  check "the seventh code commit names eval.rs, the aggregate and area modules and eval's tests alone (ruling O 2)" same "$(names "$W/seventh-names")" "$SEVENTH_FILES"
  check "the seventh code commit's message names ruling O" sub 'git log -1 --format=%B "$SEVENTH" | grep -q -F "ruling O"'
  SHOW="git diff --name-only $SEVENTH $CODE"
  run "$W/eighth-names" git diff --name-only "$SEVENTH" "$CODE"
  check "the eighth code commit names calc-survey's compare, its diag module and compare's tests alone (ruling O 1 and 2)" same "$(names "$W/eighth-names")" "$EIGHTH_FILES"
  check "the eighth code commit's message names ruling O" sub 'git log -1 --format=%B "$CODE" | grep -q -F "ruling O"'
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -c -E 'fn is_merged'"
  check "eval.rs holds the merged-range question (ruling O 2)" same "$(git show "$CODE:crates/emend-calc/src/eval.rs" | grep -c -E 'fn is_merged')" 1
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -c -E 'fn row_state|pub enum RowState'"
  check "eval.rs holds the row question and its state (ruling N 4)" same "$(git show "$CODE:crates/emend-calc/src/eval.rs" | grep -c -E 'fn row_state|pub enum RowState')" 2
  # The refusal keys (ruling H 7): the arms of Class::key in eval.rs; one
  # list now (ruling L 3).
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -E '^ *Class::[A-Za-z]+ => \"[a-z_]+\",\$'"
  run "$W/keys" bash -c 'git show "$1:crates/emend-calc/src/eval.rs" | grep -E "^ *Class::[A-Za-z]+ => \"[a-z_]+\",\$"' _ "$CODE"
  note "the refusal keys: $(sed -E 's/.*=> "([a-z_]+)",$/\1/' "$W/keys" | tr '\n' ' ')"
  check "the refusal keys are the twelve of part 2 and part 3, unchanged by P4" same "$(sed -E 's/.*=> "([a-z_]+)",$/\1/' "$W/keys" | tr '\n' ' ')" "$WANT_KEYS"
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -c -E 'pub const (ALL|EVERY):'"
  run "$W/lists" bash -c 'git show "$1:crates/emend-calc/src/eval.rs" | grep -E "pub const (ALL|EVERY):"' _ "$CODE"
  check "the refusal classes are one list, Class::ALL of twelve, and Class::EVERY is gone (ruling L 3)" same "$(tr -d ' ' <"$W/lists")" "pubconstALL:[Class;12]=["
  check "no U+2014 and no non-ASCII byte in the code commits' files" sub 'for f in $(cat "$W/code-names" "$W/first-names" "$W/third-names" "$W/fourth-names" "$W/fifth-names" "$W/sixth-names" "$W/seventh-names" "$W/eighth-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
  printf 'fn eval_one(x: u8) {\n    // eval_one(x) in a comment\n    eval_one(x)\n}\nfn evaluate() { eval_one(1) }\n' >"$RUN/ctl-rec.rs"
  accept "the call count over a planted file (a definition line, a comment, a self call, an evaluate definition calling eval_one) is 3 1" same "$(calls "$RUN/ctl-rec.rs")" "3 1"
}

gate() {
  note "## the gate, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
}

# tests: each set on the host and on i686; "<label>|<want>|<cargo args>".
tests() {
  note "## the tests on both targets"
  local spec label want args tgt f t
  for spec in \
    "refs|$REFS_TESTS|-p emend --features refs,rowcol --lib refs::" \
    "repair|$REPAIR_TESTS|-p emend --features refs,rowcol --lib refs::repair::" \
    "emend-calc|$CALC_TESTS|-p emend-calc --lib" \
    "calc-survey|$TOOL_TESTS|-p calc-survey" \
    "ref-survey|$SURVEY_TESTS|-p ref-survey"; do
    label=${spec%%|*}; want=${spec#*|}; want=${want%%|*}; args=${spec##*|}
    for tgt in host "$I686"; do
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
      check "$label tests on $tgt: exit 0, 'test result: ok. $want passed; 0 failed'" sub 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$f"'
    done
  done
  local m mod want TF
  # The per-module count, read through $mod, $want and $TF (ruling H (a)).
  local COUNT='same "$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-emend-calc
  for m in "parser $CALC_PARSER" "eval $CALC_EVAL" "eval::aggregate $CALC_AGGREGATE" "eval::area $CALC_AREA" "eval::criteria $CALC_CRITERIA" "eval::functions $CALC_FUNCTIONS" "eval::lookup $CALC_LOOKUP" "value $CALC_VALUE"; do
    mod=${m% *}; want=${m#* }
    check "emend-calc's $mod tests: $want ok on each target" eval "$COUNT"
  done
  for t in eval::tests::each_refusal_class eval::tests::calls_nest_without_the_machine_stack eval::tests::a_merged_range_gives_its_top_left_cell_where_one_value_is_needed eval::tests::implicit_intersection_on_a_column_takes_the_own_row eval::tests::implicit_intersection_on_a_row_takes_the_own_column eval::area::tests::the_extent_at_each_side_of_the_cells_in_use eval::functions::tests::round_half_away_from_zero_at_fifteen_digits eval::functions::tests::the_functions_are_found_in_any_case_with_their_limits eval::functions::tests::and_over_areas_skips_texts_and_empty_cells eval::aggregate::tests::an_area_gives_only_its_numbers_and_a_written_value_is_coerced eval::aggregate::tests::large_at_each_side_of_its_limits eval::aggregate::tests::rank_ties_order_and_a_number_not_in_the_list eval::aggregate::tests::subtotal_function_numbers_at_each_side_of_the_sets eval::aggregate::tests::sumproduct_shapes_texts_and_errors eval::aggregate::tests::every_argument_count_at_each_side_of_its_limits eval::aggregate::tests::an_unbounded_area_at_each_side_of_the_stated_number eval::aggregate::tests::an_argument_read_as_an_array_is_a_reference_or_a_literal eval::criteria::tests::a_number_criterion_at_below_and_above_its_value eval::criteria::tests::wildcards eval::criteria::tests::the_empty_criteria eval::criteria::tests::cells_past_those_in_use_are_empty_and_counted_when_they_match eval::criteria::tests::sumifs_and_countifs_pairs_and_shapes eval::aggregate::tests::subtotal_skips_the_cells_the_caller_says_hold_one eval::aggregate::tests::subtotal_skips_filtered_rows_and_with_101_to_111_rows_hidden_by_hand eval::lookup::tests::index_picks_a_cell_a_row_or_a_column eval::lookup::tests::match_exact_and_its_wildcards eval::lookup::tests::match_approximate_at_each_side_of_the_values eval::lookup::tests::the_binary_search_follows_its_documented_steps eval::lookup::tests::vlookup_and_its_column_limits eval::lookup::tests::row_column_and_rows eval::lookup::tests::offset_moves_and_sizes_at_each_side_of_the_sheet eval::lookup::tests::the_array_places_of_the_lookup_functions eval::lookup::tests::whole_columns_are_searched_over_the_cells_in_use parser::tests::each_refusal_class; do
    check "the emend-calc test $t passed on both targets" sub 'grep -q -x "test $t ... ok" "$W/test-emend-calc-host" && grep -q -x "test $t ... ok" "$W/test-emend-calc-$I686"'
  done
  printf 'test eval::tests::a ... ok\ntest eval::tests::b ... FAILED\ntest value::tests::c ... ok\ntest eval::area::tests::d ... ok\n' >"$RUN/ctl-tests-host"
  cp "$RUN/ctl-tests-host" "$RUN/ctl-tests-$I686"
  # The same string through check's path, with mod=eval and want=1 (ruling H (b)).
  TF=$RUN/ctl-tests; mod=eval; want=1
  accept "the per-module count, the same eval'd string as the checks, over a planted output on each target (one ok, one failed, one other module, one submodule) is 1" eval "$COUNT"
}

# allowed_bad <file> <key regex>: the count of lines that are not an id,
# total or summary, a key, and a count (or yes or no for a summary).
allowed_bad() {
  awk -F'\t' -v kre="$2" '
    {
      if (NF != 3) { print "fields"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ kre) { print "key"; next }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}
readonly PROOF_KEY_RE='^[a-z_]+([.][a-z_]+)*$'
readonly CMP_KEY_RE='^[a-z0-9_]+([.][a-z0-9_-]+)*$'

proof() {
  note "## the parser's corpus proof"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build-proof" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "calc-survey builds (exit 0)" same "$RC" 0
  echo "\$ <target-root>/release/calc-survey --proof <corpus> (stdout to <run>/proof.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --proof "$CORPUS" >"$OUT" 2>"$W/proof.err"
  local rc=$?
  cat "$W/proof.err"
  note "proof exit status: $rc"
  note "proof.txt: $(wc -l <"$OUT" | tr -d ' ') lines; sha256 $(sha256sum <"$OUT" | cut -d' ' -f1)"
  run "$W/proof-tot" grep -E '^(summary|total)	' "$OUT"
  check "the proof exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/proof.err" | tr -d ' ')" "0:0"
  check "every line of proof.txt is an allowed line (count of others 0)" same "$(allowed_bad "$OUT" "$PROOF_KEY_RE")" 0
  local read parsed equal unequal refused
  read=$(total "$OUT" proof.read); parsed=$(total "$OUT" proof.parsed); equal=$(total "$OUT" proof.equal)
  unequal=$(total "$OUT" proof.unequal); refused=$(total "$OUT" proof.refused)
  note "the proof: read $read, parsed $parsed, printed back equal $equal, unequal $unequal, refused $refused"
  check "read 262987, parsed 262987, printed back equal 262987, unequal 0, refused 0" same "$read:$parsed:$equal:$unequal:$refused" "262987:262987:262987:0:0"
  check "the proof read $WANT_BOOKS workbooks and is whole" same "$(summary "$OUT" workbooks):$(summary "$OUT" whole)" "$WANT_BOOKS:yes"
  SHOW="cmp $P2_PROOF <run>/proof.txt"
  run "$W/proof-cmp" cmp "$P2_PROOF" "$OUT"
  check "proof.txt is the same bytes as ${P2_PROOF}'s" same "$RC" 0
  printf 'total\tproof.read\t2\n' >"$RUN/ctl-cmp-a"; printf 'total\tproof.read\t3\n' >"$RUN/ctl-cmp-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-cmp-a" "$RUN/ctl-cmp-b"
  printf 'total\tproof.read\t5\n0123456789ab\tproof.read\t2\nsummary\twhole\tyes\n' >"$RUN/ctl-good.txt"
  accept "a planted proof output of three allowed lines reads 0" same "$(allowed_bad "$RUN/ctl-good.txt" "$PROOF_KEY_RE")" 0
  printf 'total\tproof.read\tA1:B2\n0123456789ab\tSheet One\t1\nfree text\n' >"$RUN/ctl-bad.txt"
  accept "a planted output with a text count, a spaced key and a free line reads exactly 3" same "$(allowed_bad "$RUN/ctl-bad.txt" "$PROOF_KEY_RE")" 3
  printf 'total\tproof.read\t5\n' >"$RUN/ctl-proof.txt"
  accept "the reader takes exactly 5 from a planted file, and none for an absent key" same "$(total "$RUN/ctl-proof.txt" proof.read):$(total "$RUN/ctl-proof.txt" nothing)" "5:none"
}

# comparison: calc-survey --compare, unchanged, against part 2 P3's record
# (ruling H 3, as D 4): a difference is a no, and its lines are printed.
# The 52 listed functions of the corpus (byfunction's FIRST_SET and
# PART_4): a key may hold one of them, upper case (ruling L 4).
readonly FN52="IF|IFERROR|AND|NOT|TRUE|FALSE|NA|ISNUMBER|CHOOSE|ABS|MOD|ROUND|SUM|AVERAGE|MIN|MAX|COUNTA|LARGE|RANK|SUBTOTAL|SUMPRODUCT|SUMIF|SUMIFS|COUNTIF|COUNTIFS|AVERAGEIF|INDEX|MATCH|VLOOKUP|ROW|ROWS|COLUMN|OFFSET|DATE|DATEVALUE|DAY|EDATE|EOMONTH|MONTH|NETWORKDAYS|TODAY|WEEKDAY|YEAR|LEFT|LEN|LOWER|TEXT|TRIM|UPPER|VALUE|PMT|SLOPE"
readonly CMP_KEY_RE4="^(${CMP_KEY_RE:1:-1}|first[.]fn[.](${FN52})[.](read|differ|refused)|(first[.])?refused_function[.](${FN52}|other)|diag[.]first[.]d[.](${FN52})([+](${FN52}))*([.][a-z0-9_-]+)+)\$"
# Part 2's lines of a comparison output: no first. or by. or
# refused_function. key, no first_ summary, and no total of P3's three new
# classes that is 0 (they are counted keys of Class::ALL since ruling L 3).
part2_lines() {
  awk -F'\t' '
    $2 ~ /^(first[.]|by[.]|refused_function[.]|diag[.])/ { next }
    $1 == "summary" && $2 ~ /^first_/ { next }
    $1 == "total" && $2 ~ /^refused[.](argument_count|unbounded_area|array_argument)$/ && $3 == "0" { next }
    { print }' "$1"
}
# Changed lines of part 2's that the three areas do not explain: an id line
# of a workbook that held no refused area; a total or summary line of any
# other key. $1: the changed lines ("< " or "> " then the line), $2: the ids.
part2_unexplained() {
  awk -F'\t' -v ids="$(tr '\n' ' ' <"$2")" '
    BEGIN { n = split(ids, a, " "); for (i = 1; i <= n; i++) ok[a[i]] = 1 }
    { line = substr($0, 3); split(line, f, "\t")
      if (f[1] ~ /^[0-9a-f]{12}$/) { if (!(f[1] in ok)) print; next }
      if (f[1] == "total" && f[2] ~ /^(compare[.](evaluated|refused)|refused[.]area|agree[.].*|differ[.].*|digits[.].*|gap[.].*|opgap[.].*)$/) next
      if (f[1] == "summary" && f[2] ~ /^(evaluated|refused|agree|differ)$/) next
      print }' "$1" | wc -l | tr -d ' '
}

# Changed lines against dry3 (each "< " or "> " then a line) that the
# fixed cells do not explain: an id line of a workbook outside CHANGE_IDS;
# a total of a key no id line of those workbooks changes; a summary other
# than agree, differ, first_agree and first_differ.
dry3_unexplained() {
  awk -F'\t' -v ids="$CHANGE_IDS" '
    BEGIN { n = split(ids, a, " "); for (k = 1; k <= n; k++) ok[a[k]] = 1; n = 0 }
    { line[NR] = substr($0, 3); split(line[NR], f, "\t"); if (f[1] in ok) keys[f[2]] = 1 }
    END {
      for (i = 1; i <= NR; i++) { split(line[i], f, "\t")
        if (f[1] in ok) continue
        if (f[1] == "total" && (f[2] in keys)) continue
        if (f[1] == "summary" && f[2] ~ /^(first_)?(agree|differ)$/) continue
        n++ }
      print n + 0 }' "$1"
}

comparison() {
  note "## the comparison: part 2's cells against part 2 P3's recorded compare.txt, the first-set cells beside them (ruling L 4 and 5)"
  echo "\$ <target-root>/release/calc-survey --compare <corpus> (stdout to <run>/compare.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --compare "$CORPUS" >"$CMPOUT" 2>"$W/compare.err"
  local rc=$?
  cat "$W/compare.err"
  note "comparison exit status: $rc; compare.txt: $(wc -l <"$CMPOUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$CMPOUT") by workbook id, $(grep -c '^total	' "$CMPOUT") total, $(grep -c '^summary	' "$CMPOUT") summary; sha256 $(sha256sum <"$CMPOUT" | cut -d' ' -f1)"
  check "the comparison exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/compare.err" | tr -d ' ')" "0:0"
  check "every line of compare.txt is an allowed line: an id, total or summary, a key (a listed function's name alone in upper case), a count (count of others 0)" same "$(allowed_bad "$CMPOUT" "$CMP_KEY_RE4")" 0
  note "the comparison's producer totals: excel $(total "$CMPOUT" producer.excel), other $(total "$CMPOUT" producer.other), absent $(total "$CMPOUT" producer.absent)"
  check "the producer totals are 17, 17 and 5" same "$(total "$CMPOUT" producer.excel):$(total "$CMPOUT" producer.other):$(total "$CMPOUT" producer.absent)" "17:17:5"
  check "the workbooks are $WANT_BOOKS and the comparison is whole (both sets account for every cell)" same "$(summary "$CMPOUT" workbooks):$(summary "$CMPOUT" whole)" "$WANT_BOOKS:yes"
  note "### part 2's cells"
  note "part 2: read $(total "$CMPOUT" compare.read), evaluated $(total "$CMPOUT" compare.evaluated), refused $(total "$CMPOUT" compare.refused), of them area $(total "$CMPOUT" refused.area)"
  check "part 2's three areas are evaluated now the caller gives the own cell (read 260730, evaluated 260730, refused 0, area 0)" same "$(total "$CMPOUT" compare.read):$(total "$CMPOUT" compare.evaluated):$(total "$CMPOUT" compare.refused):$(total "$CMPOUT" refused.area)" "260730:260730:0:0"
  awk -F'\t' '$1 ~ /^[0-9a-f]{12}$/ && $2 == "refused.area" { print $1 }' "$P3_COMPARE" | sort -u >"$W/area-ids"
  note "the workbooks that held part 2's refused areas: $(tr '\n' ' ' <"$W/area-ids")"
  part2_lines "$CMPOUT" >"$W/part2-now"
  SHOW="diff $P3_COMPARE <part 2's lines of <run>/compare.txt>"
  run "$W/part2-diff" diff "$P3_COMPARE" "$W/part2-now"
  grep -E '^[<>] ' "$W/part2-diff" >"$W/part2-changed"
  note "part 2's changed lines: $(wc -l <"$W/part2-changed" | tr -d ' ')"
  local unexplained
  unexplained=$(part2_unexplained "$W/part2-changed" "$W/area-ids")
  if [ "$unexplained" = 0 ]; then
    ok "part 2's lines change in the workbooks of the three areas and in their totals alone (ruling L 5)"
  else
    bad "part 2's lines change in the workbooks of the three areas and in their totals alone (ruling L 5)"
    finding "part 2's comparison changed outside the three refused areas: $unexplained lines (ruling L 5)"
  fi
  check "part 2's agree and differ add up to 260730" same "$(( $(summary "$CMPOUT" agree) + $(summary "$CMPOUT" differ) ))" 260730
  printf '< total\tcompare.refused\t3\n> total\tcompare.refused\t0\n< 0123456789ab\tagree.text\t1\n> abcdef012345\tagree.text\t2\n< total\tproducer.excel\t17\n' >"$RUN/ctl-p2-changed"
  printf '0123456789ab\n' >"$RUN/ctl-p2-ids"
  accept "the filter over planted changed lines passes the totals and the area's workbook and keeps the other workbook's line and the producer total (2)" same "$(part2_unexplained "$RUN/ctl-p2-changed" "$RUN/ctl-p2-ids")" 2
  note "### the first-set cells"
  note "the first set by producer: read excel $(total "$CMPOUT" by.first.excel.read), other $(total "$CMPOUT" by.first.other.read), absent $(total "$CMPOUT" by.first.absent.read); all $(total "$CMPOUT" first.compare.read)"
  check "the first-set cells are P1's: 320, 354 and 274 by producer (ruling L 5)" same "$(total "$CMPOUT" by.first.excel.read):$(total "$CMPOUT" by.first.other.read):$(total "$CMPOUT" by.first.absent.read)" "$FIRST_SET_WANT"
  check "the first set's read is evaluated + refused + unparsed + moved off the sheet, and evaluated is agree + differ" same "$(summary "$CMPOUT" first_read_is_evaluated_plus_refused_plus_unparsed_plus_moved):$(summary "$CMPOUT" first_evaluated_is_agree_plus_differ)" "yes:yes"
  note "the comparison's summary lines:"
  grep '^summary	' "$CMPOUT" | sed 's/^/#   /'
  note "the comparison's total lines of the first set and by producer, those not 0:"
  awk -F'\t' '$1 == "total" && $2 ~ /^(first[.]|by[.]|refused_function[.])/ && $3 != "0"' "$CMPOUT" | sed 's/^/#   /'
  note "the first set's differences and refusals by workbook id, with each workbook's producer:"
  awk -F'\t' '$1 ~ /^[0-9a-f]{12}$/ && $2 ~ /^first[.](differ|refused|compare[.]member_out_of_grid|compare[.]unparsed|refused_function|fn[.][A-Z]+[.](differ|refused))/' "$CMPOUT" >"$W/first-ids"
  sed 's/^/#   /' "$W/first-ids"
  for id in $(cut -f1 "$W/first-ids" | sort -u); do
    awk -F'\t' -v id="$id" '$1 == id && $2 ~ /^producer[.]/' "$CMPOUT" | sed 's/^/#   /'
  done
  note "### the diagnosis (ruling M)"
  # dry4 (ruling O 3): the lines other than diag's are dry3's but for the
  # cells ruling O fixes: their workbooks' id lines, the totals of the
  # keys those change, and the agree and differ summaries.
  check "dry3's compare.txt is the one recorded (sha256 ${DRY3_COMPARE_SHA:0:8})" same "$(sha256sum <"$DRY3_COMPARE" | cut -d' ' -f1)" "$DRY3_COMPARE_SHA"
  grep -v -E '^[^	]+	diag[.]' "$DRY3_COMPARE" >"$W/dry3-no-diag"
  grep -v -E '^[^	]+	diag[.]' "$CMPOUT" >"$W/no-diag"
  SHOW="diff <dry3's compare.txt without diag lines> <this one's>"
  run "$W/dry3-diff" diff "$W/dry3-no-diag" "$W/no-diag"
  grep -E '^[<>] ' "$W/dry3-diff" >"$W/dry3-changed"
  note "lines changed against dry3, diag lines aside: $(wc -l <"$W/dry3-changed" | tr -d ' ')"
  local beyond
  beyond=$(dry3_unexplained "$W/dry3-changed")
  note "of them outside the workbooks $CHANGE_IDS, their keys' totals and the agree and differ summaries: $beyond"
  if [ "$beyond" = 0 ]; then
    ok "the comparison changes against dry3 in the fixed cells' workbooks and their totals alone (ruling O 3)"
  else
    bad "the comparison changes against dry3 in the fixed cells' workbooks and their totals alone (ruling O 3)"
    finding "the comparison changed against dry3 outside $CHANGE_IDS and their totals: $beyond lines (ruling O 3)"
  fi
  note "the changed lines (ids, keys and counts alone):"
  sed 's/^/#   /' "$W/dry3-changed"
  note "part 2, excel: read $(total "$CMPOUT" by.part2.excel.read), evaluated $(total "$CMPOUT" by.part2.excel.evaluated), agree $(( $(total "$CMPOUT" by.part2.excel.agree.same_double) + $(total "$CMPOUT" by.part2.excel.agree.digits_15) + $(total "$CMPOUT" by.part2.excel.agree.text) + $(total "$CMPOUT" by.part2.excel.agree.boolean) + $(total "$CMPOUT" by.part2.excel.agree.error) )) (text $(total "$CMPOUT" by.part2.excel.agree.text)), differ $(total "$CMPOUT" by.part2.excel.differ)"
  check "part 2's Excel-written cells: 148 read, 148 agree (text 16), differ 0, refused 0 (rulings O 3 and P 3)" same "$(total "$CMPOUT" by.part2.excel.read):$(( $(total "$CMPOUT" by.part2.excel.agree.same_double) + $(total "$CMPOUT" by.part2.excel.agree.digits_15) + $(total "$CMPOUT" by.part2.excel.agree.text) + $(total "$CMPOUT" by.part2.excel.agree.boolean) + $(total "$CMPOUT" by.part2.excel.agree.error) )):$(total "$CMPOUT" by.part2.excel.agree.text):$(total "$CMPOUT" by.part2.excel.differ):$(( $(total "$CMPOUT" by.part2.excel.read) - $(total "$CMPOUT" by.part2.excel.evaluated) ))" "148:148:16:0:0"
  note "first set, other producer: differ $(total "$CMPOUT" by.first.other.differ); first_agree $(summary "$CMPOUT" first_agree), first_differ $(summary "$CMPOUT" first_differ); part 2 agree $(summary "$CMPOUT" agree), differ $(summary "$CMPOUT" differ)"
  check "the first set's other producer differs in 46 cells: 80adab651c77's SUBTOTAL cell is a stated limit (rulings P 3 and Q)" same "$(total "$CMPOUT" by.first.other.differ)" 46
  check "the first set's agree and differ add to its 944 evaluated; part 2's to its 260730 (the figures themselves from this run, ruling P 3)" same "$(( $(summary "$CMPOUT" first_agree) + $(summary "$CMPOUT" first_differ) )):$(( $(summary "$CMPOUT" agree) + $(summary "$CMPOUT" differ) ))" "944:260730"
  printf '< 80adab651c77\tfirst.differ.number\t3\n> 80adab651c77\tfirst.differ.number\t4\n< total\tfirst.differ.number\t96\n> total\tfirst.differ.number\t97\n< total\tfirst.agree.text\t1\n< 0fbf4e5e3be9\tfirst.differ.number\t2\n< summary\tdiffer\t21\n< summary\tworkbooks\t39\n' >"$RUN/ctl-dry3-changed"
  accept "the filter over planted changed lines keeps a total of a key the workbooks do not change, another workbook's line and the workbooks summary (3)" same "$(dry3_unexplained "$RUN/ctl-dry3-changed")" 3
  note "the diag lines that are not 0, by workbook id then totals:"
  awk -F'\t' '$2 ~ /^diag[.]/ && $3 != "0"' "$CMPOUT" | sed 's/^/#   /'
  printf 'total\tdiag.first.d.COUNTIF+TRUE.computed_zero.no\t1\ntotal\tdiag.first.d.Rate+SUM.under_1e-15.no\t1\ntotal\tdiag.part2.a.shape.block\t3\ntotal\tdiag.part2.d.SUM.x\t1\n' >"$RUN/ctl-diag.txt"
  accept "of four planted diag lines, the one naming no listed function and the part 2 d with an upper-case name are refused (2)" same "$(allowed_bad "$RUN/ctl-diag.txt" "$CMP_KEY_RE4")" 2
  note "part 2's changed lines (ids, keys and counts alone):"
  sed 's/^/#   /' "$W/part2-changed"
  printf 'total\tfirst.fn.SUM.differ\t1\ntotal\tfirst.fn.Rate.differ\t1\ntotal\trefused_function.other\t1\ntotal\tfirst.refused_function.NOPE\t1\n' >"$RUN/ctl-cmp-fn.txt"
  accept "of four planted lines with function names, the two that name no listed function are refused (2)" same "$(allowed_bad "$RUN/ctl-cmp-fn.txt" "$CMP_KEY_RE4")" 2
  printf 'total\tcompare.read\t5\n0123456789ab\tdigits.15\t2\nsummary\twhole\tyes\ntotal\tcell_refused.no_sheet\t0\n' >"$RUN/ctl-cmp-good.txt"
  accept "a planted comparison output of four allowed lines (a digit and an underscore in keys) reads 0" same "$(allowed_bad "$RUN/ctl-cmp-good.txt" "$CMP_KEY_RE4")" 0
}

sizes() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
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

  note "## the parser's and the evaluator's section bytes, for information (gates nothing; specs/0063 ruling L 9)"
  mkdir -p "$CP/src"
  cp "$REPO/Cargo.lock" "$CP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$CP/rust-toolchain.toml"
  cat >"$CP/Cargo.toml" <<EOF
[package]
name = "calc-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$REPO/crates/emend", features = ["refs"] }
emend-calc = { path = "$REPO/crates/emend-calc", optional = true }

[features]
calc = ["dep:emend-calc"]

[[bin]]
name = "lexer"
path = "src/lexer.rs"

[[bin]]
name = "parser"
path = "src/parser.rs"
required-features = ["calc"]

[[bin]]
name = "eval"
path = "src/eval.rs"
required-features = ["calc"]

EOF
  sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml" >>"$CP/Cargo.toml"
  cat >"$CP/src/lexer.rs" <<'EOF'
//! The lexer alone: the spans of the text on the command line.
fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    match emend::refs::spans(&text) {
        Ok(spans) => println!("{}", spans.len()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
EOF
  cat >"$CP/src/parser.rs" <<'EOF'
//! The parser: the text on the command line parsed and printed back.
fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    match emend_calc::parser::parse(&text) {
        Ok(formula) => println!("{}", emend_calc::parser::print_back(&formula).len()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
EOF
  cat >"$CP/src/eval.rs" <<'EOF'
//! The parser and the evaluator: the text on the command line parsed,
//! printed back and evaluated, every cell empty; the value as `&` prints it.
use emend_calc::eval::{Cell, Cells, evaluate};
use emend_calc::value::Value;

struct Empty;

impl Cells for Empty {
    fn value(&mut self, _cell: &Cell) -> Option<Value> {
        Some(Value::Empty)
    }
}

fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    match emend_calc::parser::parse(&text) {
        Ok(formula) => {
            println!("{}", emend_calc::parser::print_back(&formula).len());
            match evaluate(&formula, &mut Empty) {
                Ok(v) => match v.to_text() {
                    Ok(t) => println!("{t}"),
                    Err(e) => println!("{e}"),
                },
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(3);
                }
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
EOF
  note "the consumers' manifest, as written into <run>/calc-size:"
  sed -e "s#$REPO#<repo>#g" "$CP/Cargo.toml" | sed 's/^/#     /'
  note "src/lexer.rs:"; sed 's/^/#     /' "$CP/src/lexer.rs"
  note "src/parser.rs:"; sed 's/^/#     /' "$CP/src/parser.rs"
  note "src/eval.rs:"; sed 's/^/#     /' "$CP/src/eval.rs"
  for b in "lexer -" "parser calc" "eval calc"; do
    set -- $b; bin=$1; feat=$2
    if [ "$feat" = - ]; then
      SHOW="(cd <run>/calc-size && CARGO_TARGET_DIR=<size-root>/calc cargo build --offline --bin $bin --profile size --target $I686)"
      run "$W/build-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$CP" "$SR/calc" "$bin" "$I686"
    else
      SHOW="(cd <run>/calc-size && CARGO_TARGET_DIR=<size-root>/calc cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
      run "$W/build-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$CP" "$SR/calc" "$bin" "$I686" "$feat"
    fi
    check "the $bin consumer builds (exit 0, no warning)" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$bin")" 0'
    SHOW="size -A <size-root>/calc/$I686/size/$bin"
    run "$W/size-$bin" size -A "$SR/calc/$I686/size/$bin"
    SECT[$bin]=$(total_of "$W/size-$bin")
    check "the $bin figure was read (digits) and the binary is stripped" sub 'digits "${SECT[$bin]:-x}" && same "$(unstripped_of "$W/size-$bin")" 0'
  done
  pairs() { awk '/^name = /{n=$3} /^version = /{print n, $3}' "$1" | sort; }
  SHOW="comm -23 <the consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs" comm -23 <(pairs "$CP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the consumers use is at the repository's locked version (the one other pair is calc-size)" same "$(cat "$W/lock-pairs")" '"calc-size" "0.0.0"'
  SHOW="<size-root>/calc/$I686/size/eval '1+2&\"x\"'"
  run "$W/eval-run" "$SR/calc/$I686/size/eval" '1+2&"x"'
  check "the i686 evaluator consumer runs: exit 0, the text's length 7 and the value 3x" same "$RC:$(tr '\n' ' ' <"$W/eval-run")" "0:7 3x "
  SHOW="<size-root>/calc/$I686/size/eval 'IF(AND(FALSE,A1:A3),0,ROUND(2.675,2))'"
  run "$W/eval-run2" "$SR/calc/$I686/size/eval" 'IF(AND(FALSE,A1:A3),0,ROUND(2.675,2))'
  check "the i686 evaluator consumer runs a call over an area: exit 0, the text's length 37 and the value 2.68" same "$RC:$(tr '\n' ' ' <"$W/eval-run2")" "0:37 2.68 "
  SHOW="<size-root>/calc/$I686/size/eval 'SUM(1,2)+COUNTIF(A1:A3,\"\")'"
  run "$W/eval-run3" "$SR/calc/$I686/size/eval" 'SUM(1,2)+COUNTIF(A1:A3,"")'
  check "the i686 evaluator consumer runs an aggregate and a criterion over three empty cells: exit 0, the text's length 26 and the value 6" same "$RC:$(tr '\n' ' ' <"$W/eval-run3")" "0:26 6 "
  SHOW="<size-root>/calc/$I686/size/eval 'ROWS(A1:B5)+COLUMN(C1)+MATCH(3,3,0)'"
  run "$W/eval-run4" "$SR/calc/$I686/size/eval" 'ROWS(A1:B5)+COLUMN(C1)+MATCH(3,3,0)'
  check "the i686 evaluator consumer runs three lookup functions: exit 0, the text's length 35 and the value 9" same "$RC:$(tr '\n' ' ' <"$W/eval-run4")" "0:35 9 "
  if digits "${SECT[lexer]:-x}" && digits "${SECT[parser]:-x}" && digits "${SECT[eval]:-x}"; then
    note "the parser's section bytes (information): parser consumer ${SECT[parser]} - lexer consumer ${SECT[lexer]} = $(( SECT[parser] - SECT[lexer] )); part 2 P2's record: $PARSER_WAS; difference $(( SECT[parser] - SECT[lexer] - PARSER_WAS ))"
    note "the evaluator's section bytes (information): eval consumer ${SECT[eval]} - parser consumer ${SECT[parser]} = $(( SECT[eval] - SECT[parser] )); part 3 P3's record: $EVAL_WAS; difference $(( SECT[eval] - SECT[parser] - EVAL_WAS ))"
    note "the parser and the evaluator together (information): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] ))"
    note "emend-calc over emend with refs alone (information, ruling L 9): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] )); part 2's record: $CALC_OVER_REFS_WAS; difference $(( SECT[eval] - SECT[lexer] - CALC_OVER_REFS_WAS ))"
  else
    note "the section bytes (information): not read"
  fi
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    sub 'same "$(tools_missing git emend-no-such-tool-m11p3d)" emend-no-such-tool-m11p3d && not tools_missing emend-no-such-tool-m11p3d >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    sub 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

remove_targets() {
  note "## the run's build directories removed, last"
  local d n
  for d in "$TR" "$SR"; do
    case "$d" in "$TR") n='<target-root>' ;; *) n='<size-root>' ;; esac
    if [ -d "$d" ]; then
      SHOW="du -s -B1 $n"; run "$W/du" du -s -B1 "$d"
      SHOW="rm -r $n"; run "$W/rm" rm -r "${d:?}"
    fi
  done
  if [ -e "$TR" ] || [ -e "$SR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M11 part 3 P4 run log (specs/0063-calc-functions-first-set.md, \"Lookup and the comparison (P4)\"; planning's rulings K and L)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <size-root> stands for <run>/size-target, the size builds' directories"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p3-p4, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p3-p4-run.sh $MODE $AT_ARG"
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
  proof
  comparison
  sizes
  end_checks
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "FINDING lines: $FINDINGS"
  note "STOP: $STOP"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$STOP" -eq 0 ] || rc=1
  remove_targets
  return "$rc"
}

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
