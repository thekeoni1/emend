#!/usr/bin/env bash
# Milestone 11 part 2 P1a (specs/0062-calc-values-and-operators.md, "The
# lexer fix (P1)", planning's rulings A and D; P1's driver d80f23b2 with its
# constants, file lists, test counts and named tests changed): the commits,
# the gate, the tests of the lexer, the repair, emend-calc, calc-survey and ref-survey on both
# targets, the proofs that nothing else moved (the reference survey against
# records/logs/m10p1-p2/survey.txt and against the same survey built at the
# doc commit, before the fix; the parser's corpus proof against
# records/logs/m11p1-p2/proof.txt), the core's budget and the cost of refs
# beside records/size-0060-2026-12-12-e629446.md.
#
# Usage: RUN_DIR=<dir> bash m11p2-p1a-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/survey.txt (the survey's stdout at the
# code commit), RUN_DIR/survey-base.txt (at the doc commit) and
# RUN_DIR/proof.txt (the parser's proof). RUN_DIR must not exist and must be
# under the phase directory. <code commit> must be HEAD and the tree clean;
# its parent is P1's record commit. The doc commit's tree is taken out with git
# archive into RUN_DIR/base (no worktree, no change to the repository's
# state) and its ref-survey is built there. Builds go into RUN_DIR/target,
# RUN_DIR/base-target and RUN_DIR/size-target, removed last. The script
# changes no file of the repository.
#
# The corpus is read by the survey and the proof alone. This script counts
# the corpus directory's files with find | wc -l and never prints a file
# name. The survey's and the proof's outputs go to files; the log prints
# their sha256, their total and summary lines, and the checks over them.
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
# run prints "# FINDING: ...". The roots <target-root>, <base-root>,
# <size-root>, <run>, <phase>, <repo>, <corpus> and <home> stand in for the
# paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m11p2-p1a-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm diff env bash cargo rustc rustup find df du rm tar size"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p2-p1a
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly BR=$RUN/base-target
readonly SR=$RUN/size-target
readonly W=$RUN/work
readonly BASE_TREE=$RUN/base
readonly SURVEY=$RUN/survey.txt
readonly SURVEY_BASE=$RUN/survey-base.txt
readonly OUT=$RUN/proof.txt
mkdir -p "$W" "$BASE_TREE" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main); the close-out record the doc commit
# follows; the doc commit's three files with the brief's sha256; P1's record
# commit, the code commit's parent; the code commit's two files.
readonly BASE=0228977a2b704ec1fe09031a3292fa88185e281d
readonly PREV=73c95522853bc59e253cd5b7b0e3183123f3fe4f
readonly DOC_FILES="ROADMAP.md specs/0061-calc-survey-and-parser.md specs/0062-calc-values-and-operators.md "
readonly DOC_SHAS="244f004d68126728b23f371ac9c0bec44c259402224e9705494d21d5c731e9aa bfee1652a0e78510087d7fc9e1343476454af07fb0540f183ee54e03b6cf8ef6 75f355b87b877445af5f37ec2097c17e7e94ff6911a0dd7771d3d339703cb45d "
readonly DOC_FULL=6cb72303b1512e8f752c522ae57c8451c28488a1
readonly P1REC=9c084c609f0e8964221aa988ddc78c65280757b8
readonly CODE_FILES="crates/emend/src/refs.rs crates/emend/src/refs/tests.rs "
readonly M10_SURVEY=records/logs/m10p1-p2/survey.txt
readonly P2_PROOF=records/logs/m11p1-p2/proof.txt
readonly SIZE_REC=records/size-0060-2026-12-12-e629446.md
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly REFS_TESTS=57
readonly REPAIR_TESTS=31
readonly CALC_TESTS=17
readonly TOOL_TESTS=33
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
commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOC=$DOC_FULL
  run "$W/log" git log -4 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${P1REC:0:7} (P1's record, local)" same "$(git rev-parse "$CODE^1")" "$P1REC"
  check "${DOC:0:7} (the doc commit) is an ancestor of the code commit" git merge-base --is-ancestor "$DOC" "$CODE"
  check "the doc commit's parent is ${PREV:0:7} (the close-out record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  check "the close-out record's parent is ${BASE:0:7} (main, pushed)" same "$(git rev-parse "$PREV^1")" "$BASE"
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$CODE" "$DOC"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  run "$W/doc-names" git diff --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md, specs/0061 and specs/0062 alone" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's three files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  check "the doc commit's message names each file with its sha256 (rule GN)" eval '
    m=$(git log -1 --format=%B "$DOC"); i=0
    for f in $DOC_FILES; do i=$((i + 1)); h=$(echo $DOC_SHAS | cut -d" " -f$i)
      printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
  SHOW="git diff --name-only $P1REC $CODE"
  run "$W/code-names" git diff --name-only "$P1REC" "$CODE"
  check "the code commit names refs.rs and its tests alone (ruling D 3)" same "$(names "$W/code-names")" "$CODE_FILES"
  SHOW="git diff --name-only $BASE $DOC -- crates tools Cargo.toml Cargo.lock"
  run "$W/src-before" git diff --name-only "$BASE" "$DOC" -- crates tools Cargo.toml Cargo.lock
  check "no source, manifest or lock changed between ${BASE:0:7} and the doc commit (no name)" same "$RC:$(wc -c <"$W/src-before" | tr -d ' ')" "0:0"
  SHOW="git diff --stat $DOC $CODE -- CHANGELOG.md"
  run "$W/cl-stat" git diff --stat "$DOC" "$CODE" -- CHANGELOG.md
  SHOW="git diff -U0 $DOC $CODE -- CHANGELOG.md"
  run "$W/cl-diff" git diff -U0 "$DOC" "$CODE" -- CHANGELOG.md
  check "the CHANGELOG gains lines only (none removed), with one new bullet" eval '
    [ "$(grep -c -E "^-[^-]" "$W/cl-diff")" = 0 ] && [ "$(grep -c -E "^\+- " "$W/cl-diff")" = 1 ]'
  check "the new bullet is under Unreleased: the first release heading follows the hunk" eval '
    [ "$(git show "$CODE:CHANGELOG.md" | grep -n -m1 -F "refs\`: an error value" | cut -d: -f1)" -lt "$(git show "$CODE:CHANGELOG.md" | grep -n -m1 -E "^## [0-9]" | cut -d: -f1)" ] &&
    [ "$(git show "$CODE:CHANGELOG.md" | grep -n -m1 -E "^## Unreleased$" | cut -d: -f1)" = 3 ]'
  SHOW="git diff --name-only $BASE $CODE -- crates/emend/src/refs/repair.rs crates/emend/src/refs/repair crates/emend/src/shift.rs"
  run "$W/repair-names" git diff --name-only "$BASE" "$CODE" -- crates/emend/src/refs/repair.rs crates/emend/src/refs/repair crates/emend/src/shift.rs
  check "the repair's sources and tests are unchanged since ${BASE:0:7} (no name)" same "$RC:$(wc -c <"$W/repair-names" | tr -d ' ')" "0:0"
  SHOW="git diff $DOC $CODE -- crates/emend-calc/src/parser.rs | grep -E '^[-+][^-+]'"
  run "$W/parser-diff" bash -c 'git diff "$1" "$2" -- crates/emend-calc/src/parser.rs | grep -E "^[-+][^-+]"' _ "$DOC" "$CODE"
  check "every changed line of emend-calc's parser.rs is a comment (no logic, ruling A 2)" eval '[ -s "$W/parser-diff" ] && [ "$(grep -c -v -E "^[-+][[:space:]]*//" "$W/parser-diff")" = 0 ]'
  SHOW="git grep -n -F 'assert_eq!(shape_of(\"#N/A/ROUND(1,0)\"), \"(#N/A/ROUND<1|0>)\");' $CODE -- crates/emend-calc/src/parser/tests.rs"
  run "$W/ruling-a1" git grep -n -F 'assert_eq!(shape_of("#N/A/ROUND(1,0)"), "(#N/A/ROUND<1|0>)");' "$CODE" -- crates/emend-calc/src/parser/tests.rs
  check "emend-calc's test asserts the ruling A 1 shape, once" same "$(wc -l <"$W/ruling-a1" | tr -d ' ')" 1
  check "the code commit's message names ruling D" eval 'git log -1 --format=%B "$CODE" | grep -q -F "ruling D"'
  check "no U+2014 and no non-ASCII byte in the code commit's files" eval 'for f in $(cat "$W/code-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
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
      check "$label tests on $tgt: exit 0, 'test result: ok. $want passed; 0 failed'" eval 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$f"'
    done
  done
  for t in an_open_error_value_needs_a_boundary each_error_value_ends_where_the_value_ends a_qualified_error_value_ends_where_the_value_ends a_deleted_sheet_qualifier_is_still_read_as_one other_text_after_a_hash_is_read_as_before joined_spans_are_the_input_for_every_formula_here; do
    check "the lexer test $t passed on both targets" eval 'grep -q -x "test refs::tests::$t ... ok" "$W/test-refs-host" && grep -q -x "test refs::tests::$t ... ok" "$W/test-refs-$I686"'
  done
  for t in each_refusal_class each_literal_kind; do
    check "the emend-calc test $t passed on both targets" eval 'grep -q -x "test parser::tests::$t ... ok" "$W/test-emend-calc-host" && grep -q -x "test parser::tests::$t ... ok" "$W/test-emend-calc-$I686"'
  done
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
readonly SURVEY_KEY_RE='^[A-Za-z_][A-Za-z0-9_]*([.][A-Za-z0-9_]+)*$'
readonly PROOF_KEY_RE='^[a-z_]+([.][a-z_]+)*$'

# survey: the reference survey at the code commit and at the doc commit.
survey() {
  note "## the reference survey at the code commit"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p ref-survey"
  run "$W/build-survey" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p ref-survey
  check "ref-survey builds at the code commit (exit 0)" same "$RC" 0
  echo "\$ <target-root>/release/ref-survey <corpus> (stdout to <run>/survey.txt, not printed here; stderr below)"
  "$TR/release/ref-survey" "$CORPUS" >"$SURVEY" 2>"$W/survey.err"
  local rc=$?
  cat "$W/survey.err"
  note "survey exit status: $rc"
  check "the survey exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/survey.err" | tr -d ' ')" "0:0"
  note "survey.txt: $(wc -l <"$SURVEY" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$SURVEY") by workbook id, $(grep -c '^total	' "$SURVEY") total, $(grep -c '^summary	' "$SURVEY") summary; sha256 $(sha256sum <"$SURVEY" | cut -d' ' -f1)"
  run "$W/survey-tot" grep -E '^(summary|total)	' "$SURVEY"
  check "every line of survey.txt is an allowed line (count of others 0)" same "$(allowed_bad "$SURVEY" "$SURVEY_KEY_RE")" 0
  note "## the reference survey's totals against $M10_SURVEY"
  grep -E '^(summary|total)	' "$M10_SURVEY" >"$W/m10-tot"
  SHOW="diff <$M10_SURVEY's total and summary lines> <this survey's>"
  run "$W/m10-diff" diff "$W/m10-tot" "$W/survey-tot"
  check "the total and summary lines read from $M10_SURVEY are not empty ($(wc -l <"$W/m10-tot" | tr -d ' '))" test -s "$W/m10-tot"
  if [ "$RC" = 0 ]; then ok "the survey's total and summary lines equal ${M10_SURVEY}'s"; else
    finding "the survey's total and summary lines differ from ${M10_SURVEY}'s ($(grep -c -E '^[<>]' "$W/m10-diff") lines of the diff above)"
  fi
  SHOW="cmp $M10_SURVEY <run>/survey.txt"
  run "$W/m10-cmp" cmp "$M10_SURVEY" "$SURVEY"
  note "the whole survey.txt equal to ${M10_SURVEY}'s bytes: $( [ "$RC" = 0 ] && echo yes || echo no) (for information)"

  note "## the reference survey at the doc commit (before the fix), from git archive"
  SHOW="git archive $DOC | tar -x -C <run>/base"
  run "$W/archive" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$DOC" "$BASE_TREE"
  check "the doc commit's tree was taken out (exit 0)" same "$RC" 0
  SHOW="(cd <run>/base && CARGO_TARGET_DIR=<base-root> cargo build --locked --release -p ref-survey)"
  run "$W/build-base" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --locked --release -p ref-survey' _ "$BASE_TREE" "$BR"
  check "ref-survey builds at the doc commit (exit 0)" same "$RC" 0
  echo "\$ <base-root>/release/ref-survey <corpus> (stdout to <run>/survey-base.txt, not printed here; stderr below)"
  "$BR/release/ref-survey" "$CORPUS" >"$SURVEY_BASE" 2>"$W/survey-base.err"
  rc=$?
  cat "$W/survey-base.err"
  note "survey at the doc commit: exit status $rc; $(wc -l <"$SURVEY_BASE" | tr -d ' ') lines; sha256 $(sha256sum <"$SURVEY_BASE" | cut -d' ' -f1)"
  check "the survey at the doc commit exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/survey-base.err" | tr -d ' ')" "0:0"
  SHOW="cmp <run>/survey-base.txt <run>/survey.txt"
  run "$W/base-cmp" cmp "$SURVEY_BASE" "$SURVEY"
  check "the survey's whole output is the same bytes before and after the fix" same "$RC" 0
  printf 'total\tspans.text\t2\n' >"$RUN/ctl-survey-a"; printf 'total\tspans.text\t3\n' >"$RUN/ctl-survey-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-survey-a" "$RUN/ctl-survey-b"
  printf 'total\tfunction.LOG10\t1\n0123456789ab\tref.area\t2\nsummary\twhole\tyes\n' >"$RUN/ctl-good.txt"
  accept "a planted survey output of three allowed lines reads 0" same "$(allowed_bad "$RUN/ctl-good.txt" "$SURVEY_KEY_RE")" 0
  printf 'total\tref.area\tA1:B2\n0123456789ab\tSheet One\t1\nfree text\n' >"$RUN/ctl-bad.txt"
  accept "a planted output with a text count, a spaced key and a free line reads exactly 3" same "$(allowed_bad "$RUN/ctl-bad.txt" "$SURVEY_KEY_RE")" 3
}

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
  printf 'total\tproof.read\t5\n' >"$RUN/ctl-proof.txt"
  accept "the reader takes exactly 5 from a planted file, and none for an absent key" same "$(total "$RUN/ctl-proof.txt" proof.read):$(total "$RUN/ctl-proof.txt" nothing)" "5:none"
}

# rec_section <probe> <features>: the section bytes of a probe built with
# those features, as the 0060 size record's table gives them (its columns:
# binary, features, file bytes, section bytes, .text bytes).
rec_section() { git show "HEAD:$SIZE_REC" | awk -F'|' -v p=" \`$1\` " -v f=" \`$2\` " '$2 == p && $3 == f { gsub(/ /, "", $5); print $5; exit }'; }

sizes() {
  note "## the core's budget and the cost of refs, $I686, the size profile"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml" "refs probe-emend-refs-write-xml refs" "rowcol probe-emend-rowcol-write-xml rowcol" "rowcolrefs probe-emend-rowcol-write-xml rowcol,refs"; do
    set -- $b; label=$1; bin=$2; feat=$3
    SHOW="CARGO_TARGET_DIR=<size-root> cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
    run "$W/build-$label" env CARGO_TARGET_DIR="$SR" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    check "the $label build exits 0 with no warning" eval 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$label")" 0'
    SHOW="size -A <size-root>/$I686/size/$bin"
    run "$W/size-$label" size -A "$SR/$I686/size/$bin"
    f="$W/size-$label"; SECT[$label]=$(total_of "$f")
    check "the $label figure was read (digits) and the binary is stripped" eval 'digits "${SECT[$label]}" && same "$(unstripped_of "$f")" 0'
  done
  printf 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n' >"$RUN/ctl-size"
  accept "the readers take exactly 12345 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 1"
  BUDGET=$(( ${SECT[format]:-0} - ${SECT[zipxml]:-0} ))
  note "the budget: probe-emend-format-write-xml ${SECT[format]} - probe-zip-xml ${SECT[zipxml]} = $BUDGET"
  check "the core's budget is unchanged at $BUDGET_WANT" same "$BUDGET" "$BUDGET_WANT"
  local rc_rcr rc_rr rr rf
  rc_rcr=$(rec_section probe-emend-rowcol-write-xml rowcol,refs); rc_rr=$(rec_section probe-emend-rowcol-write-xml rowcol)
  rr=$(rec_section probe-emend-refs-write-xml refs); rf=$(rec_section probe-emend-format-write-xml emend,xml)
  note "$SIZE_REC, section bytes: probe-emend-rowcol-write-xml (rowcol,refs) $rc_rcr, (rowcol) $rc_rr; probe-emend-refs-write-xml (refs) $rr; probe-emend-format-write-xml (emend,xml) $rf"
  check "the record's four figures were read (digits)" eval 'digits "$rc_rcr" && digits "$rc_rr" && digits "$rr" && digits "$rf"'
  local rec_refs=$(( rc_rcr - rc_rr )) rec_lex=$(( rr - rf ))
  local refs_cost=$(( ${SECT[rowcolrefs]:-0} - ${SECT[rowcol]:-0} )) lex_cost=$(( ${SECT[refs]:-0} - ${SECT[format]:-0} ))
  note "the cost of refs over a build that has rowcol: ${SECT[rowcolrefs]} - ${SECT[rowcol]} = $refs_cost; $SIZE_REC: $rc_rcr - $rc_rr = $rec_refs; difference $(( refs_cost - rec_refs ))"
  note "the lexer's cost alone over the core probe: ${SECT[refs]} - ${SECT[format]} = $lex_cost; $SIZE_REC: $rr - $rf = $rec_lex; difference $(( lex_cost - rec_lex ))"
  local d
  for d in $(( refs_cost - rec_refs )) $(( lex_cost - rec_lex )); do
    if [ "${d#-}" -gt 2000 ]; then finding "a refs cost moved by more than 2000 section bytes ($d) against $SIZE_REC"; fi
  done
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m11p2a)" emend-no-such-tool-m11p2a && not tools_missing emend-no-such-tool-m11p2a >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

remove_targets() {
  note "## the run's build directories removed, last"
  local d n
  for d in "$TR" "$BR" "$SR" "$BASE_TREE"; do
    case "$d" in "$TR") n='<target-root>' ;; "$BR") n='<base-root>' ;; "$SR") n='<size-root>' ;; *) n='<run>/base' ;; esac
    if [ -d "$d" ]; then
      SHOW="du -s -B1 $n"; run "$W/du" du -s -B1 "$d"
      SHOW="rm -r $n"; run "$W/rm" rm -r "${d:?}"
    fi
  done
  if [ -e "$TR" ] || [ -e "$BR" ] || [ -e "$SR" ] || [ -e "$BASE_TREE" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M11 part 2 P1a run log (specs/0062-calc-values-and-operators.md, \"The lexer fix (P1)\"; planning's rulings A and D)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <base-root> stands for <run>/base-target, the build directory for the doc commit's tree"
  note "root: <size-root> stands for <run>/size-target, the size builds' directories"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p2-p1a, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p2-p1a-run.sh $MODE $AT_ARG"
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
  survey
  proof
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

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$BR#<base-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
