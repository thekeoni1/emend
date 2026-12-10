#!/usr/bin/env bash
# Milestone 10 part 3 P1 (specs/0056-reference-repair-sheets.md, "The rule
# on a rename", "The rule on a removal", "Acceptance" first bullet and
# "Phases"; planning's P1 brief of 2026-12-09; specs/0001 "Rules for every
# phase"; specs/0051 ruling L; specs/0054 ruling F; specs/0055 rulings K
# and M). Modelled on the P1 driver of part 2, with the later rulings: the
# fixture helper, intentionally empty fixtures checked apart, no stderr
# discarded, the null-byte scan, the tree clean at the start and the end,
# cargo doc in the four feature sets.
#
# Usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p3-p1-verify.sh gate <code commit>
#
# Writes RUN_DIR/gate.log (RUN_DIR must not exist): the environment line,
# the commits and what each holds, the gate at the code commit, the refs
# tests (the lexer's, the shift rule's and the two sheet rules') under the
# feature refs on the host and on i686-unknown-linux-musl, the survey's
# tests, clippy and doc with no feature, refs alone, refs and rowcol, and
# every feature, scripts/msrv.sh, the size figures (the core without refs
# checked; the refs probe and the repair's cost printed), the text scans,
# the privacy range scan and the null-byte scan. <code commit> is HEAD,
# ruling B's fix commit; its parent is ruling B's doc commit, then ruling
# A's fix commit, ruling A's doc commit, the first code commit, then the P1
# doc commit, whose parent is part 2's close-out record commit 797163c.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input: each compares an
# exact value. JSON is read with python3 -I -B. No reader's stderr is
# discarded: each command's stderr goes into its output file and the log.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>,
# <run>, <phase>, <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p3-p1-verify.sh gate <code commit>"
MODE=${1:-}
CODE_ARG=${2:-}
RUN=${RUN_DIR:-}
TR=${TARGET_ROOT:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ -z "$TR" ]; then echo "$USAGE" >&2; exit 2; fi
[ "$MODE" = gate ] || { echo "$USAGE" >&2; exit 2; }
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 size findmnt pgrep sleep kill du printf"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p3-p1
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
case "$TR" in "$PHASE"/*) ;; *) echo "TARGET_ROOT is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; the gate mode takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
W=$RUN/gate
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly I686=i686-unknown-linux-musl
readonly WANT_PROBE=989480
readonly WANT_BUDGET=456264
readonly WANT_REFS_TESTS=49
readonly WANT_NEW_TESTS=14
readonly WANT_MSRV='0 |0 |0 545|0 1324|0 |0 |0 545|0 1324|'
readonly WANT_FULL_REFS=596
readonly WANT_SURVEY_TESTS=17
# The figures recorded at part 2 P3 (records/size-m10p2-2026-12-09-606e059.md);
# printed beside this run's figures, not checked (no expected value is ruled).
readonly PRIOR_REFS_PROBE=996220
readonly PRIOR_REPAIR_COST=37576
# bash's warning when a command substitution drops a NUL byte, assembled
# from two parts so that this script's own text, which the log prints, does
# not hold it whole (specs/0054 ruling F 1).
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
digits() { [[ "$1" =~ ^[0-9]+$ ]]; }
# run <file> <command...>: print "$ <command>" (or SHOW), run it with stdout
# and stderr into <file>, print the file; sets RC.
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
fixture() {
  local f=$1; shift
  local -a fx_args=("$@")
  # shellcheck disable=SC2059
  printf -- "$@" >"$f"
  # shellcheck disable=SC2059
  check "the fixture $(basename "$f") was written as meant (not empty, bytes equal the format's)" eval '[ -s "$f" ] && cmp -s "$f" <(printf -- "${fx_args[@]}")'
}
# names <file>: the file's lines sorted, each followed by one space; a
# missing file prints "missing".
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
msrv_summary() {
  grep -E '^msrv: cargo \+' "$1" | sed -E 's/.*: exit ([0-9]+)(, tests run ([0-9]+))?$/\1 \3/' | tr '\n' '|'
}
# executed_tests <cargo test output>: tests run (passed plus failed over every
# "test result:" line), counted as scripts/check.sh and scripts/msrv.sh count.
executed_tests() {
  { grep -E '^test result: ' "$1" || true; } |
    awk '{ for (i = 1; i < NF; i++) if ($(i + 1) ~ /^(passed|failed);$/) n += $i } END { print n + 0 }'
}
# refs_ok <cargo test output>: the refs tests (refs::tests and
# refs::repair::tests) that printed "... ok", the "refs::" prefix taken off,
# sorted, each followed by one space.
# new_ok <cargo test output>: every one of P1's tests printed ok.
new_ok() {
  local t got
  got=$(refs_ok "$1")
  for t in $NEW_NAMES; do [[ " $got" == *" $t "* ]] || return 1; done
  [ "$(echo $NEW_NAMES | wc -w)" -eq "$WANT_NEW_TESTS" ]
}
refs_ok() { { grep -E '^test refs::(repair::)?tests::[a-z_]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test refs::((repair::)?tests::[a-z_]+) .*/\1/' | sort | tr '\n' ' '; }
# The fourteen tests P1 adds (specs/0056, Acceptance, first bullet; the
# brief's round trip and read-back; ruling A 1's table and A 2's read-back).
readonly NEW_NAMES='repair::tests::a_formula_naming_the_sheet_twice repair::tests::a_name_that_reads_as_a_cell_reference_or_a_boolean_is_quoted repair::tests::a_name_that_starts_with_a_digit_is_quoted repair::tests::a_name_with_an_apostrophe repair::tests::a_removal_writes_ref_in_the_qualifiers_place repair::tests::a_removed_qualifier_reads_back_as_the_deleted_sheet_kind repair::tests::a_rename_and_back_gives_the_input_where_its_quoting_is_the_rules repair::tests::a_rename_from_bare_to_bare repair::tests::a_rename_from_bare_to_quoted_and_from_quoted_to_bare repair::tests::an_unreadable_formula_is_refused_by_both_rules repair::tests::ascii_case_and_only_ascii_case repair::tests::every_qualified_span_is_renamed_and_each_kind_left_as_written repair::tests::every_text_either_rule_changes_is_read_by_the_lexer repair::tests::the_quoting_rule_name_by_name '
readonly REFS_NAMES='repair::tests::a_formula_naming_the_sheet_twice repair::tests::a_name_that_reads_as_a_cell_reference_or_a_boolean_is_quoted repair::tests::a_name_that_starts_with_a_digit_is_quoted repair::tests::a_name_with_an_apostrophe repair::tests::a_removal_writes_ref_in_the_qualifiers_place repair::tests::a_removed_qualifier_reads_back_as_the_deleted_sheet_kind repair::tests::a_rename_and_back_gives_the_input_where_its_quoting_is_the_rules repair::tests::a_rename_from_bare_to_bare repair::tests::a_rename_from_bare_to_quoted_and_from_quoted_to_bare repair::tests::an_interval_over_the_whole_axis_is_left_as_written repair::tests::an_unreadable_formula_is_refused_by_both_rules repair::tests::ascii_case_and_only_ascii_case repair::tests::column_deletion repair::tests::column_insertion repair::tests::deletion_from_the_first_index repair::tests::every_qualified_span_is_renamed_and_each_kind_left_as_written repair::tests::every_text_either_rule_changes_is_read_by_the_lexer repair::tests::insertion_changes_what_the_round_trip_restores repair::tests::insertion_then_deletion_gives_the_formula_back repair::tests::kinds_left_as_written repair::tests::qualifiers_in_another_sheet_or_a_defined_name repair::tests::qualifiers_in_the_shifted_sheet repair::tests::quoted_names repair::tests::row_deletion repair::tests::row_insertion repair::tests::the_quoting_rule_name_by_name repair::tests::unreadable repair::tests::whole_formulas tests::a_cell_relative_and_absolute tests::a_deleted_sheet_and_a_qualified_error tests::a_qualified_name tests::a_quoted_sheet tests::a_quoted_sheet_with_an_escaped_quote tests::a_quoted_workbook_index_alone_names_no_sheet tests::a_sheet_range_unquoted_and_quoted tests::a_workbook_index_with_no_bang_after_it_stays_a_structured_reference tests::an_area_in_a_function_case_as_written tests::an_external_workbook_unquoted_quoted_and_without_a_sheet tests::an_unquoted_sheet tests::each_unreadable_input_is_refused_with_the_one_message tests::every_kind_and_every_qualifier_kind_appears_in_the_fixtures tests::joined_spans_are_the_input_for_every_formula_here tests::names_and_function_names tests::sheets_named_past_ascii tests::structured_references_kept_whole tests::text_holds_strings_errors_numbers_and_booleans tests::the_grid_rule_at_its_last_column_and_row tests::the_grid_rule_one_past_each_edge_gives_a_name tests::whole_columns_and_whole_rows '

header() {
  note "M10 part 3 P1 $MODE log (specs/0056-reference-repair-sheets.md)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for TARGET_ROOT, under <phase>"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p3-p1, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> TARGET_ROOT=<target-root> bash <phase>/scripts/m10p3-p1-verify.sh $MODE $CODE_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

# keep_count <pattern>: the processes whose whole command line matches the
# anchored pattern, or "error" when pgrep fails (exit 2 or more); pgrep -c
# prints 0 and exits 1 when none match.
keep_count() {
  local n rc
  n=$(pgrep -fc -- "$1" </dev/null)
  rc=$?
  if [ "$rc" -le 1 ]; then printf '%s' "$n"; else printf error; fi
}
prop_shared() { [ "$1" = shared ]; }
keep_one() { [ "$1" = 1 ]; }

env_check() {
  note "## the environment line (specs/0001 \"Rules for every phase\"; specs/0029 item 1)"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  SHOW="findmnt -no PROPAGATION /"
  run "$W/prop" findmnt -no PROPAGATION /
  local p
  p=$(cat "$W/prop")
  check "the root's mount propagation is shared" prop_shared "$p"
  accept "the same check refuses private" not prop_shared private
  accept "the same check refuses an empty reading" not prop_shared ""
  local re='^/usr/bin/sleep 2147483647$' n
  n=$(keep_count "$re")
  note "pgrep -fc -- '$re': $n"
  check "exactly one keepalive process is running" keep_one "$n"
  accept "the same check refuses 0" not keep_one 0
  accept "the same check refuses 2" not keep_one 2
  accept "the same check refuses error" not keep_one error
  note "pgrep -fc -- '^sleep infinity\$': $(keep_count '^sleep infinity$') (printed, not checked)"
  local ctl='^sleep 987654321$' k=0 pid
  sleep 987654321 </dev/null >/dev/null 2>&1 &
  pid=$!
  disown "$pid"
  while [ "$(keep_count "$ctl")" != 1 ] && [ "$k" -lt 50 ]; do sleep 0.1; k=$((k + 1)); done
  accept "keep_count on the anchored command line of a sleep this script started reads exactly 1" same "$(keep_count "$ctl")" 1
  kill "$pid"
  k=0
  while [ "$(keep_count "$ctl")" != 0 ] && [ "$k" -lt 50 ]; do sleep 0.1; k=$((k + 1)); done
  accept "keep_count on the same line after this script stopped it reads exactly 0" same "$(keep_count "$ctl")" 0
  run "$W/rustup" rustup --version
  run "$W/pinv" rustc +1.98.1 --version
  run "$W/msrvv" rustc +1.89 --version
}

# commits: sets CODE (ruling B's fix, HEAD), DB (ruling B's doc), FA
# (ruling A's fix), DA (ruling A's doc), C1 (the first code commit), DOC
# (the P1 doc commit), BASE.
commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$CODE_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DB=$(git rev-parse --verify "$CODE^1")
  FA=$(git rev-parse --verify "$DB^1")
  DA=$(git rev-parse --verify "$FA^1")
  C1=$(git rev-parse --verify "$DA^1")
  DOC=$(git rev-parse --verify "$C1^1")
  BASE=$(git rev-parse --verify "$DOC^1")
  run "$W/log" git log -7 --format='%H %P %s' "$CODE"
  check "ruling B's fix commit's subject" same "$(git log -1 --format=%s "$CODE")" "M10 part 3 P1: ruling B, an A1 form needs at least one digit"
  check "its parent is ruling B's doc commit" same "$(git log -1 --format=%s "$DB")" "M10 part 3 P1: commit planning docs (0056 ruling B)"
  check "whose parent is ruling A's fix commit" same "$(git log -1 --format=%s "$FA")" "M10 part 3 P1: ruling A 1 and A 2, the narrowed quoting rule"
  check "whose parent is ruling A's doc commit" same "$(git log -1 --format=%s "$DA")" "M10 part 3 P1: commit planning docs (0056 ruling A)"
  check "whose parent is the first code commit" same "$(git log -1 --format=%s "$C1")" "M10 part 3 P1: the rename and removal rules on one formula"
  check "whose parent is the P1 doc commit" same "$(git log -1 --format=%s "$DOC")" "M10 part 3 P1: commit planning docs (0055 rulings L and M, close-out verification; 0056; ROADMAP)"
  check "whose parent is part 2's close-out record commit" same "$(git log -1 --format=%s "$BASE")" "M10 part 2 close-out record: pre and post logs, push output, check"
  check "that record commit is 797163c" same "$(git rev-parse --short=7 "$BASE")" 797163c
  check "each of the six has one parent" same "$(for c in "$CODE" "$DB" "$FA" "$DA" "$C1" "$DOC"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 1 1 1 "
  check "ruling B's fix commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean at the start (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
}

# gn_ok <commit> <path>: the commit's message, its line breaks folded,
# holds "<path> sha256 <the sha256 of the path's blob at the commit>".
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}

files() {
  note "## the doc commit: three files, each named in the message with its sha256 (rule GN)"
  run "$W/doc-names" git diff --name-only "$BASE" "$DOC"
  check "the doc commit names ROADMAP.md, specs/0055 and specs/0056 alone" same "$(names "$W/doc-names")" "ROADMAP.md specs/0055-reference-repair-rows-columns.md specs/0056-reference-repair-sheets.md "
  run "$W/doc-numstat" git diff --numstat "$BASE" "$DOC"
  check "its numstat is the brief's (ROADMAP 2 2, specs/0055 85 1, specs/0056 189 0)" same "$(sort -k3 "$W/doc-numstat" | tr '\t\n' ' |')" "2 2 ROADMAP.md|85 1 specs/0055-reference-repair-rows-columns.md|189 0 specs/0056-reference-repair-sheets.md|"
  run "$W/doc-msg" git log -1 --format=%B "$DOC"
  local f
  for f in ROADMAP.md specs/0055-reference-repair-rows-columns.md specs/0056-reference-repair-sheets.md; do
    check "the message names $f with its blob's sha256" gn_ok "$DOC" "$f"
  done
  note "the sha256 each blob has at the doc commit, against the brief's"
  local want='ROADMAP.md 1ec0876b2523476e1a71b35e069759baf290e2c6d0a747da0f701aa3dbe21c4b|specs/0055-reference-repair-rows-columns.md feafcb1fbf3dd524514f3d5680f5af17921bfb7b333c8f15a77f1d549b189f83|specs/0056-reference-repair-sheets.md c01fcf74809f49389371babb189a143daab6035b3a607df80aff9cec543939d3|'
  local got=""
  for f in ROADMAP.md specs/0055-reference-repair-rows-columns.md specs/0056-reference-repair-sheets.md; do
    got+="$f $(git show "$DOC:$f" | sha256sum | cut -d' ' -f1)|"
  done
  note "read: $got"
  check "the three blobs' sha256 are the brief's" same "$got" "$want"
  accept "the same check refuses a path the commit's message does not name" not gn_ok "$DOC" README.md
  fixture "$RUN/ctl-names" 'README.md\nCHANGELOG.md\nsrc/lib.rs\n'
  accept "the same reading of a planted list with a third name gives exactly the three, and the check refuses it" \
    eval 'same "$(names "$RUN/ctl-names")" "CHANGELOG.md README.md src/lib.rs " && not same "$(names "$RUN/ctl-names")" "CHANGELOG.md README.md "'
  accept "the same reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing

  note "## the code commit: its two files; package.rs, the package directory, every manifest and Cargo.lock unchanged; no new dependency"
  run "$W/code-stat" git diff --stat "$DOC" "$C1"
  run "$W/code-names" git diff --name-only "$DOC" "$C1"
  check "the first code commit names refs/repair.rs and refs/repair/tests.rs alone" same "$(names "$W/code-names")" "crates/emend/src/refs/repair.rs crates/emend/src/refs/repair/tests.rs "
  run "$W/pkg" git diff --stat "$BASE" "$CODE" -- crates/emend/src/package.rs crates/emend/src/package
  check "package.rs and the package directory (the write paths) are unchanged (no diff output)" same "$(wc -c <"$W/pkg" | tr -d ' ')" 0
  run "$W/lock" git diff --stat "$BASE" "$CODE" -- Cargo.lock ':(glob)**/Cargo.toml'
  check "Cargo.lock and every Cargo.toml are unchanged (no diff output)" same "$(wc -c <"$W/lock" | tr -d ' ')" 0
  run "$RUN/ctl-lock" git diff --name-only 8bc601f e64878b -- Cargo.lock ':(glob)**/Cargo.toml'
  accept "the same pathspec over 8bc601f..e64878b (part 1, which added the feature) names exactly the lock and four manifests, the root's included" same "$(names "$RUN/ctl-lock")" "Cargo.lock Cargo.toml crates/emend/Cargo.toml tools/ref-survey/Cargo.toml tools/size-probe/Cargo.toml "
  run "$W/removed" git diff -U0 "$DOC" "$C1" -- crates/emend/src/refs/repair.rs
  check "repair.rs: the one removed line is the use list's, and it comes back with Span added" same "$(grep -E '^-[^-]' "$W/removed" | tr '\n' '|')" '-    Axis, Form, Kind, LAST_COLUMN, LAST_ROW, Qualifier, Reference, Sheets, Unreadable, spans,|'
  run "$W/tests-removed" git diff -U0 "$DOC" "$C1" -- crates/emend/src/refs/repair/tests.rs
  check "repair/tests.rs: lines added only (no removed line)" same "$(grep -c -E '^-[^-]' "$W/tests-removed")" 0

  note "## ruling A's doc commit: specs/0056 alone, named with its sha256 (rule GN)"
  run "$W/da-names" git diff --name-only "$C1" "$DA"
  check "ruling A's doc commit names specs/0056 alone" same "$(names "$W/da-names")" "specs/0056-reference-repair-sheets.md "
  run "$W/da-numstat" git diff --numstat "$C1" "$DA"
  check "its numstat is the brief's (41 0)" same "$(tr '\t\n' ' |' <"$W/da-numstat")" "41 0 specs/0056-reference-repair-sheets.md|"
  check "the message names specs/0056 with its blob's sha256" gn_ok "$DA" specs/0056-reference-repair-sheets.md
  check "the blob's sha256 is the brief's" same "$(git show "$DA:specs/0056-reference-repair-sheets.md" | sha256sum | cut -d' ' -f1)" 549d75c636e49d803342ea8b8fb01faf116bbbc87c67a43140e8726990aef7c2

  note "## ruling A's fix commit: the same two files and nothing else"
  run "$W/fix-stat" git diff --stat "$DA" "$FA"
  run "$W/fix-names" git diff --name-only "$DA" "$FA"
  check "the fix commit names refs/repair.rs and refs/repair/tests.rs alone" same "$(names "$W/fix-names")" "crates/emend/src/refs/repair.rs crates/emend/src/refs/repair/tests.rs "

  note "## ruling B's doc commit: specs/0056 alone, named with its sha256 (rule GN)"
  run "$W/db-names" git diff --name-only "$FA" "$DB"
  check "ruling B's doc commit names specs/0056 alone" same "$(names "$W/db-names")" "specs/0056-reference-repair-sheets.md "
  run "$W/db-numstat" git diff --numstat "$FA" "$DB"
  check "its numstat is the brief's (18 0)" same "$(tr '\t\n' ' |' <"$W/db-numstat")" "18 0 specs/0056-reference-repair-sheets.md|"
  check "the message names specs/0056 with its blob's sha256" gn_ok "$DB" specs/0056-reference-repair-sheets.md
  check "the blob's sha256 is the brief's" same "$(git show "$DB:specs/0056-reference-repair-sheets.md" | sha256sum | cut -d' ' -f1)" e8908285fa342aeafb339921060618898af42b0edab795a749fc0b8432b81713

  note "## ruling B's fix commit: the same two files and nothing else"
  run "$W/fixb-stat" git diff --stat "$DB" "$CODE"
  run "$W/fixb-names" git diff --name-only "$DB" "$CODE"
  check "ruling B's fix commit names refs/repair.rs and refs/repair/tests.rs alone" same "$(names "$W/fixb-names")" "crates/emend/src/refs/repair.rs crates/emend/src/refs/repair/tests.rs "
  note "## the repair module: crate-visible, no I/O, no package type"
  SHOW="git show <code commit>:crates/emend/src/refs/repair.rs | grep -n -E '^ *pub[ (]'"
  run "$W/vis" bash -c 'git show "$1:crates/emend/src/refs/repair.rs" | grep -n -E "^ *pub[ (]"' _ "$CODE"
  check "every pub item of repair.rs is pub(crate) (each printed line starts pub(crate))" same "$(grep -c -v -E '^[0-9]+: *pub\(crate\) ' "$W/vis"):$(grep -c -E '^[0-9]+: *pub\(crate\) ' "$W/vis")" "0:12"
  check "repair is kept, and the two rules and their result type are pub(crate)" eval 'grep -q -F "pub(crate) fn repair(" "$W/vis" && grep -q -F "pub(crate) fn rename_qualifiers(" "$W/vis" && grep -q -F "pub(crate) fn remove_qualifiers(" "$W/vis" && grep -q -F "pub(crate) enum Requalified" "$W/vis"'
  SHOW="git show <code commit>:crates/emend/src/refs/repair.rs | grep -n -E 'std::(fs|io|net|env|process)|crate::package|Package|Archive'"
  run "$W/io" bash -c 'git show "$1:crates/emend/src/refs/repair.rs" | grep -n -E "std::(fs|io|net|env|process)|crate::package|Package|Archive"' _ "$CODE"
  check "repair.rs names no I/O module and no package type (grep finds none, exit 1)" same "$RC:$(wc -c <"$W/io" | tr -d ' ')" "1:0"
  run "$RUN/ctl-io" bash -c 'git show "$1:crates/emend/src/package.rs" | grep -c -E "std::(fs|io|net|env|process)|crate::package|Package|Archive"' _ "$CODE"
  accept "the same grep over package.rs at the code commit finds lines (exit 0)" same "$RC" 0
  fixture "$RUN/ctl-vis" '12:pub(crate) fn repair(\n20:pub fn leak()\n'
  accept "the same pub(crate) count over a planted listing with one bare pub reads 1:1" same "$(grep -c -v -E '^[0-9]+: *pub\(crate\) ' "$RUN/ctl-vis"):$(grep -c -E '^[0-9]+: *pub\(crate\) ' "$RUN/ctl-vis")" "1:1"
  SHOW="cargo metadata --format-version 1 --no-deps --offline > <run>/gate/meta.json"
  run "$W/meta-err" bash -c 'cargo metadata --format-version 1 --no-deps --offline >"$1"' _ "$W/meta.json"
  check "cargo metadata exits 0" same "$RC" 0
  local py='import json, sys
m = json.load(open(sys.argv[1], encoding="utf-8"))
p = [x for x in m["packages"] if x["name"] == "emend"]
if len(p) != 1:
    sys.exit("emend packages: %d" % len(p))
p = p[0]
print("dependencies:", " ".join(sorted(d["name"] for d in p["dependencies"])))
print("refs:", json.dumps(p["features"].get("refs")))
print("default:", json.dumps(p["features"].get("default")))'
  SHOW="python3 -I -B -c <the reader printed above> <run>/gate/meta.json"
  note "the reader:"
  printf '%s\n' "$py" | sed 's/^/#   /'
  run "$W/meta" python3 -I -B -c "$py" "$W/meta.json"
  check "the reader exits 0" same "$RC" 0
  check "emend depends on quick-xml and zip alone; refs is [] and there is no default feature" same "$(tr '\n' '|' <"$W/meta")" 'dependencies: quick-xml zip|refs: []|default: null|'
  printf '{"packages":[{"name":"emend","dependencies":[{"name":"zip"},{"name":"quick-xml"},{"name":"memchr"}],"features":{"refs":[],"default":["refs"]}}]}' >"$RUN/ctl-meta.json"
  run "$RUN/ctl-meta" python3 -I -B -c "$py" "$RUN/ctl-meta.json"
  accept "the same reader over a planted manifest with a third dependency and a default reads exactly that" same "$(tr '\n' '|' <"$RUN/ctl-meta")" 'dependencies: memchr quick-xml zip|refs: []|default: ["refs"]|'
  printf '{"packages":[]}' >"$RUN/ctl-meta0.json"
  run "$RUN/ctl-meta0" python3 -I -B -c "$py" "$RUN/ctl-meta0.json"
  accept "the same reader over a manifest without emend exits non-zero" not same "$RC" 0

  note "## the gate files checked against the diff (specs/0001 \"Rules for every phase\")"
  local gf="scripts/check.sh scripts/privacy.sh scripts/privacy-patterns.txt scripts/privacy-identity.txt scripts/sys-allowlist.txt scripts/install-hooks.sh scripts/counting.sh scripts/gate-self-test.sh .gitignore .github/workflows"
  note "gate files: $gf"
  # shellcheck disable=SC2086
  SHOW="git diff --name-only <base> <code commit> -- $gf"
  # shellcheck disable=SC2086
  run "$W/gatefiles" git diff --name-only "$BASE" "$CODE" -- $gf
  check "no gate file changed (no output)" same "$(wc -c <"$W/gatefiles" | tr -d ' ')" 0
}

gate_run() {
  note "## the gate at the code commit, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root>/main scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR/main" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  fixture "$RUN/ctl-gate" 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n'
  accept "the same count over a planted output that stopped at clippy is exactly 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
}

tests_run() {
  note "## the refs tests (the lexer's and the repair rule's) under refs, host and i686 (Acceptance, first bullet), and the survey's own"
  local t
  for t in host "$I686"; do
    local a=() tag=host
    [ "$t" = host ] || { a=(--target "$t"); tag=i686; }
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend --features refs ${a[*]} --lib refs::"
    run "$W/refs-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend --features refs "${a[@]}" --lib refs::
    check "$tag: the refs tests exit 0" same "$RC" 0
    check "$tag: exactly $WANT_REFS_TESTS tests ran" same "$(executed_tests "$W/refs-$tag")" "$WANT_REFS_TESTS"
    check "$tag: each of the $WANT_REFS_TESTS named tests printed ok" same "$(refs_ok "$W/refs-$tag")" "$REFS_NAMES"
    check "$tag: P1's $WANT_NEW_TESTS tests are among them, each printed ok" new_ok "$W/refs-$tag"
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend --features refs ${a[*]}"
    run "$W/full-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend --features refs "${a[@]}"
    check "$tag: the crate's tests with refs exit 0" same "$RC" 0
    check "$tag: the crate's tests with refs ran exactly $WANT_FULL_REFS" same "$(executed_tests "$W/full-$tag")" "$WANT_FULL_REFS"
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p ref-survey ${a[*]}"
    run "$W/survey-tests-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p ref-survey "${a[@]}"
    check "$tag: the survey's tests exit 0" same "$RC" 0
    check "$tag: the survey's tests ran exactly $WANT_SURVEY_TESTS" same "$(executed_tests "$W/survey-tests-$tag")" "$WANT_SURVEY_TESTS"
  done
  fixture "$RUN/ctl-tests" 'test refs::tests::a_qualified_name ... ok\ntest refs::tests::a_quoted_sheet ... FAILED\ntest refs::repair::tests::row_deletion ... ok\ntest refs::repair::tests::unreadable ... FAILED\ntest result: FAILED. 2 passed; 2 failed; 0 ignored\ntest result: ok. 3 passed; 0 failed; 0 ignored\n'
  accept "executed_tests over a planted output reads exactly 7" same "$(executed_tests "$RUN/ctl-tests")" 7
  accept "refs_ok over the same output reads exactly the two ok tests" same "$(refs_ok "$RUN/ctl-tests")" "repair::tests::row_deletion tests::a_qualified_name "
  accept "new_ok refuses the planted output, which holds none of P1's tests" not new_ok "$RUN/ctl-tests"
  accept "refs_ok over a missing output reads nothing, and the check refuses it" eval 'same "$(refs_ok "$RUN/ctl-nosuch")" "" && not same "$(refs_ok "$RUN/ctl-nosuch")" "$REFS_NAMES"'

  note "## clippy and doc: no feature, refs alone, refs and rowcol, every feature (gotcha 2026-11-09)"
  local set
  for set in none refs refs-rowcol all; do
    local f=()
    case $set in refs) f=(--features refs) ;; refs-rowcol) f=(--features refs,rowcol) ;; all) f=(--all-features) ;; esac
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo clippy --locked -p emend --all-targets ${f[*]} -- -D warnings"
    run "$W/clippy-$set" env CARGO_TARGET_DIR="$TR/main" cargo clippy --locked -p emend --all-targets "${f[@]}" -- -D warnings
    check "clippy ($set) exits 0" same "$RC" 0
    SHOW="CARGO_TARGET_DIR=<target-root>/main RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps ${f[*]}"
    run "$W/doc-$set" env CARGO_TARGET_DIR="$TR/main" RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps "${f[@]}"
    check "doc ($set) exits 0" same "$RC" 0
  done
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo clippy --locked -p size-probe --bin probe-emend-refs-write-xml --features refs -- -D warnings"
  run "$W/clippy-probe" env CARGO_TARGET_DIR="$TR/main" cargo clippy --locked -p size-probe --bin probe-emend-refs-write-xml --features refs -- -D warnings
  check "clippy (the refs probe) exits 0" same "$RC" 0

  note "## scripts/msrv.sh, once (every feature now includes refs)"
  SHOW="CARGO_TARGET_DIR=<target-root>/msrv scripts/msrv.sh"
  run "$W/msrv" env CARGO_TARGET_DIR="$TR/msrv" scripts/msrv.sh
  check "scripts/msrv.sh exits 0" same "$RC" 0
  check "its last line is PASS msrv 1.89" same "$(tail -n 1 "$W/msrv")" "PASS msrv 1.89"
  check "eight commands, each exit 0, test counts 545, 1324, 545, 1324" same "$(msrv_summary "$W/msrv")" "$WANT_MSRV"
  fixture "$RUN/ctl-msrv" 'msrv: cargo +1.89 test --locked -p emend: exit 0, tests run 545\nmsrv: cargo +1.89 build --locked -p emend: exit 101\n'
  accept "the same summary of a planted output reads exactly '0 545|101 |'" same "$(msrv_summary "$RUN/ctl-msrv")" '0 545|101 |'
}

size_run() {
  note "## the size figures: the core without refs checked; the refs probe and the repair's cost printed (no value ruled for them)"
  local b fs rs zx rc0 rc1
  build_size() {
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo build --locked -p size-probe --bin $2 --features $3 --profile size --target $I686"
    run "$W/build-$1" env CARGO_TARGET_DIR="$TR/main" cargo build --locked -p size-probe --bin "$2" --features "$3" --profile size --target "$I686"
    check "the $1 build exits 0" same "$RC" 0
    SHOW="size -A <target-root>/main/$I686/size/$2"
    run "$W/size-$1" size -A "$TR/main/$I686/size/$2"
    check "size -A of the $1 build exits 0" same "$RC" 0
  }
  build_size format probe-emend-format-write-xml emend,xml
  build_size refs probe-emend-refs-write-xml refs
  build_size rowcol probe-emend-rowcol-write-xml rowcol
  build_size rowcol-refs probe-emend-rowcol-write-xml rowcol,refs
  total() { awk '$1 == "Total" { print $2 }' "$W/size-$1"; }
  fs=$(total format); rs=$(total refs); rc0=$(total rowcol); rc1=$(total rowcol-refs)
  for b in "format $fs" "refs $rs" "rowcol $rc0" "rowcol-refs $rc1"; do
    # shellcheck disable=SC2086
    set -- $b
    check "the $1 build's section total was read (digits)" digits "${2:-}"
  done
  local sr=records/size-m8p2-2026-11-10-8065795.md
  run "$W/zxline" bash -c 'git show "HEAD:$1" | grep -F "| \`probe-zip-xml\` | "' _ "$sr"
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$W/zxline")
  check "the size record's probe-zip-xml figure was read (digits)" digits "$zx"
  fixture "$RUN/ctl-size" 'x  :\nsection   size   addr\n.text   10   0\nTotal   12345\n'
  accept "the same reader takes exactly 12345 from a planted size output" same "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size")" 12345
  : >"$RUN/ctl-size0"
  check "the fixture ctl-size0 was written empty on purpose (exactly 0 bytes; specs/0054 ruling E)" same "$(wc -c <"$RUN/ctl-size0" | tr -d ' ')" 0
  accept "the same reader over an empty output reads nothing, which the digits check refuses" not digits "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size0")"
  if digits "$fs" && digits "$zx" && digits "$rs" && digits "$rc0" && digits "$rc1"; then
    note "the format probe's sections: $fs"
    note "the budget: $fs - $zx = $((fs - zx)), $((458752 - (fs - zx))) under the ceiling 458752"
    note "the refs probe's sections: $rs (the cost of refs, the lexer alone: $((rs - fs))); at part 2 P3: $PRIOR_REFS_PROBE; this run less that: $((rs - PRIOR_REFS_PROBE)) (printed, not checked)"
    note "the rowcol probe's sections: $rc0; built with refs, the switch on: $rc1"
    note "the repair's cost (the rowcol probe with refs less without): $((rc1 - rc0)); at part 2 P3: $PRIOR_REPAIR_COST; this run less that: $((rc1 - rc0 - PRIOR_REPAIR_COST)) (printed, not checked)"
    check "the format probe's sections are $WANT_PROBE" same "$fs" "$WANT_PROBE"
    check "the budget is $WANT_BUDGET" same "$((fs - zx))" "$WANT_BUDGET"
  fi
}

scans() {
  note "## the text scans: the six commits' messages and added or changed files (CLAUDE.md; specs/0001 Scans)"
  local c f
  for c in "$DOC" "$C1" "$DA" "$FA" "$DB" "$CODE"; do
    git log -1 --format=%B "$c" >"$W/msg-$(git rev-parse --short=7 "$c")"
  done
  local list=("$W"/msg-*)
  git diff --name-only "$BASE" "$CODE" >"$W/changed"
  while IFS= read -r f; do list+=("$REPO/$f"); done <"$W/changed"
  note "the scanned files: the six messages and the $(wc -l <"$W/changed" | tr -d ' ') files of the range"
  local na=0 em=0 rc
  for f in "${list[@]}"; do
    grep -q -P '[^\x00-\x7F]' "$f"; rc=$?
    [ "$rc" -le 1 ] || { bad "the non-ASCII grep over $(basename "$f") ran"; continue; }
    [ "$rc" -eq 1 ] || { na=$((na + 1)); note "non-ASCII in $(basename "$f")"; }
    grep -q -F "$EMDASH" "$f"; rc=$?
    [ "$rc" -le 1 ] || { bad "the U+2014 grep over $(basename "$f") ran"; continue; }
    [ "$rc" -eq 1 ] || { em=$((em + 1)); note "U+2014 in $(basename "$f")"; }
  done
  check "no non-ASCII byte in any scanned file" same "$na" 0
  check "no U+2014 in any scanned file" same "$em" 0
  printf 'a\342\200\224b\n' >"$RUN/ctl-dash"
  accept "the U+2014 grep finds the planted one" grep -q -F "$EMDASH" "$RUN/ctl-dash"
  accept "the non-ASCII grep finds the same planted byte" grep -q -P '[^\x00-\x7F]' "$RUN/ctl-dash"
  printf 'plain\n' >"$RUN/ctl-plain"
  accept "the non-ASCII grep finds nothing in a planted ASCII file" not grep -q -P '[^\x00-\x7F]' "$RUN/ctl-plain"

  note "## the privacy range scan"
  SHOW="scripts/privacy.sh --range <base>..HEAD"
  run "$W/privacy" scripts/privacy.sh --range "$BASE..HEAD"
  check "privacy exits 0" same "$RC" 0
  check "privacy: 6 commits, 0 findings" grep -q -E '^privacy: 6 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"

  note "## the work tree at the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD is still the code commit" same "$(git rev-parse HEAD)" "$CODE"
}

# null_scan: no output file of the run, this log so far included, holds
# bash's warning that a command substitution dropped a NUL byte (specs/0054
# ruling F 1). The control's fixture is written after the scan.
null_scan() {
  note "## the run's outputs hold no warning that a command substitution dropped a NUL byte (specs/0054 ruling F 1)"
  SHOW="grep -r -l -F '<the warning: \"ignored null\" and \" byte\", joined>' <run>"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN"
  check "no output file of the run holds the warning, this log so far included (grep exit 1, no line)" same "$RC:$(wc -c <"$PHASE/null-scan-$(basename "$RUN")" | tr -d ' ')" "1:0"
  mkdir -p "$RUN/ctl-null"
  fixture "$RUN/ctl-null/warn.txt" 'bash: warning: command substitution: %s in input\n' "$NULWARN"
  accept "the same grep over a planted directory finds the planted warning" grep -r -q -F "$NULWARN" "$RUN/ctl-null"
}

previous_targets() {
  note "## the previous phases' build targets, listed (specs/0001 \"One target root per phase\"; not removed by this script)"
  local d
  for d in "$HOME"/.cache/emend-build/m10p2-*/target "$HOME"/.cache/emend-build/m10p2-*/dry/d*/target "$HOME"/.cache/emend-build/m10p2-*/dev-target "$HOME"/.cache/emend-build/m10p2-close/*/target; do
    [ -d "$d" ] || continue
    note "target: <home>${d#"$HOME"} $(du -sb "$d" | cut -f1) bytes"
  done
}

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p3)" emend-no-such-tool-m10p3 && not tools_missing emend-no-such-tool-m10p3 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
  # shellcheck disable=SC2086
  accept "the tool list is not empty and the guard passes it" eval '[ "$(echo $TOOLS | wc -w)" -gt 0 ] && tools_missing $TOOLS'
}

gate() {
  env_check
  commits || return 1
  files
  previous_targets
  gate_run
  tests_run
  size_run
  scans
}

main() {
  header
  gate
  guard_controls
  null_scan
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
