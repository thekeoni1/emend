#!/usr/bin/env bash
# Milestone 11 part 4 P2 (specs/0064-calc-functions-second-set.md, "Text
# and the rest (P2)", planning's rulings E and F): part 4 P1's driver
# f5feb414 (the record records/logs/m11p4-p1) with its constants changed
# and its head comment corrected (ruling F 11, ruling E 2): the five commits
# (the doc commit, the commit of rulings E 1 and D 3, emend's feature
# numfmt, the date text read as a number of ruling F 7, and the nine
# functions), the gate, the tests of the lexer, the repair, autofit and
# numfmt, emend-calc (per module), calc-survey and ref-survey on both
# targets, the parser's corpus proof against records/logs/m11p1-p2/proof.txt,
# the comparison against records/logs/m11p3-p4/compare.txt (ruling F 9: the
# lines of the three new classes' keys removed, exactly 24, each 0, and the
# rest the same bytes; a difference in the rest is printed, ids, keys and
# counts alone, and is a FINDING as well as a failed check), the core's
# budget, the section bytes of the parser, of the evaluator and of
# emend-calc over emend with refs alone, and numfmt over a build with dates
# alone (ruling F 10), for information. Every hash below was pasted from a
# command.
#
# The points of specs/0063 ruling W 6 that apply to a phase driver: the
# home-path check reads the whole log once it is written, its last lines
# included, and its count is the log's last line; this comment names both
# places the run checks for a home path (the commit messages are checked
# for ASCII and their trailers; the log for the home directory followed by
# /); the repair tests run once (the lexer's set skips refs::repair::).
#
# For dry2 (planning's ruling G): the driver of the first dry run with its
# two size labels corrected (part 4 P1's figures), and the chain taking the
# two commits of ruling G on top of the nine functions' commit: G 1 (the
# renderer rounds a scaled number to 15 digits first; crates/emend's
# numfmt/format.rs alone, autofit's and numfmt's tests 40, numfmt's 13)
# and G 2 to 4 (TEXT's date guard as the renderer reads a code; text.rs and
# its tests alone).
#
# For dry3 (planning's ruling H): dry2's driver with the numfmt check's
# label corrected (13 tests), and the chain taking the commit of ruling H
# on top of G 2 to 4: TEXT's date guard refuses when the serial itself or
# the serial to the second is past a line (H 1), and a number code with a
# comma after the decimal point is refused (H 2); text.rs and its tests
# alone; emend-calc's tests 159, text's 13.
#
# Usage: RUN_DIR=<dir> bash m11p4-p2-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/proof.txt (the parser's proof) and
# RUN_DIR/compare.txt (the comparison).
# RUN_DIR must not exist and must be under the phase directory. <code
# commit> must be HEAD and the tree clean, and must be the commit of ruling
# H, whose parent is the commit of ruling G 2 to 4, whose parent is the commit of ruling G 1, whose parent is the
# commit of the nine functions, whose parent is the commit of ruling F 7, whose parent is
# the numfmt commit, whose parent is the commit of rulings E 1 and D 3,
# whose parent is the doc commit, whose parent is part 4 P1's record
# 9813bee (the range begins there; the base is 30b779d).
# Builds go into RUN_DIR/target and RUN_DIR/size-target, removed last; the
# size consumers' packages are written into RUN_DIR/calc-size and
# RUN_DIR/numfmt-size. The script changes no file of the repository.
#
# The corpus is read by the proof and the comparison alone. This script
# counts the corpus directory's files with find | wc -l and never prints a
# file name. The proof's and the comparison's outputs go to files; the log
# prints their sha256, the proof's total and summary lines, the
# comparison's summary lines, the lines it removes (ids, keys and counts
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

USAGE="usage: RUN_DIR=<dir> bash m11p4-p2-run.sh run <code commit>"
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
readonly PHASE=$HOME/.cache/emend-build/m11p4-p2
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
mkdir -p "$W" "$BINS" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main, part 3's close-out doc commit); part 4 P1's
# record, the doc commit's parent; the doc commit and its two files with the
# brief's sha256; the commit of rulings E 1 and D 3 (the dates tests alone);
# the numfmt commit (crates/emend alone); the commit of ruling F 7
# (crates/emend-calc alone); the commit of the nine functions is the code
# commit.
readonly BASE=30b779df727e1024610d58c0d280cfe245ab2368
readonly PREV=9813bee8a1b2eeb2d97b9d58349dc6453c07eb00
readonly DOC_FULL=cef84108fda26376c319871919aea0b9e5e8ac78
readonly OWED_FULL=4a1a75811c34f0c5edb561262880bd06c1f5778d
readonly NUMFMT_FULL=7868301765b06452bc526822e26cb87cb8b6b164
readonly F7_FULL=371623cdf54a14b67843661fb5935f123232f137
readonly NINE_FULL=58cbe2b129d39b1f97691753b84e3a9962987e1b
readonly G1_FULL=d476e49b093e050525310ec71f05b55d262e4bf2
readonly G1_FILES="crates/emend/src/numfmt/format.rs "
readonly G24_FILES="crates/emend-calc/src/eval/text.rs crates/emend-calc/src/eval/text/tests.rs "
readonly G24_FULL=3bfccd6ef75a9315dfe495147bb47a60f7b77f04
readonly H_FILES="crates/emend-calc/src/eval/text.rs crates/emend-calc/src/eval/text/tests.rs "
readonly DOC_FILES="ROADMAP.md specs/0064-calc-functions-second-set.md "
readonly DOC_SHAS="babbf56dd004081fa5315a6bf6326da9bb42c59396a65401bb7cc2ebd121b6c4 eb6f57bcc8d01f004a8e0fe50173f98a0f44c7db0bb61f107ef309486e213b2d "
readonly OWED_FILES="crates/emend-calc/src/eval/dates/tests.rs "
readonly NUMFMT_FILES="crates/emend/Cargo.toml crates/emend/src/autofit.rs crates/emend/src/autofit/format.rs crates/emend/src/lib.rs crates/emend/src/numfmt.rs crates/emend/src/numfmt/format.rs "
readonly F7_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/dates.rs crates/emend-calc/src/eval/dates/tests.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/lookup.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/value.rs "
readonly NINE_FILES="crates/emend-calc/Cargo.toml crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/dates/tests.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs crates/emend-calc/src/eval/numeric.rs crates/emend-calc/src/eval/numeric/tests.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/eval/text.rs crates/emend-calc/src/eval/text/tests.rs tools/calc-survey/src/compare/tests.rs "
readonly WANT_KEYS="function name table array area range_operator union_operator intersection_operator cell_refused argument_count unbounded_area array_argument today_not_given date_text_not_read format_code_not_read "
# The three classes of part 4 (rulings B 1, C 2 and F 4): their keys' lines
# are what the comparison may add to part 3's output, each 0 (ruling F 9).
readonly NEW_KEYS_RE='refused[.](today_not_given|date_text_not_read|format_code_not_read)$'
readonly NEW_LINES_WANT=24
readonly P2_PROOF=records/logs/m11p1-p2/proof.txt
readonly P4_COMPARE=records/logs/m11p3-p4/compare.txt
readonly P4_COMPARE_SHA=8a0c05ba1277d931ec0d8cacd3f57673e6ec195a9e788991bb684bf62c8f61b4
readonly PARSER_WAS=24052
readonly EVAL_WAS=137858
readonly CALC_OVER_REFS_WAS=161910
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly LEXER_TESTS=27
readonly REPAIR_TESTS=31
readonly AUTOFIT_TESTS=40
readonly AUTOFIT_MOD=27
readonly NUMFMT_MOD=13
readonly CALC_TESTS=159
readonly CALC_PARSER=17
readonly CALC_EVAL=35
readonly CALC_AGGREGATE=14
readonly CALC_AREA=7
readonly CALC_CRITERIA=8
readonly CALC_DATES=27
readonly CALC_FUNCTIONS=15
readonly CALC_LOOKUP=9
readonly CALC_NUMERIC=4
readonly CALC_TEXT=13
readonly CALC_VALUE=10
readonly TOOL_TESTS=66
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
  OWED=$OWED_FULL
  NUMFMT=$NUMFMT_FULL
  F7=$F7_FULL
  NINE=$NINE_FULL
  G1=$G1_FULL
  G24=$G24_FULL
  run "$W/log" git log -6 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${G24:0:7} (the commit of ruling G 2 to 4)" same "$(git rev-parse "$CODE^1")" "$G24"
  check "the commit of ruling G 2 to 4's parent is ${G1:0:7} (the commit of ruling G 1)" same "$(git rev-parse "$G24^1")" "$G1"
  check "the commit of ruling G 1's parent is ${NINE:0:7} (the commit of the nine functions)" same "$(git rev-parse "$G1^1")" "$NINE"
  check "the nine functions' commit's parent is ${F7:0:7} (the commit of ruling F 7)" same "$(git rev-parse "$NINE^1")" "$F7"
  check "the commit of ruling F 7's parent is ${NUMFMT:0:7} (the numfmt commit)" same "$(git rev-parse "$F7^1")" "$NUMFMT"
  check "the numfmt commit's parent is ${OWED:0:7} (the commit of rulings E 1 and D 3)" same "$(git rev-parse "$NUMFMT^1")" "$OWED"
  check "the commit of rulings E 1 and D 3's parent is ${DOC:0:7} (the doc commit)" same "$(git rev-parse "$OWED^1")" "$DOC"
  check "the doc commit's parent is ${PREV:0:7} (part 4 P1's record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  SHOW="git rev-list --count $BASE..$PREV"
  run "$W/base-count" git rev-list --count "$BASE..$PREV"
  check "${BASE:0:7} (main, pushed) is an ancestor of ${PREV:0:7}, 7 commits before it (ruling F 11: base 30b779d, range from 9813bee)" sub 'git merge-base --is-ancestor "$BASE" "$PREV" && same "$(cat "$W/base-count")" 7'
  check "each message is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line (ruling P 1)" sub '
    for c in "$CODE" "$G24" "$G1" "$NINE" "$F7" "$NUMFMT" "$OWED" "$DOC"; do
      message_ok "$(git log -1 --format=%B "$c")" || exit 1
    done'
  accept "a planted message with a body line that begins \"word: \" passes" message_ok "$(printf "Subject\n\nA body that wraps so a line\noutcome: begins with a word.\n\n%s\n" "$COAUTH")"
  accept "a planted message with two trailers in its last paragraph fails" not message_ok "$(printf "Subject\n\nBody.\n\nReviewed-by: someone\n%s\n" "$COAUTH")"
  accept "a planted message with a Claude-Session line fails" not message_ok "$(printf "Subject\n\nBody.\nClaude-Session: x\n\n%s\n" "$COAUTH")"
  accept "a failing check in a subshell counts one no and leaves the script running" not sub 'exit 1'
  SHOW="git diff --no-renames --name-only $PREV $DOC"
  run "$W/doc-names" git diff --no-renames --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0064 alone (ruling F 1)" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's two files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  check "the doc commit's message names each file with its sha256 (rule GN)" sub '
    m=$(git log -1 --format=%B "$DOC"); i=0
    for f in $DOC_FILES; do i=$((i + 1)); h=$(echo $DOC_SHAS | cut -d" " -f$i)
      printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
  SHOW="git diff --no-renames --name-only $DOC $OWED"
  run "$W/owed-names" git diff --no-renames --name-only "$DOC" "$OWED"
  check "the commit of rulings E 1 and D 3 names the dates tests alone (ruling F 2)" same "$(names "$W/owed-names")" "$OWED_FILES"
  check "the commit of rulings E 1 and D 3 names both rulings" sub 'm=$(git log -1 --format=%B "$OWED"); printf "%s\n" "$m" | grep -q -F "E 1" && printf "%s\n" "$m" | grep -q -F "D 3"'
  SHOW="git show $OWED:crates/emend-calc/src/eval/dates/tests.rs | grep -c -E 'fn (datevalue_refuses_a_text_excel_may_read_as_a_date|datevalue_refuses_an_order_the_region_decides|edate_reads_a_boolean_as_a_number|eomonth_reads_a_boolean_as_a_number|networkdays_reads_a_boolean_start_or_end_as_a_number)\('"
  check "the refusal test is renamed (D 3) and the three boolean tests are there (E 1): the new name and the three, not the old name" sub '
    t=$(git show "$OWED:crates/emend-calc/src/eval/dates/tests.rs")
    for f in datevalue_refuses_a_text_excel_may_read_as_a_date edate_reads_a_boolean_as_a_number eomonth_reads_a_boolean_as_a_number networkdays_reads_a_boolean_start_or_end_as_a_number; do
      [ "$(printf "%s\n" "$t" | grep -c -E "^fn $f\(")" = 1 ] || exit 1; done
    [ "$(printf "%s\n" "$t" | grep -c -F datevalue_refuses_an_order_the_region_decides)" = 0 ] || exit 1
    [ "$(printf "%s\n" "$t" | grep -c -F "The same date twice counts once")" = 0 ]'
  SHOW="git diff --no-renames --name-only $OWED $NUMFMT"
  run "$W/numfmt-names" git diff --no-renames --name-only "$OWED" "$NUMFMT"
  check "the numfmt commit names emend's manifest, autofit.rs, the renderer's old and new paths, lib.rs and numfmt.rs alone (crates/emend alone; ruling F 3)" same "$(names "$W/numfmt-names")" "$NUMFMT_FILES"
  SHOW="git rev-parse $OWED:crates/emend/src/autofit/format.rs $NUMFMT:crates/emend/src/numfmt/format.rs"
  run "$W/renderer-blobs" git rev-parse "$OWED:crates/emend/src/autofit/format.rs" "$NUMFMT:crates/emend/src/numfmt/format.rs"
  check "the renderer's file is moved, not rewritten: the same blob at its old and new paths" sub '[ "$(wc -l <"$W/renderer-blobs" | tr -d " ")" = 2 ] && [ "$(sort -u "$W/renderer-blobs" | wc -l | tr -d " ")" = 1 ]'
  check "the numfmt commit removes the renderer's old path" sub '! git cat-file -e "$NUMFMT:crates/emend/src/autofit/format.rs" 2>/dev/null'
  SHOW="git diff $OWED $NUMFMT -- crates/emend/src/autofit.rs | grep -E '^[-+][^-+]'"
  run "$W/autofit-lines" bash -c 'git diff "$1" "$2" -- crates/emend/src/autofit.rs | grep -E "^[-+][^-+]"' _ "$OWED" "$NUMFMT"
  check "autofit.rs changes in one line alone, the module's path (mod format; out, use crate::numfmt::format; in)" same "$(tr '\n' '|' <"$W/autofit-lines")" "-mod format;|+use crate::numfmt::format;|"
  SHOW="git show $NUMFMT:crates/emend/Cargo.toml | grep -E '^(dates|numfmt|autofit) *='"
  run "$W/emend-features" bash -c 'git show "$1:crates/emend/Cargo.toml" | grep -E "^(dates|numfmt|autofit) *="' _ "$NUMFMT"
  check "emend's features: dates = [], numfmt turns on dates, autofit turns on numfmt (ruling F 3)" same "$(tr '\n' '|' <"$W/emend-features")" 'dates = []|numfmt = ["dates"]|autofit = ["dates", "read", "numfmt"]|'
  check "emend's default features are none (numfmt is off by default)" same "$(git show "$NUMFMT:crates/emend/Cargo.toml" | grep -c -E '^default *=')" 0
  SHOW="git show $NUMFMT:crates/emend/src/numfmt.rs | grep -E '^pub fn '"
  run "$W/numfmt-pub" bash -c 'git show "$1:crates/emend/src/numfmt.rs" | grep -E "^pub (fn|mod|struct|enum|const|use) "' _ "$NUMFMT"
  check "numfmt.rs makes one item public, the function render(code, value, epoch)" same "$(tr '\n' '|' <"$W/numfmt-pub")" "pub fn render(code: &str, value: f64, epoch: Epoch) -> Option<String> {|"
  check "the numfmt commit's message names ruling F 3" sub 'git log -1 --format=%B "$NUMFMT" | grep -q -F "ruling F 3"'
  SHOW="git diff --no-renames --name-only $NUMFMT $F7"
  run "$W/f7-names" git diff --no-renames --name-only "$NUMFMT" "$F7"
  check "the commit of ruling F 7 names eval.rs, its aggregate, dates, functions and lookup modules, the dates and eval tests and value.rs alone (crates/emend-calc alone)" same "$(names "$W/f7-names")" "$F7_FILES"
  check "the commit of ruling F 7's message names ruling F 7" sub 'git log -1 --format=%B "$F7" | grep -q -F "ruling F 7"'
  SHOW="git diff --no-renames --name-only $F7 $NINE"
  run "$W/nine-names" git diff --no-renames --name-only "$F7" "$NINE"
  check "the commit of the nine functions names emend-calc's manifest, eval.rs, the functions module, the new text and numeric modules, their tests and the tool's compare tests alone" same "$(names "$W/nine-names")" "$NINE_FILES"
  SHOW="git diff $F7 $NINE -- tools/calc-survey | grep -E '^[-+][^-+]'"
  run "$W/nine-tool-lines" bash -c 'git diff "$1" "$2" -- tools/calc-survey | grep -E "^[-+][^-+]"' _ "$F7" "$NINE"
  check "the commit of the nine functions changes the tool's tests in the one test of a refused call of the 52 alone (3 lines out, 5 in)" same "$(grep -c -E '^-' "$W/nine-tool-lines"):$(grep -c -E '^\+' "$W/nine-tool-lines")" "3:5"
  check "the commit of the nine functions' message names ruling F" sub 'git log -1 --format=%B "$NINE" | grep -q -F "ruling F"'
  SHOW="git diff --no-renames --name-only $NINE $G1"
  run "$W/g1-names" git diff --no-renames --name-only "$NINE" "$G1"
  check "the commit of ruling G 1 names the renderer's file alone (crates/emend alone)" same "$(names "$W/g1-names")" "$G1_FILES"
  check "the commit of ruling G 1's message names ruling G 1" sub 'git log -1 --format=%B "$G1" | grep -q -F "ruling G 1"'
  SHOW="git diff --no-renames --name-only $G1 $G24"
  run "$W/g24-names" git diff --no-renames --name-only "$G1" "$G24"
  check "the commit of ruling G 2 to 4 names text.rs and its tests alone" same "$(names "$W/g24-names")" "$G24_FILES"
  check "the commit of ruling G 2 to 4's message names ruling G 2 to 4" sub 'git log -1 --format=%B "$G24" | grep -q -F "ruling G 2 to 4"'
  SHOW="git diff --no-renames --name-only $G24 $CODE"
  run "$W/h-names" git diff --no-renames --name-only "$G24" "$CODE"
  check "the commit of ruling H names text.rs and its tests alone" same "$(names "$W/h-names")" "$H_FILES"
  check "the commit of ruling H's message names ruling H" sub 'git log -1 --format=%B "$CODE" | grep -q -F "ruling H"'
  SHOW="git show $CODE:crates/emend-calc/Cargo.toml | sed -n '/^\\[dependencies\\]/,\$p'"
  run "$W/calc-deps" bash -c 'git show "$1:crates/emend-calc/Cargo.toml" | sed -n "/^\[dependencies\]/,\$p"' _ "$CODE"
  check "emend-calc depends on emend with refs, dates and numfmt alone, and on nothing else (rulings A 2 and F 3)" same "$(grep -v -E '^(#|$)' "$W/calc-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../emend", features = ["refs", "dates", "numfmt"] }|'
  SHOW="git diff --no-renames --name-only $BASE $CODE -- crates/emend"
  run "$W/core-names" git diff --no-renames --name-only "$BASE" "$CODE" -- crates/emend
  check "the files of crates/emend changed in the range are the numfmt commit's alone" same "$(names "$W/core-names")" "$NUMFMT_FILES"
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc
  check "the one mention of unsafe in emend-calc is lib.rs's #![forbid(unsafe_code)]" sub '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -E "^[0-9a-f]+:crates/emend-calc/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$" "$W/unsafe"'
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend/src/numfmt.rs crates/emend/src/numfmt"
  run "$W/unsafe-numfmt" git grep -n -E 'unsafe' "$CODE" -- crates/emend/src/numfmt.rs crates/emend/src/numfmt
  check "numfmt's files mention unsafe nowhere" same "$(wc -c <"$W/unsafe-numfmt" | tr -d ' ')" 0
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
  for m in functions area aggregate criteria lookup dates text numeric; do
    git show "$CODE:crates/emend-calc/src/eval/$m.rs" >"$W/$m.rs"
    calls_seen="$calls_seen$(calls "$W/$m.rs"); "
  done
  note "calls in the code lines of functions.rs, area.rs, aggregate.rs, criteria.rs, lookup.rs, dates.rs, text.rs and numeric.rs (eval_one, evaluate): $calls_seen"
  check "functions.rs, area.rs, aggregate.rs, criteria.rs, lookup.rs, dates.rs, text.rs and numeric.rs call neither eval_one nor evaluate" same "$calls_seen" "0 0; 0 0; 0 0; 0 0; 0 0; 0 0; 0 0; 0 0; "
  SHOW="git grep -c -E 'fn text_to_date\(' $CODE -- crates/emend-calc"
  check "the text-to-date reader is one function, dates.rs's text_to_date (ruling A 4)" same "$(git grep -c -E 'fn text_to_date\(' "$CODE" -- crates/emend-calc | tr '\n' ' ')" "$CODE:crates/emend-calc/src/eval/dates.rs:1 "
  SHOW="git grep -n -E 'text_to_date\(' $CODE -- crates/emend-calc/src ':!*tests.rs'"
  run "$W/date-readers" git grep -n -E 'text_to_date\(' "$CODE" -- crates/emend-calc/src ':!*tests.rs'
  note "the code lines that call text_to_date: $(grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' "$W/date-readers" | grep -v -E 'fn text_to_date\(' | cut -d: -f2 | sort | uniq -c | tr -s ' ' | tr '\n' ';')"
  check "text_to_date is called from eval.rs's number reader and DATEVALUE alone (ruling F 7: one reader for the coercion)" same "$(grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' "$W/date-readers" | grep -v -E 'fn text_to_date\(' | cut -d: -f2 | sort | tr '\n' ' ')" "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/dates.rs "
  SHOW="git grep -c -F 'emend::numfmt::render(' $CODE -- crates/emend-calc"
  check "TEXT uses emend's renderer: text.rs calls emend::numfmt::render, and no other file of emend-calc does" same "$(git grep -c -F 'emend::numfmt::render(' "$CODE" -- crates/emend-calc | tr '\n' ' ')" "$CODE:crates/emend-calc/src/eval/text.rs:2 "
  # The refusal keys (ruling H 7): the arms of Class::key in eval.rs; one
  # list (ruling L 3), the three of part 4 last (rulings B 1, C 2, F 4).
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -E '^ *Class::[A-Za-z]+ => \"[a-z_]+\",\$'"
  run "$W/keys" bash -c 'git show "$1:crates/emend-calc/src/eval.rs" | grep -E "^ *Class::[A-Za-z]+ => \"[a-z_]+\",\$"' _ "$CODE"
  note "the refusal keys: $(sed -E 's/.*=> "([a-z_]+)",$/\1/' "$W/keys" | tr '\n' ' ')"
  check "the refusal keys are part 2's and part 3's twelve, then today_not_given, date_text_not_read and format_code_not_read (rulings B 1, C 2 and F 4)" same "$(sed -E 's/.*=> "([a-z_]+)",$/\1/' "$W/keys" | tr '\n' ' ')" "$WANT_KEYS"
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -c -E 'pub const (ALL|EVERY):'"
  run "$W/lists" bash -c 'git show "$1:crates/emend-calc/src/eval.rs" | grep -E "pub const (ALL|EVERY):"' _ "$CODE"
  check "the refusal classes are one list, Class::ALL of fifteen (ruling F 4)" same "$(tr -d ' ' <"$W/lists")" "pubconstALL:[Class;15]=["
  SHOW="git show $CODE:crates/emend-calc/src/eval/functions.rs | grep -E 'pub const FUNCTIONS:'"
  check "the function table holds 52 entries" same "$(git show "$CODE:crates/emend-calc/src/eval/functions.rs" | grep -E 'pub const FUNCTIONS:' | tr -d ' ')" "pubconstFUNCTIONS:[(&str,Function,usize,usize);52]=["
  grep -v -x -F crates/emend/src/autofit/format.rs "$W/numfmt-names" >"$W/numfmt-present"
  check "no U+2014 and no non-ASCII byte in the code commits' files, but the renderer's file, which moved unchanged" sub 'for f in $(cat "$W/owed-names" "$W/numfmt-present" "$W/f7-names" "$W/nine-names" "$W/g24-names" "$W/h-names" | grep -v -x -F crates/emend/src/numfmt/format.rs); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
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
  # The per-module count, read through $mod, $want and $TF (ruling H (a)).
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
  for t in eval::tests::each_refusal_class eval::tests::calls_nest_without_the_machine_stack eval::tests::a_merged_range_gives_its_top_left_cell_where_one_value_is_needed eval::tests::a_merged_range_less_its_top_row_is_one_row eval::tests::a_merged_range_less_its_left_column_is_one_column eval::dates::tests::date_counts_from_the_first_of_the_month eval::dates::tests::date_rolls_months_over_into_years eval::dates::tests::date_adds_1900_to_a_year_below_1900 eval::dates::tests::date_outside_the_serials_is_num eval::dates::tests::date_truncates_its_arguments_toward_zero eval::dates::tests::the_days_around_29_february_1900 eval::dates::tests::day_month_and_year eval::dates::tests::a_serial_argument_is_read_as_arithmetic_reads_it eval::dates::tests::weekday_return_types eval::dates::tests::edate_keeps_the_day_or_the_month_end eval::dates::tests::eomonth_gives_the_last_day eval::dates::tests::edate_and_eomonth_in_february_1900 eval::dates::tests::networkdays_counts_monday_to_friday eval::dates::tests::networkdays_takes_holidays_as_an_area_or_a_value eval::dates::tests::today_is_the_callers_date_or_refused eval::dates::tests::the_1904_system eval::dates::tests::datevalue_reads_the_forms_that_mean_one_date eval::dates::tests::datevalue_refuses_a_text_excel_may_read_as_a_date eval::dates::tests::datevalue_gives_value_for_anything_else eval::dates::tests::argument_counts eval::dates::tests::the_new_classes_are_in_the_one_list eval::dates::tests::the_date_functions_run_on_a_small_stack eval::tests::implicit_intersection_on_a_column_takes_the_own_row eval::tests::implicit_intersection_on_a_row_takes_the_own_column eval::area::tests::the_extent_at_each_side_of_the_cells_in_use eval::functions::tests::round_half_away_from_zero_at_fifteen_digits eval::functions::tests::the_functions_are_found_in_any_case_with_their_limits eval::functions::tests::and_over_areas_skips_texts_and_empty_cells eval::aggregate::tests::an_area_gives_only_its_numbers_and_a_written_value_is_coerced eval::aggregate::tests::large_at_each_side_of_its_limits eval::aggregate::tests::rank_ties_order_and_a_number_not_in_the_list eval::aggregate::tests::subtotal_function_numbers_at_each_side_of_the_sets eval::aggregate::tests::sumproduct_shapes_texts_and_errors eval::aggregate::tests::every_argument_count_at_each_side_of_its_limits eval::aggregate::tests::an_unbounded_area_at_each_side_of_the_stated_number eval::aggregate::tests::an_argument_read_as_an_array_is_a_reference_or_a_literal eval::criteria::tests::a_number_criterion_at_below_and_above_its_value eval::criteria::tests::wildcards eval::criteria::tests::the_empty_criteria eval::criteria::tests::cells_past_those_in_use_are_empty_and_counted_when_they_match eval::criteria::tests::sumifs_and_countifs_pairs_and_shapes eval::aggregate::tests::subtotal_skips_the_cells_the_caller_says_hold_one eval::aggregate::tests::subtotal_skips_filtered_rows_and_with_101_to_111_rows_hidden_by_hand eval::lookup::tests::index_picks_a_cell_a_row_or_a_column eval::lookup::tests::match_exact_and_its_wildcards eval::lookup::tests::match_approximate_at_each_side_of_the_values eval::lookup::tests::the_binary_search_follows_its_documented_steps eval::lookup::tests::vlookup_and_its_column_limits eval::lookup::tests::row_column_and_rows eval::lookup::tests::offset_moves_and_sizes_at_each_side_of_the_sheet eval::lookup::tests::the_array_places_of_the_lookup_functions eval::lookup::tests::whole_columns_are_searched_over_the_cells_in_use parser::tests::each_refusal_class eval::dates::tests::edate_reads_a_boolean_as_a_number eval::dates::tests::eomonth_reads_a_boolean_as_a_number eval::dates::tests::networkdays_reads_a_boolean_start_or_end_as_a_number eval::tests::coercion_of_text_in_arithmetic eval::tests::a_date_text_in_arithmetic_is_its_serial_or_refused eval::text::tests::left_counts_utf16_code_units eval::text::tests::len_counts_utf16_code_units eval::text::tests::lower_and_upper_use_unicode_case_mapping eval::text::tests::trim_takes_the_space_character_alone eval::text::tests::value_reads_a_number_first_and_a_date_second eval::text::tests::an_error_is_the_result_the_first_arguments_first eval::text::tests::text_writes_a_number_by_the_renderers_codes eval::text::tests::text_writes_a_date_or_a_time eval::text::tests::text_of_a_text_a_boolean_and_an_empty_value eval::text::tests::text_refuses_each_place_the_renderer_is_not_excels_text eval::text::tests::text_refuses_a_serial_whose_date_is_not_excels eval::text::tests::text_refuses_more_than_15_significant_digits eval::numeric::tests::pmt_pays_present_down_to_future eval::numeric::tests::pmt_reads_its_arguments_as_arithmetic_does eval::numeric::tests::slope_reads_pairs eval::numeric::tests::slope_takes_both_arguments_as_arrays; do
    check "the emend-calc test $t passed on both targets" sub 'grep -q -x "test $t ... ok" "$W/test-emend-calc-host" && grep -q -x "test $t ... ok" "$W/test-emend-calc-$I686"'
  done
  for t in compare::tests::a_today_cell_is_a_formula_whose_whole_text_is_today compare::tests::todays_date_is_the_number_every_today_cell_holds compare::tests::the_caller_gives_the_date_system_and_today compare::tests::a_refused_call_is_named_only_when_it_is_one_of_the_52; do
    check "the calc-survey test $t passed on both targets" sub 'grep -q -x "test $t ... ok" "$W/test-calc-survey-host" && grep -q -x "test $t ... ok" "$W/test-calc-survey-$I686"'
  done
  check "the lexer's set ran no repair test on either target (the repair tests run once)" same "$(grep -c -E '^test refs::repair::' "$W/test-lexer-host"):$(grep -c -E '^test refs::repair::' "$W/test-lexer-$I686")" "0:0"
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

# comparison: calc-survey --compare against part 3 P4's record (ruling B 2).
# The 52 listed functions of the corpus (byfunction's FIRST_SET and
# PART_4): a key may hold one of them, upper case (ruling L 4).
readonly FN52="IF|IFERROR|AND|NOT|TRUE|FALSE|NA|ISNUMBER|CHOOSE|ABS|MOD|ROUND|SUM|AVERAGE|MIN|MAX|COUNTA|LARGE|RANK|SUBTOTAL|SUMPRODUCT|SUMIF|SUMIFS|COUNTIF|COUNTIFS|AVERAGEIF|INDEX|MATCH|VLOOKUP|ROW|ROWS|COLUMN|OFFSET|DATE|DATEVALUE|DAY|EDATE|EOMONTH|MONTH|NETWORKDAYS|TODAY|WEEKDAY|YEAR|LEFT|LEN|LOWER|TEXT|TRIM|UPPER|VALUE|PMT|SLOPE"
readonly CMP_KEY_RE4="^(${CMP_KEY_RE:1:-1}|first[.]fn[.](${FN52})[.](read|differ|refused)|(first[.])?refused_function[.](${FN52}|other)|diag[.]first[.]d[.](${FN52})([+](${FN52}))*([.][a-z0-9_-]+)+)\$"
# without_new <file>: the comparison's lines but those whose key is one of
# the three new classes' (ruling F 9). new_lines <file>: those lines alone.
without_new() { awk -F'\t' -v re="$NEW_KEYS_RE" '$2 !~ re' "$1"; }
new_lines() { awk -F'\t' -v re="$NEW_KEYS_RE" '$2 ~ re' "$1"; }
# new_ok <file>: the count of the new classes' lines, then the count of
# them that do not hold 0.
new_ok() { new_lines "$1" | awk -F'\t' '{ n++ } $3 != "0" { b++ } END { print n + 0 ":" b + 0 }'; }

comparison() {
  note "## the comparison: part 3 P4's output with the three new classes' lines, each 0 (ruling F 9)"
  echo "\$ <target-root>/release/calc-survey --compare <corpus> (stdout to <run>/compare.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --compare "$CORPUS" >"$CMPOUT" 2>"$W/compare.err"
  local rc=$?
  cat "$W/compare.err"
  note "comparison exit status: $rc; compare.txt: $(wc -l <"$CMPOUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$CMPOUT") by workbook id, $(grep -c '^total	' "$CMPOUT") total, $(grep -c '^summary	' "$CMPOUT") summary; sha256 $(sha256sum <"$CMPOUT" | cut -d' ' -f1)"
  check "the comparison exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/compare.err" | tr -d ' ')" "0:0"
  check "every line of compare.txt is an allowed line: an id, total or summary, a key (a listed function's name alone in upper case), a count (count of others 0)" same "$(allowed_bad "$CMPOUT" "$CMP_KEY_RE4")" 0
  check "the producer totals are 17, 17 and 5" same "$(total "$CMPOUT" producer.excel):$(total "$CMPOUT" producer.other):$(total "$CMPOUT" producer.absent)" "17:17:5"
  check "the workbooks are $WANT_BOOKS and the comparison is whole (both sets account for every cell)" same "$(summary "$CMPOUT" workbooks):$(summary "$CMPOUT" whole)" "$WANT_BOOKS:yes"
  note "the comparison's summary lines:"
  grep '^summary	' "$CMPOUT" | sed 's/^/#   /'
  check "part 3 P4's compare.txt is the one recorded (sha256 ${P4_COMPARE_SHA:0:8})" same "$(sha256sum <"$P4_COMPARE" | cut -d' ' -f1)" "$P4_COMPARE_SHA"
  note "the lines of the three new classes' keys (ids, keys and counts alone):"
  new_lines "$CMPOUT" | sed 's/^/#   /'
  note "of them, count and count not 0: $(new_ok "$CMPOUT")"
  check "the new classes' lines number exactly $NEW_LINES_WANT and each holds 0 (ruling F 9)" same "$(new_ok "$CMPOUT")" "$NEW_LINES_WANT:0"
  check "part 3 P4's compare.txt holds no line of the new classes' keys" same "$(new_ok "$P4_COMPARE")" "0:0"
  without_new "$CMPOUT" >"$W/compare-rest"
  SHOW="cmp $P4_COMPARE <the rest of <run>/compare.txt>"
  run "$W/compare-cmp" cmp "$P4_COMPARE" "$W/compare-rest"
  check "the rest of compare.txt is the same bytes as ${P4_COMPARE}'s (ruling F 9)" same "$RC" 0
  if [ "$RC" != 0 ]; then
    # Ruling F 9: a change to a part 2 or first-set cell is a FINDING to
    # report with ids and classes; compare.txt holds ids, keys and counts
    # alone.
    SHOW="diff $P4_COMPARE <the rest of <run>/compare.txt>"
    run "$W/compare-diff" diff "$P4_COMPARE" "$W/compare-rest"
    finding "the rest of compare.txt differs from part 3 P4's in $(grep -c -E '^[<>] ' "$W/compare-diff") lines (above, < part 3 P4's, > this run's); ruling F 9: reported, not fixed in the run"
  fi
  printf 'total\tcompare.read\t5\ntotal\trefused.today_not_given\t0\ntotal\tfirst.refused.date_text_not_read\t3\ntotal\tby.part2.excel.refused.today_not_given_x\t0\ntotal\tby.first.other.refused.format_code_not_read\t0\n' >"$RUN/ctl-new.txt"
  accept "of a planted output, the three lines of the new keys are taken and the one with a count other than 0 is counted (3:1), so the check fails on it" same "$(new_ok "$RUN/ctl-new.txt")" "3:1"
  accept "the rest of the planted output keeps the line of another key and the one that only begins with a new key (2 lines)" same "$(without_new "$RUN/ctl-new.txt" | wc -l | tr -d ' ')" 2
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

  note "## the parser's and the evaluator's section bytes, for information (gates nothing; specs/0063 ruling L 9; the brief's ruling A 9)"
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
    note "the evaluator's section bytes (information): eval consumer ${SECT[eval]} - parser consumer ${SECT[parser]} = $(( SECT[eval] - SECT[parser] )); part 4 P1's record: $EVAL_WAS; difference $(( SECT[eval] - SECT[parser] - EVAL_WAS ))"
    note "the parser and the evaluator together (information): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] ))"
    note "emend-calc over emend with refs alone (information, ruling L 9): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] )); part 4 P1's record: $CALC_OVER_REFS_WAS; difference $(( SECT[eval] - SECT[lexer] - CALC_OVER_REFS_WAS ))"
  else
    note "the section bytes (information): not read"
  fi

  note "## numfmt over a build with dates alone (ruling F 10, for information)"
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
    note "numfmt over a build with dates alone (information, ruling F 10): numfmt consumer ${SECT[nf-numfmt]} - dates consumer ${SECT[nf-dates]} = $(( SECT[nf-numfmt] - SECT[nf-dates] ))"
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
    sub 'same "$(tools_missing git emend-no-such-tool-m11p4p2)" emend-no-such-tool-m11p4p2 && not tools_missing emend-no-such-tool-m11p4p2 >/dev/null'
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
  note "M11 part 4 P2 run log (specs/0064-calc-functions-second-set.md, \"Text and the rest (P2)\"; planning's rulings E and F)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <size-root> stands for <run>/size-target, the size builds' directories"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p4-p2, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p4-p2-run.sh $MODE $AT_ARG"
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
