#!/usr/bin/env bash
# Milestone 10 part 3 P3 (specs/0056-reference-repair-sheets.md, "P3:
# the brief's points" and "Acceptance"; planning's P3 brief of 2026-12-09
# and its answer of 2026-12-09, to be ruling G 1; specs/0001 "Rules for
# every phase"; specs/0051 ruling L; specs/0054 ruling F; specs/0055
# rulings K and M). Modelled on P2's driver (the commits, the gate, the
# tests, the size figures, the scans, the refusal-message scan) and part 2
# P3's (the LibreOffice comparison: the pinned image, run.sh, the open
# check of emend's outputs, the comparison and its controls).
#
# Usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p3-p3-verify.sh gate <head commit> <corpus>
#
# Writes RUN_DIR/gate.log (RUN_DIR must not exist): the environment line,
# the commits and what each holds, the gate, the refs tests and the repair
# tests on the host and on i686-unknown-linux-musl, the crate's tests in
# five feature sets, the survey's tests, clippy and doc in five feature
# sets, scripts/msrv.sh, the size figures (the format probe and the budget
# checked; the refs probe and the repair's cost printed), the LibreOffice
# comparison of a rename and a removal over part 2's sample and the five
# generated workbooks (ids, edits, keys and counts; the lists of differing
# texts for generated members alone; emend's refusal messages go to a file
# under <run> that is read and never printed), LibreOffice's opening of
# every emend output of the sample, the text scans, the email scan of this
# script's own text, the privacy range scan, the refusal-message scan and
# the null-byte scan. <head commit> is HEAD, ruling G 6's tool commit; its
# parent is ruling G 3's README commit, then ruling G's doc commit, then
# the P3 fix commit, the P3 docs commit, the P3 code commit, then the P3
# doc commit, whose parent is P2's record commit ab05c0c. <corpus> is the private
# corpus directory; the log names it <corpus> and prints of it only
# workbook ids and counts.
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
# <run>, <phase>, <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p3-p3-verify.sh gate <head commit> <corpus>"
MODE=${1:-}
CODE_ARG=${2:-}
CORPUS_ARG=${3:-}
RUN=${RUN_DIR:-}
TR=${TARGET_ROOT:-}
if [ "$#" -ne 3 ] || [ -z "$RUN" ] || [ -z "$TR" ] || [ -z "$CORPUS_ARG" ]; then echo "$USAGE" >&2; exit 2; fi
[ "$MODE" = gate ] || { echo "$USAGE" >&2; exit 2; }
TOOLS="git sha256sum readlink mkdir cat cp cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 size findmnt pgrep sleep kill du printf ls uniq podman timeout"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p3-p3
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
case "$TR" in "$PHASE"/*) ;; *) echo "TARGET_ROOT is not under the phase directory" >&2; exit 2 ;; esac
[ -d "$CORPUS_ARG" ] || { echo "the corpus is not a directory" >&2; exit 2; }
CORPUS=$(readlink -f "$CORPUS_ARG")
readonly CORPUS
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; the gate mode takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
W=$RUN/gate
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly I686=i686-unknown-linux-musl
readonly WANT_PROBE=989480
readonly WANT_BUDGET=456264
readonly WANT_REFS_TESTS=51
readonly WANT_REPAIR_TESTS=44
# The crate's tests run with no feature, refs, rowcol, rowcol and refs,
# every feature.
readonly WANT_FULL='none 545|refs 598|rowcol 647|refs-rowcol 742|all 1342|'
readonly WANT_MSRV='0 |0 |0 545|0 1342|0 |0 |0 545|0 1342|'
readonly WANT_SURVEY_TESTS=25
readonly WANT_WORKBOOKS=39
readonly LO_IMAGE_PIN=localhost/emend-lo:25.2.3-2-deb13u6
# P2's record commit: a refusal's message is one the core gave before P3
# when it stands, quoted, in the source at this commit.
readonly PRE=ab05c0c
# The generated workbooks the sheet comparison writes.
readonly WANT_GENERATED='generated gen-full|generated gen-quoted|generated gen-rule|generated gen-shared|generated gen-sheet|'
# The email pattern of scripts/privacy.sh.
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'

# The generic last-sheet message, the planted controls' one message of the
# core, assembled from two parts so that this script's own text, which the
# log prints, does not hold it whole (ruling E 3: the log holds no line of
# the refusals file's messages).
LASTSHEET="the last sheet"
LASTSHEET="$LASTSHEET cannot be removed"
readonly LASTSHEET
# The figures recorded at P2 (records/size-m10p3-2026-12-10-63a5d3d.md);
# printed beside this run's figures, not checked (no expected value is ruled).
readonly PRIOR_REFS_PROBE=996220
readonly PRIOR_REPAIR_COST=55612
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
refs_ok() { { grep -E '^test refs::(repair::)?tests::[a-z_]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test refs::((repair::)?tests::[a-z_]+) .*/\1/' | sort | tr '\n' ' '; }
# repair_ok <cargo test output>: the repair tests (package::tests::repair,
# its sheets module, package::repair::tests, shift::tests) that printed
# "... ok", sorted, each followed by one space.
repair_ok() { { grep -E '^test (package::tests::repair(::sheets)?|package::repair::tests|shift::tests)::[a-z_]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test ([a-z_:]+) .*/\1/' | sort | tr '\n' ' '; }
readonly REFS_NAMES='repair::tests::a_formula_naming_the_sheet_twice repair::tests::a_location_is_read_as_one_reference_or_left repair::tests::a_name_that_reads_as_a_cell_reference_or_a_boolean_is_quoted repair::tests::a_name_that_starts_with_a_digit_is_quoted repair::tests::a_name_with_an_apostrophe repair::tests::a_removal_writes_ref_in_the_qualifiers_place repair::tests::a_removed_qualifier_reads_back_as_the_deleted_sheet_kind repair::tests::a_rename_and_back_gives_the_input_where_its_quoting_is_the_rules repair::tests::a_rename_from_bare_to_bare repair::tests::a_rename_from_bare_to_quoted_and_from_quoted_to_bare repair::tests::an_interval_over_the_whole_axis_is_left_as_written repair::tests::an_unreadable_formula_is_refused_by_both_rules repair::tests::ascii_case_and_only_ascii_case repair::tests::column_deletion repair::tests::column_insertion repair::tests::deletion_from_the_first_index repair::tests::every_qualified_span_is_renamed_and_each_kind_left_as_written repair::tests::every_text_either_rule_changes_is_read_by_the_lexer repair::tests::insertion_changes_what_the_round_trip_restores repair::tests::insertion_then_deletion_gives_the_formula_back repair::tests::kinds_left_as_written repair::tests::qualifiers_in_another_sheet_or_a_defined_name repair::tests::qualifiers_in_the_shifted_sheet repair::tests::quoted_names repair::tests::row_deletion repair::tests::row_insertion repair::tests::the_counting_siblings_count_every_sheet_range_reference repair::tests::the_quoting_rule_name_by_name repair::tests::unreadable repair::tests::whole_formulas tests::a_cell_relative_and_absolute tests::a_deleted_sheet_and_a_qualified_error tests::a_qualified_name tests::a_quoted_sheet tests::a_quoted_sheet_with_an_escaped_quote tests::a_quoted_workbook_index_alone_names_no_sheet tests::a_sheet_range_unquoted_and_quoted tests::a_workbook_index_with_no_bang_after_it_stays_a_structured_reference tests::an_area_in_a_function_case_as_written tests::an_external_workbook_unquoted_quoted_and_without_a_sheet tests::an_unquoted_sheet tests::each_unreadable_input_is_refused_with_the_one_message tests::every_kind_and_every_qualifier_kind_appears_in_the_fixtures tests::joined_spans_are_the_input_for_every_formula_here tests::names_and_function_names tests::sheets_named_past_ascii tests::structured_references_kept_whole tests::text_holds_strings_errors_numbers_and_booleans tests::the_grid_rule_at_its_last_column_and_row tests::the_grid_rule_one_past_each_edge_gives_a_name tests::whole_columns_and_whole_rows '
readonly REPAIR_NAMES='package::repair::tests::a_rule_is_re_anchored_only_when_its_first_cell_does_not_lead package::repair::tests::the_cell_before_the_shift_is_the_inverse_of_the_move package::repair::tests::the_identity_shift_moves_nothing package::tests::repair::a_cell_formula_in_the_shifted_sheet_is_repaired package::tests::repair::a_conditional_format_losing_its_first_cell_is_re_anchored package::tests::repair::a_cross_sheet_reference_is_repaired_and_an_untouched_sheet_passed_through package::tests::repair::a_data_table_input_cell_the_shift_removes_is_refused package::tests::repair::a_data_validation_formula_is_repaired package::tests::repair::a_defined_name_is_repaired package::tests::repair::a_deleted_reference_is_written_as_ref package::tests::repair::a_group_the_shift_unshares_is_repaired_and_counted package::tests::repair::a_group_whose_master_row_is_deleted_is_counted_unshared package::tests::repair::a_rule_in_another_sheet_naming_the_shifted_sheet_is_repaired package::tests::repair::a_second_shift_or_another_edit_is_refused_at_the_record package::tests::repair::a_shared_group_whose_members_agree_stays_shared package::tests::repair::a_shared_group_whose_members_would_disagree_is_unshared package::tests::repair::a_shared_member_carrying_its_own_text_is_repaired package::tests::repair::an_area_with_mixed_dollars_under_a_column_insertion package::tests::repair::an_array_formula_and_a_data_table_are_repaired package::tests::repair::an_unreadable_formula_is_refused_by_where_it_stands package::tests::repair::chart_parts_and_pivot_caches_naming_the_shifted_sheet_are_counted package::tests::repair::edits_before_the_switch_or_through_a_call_that_returns_nothing_are_refused_at_the_write package::tests::repair::qualifiers_under_a_column_insertion package::tests::repair::sheets::a_location_or_series_the_lexer_does_not_read_is_left_and_counted package::tests::repair::sheets::a_move_with_the_switch_on_changes_no_formula package::tests::repair::sheets::a_removal_changing_no_formula_sets_no_recalculation package::tests::repair::sheets::a_removal_is_counted package::tests::repair::sheets::a_removal_writes_ref_and_sets_the_recalculation package::tests::repair::sheets::a_rename_is_counted package::tests::repair::sheets::a_rename_keeps_a_shared_group_shared package::tests::repair::sheets::a_rename_or_removal_then_another_edit_is_refused_at_the_write package::tests::repair::sheets::a_rename_recorded_alone_before_the_switch_is_repaired package::tests::repair::sheets::a_rename_rewrites_every_place_and_sets_no_recalculation package::tests::repair::sheets::a_rename_to_the_same_name_or_with_nothing_naming_the_sheet_changes_nothing_else package::tests::repair::sheets::a_rename_writes_a_bare_name_bare_and_passes_an_untouched_part_through package::tests::repair::sheets::an_unreadable_formula_refuses_a_rename_or_a_removal package::tests::repair::sheets::each_pair_of_the_three_edits_is_refused_at_the_record package::tests::repair::sheets::each_pair_recorded_before_the_switch_is_refused_at_the_write package::tests::repair::sheets::the_switch_off_gives_todays_bytes_for_a_rename_and_a_removal package::tests::repair::the_report_counts_what_changed_and_what_was_left package::tests::repair::the_switch_off_gives_todays_bytes package::tests::repair::the_switch_on_without_a_shift_writes_other_edits_as_before shift::tests::an_index_through_an_insertion_and_a_deletion shift::tests::an_interval_through_an_insertion_and_a_deletion '
header() {
  note "M10 part 3 P3 $MODE log (specs/0056-reference-repair-sheets.md)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for TARGET_ROOT, under <phase>"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p3-p3, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory given as the third argument; of it the log prints workbook ids and counts alone"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> TARGET_ROOT=<target-root> bash <phase>/scripts/m10p3-p3-verify.sh $MODE $CODE_ARG <corpus>"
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

# commits: sets CODE (ruling G 6's tool commit, HEAD), GR (ruling G 3's
# README commit), GD (ruling G's doc commit), FX (the P3 fix), DOCS (the P3
# docs commit), C1 (the P3 code commit), DOC (the P3 doc commit), BASE (P2's
# record commit).
commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$CODE_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  GR=$(git rev-parse --verify "$CODE^1")
  GD=$(git rev-parse --verify "$GR^1")
  FX=$(git rev-parse --verify "$GD^1")
  DOCS=$(git rev-parse --verify "$FX^1")
  C1=$(git rev-parse --verify "$DOCS^1")
  DOC=$(git rev-parse --verify "$C1^1")
  BASE=$(git rev-parse --verify "$DOC^1")
  run "$W/log" git log -8 --format='%H %P %s' "$CODE"
  check "ruling G 6's tool commit's subject" same "$(git log -1 --format=%s "$CODE")" "M10 part 3 P3: ruling G 6, series naming the new name"
  check "its parent is ruling G 3's README commit" same "$(git log -1 --format=%s "$GR")" "M10 part 3 P3: ruling G 3, the README names the texts compared"
  check "whose parent is ruling G's doc commit" same "$(git log -1 --format=%s "$GD")" "M10 part 3 P3: commit planning docs (0056 ruling G)"
  check "whose parent is the fix commit" same "$(git log -1 --format=%s "$FX")" "M10 part 3 P3: the sheet comparison keeps refusal messages in a file"
  check "whose parent is the docs commit" same "$(git log -1 --format=%s "$DOCS")" "M10 part 3 P3: README and crate documents for a sheet's rename and removal"
  check "whose parent is the code commit" same "$(git log -1 --format=%s "$C1")" "M10 part 3 P3: LibreOffice's comparison of a rename and a removal"
  check "whose parent is the P3 doc commit" same "$(git log -1 --format=%s "$DOC")" "M10 part 3 P3: commit planning docs (0056 ruling F, P2 verification, P3 points; ROADMAP)"
  check "whose parent is P2's record commit" same "$(git log -1 --format=%s "$BASE")" "M10 part 3 P2 record: gate log, driver, corpus outputs, size record, check"
  check "that record commit is ab05c0c" same "$(git rev-parse --short=7 "$BASE")" ab05c0c
  check "each of the seven has one parent" same "$(for c in "$CODE" "$GR" "$GD" "$FX" "$DOCS" "$C1" "$DOC"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 1 1 1 1 "
  check "ruling G 6's tool commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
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

# insert_delete_same <run.sh text before> <run.sh text after>: the lines that
# build the container's command (script= and exec soffice) agree once the
# after text's rename-and-removal copy is taken as part 2's edits take it
# (copy empty, source /in/$name).
cmd_lines() { grep -E '^(  script=|exec soffice)' "$1"; }
insert_delete_same() {
  [ "$(cmd_lines "$1")" = "$(cmd_lines "$2" | sed -e 's/\${copy}//' -e 's#\$source#/in/$name#')" ] && [ -n "$(cmd_lines "$1")" ]
}

files() {
  note "## the P3 doc commit: two files, each named in the message with its sha256 (rule GN)"
  run "$W/doc-names" git diff --name-only "$BASE" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0056 alone" same "$(names "$W/doc-names")" "ROADMAP.md specs/0056-reference-repair-sheets.md "
  run "$W/doc-numstat" git diff --numstat "$BASE" "$DOC"
  check "its numstat is the brief's (ROADMAP 1 1, specs/0056 80 1)" same "$(sort -k3 "$W/doc-numstat" | tr '\t\n' ' |')" "1 1 ROADMAP.md|80 1 specs/0056-reference-repair-sheets.md|"
  run "$W/doc-msg" git log -1 --format=%B "$DOC"
  local f
  for f in ROADMAP.md specs/0056-reference-repair-sheets.md; do
    check "the message names $f with its blob's sha256" gn_ok "$DOC" "$f"
  done
  local want='ROADMAP.md 2a244411cdca3a86cce56a6d682fef70c15e1e68cfe632a7de134f6b9b6c03ad|specs/0056-reference-repair-sheets.md 892a288eb38febdfebf30c36ace5a1f927070f75bb448291fa8e1d4c0359b60c|'
  local got=""
  for f in ROADMAP.md specs/0056-reference-repair-sheets.md; do
    got+="$f $(git show "$DOC:$f" | sha256sum | cut -d' ' -f1)|"
  done
  note "read: $got"
  check "the two blobs' sha256 are the brief's" same "$got" "$want"
  accept "the same check refuses a path the commit's message does not name" not gn_ok "$DOC" README.md
  fixture "$RUN/ctl-names" 'README.md\nCHANGELOG.md\nsrc/lib.rs\n'
  accept "the same reading of a planted list with a third name gives exactly the three, and the check refuses it" \
    eval 'same "$(names "$RUN/ctl-names")" "CHANGELOG.md README.md src/lib.rs " && not same "$(names "$RUN/ctl-names")" "CHANGELOG.md README.md "'
  accept "the same reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing

  note "## the P3 code commit: its seven files; every manifest and Cargo.lock unchanged; no new dependency"
  run "$W/code-stat" git diff --stat "$DOC" "$C1"
  run "$W/code-names" git diff --name-only "$DOC" "$C1"
  check "the code commit names the seven files alone (the two notes of P2's check, the macro, its runner, the survey)" same "$(names "$W/code-names")" "crates/emend/src/package/repair.rs crates/emend/src/refs/repair.rs tools/ref-survey/lo/Repair.xba tools/ref-survey/lo/run.sh tools/ref-survey/src/lo.rs tools/ref-survey/src/lo_sheets.rs tools/ref-survey/src/main.rs "
  run "$W/lock" git diff --stat "$BASE" "$CODE" -- Cargo.lock ':(glob)**/Cargo.toml'
  check "Cargo.lock and every Cargo.toml are unchanged (no diff output)" same "$(wc -c <"$W/lock" | tr -d ' ')" 0
  run "$RUN/ctl-lock" git diff --name-only 8bc601f e64878b -- Cargo.lock ':(glob)**/Cargo.toml'
  accept "the same pathspec over 8bc601f..e64878b (part 1, which added the feature) names exactly the lock and four manifests, the root's included" same "$(names "$RUN/ctl-lock")" "Cargo.lock Cargo.toml crates/emend/Cargo.toml tools/ref-survey/Cargo.toml tools/size-probe/Cargo.toml "
  SHOW="git show <code commit>:crates/emend/src/refs/repair.rs | grep -n -B 1 -E '^pub\(crate\) fn remove_qualifiers\('"
  run "$W/rq" bash -c 'git show "$1:crates/emend/src/refs/repair.rs" | grep -n -B 1 -E "^pub\(crate\) fn remove_qualifiers\("' _ "$C1"
  check "remove_qualifiers is under #[cfg(test)] and no allowance (planning's answer of 2026-12-09, to be ruling G 1)" same "$(sed -n 1p "$W/rq" | sed -E 's/^[0-9]+-//')" "#[cfg(test)]"
  SHOW="git show <code commit>:crates/emend/src/package/repair.rs | awk '/Hyperlink locations left as written/,/pub hyperlinks_left/'"
  run "$W/hl" bash -c 'git show "$1:crates/emend/src/package/repair.rs" | awk "/Hyperlink locations left as written/,/pub hyperlinks_left/"' _ "$C1"
  check "hyperlinks_left's documentation says a removal also counts a location that cannot be read (its lines joined)" eval 'sed -E "s#^ *///? ?##" "$W/hl" | tr "\n" " " | grep -q -F "On a removal: every location that names the removed sheet, and every location that cannot be read"'
  accept "the same reading refuses the documentation at P2's record commit" eval 'not bash -c '"'"'git show "$1:crates/emend/src/package/repair.rs" | awk "/Hyperlink locations/,/pub hyperlinks_left/" | sed -E "s#^ *///? ?##" | tr "\n" " " | grep -q -F "On a removal: every location that names the removed sheet, and every location that cannot be read"'"'"' _ "$BASE"'
  SHOW="git show <base>:tools/ref-survey/lo/run.sh > <run>/gate/run-before.sh; git show <code commit>:tools/ref-survey/lo/run.sh > <run>/gate/run-after.sh"
  run "$W/runsh" bash -c 'git show "$1:tools/ref-survey/lo/run.sh" >"$3/run-before.sh" && git show "$2:tools/ref-survey/lo/run.sh" >"$3/run-after.sh"' _ "$BASE" "$C1" "$W"
  SHOW="grep -E '^(  script=|exec soffice)' <run>/gate/run-before.sh <run>/gate/run-after.sh"
  run "$W/runsh-lines" grep -E '^(  script=|exec soffice)' "$W/run-before.sh" "$W/run-after.sh"
  check "part 2's insert and delete build the same container command as before (copy empty, source /in/\$name)" insert_delete_same "$W/run-before.sh" "$W/run-after.sh"
  accept "the same check refuses the after text as written (it names \$source)" eval 'not same "$(cmd_lines "$W/run-before.sh")" "$(cmd_lines "$W/run-after.sh")"'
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

  note "## the P3 docs commit: README.md and the crate's package.rs alone"
  run "$W/docs-stat" git diff --stat "$C1" "$DOCS"
  run "$W/docs-names" git diff --name-only "$C1" "$DOCS"
  check "the docs commit names README.md and crates/emend/src/package.rs alone" same "$(names "$W/docs-names")" "README.md crates/emend/src/package.rs "
  SHOW="git diff -U0 <code commit> <docs commit> -- crates/emend/src/package.rs | grep -E '^[-+] ' | grep -v -E '^[-+] +///'"
  run "$W/docs-code" bash -c 'git diff -U0 "$1" "$2" -- crates/emend/src/package.rs | grep -E "^[-+] " | grep -v -E "^[-+] +///"' _ "$C1" "$DOCS"
  check "package.rs changes documentation lines alone (no other changed line)" same "$(wc -c <"$W/docs-code" | tr -d ' ')" 0
  SHOW="git diff <code commit> <docs commit> -- README.md"
  run "$W/readme-diff" git diff "$C1" "$DOCS" -- README.md

  note "## the P3 fix commit: the survey's lo_sheets.rs alone"
  run "$W/fix-stat" git diff --stat "$DOCS" "$FX"
  run "$W/fix-names" git diff --name-only "$DOCS" "$FX"
  check "the fix commit names tools/ref-survey/src/lo_sheets.rs alone" same "$(names "$W/fix-names")" "tools/ref-survey/src/lo_sheets.rs "

  note "## ruling G's doc commit: specs/0056 alone, named with its sha256 (rule GN)"
  run "$W/gd-names" git diff --name-only "$FX" "$GD"
  check "ruling G's doc commit names specs/0056 alone" same "$(names "$W/gd-names")" "specs/0056-reference-repair-sheets.md "
  run "$W/gd-numstat" git diff --numstat "$FX" "$GD"
  check "its numstat is the ruling's (44 0)" same "$(tr '\t\n' ' |' <"$W/gd-numstat")" "44 0 specs/0056-reference-repair-sheets.md|"
  check "the message names specs/0056 with its blob's sha256" gn_ok "$GD" specs/0056-reference-repair-sheets.md
  check "the blob's sha256 is the ruling's" same "$(git show "$GD:specs/0056-reference-repair-sheets.md" | sha256sum | cut -d' ' -f1)" c62dbb563a4092bb88e0e8eb9579fa601591d5d1c0e9048387196ea572b0fc93

  note "## ruling G 3's README commit: README.md alone"
  run "$W/gr-names" git diff --name-only "$GD" "$GR"
  check "ruling G 3's commit names README.md alone" same "$(names "$W/gr-names")" "README.md "
  SHOW="git diff <ruling G's doc commit> <ruling G 3's commit> -- README.md"
  run "$W/gr-diff" git diff "$GD" "$GR" -- README.md

  note "## ruling G 6's tool commit: the survey's lo_sheets.rs alone"
  run "$W/gt-stat" git diff --stat "$GR" "$CODE"
  run "$W/gt-names" git diff --name-only "$GR" "$CODE"
  check "ruling G 6's commit names tools/ref-survey/src/lo_sheets.rs alone" same "$(names "$W/gt-names")" "tools/ref-survey/src/lo_sheets.rs "

  note "## the gate files checked against the diff (specs/0001 \"Rules for every phase\")"
  local gf="scripts/check.sh scripts/privacy.sh scripts/privacy-patterns.txt scripts/privacy-identity.txt scripts/sys-allowlist.txt scripts/install-hooks.sh scripts/counting.sh scripts/gate-self-test.sh scripts/lo-check.sh .gitignore .github/workflows"
  note "gate files: $gf"
  # shellcheck disable=SC2086
  SHOW="git diff --name-only <base> <head commit> -- $gf"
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
  note "## the refs tests under refs and the repair tests under rowcol and refs, host and i686 (Acceptance, second bullet), and the survey's own"
  local t
  for t in host "$I686"; do
    local a=() tag=host
    [ "$t" = host ] || { a=(--target "$t"); tag=i686; }
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend --features refs ${a[*]} --lib refs::"
    run "$W/refs-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend --features refs "${a[@]}" --lib refs::
    check "$tag: the refs tests exit 0" same "$RC" 0
    check "$tag: exactly $WANT_REFS_TESTS tests ran" same "$(executed_tests "$W/refs-$tag")" "$WANT_REFS_TESTS"
    check "$tag: each of the $WANT_REFS_TESTS named tests printed ok" same "$(refs_ok "$W/refs-$tag")" "$REFS_NAMES"
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend --features rowcol,refs ${a[*]} --lib -- package::tests::repair package::repair::tests shift::tests"
    run "$W/repair-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend --features rowcol,refs "${a[@]}" --lib -- package::tests::repair package::repair::tests shift::tests
    check "$tag: the repair tests exit 0" same "$RC" 0
    check "$tag: exactly $WANT_REPAIR_TESTS tests ran" same "$(executed_tests "$W/repair-$tag")" "$WANT_REPAIR_TESTS"
    check "$tag: each of the $WANT_REPAIR_TESTS named tests printed ok" same "$(repair_ok "$W/repair-$tag")" "$REPAIR_NAMES"
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p ref-survey ${a[*]}"
    run "$W/survey-tests-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p ref-survey "${a[@]}"
    check "$tag: the survey's tests exit 0" same "$RC" 0
    check "$tag: the survey's tests ran exactly $WANT_SURVEY_TESTS" same "$(executed_tests "$W/survey-tests-$tag")" "$WANT_SURVEY_TESTS"
  done
  fixture "$RUN/ctl-tests" 'test refs::tests::a_qualified_name ... ok\ntest refs::tests::a_quoted_sheet ... FAILED\ntest package::tests::repair::sheets::a_rename_is_counted ... ok\ntest package::tests::repair::a_defined_name_is_repaired ... FAILED\ntest result: FAILED. 2 passed; 2 failed; 0 ignored\ntest result: ok. 3 passed; 0 failed; 0 ignored\n'
  accept "executed_tests over a planted output reads exactly 7" same "$(executed_tests "$RUN/ctl-tests")" 7
  accept "refs_ok over the same output reads exactly the one ok refs test" same "$(refs_ok "$RUN/ctl-tests")" "tests::a_qualified_name "
  accept "repair_ok over the same output reads exactly the one ok repair test" same "$(repair_ok "$RUN/ctl-tests")" "package::tests::repair::sheets::a_rename_is_counted "
  accept "repair_ok over a missing output reads nothing, and the check refuses it" eval 'same "$(repair_ok "$RUN/ctl-nosuch")" "" && not same "$(repair_ok "$RUN/ctl-nosuch")" "$REPAIR_NAMES"'

  note "## the crate's tests in five feature sets, host (point 5: with refs off, or the switch off, every existing test passes)"
  local set got=""
  for set in none refs rowcol refs-rowcol all; do
    local f=()
    case $set in refs) f=(--features refs) ;; rowcol) f=(--features rowcol) ;; refs-rowcol) f=(--features refs,rowcol) ;; all) f=(--all-features) ;; esac
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend ${f[*]}"
    run "$W/full-$set" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend "${f[@]}"
    check "the crate's tests ($set) exit 0" same "$RC" 0
    got+="$set $(executed_tests "$W/full-$set")|"
  done
  note "tests run by feature set: $got"
  check "the counts are $WANT_FULL" same "$got" "$WANT_FULL"
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend --features refs,rowcol --target $I686"
  run "$W/full-refs-rowcol-i686" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend --features refs,rowcol --target "$I686"
  check "i686: the crate's tests (refs-rowcol) exit 0" same "$RC" 0
  check "i686: they ran as many as on the host" same "$(executed_tests "$W/full-refs-rowcol-i686")" "$(executed_tests "$W/full-refs-rowcol")"

  note "## clippy and doc: no feature, refs alone, rowcol alone, refs and rowcol, every feature (gotcha 2026-11-09)"
  for set in none refs rowcol refs-rowcol all; do
    local f=()
    case $set in refs) f=(--features refs) ;; rowcol) f=(--features rowcol) ;; refs-rowcol) f=(--features refs,rowcol) ;; all) f=(--all-features) ;; esac
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo clippy --locked -p emend --all-targets ${f[*]} -- -D warnings"
    run "$W/clippy-$set" env CARGO_TARGET_DIR="$TR/main" cargo clippy --locked -p emend --all-targets "${f[@]}" -- -D warnings
    check "clippy ($set) exits 0" same "$RC" 0
    SHOW="CARGO_TARGET_DIR=<target-root>/main RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps ${f[*]}"
    run "$W/doc-$set" env CARGO_TARGET_DIR="$TR/main" RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps "${f[@]}"
    check "doc ($set) exits 0" same "$RC" 0
  done
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo clippy --locked -p ref-survey --all-targets -- -D warnings"
  run "$W/clippy-survey" env CARGO_TARGET_DIR="$TR/main" cargo clippy --locked -p ref-survey --all-targets -- -D warnings
  check "clippy (the survey) exits 0" same "$RC" 0

  note "## scripts/msrv.sh, once"
  SHOW="CARGO_TARGET_DIR=<target-root>/msrv scripts/msrv.sh"
  run "$W/msrv" env CARGO_TARGET_DIR="$TR/msrv" scripts/msrv.sh
  check "scripts/msrv.sh exits 0" same "$RC" 0
  check "its last line is PASS msrv 1.89" same "$(tail -n 1 "$W/msrv")" "PASS msrv 1.89"
  check "eight commands, each exit 0, test counts $WANT_MSRV" same "$(msrv_summary "$W/msrv")" "$WANT_MSRV"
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
    note "the refs probe's sections: $rs (the cost of refs, the lexer alone: $((rs - fs))); at P2: $PRIOR_REFS_PROBE; this run less that: $((rs - PRIOR_REFS_PROBE)) (printed, not checked)"
    note "the rowcol probe's sections: $rc0; built with refs, the switch on: $rc1"
    note "the repair's cost, the shift and sheet rules linked (the rowcol probe, which calls the four shifts, rename_sheet and remove_sheet with the switch on, with refs less without): $((rc1 - rc0)); at P2: $PRIOR_REPAIR_COST; this run less that: $((rc1 - rc0 - PRIOR_REPAIR_COST)) (printed, not checked)"
    check "the format probe's sections are $WANT_PROBE" same "$fs" "$WANT_PROBE"
    check "the budget is $WANT_BUDGET" same "$((fs - zx))" "$WANT_BUDGET"
  fi
}

# messages_known <refusals file>: every line's message (the fourth field)
# stands, quoted, in the crate's source at P2's record commit, so it is one
# the core gave before P3. The file is read here and never printed.
messages_known() {
  local m
  [ -f "$1" ] || return 1
  while IFS= read -r m; do
    git grep -q -F "\"$m\"" "$PRE" -- crates/emend/src || return 1
  done < <(awk -F '\t' '{ print $4 }' "$1")
}
# lo_total <compare output> <group> <edit> <key>: a total line's value.
lo_total() { awk -F '\t' -v g="$2" -v e="$3" -v k="$4" '$1 == "total" && $2 == g && $3 == e && $4 == k { print $5 }' "$1"; }
# lo_sum <compare output> <key>: the key's totals over both groups and edits.
lo_sum() { awk -F '\t' -v k="$2" '$1 == "total" && $4 == k { n += $5; seen = 1 } END { if (seen) print n }' "$1"; }
# summary_of <output> <key>: a "summary" line's value.
summary_of() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3 }' "$1"; }
# corpus_lines_bad <output> <form>: the count of a mode's lines that are a
# corpus member's (the first field 12 hex digits) and not of the form: for
# "compare", id, rename or remove, a key of lower-case letters and
# underscores, digits; for "prepare", id, rename or remove, emend or
# refused_at, a lower-case word (or id, sample, none); for "run", id, rename
# or remove, lo, a lower-case word or "stderr_other <digits>".
corpus_lines_bad() {
  awk -F '\t' -v form="$2" '
    $1 ~ /^[0-9a-f]+$/ && length($1) == 12 {
      ok = 0
      if (form == "compare") ok = (NF == 4 && $2 ~ /^(rename|remove)$/ && $3 ~ /^[a-z_]+$/ && $4 ~ /^[0-9]+$/)
      if (form == "prepare") ok = (NF == 4 && $2 ~ /^(rename|remove)$/ && $3 ~ /^(emend|refused_at)$/ && $4 ~ /^[a-z]+$/) || (NF == 3 && $2 == "sample" && $3 == "none")
      if (form == "run") ok = (NF == 4 && $2 ~ /^(rename|remove)$/ && $3 == "lo" && $4 ~ /^([a-z]+|stderr_other [0-9]+)$/)
      if (!ok) n++
    }
    END { print n + 0 }' "$1"
}

lo_comparison() {
  note "## the LibreOffice comparison of a rename and a removal (P3): the sample, emend's and LibreOffice's edits, the open check, the comparison"
  note "image: $LO_IMAGE_PIN, run by tools/ref-survey/lo/run.sh with --network=none and the Repair Basic module (tools/ref-survey/lo/Repair.xba); no pull, no install, no elevation"
  note "the macro renames the sheet to the survey's fixed fictional name; as in part 2, a protected sheet with no password is unprotected on LibreOffice's side only"
  local RS="$TR/main/release/ref-survey" LG="$RUN/lo-gen" LO="$RUN/lo" members pairs written refused n
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo build --locked --release -p ref-survey"
  run "$W/survey-build" env CARGO_TARGET_DIR="$TR/main" cargo build --locked --release -p ref-survey
  check "the survey's release build exits 0" same "$RC" 0
  SHOW="podman image exists $LO_IMAGE_PIN"
  run "$W/lo-image" podman image exists "$LO_IMAGE_PIN"
  check "the pinned image is present locally (podman image exists exits 0)" same "$RC" 0
  mkdir -p "$LG"
  SHOW="<target-root>/main/release/ref-survey --lo-sheets-generate <run>/lo-gen"
  run "$W/lo-generate" "$RS" --lo-sheets-generate "$LG"
  check "the generator exits 0" same "$RC" 0
  check "it wrote the five generated workbooks" same "$(tr '\t' ' ' <"$W/lo-generate" | tr '\n' '|')" "$(printf '%s' "$WANT_GENERATED")"
  SHOW="<target-root>/main/release/ref-survey --lo-sheets-prepare <corpus> <run>/lo-gen <run>/lo"
  run "$W/lo-prepare" "$RS" --lo-sheets-prepare "$CORPUS" "$LG" "$LO"
  check "the sample's preparation exits 0" same "$RC" 0
  check "it read the $WANT_WORKBOOKS corpus workbooks and the 5 generated" same "$(summary_of "$W/lo-prepare" corpus_workbooks) $(summary_of "$W/lo-prepare" generated_workbooks)" "$WANT_WORKBOOKS 5"
  check "every corpus line it printed is an id, an edit and a word (none other)" same "$(corpus_lines_bad "$W/lo-prepare" prepare)" 0
  members=$(summary_of "$W/lo-prepare" sample_members)
  check "the sample's member count was read (digits)" digits "$members"
  note "sample members: $members; corpus workbooks with no worksheet part 2's round trip writes on the row axis: $(summary_of "$W/lo-prepare" no_sample) (printed)"
  SHOW="the corpus ids of <run>/lo/plan.tsv, and the corpus ids of records/logs/m10p2-p3/comparison.txt (part 2's sample), each sorted and unique"
  run "$W/lo-ids" bash -c 'cut -f1 "$1" | grep -v "^gen-" | sort -u | tr "\n" " "; echo; git show "HEAD:records/logs/m10p2-p3/comparison.txt" | cut -f1 | grep -E "^[0-9a-f]{12}$" | sort -u | tr "\n" " "; echo' _ "$LO/plan.tsv"
  check "the corpus members are part 2's sample's (point 1)" eval '[ -n "$(sed -n 1p "$W/lo-ids")" ] && same "$(sed -n 1p "$W/lo-ids")" "$(sed -n 2p "$W/lo-ids")"'
  pairs=$(wc -l <"$LO/plan.tsv" | tr -d ' ')
  check "the plan holds two edits per member" same "$pairs" "$((members * 2))"
  check "emend wrote every rename (point 2)" same "$(awk -F '\t' '$4 == "rename" && $5 == "written"' "$LO/plan.tsv" | wc -l | tr -d ' ')" "$members"
  written=$(awk -F '\t' '$5 == "written"' "$LO/plan.tsv" | wc -l | tr -d ' ')
  refused=$(awk -F '\t' '$5 == "refused"' "$LO/plan.tsv" | wc -l | tr -d ' ')
  note "emend's edits: written $written, refused $refused (removals the core refuses, counted and skipped, point 2)"
  check "written + refused = the plan's pairs" same "$((written + refused))" "$pairs"
  check "the refusals file holds one line per refused edit" same "$(wc -l <"$LO/refusals.tsv" | tr -d ' ')" "$refused"
  note "refusals by edit and where they came (the file's messages are never printed): $(cut -f2,3 "$LO/refusals.tsv" | sort | uniq -c | tr -s ' \t\n' ' ')"
  check "every refusal's message is one the core gave before P3 (it stands in the source at $PRE)" messages_known "$LO/refusals.tsv"
  mkdir -p "$RUN/ctl-known"
  fixture "$RUN/ctl-known/refusals.tsv" 'x\tremove\tcall\t%s\n' "$LASTSHEET"
  fixture "$RUN/ctl-known/unknown.tsv" 'x\tremove\tcall\tno core gives this planted message\n'
  accept "the same check passes a planted line of the last-sheet message and refuses a planted unknown message" eval 'messages_known "$RUN/ctl-known/refusals.tsv" && not messages_known "$RUN/ctl-known/unknown.tsv"'

  SHOW="bash tools/ref-survey/lo/run.sh <corpus> <run>/lo-gen <run>/lo 600"
  run "$W/lo-run" bash tools/ref-survey/lo/run.sh "$CORPUS" "$LG" "$LO" 600
  check "LibreOffice's edits ran (run.sh exits 0)" same "$RC" 0
  check "every corpus line it printed is an id, an edit and an outcome (none other)" same "$(corpus_lines_bad "$W/lo-run" run)" 0
  check "LibreOffice wrote every edit emend wrote" same "$(grep -c -P '\tlo\twritten$' "$W/lo-run")" "$written"
  check "and skipped every edit emend refused" same "$(grep -c -P '\tlo\tskipped$' "$W/lo-run")" "$refused"
  note "LibreOffice's edits: stderr lines other than the javaldx line, summed: $(awk -F '\t' '$4 ~ /^stderr_other / { split($4, a, " "); n += a[2] } END { print n + 0 }' "$W/lo-run") (printed)"

  note "## every emend output of the sample opened by LibreOffice (scripts/lo-check.sh, lo_check)"
  SHOW="for each <run>/lo/emend/<id>-<edit>.xlsx: lo_check <it> <run>/lo-open/<id>-<edit> <run>/lo-open/<id>-<edit>.reason <it> (LO_IMAGE $LO_IMAGE_PIN, LO_TIMEOUT 600); counted"
  run "$W/lo-open" bash -c '
    . scripts/lo-check.sh
    LO_IMAGE=$1 LO_TIMEOUT=600
    mkdir -p "$3" || exit 2
    n=0 ok=0 fail=0 err=0
    for f in "$2"/emend/*.xlsx; do
      [ -e "$f" ] || continue
      b=${f##*/}; b=${b%.xlsx}
      lo_check "$f" "$3/$b" "$3/$b.reason" "$f"
      rc=$?; n=$((n + 1))
      case $rc in 0) ok=$((ok + 1));; 1) fail=$((fail + 1)); echo "fail $b";; *) err=$((err + 1)); echo "error $b";; esac
    done
    echo "opened $n ok $ok fail $fail error $err"' _ "$LO_IMAGE_PIN" "$LO" "$RUN/lo-open"
  check "every emend output opened without error (ok = $written, no fail, no error; point 4)" same "$(tail -n 1 "$W/lo-open")" "opened $written ok $written fail 0 error 0"

  note "## the comparison"
  SHOW="<target-root>/main/release/ref-survey --lo-sheets-compare <run>/lo"
  run "$W/lo-compare" "$RS" --lo-sheets-compare "$LO"
  check "the comparison exits 0" same "$RC" 0
  check "every corpus line it printed is an id, an edit, a key and a count (none other)" same "$(corpus_lines_bad "$W/lo-compare" compare)" 0
  check "no list line is a corpus member's (lists for generated members alone)" same "$(awk -F '\t' '$3 == "list" && $1 !~ /^gen-/' "$W/lo-compare" | wc -l | tr -d ' ')" 0
  check "it read every pair of the plan" same "$(summary_of "$W/lo-compare" pairs)" "$pairs"
  check "every pair emend and LibreOffice wrote was compared (compared = $written)" same "$(lo_sum "$W/lo-compare" compared)" "$written"
  check "every refused pair was counted as skipped (lo_skipped = $refused)" same "$(lo_sum "$W/lo-compare" lo_skipped)" "$refused"
  check "no count fell under a key the mode does not print (unlisted_key 0)" same "$(lo_sum "$W/lo-compare" unlisted_key)" 0
  check "no output was unreadable (the unreadable totals sum to 0)" same "$(lo_sum "$W/lo-compare" unreadable)" 0
  n=$(lo_sum "$W/lo-compare" texts_compared)
  check "texts compared > 0" eval 'digits "$n" && [ "$n" -gt 0 ]'
  awk -F '\t' '$1 == "total" && $5 != 0 { print "# comparison: " $2 " " $3 " " $4 " " $5 }' "$W/lo-compare"
  note "comparison: every key not printed above is 0 in every group and edit; differences are findings for planning's ruling and neither fail nor pass this run (point 4)"

  note "## the comparison's controls"
  mkdir -p "$RUN/ctl-lo/emend" "$RUN/ctl-lo/lo" "$RUN/ctl-lo-none/emend"
  printf 'gen-sheet\tgen-sheet.xlsx\t0\trename\twritten\n' >"$RUN/ctl-lo/plan.tsv"
  cp "$LO/emend/gen-sheet-rename.xlsx" "$RUN/ctl-lo/emend/gen-sheet-rename.xlsx"
  cp "$LO/emend/gen-sheet-rename.xlsx" "$RUN/ctl-lo/lo/gen-sheet-rename.xlsx"
  SHOW="<target-root>/main/release/ref-survey --lo-sheets-compare <run>/ctl-lo (emend's gen-sheet rename as both outputs)"
  run "$RUN/ctl-lo-compare" "$RS" --lo-sheets-compare "$RUN/ctl-lo"
  accept "a pair of one output against itself: compared 1, texts compared 6, equal 6, differing 0, one only 0, series equal 2, link_emend_new = link_lo_new = 1" same "$(for k in compared texts_compared texts_equal texts_differing one_only series_equal link_emend_new link_lo_new; do lo_total "$RUN/ctl-lo-compare" generated rename "$k"; done | tr '\n' ' ')" "1 6 6 0 0 2 1 1 "
  cp "$RUN/ctl-lo/plan.tsv" "$RUN/ctl-lo-none/plan.tsv"
  cp "$LO/emend/gen-sheet-rename.xlsx" "$RUN/ctl-lo-none/emend/gen-sheet-rename.xlsx"
  SHOW="<target-root>/main/release/ref-survey --lo-sheets-compare <run>/ctl-lo-none (no LibreOffice output)"
  run "$RUN/ctl-lo-none-compare" "$RS" --lo-sheets-compare "$RUN/ctl-lo-none"
  accept "a pair with no LibreOffice output: lo_written 0 and compared 0, which the every-pair check refuses" eval 'same "$(lo_total "$RUN/ctl-lo-none-compare" generated rename lo_written) $(lo_sum "$RUN/ctl-lo-none-compare" compared)" "0 0" && not same "$(lo_sum "$RUN/ctl-lo-none-compare" compared)" 1'
  accept "lo_sum over a missing output reads nothing, which the digits check refuses" not digits "$(lo_sum "$RUN/ctl-nosuch" compared)"
  fixture "$RUN/ctl-lines" '0123456789ab\trename\ttexts_equal\t3\n0123456789ab\trename\tlist\tcell X!A1\n0123456789ab\tremove\temend\twritten\n'
  accept "corpus_lines_bad counts the planted list line and the planted prepare line in a compare output (exactly 2)" same "$(corpus_lines_bad "$RUN/ctl-lines" compare)" 2
  mkdir -p "$RUN/ctl-lo-skip/lo" "$RUN/ctl-lo-bad/lo"
  printf 'gen-full\tgen-full.xlsx\t0\tremove\trefused\n' >"$RUN/ctl-lo-skip/plan.tsv"
  SHOW="bash tools/ref-survey/lo/run.sh <corpus> <run>/lo-gen <run>/ctl-lo-skip 600 (a removal emend refused)"
  run "$RUN/ctl-lo-skip-run" bash tools/ref-survey/lo/run.sh "$CORPUS" "$LG" "$RUN/ctl-lo-skip" 600
  accept "run.sh skips a removal emend refused, writes nothing for it and exits 0" eval 'same "$RC" 0 && same "$(sed -n 1p "$RUN/ctl-lo-skip-run")" "$(printf "gen-full\tremove\tlo\tskipped")" && [ ! -e "$RUN/ctl-lo-skip/lo/gen-full-remove.xlsx" ]'
  printf 'gen-quoted\tgen-quoted.xlsx\t7\trename\twritten\n' >"$RUN/ctl-lo-bad/plan.tsv"
  SHOW="bash tools/ref-survey/lo/run.sh <corpus> <run>/lo-gen <run>/ctl-lo-bad 600 (a sheet position the workbook does not have)"
  run "$RUN/ctl-lo-bad-run" bash tools/ref-survey/lo/run.sh "$CORPUS" "$LG" "$RUN/ctl-lo-bad" 600
  accept "run.sh reports a macro error on a rename as failed, writes no output and still exits 0" eval 'same "$RC" 0 && same "$(sed -n 1p "$RUN/ctl-lo-bad-run")" "$(printf "gen-quoted\trename\tlo\tfailed")" && [ ! -e "$RUN/ctl-lo-bad/lo/gen-quoted-rename.xlsx" ]'
  mkdir -p "$RUN/ctl-lo-open"
  fixture "$RUN/ctl-lo-open/not-a-workbook.xlsx" 'not a zip archive\n'
  SHOW="lo_check <run>/ctl-lo-open/not-a-workbook.xlsx (a planted text file)"
  run "$RUN/ctl-lo-open-run" bash -c '. scripts/lo-check.sh; LO_IMAGE=$1 LO_TIMEOUT=600; lo_check "$2/not-a-workbook.xlsx" "$2/w" "$2/reason" "$2/not-a-workbook.xlsx"; echo "lo_check $?"' _ "$LO_IMAGE_PIN" "$RUN/ctl-lo-open"
  accept "the open check does not pass a planted file that is not a workbook (status other than 0)" eval 'grep -q -E "^lo_check [12]$" "$RUN/ctl-lo-open-run"'
}

scans() {
  note "## the text scans: the seven commits' messages and added or changed files (CLAUDE.md; specs/0001 Scans)"
  local c f
  for c in "$DOC" "$C1" "$DOCS" "$FX" "$GD" "$GR" "$CODE"; do
    git log -1 --format=%B "$c" >"$W/msg-$(git rev-parse --short=7 "$c")"
  done
  local list=("$W"/msg-*)
  git diff --name-only "$BASE" "$CODE" >"$W/changed"
  while IFS= read -r f; do list+=("$REPO/$f"); done <"$W/changed"
  note "the scanned files: the seven messages and the $(wc -l <"$W/changed" | tr -d ' ') files of the range"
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

  note "## the email pattern of scripts/privacy.sh over this script's own text"
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p3-p3-verify.sh"
  run "$W/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "this script's text holds no address (grep exit 1, no line)" same "$RC:$(wc -c <"$W/email-self" | tr -d ' ')" "1:0"
  fixture "$RUN/ctl-email" 'write to someone%sexample.org\n' '@'
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"

  note "## the privacy range scan"
  SHOW="scripts/privacy.sh --range <base>..HEAD"
  run "$W/privacy" scripts/privacy.sh --range "$BASE..HEAD"
  check "privacy exits 0" same "$RC" 0
  check "privacy: 7 commits, 0 findings" grep -q -E '^privacy: 7 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"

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

# message_scan: no line of the refusals files' message column stands in
# this log so far or in any file under <run>/gate, the files the log prints
# (ruling E 3). The pattern list is under <run>, never printed; it is
# checked to hold one line per refusals line, so the scan is not empty.
message_scan() {
  note "## the log and the files it prints hold no refusal's message (ruling E 3)"
  awk -F '\t' '{ print $4 }' "$RUN/lo/refusals.tsv" 2>/dev/null >"$RUN/messages.txt"
  check "the pattern list holds one message per line of the refusals file, and at least one" eval '[ -s "$RUN/messages.txt" ] && same "$(wc -l <"$RUN/messages.txt" | tr -d " ")" "$(wc -l <"$RUN/lo/refusals.tsv" | tr -d " ")"'
  SHOW="grep -r -l -F -f <run>/messages.txt <run>/gate.log <run>/gate"
  run "$PHASE/message-scan-$(basename "$RUN")" grep -r -l -F -f "$RUN/messages.txt" "$RUN/gate.log" "$W"
  check "no message stands in the log so far or under <run>/gate (grep exit 1, no line)" same "$RC:$(wc -c <"$PHASE/message-scan-$(basename "$RUN")" | tr -d ' ')" "1:0"
  mkdir -p "$RUN/ctl-message"
  fixture "$RUN/ctl-message/patterns.txt" '%s\n' "$LASTSHEET"
  fixture "$RUN/ctl-message/printed.txt" 'refusal\trm.call\t%s\t2\n' "$LASTSHEET"
  accept "the same grep finds a planted printed message" grep -r -q -F -f "$RUN/ctl-message/patterns.txt" "$RUN/ctl-message/printed.txt"
}

previous_targets() {
  note "## the previous phases' build targets, listed (specs/0001 \"One target root per phase\"; not removed by this script)"
  local d
  for d in "$HOME"/.cache/emend-build/m10p3-p2/target "$HOME"/.cache/emend-build/m10p3-p2/*-target "$HOME"/.cache/emend-build/m10p3-p2/dry/d*/target "$HOME"/.cache/emend-build/m10p3-p2/run*/target "$HOME"/.cache/emend-build/m10p3-p1/*-target; do
    [ -d "$d" ] || continue
    note "target: <home>${d#"$HOME"} $(du -sb "$d" | cut -f1) bytes"
  done
}

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p3p3)" emend-no-such-tool-m10p3p3 && not tools_missing emend-no-such-tool-m10p3p3 >/dev/null'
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
  lo_comparison
  scans
}

main() {
  header
  gate
  guard_controls
  message_scan
  null_scan
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
