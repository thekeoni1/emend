#!/usr/bin/env bash
# Milestone 10 part 3 P2 (specs/0056-reference-repair-sheets.md, "The
# one-edit rule", "Where a rename is applied", "The rule on a removal",
# "Unreadable formulas", "The report", "Acceptance" second and third
# bullets, "P2: the brief's points", planning ruling D; planning's P2 brief
# of 2026-12-09; specs/0001 "Rules for every phase"; specs/0051 ruling L;
# specs/0054 ruling F; specs/0055 rulings K and M). Modelled on P1's
# driver (the commits, the gate, the tests, the size figures, the scans),
# part 2 P2's (the corpus argument, the round trip's checks and their
# controls, the fidelity harness over the first outputs) and part 2's
# close-out (the LibreOffice open check, its output in lo-open.out, not
# beside a directory of the same name).
#
# Usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p3-p2-verify.sh gate <code commit> <corpus>
#
# Writes RUN_DIR/gate.log (RUN_DIR must not exist): the environment line,
# the commits and what each holds, the gate at the code commit, the refs
# tests and the repair tests on the host and on i686-unknown-linux-musl,
# the crate's tests in five feature sets, the survey's tests, clippy and
# doc in five feature sets, scripts/msrv.sh, the size figures (the format
# probe and the budget checked; the refs probe and the repair's cost
# printed), the corpus's rename round trip and removal run (counts per
# workbook id and totals, the refusals counted per place; their messages
# go to a file under <run> that is read and never printed, ruling E 1),
# the fidelity harness over both runs' outputs, LibreOffice's opening of
# every removal output (the pinned image, --network=none), the text scans,
# the privacy range scan and the null-byte scan. <code commit> is HEAD,
# ruling E's fix commit; its parent is ruling E's doc commit, then ruling
# D's fix commit, ruling D's doc commit, the P2 code commit, then the P2
# doc commit, whose parent is P1's record commit 093b745. <corpus> is the private corpus directory; the log names it
# <corpus> and prints of it only workbook ids and counts.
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

USAGE="usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p3-p2-verify.sh gate <code commit> <corpus>"
MODE=${1:-}
CODE_ARG=${2:-}
CORPUS_ARG=${3:-}
RUN=${RUN_DIR:-}
TR=${TARGET_ROOT:-}
if [ "$#" -ne 3 ] || [ -z "$RUN" ] || [ -z "$TR" ] || [ -z "$CORPUS_ARG" ]; then echo "$USAGE" >&2; exit 2; fi
[ "$MODE" = gate ] || { echo "$USAGE" >&2; exit 2; }
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 size findmnt pgrep sleep kill du printf ls uniq podman timeout"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p3-p2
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
readonly WANT_SURVEY_TESTS=19
readonly WANT_WORKBOOKS=39
readonly LO_IMAGE_PIN=localhost/emend-lo:25.2.3-2-deb13u6
# Part 2's close-out record commit: a refusal's message is one the core gave
# before this part when it stands, quoted, in the source at this commit.
readonly PART2=797163c
# The generic last-sheet message, the planted controls' one message of the
# core, assembled from two parts so that this script's own text, which the
# log prints, does not hold it whole (ruling E 3: the log holds no line of
# the refusals file's messages).
LASTSHEET="the last sheet"
LASTSHEET="$LASTSHEET cannot be removed"
readonly LASTSHEET
# The figures recorded at P1 (records/size-m10p3-2026-12-10-127f321.md);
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
refs_ok() { { grep -E '^test refs::(repair::)?tests::[a-z_]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test refs::((repair::)?tests::[a-z_]+) .*/\1/' | sort | tr '\n' ' '; }
# repair_ok <cargo test output>: the repair tests (package::tests::repair,
# its sheets module, package::repair::tests, shift::tests) that printed
# "... ok", sorted, each followed by one space.
repair_ok() { { grep -E '^test (package::tests::repair(::sheets)?|package::repair::tests|shift::tests)::[a-z_]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test ([a-z_:]+) .*/\1/' | sort | tr '\n' ' '; }
readonly REFS_NAMES='repair::tests::a_formula_naming_the_sheet_twice repair::tests::a_location_is_read_as_one_reference_or_left repair::tests::a_name_that_reads_as_a_cell_reference_or_a_boolean_is_quoted repair::tests::a_name_that_starts_with_a_digit_is_quoted repair::tests::a_name_with_an_apostrophe repair::tests::a_removal_writes_ref_in_the_qualifiers_place repair::tests::a_removed_qualifier_reads_back_as_the_deleted_sheet_kind repair::tests::a_rename_and_back_gives_the_input_where_its_quoting_is_the_rules repair::tests::a_rename_from_bare_to_bare repair::tests::a_rename_from_bare_to_quoted_and_from_quoted_to_bare repair::tests::an_interval_over_the_whole_axis_is_left_as_written repair::tests::an_unreadable_formula_is_refused_by_both_rules repair::tests::ascii_case_and_only_ascii_case repair::tests::column_deletion repair::tests::column_insertion repair::tests::deletion_from_the_first_index repair::tests::every_qualified_span_is_renamed_and_each_kind_left_as_written repair::tests::every_text_either_rule_changes_is_read_by_the_lexer repair::tests::insertion_changes_what_the_round_trip_restores repair::tests::insertion_then_deletion_gives_the_formula_back repair::tests::kinds_left_as_written repair::tests::qualifiers_in_another_sheet_or_a_defined_name repair::tests::qualifiers_in_the_shifted_sheet repair::tests::quoted_names repair::tests::row_deletion repair::tests::row_insertion repair::tests::the_counting_siblings_count_every_sheet_range_reference repair::tests::the_quoting_rule_name_by_name repair::tests::unreadable repair::tests::whole_formulas tests::a_cell_relative_and_absolute tests::a_deleted_sheet_and_a_qualified_error tests::a_qualified_name tests::a_quoted_sheet tests::a_quoted_sheet_with_an_escaped_quote tests::a_quoted_workbook_index_alone_names_no_sheet tests::a_sheet_range_unquoted_and_quoted tests::a_workbook_index_with_no_bang_after_it_stays_a_structured_reference tests::an_area_in_a_function_case_as_written tests::an_external_workbook_unquoted_quoted_and_without_a_sheet tests::an_unquoted_sheet tests::each_unreadable_input_is_refused_with_the_one_message tests::every_kind_and_every_qualifier_kind_appears_in_the_fixtures tests::joined_spans_are_the_input_for_every_formula_here tests::names_and_function_names tests::sheets_named_past_ascii tests::structured_references_kept_whole tests::text_holds_strings_errors_numbers_and_booleans tests::the_grid_rule_at_its_last_column_and_row tests::the_grid_rule_one_past_each_edge_gives_a_name tests::whole_columns_and_whole_rows '
readonly REPAIR_NAMES='package::repair::tests::a_rule_is_re_anchored_only_when_its_first_cell_does_not_lead package::repair::tests::the_cell_before_the_shift_is_the_inverse_of_the_move package::repair::tests::the_identity_shift_moves_nothing package::tests::repair::a_cell_formula_in_the_shifted_sheet_is_repaired package::tests::repair::a_conditional_format_losing_its_first_cell_is_re_anchored package::tests::repair::a_cross_sheet_reference_is_repaired_and_an_untouched_sheet_passed_through package::tests::repair::a_data_table_input_cell_the_shift_removes_is_refused package::tests::repair::a_data_validation_formula_is_repaired package::tests::repair::a_defined_name_is_repaired package::tests::repair::a_deleted_reference_is_written_as_ref package::tests::repair::a_group_the_shift_unshares_is_repaired_and_counted package::tests::repair::a_group_whose_master_row_is_deleted_is_counted_unshared package::tests::repair::a_rule_in_another_sheet_naming_the_shifted_sheet_is_repaired package::tests::repair::a_second_shift_or_another_edit_is_refused_at_the_record package::tests::repair::a_shared_group_whose_members_agree_stays_shared package::tests::repair::a_shared_group_whose_members_would_disagree_is_unshared package::tests::repair::a_shared_member_carrying_its_own_text_is_repaired package::tests::repair::an_area_with_mixed_dollars_under_a_column_insertion package::tests::repair::an_array_formula_and_a_data_table_are_repaired package::tests::repair::an_unreadable_formula_is_refused_by_where_it_stands package::tests::repair::chart_parts_and_pivot_caches_naming_the_shifted_sheet_are_counted package::tests::repair::edits_before_the_switch_or_through_a_call_that_returns_nothing_are_refused_at_the_write package::tests::repair::qualifiers_under_a_column_insertion package::tests::repair::sheets::a_location_or_series_the_lexer_does_not_read_is_left_and_counted package::tests::repair::sheets::a_move_with_the_switch_on_changes_no_formula package::tests::repair::sheets::a_removal_changing_no_formula_sets_no_recalculation package::tests::repair::sheets::a_removal_is_counted package::tests::repair::sheets::a_removal_writes_ref_and_sets_the_recalculation package::tests::repair::sheets::a_rename_is_counted package::tests::repair::sheets::a_rename_keeps_a_shared_group_shared package::tests::repair::sheets::a_rename_or_removal_then_another_edit_is_refused_at_the_write package::tests::repair::sheets::a_rename_recorded_alone_before_the_switch_is_repaired package::tests::repair::sheets::a_rename_rewrites_every_place_and_sets_no_recalculation package::tests::repair::sheets::a_rename_to_the_same_name_or_with_nothing_naming_the_sheet_changes_nothing_else package::tests::repair::sheets::a_rename_writes_a_bare_name_bare_and_passes_an_untouched_part_through package::tests::repair::sheets::an_unreadable_formula_refuses_a_rename_or_a_removal package::tests::repair::sheets::each_pair_of_the_three_edits_is_refused_at_the_record package::tests::repair::sheets::each_pair_recorded_before_the_switch_is_refused_at_the_write package::tests::repair::sheets::the_switch_off_gives_todays_bytes_for_a_rename_and_a_removal package::tests::repair::the_report_counts_what_changed_and_what_was_left package::tests::repair::the_switch_off_gives_todays_bytes package::tests::repair::the_switch_on_without_a_shift_writes_other_edits_as_before shift::tests::an_index_through_an_insertion_and_a_deletion shift::tests::an_interval_through_an_insertion_and_a_deletion '
# P2's new tests: two in refs::repair::tests, sixteen in the sheets module
# (d1 expected seventeen, a miscount of the module's #[test] functions).
readonly NEW_REFS='repair::tests::a_location_is_read_as_one_reference_or_left repair::tests::the_counting_siblings_count_every_sheet_range_reference '
new_sheets() { [ "$(repair_ok "$1" | tr ' ' '\n' | grep -c '^package::tests::repair::sheets::')" = 16 ]; }

header() {
  note "M10 part 3 P2 $MODE log (specs/0056-reference-repair-sheets.md)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for TARGET_ROOT, under <phase>"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p3-p2, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory given as the third argument; of it the log prints workbook ids and counts alone"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> TARGET_ROOT=<target-root> bash <phase>/scripts/m10p3-p2-verify.sh $MODE $CODE_ARG <corpus>"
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

# commits: sets CODE (ruling E's fix, HEAD), DE (ruling E's doc), FD
# (ruling D's fix), DD (ruling D's doc), C1 (the P2 code commit), DOC (the
# P2 doc commit), BASE (P1's record commit).
commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$CODE_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DE=$(git rev-parse --verify "$CODE^1")
  FD=$(git rev-parse --verify "$DE^1")
  DD=$(git rev-parse --verify "$FD^1")
  C1=$(git rev-parse --verify "$DD^1")
  DOC=$(git rev-parse --verify "$C1^1")
  BASE=$(git rev-parse --verify "$DOC^1")
  run "$W/log" git log -7 --format='%H %P %s' "$CODE"
  check "ruling E's fix commit's subject" same "$(git log -1 --format=%s "$CODE")" "M10 part 3 P2: ruling E, refusal messages to a file of their own"
  check "its parent is ruling E's doc commit" same "$(git log -1 --format=%s "$DE")" "M10 part 3 P2: commit planning docs (0056 ruling E)"
  check "whose parent is ruling D's fix commit" same "$(git log -1 --format=%s "$FD")" "M10 part 3 P2: ruling D, the survey's sheet runs"
  check "whose parent is ruling D's doc commit" same "$(git log -1 --format=%s "$DD")" "M10 part 3 P2: commit planning docs (0056 ruling D)"
  check "whose parent is the P2 code commit" same "$(git log -1 --format=%s "$C1")" "M10 part 3 P2: the write for a sheet's rename and removal"
  check "whose parent is the P2 doc commit" same "$(git log -1 --format=%s "$DOC")" "M10 part 3 P2: commit planning docs (0056 ruling C, P1 verification, P2 points; ROADMAP)"
  check "whose parent is P1's record commit" same "$(git log -1 --format=%s "$BASE")" "M10 part 3 P1 record: gate log, driver, size record, check"
  check "that record commit is 093b745" same "$(git rev-parse --short=7 "$BASE")" 093b745
  check "each of the six has one parent" same "$(for c in "$CODE" "$DE" "$FD" "$DD" "$C1" "$DOC"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 1 1 1 "
  check "ruling E's fix commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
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
  note "## the P2 doc commit: two files, each named in the message with its sha256 (rule GN)"
  run "$W/doc-names" git diff --name-only "$BASE" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0056 alone" same "$(names "$W/doc-names")" "ROADMAP.md specs/0056-reference-repair-sheets.md "
  run "$W/doc-numstat" git diff --numstat "$BASE" "$DOC"
  check "its numstat is the brief's (ROADMAP 1 1, specs/0056 57 1)" same "$(sort -k3 "$W/doc-numstat" | tr '\t\n' ' |')" "1 1 ROADMAP.md|57 1 specs/0056-reference-repair-sheets.md|"
  run "$W/doc-msg" git log -1 --format=%B "$DOC"
  local f
  for f in ROADMAP.md specs/0056-reference-repair-sheets.md; do
    check "the message names $f with its blob's sha256" gn_ok "$DOC" "$f"
  done
  local want='ROADMAP.md 3322d7fba83632d5c2cad31d171eab0aa5a4503b137fcdc3482392d0273be8d7|specs/0056-reference-repair-sheets.md 5ef15eede0741cc2baf49d8a857638ad650d5867446c0ee47f83a2c1b8174c17|'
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

  note "## the P2 code commit: its ten files; every manifest and Cargo.lock unchanged; no new dependency"
  run "$W/code-stat" git diff --stat "$DOC" "$C1"
  run "$W/code-names" git diff --name-only "$DOC" "$C1"
  check "the code commit names the ten files of the brief's code alone" same "$(names "$W/code-names")" "crates/emend/src/lib.rs crates/emend/src/package.rs crates/emend/src/package/repair.rs crates/emend/src/package/tests/repair.rs crates/emend/src/package/tests/repair/sheets.rs crates/emend/src/refs/repair.rs crates/emend/src/refs/repair/tests.rs tools/ref-survey/src/main.rs tools/ref-survey/src/round_trip.rs tools/ref-survey/src/sheet_runs.rs "
  run "$W/lock" git diff --stat "$BASE" "$CODE" -- Cargo.lock ':(glob)**/Cargo.toml'
  check "Cargo.lock and every Cargo.toml are unchanged (no diff output)" same "$(wc -c <"$W/lock" | tr -d ' ')" 0
  run "$RUN/ctl-lock" git diff --name-only 8bc601f e64878b -- Cargo.lock ':(glob)**/Cargo.toml'
  accept "the same pathspec over 8bc601f..e64878b (part 1, which added the feature) names exactly the lock and four manifests, the root's included" same "$(names "$RUN/ctl-lock")" "Cargo.lock Cargo.toml crates/emend/Cargo.toml tools/ref-survey/Cargo.toml tools/size-probe/Cargo.toml "
  SHOW="git show <code commit>:crates/emend/src/package/repair.rs | grep -n -F 'reference repair takes one insertion, deletion, rename or removal and no other edit per write'"
  run "$W/msg" bash -c 'git show "$1:crates/emend/src/package/repair.rs" | grep -n -F "reference repair takes one insertion, deletion, rename or removal and no other edit per write"' _ "$CODE"
  check "the widened message stands once in package/repair.rs" same "$(wc -l <"$W/msg" | tr -d ' ')" 1
  SHOW="git grep -n -F 'reference repair takes one insertion or deletion and no other edit per write' <code commit> -- crates"
  run "$W/oldmsg" git grep -n -F 'reference repair takes one insertion or deletion and no other edit per write' "$CODE" -- crates
  check "the narrow message stands nowhere in the crates (git grep exit 1, no line)" same "$RC:$(wc -c <"$W/oldmsg" | tr -d ' ')" "1:0"
  SHOW="git show <code commit>:crates/emend/src/package/repair.rs | grep -n -E '^ +pub (qualifiers_renamed|qualifiers_removed|chart_formulas_changed|pivot_sources_changed|hyperlinks_changed|hyperlinks_left): u64,'"
  run "$W/counts" bash -c 'git show "$1:crates/emend/src/package/repair.rs" | grep -n -E "^ +pub (qualifiers_renamed|qualifiers_removed|chart_formulas_changed|pivot_sources_changed|hyperlinks_changed|hyperlinks_left): u64,"' _ "$CODE"
  check "RepairReport's six new counts are pub u64 fields (six lines)" same "$(wc -l <"$W/counts" | tr -d ' ')" 6
  SHOW="git show <code commit>:crates/emend/src/package.rs | grep -c -F 'cfg(all(feature = \"rowcol\", feature = \"refs\"))'"
  run "$W/gating" bash -c 'git show "$1:crates/emend/src/package.rs" | grep -c -F "cfg(all(feature = \"rowcol\", feature = \"refs\"))"' _ "$CODE"
  SHOW="git show <code commit>:crates/emend/src/package.rs | grep -n -B 1 -E '^mod repair;'"
  run "$W/gating-mod" bash -c 'git show "$1:crates/emend/src/package.rs" | grep -n -B 1 -E "^mod repair;"' _ "$CODE"
  note "the items of package.rs gated on rowcol and refs together: $(cat "$W/gating"); the repair module is declared under the cfg printed above (printed, not checked; the sheet repair is compiled under all(rowcol, refs), and refs alone repairs nothing)"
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

  note "## ruling D's doc commit: specs/0056 alone, named with its sha256 (rule GN)"
  run "$W/dd-names" git diff --name-only "$C1" "$DD"
  check "ruling D's doc commit names specs/0056 alone" same "$(names "$W/dd-names")" "specs/0056-reference-repair-sheets.md "
  run "$W/dd-numstat" git diff --numstat "$C1" "$DD"
  check "its numstat is the ruling's (21 0)" same "$(tr '\t\n' ' |' <"$W/dd-numstat")" "21 0 specs/0056-reference-repair-sheets.md|"
  check "the message names specs/0056 with its blob's sha256" gn_ok "$DD" specs/0056-reference-repair-sheets.md
  check "the blob's sha256 is the ruling's" same "$(git show "$DD:specs/0056-reference-repair-sheets.md" | sha256sum | cut -d' ' -f1)" 2d49425d88914fc926bd76a2e0b7398ad8f8fc12628c9dde80a991b4e47accfc

  note "## ruling D's fix commit: the survey's sheet runs alone"
  run "$W/fix-stat" git diff --stat "$DD" "$FD"
  run "$W/fix-names" git diff --name-only "$DD" "$FD"
  check "the fix commit names tools/ref-survey/src/sheet_runs.rs alone" same "$(names "$W/fix-names")" "tools/ref-survey/src/sheet_runs.rs "

  note "## ruling E's doc commit: specs/0056 alone, named with its sha256 (rule GN)"
  run "$W/de-names" git diff --name-only "$FD" "$DE"
  check "ruling E's doc commit names specs/0056 alone" same "$(names "$W/de-names")" "specs/0056-reference-repair-sheets.md "
  run "$W/de-numstat" git diff --numstat "$FD" "$DE"
  check "its numstat is the ruling's (27 0)" same "$(tr '\t\n' ' |' <"$W/de-numstat")" "27 0 specs/0056-reference-repair-sheets.md|"
  check "the message names specs/0056 with its blob's sha256" gn_ok "$DE" specs/0056-reference-repair-sheets.md
  check "the blob's sha256 is the ruling's" same "$(git show "$DE:specs/0056-reference-repair-sheets.md" | sha256sum | cut -d' ' -f1)" 0decacf7951713b7e1b148aa70b35468b6aa2765e15f533beef003801f4742c3

  note "## ruling E's fix commit: the survey alone"
  run "$W/fixe-stat" git diff --stat "$DE" "$CODE"
  run "$W/fixe-names" git diff --name-only "$DE" "$CODE"
  check "ruling E's fix commit names the survey's main.rs and sheet_runs.rs alone" same "$(names "$W/fixe-names")" "tools/ref-survey/src/main.rs tools/ref-survey/src/sheet_runs.rs "

  note "## the gate files checked against the diff (specs/0001 \"Rules for every phase\")"
  local gf="scripts/check.sh scripts/privacy.sh scripts/privacy-patterns.txt scripts/privacy-identity.txt scripts/sys-allowlist.txt scripts/install-hooks.sh scripts/counting.sh scripts/gate-self-test.sh scripts/lo-check.sh .gitignore .github/workflows"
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
    check "$tag: P2's two refs tests are among them" eval '[[ " $(refs_ok "$W/refs-$tag")" == *" ${NEW_REFS%% *} "* ]] && [[ "$(refs_ok "$W/refs-$tag")" == *"${NEW_REFS#* }"* ]]'
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p emend --features rowcol,refs ${a[*]} --lib -- package::tests::repair package::repair::tests shift::tests"
    run "$W/repair-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p emend --features rowcol,refs "${a[@]}" --lib -- package::tests::repair package::repair::tests shift::tests
    check "$tag: the repair tests exit 0" same "$RC" 0
    check "$tag: exactly $WANT_REPAIR_TESTS tests ran" same "$(executed_tests "$W/repair-$tag")" "$WANT_REPAIR_TESTS"
    check "$tag: each of the $WANT_REPAIR_TESTS named tests printed ok" same "$(repair_ok "$W/repair-$tag")" "$REPAIR_NAMES"
    check "$tag: the sheets module's 16 tests are among them" new_sheets "$W/repair-$tag"
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p ref-survey ${a[*]}"
    run "$W/survey-tests-$tag" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p ref-survey "${a[@]}"
    check "$tag: the survey's tests exit 0" same "$RC" 0
    check "$tag: the survey's tests ran exactly $WANT_SURVEY_TESTS" same "$(executed_tests "$W/survey-tests-$tag")" "$WANT_SURVEY_TESTS"
  done
  fixture "$RUN/ctl-tests" 'test refs::tests::a_qualified_name ... ok\ntest refs::tests::a_quoted_sheet ... FAILED\ntest package::tests::repair::sheets::a_rename_is_counted ... ok\ntest package::tests::repair::a_defined_name_is_repaired ... FAILED\ntest result: FAILED. 2 passed; 2 failed; 0 ignored\ntest result: ok. 3 passed; 0 failed; 0 ignored\n'
  accept "executed_tests over a planted output reads exactly 7" same "$(executed_tests "$RUN/ctl-tests")" 7
  accept "refs_ok over the same output reads exactly the one ok refs test" same "$(refs_ok "$RUN/ctl-tests")" "tests::a_qualified_name "
  accept "repair_ok over the same output reads exactly the one ok repair test" same "$(repair_ok "$RUN/ctl-tests")" "package::tests::repair::sheets::a_rename_is_counted "
  accept "new_sheets refuses the planted output, which holds one sheets test" not new_sheets "$RUN/ctl-tests"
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
    note "the refs probe's sections: $rs (the cost of refs, the lexer alone: $((rs - fs))); at P1: $PRIOR_REFS_PROBE; this run less that: $((rs - PRIOR_REFS_PROBE)) (printed, not checked)"
    note "the rowcol probe's sections: $rc0; built with refs, the switch on: $rc1"
    note "the repair's cost, the shift and sheet rules linked (the rowcol probe, which calls the four shifts, rename_sheet and remove_sheet with the switch on, with refs less without): $((rc1 - rc0)); at P1: $PRIOR_REPAIR_COST; this run less that: $((rc1 - rc0 - PRIOR_REPAIR_COST)) (printed, not checked)"
    check "the format probe's sections are $WANT_PROBE" same "$fs" "$WANT_PROBE"
    check "the budget is $WANT_BUDGET" same "$((fs - zx))" "$WANT_BUDGET"
  fi
}

# get <run output> <prefix> <key>: a total; sum_line <run output> <key>: a
# summary line's value.
get() { awk -F '\t' -v k="$2.$3" '$1 == "total" && $2 == k { print $3 }' "$1"; }
sum_line() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3 }' "$1"; }
# rn_ok <rename output>: ruling D 1 and D 2's totals: no other difference,
# equal + quoting only + case only = texts compared > 0, tried = written +
# refused first + refused second, no workbook unreadable, every workbook
# read.
rn_ok() {
  local c e q k o t w f s u n
  c=$(get "$1" rn texts_compared); e=$(get "$1" rn texts_equal); q=$(get "$1" rn quoting_only); k=$(get "$1" rn case_only)
  o=$(get "$1" rn other_differences); t=$(get "$1" rn sheets_tried); w=$(get "$1" rn sheets_written)
  f=$(get "$1" rn sheets_refused_first); s=$(get "$1" rn sheets_refused_second); u=$(get "$1" rn workbook_unreadable); n=$(sum_line "$1" workbooks)
  digits "$c" && digits "$e" && digits "$q" && digits "$k" && digits "$o" && digits "$t" && digits "$w" && digits "$f" && digits "$s" && digits "$u" && digits "$n" &&
    [ "$o" -eq 0 ] && [ "$c" -gt 0 ] && [ "$((e + q + k))" -eq "$c" ] && [ "$t" -eq $((w + f + s)) ] && [ "$u" -eq 0 ] && [ "$n" -eq "$WANT_WORKBOOKS" ]
}
# rm_ok <removal output>: Acceptance's removal totals: no text lost, no
# qualifier naming the removed sheet, every text read in the input read in
# the output, tried = written + refused at the call + at the write, written
# > 0, no workbook unreadable, every workbook read.
rm_ok() {
  local l q i b t w c x u n
  l=$(get "$1" rm texts_lost); q=$(get "$1" rm qualifiers_naming_removed); i=$(get "$1" rm texts_read_input); b=$(get "$1" rm texts_read_both)
  t=$(get "$1" rm sheets_tried); w=$(get "$1" rm removals_written); c=$(get "$1" rm refused_at_call); x=$(get "$1" rm refused_at_write)
  u=$(get "$1" rm workbook_unreadable); n=$(sum_line "$1" workbooks)
  digits "$l" && digits "$q" && digits "$i" && digits "$b" && digits "$t" && digits "$w" && digits "$c" && digits "$x" && digits "$u" && digits "$n" &&
    [ "$l" -eq 0 ] && [ "$q" -eq 0 ] && [ "$i" -eq "$b" ] && [ "$w" -gt 0 ] && [ "$t" -eq $((w + c + x)) ] && [ "$u" -eq 0 ] && [ "$n" -eq "$WANT_WORKBOOKS" ]
}
# refusals <refusals file> <prefix.place>: the file's lines for the place,
# their counts summed; refused <run output> <prefix.place>: the count the
# run printed for the place. messages_known <refusals file>: every line's
# message stands, quoted, in the crate's source at part 2's record commit
# (ruling D 2). The refusals file (<place>\t<message>\t<count>) is read
# here and never printed (ruling E 3).
refusals() { awk -F '\t' -v p="$2" '$1 == p { n += $3 } END { print n + 0 }' "$1"; }
refused() { awk -F '\t' -v p="$2" '$1 == "refused" && $2 == p { print $3 }' "$1"; }
messages_known() {
  local m
  [ -f "$1" ] || return 1
  while IFS= read -r m; do
    git grep -q -F "\"$m\"" "$PART2" -- crates/emend/src || return 1
  done < <(awk -F '\t' '{ print $2 }' "$1")
}
# rn_out <xlsx-diff output>: the entries of a rename's first output not
# identical whose names are not the workbook, a worksheet, a chart or a
# pivot cache definition, or whose status is not changed, one per line.
rn_out() {
  awk -F '\t' '$1 == "entry" && $3 != "identical" && ($3 != "changed" || $2 !~ /^(xl\/workbook\.xml|xl\/worksheets\/sheet[0-9]+\.xml|xl\/charts\/chart[0-9]+\.xml|xl\/pivotCache\/pivotCacheDefinition[0-9]+\.xml)$/) { print $3 " " $2 }' "$1"
}
# rm_out <xlsx-diff output>: the entries of a removal's output that were
# added, or changed with a name other than the workbook, a worksheet, the
# content types or the workbook's relationships, one per line; a dropped
# entry is the removal's own, counted apart.
rm_out() {
  awk -F '\t' '$1 == "entry" && ($3 == "added" || ($3 == "changed" && $2 !~ /^(xl\/workbook\.xml|xl\/worksheets\/sheet[0-9]+\.xml|\[Content_Types\]\.xml|xl\/_rels\/workbook\.xml\.rels)$/)) { print $3 " " $2 }' "$1"
}
# harness <tag> <keep dir>: xlsx-diff of each kept output against its
# input, into <run>/harness-<tag>/; prints the exit codes counted.
harness() {
  SHOW="for each <run>/$2/<id>-<n>.xlsx: <target-root>/main/release/xlsx-diff <corpus>/<id>.<ext> <it> > <run>/harness-$1/<id>-<n>.tsv; the exit codes counted"
  run "$W/harness-$1" bash -c '
    mkdir -p "$4/harness-$2" || exit 2
    n=0; e0=0; e1=0; eo=0
    for f in "$4/$3"/*.xlsx; do
      [ -e "$f" ] || continue
      b=${f##*/}; id=${b%%-*}
      in=$(ls "$5/$id".* | head -n 1)
      "$1" "$in" "$f" >"$4/harness-$2/${b%.xlsx}.tsv" 2>&1
      rc=$?; n=$((n + 1))
      case $rc in 0) e0=$((e0 + 1));; 1) e1=$((e1 + 1));; *) eo=$((eo + 1));; esac
    done
    echo "compared $n exit0 $e0 exit1 $e1 other $eo"' _ "$XD" "$1" "$2" "$RUN" "$CORPUS"
}
# shapes <tag>: the statuses and entry names not identical over every
# comparison, digits folded to N, counted.
shapes() { cat "$RUN/harness-$1"/*.tsv | awk -F '\t' '$1 == "entry" && $3 != "identical" { n = $2; gsub(/[0-9]+/, "N", n); print $3 " " n }' | sort | uniq -c | sort -k1,1nr -k2 | tr -s ' ' | tr '\n' ';'; }

corpus_runs() {
  note "## the corpus runs (Acceptance, third bullet; ruling D): the rename round trip and the removal run, counts per workbook id and totals"
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo build --locked --release -p ref-survey -p xlsx-diff"
  run "$W/build-tools" env CARGO_TARGET_DIR="$TR/main" cargo build --locked --release -p ref-survey -p xlsx-diff
  check "the survey's and the harness's release builds exit 0" same "$RC" 0
  RS="$TR/main/release/ref-survey"; XD="$TR/main/release/xlsx-diff"
  run "$W/corpus-count" bash -c 'ls -1 "$1" | wc -l' _ "$CORPUS"
  check "the corpus directory holds exactly $WANT_WORKBOOKS files" same "$(tr -d ' ' <"$W/corpus-count")" "$WANT_WORKBOOKS"

  note "## the rename round trip: each sheet renamed to the fixed fictional name and back, the repair on"
  mkdir -p "$RUN/keep-rn"
  SHOW="<target-root>/main/release/ref-survey --rename-round-trip <corpus> <run>/refusals-rn.tsv <run>/keep-rn"
  run "$W/rn" "$RS" --rename-round-trip "$CORPUS" "$RUN/refusals-rn.tsv" "$RUN/keep-rn"
  check "the rename round trip exits 0" same "$RC" 0
  check "it says rn_whole yes" same "$(sum_line "$W/rn" rn_whole)" yes
  check "the totals hold (ruling D: other 0, equal + quoting only + case only = compared > 0, tried = written + refused first + refused second, none unreadable, $WANT_WORKBOOKS workbooks)" rn_ok "$W/rn"
  check "no file of the corpus is other than a workbook (other_files 0)" same "$(sum_line "$W/rn" other_files)" 0
  check "the refusals per place, as printed and as summed over the refusals file (not printed), are the sheets refused, first and second" eval 'same "$(refused "$W/rn" rn.first):$(refused "$W/rn" rn.second):$(refusals "$RUN/refusals-rn.tsv" rn.first):$(refusals "$RUN/refusals-rn.tsv" rn.second)" "$(get "$W/rn" rn sheets_refused_first):$(get "$W/rn" rn sheets_refused_second):$(get "$W/rn" rn sheets_refused_first):$(get "$W/rn" rn sheets_refused_second)"'
  check "every refusal's message is one the core gave before this part (it stands, quoted, in the source at $PART2)" messages_known "$RUN/refusals-rn.tsv"
  note "rename: tried $(get "$W/rn" rn sheets_tried), written $(get "$W/rn" rn sheets_written), refused first $(get "$W/rn" rn sheets_refused_first), second $(get "$W/rn" rn sheets_refused_second); texts compared $(get "$W/rn" rn texts_compared), equal $(get "$W/rn" rn texts_equal), quoting only $(get "$W/rn" rn quoting_only), case only $(get "$W/rn" rn case_only) (printed, ruling D 1), other $(get "$W/rn" rn other_differences); qualifiers renamed $(get "$W/rn" rn qualifiers_renamed), chart formulas $(get "$W/rn" rn chart_formulas_changed), pivot sources $(get "$W/rn" rn pivot_sources_changed), hyperlinks changed $(get "$W/rn" rn hyperlinks_changed), left $(get "$W/rn" rn hyperlinks_left)"
  run "$W/keep-count-rn" bash -c 'ls -1 "$1" | wc -l' _ "$RUN/keep-rn"
  check "the first outputs kept are as many as the sheets the first call did not refuse" same "$(tr -d ' ' <"$W/keep-count-rn")" "$(($(get "$W/rn" rn sheets_tried) - $(get "$W/rn" rn sheets_refused_first)))"

  note "## the fidelity harness over the rename's first outputs (rows reduced to counts)"
  harness rn keep-rn
  local kept_rn
  kept_rn=$(tr -d ' ' <"$W/keep-count-rn")
  check "the harness compared every first output, each exiting 1 (entries differ), none 0 or 2" same "$(cat "$W/harness-rn")" "compared $kept_rn exit0 0 exit1 $kept_rn other 0"
  local out=0 f
  for f in "$RUN/harness-rn"/*.tsv; do [ -e "$f" ] || continue; out=$((out + $(rn_out "$f" | wc -l))); done
  note "rename: entries not identical other than a changed workbook, worksheet, chart or pivot cache definition: $out"
  check "every entry the rename did not touch is identical, and none is added or dropped" same "$out" 0
  note "rename: entries not identical over every comparison: $(shapes rn)"

  note "## the removal run: each sheet removed, the repair on; each output kept"
  mkdir -p "$RUN/keep-rm"
  SHOW="<target-root>/main/release/ref-survey --removal <corpus> <run>/keep-rm <run>/refusals-rm.tsv"
  run "$W/rm" "$RS" --removal "$CORPUS" "$RUN/keep-rm" "$RUN/refusals-rm.tsv"
  check "the removal run exits 0" same "$RC" 0
  check "it says rm_whole yes" same "$(sum_line "$W/rm" rm_whole)" yes
  check "the totals hold (no text lost, none naming the removed sheet, read in = read in both, tried = written + refused at the call + at the write, written > 0, none unreadable, $WANT_WORKBOOKS workbooks)" rm_ok "$W/rm"
  check "the refusals per place, as printed and as summed over the refusals file (not printed), are the refusals at the call and at the write" eval 'same "$(refused "$W/rm" rm.call):$(refused "$W/rm" rm.write):$(refusals "$RUN/refusals-rm.tsv" rm.call):$(refusals "$RUN/refusals-rm.tsv" rm.write)" "$(get "$W/rm" rm refused_at_call):$(get "$W/rm" rm refused_at_write):$(get "$W/rm" rm refused_at_call):$(get "$W/rm" rm refused_at_write)"'
  check "every refusal's message is one the core gave before this part" messages_known "$RUN/refusals-rm.tsv"
  note "removal: tried $(get "$W/rm" rm sheets_tried), written $(get "$W/rm" rm removals_written), refused at the call $(get "$W/rm" rm refused_at_call), at the write $(get "$W/rm" rm refused_at_write); texts read $(get "$W/rm" rm texts_read_input), lost $(get "$W/rm" rm texts_lost); qualifiers removed $(get "$W/rm" rm qualifiers_removed), formulas changed $(get "$W/rm" rm formulas_changed), chart parts $(get "$W/rm" rm chart_parts), hyperlinks left $(get "$W/rm" rm hyperlinks_left)"
  run "$W/keep-count-rm" bash -c 'ls -1 "$1" | wc -l' _ "$RUN/keep-rm"
  check "the outputs kept are as many as the removals written" same "$(tr -d ' ' <"$W/keep-count-rm")" "$(get "$W/rm" rm removals_written)"

  note "## the fidelity harness over the removal's outputs (rows reduced to counts)"
  harness rm keep-rm
  local kept_rm
  kept_rm=$(tr -d ' ' <"$W/keep-count-rm")
  check "the harness compared every output, each exiting 1, none 0 or 2" same "$(cat "$W/harness-rm")" "compared $kept_rm exit0 0 exit1 $kept_rm other 0"
  out=0
  for f in "$RUN/harness-rm"/*.tsv; do [ -e "$f" ] || continue; out=$((out + $(rm_out "$f" | wc -l))); done
  note "removal: entries added, or changed other than the workbook, a worksheet, the content types and the workbook's relationships: $out"
  check "no entry is added and none outside those four is changed (a dropped entry is the removal's own)" same "$out" 0
  note "removal: entries not identical over every comparison: $(shapes rm)"

  note "## the corpus runs' controls"
  fixture "$RUN/ctl-rn-diff.tsv" 'entry\txl/worksheets/sheet2.xml\tchanged\nentry\txl/charts/chart3.xml\tchanged\nentry\txl/styles.xml\tchanged\nentry\txl/calcChain.xml\tdropped\nentry\tdocProps/app.xml\tidentical\n'
  accept "rn_out over a planted output names exactly the changed styles and the dropped chain" same "$(rn_out "$RUN/ctl-rn-diff.tsv" | tr '\n' '|')" "changed xl/styles.xml|dropped xl/calcChain.xml|"
  fixture "$RUN/ctl-rm-diff.tsv" 'entry\txl/worksheets/sheet2.xml\tdropped\nentry\t[Content_Types].xml\tchanged\nentry\txl/charts/chart1.xml\tchanged\nentry\txl/media/image1.png\tadded\n'
  accept "rm_out over a planted output names exactly the changed chart and the added image" same "$(rm_out "$RUN/ctl-rm-diff.tsv" | tr '\n' '|')" "changed xl/charts/chart1.xml|added xl/media/image1.png|"
  mkdir -p "$RUN/ctl-empty-corpus"
  SHOW="<target-root>/main/release/ref-survey --rename-round-trip <run>/ctl-empty-corpus <run>/ctl-empty-refusals-rn.tsv"
  run "$RUN/ctl-rn-empty" "$RS" --rename-round-trip "$RUN/ctl-empty-corpus" "$RUN/ctl-empty-refusals-rn.tsv"
  accept "over an empty corpus the rename round trip exits 1 and says rn_whole no, and rn_ok refuses it" eval 'same "$RC" 1 && same "$(sum_line "$RUN/ctl-rn-empty" rn_whole)" no && not rn_ok "$RUN/ctl-rn-empty"'
  mkdir -p "$RUN/ctl-empty-keep"
  SHOW="<target-root>/main/release/ref-survey --removal <run>/ctl-empty-corpus <run>/ctl-empty-keep <run>/ctl-empty-refusals-rm.tsv"
  run "$RUN/ctl-rm-empty" "$RS" --removal "$RUN/ctl-empty-corpus" "$RUN/ctl-empty-keep" "$RUN/ctl-empty-refusals-rm.tsv"
  accept "over an empty corpus the removal run exits 1 and says rm_whole no, and rm_ok refuses it" eval 'same "$RC" 1 && same "$(sum_line "$RUN/ctl-rm-empty" rm_whole)" no && not rm_ok "$RUN/ctl-rm-empty"'
  fixture "$RUN/ctl-rn.tsv" 'total\trn.texts_compared\t9\ntotal\trn.texts_equal\t6\ntotal\trn.quoting_only\t1\ntotal\trn.case_only\t1\ntotal\trn.other_differences\t0\ntotal\trn.sheets_tried\t5\ntotal\trn.sheets_written\t4\ntotal\trn.sheets_refused_first\t0\ntotal\trn.sheets_refused_second\t1\ntotal\trn.workbook_unreadable\t0\nsummary\tworkbooks\t39\n'
  accept "rn_ok refuses planted totals where equal + quoting only + case only (8) is not the texts compared (9)" not rn_ok "$RUN/ctl-rn.tsv"
  fixture "$RUN/ctl-rn2.tsv" 'total\trn.texts_compared\t8\ntotal\trn.texts_equal\t6\ntotal\trn.quoting_only\t1\ntotal\trn.case_only\t1\ntotal\trn.other_differences\t0\ntotal\trn.sheets_tried\t5\ntotal\trn.sheets_written\t4\ntotal\trn.sheets_refused_first\t0\ntotal\trn.sheets_refused_second\t1\ntotal\trn.workbook_unreadable\t0\nsummary\tworkbooks\t39\n'
  accept "rn_ok passes the same totals with the texts compared 8" rn_ok "$RUN/ctl-rn2.tsv"
  fixture "$RUN/ctl-rm.tsv" 'total\trm.texts_lost\t0\ntotal\trm.qualifiers_naming_removed\t0\ntotal\trm.texts_read_input\t7\ntotal\trm.texts_read_both\t7\ntotal\trm.sheets_tried\t5\ntotal\trm.removals_written\t3\ntotal\trm.refused_at_call\t1\ntotal\trm.refused_at_write\t0\ntotal\trm.workbook_unreadable\t0\nsummary\tworkbooks\t39\n'
  accept "rm_ok refuses planted totals where tried (5) is not written + refused (4)" not rm_ok "$RUN/ctl-rm.tsv"
  fixture "$RUN/ctl-refusal.tsv" 'rn.second\t%s\t2\nrn.second\tno such message stands in the core m10p3\t1\nrn.first\t%s\t5\n' "$LASTSHEET" "$LASTSHEET"
  accept "refusals sums a planted place's lines (3), not another place's" same "$(refusals "$RUN/ctl-refusal.tsv" rn.second)" 3
  accept "messages_known refuses a planted message the core never gave" not messages_known "$RUN/ctl-refusal.tsv"
  fixture "$RUN/ctl-refusal1.tsv" 'rm.call\t%s\t2\n' "$LASTSHEET"
  accept "messages_known passes a planted message the core gave at $PART2" messages_known "$RUN/ctl-refusal1.tsv"
  accept "messages_known refuses a missing refusals file" not messages_known "$RUN/ctl-nosuch.tsv"
  fixture "$RUN/ctl-refused.txt" 'total\trn.sheets_tried\t3\nrefused\trn.first\t0\nrefused\trn.second\t4\n'
  accept "refused reads a planted place's printed count (4)" same "$(refused "$RUN/ctl-refused.txt" rn.second)" 4
  local py
  py=$(cat <<'PYEOF'
import sys, zipfile
ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
r = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
ct = "application/vnd.openxmlformats-officedocument.spreadsheetml."
def book(path, sheets, first=1):
    z = zipfile.ZipFile(path, "w")
    over = "".join("<Override PartName=\"/xl/worksheets/sheet%d.xml\" ContentType=\"%sworksheet+xml\"/>" % (i + first, ct) for i in range(len(sheets)))
    z.writestr("[Content_Types].xml", "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"%ssheet.main+xml\"/>%s</Types>" % (ct, over))
    z.writestr("_rels/.rels", "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"%s/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>" % r)
    z.writestr("xl/_rels/workbook.xml.rels", "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">%s</Relationships>" % "".join("<Relationship Id=\"rId%d\" Type=\"%s/worksheet\" Target=\"worksheets/sheet%d.xml\"/>" % (i + 1, r, i + first) for i in range(len(sheets))))
    z.writestr("xl/workbook.xml", "<workbook xmlns=\"%s\" xmlns:r=\"%s\"><sheets>%s</sheets></workbook>" % (ns, r, "".join("<sheet name=\"%s\" sheetId=\"%d\" r:id=\"rId%d\"/>" % (n, i + 1, i + 1) for i, (n, _) in enumerate(sheets))))
    for i, (_, cells) in enumerate(sheets):
        z.writestr("xl/worksheets/sheet%d.xml" % (i + first), "<worksheet xmlns=\"%s\"><sheetData><row r=\"1\">%s</row></sheetData></worksheet>" % (ns, "".join("<c r=\"%s\"><f>%s</f></c>" % c for c in cells)))
    z.close()
d = sys.argv[1]
# the rename comparison: one text each of equal, quoting only, case only, other
book(d + "/rn-in.xlsx", [("Data", [("A1", "Data!B1"), ("B1", "data!C1"), ("C1", "SUM(1)"), ("D1", "Data!D2")])])
book(d + "/rn-out.xlsx", [("Data", [("A1", "'Data'!B1"), ("B1", "Data!C1"), ("C1", "SUM(1)"), ("D1", "Data!D3")])])
# the removal check: Other's A1 still names Data, its B1 is gone
book(d + "/rm-in.xlsx", [("Data", [("A1", "1+1")]), ("Other", [("A1", "Data!A1+1"), ("B1", "Other!A1")])])
book(d + "/rm-out.xlsx", [("Other", [("A1", "Data!A1+1")])], 2)
PYEOF
)
  note "the planted workbooks' writer (generated, fictional):"
  printf '%s\n' "$py" | sed 's/^/#   /'
  mkdir -p "$RUN/ctl-books"
  SHOW="python3 -I -B -c <the writer printed above> <run>/ctl-books"
  run "$RUN/ctl-books-write" python3 -I -B -c "$py" "$RUN/ctl-books"
  check "the planted workbooks were written (the writer exits 0)" same "$RC" 0
  SHOW="<target-root>/main/release/ref-survey --rename-round-trip --compare Data <run>/ctl-books/rn-in.xlsx <run>/ctl-books/rn-out.xlsx"
  run "$RUN/ctl-compare" "$RS" --rename-round-trip --compare Data "$RUN/ctl-books/rn-in.xlsx" "$RUN/ctl-books/rn-out.xlsx"
  accept "the comparison counts one text each equal, quoting only, case only and other (compared 4, equal 1, quoting 1, case 1, other 1)" same "$(awk -F '\t' '{ print $3 }' "$RUN/ctl-compare" | tr '\n' ' ')" "4 1 1 1 1 "
  SHOW="<target-root>/main/release/ref-survey --removal --check Data xl/worksheets/sheet1.xml <run>/ctl-books/rm-in.xlsx <run>/ctl-books/rm-out.xlsx"
  run "$RUN/ctl-check" "$RS" --removal --check Data xl/worksheets/sheet1.xml "$RUN/ctl-books/rm-in.xlsx" "$RUN/ctl-books/rm-out.xlsx"
  accept "the removal's checks count the planted lost text and the planted qualifier naming the removed sheet (read 2, both 1, lost 1, naming 1)" same "$(awk -F '\t' '{ print $3 }' "$RUN/ctl-check" | tr '\n' ' ')" "2 1 1 1 "
}

lo_open() {
  note "## every removal output opened by LibreOffice (scripts/lo-check.sh, lo_check; part 2's close-out route)"
  note "image: $LO_IMAGE_PIN, run by scripts/lo-check.sh with --network=none; no pull, no install, no elevation"
  SHOW="podman image exists $LO_IMAGE_PIN"
  run "$RUN/lo-image" podman image exists "$LO_IMAGE_PIN"
  check "the pinned image is present locally (podman image exists exits 0)" same "$RC" 0
  local want
  want=$(get "$W/rm" rm removals_written)
  SHOW="for each <run>/keep-rm/<id>-<n>.xlsx: lo_check <it> <run>/lo-open/<id>-<n> <run>/lo-open/<id>-<n>.reason <it> (LO_IMAGE $LO_IMAGE_PIN, LO_TIMEOUT 600); counted"
  run "$RUN/lo-open.out" bash -c '
    . scripts/lo-check.sh
    LO_IMAGE=$1 LO_TIMEOUT=600
    mkdir -p "$3" || exit 2
    n=0 ok=0 fail=0 err=0
    for f in "$2"/*.xlsx; do
      [ -e "$f" ] || continue
      b=${f##*/}; b=${b%.xlsx}
      lo_check "$f" "$3/$b" "$3/$b.reason" "$f"
      rc=$?; n=$((n + 1))
      case $rc in 0) ok=$((ok + 1));; 1) fail=$((fail + 1)); echo "fail $b";; *) err=$((err + 1)); echo "error $b";; esac
    done
    echo "opened $n ok $ok fail $fail error $err"' _ "$LO_IMAGE_PIN" "$RUN/keep-rm" "$RUN/lo-open"
  check "every removal output opened without error (ok = $want, no fail, no error)" same "$(tail -n 1 "$RUN/lo-open.out")" "opened $want ok $want fail 0 error 0"
  mkdir -p "$RUN/ctl-lo-open"
  fixture "$RUN/ctl-lo-open/not-a-workbook.xlsx" 'not a zip archive\n'
  SHOW="lo_check <run>/ctl-lo-open/not-a-workbook.xlsx (a planted text file)"
  run "$RUN/ctl-lo-open-run" bash -c '. scripts/lo-check.sh; LO_IMAGE=$1 LO_TIMEOUT=600; lo_check "$2/not-a-workbook.xlsx" "$2/w" "$2/reason" "$2/not-a-workbook.xlsx"; echo "lo_check $?"' _ "$LO_IMAGE_PIN" "$RUN/ctl-lo-open"
  accept "the open check does not pass a planted file that is not a workbook (status other than 0)" eval 'grep -q -E "^lo_check [12]$" "$RUN/ctl-lo-open-run"'
}

scans() {
  note "## the text scans: the six commits' messages and added or changed files (CLAUDE.md; specs/0001 Scans)"
  local c f
  for c in "$DOC" "$C1" "$DD" "$FD" "$DE" "$CODE"; do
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

# message_scan: no line of the refusals files' message column stands in
# this log so far or in any file under <run>/gate, the files the log prints
# (ruling E 3). The pattern list is under <run>, never printed; it is
# checked to hold one line per refusals line, so the scan is not empty.
message_scan() {
  note "## the log and the files it prints hold no refusal's message (ruling E 3)"
  cat "$RUN/refusals-rn.tsv" "$RUN/refusals-rm.tsv" 2>/dev/null | awk -F '\t' '{ print $2 }' >"$RUN/messages.txt"
  check "the pattern list holds one message per line of the two refusals files, and at least one" eval '[ -s "$RUN/messages.txt" ] && same "$(wc -l <"$RUN/messages.txt" | tr -d " ")" "$(cat "$RUN/refusals-rn.tsv" "$RUN/refusals-rm.tsv" | wc -l | tr -d " ")"'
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
  for d in "$HOME"/.cache/emend-build/m10p3-p1/target "$HOME"/.cache/emend-build/m10p3-p1/*-target "$HOME"/.cache/emend-build/m10p3-p1/dry/d*/target "$HOME"/.cache/emend-build/m10p3-p1/run*/target; do
    [ -d "$d" ] || continue
    note "target: <home>${d#"$HOME"} $(du -sb "$d" | cut -f1) bytes"
  done
}

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p3p2)" emend-no-such-tool-m10p3p2 && not tools_missing emend-no-such-tool-m10p3p2 >/dev/null'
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
  corpus_runs
  lo_open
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
