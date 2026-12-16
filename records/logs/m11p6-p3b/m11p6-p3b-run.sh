#!/bin/bash
# Milestone 11 part 6 P3b (specs/0066-excel-check-and-release-0-3-0.md,
# planning's rulings I and J), the run with the proof of ruling I 12. It
# pushes nothing and changes nothing in the repository or in round 2's
# stage: it reads <repo>, the corpus and the stage, and writes under <run>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m11p6-p3b-run.sh gate <head> <corpus> <stage>
#
# It covers: the environment line (the root's mount propagation and the
# keepalive); the thirteen commits on the P3a record (7dd00e1) and what each
# holds, the two doc commits by rule GN; the gate on both targets; the
# tests by count on both targets and the new tests by name; two generations
# of the set, byte-identical; the set's cases, edits, manifest and inputs
# against round 2's stage (I 12), each input that differs shown cell by
# cell; every output against its input, entry by entry; the comparison of
# round 2's results against round 2's returned files, which must give
# round 2's rows file byte for byte (a control), then of the new results
# against the same returned files: its two printed lines, every gate row
# left, the change from round 2; the corpus measure of ruling G 10 at
# 7dd00e1 and at HEAD, joined cell by cell and printed by count (J 8: the
# cells that agreed and are now refused as date_text_not_read); the
# harness's first pass at 7dd00e1 and at HEAD (J 14); the size figures,
# the core with the feature cache off and on (J 13); the text scans, the
# privacy scan, the tree clean at the start and the end.
#
# Changed after the dry run by planning's ruling K (and nothing else): K 2,
# the one finding of I 12 is expected exactly (recalc-R84.xlsx, 15 cells,
# 0 formula changes, 0 entries differing outside the cells) and the summary
# counts it; K 3, the trailer check's pattern is a name, a colon and a space;
# K 4, the size consumers and the format probe of HEAD are built from a tree
# exported at <run>/new, beside <run>/old, so the embedded paths have equal
# length.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script; "# info: ..." gates nothing. The roots <run>, <phase>, <repo>,
# <corpus>, <stage>, <target-root> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m11p6-p3b-run.sh gate <head> <corpus> <stage>"
[ "$#" -eq 4 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
STAGE=$(readlink -f "$4")
[ -d "$STAGE/returned" ] || { echo "the stage holds no returned directory" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p6-p3b
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$RUN/target"
SELF=$(readlink -f "$0")
readonly TRANS=$PHASE/scripts/transitions.py
readonly INPUTS=$PHASE/scripts/inputs.py
readonly GATES=$PHASE/scripts/gates.py
readonly I686=i686-unknown-linux-musl
cd "$REPO" || exit 2

readonly BASE=7dd00e1
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly SUBJECTS=(
  "M11 part 6 P3b: commit planning docs (0066 ruling H, P3a verification, ruling I; ROADMAP)"
  "M11 part 6 P3b: commit planning docs (0066 ruling J)"
  "M11 part 6 P3b: an outermost sum or difference near 0 is 0 (0066 J 1 to J 3)"
  "M11 part 6 P3b: MOD, a negative number's odd root, 1E15 as text (0066 J 4, J 5, J 7)"
  "M11 part 6 P3b: LEFT by characters, UPPER keeps the sharp s, a long join is cut (0066 J 7, J 10)"
  "M11 part 6 P3b: an empty value given as an argument is 0; LARGE reads k first (0066 J 6, J 7)"
  "M11 part 6 P3b: criteria read a text cell as a date for =, never for <>; a sum area is cut at the edge (0066 J 7, J 8)"
  "M11 part 6 P3b: date functions take a boolean as #VALUE!, February 1900 as 28 days, DATE's month down (0066 J 7)"
  "M11 part 6 P3b: PMT at a rate of -1 or below, SLOPE with an empty argument, INDEX of two dimensions with one number (0066 J 7)"
  "M11 part 6 P3b: arithmetic reads a number in parentheses or after \$ (0066 J 9)"
  "M11 part 6 P3b: a name inside any name's text is a workbook name (0066 J 11)"
  "M11 part 6 P3b: this row's short form stored in a file is #REF!; this row from any sheet (0066 J 12)"
  "M11 part 6 P3b: a cached text with white space at either end takes xml:space=\"preserve\" (0066 J 13)"
)
readonly WANT_COUNT=13
readonly FILES=(
  "ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "
  "specs/0066-excel-check-and-release-0-3-0.md "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/tests.rs tools/calc-survey/src/harness/tests.rs tools/calc-survey/tests/fixtures/README.md tools/calc-survey/tests/fixtures/recalc-control-3.xlsx "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/value.rs crates/emend-calc/src/value/tests.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/eval/text.rs crates/emend-calc/src/eval/text/tests.rs crates/emend-calc/src/value.rs "
  "crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/aggregate/tests.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs "
  "crates/emend-calc/src/eval/criteria.rs crates/emend-calc/src/eval/criteria/tests.rs "
  "crates/emend-calc/src/eval/dates.rs crates/emend-calc/src/eval/dates/tests.rs "
  "crates/emend-calc/src/eval/lookup.rs crates/emend-calc/src/eval/lookup/tests.rs crates/emend-calc/src/eval/numeric.rs crates/emend-calc/src/eval/numeric/tests.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/value.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/names.rs crates/emend-calc/src/eval/names/tests.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/graph.rs crates/emend-calc/src/graph/tests.rs crates/emend-calc/src/recalc.rs crates/emend-calc/src/recalc/book.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/whole.rs tools/excel-set/src/m11/tests.rs "
  "crates/emend-calc/src/eval/table.rs crates/emend-calc/src/eval/table/tests.rs crates/emend-calc/src/graph/tests.rs tools/calc-survey/src/compare/tests.rs "
  "crates/emend/src/cache.rs crates/emend/src/cells/tests.rs crates/emend/src/package/tests/cache.rs "
)
readonly GN1="specs/0066-excel-check-and-release-0-3-0.md 184966e1732a415f91e8ab3e9541995ea131979c5fa1c951361cc856cb192a6a|ROADMAP.md fc2d011bc90b95f6b872e5f2ea976a31a6c8bd14e1de543c73d412af720cd9b7"
readonly GN2="specs/0066-excel-check-and-release-0-3-0.md 50d2c0a1d2009f048c4270b745b06ff1bc1ae8dc2cae2ab0b761c0ef817d7f87"
readonly CORE_FILES="crates/emend/src/cache.rs crates/emend/src/cells/tests.rs crates/emend/src/package/tests/cache.rs "
readonly CALC_TESTS=230
readonly GEN_TESTS=18
readonly SURVEY_TESTS=112
readonly NEW_TESTS="eval::tests::an_outermost_sum_or_difference_near_0_is_0 eval::tests::a_concatenation_longer_than_a_cell_holds_is_cut eval::criteria::tests::a_sum_area_past_the_sheets_edge_is_cut eval::dates::tests::edate_takes_a_boolean_as_value eval::dates::tests::eomonth_takes_a_boolean_as_value eval::dates::tests::networkdays_takes_a_boolean_as_value eval::numeric::tests::pmt_at_a_rate_of_minus_1_and_below_is_num eval::names::tests::a_name_inside_a_sheets_names_text_is_read_among_the_workbooks"
readonly CORE_TESTS="cells::tests::a_cached_text_reads_the_same_with_and_without_space_preserve package::tests::cache::a_cached_value_is_written_beside_a_normal_formula_kept_byte_for_byte"
readonly N_BOOKS=175
readonly N_GEN_FILES=356
readonly WANT_BOOKS=39
readonly CONTROLS="tools/calc-survey/tests/fixtures/recalc-control-1.xlsx tools/calc-survey/tests/fixtures/recalc-control-2.xlsx tools/calc-survey/tests/fixtures/recalc-control-3.xlsx"
readonly ROUND2_LINES="excel11 rows 1383; same_double 993, digits_15 11, same 223, differ_value 38, differ_kind 32, missing 0, error 0, not_calculated 0, control_differ 0, recalc_differ 0, pre_differ 15, array 0, refused 40, after_pre_differ 13, eye 5, created 2, repaired 0, not_loaded 11; gate 85|read11 rows 1045; same_double 751, digits_15 0, same 240, differ_value 2, differ_kind 0, missing 0, error 0, not_calculated 0, control_differ 0, recalc_differ 0, pre_differ 0, array 0, refused 36, after_pre_differ 0, eye 5, created 0, repaired 0, not_loaded 11; gate 0|"
readonly SIZE_RECORD=records/size-m8p2-2026-11-10-8065795.md
readonly CEILING=458752
# The entries an output may differ from its input in: a sheet's values, the
# workbook part's flag, the chain dropped with its relationship and type.
readonly ALLOWED_RE='^(changed:xl/worksheets/sheet[0-9]+[.]xml|changed:xl/workbook[.]xml|dropped:xl/calcChain[.]xml|changed:\[Content_Types\][.]xml|changed:xl/_rels/workbook[.]xml[.]rels)$'
EMDASH=$(printf '\342\200\224')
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
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
# quiet: as run, but the output is not printed (a file of corpus positions
# or a long listing); its line count is.
quiet() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*} (output to a file, not printed: $(basename "$f"))"
  "$@" >"$f" 2>"$f.err"
  RC=$?
  note "exit $RC; $(wc -l <"$f" | tr -d ' ') lines; stderr lines $(wc -l <"$f.err" | tr -d ' ')"
  SHOW=""
}
SHOW=""
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
bytes_of() { if [ -f "$1" ]; then wc -c <"$1" | tr -d ' '; else echo missing; fi; }
nonascii_bytes() {
  [ -s "$1" ] || { echo "empty or missing"; return; }
  tr -d '\t\n -~' <"$1" | wc -c | tr -d ' '
}
trailers_ok() {
  [ "$(grep -c '^Co-Authored-By:' "$1")" = 1 ] &&
    [ "$(grep -c '^Claude-Session:' "$1")" = 0 ] &&
    [ "$(sed -e '/^$/d' "$1" | tail -n 1)" = "$COAUTH" ]
}
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}
passed_names() { sed -n -E 's/^test (.*) \.\.\. ok$/\1/p' "$1" | sort; }
result_count() { sed -n -E 's/^test result: ok\. ([0-9]+) passed;.*/\1/p' "$1" | head -n 1; }
touched() { awk -F '\t' '$1 == "entry" && $3 != "identical" { print $3 ":" $2 }' "$1" | sort; }
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
summary_of() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3 }' "$1"; }
prop_shared() { [ "$1" = shared ]; }
keep_one() { [ "$1" = 1 ]; }

header() {
  note "M11 part 6 P3b, run log (specs/0066-excel-check-and-release-0-3-0.md, rulings I and J)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p6-p3b"
  note "root: <target-root> stands for <run>/target"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names; read by calc-survey and for sha256"
  note "root: <stage> stands for round 2's stage, read and never written"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p6-p3b-run.sh gate $HEAD_ARG <corpus> <stage>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  local h
  for h in "$TRANS" "$INPUTS" "$GATES"; do
    note "the helper <phase>/scripts/${h##*/}, sha256 $(sha256sum <"$h" | cut -d' ' -f1), as run:"
    sed 's/^/#     /' "$h"
  done
  note "## the environment line: the root's mount propagation and the keepalive"
  SHOW="findmnt -no PROPAGATION /"
  run "$RUN/propagation" findmnt -no PROPAGATION /
  check "the root's mount propagation is shared" prop_shared "$(cat "$RUN/propagation")"
  accept "the same check refuses private" not prop_shared private
  accept "the same check refuses an empty reading" not prop_shared ""
  SHOW="pgrep -fc '^/usr/bin/sleep 2147483647\$'"
  run "$RUN/keepalive" pgrep -fc '^/usr/bin/sleep 2147483647$'
  check "the keepalive count is 1" keep_one "$(cat "$RUN/keepalive")"
  accept "the same check refuses 0" not keep_one 0
  accept "the same check refuses 2" not keep_one 2
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version'
}

commits() {
  note "## HEAD and the commits on $BASE (the P3a record)"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
  check "the base is the P3a record's commit" same "$(git log -1 --format=%s "$BASE")" "M11 part 6 P3a record: run log, drivers, two dry runs, parse check, stage tables, check"
  mapfile -t LIST < <(git rev-list --reverse "$BASE..$TOP")
  local i c s
  for i in "${!SUBJECTS[@]}"; do
    c=${LIST[$i]:-none}
    s=$(git rev-parse --short=7 "$c" 2>/dev/null || echo none)
    check "commit $((i + 1)) ($s) has the subject: ${SUBJECTS[$i]}" same "$(git log -1 --format=%s "$c" 2>/dev/null)" "${SUBJECTS[$i]}"
    run "$RUN/files-$i" git diff --name-only "$c^" "$c"
    check "commit $((i + 1)) ($s) names exactly: ${FILES[$i]}" same "$(names "$RUN/files-$i")" "${FILES[$i]}"
    run "$RUN/msg-$i" git log -1 --format=%B "$c"
    check "commit $((i + 1)) ($s) message: no non-ASCII byte" same "$(nonascii_bytes "$RUN/msg-$i")" 0
    check "commit $((i + 1)) ($s) message: one Co-Authored-By line, last, no Claude-Session line" trailers_ok "$RUN/msg-$i"
    check "commit $((i + 1)) ($s) message: no line but the trailer is a name, a colon and a space (ruling K 3)" same "$(grep -c -E '^[A-Za-z-]+: ' "$RUN/msg-$i")" 1
  done
  local pair f h n
  for n in 1 2; do
    if [ "$n" = 1 ]; then IFS='|' read -r -a pair <<<"$GN1"; else IFS='|' read -r -a pair <<<"$GN2"; fi
    for f in "${pair[@]}"; do
      h=${f##* }; f=${f% *}
      check "commit $n names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[$((n - 1))]}" "$f"
      check "and that blob is the one planning named" same "$(git show "${LIST[$((n - 1))]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
    done
  done
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[0]}" README.md
  SHOW="git diff --name-only $BASE HEAD -- crates/emend"
  run "$RUN/core-files" git diff --name-only "$BASE" "$TOP" -- crates/emend
  check "the files of the core (crates/emend) that change are the writer's and its tests' (J 13): $CORE_FILES" same "$(names "$RUN/core-files")" "$CORE_FILES"
  SHOW="git diff $BASE HEAD -- crates/emend/src/cache.rs"
  run "$RUN/cache-diff" git diff "$BASE" "$TOP" -- crates/emend/src/cache.rs
  SHOW="git grep -n -E 'mod cache' HEAD -- crates/emend/src/lib.rs"
  run "$RUN/cache-mod" git grep -n -B1 -E 'mod cache;' "$TOP" -- crates/emend/src/lib.rs
  check "cache.rs is a module behind the feature cache" grep -q -F '#[cfg(feature = "cache")]' "$RUN/cache-mod"
  run "$RUN/lock-diff" git diff "$BASE" "$TOP" -- Cargo.lock Cargo.toml '*/Cargo.toml'
  check "no manifest and no lock changes" same "$(bytes_of "$RUN/lock-diff")" 0
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the tests by count, both targets, and the new tests by name"
  local t tgt targs
  for tgt in host "$I686"; do
    targs=""; [ "$tgt" = host ] || targs="--target $tgt"
    SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p emend-calc --lib $targs"
    run "$RUN/test-calc-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p emend-calc --lib $targs
    check "emend-calc's tests on $tgt exit 0, $CALC_TESTS passed" same "$RC:$(result_count "$RUN/test-calc-$tgt")" "0:$CALC_TESTS"
    for t in $NEW_TESTS; do
      check "$t passes on $tgt" grep -q -x -F "$t" <(passed_names "$RUN/test-calc-$tgt")
    done
    SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p emend --features cache --lib $targs"
    run "$RUN/test-core-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p emend --features cache --lib $targs
    check "emend's library tests with the feature cache on $tgt exit 0" same "$RC" 0
    for t in $CORE_TESTS; do
      check "$t passes on $tgt" grep -q -x -F "$t" <(passed_names "$RUN/test-core-$tgt")
    done
    SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set $targs"
    run "$RUN/test-gen-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set $targs
    check "the generator's tests on $tgt exit 0, $GEN_TESTS passed" same "$RC:$(result_count "$RUN/test-gen-$tgt")" "0:$GEN_TESTS"
  done
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p calc-survey"
  run "$RUN/test-survey" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p calc-survey
  check "calc-survey's tests exit 0, $SURVEY_TESTS passed" same "$RC:$(result_count "$RUN/test-survey")" "0:$SURVEY_TESTS"
}

gen_run() {
  note "## two generations of the set, and the set against round 2's stage (I 12)"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p excel-set -p xlsx-diff -p calc-survey"
  run "$RUN/build-tools" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p excel-set -p xlsx-diff -p calc-survey
  check "the tools build" same "$RC" 0
  GEN=$TARGET/release/excel-set
  XD=$TARGET/release/xlsx-diff
  local g f
  for g in 1 2; do
    SHOW="<target-root>/release/excel-set m11 <run>/gen-$g"
    run "$RUN/gen-$g.out" "$GEN" m11 "$RUN/gen-$g"
    check "generation $g exits 0" same "$RC" 0
    SHOW="(cd <run>/gen-$g && find . -type f | sort | xargs sha256sum) (not printed)"
    quiet "$RUN/gen-$g.sha" bash -c 'cd "$1" && find . -type f | LC_ALL=C sort | xargs sha256sum' _ "$RUN/gen-$g"
  done
  check "the two generations print the same counts" cmp -s "$RUN/gen-1.out" "$RUN/gen-2.out"
  check "the two generations hold the same $N_GEN_FILES files, byte for byte by sha256" eval 'cmp -s "$RUN/gen-1.sha" "$RUN/gen-2.sha" && [ "$(wc -l <"$RUN/gen-1.sha")" = "$N_GEN_FILES" ]'
  SET=$RUN/gen-1
  note "the set's text files by sha256, new and round 2's:"
  for f in cases.tsv edits.tsv manifest.tsv carried.tsv checklist.txt results-emend.txt; do
    note "  $f new $(sha256sum <"$SET/$f" | cut -d' ' -f1) round 2 $(sha256sum <"$STAGE/$f" | cut -d' ' -f1)"
  done
  for f in cases.tsv edits.tsv manifest.tsv; do
    check "$f is round 2's, byte for byte (I 12)" cmp -s "$SET/$f" "$STAGE/$f"
  done
  for f in carried.tsv checklist.txt; do
    check "$f is round 2's, byte for byte" cmp -s "$SET/$f" "$STAGE/$f"
  done
  SHOW="diff <round 2's results-emend.txt> <run>/gen-1/results-emend.txt | grep -c '^[<>]'"
  run "$RUN/results-lines" bash -c 'diff "$1" "$2" | grep -c "^[<>]"' _ "$STAGE/results-emend.txt" "$SET/results-emend.txt"
  note "info: emend's results are regenerated; the lines that differ from round 2's, both sides counted, are printed above"
  check "the new results hold as many lines as round 2's" same "$(wc -l <"$SET/results-emend.txt")" "$(wc -l <"$STAGE/results-emend.txt")"
  SHOW="(cd <stage>/files/input && sha256sum *) and the same for <run>/gen-1/files/input (not printed)"
  quiet "$RUN/inputs-stage.sha" bash -c 'cd "$1" && sha256sum *' _ "$STAGE/files/input"
  quiet "$RUN/inputs-new.sha" bash -c 'cd "$1" && sha256sum *' _ "$SET/files/input"
  check "the two lists name the same $N_BOOKS inputs" same "$(awk '{ print $2 }' "$RUN/inputs-stage.sha" | tr '\n' ' ')|$(wc -l <"$RUN/inputs-stage.sha" | tr -d ' ')" "$(awk '{ print $2 }' "$RUN/inputs-new.sha" | tr '\n' ' ')|$N_BOOKS"
  SHOW="python3 -I -B <phase>/scripts/inputs.py <stage>/files/input <run>/gen-1/files/input"
  run "$RUN/inputs" python3 -I -B "$INPUTS" "$STAGE/files/input" "$SET/files/input"
  check "inputs.py ran" same "$RC" 0
  local differ
  differ=$(sed -n -E 's/^workbooks: same [0-9]+, differ ([0-9]+), round 2 alone 0, new alone 0$/\1/p' "$RUN/inputs")
  if same "$differ" 0; then
    ok "every input is round 2's, byte for byte (I 12)"
  else
    finding "${differ:-an unread number of} input(s) differ from round 2's (I 12), cell by cell above; a formula element changed in $(grep -c 'formula DIFFERS' "$RUN/inputs") cell(s), and the part outside the cells differs in $(grep -c 'outside the cells is DIFFERENT' "$RUN/inputs") entr(ies)"
  fi
  check "the inputs' departure is exactly the one ruling K 2 accepts: recalc-R84.xlsx alone, 15 cells (1 + 1 + 13), 0 formula changes, 0 entries differing outside the cells, names and order kept" same "$(grep -c '^workbook ' "$RUN/inputs")|$(grep '^workbook ' "$RUN/inputs")|$(sed -n -E 's/^    cells changed: ([0-9]+); formula elements changed among them: ([0-9]+)$/\1:\2/p' "$RUN/inputs" | tr '\n' ' ')|$(grep -c 'outside the cells is the same' "$RUN/inputs")|$(grep -c 'outside the cells is DIFFERENT' "$RUN/inputs")|$(grep -c "names or order differ" "$RUN/inputs")|$differ" "1|workbook recalc-R84.xlsx differs|1:0 1:0 13:0 |3|0|0|1"
  SHOW="tail -n +3 <run>/gen-1/manifest.tsv | cut -f2,3 | sort -u (not printed)"
  quiet "$RUN/books" bash -c 'tail -n +3 "$1/manifest.tsv" | cut -f2,3 | LC_ALL=C sort -u' _ "$SET"
  check "the manifest names $N_BOOKS files" same "$(wc -l <"$RUN/books" | tr -d ' ')" "$N_BOOKS"
}

entries_run() {
  note "## every output against its input, entry by entry (tools/xlsx-diff)"
  local f got extra okn=0
  for f in $(cut -f1 "$RUN/books"); do
    "$XD" "$SET/files/input/$f" "$SET/files/output/$f" >"$RUN/diff-$f" 2>&1
    got=$(touched "$RUN/diff-$f" | tr '\n' ' ')
    extra=$(touched "$RUN/diff-$f" | grep -c -v -E "$ALLOWED_RE")
    if same "$extra" 0 && [ "$(awk -F "\t" '$1 == "archive" && $2 == "flagged" { print $3 }' "$RUN/diff-$f")" = 0 ] && [ "$(awk -F "\t" '$1 == "archive" && $2 == "added" { print $3 }' "$RUN/diff-$f")" = 0 ] && grep -q -x -F "archive	order_preserved	yes" "$RUN/diff-$f"; then
      okn=$((okn + 1))
    else
      finding "$f: an entry differs that the call should not touch, or an entry is flagged or added: [$got]"
    fi
  done
  note "\$ <target-root>/release/xlsx-diff <run>/gen-1/files/input/<file> <run>/gen-1/files/output/<file>, for each file (outputs not printed)"
  check "every output differs from its input in a sheet's values, the workbook's flag or the chain dropped alone, none flagged or added, order kept: $N_BOOKS files" same "$okn" "$N_BOOKS"
  printf 'entry\txl/worksheets/sheet1.xml\tchanged\nentry\txl/styles.xml\tchanged\nentry\txl/calcChain.xml\tdropped\n' >"$RUN/ctl-touched"
  accept "the reading refuses a planted change to the styles part and passes a sheet and the chain" same "$(touched "$RUN/ctl-touched" | grep -c -v -E "$ALLOWED_RE")" 1
}

compare_run() {
  note "## the comparison (I 12): round 2's results again as a control, then the new results, against round 2's returned files"
  local args=(--manifest "$STAGE/manifest.tsv" --cases "$STAGE/cases.tsv" --edits "$STAGE/edits.tsv" --read11 "$STAGE/returned/results-read11.txt")
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <stage>/results-emend.txt <stage>/returned/results-excel11.txt --manifest <stage>/manifest.tsv --cases <stage>/cases.tsv --edits <stage>/edits.tsv --read11 <stage>/returned/results-read11.txt --out <run>/round2-again.tsv"
  run "$RUN/round2-again" python3 -I -B scripts/excel-check-compare.py set11 "$STAGE/results-emend.txt" "$STAGE/returned/results-excel11.txt" "${args[@]}" --out "$RUN/round2-again.tsv"
  accept "round 2's results give round 2's two printed lines (gate 85 and gate 0)" same "$RC $(tr '\n' '|' <"$RUN/round2-again")" "0 $ROUND2_LINES"
  accept "and round 2's rows file, byte for byte" cmp -s "$RUN/round2-again.tsv" "$STAGE/returned/comparison.tsv"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <run>/gen-1/results-emend.txt <stage>/returned/results-excel11.txt --manifest <stage>/manifest.tsv --cases <stage>/cases.tsv --edits <stage>/edits.tsv --read11 <stage>/returned/results-read11.txt --out <run>/comparison.tsv"
  run "$RUN/comparison" python3 -I -B scripts/excel-check-compare.py set11 "$SET/results-emend.txt" "$STAGE/returned/results-excel11.txt" "${args[@]}" --out "$RUN/comparison.tsv"
  check "the comparison exits 0 and prints two lines, excel11 and read11" same "$RC $(cut -d' ' -f1 "$RUN/comparison" | tr '\n' ' ')" "0 excel11 read11 "
  SHOW="python3 -I -B <phase>/scripts/gates.py <run>/comparison.tsv <stage>/returned/comparison.tsv"
  run "$RUN/gates" python3 -I -B "$GATES" "$RUN/comparison.tsv" "$STAGE/returned/comparison.tsv"
  check "gates.py ran" same "$RC" 0
  check "gates.py lists as many gate rows as the comparison's two lines count" same "$(sed -n -E 's/^gate rows now: ([0-9]+)$/\1/p' "$RUN/gates")" "$(sed -n -E 's/.*; gate ([0-9]+)$/\1/p' "$RUN/comparison" | awk '{ s += $1 } END { print s + 0 }')"
  python3 -I -B "$GATES" "$STAGE/returned/comparison.tsv" "$STAGE/returned/comparison.tsv" >"$RUN/ctl-gates"
  accept "the same helper over round 2's rows against themselves counts 85 gate rows and none moved" same "$(grep -E '^gate rows now|^gate round 2' "$RUN/ctl-gates" | tr '\n' '|')" "gate rows now: 85|gate round 2 no, now no: 2343|gate round 2 yes, now yes: 85|"
  note "info: every gate row left is named above with emend's and Excel's values; the stop report gives each its cause"
}

build_old() {
  note "## the tree at $BASE, for the corpus measure, the harness and the sizes"
  OLD=$RUN/old
  mkdir -p "$OLD"
  SHOW="git archive $BASE | tar -x -C <run>/old"
  run "$RUN/old-archive" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$BASE" "$OLD"
  check "the tree at $BASE is written" same "$RC" 0
  SHOW="(cd <run>/old && CARGO_TARGET_DIR=<run>/target-old cargo build --locked --release -p calc-survey)"
  run "$RUN/build-old" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --locked --release -p calc-survey' _ "$OLD" "$RUN/target-old"
  check "calc-survey builds at $BASE" same "$RC" 0
  NEW=$RUN/new
  mkdir -p "$NEW"
  SHOW="git archive $TOP | tar -x -C <run>/new (ruling K 4: HEAD's tree beside the old one, for the sizes)"
  run "$RUN/new-archive" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$TOP" "$NEW"
  check "the tree at HEAD is written beside the old one" same "$RC" 0
  check "the two trees' paths have equal length" same "${#OLD}" "${#NEW}"
}

corpus_run() {
  note "## the corpus measure (ruling G 10, I 12): --compare and --whole at $BASE and at HEAD, joined cell by cell, by count"
  local cor=$RUN/corpus side mode bin
  mkdir -p "$cor"
  for side in old new; do
    bin=$TARGET/release/calc-survey
    [ "$side" = old ] && bin=$RUN/target-old/release/calc-survey
    for mode in compare whole; do
      SHOW="CALC_SURVEY_CELLS=<run>/corpus/$side-$mode.cells <$side calc-survey> --$mode <corpus>"
      quiet "$cor/$side-$mode.out" env CALC_SURVEY_CELLS="$cor/$side-$mode.cells" "$bin" "--$mode" "$CORPUS"
      check "$side --$mode exits 0" same "$RC" 0
      note "$side --$mode, its summary lines:"
      grep -E '^summary	' "$cor/$side-$mode.out" | sed 's/^/#   /'
      note "$side --$mode: cell lines written $(wc -l <"$cor/$side-$mode.cells" | tr -d ' ')"
    done
  done
  note "the lines of --compare and --whole that differ between old and new, by count: compare $(diff "$cor/old-compare.out" "$cor/new-compare.out" | grep -c '^[<>]'), whole $(diff "$cor/old-whole.out" "$cor/new-whole.out" | grep -c '^[<>]')"
  cat "$cor/old-compare.cells" "$cor/old-whole.cells" >"$cor/old.cells"
  cat "$cor/new-compare.cells" "$cor/new-whole.cells" >"$cor/new.cells"
  SHOW="python3 -I -B <phase>/scripts/transitions.py <run>/corpus/old.cells <run>/corpus/new.cells <run>/corpus/keys"
  run "$RUN/transitions" python3 -I -B "$TRANS" "$cor/old.cells" "$cor/new.cells" "$cor/keys"
  check "the join ran" same "$RC" 0
  check "every cell is on both sides, for each mode (old alone 0, new alone 0)" same "$(grep -c -E 'cells: .*old alone 0, new alone 0$' "$RUN/transitions")" 2
  local a2d dt
  a2d=$(sed -n -E 's/^(compare|whole) agreed and now differ: ([0-9]+)$/\2/p' "$RUN/transitions" | awk '{ s += $1 } END { print s + 0 }')
  dt=$(sed -n -E 's/^(compare|whole) newly refused: from agree to refused\.date_text_not_read: ([0-9]+)$/\2/p' "$RUN/transitions" | awk '{ s += $1 } END { print s + 0 }')
  note "cells that agreed at $BASE and now differ, both modes: $a2d"
  note "cells that agreed at $BASE and are now refused as date_text_not_read, both modes: $dt"
  if [ "$a2d" != 0 ]; then
    finding "$a2d corpus cell(s) agreed at $BASE and differ now (by mode, workbook and function above)"
  fi
  if [ "$dt" != 0 ]; then
    finding "$dt corpus cell(s) agreed at $BASE and are now refused under the date reader's class (J 8), by count above"
  fi
  printf 'compare newly refused: from agree to refused.date_text_not_read: 2\nwhole newly refused: from agree to refused.date_text_not_read: 3\n' >"$RUN/ctl-dt"
  accept "the same reading sums a planted 2 and 3 to 5" same "$(sed -n -E 's/^(compare|whole) newly refused: from agree to refused\.date_text_not_read: ([0-9]+)$/\2/p' "$RUN/ctl-dt" | awk '{ s += $1 } END { print s + 0 }')" 5
  note "info: the files of corpus positions (<run>/corpus) stay in <run> and are not part of any record"
}

harness_bad() {
  awk -F'\t' '
    $1 == "finding" { if (NF != 5 || $2 !~ /^[0-9a-f]{12}$/ || $3 !~ /^(a|b)$/ || $4 !~ /^[a-z_]+$/ || $5 !~ /^[0-9]+$/) print "finding"; next }
    $1 == "control" { if (NF != 4 || $2 !~ /^(1|2|3)$/ || $3 !~ /^[a-z0-9_]+$/ || $4 !~ /^(yes|no)$/) print "control"; next }
    {
      if (NF != 3) { print "fields"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ /^[a-z0-9_]+([.][a-z0-9_]+)*$/) { print "key"; next }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}

harness_run() {
  note "## the harness's first pass at $BASE and at HEAD (J 14: a cell the writer does not touch keeps its bytes)"
  local side bin out err
  for side in old new; do
    bin=$TARGET/release/calc-survey
    [ "$side" = old ] && bin=$RUN/target-old/release/calc-survey
    mkdir -p "$RUN/harness-$side"
    out=$RUN/harness-$side.txt; err=$RUN/harness-$side.err
    echo "\$ <$side calc-survey> --recalc-harness <corpus> <run>/harness-$side (stdout to <run>/harness-$side.txt, not printed here; stderr below)"
    "$bin" --recalc-harness "$CORPUS" "$RUN/harness-$side" >"$out" 2>"$err"
    RC=$?
    cat "$err"
    note "$side harness exit status: $RC; $(wc -l <"$out" | tr -d ' ') lines"
    check "the $side first pass exits 0 with nothing on stderr" same "$RC:$(bytes_of "$err")" "0:0"
    check "every line of the $side pass is an allowed line: ids, run kinds, keys, counts, booleans" same "$(harness_bad "$out")" 0
    note "the $side pass's summary lines:"
    grep '^summary	' "$out" | sed 's/^/#   /'
    check "the $side pass read $WANT_BOOKS workbooks, wrote its manifest, is whole, with 0 findings" same "$(summary_of "$out" workbooks):$(summary_of "$out" manifest_written):$(summary_of "$out" whole):$(summary_of "$out" findings)" "$WANT_BOOKS:yes:yes:0"
  done
  printf '0123456789ab\tharness.a.runs\t1\nfinding\t0123456789ab\ta\tsheet\t1\nfinding\tSheet1\ta\tsheet\t1\n0123456789ab\tB7\t1\n' >"$RUN/ctl-harness.txt"
  accept "of four planted lines, the finding naming a sheet and the line with a cell for a key are refused (2)" same "$(harness_bad "$RUN/ctl-harness.txt")" 2
  note "the totals that differ between the two passes (information; emend-calc's values changed):"
  diff <(grep '^total	' "$RUN/harness-old.txt") <(grep '^total	' "$RUN/harness-new.txt") | grep '^[<>]' | sed 's/^/#   /'
  note "info: the runs of each pass, old then new: $(awk -F '\t' '$1 == "total" && ($2 == "harness.a.runs" || $2 == "harness.b.runs") { print $2 "=" $3 }' "$RUN/harness-old.txt" | tr '\n' ' ')| $(awk -F '\t' '$1 == "total" && ($2 == "harness.a.runs" || $2 == "harness.b.runs") { print $2 "=" $3 }' "$RUN/harness-new.txt" | tr '\n' ' ')"
  local i=0 c
  mkdir -p "$RUN/controls-gen"
  SHOW="<target-root>/release/calc-survey --recalc-controls <run>/controls-gen"
  run "$RUN/controls-gen.txt" "$TARGET/release/calc-survey" --recalc-controls "$RUN/controls-gen"
  for c in $CONTROLS; do
    i=$((i + 1))
    check "the generator writes control $i as the committed fixture, byte for byte" cmp -s "$RUN/controls-gen/control-$i.xlsx" "$REPO/$c"
  done
}

size_run() {
  note "## the size figures (J 13): the core without and with the feature cache, at $BASE and at HEAD"
  local SR=$RUN/size zx side root
  mkdir -p "$SR"
  for side in old new; do
    root=$NEW; [ "$side" = old ] && root=$OLD
    SHOW="(cd <run>/$side && CARGO_TARGET_DIR=<run>/size/$side cargo build --locked -p size-probe --bin probe-emend-format-write-xml --features emend,xml --profile size --target $I686)"
    run "$RUN/build-format-$side" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --locked -p size-probe --bin probe-emend-format-write-xml --features emend,xml --profile size --target "$3"' _ "$root" "$SR/$side" "$I686"
    check "the format probe builds at $side" same "$RC" 0
    SHOW="size -A <run>/size/$side/$I686/size/probe-emend-format-write-xml"
    run "$RUN/size-format-$side" size -A "$SR/$side/$I686/size/probe-emend-format-write-xml"
  done
  local fo fn
  fo=$(total_of "$RUN/size-format-old"); fn=$(total_of "$RUN/size-format-new")
  check "both format figures were read (digits)" eval 'digits "$fo" && digits "$fn"'
  check "the core's format probe is the same size at $BASE and at HEAD (the writer's change is behind the feature)" same "$fo" "$fn"
  SHOW="git show HEAD:$SIZE_RECORD | grep -F '| \`probe-zip-xml\` | '"
  run "$RUN/zxline" bash -c 'git show "HEAD:$1" | grep -F "| \`probe-zip-xml\` | "' _ "$SIZE_RECORD"
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$RUN/zxline")
  check "the size record's probe-zip-xml figure was read (digits)" digits "$zx"
  if digits "$fn" && digits "${zx:-x}"; then
    note "the core's budget at HEAD: $fn - $zx = $((fn - zx)), $((CEILING - (fn - zx))) under the ceiling $CEILING"
    check "the budget is under the ceiling $CEILING" [ "$((fn - zx))" -le "$CEILING" ]
  fi
  local KP
  for side in old new; do
    root=$NEW; [ "$side" = old ] && root=$OLD
    KP=$RUN/cache-size-$side
    mkdir -p "$KP/src"
    cp "$root/Cargo.lock" "$KP/Cargo.lock"
    cp "$root/rust-toolchain.toml" "$KP/rust-toolchain.toml"
    cat >"$KP/Cargo.toml" <<EOT
[package]
name = "cache-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$root/crates/emend" }

[features]
cache = ["emend/cache"]

[[bin]]
name = "core"
path = "src/core.rs"

[[bin]]
name = "cache"
path = "src/cache.rs"
required-features = ["cache"]

EOT
    sed -n '/^\[profile.size\]/,/^$/p' "$root/Cargo.toml" >>"$KP/Cargo.toml"
    cat >"$KP/src/core.rs" <<'EOF'
//! The core alone: a workbook made from emend's template, A1 set to the
//! number on the command line and B1 to the formula A1*3, written and
//! opened again, B1 set to a value with emend's own call, written again;
//! the output's length printed. Built with and without the feature.
use std::io::Cursor;

use emend::cells::{CellRef, Value};
use emend::package::Package;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let n: f64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, CellRef { row: 1, col: 1 }, Value::Number(n));
    package.set_cell(SHEET, CellRef { row: 1, col: 2 }, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    package.set_cell(SHEET, CellRef { row: 1, col: 2 }, Value::Number(n * 3.0));
    let mut again = Vec::new();
    package.write_to(&mut again).expect("written again");
    println!("{}", again.len());
}
EOF
    cat >"$KP/src/cache.rs" <<'EOF'
//! The core with the feature's calls: the core consumer's workbook, opened
//! again, B1's cached value set beside its formula as a text with a space
//! at its end (the writer's new form, J 13), C1 given a new formula with
//! its value; the output's length printed.
use std::io::Cursor;

use emend::cache::Cached;
use emend::cells::{CellRef, Value};
use emend::package::Package;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let n: f64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, CellRef { row: 1, col: 1 }, Value::Number(n));
    package.set_cell(SHEET, CellRef { row: 1, col: 2 }, Value::Formula("A1&\" \"".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    package.set_cached_value(SHEET, CellRef { row: 1, col: 2 }, Cached::Text(format!("{n} ")));
    package.set_formula_with_value(
        SHEET,
        CellRef { row: 1, col: 3 },
        "A1+1".to_string(),
        Cached::Number(n + 1.0),
    );
    let mut again = Vec::new();
    package.write_to(&mut again).expect("written again");
    println!("{}", again.len());
}
EOF
    local b label bin feat
    for b in "core core -" "core-on core cache" "cache cache cache"; do
      set -- $b; label=$1; bin=$2; feat=$3
      if [ "$feat" = - ]; then
        SHOW="(cd <run>/cache-size-$side && CARGO_TARGET_DIR=<run>/size/cache-$side-$label cargo build --offline --bin $bin --profile size --target $I686)"
        run "$RUN/build-k-$side-$label" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$KP" "$SR/cache-$side-$label" "$bin" "$I686"
      else
        SHOW="(cd <run>/cache-size-$side && CARGO_TARGET_DIR=<run>/size/cache-$side-$label cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
        run "$RUN/build-k-$side-$label" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$KP" "$SR/cache-$side-$label" "$bin" "$I686" "$feat"
      fi
      check "the $side $label consumer builds (exit 0, no warning)" eval '[ "$RC" = 0 ] && [ "$(grep -c -E "^warning" "$RUN/build-k-$side-$label")" = 0 ]'
      SHOW="size -A <run>/size/cache-$side-$label/$I686/size/$bin"
      run "$RUN/size-k-$side-$label" size -A "$SR/cache-$side-$label/$I686/size/$bin"
      SECT[$side-$label]=$(total_of "$RUN/size-k-$side-$label")
      check "the $side $label figure was read (digits)" digits "${SECT[$side-$label]:-x}"
    done
    SHOW="<run>/size/cache-$side-cache/$I686/size/cache 2"
    run "$RUN/k-run-$side" "$SR/cache-$side-cache/$I686/size/cache" 2
    check "the i686 $side cache consumer runs: exit 0 and a length (digits)" eval '[ "$RC" = 0 ] && digits "$(tr -d "\n" <"$RUN/k-run-$side")"'
  done
  check "the core consumer without the feature is the same size at $BASE and at HEAD" same "${SECT[old-core]:-x}" "${SECT[new-core]:-y}"
  check "the core consumer with the feature on, its calls not linked, is the same size at $BASE and at HEAD" same "${SECT[old-core-on]:-x}" "${SECT[new-core-on]:-y}"
  for side in old new; do
    if digits "${SECT[$side-core]:-x}" && digits "${SECT[$side-core-on]:-x}" && digits "${SECT[$side-cache]:-x}"; then
      note "$side: the core consumer without the feature ${SECT[$side-core]}, with it ${SECT[$side-core-on]}; the cache consumer ${SECT[$side-cache]}; the feature's own cost over the core ${SECT[$side-cache]} - ${SECT[$side-core]} = $(( ${SECT[$side-cache]} - ${SECT[$side-core]} ))"
    fi
  done
  if digits "${SECT[old-cache]:-x}" && digits "${SECT[new-cache]:-x}"; then
    note "the writer's change (J 13) with the feature's calls linked: ${SECT[new-cache]} - ${SECT[old-cache]} = $(( ${SECT[new-cache]} - ${SECT[old-cache]} ))"
  fi
}

scans() {
  note "## the text scans, the privacy scan, the end"
  local f
  for f in "$PHASE/scripts/m11p6-p3b-run.sh" "$TRANS" "$INPUTS" "$GATES"; do
    check "${f##*/}: no non-ASCII byte, no U+2014, no address" eval '[ "$(nonascii_bytes "$f")" = 0 ] && ! grep -q -F "$EMDASH" "$f" && ! grep -q -E "$EMAIL_RE" "$f"'
  done
  printf 'x control%sexample.invalid y\n' "$AT" >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
  SHOW="scripts/privacy.sh --range $BASE..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE..$TOP"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$RUN/privacy")" "0:PASS privacy"
  check "it scanned $WANT_COUNT commits with 0 findings" grep -q -E "^privacy: $WANT_COUNT commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"
  SHOW="git grep -c -F <U+2014> HEAD"
  run "$RUN/emdash" git grep -c -F "$EMDASH" "$TOP"
  check "the tree at HEAD holds no U+2014 (exit 1, no output)" same "$RC:$(bytes_of "$RUN/emdash")" "1:0"
  SHOW="git grep -n -E '/home/' HEAD -- crates tools"
  run "$RUN/home-paths" git grep -n -E '/home/' "$TOP" -- crates tools
  check "no absolute home path in crates or tools at HEAD (exit 1, no output)" same "$RC:$(bytes_of "$RUN/home-paths")" "1:0"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  SHOW="the stage's files by sha256, at the end against the start"
  check "round 2's stage is unchanged by the run" cmp -s "$RUN/stage-start.sha" <(cd "$STAGE" && find . -type f | LC_ALL=C sort | xargs sha256sum)
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=target --exclude-dir=target-old --exclude-dir=old --exclude-dir=new --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=corpus --exclude-dir=size --exclude-dir=harness-old --exclude-dir=harness-new"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=target --exclude-dir=target-old --exclude-dir=old --exclude-dir=new --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=corpus --exclude-dir=size --exclude-dir=harness-old --exclude-dir=harness-new
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
}

main() {
  declare -gA SECT=()
  header
  (cd "$STAGE" && find . -type f | LC_ALL=C sort | xargs sha256sum) >"$RUN/stage-start.sha"
  note "round 2's stage: $(wc -l <"$RUN/stage-start.sha" | tr -d ' ') files hashed at the start"
  commits || return 1
  gate_run
  tests_run
  gen_run
  entries_run
  compare_run
  build_old
  corpus_run
  harness_run
  size_run
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS (ruling K 2 expects exactly 1: the inputs' departure)"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 1 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 1 ]
}

scrub() { sed -u -e "s#$TARGET#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$STAGE#<stage>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
