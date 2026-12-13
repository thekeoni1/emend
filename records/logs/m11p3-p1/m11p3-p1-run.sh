#!/usr/bin/env bash
# Milestone 11 part 3 P1 (specs/0063-calc-functions-first-set.md, "The
# count by producer (P1)"; planning's P1 brief and specs/0062 rulings O 2
# and S), built from part 2 P3's driver (records/logs/m11p2-p3/
# m11p2-p3-run.sh, ad96320b) with its commits' checks, test counts and
# named tests changed; the survey now compared with P3's recorded survey
# (no build of the doc commit's tree); the comparison compared with P3's
# recorded compare.txt (a difference is a FINDING); the count by producer
# and function added (calc-survey --functions); and the size steps left
# out (P1 changes no library code; its acceptance names no size).
#
# Usage: RUN_DIR=<dir> bash m11p3-p1-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/survey.txt (calc-survey's survey),
# RUN_DIR/proof.txt (the parser's proof), RUN_DIR/compare.txt (the
# comparison) and RUN_DIR/functions.txt (the count by producer and
# function). RUN_DIR must not exist and must be under the phase
# directory. <code commit> must be HEAD and the tree clean; its parent is
# the doc commit. Builds go into RUN_DIR/target, removed last. The script
# changes no file of the repository.
#
# The corpus is read by the survey, the proof, the comparison and the
# count alone. This script counts the corpus directory's files with
# find | wc -l and never prints a file name. Their outputs go to files;
# the log prints their sha256, their total and summary lines (ids, keys,
# counts and listed function names alone), and the checks over them.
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
# run prints "# FINDING: ...". The roots <target-root>, <run>, <phase>,
# <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m11p3-p1-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp env bash cargo rustc rustup find df du rm"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p3-p1
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SURVEY=$RUN/survey.txt
readonly CMPOUT=$RUN/compare.txt
readonly FNOUT=$RUN/functions.txt
readonly W=$RUN/work
readonly OUT=$RUN/proof.txt
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main); the close-out record of part 2, the doc
# commit's parent; the doc commit and its three files with the brief's
# sha256; the code commit's files (the brief's point 2).
readonly BASE=3c6dc15cb7da52492bc2f249d2cc6117b39307d4
readonly PREV=09fc4d8a808a34c525cdb13a3c51b314034e1b16
readonly DOC_FULL=604755f63c2d057239b326f7dedf8e7ed9ef2bc6
readonly DOC_FILES="ROADMAP.md specs/0062-calc-values-and-operators.md specs/0063-calc-functions-first-set.md "
readonly DOC_SHAS="c1727b65672732c95d6531cc4b866c72979a1a6b64bdcbbb3c7e58391e0cf502 58c8d748eec31b2b200bda0aaf6da3be728b451a0bdec12d717b0f7bc87f9bb3 4687bf6b96528001a665733a967ed4bdcbf9dbe466f38da0903da31f330abd7c "
readonly CODE_FILES="CHANGELOG.md tools/calc-survey/src/byfunction.rs tools/calc-survey/src/byfunction/tests.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/tests.rs tools/calc-survey/src/main.rs "
readonly PART2_WANT=260730
# Part 2 P3's recorded outputs: the survey, the proof and the comparison.
readonly P3_SURVEY=records/logs/m11p2-p3/survey.txt
readonly P3_COMPARE=records/logs/m11p2-p3/compare.txt
readonly P2_PROOF=records/logs/m11p1-p2/proof.txt
readonly WANT_BOOKS=39
readonly REFS_TESTS=58
readonly REPAIR_TESTS=31
readonly CALC_TESTS=51
readonly CALC_PARSER=17
readonly CALC_EVAL=24
readonly CALC_VALUE=10
readonly TOOL_TESTS=54
readonly TOOL_COMPARE=16
readonly TOOL_BYFUNCTION=5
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
  run "$W/log" git log -3 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${DOC:0:7} (the doc commit)" same "$(git rev-parse "$CODE^1")" "$DOC"
  check "the doc commit's parent is ${PREV:0:7} (part 2's close-out record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  check "${PREV:0:7}'s parent is ${BASE:0:7} (main, pushed)" same "$(git rev-parse "$PREV^1")" "$BASE"
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$CODE" "$DOC"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  SHOW="git diff --name-only $PREV $DOC"
  run "$W/doc-names" git diff --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md, specs/0062 and specs/0063 alone (rule GN)" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's three files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  check "the doc commit's message names each file with its sha256 (rule GN)" eval '
    m=$(git log -1 --format=%B "$DOC"); i=0
    for f in $DOC_FILES; do i=$((i + 1)); h=$(echo $DOC_SHAS | cut -d" " -f$i)
      printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
  SHOW="git diff --name-only $DOC $CODE"
  run "$W/code-names" git diff --name-only "$DOC" "$CODE"
  check "the code commit names CHANGELOG.md and calc-survey's byfunction (with its tests), compare (with its tests) and main.rs alone (the brief's point 2)" same "$(names "$W/code-names")" "$CODE_FILES"
  SHOW="git diff --name-only $DOC $CODE -- crates Cargo.toml Cargo.lock tools/calc-survey/Cargo.toml"
  run "$W/no-other" git diff --name-only "$DOC" "$CODE" -- crates Cargo.toml Cargo.lock tools/calc-survey/Cargo.toml
  check "nothing in crates/ and no manifest or lock changed (no name)" same "$RC:$(wc -c <"$W/no-other" | tr -d ' ')" "0:0"
  SHOW="git diff -U0 $DOC $CODE -- CHANGELOG.md"
  run "$W/changelog-diff" git diff -U0 "$DOC" "$CODE" -- CHANGELOG.md
  check "the CHANGELOG diff is one hunk (ruling S: one sentence, the lines it touches re-wrapped)" same "$(grep -c '^@@' "$W/changelog-diff")" 1
  SHOW="git show <code commit>:CHANGELOG.md | sed -n '/^## Unreleased/,/^### Added/p'"
  run "$W/changelog-unreleased" bash -c 'git show "$1:CHANGELOG.md" | sed -n "/^## Unreleased/,/^### Added/p"' _ "$CODE"
  check "the 0060 bullet holds ruling S's sentence after the 128-byte sentence" eval 'tr "\n" " " <"$W/changelog-unreleased" | tr -s " " | grep -q -F "the largest difference is 128 bytes. The \`refs\` row was measured again after the lexer'"'"'s fix; its figures are in the \`refs\` bullet under Fixed."'
  check "the CHANGELOG change removes no word but re-wraps (the old line's words are all kept)" eval '! diff <(git show "$DOC:CHANGELOG.md" | tr -s " \n" "\n\n" | grep -v "^$") <(git show "$CODE:CHANGELOG.md" | tr -s " \n" "\n\n" | grep -v "^$") | grep -q "^<"'
  check "no U+2014 and no non-ASCII byte in the code commit's files" eval 'for f in $(cat "$W/code-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
  check "the code commit's message names specs/0063, ruling O 2 and ruling S" eval 'm=$(git log -1 --format=%B "$CODE"); printf "%s" "$m" | grep -q -F "specs/0063" && printf "%s" "$m" | grep -q -F "ruling O 2" && printf "%s" "$m" | grep -q -F "ruling S"'
  printf 'x\n< gone\n' >"$RUN/ctl-words"
  accept "the word test finds a removed word in a planted diff" grep -q "^<" "$RUN/ctl-words"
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
  for t in a_digit_after_an_open_error_value_starts_no_row_range an_open_error_value_needs_a_boundary each_error_value_ends_where_the_value_ends a_qualified_error_value_ends_where_the_value_ends a_deleted_sheet_qualifier_is_still_read_as_one other_text_after_a_hash_is_read_as_before joined_spans_are_the_input_for_every_formula_here; do
    check "the lexer test $t passed on both targets" eval 'grep -q -x "test refs::tests::$t ... ok" "$W/test-refs-host" && grep -q -x "test refs::tests::$t ... ok" "$W/test-refs-$I686"'
  done
  local m mod want TF
  # The per-module count, read through $mod, $want and $TF (ruling H (a)).
  local COUNT='same "$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-emend-calc
  for m in "parser $CALC_PARSER" "eval $CALC_EVAL" "value $CALC_VALUE"; do
    mod=${m% *}; want=${m#* }
    check "emend-calc's $mod tests: $want ok on each target" eval "$COUNT"
  done
  for t in eval::tests::a_chains_range_union_or_intersection_is_refused_before_its_operands eval::tests::each_refusal_class eval::tests::evaluation_needs_a_small_stack eval::tests::errors_pass_through_the_left_first eval::tests::add_for_every_pair_of_kinds eval::tests::concatenate_for_every_pair_of_kinds eval::tests::less_for_every_pair_of_kinds value::tests::general_format_to_fifteen_digits value::tests::texts_that_read_as_numbers parser::tests::each_refusal_class parser::tests::the_parser_print_and_drop_need_a_small_stack_at_the_limit; do
    check "the emend-calc test $t passed on both targets" eval 'grep -q -x "test $t ... ok" "$W/test-emend-calc-host" && grep -q -x "test $t ... ok" "$W/test-emend-calc-$I686"'
  done
  TF=$W/test-calc-survey; mod=compare; want=$TOOL_COMPARE
  check "calc-survey's compare tests: $want ok on each target" eval "$COUNT"
  mod=byfunction; want=$TOOL_BYFUNCTION
  check "calc-survey's byfunction tests: $want ok on each target" eval "$COUNT"
  for t in compare::tests::the_application_element_is_matched_by_its_exact_local_name byfunction::tests::each_function_is_counted_once_per_cell_by_plan_and_producer byfunction::tests::a_name_a_table_or_a_function_outside_the_set_is_not_first_set byfunction::tests::a_shared_member_calls_its_masters_functions byfunction::tests::the_printout_holds_ids_keys_counts_and_function_names_alone byfunction::tests::a_kept_plan_key_is_written_with_underscores_and_the_name_is_last compare::tests::the_stored_digits_of_a_numbers_text compare::tests::the_digit_bands_by_outcome_and_of_the_precedents compare::tests::the_producer_is_read_from_the_extended_properties compare::tests::the_gap_against_the_operands_shows_cancellation compare::tests::a_literal_counts_as_an_operand_and_a_formula_precedent_is_counted compare::tests::the_survey_and_the_comparison_count_the_same_part2_cells compare::tests::only_the_plans_part2_cells_are_read compare::tests::the_printout_holds_ids_keys_and_counts_alone compare::tests::refusals_by_class_and_the_callers_reasons book::tests::every_formula_cell_is_planned_once; do
    check "the calc-survey test $t passed on both targets" eval 'grep -q -x "test $t ... ok" "$W/test-calc-survey-host" && grep -q -x "test $t ... ok" "$W/test-calc-survey-$I686"'
  done
  printf 'test eval::tests::a ... ok\ntest eval::tests::b ... FAILED\ntest value::tests::c ... ok\n' >"$RUN/ctl-tests-host"
  cp "$RUN/ctl-tests-host" "$RUN/ctl-tests-$I686"
  # The same string through check's path, with mod=eval and want=1 (ruling H (b)).
  TF=$RUN/ctl-tests; mod=eval; want=1
  accept "the per-module count, the same eval'd string as the checks, over a planted output on each target (one ok, one failed, one other module) is 1" eval "$COUNT"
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
readonly SURVEY_KEY_RE='^[A-Za-z0-9_]+([.][A-Za-z0-9_]+)*$'

# survey: calc-survey's survey at the code commit and at the doc commit.
survey() {
  note "## calc-survey's survey at the code commit, against part 2 P3's recorded survey"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build-survey" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "calc-survey builds at the code commit (exit 0)" same "$RC" 0
  echo "\$ <target-root>/release/calc-survey <corpus> (stdout to <run>/survey.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" "$CORPUS" >"$SURVEY" 2>"$W/survey.err"
  local rc=$?
  cat "$W/survey.err"
  note "survey exit status: $rc; survey.txt: $(wc -l <"$SURVEY" | tr -d ' ') lines; sha256 $(sha256sum <"$SURVEY" | cut -d' ' -f1)"
  check "the survey exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/survey.err" | tr -d ' ')" "0:0"
  grep -v '^rule	' "$SURVEY" >"$W/survey-counts"
  check "every count line of survey.txt is an allowed line (count of others 0)" same "$(allowed_bad "$W/survey-counts" "$SURVEY_KEY_RE")" 0
  PART2=$(total "$SURVEY" plan.part2)
  note "the survey's total plan.part2: $PART2"
  check "the survey's plan.part2 is $PART2_WANT" same "$PART2" "$PART2_WANT"
  run "$W/survey-sum" grep -E '^summary	' "$SURVEY"
  SHOW="cmp $P3_SURVEY <run>/survey.txt"
  run "$W/survey-cmp" cmp "$P3_SURVEY" "$SURVEY"
  check "the plain survey's output is the same bytes as ${P3_SURVEY}'s (the brief's point 2)" same "$RC" 0
}

# comparison: calc-survey --compare (ruling K).
comparison() {
  note "## the comparison, against part 2 P3's recorded compare.txt (the brief's point 2)"
  echo "\$ <target-root>/release/calc-survey --compare <corpus> (stdout to <run>/compare.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --compare "$CORPUS" >"$CMPOUT" 2>"$W/compare.err"
  local rc=$?
  cat "$W/compare.err"
  note "comparison exit status: $rc; compare.txt: $(wc -l <"$CMPOUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$CMPOUT") by workbook id, $(grep -c '^total	' "$CMPOUT") total, $(grep -c '^summary	' "$CMPOUT") summary; sha256 $(sha256sum <"$CMPOUT" | cut -d' ' -f1)"
  check "the comparison exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/compare.err" | tr -d ' ')" "0:0"
  check "every line of compare.txt is an allowed line: an id, total or summary, a key, a count (count of others 0)" same "$(allowed_bad "$CMPOUT" "$CMP_KEY_RE")" 0
  note "the comparison's producer totals: excel $(total "$CMPOUT" producer.excel), other $(total "$CMPOUT" producer.other), absent $(total "$CMPOUT" producer.absent)"
  check "the producer totals are 17, 17 and 5 (the brief's point 2)" same "$(total "$CMPOUT" producer.excel):$(total "$CMPOUT" producer.other):$(total "$CMPOUT" producer.absent)" "17:17:5"
  SHOW="cmp $P3_COMPARE <run>/compare.txt"
  run "$W/compare-cmp" cmp "$P3_COMPARE" "$CMPOUT"
  if [ "$RC" = 0 ]; then
    ok "compare.txt is the same bytes as ${P3_COMPARE}'s (the exact producer match changes nothing in the corpus)"
  else
    finding "compare.txt differs from ${P3_COMPARE}; the differing lines (ids, keys and counts) follow"
    SHOW="diff $P3_COMPARE <run>/compare.txt"
    run "$W/compare-diff" diff "$P3_COMPARE" "$CMPOUT"
  fi
  check "the workbooks are $WANT_BOOKS and the comparison is whole" same "$(summary "$CMPOUT" workbooks):$(summary "$CMPOUT" whole)" "$WANT_BOOKS:yes"
  printf 'total\tproducer.excel\t2\n' >"$RUN/ctl-cmp-a"; printf 'total\tproducer.excel\t3\n' >"$RUN/ctl-cmp-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-cmp-a" "$RUN/ctl-cmp-b"
}

# fn_bad <file>: the count of lines of the count by function that are not
# an id, total or summary line with a key and a count (or yes or no), or an
# excel_function line naming one of the 52 functions with a count.
readonly FN_KEY_RE='^[a-z][a-z0-9_]*([.][a-z0-9_]+)*([.][A-Z][A-Z0-9.]*)?$'
readonly FN_52="IF IFERROR AND NOT TRUE FALSE NA ISNUMBER CHOOSE ABS MOD ROUND SUM AVERAGE MIN MAX COUNTA LARGE RANK SUBTOTAL SUMPRODUCT SUMIF SUMIFS COUNTIF COUNTIFS AVERAGEIF INDEX MATCH VLOOKUP ROW ROWS COLUMN OFFSET DATE DATEVALUE DAY EDATE EOMONTH MONTH NETWORKDAYS TODAY WEEKDAY YEAR LEFT LEN LOWER TEXT TRIM UPPER VALUE PMT SLOPE"
fn_bad() {
  awk -F'\t' -v kre="$FN_KEY_RE" -v names="$FN_52" '
    BEGIN { n = split(names, a, " "); for (i = 1; i <= n; i++) ok[a[i]] = 1 }
    {
      if (NF != 3) { print "fields"; next }
      if ($1 == "excel_function") { if (!($2 in ok) || $3 !~ /^[0-9]+$/) print "excel_function"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ kre) { print "key"; next }
      if ($2 ~ /^fn[.]/) { m = $2; sub(/^fn[.][a-z]+[.][a-z0-9_]+[.]/, "", m); if (!(m in ok)) { print "name"; next } }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}

# functions: calc-survey --functions (the brief's point 2).
functions() {
  note "## the count by producer and function (calc-survey --functions)"
  echo "\$ <target-root>/release/calc-survey --functions <corpus> (stdout to <run>/functions.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --functions "$CORPUS" >"$FNOUT" 2>"$W/functions.err"
  local rc=$?
  cat "$W/functions.err"
  note "count exit status: $rc; functions.txt: $(wc -l <"$FNOUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$FNOUT") by workbook id, $(grep -c '^total	' "$FNOUT") total, $(grep -c '^summary	' "$FNOUT") summary, $(grep -c '^excel_function	' "$FNOUT") excel_function; sha256 $(sha256sum <"$FNOUT" | cut -d' ' -f1)"
  check "the count exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/functions.err" | tr -d ' ')" "0:0"
  check "every line of functions.txt is an allowed line: ids, keys, counts and the 52 functions' names alone (count of others 0)" same "$(fn_bad "$FNOUT")" 0
  note "the count's total, summary and excel_function lines (keys, counts and listed function names):"
  run "$W/functions-tot" grep -E '^(total|summary|excel_function)	' "$FNOUT"
  check "the producer totals are 17, 17 and 5" same "$(total "$FNOUT" producer.excel):$(total "$FNOUT" producer.other):$(total "$FNOUT" producer.absent)" "17:17:5"
  check "each workbook's producer is the comparison's (the per-id producer lines are equal)" same "$(grep -E '	producer[.]' "$FNOUT" | sort | sha256sum)" "$(grep -E '	producer[.]' "$CMPOUT" | sort | sha256sum)"
  check "the formula cells are the survey's" same "$(total "$FNOUT" formula.cells)" "$(total "$SURVEY" formula.cells)"
  check "the workbooks are $WANT_BOOKS, the 52 and the 33 are stated, the producers cover every workbook, no cell calls a function outside the 52, and the count is whole" same "$(summary "$FNOUT" workbooks):$(summary "$FNOUT" corpus_functions):$(summary "$FNOUT" first_set):$(summary "$FNOUT" producers_cover_every_workbook):$(summary "$FNOUT" functions_called_outside_the_52):$(summary "$FNOUT" whole)" "$WANT_BOOKS:52:33:yes:0:yes"
  # Each function's cells by producer add up to the cells the survey's
  # texts say call it? Not the same unit (texts against cells); the check
  # here is that every fn.<p>.cells.<NAME> equals the sum of its plan keys.
  check "for each producer and function, the cells equal the sum of the plan keys" same "$(awk -F'\t' '$1 == "total" && $2 ~ /^fn[.]/ { split($2, k, "."); p = k[2]; pl = k[3]; nm = $2; sub(/^fn[.][a-z]+[.][a-z0-9_]+[.]/, "", nm); if (pl == "cells") c[p SUBSEP nm] += $3; else s[p SUBSEP nm] += $3 } END { bad = 0; for (x in c) if (c[x] != s[x]) bad++; for (x in s) if (c[x] != s[x]) bad++; print bad }' "$FNOUT")" 0
  check "for each producer, the first-set cells equal the sum of their plan keys" same "$(awk -F'\t' '$1 == "total" && $2 ~ /^first_set[.]/ { split($2, k, "."); if (k[3] == "cells") c[k[2]] += $3; else s[k[2]] += $3 } END { bad = 0; for (x in c) if (c[x] != s[x]) bad++; for (x in s) if (c[x] != s[x]) bad++; print bad }' "$FNOUT")" 0
  printf 'total\tfn.excel.cells.SUM\t2\nexcel_function\tSUM\t2\nsummary\twhole\tyes\nsummary\tfunctions_called_outside_the_52\t0\n' >"$RUN/ctl-fn-good.txt"
  accept "a planted count output of four allowed lines reads 0" same "$(fn_bad "$RUN/ctl-fn-good.txt")" 0
  printf 'total\tfn.excel.cells.NOTAFUNCTION\t2\nexcel_function\tSheet1\t2\n0123456789ab\tfn.excel.cells.SUM\tA1\n' >"$RUN/ctl-fn-bad.txt"
  accept "a planted output with an unknown name in a key, a sheet name as a function and a text count reads exactly 3" same "$(fn_bad "$RUN/ctl-fn-bad.txt")" 3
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
  printf 'total\tproof.read\t2\n' >"$RUN/ctl-cmp-a"; printf 'total\tproof.read\t3\n' >"$RUN/ctl-cmp-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-cmp-a" "$RUN/ctl-cmp-b"
  printf 'total\tproof.read\t5\n0123456789ab\tproof.read\t2\nsummary\twhole\tyes\n' >"$RUN/ctl-good.txt"
  accept "a planted proof output of three allowed lines reads 0" same "$(allowed_bad "$RUN/ctl-good.txt" "$PROOF_KEY_RE")" 0
  printf 'total\tproof.read\tA1:B2\n0123456789ab\tSheet One\t1\nfree text\n' >"$RUN/ctl-bad.txt"
  accept "a planted output with a text count, a spaced key and a free line reads exactly 3" same "$(allowed_bad "$RUN/ctl-bad.txt" "$PROOF_KEY_RE")" 3
  printf 'total\tproof.read\t5\n' >"$RUN/ctl-proof.txt"
  accept "the reader takes exactly 5 from a planted file, and none for an absent key" same "$(total "$RUN/ctl-proof.txt" proof.read):$(total "$RUN/ctl-proof.txt" nothing)" "5:none"
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m11p3p1)" emend-no-such-tool-m11p3p1 && not tools_missing emend-no-such-tool-m11p3p1 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

remove_targets() {
  note "## the run's build directories removed, last"
  local d n
  for d in "$TR"; do
    n='<target-root>' 
    if [ -d "$d" ]; then
      SHOW="du -s -B1 $n"; run "$W/du" du -s -B1 "$d"
      SHOW="rm -r $n"; run "$W/rm" rm -r "${d:?}"
    fi
  done
  if [ -e "$TR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M11 part 3 P1 run log (specs/0063-calc-functions-first-set.md, \"The count by producer (P1)\"; planning's P1 brief, specs/0062 rulings O 2 and S)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p3-p1, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p3-p1-run.sh $MODE $AT_ARG"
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
  comparison
  functions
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

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
