#!/usr/bin/env bash
# Milestone 11 part 5 P1 (specs/0065-calc-recalculation.md, "The survey
# for part 5 (P1)", planning's ruling A): part 4 P3's driver 16862d42 (the
# record records/logs/m11p4-p3) with its constants and its checks of the
# commits changed, and specs/0064 rulings O 2 and R 1 applied to this
# comment (ruling A 2): it names the true chain, the true code commit and
# the true record each output is compared with, and cites each ruling by
# its spec.
#
# The three commits of the range from part 4's close-out record 4776b9b
# (local; the base, main pushed, is 8bd8b75): the doc commit (specs/0065,
# specs/0064 and ROADMAP.md, each named with its sha256; ruling A 1); the
# commit of specs/0064 ruling O 3 (tools/calc-survey's compare.rs and its
# tests: today's candidate asks evaluated cells alone; ruling A 2); and
# the tool's commit (tools/calc-survey alone: the --graph mode, its tests,
# the comparison's two crate-internal calls, and the feature tables of the
# tool's emend dependency; rulings A 3 and A 4), which is the code commit.
# No file of crates/emend or crates/emend-calc, and neither the
# workspace's manifest nor its lock, changes in the range (ruling A 6).
#
# Then the gate, the tests of the lexer, the repair, autofit and numfmt,
# emend-calc (per module), calc-survey and ref-survey on both targets; the
# parser's corpus proof against records/logs/m11p1-p2/proof.txt; the
# comparison against records/logs/m11p4-p3/compare.txt, byte for byte but
# for the cells ruling O 3 moves (ruling A 5: a changed line is printed,
# ids, keys and counts alone, and named by workbook id); the survey,
# --functions and --criteria against their records, byte for byte; the
# --graph count into its own file, its every line an allowed one, its
# summary lines, its totals that are not 0, and five totals checked
# against the survey's record (records/logs/m11p1-p1/survey.txt); the
# core's budget; and the section bytes of the parser, of the evaluator,
# of emend-calc over emend with refs alone, and of numfmt over a build
# with dates alone, for information. Every hash below was pasted from a
# command.
#
# specs/0064 ruling J 2: the non-ASCII scan reads every file the range
# changes, with no file exempt. specs/0063 ruling W 6: the home-path check
# reads the whole log once it is written, its last lines included, and its
# count is the log's last line; the run checks for a home path in two
# places, the commit messages (for ASCII and their trailers) and the log
# (for the home directory followed by /); the repair tests run once (the
# lexer's set skips refs::repair::).
#
# Usage: RUN_DIR=<dir> bash m11p5-p1-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/proof.txt (the parser's proof),
# RUN_DIR/compare.txt (the comparison), RUN_DIR/criteria.txt (the
# criteria operands), RUN_DIR/survey.txt and RUN_DIR/functions.txt (the
# survey and its count by function), and RUN_DIR/graph.txt (the --graph
# count). RUN_DIR must not exist and must be under the phase directory.
# <code commit> must be HEAD and the tree clean, and must be the tool's
# commit, whose parent is the commit of specs/0064 ruling O 3, whose
# parent is the doc commit, whose parent is part 4's close-out record
# 4776b9b. Builds go into RUN_DIR/target and RUN_DIR/size-target, removed
# last; the size consumers' packages are written into RUN_DIR/calc-size
# and RUN_DIR/numfmt-size. The script changes no file of the repository.
#
# The corpus is read by the calc-survey runs alone. This script counts the
# corpus directory's files with find | wc -l and never prints a file name.
# The outputs go to files; the log prints their sha256, the summary lines,
# the --graph totals that are not 0 (keys and counts alone), any line of
# the comparison that differs from its record (ids, keys and counts
# alone), and the checks over them.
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

USAGE="usage: RUN_DIR=<dir> bash m11p5-p1-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm diff env bash cargo rustc rustup find df du rm cp size"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p5-p1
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
readonly NP=$RUN/numfmt-size
readonly BINS=$RUN/bins
readonly OUT=$RUN/proof.txt
readonly CMPOUT=$RUN/compare.txt
readonly CRITOUT=$RUN/criteria.txt
readonly SURVOUT=$RUN/survey.txt
readonly FNOUT=$RUN/functions.txt
readonly GRAPHOUT=$RUN/graph.txt
mkdir -p "$W" "$BINS" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main, part 4's close-out doc commit); part 4's
# close-out record, the doc commit's parent; the doc commit and its three
# files with the brief's sha256; the commit of specs/0064 ruling O 3 (two
# files of tools/calc-survey); the tool's commit is the code commit.
readonly BASE=8bd8b759ccdc218d19653b318d3edd05684d3fcc
readonly PREV=4776b9b12ffe2f630b4dc21cfb0582e9586fda36
readonly DOC_FULL=119eca9fb4294e2658b0049aee5601af9850c75a
readonly O3_FULL=1096ec7328712cc7ec1a67d63ffe017aa1c5f99f
readonly DOC_FILES="ROADMAP.md specs/0064-calc-functions-second-set.md specs/0065-calc-recalculation.md "
readonly DOC_SHAS="bb490d9595e63f13da3ace9c049c21bfda29adcae793704744df05aadf16ad21 2d635c64c1338836038f77de0a3afff20e371c347026ede10277631f6b49e791 171920c4d4411ef7a9184bbe3c362fa7d5a487f0d4ba4ad19af9782e7d7762ee "
readonly O3_FILES="tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/tests.rs "
readonly TOOL_FILES="tools/calc-survey/Cargo.toml tools/calc-survey/src/compare.rs tools/calc-survey/src/graph.rs tools/calc-survey/src/graph/tests.rs tools/calc-survey/src/main.rs "
readonly WANT_KEYS="function name table array area range_operator union_operator intersection_operator cell_refused argument_count unbounded_area array_argument today_not_given date_text_not_read format_code_not_read "
readonly P2_PROOF=records/logs/m11p1-p2/proof.txt
# The records each other output is compared with, byte for byte.
readonly REC_COMPARE=records/logs/m11p4-p3/compare.txt
readonly REC_COMPARE_SHA=7fc932cf3627d90fbc76af770d3c09241ad4112af7fbd4c624382c179a9b622f
readonly REC_CRITERIA=records/logs/m11p4-p3/criteria.txt
readonly REC_SURVEY=records/logs/m11p1-p1/survey.txt
readonly REC_FUNCTIONS=records/logs/m11p3-p1/functions.txt
readonly PARSER_WAS=24052
readonly EVAL_WAS=186846
readonly CALC_OVER_REFS_WAS=210898
readonly NUMFMT_WAS=52528
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly LEXER_TESTS=27
readonly REPAIR_TESTS=31
readonly AUTOFIT_TESTS=40
readonly AUTOFIT_MOD=27
readonly NUMFMT_MOD=13
readonly CALC_TESTS=160
readonly CALC_PARSER=17
readonly CALC_EVAL=35
readonly CALC_AGGREGATE=14
readonly CALC_AREA=7
readonly CALC_CRITERIA=9
readonly CALC_DATES=27
readonly CALC_FUNCTIONS=15
readonly CALC_LOOKUP=9
readonly CALC_NUMERIC=4
readonly CALC_TEXT=13
readonly CALC_VALUE=10
readonly TOOL_TESTS=80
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
# subshell alone (specs/0063 ruling P 2).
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
# (specs/0063 ruling P 1).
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
  O3=$O3_FULL
  run "$W/log" git log -4 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${O3:0:7} (the commit of specs/0064 ruling O 3)" same "$(git rev-parse "$CODE^1")" "$O3"
  check "the commit of ruling O 3's parent is ${DOC:0:7} (the doc commit)" same "$(git rev-parse "$O3^1")" "$DOC"
  check "the doc commit's parent is ${PREV:0:7} (part 4's close-out record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  SHOW="git rev-list --count $BASE..$PREV"
  run "$W/base-count" git rev-list --count "$BASE..$PREV"
  check "${BASE:0:7} (main, pushed) is an ancestor of ${PREV:0:7}, 1 commit before it" sub 'git merge-base --is-ancestor "$BASE" "$PREV" && same "$(cat "$W/base-count")" 1'
  SHOW="git rev-list --count $PREV..$CODE"
  check "the range from ${PREV:0:7} holds three commits" same "$(git rev-list --count "$PREV..$CODE")" 3
  check "each message is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line (specs/0063 ruling P 1)" sub '
    for c in "$CODE" "$O3" "$DOC"; do
      message_ok "$(git log -1 --format=%B "$c")" || exit 1
    done'
  check "no message body line of the range's commits begins as a trailer but the Co-Authored-By line" sub '
    for c in "$CODE" "$O3" "$DOC"; do
      [ "$(git log -1 --format=%B "$c" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  accept "a planted message with a body line that begins \"word: \" passes message_ok" message_ok "$(printf "Subject\n\nA body that wraps so a line\noutcome: begins with a word.\n\n%s\n" "$COAUTH")"
  accept "the same planted message has two lines that begin as a trailer" same "$(printf "Subject\n\nA body that wraps so a line\noutcome: begins with a word.\n\n%s\n" "$COAUTH" | grep -c -E "^[A-Za-z-]+: ")" 2
  accept "a planted message with two trailers in its last paragraph fails" not message_ok "$(printf "Subject\n\nBody.\n\nReviewed-by: someone\n%s\n" "$COAUTH")"
  accept "a planted message with a Claude-Session line fails" not message_ok "$(printf "Subject\n\nBody.\nClaude-Session: x\n\n%s\n" "$COAUTH")"
  accept "a failing check in a subshell counts one no and leaves the script running" not sub 'exit 1'
  SHOW="git diff --no-renames --name-only $PREV $DOC"
  run "$W/doc-names" git diff --no-renames --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md, specs/0064 and specs/0065 alone (ruling A 1)" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's three files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  check "the doc commit's message names each file with its sha256 (rule GN)" sub '
    m=$(git log -1 --format=%B "$DOC"); i=0
    for f in $DOC_FILES; do i=$((i + 1)); h=$(echo $DOC_SHAS | cut -d" " -f$i)
      printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
  SHOW="git diff --no-renames --name-only $DOC $O3"
  run "$W/o3-names" git diff --no-renames --name-only "$DOC" "$O3"
  check "the commit of ruling O 3 names the tool's compare.rs and its tests alone (ruling A 2)" same "$(names "$W/o3-names")" "$O3_FILES"
  check "the commit of ruling O 3's message names specs/0064 ruling O 3" sub 'git log -1 --format=%B "$O3" | grep -q -F "0064 ruling O 3"'
  SHOW="git diff $DOC $O3 -- tools/calc-survey/src/compare.rs | grep -E '^[-+][^-+]'"
  run "$W/o3-lines" bash -c 'git diff "$1" "$2" -- tools/calc-survey/src/compare.rs | grep -E "^[-+][^-+]"' _ "$DOC" "$O3"
  check "compare.rs's code changes in the candidate test alone: the test for an agreement out, the test for no difference in; every other line a comment" sub '
    same "$(grep -E "^-" "$W/o3-lines" | grep -c -v -E "^-[[:space:]]*//")" 1 && grep -q -E "^-[[:space:]]+outcome\(&local\)\.starts_with\(\"agree\.\"\)$" "$W/o3-lines" &&
    same "$(grep -E "^\+" "$W/o3-lines" | grep -c -v -E "^\+[[:space:]]*//")" 1 && grep -q -E "^\+[[:space:]]+outcome\(&local\) != \"differ\"$" "$W/o3-lines"'
  SHOW="git diff --no-renames --name-only $O3 $CODE"
  run "$W/tool-names" git diff --no-renames --name-only "$O3" "$CODE"
  check "the tool's commit names files of tools/calc-survey alone: Cargo.toml, compare.rs, graph.rs (new), graph/tests.rs (new) and main.rs (rulings A 3 and A 4)" same "$(names "$W/tool-names")" "$TOOL_FILES"
  check "the tool's commit's message names rulings A 3 and A 4" sub 'm=$(git log -1 --format=%B "$CODE"); printf "%s\n" "$m" | grep -q -F "A 3" && printf "%s\n" "$m" | grep -q -F "A 4"'
  SHOW="git show $CODE:tools/calc-survey/Cargo.toml | sed -n '/^\\[dependencies\\]/,/^\$/p'"
  run "$W/tool-deps" bash -c 'git show "$1:tools/calc-survey/Cargo.toml" | sed -n "/^\[dependencies\]/,/^\$/p"' _ "$CODE"
  check "calc-survey depends on emend with refs, metadata and tables, and on emend-calc, alone" same "$(grep -v -E '^(#|$)' "$W/tool-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../../crates/emend", features = ["refs", "metadata", "tables"] }|emend-calc = { path = "../../crates/emend-calc" }|'
  SHOW="git diff $O3 $CODE -- tools/calc-survey/Cargo.toml | grep -E '^[-+][^-+]' | grep -v -E '^[-+]#'"
  run "$W/tool-manifest" bash -c 'git diff "$1" "$2" -- tools/calc-survey/Cargo.toml | grep -E "^[-+][^-+]" | grep -v -E "^[-+]#"' _ "$O3" "$CODE"
  check "the tool's manifest changes in one line besides comments: the feature tables added" same "$(grep -c -E '^-' "$W/tool-manifest"):$(grep -c -E '^\+' "$W/tool-manifest"):$(grep -c -F '"refs", "metadata", "tables"' "$W/tool-manifest")" "1:1:1"
  SHOW="git show $CODE:crates/emend-calc/Cargo.toml | sed -n '/^\\[dependencies\\]/,\$p'"
  run "$W/calc-deps" bash -c 'git show "$1:crates/emend-calc/Cargo.toml" | sed -n "/^\[dependencies\]/,\$p"' _ "$CODE"
  check "emend-calc depends on emend with refs, dates and numfmt alone, and on nothing else (specs/0064 rulings A 2 and F 3)" same "$(grep -v -E '^(#|$)' "$W/calc-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../emend", features = ["refs", "dates", "numfmt"] }|'
  SHOW="git diff --no-renames --name-only $PREV $CODE -- crates Cargo.toml Cargo.lock"
  run "$W/core-names" git diff --no-renames --name-only "$PREV" "$CODE" -- crates Cargo.toml Cargo.lock
  check "no file of crates/emend or crates/emend-calc, and neither the workspace's manifest nor its lock, changes in the range (ruling A 6)" same "$(wc -c <"$W/core-names" | tr -d ' ')" 0
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc tools/calc-survey"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc tools/calc-survey
  check "the one mention of unsafe in emend-calc and calc-survey is emend-calc's lib.rs's #![forbid(unsafe_code)]" sub '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -E "^[0-9a-f]+:crates/emend-calc/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$" "$W/unsafe"'
  SHOW="git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' $CODE -- tools/calc-survey/src/graph.rs tools/calc-survey/src/graph"
  run "$W/corpus-grep" git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' "$CODE" -- tools/calc-survey/src/graph.rs tools/calc-survey/src/graph
  grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' "$W/corpus-grep" >"$W/corpus-code"
  note "lines above that are comments: $(( $(wc -l <"$W/corpus-grep") - $(wc -l <"$W/corpus-code") )); code lines: $(wc -l <"$W/corpus-code" | tr -d ' ')"
  check "graph.rs and its tests name no corpus and open no file in a code line (0 code lines; main.rs reads the files)" same "$(wc -c <"$W/corpus-code" | tr -d ' ')" 0
  printf 'abc:crates/x.rs:3://! the corpus\nabc:crates/x.rs:4:    std::fs::read("corpus")\n' | grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' >"$RUN/ctl-corpus"
  accept "the comment filter over a planted grep output keeps exactly the one code line" same "$(wc -l <"$RUN/ctl-corpus" | tr -d ' ')" 1
  SHOW="git grep -n -E 'print!|println!|eprint' $CODE -- tools/calc-survey/src/graph.rs"
  run "$W/graph-prints" git grep -n -E 'print!|println!|eprint' "$CODE" -- tools/calc-survey/src/graph.rs
  check "graph.rs prints nothing itself (main.rs prints its counts)" same "$(wc -c <"$W/graph-prints" | tr -d ' ')" 0
  SHOW="git diff --no-renames --name-only $PREV $CODE"
  run "$W/range-names" git diff --no-renames --name-only "$PREV" "$CODE"
  check "the range changes the doc commit's, ruling O 3's and the tool's files and no other (9 files)" same "$(sort "$W/range-names" | tr '\n' ' ')" "$(printf '%s\n' $DOC_FILES $O3_FILES $TOOL_FILES | sort -u | tr '\n' ' ')"
  check "no U+2014 and no non-ASCII byte in any file the range changes, none exempt (specs/0064 ruling J 2)" sub '[ -s "$W/range-names" ] && for f in $(cat "$W/range-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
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
    "lexer|$LEXER_TESTS|-p emend --features refs,rowcol --lib refs:: -- --skip refs::repair::" \
    "repair|$REPAIR_TESTS|-p emend --features refs,rowcol --lib refs::repair::" \
    "autofit|$AUTOFIT_TESTS|-p emend --features autofit --lib -- autofit:: numfmt::" \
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
  # The per-module count, read through $mod, $want and $TF (specs/0062
  # ruling H 1).
  local COUNT='same "$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-emend-calc
  for m in "parser $CALC_PARSER" "eval $CALC_EVAL" "eval::aggregate $CALC_AGGREGATE" "eval::area $CALC_AREA" "eval::criteria $CALC_CRITERIA" "eval::dates $CALC_DATES" "eval::functions $CALC_FUNCTIONS" "eval::lookup $CALC_LOOKUP" "eval::numeric $CALC_NUMERIC" "eval::text $CALC_TEXT" "value $CALC_VALUE"; do
    mod=${m% *}; want=${m#* }
    check "emend-calc's $mod tests: $want ok on each target" eval "$COUNT"
  done
  # autofit's and the renderer's own tests, by their modules' first name.
  local AF='same "$(grep -c -E "^test $mod::[a-z0-9_:]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::[a-z0-9_:]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-autofit
  for m in "autofit $AUTOFIT_MOD" "numfmt $NUMFMT_MOD"; do
    mod=${m% *}; want=${m#* }
    check "emend's $mod tests: $want ok on each target (the renderer's tests run under numfmt, where the file moved)" eval "$AF"
  done
  TF=$W/test-emend-calc
  for t in eval::tests::each_refusal_class eval::tests::calls_nest_without_the_machine_stack eval::tests::a_merged_range_gives_its_top_left_cell_where_one_value_is_needed eval::tests::a_merged_range_less_its_top_row_is_one_row eval::tests::a_merged_range_less_its_left_column_is_one_column eval::dates::tests::date_counts_from_the_first_of_the_month eval::dates::tests::date_rolls_months_over_into_years eval::dates::tests::date_adds_1900_to_a_year_below_1900 eval::dates::tests::date_outside_the_serials_is_num eval::dates::tests::date_truncates_its_arguments_toward_zero eval::dates::tests::the_days_around_29_february_1900 eval::dates::tests::day_month_and_year eval::dates::tests::a_serial_argument_is_read_as_arithmetic_reads_it eval::dates::tests::weekday_return_types eval::dates::tests::edate_keeps_the_day_or_the_month_end eval::dates::tests::eomonth_gives_the_last_day eval::dates::tests::edate_and_eomonth_in_february_1900 eval::dates::tests::networkdays_counts_monday_to_friday eval::dates::tests::networkdays_takes_holidays_as_an_area_or_a_value eval::dates::tests::today_is_the_callers_date_or_refused eval::dates::tests::the_1904_system eval::dates::tests::datevalue_reads_the_forms_that_mean_one_date eval::dates::tests::datevalue_refuses_a_text_excel_may_read_as_a_date eval::dates::tests::datevalue_gives_value_for_anything_else eval::dates::tests::argument_counts eval::dates::tests::the_new_classes_are_in_the_one_list eval::dates::tests::the_date_functions_run_on_a_small_stack eval::tests::implicit_intersection_on_a_column_takes_the_own_row eval::tests::implicit_intersection_on_a_row_takes_the_own_column eval::area::tests::the_extent_at_each_side_of_the_cells_in_use eval::functions::tests::round_half_away_from_zero_at_fifteen_digits eval::functions::tests::the_functions_are_found_in_any_case_with_their_limits eval::functions::tests::and_over_areas_skips_texts_and_empty_cells eval::aggregate::tests::an_area_gives_only_its_numbers_and_a_written_value_is_coerced eval::aggregate::tests::large_at_each_side_of_its_limits eval::aggregate::tests::rank_ties_order_and_a_number_not_in_the_list eval::aggregate::tests::subtotal_function_numbers_at_each_side_of_the_sets eval::aggregate::tests::sumproduct_shapes_texts_and_errors eval::aggregate::tests::every_argument_count_at_each_side_of_its_limits eval::aggregate::tests::an_unbounded_area_at_each_side_of_the_stated_number eval::aggregate::tests::an_argument_read_as_an_array_is_a_reference_or_a_literal eval::criteria::tests::a_number_criterion_at_below_and_above_its_value eval::criteria::tests::wildcards eval::criteria::tests::the_empty_criteria eval::criteria::tests::cells_past_those_in_use_are_empty_and_counted_when_they_match eval::criteria::tests::sumifs_and_countifs_pairs_and_shapes eval::criteria::tests::a_criterion_date_text_is_a_number_criterion_or_refused eval::aggregate::tests::subtotal_skips_the_cells_the_caller_says_hold_one eval::aggregate::tests::subtotal_skips_filtered_rows_and_with_101_to_111_rows_hidden_by_hand eval::lookup::tests::index_picks_a_cell_a_row_or_a_column eval::lookup::tests::match_exact_and_its_wildcards eval::lookup::tests::match_approximate_at_each_side_of_the_values eval::lookup::tests::the_binary_search_follows_its_documented_steps eval::lookup::tests::vlookup_and_its_column_limits eval::lookup::tests::row_column_and_rows eval::lookup::tests::offset_moves_and_sizes_at_each_side_of_the_sheet eval::lookup::tests::the_array_places_of_the_lookup_functions eval::lookup::tests::whole_columns_are_searched_over_the_cells_in_use parser::tests::each_refusal_class eval::dates::tests::edate_reads_a_boolean_as_a_number eval::dates::tests::eomonth_reads_a_boolean_as_a_number eval::dates::tests::networkdays_reads_a_boolean_start_or_end_as_a_number eval::tests::coercion_of_text_in_arithmetic eval::tests::a_date_text_in_arithmetic_is_its_serial_or_refused eval::text::tests::left_counts_utf16_code_units eval::text::tests::len_counts_utf16_code_units eval::text::tests::lower_and_upper_use_unicode_case_mapping eval::text::tests::trim_takes_the_space_character_alone eval::text::tests::value_reads_a_number_first_and_a_date_second eval::text::tests::an_error_is_the_result_the_first_arguments_first eval::text::tests::text_writes_a_number_by_the_renderers_codes eval::text::tests::text_writes_a_date_or_a_time eval::text::tests::text_of_a_text_a_boolean_and_an_empty_value eval::text::tests::text_refuses_each_place_the_renderer_is_not_excels_text eval::text::tests::text_refuses_a_serial_whose_date_is_not_excels eval::text::tests::text_refuses_more_than_15_significant_digits eval::numeric::tests::pmt_pays_present_down_to_future eval::numeric::tests::pmt_reads_its_arguments_as_arithmetic_does eval::numeric::tests::slope_reads_pairs eval::numeric::tests::slope_takes_both_arguments_as_arrays; do
    check "the emend-calc test $t passed on both targets" sub 'grep -q -x "test $t ... ok" "$W/test-emend-calc-host" && grep -q -x "test $t ... ok" "$W/test-emend-calc-$I686"'
  done
  for t in compare::tests::a_today_cell_is_a_formula_whose_whole_text_is_today compare::tests::todays_date_is_the_number_every_today_cell_holds compare::tests::the_caller_gives_the_date_system_and_today compare::tests::a_refused_call_is_named_only_when_it_is_one_of_the_52 compare::tests::the_keys_are_fixed_and_name_every_class compare::tests::the_second_set_cells_are_read_beside_the_others_members_included compare::tests::the_criteria_operands_are_counted_by_kind compare::criteria::tests::an_operator_is_taken_off_and_the_rest_read_by_kind compare::criteria::tests::the_criterion_arguments_of_each_function compare::tests::todays_date_comes_from_the_saved_day_when_no_cell_is_today_alone compare::tests::the_saved_day_is_read_from_the_modified_element compare::tests::a_refused_today_cell_does_not_stop_a_candidate graph::tests::a_defined_names_text_is_read_by_kind graph::tests::a_table_spans_brackets_are_read_by_form graph::tests::a_table_forms_rows_come_from_the_tables_rows graph::tests::the_graph_counts_cells_edges_chains_cycles_and_what_is_not_followed graph::tests::the_names_and_table_spans_are_counted_over_texts graph::tests::the_once_volatile_cells_are_counted_by_what_the_comparison_does graph::tests::the_graph_output_prints_no_text_of_the_workbook; do
    check "the calc-survey test $t passed on both targets" sub 'grep -q -x "test $t ... ok" "$W/test-calc-survey-host" && grep -q -x "test $t ... ok" "$W/test-calc-survey-$I686"'
  done
  check "the lexer's set ran no repair test on either target (the repair tests run once)" same "$(grep -c -E '^test refs::repair::' "$W/test-lexer-host"):$(grep -c -E '^test refs::repair::' "$W/test-lexer-$I686")" "0:0"
  printf 'test eval::tests::a ... ok\ntest eval::tests::b ... FAILED\ntest value::tests::c ... ok\ntest eval::area::tests::d ... ok\n' >"$RUN/ctl-tests-host"
  cp "$RUN/ctl-tests-host" "$RUN/ctl-tests-$I686"
  # The same string through check's path, with mod=eval and want=1
  # (specs/0062 ruling H 1).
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

# same_as_record <label> <output> <record>: the output is the record's
# bytes; when not, the lines that differ are printed (ids, keys and counts
# alone: every output here holds nothing else) and named by workbook id.
same_as_record() {
  local label=$1 out=$2 rec=$3
  SHOW="cmp $rec <run>/$(basename "$out")"
  run "$W/cmp-$label" cmp "$rec" "$out"
  check "$label is the same bytes as ${rec}'s" same "$RC" 0
  if [ "$RC" != 0 ]; then
    SHOW="diff $rec <run>/$(basename "$out")"
    run "$W/diff-$label" diff "$rec" "$out"
    note "the workbook ids of the lines that differ: $(grep -E '^[<>] [0-9a-f]{12}	' "$W/diff-$label" | cut -c3-14 | sort -u | tr '\n' ' ')"
    finding "$label differs from its record in $(grep -c -E '^[<>] ' "$W/diff-$label") lines (above, < the record's, > this run's)"
  fi
}

# outputs: the comparison (ruling A 5), the criteria count, the survey and
# its count by function, each against its record.
outputs() {
  note "## the comparison, the criteria count, the survey and --functions, each against its record (ruling A 5)"
  check "the comparison's record is the one recorded (sha256 ${REC_COMPARE_SHA:0:8})" same "$(sha256sum <"$REC_COMPARE" | cut -d' ' -f1)" "$REC_COMPARE_SHA"
  local spec mode out rec label rc
  for spec in "compare|--compare|$CMPOUT|$REC_COMPARE" "criteria|--criteria|$CRITOUT|$REC_CRITERIA" "survey|-|$SURVOUT|$REC_SURVEY" "functions|--functions|$FNOUT|$REC_FUNCTIONS"; do
    IFS='|' read -r label mode out rec <<<"$spec"
    if [ "$mode" = - ]; then
      echo "\$ <target-root>/release/calc-survey <corpus> (stdout to <run>/$(basename "$out"), not printed here; stderr below)"
      "$TR/release/calc-survey" "$CORPUS" >"$out" 2>"$W/$label.err"
    else
      echo "\$ <target-root>/release/calc-survey $mode <corpus> (stdout to <run>/$(basename "$out"), not printed here; stderr below)"
      "$TR/release/calc-survey" "$mode" "$CORPUS" >"$out" 2>"$W/$label.err"
    fi
    rc=$?
    cat "$W/$label.err"
    note "$label exit status: $rc; $(basename "$out"): $(wc -l <"$out" | tr -d ' ') lines; sha256 $(sha256sum <"$out" | cut -d' ' -f1)"
    check "$label exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/$label.err" | tr -d ' ')" "0:0"
    same_as_record "$label" "$out" "$rec"
  done
  note "the comparison's summary lines:"
  grep '^summary	' "$CMPOUT" | sed 's/^/#   /'
  printf 'total\tproof.read\t2\n' >"$RUN/ctl-rec-a"; printf 'total\tproof.read\t3\n' >"$RUN/ctl-rec-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-rec-a" "$RUN/ctl-rec-b"
}

# graph: calc-survey --graph into its own file (rulings A 3 and A 4).
readonly GRAPH_KEY_RE='^[a-z0-9_]+([.][a-z0-9_]+)*$'
graph() {
  note "## the --graph count (rulings A 3 and A 4), counts alone"
  echo "\$ <target-root>/release/calc-survey --graph <corpus> (stdout to <run>/graph.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --graph "$CORPUS" >"$GRAPHOUT" 2>"$W/graph.err"
  local rc=$?
  cat "$W/graph.err"
  note "graph exit status: $rc; graph.txt: $(wc -l <"$GRAPHOUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$GRAPHOUT") by workbook id, $(grep -c '^total	' "$GRAPHOUT") total, $(grep -c '^summary	' "$GRAPHOUT") summary; sha256 $(sha256sum <"$GRAPHOUT" | cut -d' ' -f1)"
  check "the graph count exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/graph.err" | tr -d ' ')" "0:0"
  check "every line of graph.txt is an allowed line: an id, total or summary, a key of fixed words in lower case with _, a count (count of others 0; ruling A 3)" same "$(allowed_bad "$GRAPHOUT" "$GRAPH_KEY_RE")" 0
  printf 'total\tname.kind.other\t1\ntotal\ttable.form.Qty\t1\ntotal\tname.kind.my name\t1\n' >"$RUN/ctl-graph-keys.txt"
  accept "of three planted lines, the two whose key holds an upper-case letter or a space are refused (2)" same "$(allowed_bad "$RUN/ctl-graph-keys.txt" "$GRAPH_KEY_RE")" 2
  note "the graph count's summary lines:"
  grep '^summary	' "$GRAPHOUT" | sed 's/^/#   /'
  check "the graph count read $WANT_BOOKS workbooks and is whole; producers 17, 17 and 5" same "$(summary "$GRAPHOUT" workbooks):$(summary "$GRAPHOUT" whole):$(total "$GRAPHOUT" producer.excel):$(total "$GRAPHOUT" producer.other):$(total "$GRAPHOUT" producer.absent)" "$WANT_BOOKS:yes:17:17:5"
  check "every summary line that says whether parts add up says yes (seven)" same "$(grep -c -E '^summary	[a-z_]+_(are|is)_[a-z_]+	yes$' "$GRAPHOUT"):$(grep -c -E '^summary	[a-z_]+_(are|is)_[a-z_]+	' "$GRAPHOUT")" "7:7"
  note "the graph count's totals that are not 0:"
  grep '^total	' "$GRAPHOUT" | awk -F'\t' '$3 != "0"' | sed 's/^/#   /'
  local texts
  texts=$(( $(total "$GRAPHOUT" name.texts_using.1) + $(total "$GRAPHOUT" name.texts_using.2) + $(total "$GRAPHOUT" name.texts_using.3_plus) ))
  note "against the survey's record ($REC_SURVEY): formula cells $(total "$REC_SURVEY" formula.cells), defined-name spans $(total "$REC_SURVEY" name.defined), texts holding a defined name $(total "$REC_SURVEY" holds.defined_name), table spans $(total "$REC_SURVEY" span.table), cells kept as volatile $(total "$REC_SURVEY" plan.kept.volatile)"
  check "graph.cells is the survey's formula.cells" same "$(total "$GRAPHOUT" graph.cells)" "$(total "$REC_SURVEY" formula.cells)"
  check "name.spans.defined is the survey's name.defined (its spans that name a defined name)" same "$(total "$GRAPHOUT" name.spans.defined)" "$(total "$REC_SURVEY" name.defined)"
  check "the texts using a defined name (1, 2, 3_plus) add up to the survey's holds.defined_name" same "$texts" "$(total "$REC_SURVEY" holds.defined_name)"
  check "table.spans is the survey's span.table" same "$(total "$GRAPHOUT" table.spans)" "$(total "$REC_SURVEY" span.table)"
  check "volatile.cells is the survey's plan.kept.volatile" same "$(total "$GRAPHOUT" volatile.cells)" "$(total "$REC_SURVEY" plan.kept.volatile)"
  check "the cells the graph marks are at most the cells read, and the cells that read themselves at most those in a cycle" sub '[ "$(total "$GRAPHOUT" graph.cells.unfollowed)" -le "$(total "$GRAPHOUT" graph.cells.read)" ] && [ "$(total "$GRAPHOUT" graph.cells.reads_itself)" -le "$(total "$GRAPHOUT" graph.cells.in_cycle)" ]'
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
  SHOW="<size-root>/calc/$I686/size/eval 'DATE(2020,1,15)+DAY(60)'"
  run "$W/eval-run5" "$SR/calc/$I686/size/eval" 'DATE(2020,1,15)+DAY(60)'
  check "the i686 evaluator consumer runs DATE and DAY: exit 0, the text's length 23 and the value 43874" same "$RC:$(tr '\n' ' ' <"$W/eval-run5")" "0:23 43874 "
  SHOW="<size-root>/calc/$I686/size/eval 'WEEKDAY(DATE(99,13,1),2)+EOMONTH(60,0)'"
  run "$W/eval-run6" "$SR/calc/$I686/size/eval" 'WEEKDAY(DATE(99,13,1),2)+EOMONTH(60,0)'
  check "the i686 evaluator consumer runs WEEKDAY, DATE's rollover and EOMONTH in February 1900: exit 0, the text's length 38 and the value 66" same "$RC:$(tr '\n' ' ' <"$W/eval-run6")" "0:38 66 "
  SHOW="<size-root>/calc/$I686/size/eval 'TODAY()'"
  run "$W/eval-run7" "$SR/calc/$I686/size/eval" 'TODAY()'
  check "the i686 evaluator consumer refuses TODAY with no date given: exit 3, the text's length 7 and the class today_not_given" same "$RC:$(tr '\n' ' ' <"$W/eval-run7")" "3:7 a formula was not evaluated (today_not_given) at byte 0 "
  SHOW="<size-root>/calc/$I686/size/eval 'TEXT(45000,\"yyyy-mm-dd\")&LEN(\"abc\")'"
  run "$W/eval-run8" "$SR/calc/$I686/size/eval" 'TEXT(45000,"yyyy-mm-dd")&LEN("abc")'
  check "the i686 evaluator consumer runs TEXT by emend's renderer and LEN: exit 0, the text's length 35 and the value 2023-03-153" same "$RC:$(tr '\n' ' ' <"$W/eval-run8")" "0:35 2023-03-153 "
  SHOW="<size-root>/calc/$I686/size/eval 'VALUE(\"2020-01-15\")+PMT(0,4,100)'"
  run "$W/eval-run9" "$SR/calc/$I686/size/eval" 'VALUE("2020-01-15")+PMT(0,4,100)'
  check "the i686 evaluator consumer runs VALUE of a date text and PMT at rate 0: exit 0, the text's length 32 and the value 43820" same "$RC:$(tr '\n' ' ' <"$W/eval-run9")" "0:32 43820 "
  SHOW="<size-root>/calc/$I686/size/eval 'TEXT(1,\"[Red]0\")'"
  run "$W/eval-run10" "$SR/calc/$I686/size/eval" 'TEXT(1,"[Red]0")'
  check "the i686 evaluator consumer refuses TEXT with a colour: exit 3, the text's length 16 and the class format_code_not_read" same "$RC:$(tr '\n' ' ' <"$W/eval-run10")" "3:16 a formula was not evaluated (format_code_not_read) at byte 0 "
  SHOW="<size-root>/calc/$I686/size/eval '\"1/2/2020\"*1'"
  run "$W/eval-run11" "$SR/calc/$I686/size/eval" '"1/2/2020"*1'
  check "the i686 evaluator consumer refuses a date text whose order the region decides in arithmetic, at the operator: exit 3, the text's length 12 and the class date_text_not_read at byte 10" same "$RC:$(tr '\n' ' ' <"$W/eval-run11")" "3:12 a formula was not evaluated (date_text_not_read) at byte 10 "
  if digits "${SECT[lexer]:-x}" && digits "${SECT[parser]:-x}" && digits "${SECT[eval]:-x}"; then
    note "the parser's section bytes (information): parser consumer ${SECT[parser]} - lexer consumer ${SECT[lexer]} = $(( SECT[parser] - SECT[lexer] )); part 2 P2's record: $PARSER_WAS; difference $(( SECT[parser] - SECT[lexer] - PARSER_WAS ))"
    note "the evaluator's section bytes (information): eval consumer ${SECT[eval]} - parser consumer ${SECT[parser]} = $(( SECT[eval] - SECT[parser] )); part 4 P3's record: $EVAL_WAS; difference $(( SECT[eval] - SECT[parser] - EVAL_WAS ))"
    note "the parser and the evaluator together (information): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] ))"
    note "emend-calc over emend with refs alone (information): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] )); part 4 P3's record: $CALC_OVER_REFS_WAS; difference $(( SECT[eval] - SECT[lexer] - CALC_OVER_REFS_WAS ))"
  else
    note "the section bytes (information): not read"
  fi

  note "## numfmt over a build with dates alone (for information)"
  mkdir -p "$NP/src"
  cp "$REPO/Cargo.lock" "$NP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$NP/rust-toolchain.toml"
  cat >"$NP/Cargo.toml" <<EOF
[package]
name = "numfmt-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$REPO/crates/emend" }

[features]
dates = ["emend/dates"]
numfmt = ["emend/numfmt"]

[[bin]]
name = "dates"
path = "src/dates.rs"
required-features = ["dates"]

[[bin]]
name = "numfmt"
path = "src/numfmt.rs"
required-features = ["numfmt"]

EOF
  sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml" >>"$NP/Cargo.toml"
  cat >"$NP/src/dates.rs" <<'EOF'
//! emend with dates alone: the serial on the command line as a date.
use emend::dates::{DateTime, Epoch};

fn main() {
    let serial: f64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(0.0);
    match DateTime::from_serial(Epoch::Y1900, serial) {
        Some(d) => println!("{}-{}-{}", d.year, d.month, d.day),
        None => println!("none"),
    }
}
EOF
  cat >"$NP/src/numfmt.rs" <<'EOF'
//! emend with numfmt: the same as the dates consumer, then the serial
//! written by the code after it.
use emend::dates::{DateTime, Epoch};

fn main() {
    let mut args = std::env::args().skip(1);
    let serial: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(0.0);
    let code = args.next().unwrap_or_default();
    match DateTime::from_serial(Epoch::Y1900, serial) {
        Some(d) => println!("{}-{}-{}", d.year, d.month, d.day),
        None => println!("none"),
    }
    println!("{}", emend::numfmt::render(&code, serial, Epoch::Y1900).unwrap_or_default());
}
EOF
  note "the consumers' manifest, as written into <run>/numfmt-size:"
  sed -e "s#$REPO#<repo>#g" "$NP/Cargo.toml" | sed 's/^/#     /'
  note "src/dates.rs:"; sed 's/^/#     /' "$NP/src/dates.rs"
  note "src/numfmt.rs:"; sed 's/^/#     /' "$NP/src/numfmt.rs"
  for bin in dates numfmt; do
    SHOW="(cd <run>/numfmt-size && CARGO_TARGET_DIR=<size-root>/numfmt cargo build --offline --bin $bin --features $bin --profile size --target $I686)"
    run "$W/build-nf-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$3" --profile size --target "$4"' _ "$NP" "$SR/numfmt" "$bin" "$I686"
    check "the $bin consumer builds (exit 0, no warning)" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-nf-$bin")" 0'
    SHOW="size -A <size-root>/numfmt/$I686/size/$bin"
    run "$W/size-nf-$bin" size -A "$SR/numfmt/$I686/size/$bin"
    SECT[nf-$bin]=$(total_of "$W/size-nf-$bin")
    check "the $bin figure was read (digits) and the binary is stripped" sub 'digits "${SECT[nf-$bin]:-x}" && same "$(unstripped_of "$W/size-nf-$bin")" 0'
  done
  SHOW="comm -23 <the numfmt consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs-nf" comm -23 <(pairs "$NP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the numfmt consumers use is at the repository's locked version (the one other pair is numfmt-size)" same "$(cat "$W/lock-pairs-nf")" '"numfmt-size" "0.0.0"'
  SHOW="<size-root>/numfmt/$I686/size/numfmt 45000 'dddd, mmmm d, yyyy'"
  run "$W/nf-run" "$SR/numfmt/$I686/size/numfmt" 45000 'dddd, mmmm d, yyyy'
  check "the i686 numfmt consumer runs: exit 0, the date 2023-3-15 and the text Wednesday, March 15, 2023" same "$RC:$(tr '\n' '|' <"$W/nf-run")" "0:2023-3-15|Wednesday, March 15, 2023|"
  if digits "${SECT[nf-dates]:-x}" && digits "${SECT[nf-numfmt]:-x}"; then
    note "numfmt over a build with dates alone (information; part 4 P3's record: $NUMFMT_WAS): numfmt consumer ${SECT[nf-numfmt]} - dates consumer ${SECT[nf-dates]} = $(( SECT[nf-numfmt] - SECT[nf-dates] )); difference $(( SECT[nf-numfmt] - SECT[nf-dates] - NUMFMT_WAS ))"
  else
    note "numfmt over a build with dates alone (information): not read"
  fi
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    sub 'same "$(tools_missing git emend-no-such-tool-m11p5p1)" emend-no-such-tool-m11p5p1 && not tools_missing emend-no-such-tool-m11p5p1 >/dev/null'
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
  note "M11 part 5 P1 run log (specs/0065-calc-recalculation.md, \"The survey for part 5 (P1)\"; planning's ruling A)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <size-root> stands for <run>/size-target, the size builds' directories"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p5-p1, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p5-p1-run.sh $MODE $AT_ARG"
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
  outputs
  graph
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
