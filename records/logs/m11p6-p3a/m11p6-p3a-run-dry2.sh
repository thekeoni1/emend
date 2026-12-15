#!/usr/bin/env bash
# Milestone 11 part 6 P3a (specs/0066-excel-check-and-release-0-3-0.md,
# planning's ruling G and the P3a brief), the run without Excel. Built on
# P2's driver (records/logs/m11p6-p2). It pushes nothing and changes nothing
# in the repository: it reads <repo>, the corpus and the P2 and P3 records,
# writes under <run>, and writes the stage and its zip under the stage root.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m11p6-p3a-run.sh gate <head> <corpus> <stage root>
#
# It covers: the ten commits on the P3 record and what each holds (the doc
# commit by rule GN, with the hashes taken before it); the gate on both
# targets; the tests of G 2 to G 5 by name on both targets, the generator's,
# calc-survey's and the comparison's tests; two generations of round 2's
# set, byte-identical, and each count the generator prints (G 7); every
# output against its input, entry by entry; every input and output opened by
# LibreOffice by the pinned image with no network; the comparison's eighteen
# controls (G 8), an identity run, and round 1's returned files classed again
# by the new comparison (information); the opener's repair retry by its text
# (its parse check is not made here: G 8); the corpus measure of G 10, part
# 5's --compare and --whole at the tree before P3a's code (02f701f with the
# cell sink applied) and at HEAD, joined cell by cell and printed by count;
# the stage and its zip; the text scans, the privacy scan, the tree clean at
# the start and the end; whether a library crate of the core changed.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script; "# info: ..." gates nothing. The roots <run>, <phase>, <repo>,
# <corpus>, <stage-root>, <target-root> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m11p6-p3a-run.sh gate <head> <corpus> <stage root>"
[ "$#" -eq 4 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
STAGE_ROOT=$(readlink -f "$4")
[ -d "$STAGE_ROOT" ] || { echo "the stage root is not a directory" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p6-p3a
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$RUN/target"
SELF=$(readlink -f "$0")
readonly TRANS=$PHASE/scripts/transitions.py
readonly MERGED=$PHASE/scripts/merged-cells.py
readonly DOCHASHES=$PHASE/doc-hashes-before-commit.txt
cd "$REPO" || exit 2

readonly BASE=1e85fa0
readonly OLD=02f701f
readonly SINK_FIRST=eddd84b
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1
readonly LO_DIGEST=sha256:6ce8008ad50505701eaddf421e22b469d31a5701af1344739a25fde8a4fab484
readonly LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
readonly SUBJECTS=(
  "M11 part 6 P3a: commit planning docs (0066 P3 verification, ruling G; ROADMAP)"
  "M11 part 6 P3a: PMT with numerator and denominator divided by the growth (0066 G 2)"
  "M11 part 6 P3a: the PMT test's two doubles by their shortest text (0066 G 2)"
  "M11 part 6 P3a: a merged range is read as any other area (0066 G 3)"
  "M11 part 6 P3a: a name inside a name's text is looked up in its holder's scope (0066 G 4)"
  "M11 part 6 P3a: an area reduced inside a name's text is refused as name_area (0066 G 5)"
  "M11 part 6 P3a: round 2's set, the probe workbooks and the new probes (0066 G 6, G 7)"
  "M11 part 6 P3a: the opener's repair retry and the comparison's new classes (0066 G 8)"
  "M11 part 6 P3a: calc-survey's cell sink, for the corpus measure (0066 G 10)"
  "M11 part 6 P3a: the cell sink hashes a sheet's name by FNV-1a (0066 G 10)"
)
readonly WANT_COUNT=10
readonly FILES=(
  "ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "
  "crates/emend-calc/src/eval/numeric.rs crates/emend-calc/src/eval/numeric/tests.rs tools/calc-survey/src/harness/tests.rs tools/calc-survey/tests/fixtures/README.md tools/calc-survey/tests/fixtures/recalc-control-3.xlsx "
  "crates/emend-calc/src/eval/numeric/tests.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/aggregate.rs crates/emend-calc/src/eval/area.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/recalc.rs crates/emend-calc/src/recalc/book.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/tests.rs tools/calc-survey/src/compare/whole.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/names.rs crates/emend-calc/src/eval/names/tests.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/graph.rs crates/emend-calc/src/graph/tests.rs crates/emend-calc/src/recalc.rs crates/emend-calc/src/recalc/book.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/whole.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/area.rs crates/emend-calc/src/eval/dates/tests.rs crates/emend-calc/src/eval/names.rs crates/emend-calc/src/eval/names/tests.rs crates/emend-calc/src/eval/tests.rs "
  "tools/excel-set/src/m11.rs tools/excel-set/src/m11/items.rs tools/excel-set/src/m11/tests.rs "
  "scripts/excel-check-compare-test.py scripts/excel-check-compare.py scripts/excel-check-open.ps1 "
  "tools/calc-survey/src/cells.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/whole.rs tools/calc-survey/src/main.rs "
  "tools/calc-survey/src/cells.rs "
)
readonly GN1="specs/0066-excel-check-and-release-0-3-0.md bc62c48a6f8ad5668f5540f055d61771eb9b84c30acbf8b3f408f60736c8658b|ROADMAP.md 271ff59c184b980c65a00184ea3038047c982591b6f0bdd9f157aa611e8e88ee"
readonly G_TESTS="eval::numeric::tests::pmt_gives_excels_two_values_of_the_first_round_bit_for_bit eval::tests::a_merged_range_is_read_by_implicit_intersection_as_any_area eval::names::tests::a_name_inside_a_workbook_names_text_is_a_workbook_name eval::names::tests::a_name_inside_a_sheets_names_text_is_read_from_that_sheet eval::names::tests::an_area_reduced_inside_a_names_text_is_refused eval::names::tests::a_name_in_an_array_place_is_admitted_by_its_text"
readonly CALC_TESTS=228
readonly GEN_TESTS="m11::tests::no_probe_reads_a_cell_that_holds_another_cases_formula m11::tests::r85s_inputs_read_back_as_the_doubles_meant m11::tests::the_set_is_made_twice_the_same m11::tests::no_result_is_the_sentinel_and_every_case_has_its_lines m11::tests::every_input_formula_holds_the_sentinel_or_a_given_value m11::tests::every_function_and_rule_item_is_in_the_set"
readonly GEN_COUNT=18
readonly SURVEY_TESTS=112
readonly COMPARE_OK=56
readonly GEN_OUT="m11 set: 175 workbooks (cycle 3, eye 5, function 2, probe 147, prompt 2, recalc 13, rule 3), 1045 cases (cycle 7, eye 5, function 350, probe 179, prompt 3, recalc 335, rule 166), 18 edits|probe split: functions.xlsx | F06 t-ev | 24|probe split: functions.xlsx | F12 t-aggregate | 12|probe split: functions.xlsx | F14 t-criteria | 44|probe split: functions.xlsx | F18 t-lookup | 32|probe split: rules.xlsx | R14 | 4|probe split: rules.xlsx | R16 | 3|probe split: rules.xlsx | R17 | 6|probe split: rules.xlsx | R28 | 2|probe split: rules.xlsx | R37 | 3|probe split: rules.xlsx | R86 | 7|probe split: total 137|new probe: probe-R41.xlsx | 2|new probe: probe-R71.xlsx | 2|new probe: probe-R72.xlsx | 2|new probe: probe-R85.xlsx | 30|new probe: probe-R66b.xlsx | 1|new probe: probe-R66c.xlsx | 1|new probe: probe-R66d.xlsx | 1|new probe: probe-R67b.xlsx | 1|new probe: probe-R66e.xlsx | 1|new probe: probe-R66f.xlsx | 1|new probe: total 42 in 10 workbooks|input formulas carried: 54 in 54 probes|cases: 1045 = 1003 of the earlier set + 42 new|"
readonly N_BOOKS=175
readonly N_CASES=1045
readonly N_GEN_FILES=356
readonly P2REC=records/logs/m11p6-p2
readonly P3REC=records/logs/m11p6-p3
readonly P5REC=records/logs/m11p5-p4b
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

header() {
  note "M11 part 6 P3a, run log (specs/0066-excel-check-and-release-0-3-0.md, ruling G)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p6-p3a"
  note "root: <target-root> stands for <run>/target"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names; read by calc-survey, merged-cells.py and for sha256"
  note "root: <stage-root> stands for the directory the stage and its zip are written in"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p6-p3a-run.sh gate $HEAD_ARG <corpus> <stage-root>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  local h
  for h in "$TRANS" "$MERGED"; do
    note "the helper <phase>/scripts/${h##*/}, sha256 $(sha256sum <"$h" | cut -d' ' -f1), as run:"
    sed 's/^/#     /' "$h"
  done
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version; podman --version'
  SHOW="command -v pwsh powershell powershell.exe"
  run "$RUN/pwsh" bash -c 'command -v pwsh powershell powershell.exe; true'
  note "what PowerShell this machine reaches is printed above; there is no Excel here, and this script runs neither PowerShell nor the opener (its parse check is made once on the Windows host, G 8)"
}

commits() {
  note "## HEAD and the commits on $BASE (the P3 record)"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
  check "the base is the P3 record's commit" same "$(git log -1 --format=%s "$BASE")" "M11 part 6 P3 record: round 1 as it came back, the comparison, run log, check"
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
    check "commit $((i + 1)) ($s) message: no line but the trailer looks like a trailer" same "$(grep -c -E '^[A-Za-z-]+:' "$RUN/msg-$i")" 1
  done
  check "commit 1 is $OLD, the tree before P3a's code" same "$(git rev-parse --short=7 "${LIST[0]}")" "$OLD"
  local pair f h
  IFS='|' read -r -a pair <<<"$GN1"
  for f in "${pair[@]}"; do
    h=${f##* }; f=${f% *}
    check "commit 1 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[0]}" "$f"
    check "and that blob is the one planning named" same "$(git show "${LIST[0]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  done
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[0]}" README.md
  SHOW="cat <phase>/doc-hashes-before-commit.txt"
  run "$RUN/doc-hashes" cat "$DOCHASHES"
  check "the hashes taken before the doc commit are planning's two" same "$(awk '$1 ~ /^[0-9a-f]{64}$/ { print $1 }' "$RUN/doc-hashes" | LC_ALL=C sort | tr '\n' ' ')" "271ff59c184b980c65a00184ea3038047c982591b6f0bdd9f157aa611e8e88ee bc62c48a6f8ad5668f5540f055d61771eb9b84c30acbf8b3f408f60736c8658b "
  SHOW="git diff --name-only $BASE HEAD -- crates/emend"
  run "$RUN/core-files" git diff --name-only "$BASE" "$TOP" -- crates/emend
  check "no file of the core (crates/emend) changed; the core's budget is not measured" same "$(bytes_of "$RUN/core-files")" 0
  run "$RUN/lock-diff" git diff "$BASE" "$TOP" -- Cargo.lock Cargo.toml
  check "Cargo.lock and the workspace manifest do not change" same "$(bytes_of "$RUN/lock-diff")" 0
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the tests of G 2 to G 5 by name, both targets; the generator's, calc-survey's and the comparison's"
  local t tgt label
  for tgt in host i686-unknown-linux-musl; do
    label=$tgt
    if [ "$tgt" = host ]; then
      SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p emend-calc --lib"
      run "$RUN/test-calc-$label" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p emend-calc --lib
    else
      SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p emend-calc --lib --target $tgt"
      run "$RUN/test-calc-$label" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p emend-calc --lib --target "$tgt"
    fi
    check "emend-calc's tests on $label exit 0, $CALC_TESTS passed" same "$RC:$(result_count "$RUN/test-calc-$label")" "0:$CALC_TESTS"
    for t in $G_TESTS; do
      check "$t passes on $label" grep -q -x -F "$t" <(passed_names "$RUN/test-calc-$label")
    done
  done
  for tgt in host i686-unknown-linux-musl; do
    if [ "$tgt" = host ]; then
      SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set"
      run "$RUN/test-gen-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set
    else
      SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set --target $tgt"
      run "$RUN/test-gen-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set --target "$tgt"
    fi
    check "the generator's tests on $tgt exit 0, $GEN_COUNT passed" same "$RC:$(result_count "$RUN/test-gen-$tgt")" "0:$GEN_COUNT"
    for t in $GEN_TESTS; do
      check "$t passes on $tgt" grep -q -x -F "$t" <(passed_names "$RUN/test-gen-$tgt")
    done
  done
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p calc-survey"
  run "$RUN/test-survey" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p calc-survey
  check "calc-survey's tests exit 0, $SURVEY_TESTS passed, the cell sink's among them" same "$RC:$(result_count "$RUN/test-survey"):$(passed_names "$RUN/test-survey" | grep -c -x 'cells::tests::a_line_holds_eight_fields_and_no_sheet_name')" "0:$SURVEY_TESTS:1"
  SHOW="python3 -I -B scripts/excel-check-compare-test.py"
  run "$RUN/test-compare" python3 -I -B scripts/excel-check-compare-test.py
  check "the comparison's test exits 0, PASS, $COMPARE_OK ok and no FAIL" same "$RC $(tail -n 1 "$RUN/test-compare") $(grep -c '^ok ' "$RUN/test-compare") $(grep -c '^FAIL ' "$RUN/test-compare")" "0 excel-check-compare-test: PASS $COMPARE_OK 0"
}

gen_run() {
  note "## two generations of round 2's set (G 7)"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p excel-set -p xlsx-diff -p calc-survey"
  run "$RUN/build-tools" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p excel-set -p xlsx-diff -p calc-survey
  check "the tools build" same "$RC" 0
  GEN=$TARGET/release/excel-set
  XD=$TARGET/release/xlsx-diff
  local g
  for g in 1 2; do
    SHOW="<target-root>/release/excel-set m11 <run>/gen-$g"
    run "$RUN/gen-$g.out" "$GEN" m11 "$RUN/gen-$g"
    check "generation $g exits 0 and prints each count as expected (G 7)" same "$RC $(tr '\n' '|' <"$RUN/gen-$g.out")" "0 $GEN_OUT"
    SHOW="(cd <run>/gen-$g && find . -type f | sort | xargs sha256sum) (not printed)"
    quiet "$RUN/gen-$g.sha" bash -c 'cd "$1" && find . -type f | LC_ALL=C sort | xargs sha256sum' _ "$RUN/gen-$g"
  done
  check "the two generations hold the same $N_GEN_FILES files, byte for byte by sha256" eval 'cmp -s "$RUN/gen-1.sha" "$RUN/gen-2.sha" && [ "$(wc -l <"$RUN/gen-1.sha")" = "$N_GEN_FILES" ]'
  SET=$RUN/gen-1
  note "the six text files of the set by sha256:"
  grep -v -E ' \./files/' "$RUN/gen-1.sha" | sed 's/^/#   /'
  check "the manifest's first line names the set (# set m11) and its header follows" same "$(head -n 2 "$SET/manifest.tsv" | tr '\n' '|')" "# set m11|case	file	group	built	sheet	cell	edits|"
  SHOW="tail -n +3 <run>/gen-1/manifest.tsv | cut -f2,3,4,7 | sort -u (not printed)"
  quiet "$RUN/books" bash -c 'tail -n +3 "$1/manifest.tsv" | cut -f2,3,4,7 | LC_ALL=C sort -u' _ "$SET"
  check "the manifest names $N_BOOKS files, each with one group, one built and one edits value" same "$(wc -l <"$RUN/books" | tr -d ' ') $(cut -f1 "$RUN/books" | sort -u | wc -l | tr -d ' ')" "$N_BOOKS $N_BOOKS"
  check "every file the manifest names is in files/input and files/output" eval '( for f in $(cut -f1 "$RUN/books"); do [ -f "$SET/files/input/$f" ] && [ -f "$SET/files/output/$f" ] || exit 1; done )'
  check "and the two directories hold those files alone" same "$(ls "$SET/files/input" | wc -l | tr -d ' ') $(ls "$SET/files/output" | wc -l | tr -d ' ')" "$N_BOOKS $N_BOOKS"
  SHOW="cut -f2 <books> | sort | uniq -c"
  run "$RUN/groups" bash -c 'cut -f2 "$1" | LC_ALL=C sort | uniq -c' _ "$RUN/books"
  check "the groups by file: cycle 3, eye 5, function 2, probe 147, prompt 2, recalc 13, rule 3" same "$(awk '{ print $2, $1 }' "$RUN/groups" | tr '\n' ',')" "cycle 3,eye 5,function 2,probe 147,prompt 2,recalc 13,rule 3,"
  check "the probe files are probe-<case>.xlsx for the 137 cases, and the ten new files" same "$(awk -F '\t' '$2 == "probe"' "$RUN/books" | cut -f1 | grep -c -E '^probe-[A-Za-z0-9]+\.xlsx$')" 147
  check "functions.xlsx no longer holds the four F sheets, nor rules.xlsx the six R sheets (G 7)" same "$(awk -F '\t' 'NR > 2 && ($2 == "functions.xlsx" || $2 == "rules.xlsx") && ($5 == "F06 t-ev" || $5 == "F12 t-aggregate" || $5 == "F14 t-criteria" || $5 == "F18 t-lookup" || $5 == "R14" || $5 == "R16" || $5 == "R17" || $5 == "R28" || $5 == "R37" || $5 == "R86")' "$SET/manifest.tsv" | wc -l | tr -d ' ')" 0
  check "the 1003 cases of round 1 are all in the set, by id (P2's cases.tsv)" same "$(comm -23 <(tail -n +2 "$P2REC/stage-cases.txt" | cut -f1 | LC_ALL=C sort) <(tail -n +2 "$SET/cases.tsv" | cut -f1 | LC_ALL=C sort) | wc -l | tr -d ' ')" 0
  check "each of them keeps its formula" same "$(join -t '	' <(tail -n +2 "$P2REC/stage-cases.txt" | cut -f1,6 | LC_ALL=C sort) <(tail -n +2 "$SET/cases.tsv" | cut -f1,6 | LC_ALL=C sort) | awk -F '\t' '$2 != $3' | wc -l | tr -d ' ')" 0
  SHOW="cut -f1,7 of the cases whose rule sentence changed from P2's cases.tsv"
  run "$RUN/rules-changed" bash -c 'join -t "	" <(tail -n +2 "$1" | cut -f1,7 | LC_ALL=C sort) <(tail -n +2 "$2" | cut -f1,7 | LC_ALL=C sort) | awk -F "\t" "\$2 != \$3 { print \$1 }"' _ "$P2REC/stage-cases.txt" "$SET/cases.tsv"
  check "the rule sentences that changed are R41a, R41b, R71a, R71b, R72a alone (G 3 to G 5)" same "$(tr '\n' ' ' <"$RUN/rules-changed")" "R41a R41b R71a R71b R72a "
  SHOW="tail -n +2 <run>/gen-1/edits.tsv | cut -f4 | sort | uniq -c"
  run "$RUN/edit-kinds" bash -c 'tail -n +2 "$1/edits.tsv" | cut -f4 | LC_ALL=C sort | uniq -c' _ "$SET"
  check "the edits are 18 of kinds n and f, as round 1's" same "$(awk '{ s += $1 } END { print s }' "$RUN/edit-kinds") $(awk '{ print $2 }' "$RUN/edit-kinds" | tr '\n' ' ')" "18 f n "
  check "edits.tsv is P2's, byte for byte" cmp -s "$SET/edits.tsv" "$P2REC/stage-edits.txt"
  SHOW="grep -c -P '\\tnot computed\\t' <run>/gen-1/results-emend.txt"
  run "$RUN/sentinel" grep -c -P '\tnot computed\t' "$SET/results-emend.txt"
  check "no result equals the sentinel (C 2)" same "$(cat "$RUN/sentinel")" 0
  check "the results hold one post line per case ($N_CASES)" same "$(grep -c -P '\tpost\t' "$SET/results-emend.txt")" "$N_CASES"
  SHOW="tail -n +2 <run>/gen-1/results-emend.txt | cut -f5,8 | sort | uniq -c"
  run "$RUN/classes" bash -c 'tail -n +2 "$1/results-emend.txt" | cut -f5,8 | LC_ALL=C sort | uniq -c' _ "$SET"
  SHOW="grep -P '^(R41|R66|R67|R71|R72)[a-z]\\t' <run>/gen-1/results-emend.txt (the generated set is fictional)"
  run "$RUN/new-rows" grep -P '^(R41|R66|R67|R71|R72)[a-z]\t' "$SET/results-emend.txt"
  check "R41a and R41b give #VALUE! and R41c is #VALUE! as before (G 3)" same "$(grep -P '^R41[abc]\t' "$SET/results-emend.txt" | cut -f6,7 | tr '\n' '|')" "e	#VALUE!|e	#VALUE!|e	#VALUE!|"
  check "R71a and R71b give #NAME? (G 4)" same "$(grep -P '^R71[ab]\t' "$SET/results-emend.txt" | cut -f6,7 | tr '\n' '|')" "e	#NAME?|e	#NAME?|"
  check "R72a is refused as name_area, never 4 (G 5)" same "$(grep -P '^R72a\t' "$SET/results-emend.txt" | cut -f6,8)" "-	refused:name_area"
  check "R72b (whole reference, F2) is 2 and R72c (F5) #VALUE! (G 5)" same "$(grep -P '^R72[bc]\t' "$SET/results-emend.txt" | cut -f6,7 | tr '\n' '|')" "n	2.0|e	#VALUE!|"
  SHOW="grep -P '^R84p001\\t' <run>/gen-1/results-emend.txt"
  run "$RUN/pmt-row" grep -P '^R84p001\t' "$SET/results-emend.txt"
  check "R84's PMT cell gives Excel's two doubles of round 1, pre and post (G 2)" same "$(cut -f5,7 "$RUN/pmt-row" | tr '\n' '|')" "pre	753.7704587978058|post	753.8006096161577|"
  SHOW="grep -c '____\$' <run>/gen-1/checklist.txt"
  run "$RUN/checklist-lines" grep -c '____$' "$SET/checklist.txt"
  check "the checklist holds 13 lines to fill, as round 1's" same "$(cat "$RUN/checklist-lines")" 13
  check "carried.tsv: 371 cases, all carried" same "$(awk -F '\t' 'NR > 1 && $6 ~ /^carried /' "$SET/carried.tsv" | wc -l | tr -d ' ') $(awk -F '\t' 'NR > 1 && $6 !~ /^carried /' "$SET/carried.tsv" | wc -l | tr -d ' ')" "371 0"
  check "manifest.tsv and edits.tsv hold no quote character (D 4)" same "$(cat "$SET/manifest.tsv" "$SET/edits.tsv" | grep -c '"')" 0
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
  SHOW="the entries that differ, over the $N_BOOKS files, by count"
  run "$RUN/touched-all" bash -c 'for f in "$@"; do awk -F "\t" "\$1 == \"entry\" && \$3 != \"identical\" { print \$3 \":\" \$2 }" "$f"; done | sed -E "s/sheet[0-9]+/sheetN/" | LC_ALL=C sort | uniq -c' _ "$RUN"/diff-*.xlsx
  printf 'entry\txl/worksheets/sheet1.xml\tchanged\nentry\txl/styles.xml\tchanged\nentry\txl/calcChain.xml\tdropped\n' >"$RUN/ctl-touched"
  accept "the reading refuses a planted change to the styles part and passes a sheet and the chain" same "$(touched "$RUN/ctl-touched" | grep -c -v -E "$ALLOWED_RE")" 1
}

LO_N=0
lo_copy() {
  local label=$1 indir=$2 base=$3 copy=$4 rc name other written
  LO_N=$((LO_N + 1))
  name=emend-lo-m11p6p3a-$$-$LO_N
  timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id \
    -v "$indir":/in:ro -v "$RUN/lo/copies":/out "$LO_IMAGE_ID" \
    "macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")" \
    </dev/null >"$RUN/lo/lo-$LO_N.out" 2>"$RUN/lo/lo-$LO_N.err" 3>&-
  rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -ge 128 ]; then
    podman rm -f --time 0 "$name" </dev/null >"$RUN/lo/lo-$LO_N.rm" 2>&1 3>&-
  fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$RUN/lo/lo-$LO_N.err" | grep -c .)
  if [ -s "$RUN/lo/copies/$copy" ]; then written=yes; else written=no; fi
  LO_LINE="lo: $label: exit $rc; copy written: $written; stderr lines other than the javaldx line: $other"
  LO_OK=0
  if [ "$rc" = 0 ] && [ "$written" = yes ] && [ "$other" = 0 ]; then LO_OK=1; fi
}

lo_run() {
  note "## LibreOffice: every input and output opened and copied by the pinned image, no network"
  note "plan: rootless podman, no elevation; the image by its id $LO_IMAGE_ID, digest $LO_DIGEST"
  SHOW="podman image inspect --format '{{.Id}}|{{.Digest}}' $LO_IMAGE_ID"
  run "$RUN/lo-image" podman image inspect --format '{{.Id}}|{{.Digest}}' "$LO_IMAGE_ID"
  check "the pinned image is present with its digest" same "$(cat "$RUN/lo-image")" "$LO_IMAGE_ID|$LO_DIGEST"
  mkdir -p "$RUN/lo/copies"
  local f stem side okc=0 notc=0 group
  note "\$ podman run --rm --network=none --userns=keep-id -v <dir>:/in:ro -v <run>/lo/copies:/out <image> macro:///Standard.Corpus.Convert(...), for each input and output; a line is printed for a file not opened"
  for f in $(cut -f1 "$RUN/books"); do
    stem=${f%.xlsx}
    group=$(awk -F '\t' -v f="$f" '$1 == f { print $2; exit }' "$RUN/books")
    for side in input output; do
      lo_copy "$side $f" "$SET/files/$side" "$f" "$stem-$side.xlsx"
      if [ "$LO_OK" = 1 ]; then
        okc=$((okc + 1))
      else
        notc=$((notc + 1))
        note "$LO_LINE"
        if [ "$group" = eye ]; then
          note "info: LibreOffice did not open $side $f, a file Excel would not write (A 3): recorded, no finding"
        else
          finding "LibreOffice did not open $side $f"
        fi
      fi
    done
  done
  note "LibreOffice opened and copied $okc of $((N_BOOKS * 2)) files; not $notc"
  check "LibreOffice ran once per file, $((N_BOOKS * 2)) times" same "$LO_N" "$((N_BOOKS * 2))"
  mkdir -p "$RUN/ctl-lo"
  printf 'not a workbook\n' >"$RUN/ctl-lo/bad.xlsx"
  lo_copy "control: a planted file that is not a workbook" "$RUN/ctl-lo" bad.xlsx bad-copy.xlsx
  note "$LO_LINE"
  accept "LibreOffice's open does not pass a planted file that is not a workbook" same "$LO_OK" 0
}

compare_run() {
  note "## the comparison's eighteen controls over the generated results (C 8, G 8)"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11-controls <run>/gen-1/results-emend.txt --manifest ... --cases ... --edits ..."
  run "$RUN/controls" python3 -I -B scripts/excel-check-compare.py set11-controls "$SET/results-emend.txt" --manifest "$SET/manifest.tsv" --cases "$SET/cases.tsv" --edits "$SET/edits.tsv"
  check "set11-controls exits 0 with eighteen controls, each yes" same "$RC $(grep -c -E '^control ([1-9]|1[0-8]) .*: yes$' "$RUN/controls") $(grep -c ': no$' "$RUN/controls")" "0 18 0"
  SHOW="python3 -I -B - <run>/gen-1/results-emend.txt <run>/identity.txt (a copy of emend's results as Excel's, refused cells given 0)"
  run "$RUN/identity-make" python3 -I -B -c '
import sys
src, out = sys.argv[1], sys.argv[2]
lines = open(src, encoding="ascii").read().split("\n")
w = ["case\tfile\tsheet\tcell\tphase\tkind\tvalue\tformula\tformula2\thasarray\thasspill\tmessage"]
for l in lines[1:]:
    if not l:
        continue
    f = l.split("\t")
    kind, value = (f[5], f[6]) if f[5] != "-" else ("n", "0")
    w.append("\t".join(f[:5] + [kind, value, "", "", "False", "False", ""]))
open(out, "x", encoding="ascii").write("\n".join(w) + "\n")
print("identity lines %d" % (len(w) - 1))
' "$SET/results-emend.txt" "$RUN/identity.txt"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <run>/gen-1/results-emend.txt <run>/identity.txt --manifest ... --cases ... --edits ... --out <run>/identity-compare.tsv"
  run "$RUN/identity" python3 -I -B scripts/excel-check-compare.py set11 "$SET/results-emend.txt" "$RUN/identity.txt" --manifest "$SET/manifest.tsv" --cases "$SET/cases.tsv" --edits "$SET/edits.tsv" --out "$RUN/identity-compare.tsv"
  check "emend's results against themselves: exit 0, gate 0" eval '[ "$RC" = 0 ] && grep -q -E "; gate 0$" "$RUN/identity"'
  note "## round 1's returned files classed again by the new comparison: information (G 8)"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 $P2REC/stage-results-emend.txt $P3REC/results-excel11.txt --manifest $P2REC/stage-manifest.txt --cases $P2REC/stage-cases.txt --edits $P2REC/stage-edits.txt --read11 $P3REC/results-read11.txt --out <run>/round1-again.tsv"
  run "$RUN/round1-again" python3 -I -B scripts/excel-check-compare.py set11 "$P2REC/stage-results-emend.txt" "$P3REC/results-excel11.txt" --manifest "$P2REC/stage-manifest.txt" --cases "$P2REC/stage-cases.txt" --edits "$P2REC/stage-edits.txt" --read11 "$P3REC/results-read11.txt" --out "$RUN/round1-again.tsv"
  check "it ran" same "$RC" 0
  check "round 1 again: R82a and R83a pre are created, missing and not_calculated are 0 (G 8, item d 1 and 2)" same "$(grep '^excel11 ' "$RUN/round1-again" | grep -o -E 'missing [0-9]+|not_calculated [0-9]+|created [0-9]+' | tr '\n' ',')|$(awk -F '\t' '$1 == "excel11" && $8 == "created" { print $2 "/" $7 }' "$RUN/round1-again.tsv" | LC_ALL=C sort | tr '\n' ' ')" "missing 0,not_calculated 0,created 2,|R82a/pre R83a/pre "
  check "round 1 again: R79c, R79d, R79d2 are refused (G 8, item d 2)" same "$(awk -F '\t' '$1 == "excel11" && ($2 == "R79c" || $2 == "R79d" || $2 == "R79d2") { print $2 "/" $8 }' "$RUN/round1-again.tsv" | tr '\n' ' ')" "R79c/refused R79d/refused R79d2/refused "
}

opener_run() {
  note "## the opener's repair retry, by its text (G 8, the design note's item c)"
  git show "$TOP:scripts/excel-check-open.ps1" >"$RUN/opener.ps1"
  SHOW="grep -n -E 'CorruptLoad|DisplayAlerts|repaired; first|; repair: ' <the opener at HEAD>"
  run "$RUN/opener-lines" grep -n -E 'CorruptLoad|DisplayAlerts|repaired; first|; repair: ' "$RUN/opener.ps1"
  check "the retry calls Workbooks.Open with fifteen arguments, CorruptLoad 1 the fifteenth" grep -q -F '$wb = $excel.Workbooks.Open($file, 0, $true, $none, $none, $none, $none, $none, $none, $none, $none, $none, $none, $none, 1)' "$RUN/opener.ps1"
  check "eleven Missing arguments stand between ReadOnly and CorruptLoad" same "$(grep -F 'Workbooks.Open($file, 0, $true, $none' "$RUN/opener.ps1" | grep -o -F '$none' | wc -l | tr -d ' ')" 11
  check "the retry sets DisplayAlerts off and back" eval 'grep -q -F "\$alerts = \$excel.DisplayAlerts" "$RUN/opener.ps1" && grep -q -F "\$excel.DisplayAlerts = \$alerts" "$RUN/opener.ps1"'
  check "a repaired file's lines carry 'repaired; first: ', and a failed retry's both messages" eval 'grep -q -F "\$repaired = \"repaired; first: \" + \$opened" "$RUN/opener.ps1" && grep -q -F "\$opened = \$opened + \"; repair: \"" "$RUN/opener.ps1"'
  SHOW="git diff $BASE HEAD -- scripts/excel-check-open.ps1 | grep -E '^-[^-]'"
  run "$RUN/opener-removed" bash -c 'git diff "$1" "$2" -- scripts/excel-check-open.ps1 | grep -E "^-[^-]"' _ "$BASE" "$TOP"
  check "the opener's change removes three lines alone, each replaced" same "$(wc -l <"$RUN/opener-removed" | tr -d ' ')" 3
  check "the opener holds no non-ASCII byte" same "$(nonascii_bytes "$RUN/opener.ps1")" 0
  SHOW="sha256sum <the opener at HEAD>"
  run "$RUN/opener-sha" bash -c 'sha256sum < "$1" | cut -d" " -f1' _ "$RUN/opener.ps1"
  note "info: the opener's parse check is made once, on this text, on the Windows host, after planning's word on the dry run (G 8 and G 11); it is not run here"
}

corpus_run() {
  note "## the corpus measure (G 10): part 5's --compare and --whole before P3a's code and at HEAD, joined cell by cell"
  local old=$RUN/old cor=$RUN/corpus side mode
  mkdir -p "$old" "$cor"
  SHOW="git archive $OLD | tar -x -C <run>/old"
  run "$RUN/old-archive" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$OLD" "$old"
  check "the tree at $OLD is written" same "$RC" 0
  SHOW="git diff $SINK_FIRST^ HEAD -- tools/calc-survey > <run>/sink.patch; git diff --stat"
  run "$RUN/sink-stat" bash -c 'git diff "$1^" "$2" -- tools/calc-survey > "$3"; git diff --stat "$1^" "$2" -- tools/calc-survey' _ "$SINK_FIRST" "$TOP" "$RUN/sink.patch"
  check "the patch is the cell sink alone: cells.rs, main.rs, one count in compare.rs and whole.rs" same "$(git diff --name-only "$SINK_FIRST^" "$TOP" -- tools/calc-survey | tr '\n' ' ')" "tools/calc-survey/src/cells.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/whole.rs tools/calc-survey/src/main.rs "
  check "and adds lines alone" same "$(grep -c -E '^-[^-]' "$RUN/sink.patch")" 0
  SHOW="(cd <run>/old && git apply <run>/sink.patch)"
  run "$RUN/sink-apply" bash -c 'cd "$1" && git apply "$2"' _ "$old" "$RUN/sink.patch"
  check "the patch applies to the tree at $OLD" same "$RC" 0
  SHOW="diff -r <run>/old/crates <(git archive $OLD crates) (by git: the old tree's crates are $OLD's)"
  run "$RUN/old-crates" bash -c 'cd "$1" && git -C "$2" ls-tree -r --name-only "$3" -- crates | while read -r f; do cmp -s "$f" <(git -C "$2" show "$3:$f") || echo "differs: $f"; done' _ "$old" "$REPO" "$OLD"
  check "the old tree's crates are $OLD's, byte for byte" same "$(bytes_of "$RUN/old-crates")" 0
  SHOW="(cd <run>/old && CARGO_TARGET_DIR=<run>/target-old cargo build --locked --release -p calc-survey)"
  run "$RUN/build-old" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --locked --release -p calc-survey' _ "$old" "$RUN/target-old"
  check "calc-survey builds at the old tree" same "$RC" 0
  for side in old new; do
    local bin=$TARGET/release/calc-survey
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
  check "the old --compare is part 5's record (P4b's compare.txt), byte for byte" cmp -s "$cor/old-compare.out" "$P5REC/compare.txt"
  check "the old --whole is part 5's record (P4b's whole.txt), byte for byte" cmp -s "$cor/old-whole.out" "$P5REC/whole.txt"
  note "the lines of --compare and --whole that differ between old and new, by count: compare $(diff "$cor/old-compare.out" "$cor/new-compare.out" | grep -c '^[<>]'), whole $(diff "$cor/old-whole.out" "$cor/new-whole.out" | grep -c '^[<>]')"
  check "each run's cell lines are its read cells (compare: formulas_read; whole: whole_cells)" eval '
    for s in old new; do
      [ "$(wc -l <"$cor/$s-compare.cells" | tr -d " ")" = "$(awk -F "\t" "\$1 == \"total\" && \$2 ~ /^((first|second|third)\.)?compare\.read$/ { a += \$3 } END { print a + 0 }" "$cor/$s-compare.out")" ] || exit 1
      [ "$(wc -l <"$cor/$s-whole.cells" | tr -d " ")" = "$(awk -F "\t" "\$1 == \"summary\" && \$2 == \"whole_cells\" { print \$3 }" "$cor/$s-whole.out")" ] || exit 1
    done'
  cat "$cor/old-compare.cells" "$cor/old-whole.cells" >"$cor/old.cells"
  cat "$cor/new-compare.cells" "$cor/new-whole.cells" >"$cor/new.cells"
  SHOW="python3 -I -B <phase>/scripts/transitions.py <run>/corpus/old.cells <run>/corpus/new.cells <run>/corpus/keys"
  run "$RUN/transitions" python3 -I -B "$TRANS" "$cor/old.cells" "$cor/new.cells" "$cor/keys"
  check "the join ran" same "$RC" 0
  check "every cell is on both sides, for each mode (old alone 0, new alone 0)" same "$(grep -c -E 'cells: .*old alone 0, new alone 0$' "$RUN/transitions")" 2
  SHOW="python3 -I -B <phase>/scripts/merged-cells.py <corpus> <run>/corpus/keys"
  run "$RUN/merged" python3 -I -B "$MERGED" "$CORPUS" "$cor/keys"
  check "merged-cells.py ran" same "$RC" 0
  local a2d m
  a2d=$(sed -n -E 's/^(compare|whole) agreed and now differ: ([0-9]+)$/\2/p' "$RUN/transitions" | awk '{ s += $1 } END { print s + 0 }')
  m=$(sed -n -E 's/^keys [0-9]+; formula read [0-9]+; not read [0-9]+; exactly a merged range ([0-9]+)$/\1/p' "$RUN/merged")
  note "cells that agreed and now differ, both modes: $a2d; of them exactly a merged range: ${m:-none}"
  if [ "$a2d" != "${m:-x}" ]; then
    finding "$((a2d - ${m:-0})) cell(s) agreed before P3a's code and differ now, beyond the merged ranges of G 3 (by mode, workbook and function above)"
  fi
  if [ "$(sed -n -E 's/^whole agreed and now differ: ([0-9]+)$/\1/p' "$RUN/transitions")" != 3 ]; then
    finding "the whole-workbook measure's cells that agreed and now differ are not the three of G 3"
  fi
  note "info: the files of corpus positions (<run>/corpus) stay in <run> and are not part of any record"
}

stage_run() {
  note "## the stage and its zip"
  local date
  date=$(date -u +%Y-%m-%d)
  STAGE=$STAGE_ROOT/excel-check-m11-$date
  ZIP=$STAGE.zip
  note "the stage: <stage-root>/excel-check-m11-$date, the zip beside it"
  if [ -e "$STAGE" ] || [ -e "$ZIP" ]; then
    bad "the stage and the zip are not there before this run"
    return
  fi
  ok "the stage and the zip are not there before this run"
  SHOW="mkdir -m 700 <stage>; (umask 077; cp -r <run>/gen-1/. <stage>/; git show HEAD:<the opener and the comparison> > <stage>/<each>)"
  run "$RUN/stage" bash -c 'set -e; mkdir -m 700 "$1"; umask 077; cp -r "$2/." "$1/"; for s in excel-check-open.ps1 excel-check-compare.py; do git show "$3:scripts/$s" > "$1/$s"; done' _ "$STAGE" "$SET" "$TOP"
  check "the stage was written" same "$RC" 0
  quiet "$RUN/stage-files" bash -c 'cd "$1" && find . -type f | sed "s#^\./##" | LC_ALL=C sort' _ "$STAGE"
  check "the stage holds the set's $N_GEN_FILES files and the two scripts" same "$(wc -l <"$RUN/stage-files" | tr -d ' ')" "$((N_GEN_FILES + 2))"
  check "every staged file is mode 600 and every staged directory 700" eval '[ "$(find "$STAGE" -type f ! -perm 600 | wc -l)" = 0 ] && [ "$(find "$STAGE" -type d ! -perm 700 | wc -l)" = 0 ]'
  SHOW="(cd <stage> && find . -type f ! -name excel-check-open.ps1 ! -name excel-check-compare.py | sort | xargs sha256sum)"
  quiet "$RUN/stage.sha" bash -c 'cd "$1" && find . -type f ! -name excel-check-open.ps1 ! -name excel-check-compare.py | LC_ALL=C sort | xargs sha256sum' _ "$STAGE"
  check "every staged file of the set is generation 1's, byte for byte" cmp -s "$RUN/stage.sha" "$RUN/gen-1.sha"
  local s
  for s in excel-check-open.ps1 excel-check-compare.py; do
    check "the staged $s is the repository's at HEAD" same "$(sha256sum <"$STAGE/$s" | cut -d' ' -f1)" "$(git show "$TOP:scripts/$s" | sha256sum | cut -d' ' -f1)"
  done
  SHOW="find <corpus> -maxdepth 1 -type f -exec sha256sum {} + | cut -c1-64 | sort > <run>/corpus.sha (sha256 alone)"
  run "$RUN/corpus-sha.rc" bash -c 'find "$1" -maxdepth 1 -type f -exec sha256sum {} + | cut -c1-64 | LC_ALL=C sort > "$2/corpus.sha"; wc -l < "$2/corpus.sha"' _ "$CORPUS" "$RUN"
  check "the corpus's 39 workbooks were hashed" same "$(tr -d ' ' <"$RUN/corpus-sha.rc")" 39
  cut -c1-64 "$RUN/stage.sha" | LC_ALL=C sort >"$RUN/stage-hashes"
  check "no staged file has the sha256 of a corpus workbook" same "$(comm -12 "$RUN/stage-hashes" "$RUN/corpus.sha" | wc -l | tr -d ' ')" 0
  accept "the same comparison finds a planted shared hash" same "$(comm -12 <(head -n 1 "$RUN/corpus.sha") "$RUN/corpus.sha" | wc -l | tr -d ' ')" 1
  SHOW="python3 zipfile, stored (ZIP_STORED), every staged file under the folder name excel-check-m11-$date/, written to <stage>.zip (umask 077)"
  run "$RUN/zip" bash -c 'umask 077; python3 -I -B - "$1" "$2" <<'"'"'PY'"'"'
import os, sys, zipfile
stage, out = sys.argv[1], sys.argv[2]
top = os.path.basename(stage)
with zipfile.ZipFile(out, "x", zipfile.ZIP_STORED) as z:
    for folder, dirs, files in os.walk(stage):
        dirs.sort()
        for name in sorted(files):
            path = os.path.join(folder, name)
            z.write(path, top + "/" + os.path.relpath(path, stage))
PY' _ "$STAGE" "$ZIP"
  check "the zip was written" same "$RC" 0
  SHOW="python3 -I -B -c '<read the zip back: entries, entries whose bytes are the staged file, stored, testzip>' <stage> <stage>.zip"
  run "$RUN/zipcheck" python3 -I -B -c '
import hashlib, os, sys, zipfile
stage, out = sys.argv[1], sys.argv[2]
top = os.path.basename(stage)
z = zipfile.ZipFile(out)
infos = z.infolist()
same = sum(1 for i in infos if i.filename.startswith(top + "/") and os.path.isfile(os.path.join(stage, i.filename[len(top) + 1:]))
           and hashlib.sha256(z.read(i.filename)).digest() == hashlib.sha256(open(os.path.join(stage, i.filename[len(top) + 1:]), "rb").read()).digest())
stored = sum(1 for i in infos if i.compress_type == zipfile.ZIP_STORED)
print("entries %d; entries whose bytes are the staged file%ss: %d; stored: %d; testzip: %s" % (len(infos), chr(39), same, stored, z.testzip() or "ok"))
' "$STAGE" "$ZIP"
  local n=$((N_GEN_FILES + 2))
  check "the zip holds every staged file once, byte for byte, every entry stored, and tests clean" same "$(cat "$RUN/zipcheck")" "entries $n; entries whose bytes are the staged file's: $n; stored: $n; testzip: ok"
  check "the zip is mode 600" same "$(stat -c %a "$ZIP")" 600
  note "the zip (never committed): <stage-root>/excel-check-m11-$date.zip, $(stat -c %s "$ZIP") bytes, sha256 $(sha256sum <"$ZIP" | cut -d' ' -f1)"
}

scans() {
  note "## the text scans, the privacy scan over $BASE..HEAD, the tree at the end"
  local f
  note "the files the code commits wrote, planning's two documents left out (they are pinned by rule GN above):"
  for f in $(git diff --name-only "${LIST[1]}^" "$TOP" | grep -v -E '\.xlsx$'); do
    git show "$TOP:$f" >"$RUN/scan-file"
    check "$f: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$RUN/scan-file")" = 0 ] && ! grep -q -F "$EMDASH" "$RUN/scan-file" && ! grep -q -F "/home/" "$RUN/scan-file" && ! grep -q -E "$EMAIL_RE" "$RUN/scan-file"'
  done
  for f in manifest.tsv edits.tsv cases.tsv results-emend.txt checklist.txt carried.tsv; do
    check "the stage's $f: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$STAGE/$f")" = 0 ] && ! grep -q -F "$EMDASH" "$STAGE/$f" && ! grep -q -F "/home/" "$STAGE/$f" && ! grep -q -E "$EMAIL_RE" "$STAGE/$f"'
  done
  for f in "$SELF" "$TRANS" "$MERGED"; do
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
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=target --exclude-dir=target-old --exclude-dir=old --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo --exclude-dir=corpus"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=target --exclude-dir=target-old --exclude-dir=old --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo --exclude-dir=corpus
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
}

main() {
  header
  commits || return 1
  gate_run
  tests_run
  gen_run
  entries_run
  lo_run
  compare_run
  opener_run
  corpus_run
  stage_run
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TARGET#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$STAGE_ROOT#<stage-root>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
