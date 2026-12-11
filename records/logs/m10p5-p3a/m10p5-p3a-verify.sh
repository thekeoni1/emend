#!/usr/bin/env bash
# Milestone 10 part 5 P3a (specs/0058-excel-check-and-release-0-2-0.md,
# planning's rulings H and I; ruling E 3), the logged verification of the
# two fixes and the set's additions, on P2's lines
# (records/logs/m10p5-p2/m10p5-p2-verify.sh). It pushes nothing and changes
# nothing in the repository: it reads <repo> and the corpus, writes under
# <run>, and writes the stage and its zip under the stage root it is given.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m10p5-p3a-verify.sh gate <head> <corpus> <stage root>
#
# <corpus> is the directory that directly holds the 39 corpus workbooks; the
# script counts them before anything else is built and stops at any other
# count.
#
# It covers ruling H 6: the free space first (ruling E 3, stop under 40 GiB);
# the six commits on a8b8ddb and what each holds (the two doc commits by
# rule GN), each message; the gate (host and i686); the crate's tests with
# every feature on both targets, the new tests by name; the generator's and
# the comparison's tests; two generations, byte-identical; every output
# against its input entry by entry; case 2's output's formulas, names, rule
# and series printed beside Excel's own delete (ruling H 2; the set is
# fictional); every output opened in LibreOffice headless; the stage and its
# zip; the format probe (the budget shown unmoved) and the refs and autofit
# costs beside the recorded ones; the removal over the corpus, counts alone,
# and LibreOffice opening its outputs, counted; the text scans; the privacy
# scan over a8b8ddb..HEAD; the tree clean at the start and the end; no NUL
# warning; and last, after the summary's figures, the run's target removed
# (ruling E 3).
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script. The roots <run>, <phase>, <repo>, <corpus>, <stage-root>,
# <target-root> and <home> stand in for the paths. Corpus results are
# counts alone: no id, name or text of a corpus workbook is printed.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m10p5-p3a-verify.sh gate <head> <corpus> <stage root>"
[ "$#" -eq 4 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
STAGE_ROOT=$(readlink -f "$4")
[ -d "$STAGE_ROOT" ] || { echo "the stage root is not a directory" >&2; exit 2; }
[ -d "$CORPUS" ] || { echo "the corpus is not a directory" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p5-p3a
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$RUN/target"
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE=a8b8ddb
readonly I686=i686-unknown-linux-musl
readonly CEILING=458752
readonly WANT_WORKBOOKS=39
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly LO_IMAGE_PIN=localhost/emend-lo:25.2.3-2-deb13u6
readonly SUBJECTS=(
  "M10 part 5 P3a: commit planning docs (0058 rulings G and H; ROADMAP)"
  "M10 part 5 P3a: commit planning docs (0058 ruling I)"
  "M10 part 5 P3a: a sheet removal writes Excel's own forms (0058 rulings H 3, I)"
  "M10 part 5 P3a: autofit's General rule fixed to Excel's (0058 rulings H 4, I 3)"
  "M10 part 5 P3a: the Excel set's additions (0058 rulings H 5, I 4)"
  "M10 part 5 P3a: case 2 asks two references joined by the range operator"
)
readonly WANT_COUNT=6
readonly FILES=(
  "ROADMAP.md specs/0058-excel-check-and-release-0-2-0.md "
  "specs/0058-excel-check-and-release-0-2-0.md "
  "crates/emend/src/package.rs crates/emend/src/package/repair.rs crates/emend/src/package/tests/repair/sheets.rs crates/emend/src/refs/repair.rs crates/emend/src/refs/repair/tests.rs tools/ref-survey/src/lo_sheets.rs tools/ref-survey/src/sheet_runs.rs "
  "crates/emend/src/autofit/format.rs "
  "tools/excel-set/src/main.rs tools/excel-set/src/tests.rs "
  "crates/emend/src/refs/repair/tests.rs tools/excel-set/src/main.rs tools/excel-set/src/tests.rs "
)
readonly GN1="ROADMAP.md a3f0fdf9ea90d056aab037249b83bcdc84a3156da6cc740da974705e704e36f5|specs/0058-excel-check-and-release-0-2-0.md 85e1ca85f8c77dc36725521ff65a249d9f39042d75c3b02ab2d62136f83c9830"
readonly GN2="specs/0058-excel-check-and-release-0-2-0.md 4ab36882b64a91c867702654c4b66f08b71b5ee7f8f128f28b3d9af7bf1ddf82"
readonly GEN_TESTS="tests::each_substitution_changes_its_text_and_nothing_else tests::the_three_substituted_inputs_hold_their_substitution tests::two_generations_are_byte_identical tests::the_manifest_names_the_set tests::the_outputs_hold_their_edit tests::the_removal_output_holds_excels_forms"
readonly NEW_TESTS="refs::repair::tests::a_removal_writes_ref_whole_in_the_spans_place refs::repair::tests::a_removal_moves_a_sheet_range_end_or_writes_ref_whole refs::repair::tests::a_removed_span_reads_back_with_no_qualifier_naming_the_sheet refs::repair::tests::the_counting_siblings_count_every_sheet_range_reference package::tests::repair::sheets::a_removal_writes_excels_forms_and_sets_the_recalculation package::tests::repair::sheets::a_removal_is_counted package::tests::repair::sheets::a_removal_rewrites_a_charts_series_formulas_and_leaves_its_caches package::tests::repair::sheets::a_removal_counts_a_chart_whose_series_formula_cannot_be_read autofit::format::tests::general_writes_at_most_eleven_characters_and_the_shortest_text autofit::format::tests::general_gives_what_excel_showed_in_the_first_check autofit::format::tests::general_gives_the_predictions_for_the_second_checks_probes autofit::format::tests::general_counts_the_integer_digits_before_rounding"
# Each output's entries that differ from its input, as "<state>:<entry>"
# sorted and space-separated: what its edit requires and nothing else. Case
# 2 now rewrites its chart (ruling H 3).
readonly TOUCHED=(
  "c01a-rename-quoted-new|changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c01b-rename-bare-new|changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c01c-rename-quoted-old|changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c02-remove|changed:[Content_Types].xml changed:xl/_rels/workbook.xml.rels changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml dropped:xl/worksheets/sheet3.xml"
  "c03a-insert-rows|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c03b-delete-rows|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c03c-insert-columns|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c03d-delete-columns|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c04-rules-first-cell-deleted|changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c05-08-calibri-11-fitted|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml changed:xl/worksheets/sheet3.xml changed:xl/worksheets/sheet4.xml"
  "c05-08-arial-10-fitted|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml changed:xl/worksheets/sheet3.xml changed:xl/worksheets/sheet4.xml"
  "c05-08-aptos-narrow-11-fitted|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml changed:xl/worksheets/sheet3.xml changed:xl/worksheets/sheet4.xml"
  "c09-history-unedited|"
)
# The stage's files, sorted, relative to the stage.
readonly STAGED="checklist.txt excel-check-open.ps1 files/input/c01-rename.xlsx files/input/c02-remove.xlsx files/input/c03-shift.xlsx files/input/c04-rules.xlsx files/input/c05-08-aptos-narrow-11.xlsx files/input/c05-08-arial-10.xlsx files/input/c05-08-calibri-11.xlsx files/input/c09-history.xlsx files/output/c01a-rename-quoted-new.xlsx files/output/c01b-rename-bare-new.xlsx files/output/c01c-rename-quoted-old.xlsx files/output/c02-remove.xlsx files/output/c03a-insert-rows.xlsx files/output/c03b-delete-rows.xlsx files/output/c03c-insert-columns.xlsx files/output/c03d-delete-columns.xlsx files/output/c04-rules-first-cell-deleted.xlsx files/output/c05-08-aptos-narrow-11-fitted.xlsx files/output/c05-08-arial-10-fitted.xlsx files/output/c05-08-calibri-11-fitted.xlsx files/output/c09-history-unedited.xlsx manifest.tsv "
readonly N_STAGED=24
# The figures recorded before this phase (records/size-m10p5-2026-12-11-ee37a68.md,
# records/size-m10p3-2026-12-10-2e1090a.md, records/size-m10p4-2026-12-10-aefd5db.md).
readonly REC_FORMAT=989576
readonly REC_REFS=55612
readonly REC_AUTOFIT=103276
readonly REC_READAUTOFIT=53220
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
# quiet_run: as run, the output kept in its file and not printed (a corpus
# run's output holds workbook ids).
quiet_run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*} > <its file, not printed>"
  "$@" >"$f" 2>&1
  RC=$?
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
executed() { awk '/^test result: / { for (i = 1; i < NF; i++) if ($(i + 1) ~ /^(passed|failed);$/) n += $i } END { print n + 0 }' "$1"; }
failed_count() { awk '/^test result: / { for (i = 1; i < NF; i++) if ($(i + 1) == "failed;") n += $i } END { print n + 0 }' "$1"; }
# touched <xlsx-diff output>: its entries other than identical, sorted.
touched() { awk -F '\t' '$1 == "entry" && $3 != "identical" { print $3 ":" $2 }' "$1" | sort | tr '\n' ' ' | sed 's/ $//'; }
get() { awk -F '\t' -v k="$2.$3" '$1 == "total" && $2 == k { print $3 }' "$1"; }
sum_line() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3 }' "$1"; }
# rm_ok <removal output>: no text lost, none naming the removed sheet, read
# in = read in both, tried = written + refused at the call + at the write,
# written > 0, none unreadable, every workbook read.
rm_ok() {
  local l q i b t w c x u n
  l=$(get "$1" rm texts_lost); q=$(get "$1" rm qualifiers_naming_removed); i=$(get "$1" rm texts_read_input); b=$(get "$1" rm texts_read_both)
  t=$(get "$1" rm sheets_tried); w=$(get "$1" rm removals_written); c=$(get "$1" rm refused_at_call); x=$(get "$1" rm refused_at_write)
  u=$(get "$1" rm workbook_unreadable); n=$(sum_line "$1" workbooks)
  digits "$l" && digits "$q" && digits "$i" && digits "$b" && digits "$t" && digits "$w" && digits "$c" && digits "$x" && digits "$u" && digits "$n" &&
    [ "$l" -eq 0 ] && [ "$q" -eq 0 ] && [ "$i" -eq "$b" ] && [ "$w" -gt 0 ] && [ "$t" -eq $((w + c + x)) ] && [ "$u" -eq 0 ] && [ "$n" -eq "$WANT_WORKBOOKS" ]
}

header() {
  note "M10 part 5 P3a, gate log (specs/0058-excel-check-and-release-0-2-0.md, rulings H 6 and I; ruling E 3)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p5-p3a"
  note "root: <target-root> stands for <run>/target"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names, the one that directly holds its workbooks"
  note "root: <stage-root> stands for the directory the stage and its zip are written in"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m10p5-p3a-verify.sh gate $HEAD_ARG <corpus> <stage-root>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "## the environment, the free space, the corpus count"
  SHOW="df -B1 --output=avail <phase>"
  run "$RUN/free" df -B1 --output=avail "$PHASE"
  FREE=$(tail -n 1 "$RUN/free" | tr -d ' ')
  digits "$FREE" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $FREE bytes ($((FREE / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  if [ "$FREE" -lt "$MIN_FREE" ]; then
    bad "at least 40 GiB free before building (ruling E 3)"
    return 1
  fi
  ok "at least 40 GiB free before building (ruling E 3)"
  SHOW="find <corpus> -maxdepth 1 -type f | wc -l"
  run "$RUN/corpus-count" bash -c 'find "$1" -maxdepth 1 -type f | wc -l' _ "$CORPUS"
  if same "$(tr -d ' ' <"$RUN/corpus-count")" "$WANT_WORKBOOKS"; then
    ok "the corpus argument directly holds the $WANT_WORKBOOKS workbooks"
  else
    bad "the corpus argument directly holds the $WANT_WORKBOOKS workbooks"
    return 1
  fi
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version'
}

commits() {
  note "## HEAD and the commits on $BASE"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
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
  done
  local pair f h
  IFS='|' read -r -a pair <<<"$GN1"
  for f in "${pair[@]}"; do
    h=${f##* }; f=${f% *}
    check "commit 1 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[0]}" "$f"
    check "and that blob is the one planning named" same "$(git show "${LIST[0]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  done
  f=${GN2% *}; h=${GN2##* }
  check "commit 2 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[1]}" "$f"
  check "and that blob is the one planning named" same "$(git show "${LIST[1]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[1]}" README.md
  SHOW="git diff --name-only $BASE HEAD -- Cargo.lock ':(glob)**/Cargo.toml'"
  run "$RUN/manifests" git diff --name-only "$BASE" "$TOP" -- Cargo.lock ':(glob)**/Cargo.toml'
  check "no Cargo.lock or Cargo.toml changed: no crate, no feature added" same "$(bytes_of "$RUN/manifests")" 0
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the crate's tests with every feature, host and i686; the new tests by name"
  local t tgt
  for tgt in host "$I686"; do
    if [ "$tgt" = host ]; then
      SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p emend --all-features"
      run "$RUN/test-emend-host" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p emend --all-features
    else
      SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p emend --all-features --target $I686"
      run "$RUN/test-emend-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p emend --all-features --target "$I686"
    fi
    check "$tgt: the crate's tests exit 0, none failed" same "$RC:$(failed_count "$RUN/test-emend-$tgt")" "0:0"
    note "$tgt: tests run $(executed "$RUN/test-emend-$tgt")"
    for t in $NEW_TESTS; do
      check "$tgt: $t passes" grep -q -x -F "$t" <(passed_names "$RUN/test-emend-$tgt")
    done
  done
  check "the two targets ran the same number of tests" same "$(executed "$RUN/test-emend-host")" "$(executed "$RUN/test-emend-$I686")"
  note "## the generator's, the survey's and the comparison's tests"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set"
  run "$RUN/test-gen" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set
  check "the generator's tests exit 0, 6 passed" same "$RC:$(result_count "$RUN/test-gen")" "0:6"
  for t in $GEN_TESTS; do
    check "$t passes" grep -q -x -F "$t" <(passed_names "$RUN/test-gen")
  done
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p ref-survey"
  run "$RUN/test-survey" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p ref-survey
  check "the survey's tests exit 0, none failed" same "$RC:$(failed_count "$RUN/test-survey")" "0:0"
  check "lo_sheets::tests::the_sheet_book_renames_and_removes_with_the_repair_on passes" grep -q -x -F "lo_sheets::tests::the_sheet_book_renames_and_removes_with_the_repair_on" <(passed_names "$RUN/test-survey")
  SHOW="python3 -I -B scripts/excel-check-compare-test.py"
  run "$RUN/test-compare" python3 -I -B scripts/excel-check-compare-test.py
  check "the comparison's test exits 0, PASS, 19 ok and no FAIL" same "$RC $(tail -n 1 "$RUN/test-compare") $(grep -c '^ok ' "$RUN/test-compare") $(grep -c '^FAIL ' "$RUN/test-compare")" "0 excel-check-compare-test: PASS 19 0"
}

gen_run() {
  note "## two generations"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p excel-set -p xlsx-diff -p ref-survey"
  run "$RUN/build-tools" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p excel-set -p xlsx-diff -p ref-survey
  check "the tools build" same "$RC" 0
  GEN=$TARGET/release/excel-set
  XD=$TARGET/release/xlsx-diff
  RS=$TARGET/release/ref-survey
  local g
  for g in 1 2; do
    SHOW="<target-root>/release/excel-set <run>/gen-$g"
    run "$RUN/gen-$g.out" "$GEN" "$RUN/gen-$g"
    check "generation $g exits 0: inputs 8 (3 by substitution); cases 13; outputs 13; manifest items 407" same "$RC $(cat "$RUN/gen-$g.out")" "0 inputs 8 (3 by substitution); cases 13; outputs 13; manifest items 407"
    SHOW="(cd <run>/gen-$g && find . -type f | sort | xargs sha256sum)"
    run "$RUN/gen-$g.sha" bash -c 'cd "$1" && find . -type f | LC_ALL=C sort | xargs sha256sum' _ "$RUN/gen-$g"
  done
  check "the two generations hold the same 23 files, byte for byte by sha256" eval 'cmp -s "$RUN/gen-1.sha" "$RUN/gen-2.sha" && [ "$(wc -l <"$RUN/gen-1.sha")" = 23 ]'
  SET=$RUN/gen-1
  SHOW="cut -f2,5 <run>/gen-1/manifest.tsv | sort -u"
  run "$RUN/built" bash -c 'tail -n +2 "$1/manifest.tsv" | cut -f2,5 | LC_ALL=C sort -u' _ "$SET"
  check "the manifest marks exactly the three inputs of ruling C 1 as built by substitution" same "$(awk -F '\t' '$2 == "substitution" { print $1 }' "$RUN/built" | tr '\n' ' ')" "c05-08-aptos-narrow-11.xlsx c05-08-arial-10.xlsx c09-history.xlsx "
  SHOW="cut -f1 <run>/gen-1/manifest.tsv | uniq -c"
  run "$RUN/cases" bash -c 'tail -n +2 "$1/manifest.tsv" | cut -f1 | uniq -c' _ "$SET"
  SHOW="cut -f7 <run>/gen-1/manifest.tsv | sort | uniq -c"
  run "$RUN/kinds" bash -c 'tail -n +2 "$1/manifest.tsv" | cut -f7 | LC_ALL=C sort | uniq -c' _ "$SET"
  SHOW="the manifest's lines of case 2 and of the Numbers sheet's new columns (P3a's additions)"
  run "$RUN/additions" bash -c 'awk -F "\t" "\$1 == \"2\" || (\$6 == \"Numbers\" && \$8 ~ /^[F-M]1?\$/)" "$1/manifest.tsv" | cut -f1,6-8' _ "$SET"
  check "the additions: case 2 reads 15 items, the Numbers sheet 24 more (8 widths and 8 cells in each of 3 cases)" same "$(awk -F '\t' '$1 == "2"' "$RUN/additions" | wc -l | tr -d ' ') $(awk -F '\t' '$1 != "2"' "$RUN/additions" | wc -l | tr -d ' ')" "15 48"
  run "$RUN/checklist-lines" grep -c ': $' "$SET/checklist.txt"
  check "the checklist holds 25 lines to fill (24 and ruling I 4's one)" same "$(cat "$RUN/checklist-lines")" 25
  SHOW="grep -n 'Manage Rules' <run>/gen-1/checklist.txt"
  run "$RUN/checklist-new" grep -n 'Manage Rules' "$SET/checklist.txt"
  check "the new line is there once" same "$(wc -l <"$RUN/checklist-new" | tr -d ' ')" 1
}

entries_run() {
  note "## every output against its input, entry by entry (tools/xlsx-diff)"
  local line out want input got
  for line in "${TOUCHED[@]}"; do
    out=${line%%|*}; want=${line#*|}
    input=$(awk -F '\t' -v o="$out.xlsx" '$3 == o { print $2; exit }' "$SET/manifest.tsv")
    SHOW="<target-root>/release/xlsx-diff <run>/gen-1/files/input/$input <run>/gen-1/files/output/$out.xlsx"
    run "$RUN/diff-$out" "$XD" "$SET/files/input/$input" "$SET/files/output/$out.xlsx"
    got=$(touched "$RUN/diff-$out")
    if same "$got" "$want"; then
      ok "$out: the entries its edit touches are exactly [${want}], every other entry identical"
    else
      finding "$out: the entries that differ are [$got], not [$want]"
    fi
    check "$out: no flagged entry, no added entry, order preserved" eval '[ "$(awk -F "\t" "\$1 == \"archive\" && \$2 == \"flagged\" { print \$3 }" "$RUN/diff-$out")" = 0 ] && [ "$(awk -F "\t" "\$1 == \"archive\" && \$2 == \"added\" { print \$3 }" "$RUN/diff-$out")" = 0 ] && grep -q -x -F "archive	order_preserved	yes" "$RUN/diff-$out"'
  done
  printf 'entry\txl/a.xml\tchanged\nentry\txl/b.xml\tidentical\nentry\txl/c.xml\tdropped\n' >"$RUN/ctl-touched"
  accept "the reading lists a planted changed and dropped entry and not an identical one" same "$(touched "$RUN/ctl-touched")" "changed:xl/a.xml dropped:xl/c.xml"
}

case2_run() {
  note "## case 2's output beside Excel's own delete (ruling H 2; the set is fictional)"
  SHOW="python3 -I -B -c '<print case 2's output: Main's formulas, the defined names, Main's rule formulas, the chart's c:f>' <run>/gen-1/files/output/c02-remove.xlsx"
  run "$RUN/case2" python3 -I -B -c '
import re, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
s = z.read("xl/worksheets/sheet1.xml").decode()
for at, f in re.findall(r"<c r=\"([A-Z]+[0-9]+)\"[^>]*><f>(.*?)</f>", s):
    print("cell\t%s\t%s" % (at, f.replace("&gt;", ">")))
for f in re.findall(r"<formula>(.*?)</formula>", s):
    print("rule\t1\t%s" % f.replace("&gt;", ">"))
w = z.read("xl/workbook.xml").decode()
for n, t in re.findall(r"<definedName name=\"([^\"]*)\"[^>]*>(.*?)</definedName>", w):
    print("name\t%s\t%s" % (n, t))
c = z.read("xl/charts/chart1.xml").decode()
for i, f in enumerate(re.findall(r"<c:f>(.*?)</c:f>", c), 1):
    print("series\t1:%d\t%s" % (i, f))
' "$SET/files/output/c02-remove.xlsx"
  check "it was read" same "$RC" 0
  local item want got
  # Excel's own delete, ruling H 2 (A7 as Excel wrote it), then the inferred
  # forms (ruling H 3, I 1), which the second check asks.
  for item in "cell A2|#REF!" "cell A3|SUM(#REF!)" "cell A4|SUM(First:Last!B2)" "cell A5|SUM(First!B2)" "cell A6|#REF!+First!B3*2" "cell A7|SUM(GoneRange)" "name GoneRange|#REF!" "series 1:1|#REF!" "series 1:2|First!\$B\$2:\$B\$4"; do
    want=${item#*|}; item=${item%|*}
    got=$(awk -F '\t' -v k="${item% *}" -v i="${item#* }" '$1 == k && $2 == i { print $3 }' "$RUN/case2")
    check "$item: emend writes $want, as Excel's own delete did" same "$got" "$want"
  done
  for item in "cell A8|SUM(Last!B2)" "cell A9|SUM(#REF!)" "cell A10|SUM(#REF!)" "cell A11|#REF!" "rule 1|A2>#REF!"; do
    want=${item#*|}; item=${item%|*}
    got=$(awk -F '\t' -v k="${item% *}" -v i="${item#* }" '$1 == k && $2 == i { print $3 }' "$RUN/case2")
    check "$item: emend writes $want, the inferred form (ruling H 3, I 1; the second check asks it)" same "$got" "$want"
  done
  check "the name scoped to the removed sheet is gone with it" not grep -q -P '^name\tGoneLocal\t' "$RUN/case2"
  check "nothing printed names the removed sheet" not grep -q 'Gone!' "$RUN/case2"
}

lo_run() {
  note "## every output opened by LibreOffice (scripts/lo-check.sh, lo_check)"
  note "image: $LO_IMAGE_PIN, present locally; no pull, no install, no elevation"
  SHOW="podman image exists $LO_IMAGE_PIN"
  run "$RUN/lo-image" podman image exists "$LO_IMAGE_PIN"
  check "the pinned image is present" same "$RC" 0
  SHOW="for each <run>/gen-1/files/output/<name>.xlsx: lo_check <it> <run>/lo-open/<name> <run>/lo-open/<name>.reason <it> (LO_IMAGE $LO_IMAGE_PIN, LO_TIMEOUT 600); counted"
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
      case $rc in 0) ok=$((ok + 1)); echo "ok $b";; 1) fail=$((fail + 1)); echo "fail $b";; *) err=$((err + 1)); echo "error $b";; esac
    done
    echo "opened $n ok $ok fail $fail error $err"' _ "$LO_IMAGE_PIN" "$SET/files/output" "$RUN/lo-open"
  if same "$(tail -n 1 "$RUN/lo-open.out")" "opened 13 ok 13 fail 0 error 0"; then
    ok "every output opened without error (13 ok, no fail, no error)"
  else
    finding "LibreOffice did not open every output: $(tail -n 1 "$RUN/lo-open.out")"
  fi
  local fake=$RUN/ctl-lo
  mkdir -p "$fake"
  printf 'not a workbook\n' >"$fake/bad.xlsx"
  SHOW="lo_check <run>/ctl-lo/bad.xlsx (a planted file that is not a workbook)"
  run "$RUN/ctl-lo-open" bash -c '. scripts/lo-check.sh; LO_IMAGE=$1 LO_TIMEOUT=600; lo_check "$2/bad.xlsx" "$2/w" "$2/w.reason" "$2/bad.xlsx"; echo "lo_check $?"' _ "$LO_IMAGE_PIN" "$fake"
  accept "the open check does not pass a planted file that is not a workbook (status other than 0)" grep -q -E '^lo_check [12]$' "$RUN/ctl-lo-open"
}

stage_run() {
  note "## the stage and its zip"
  local date
  date=$(date -u +%Y-%m-%d)
  STAGE=$STAGE_ROOT/excel-check-m10-p3a-$date
  ZIP=$STAGE.zip
  note "the stage: <stage-root>/excel-check-m10-p3a-$date, the zip beside it; a name apart from P2's stage and from the variants'"
  if [ -e "$STAGE" ] || [ -e "$ZIP" ]; then
    bad "the stage and the zip are not there before this run"
    return
  fi
  ok "the stage and the zip are not there before this run"
  SHOW="mkdir -m 700 <stage>; (umask 077; cp -r <run>/gen-1/. <stage>/; git show HEAD:scripts/excel-check-open.ps1 > <stage>/excel-check-open.ps1)"
  run "$RUN/stage" bash -c 'set -e; mkdir -m 700 "$1"; umask 077; cp -r "$2/." "$1/"; git show "$3:scripts/excel-check-open.ps1" > "$1/excel-check-open.ps1"' _ "$STAGE" "$SET" "$TOP"
  check "the stage was written" same "$RC" 0
  run "$RUN/stage-files" bash -c 'cd "$1" && find . -type f | sed "s#^\./##" | LC_ALL=C sort' _ "$STAGE"
  check "the stage holds exactly the $N_STAGED listed files" same "$(names "$RUN/stage-files")" "$STAGED"
  check "every staged file is mode 600 and every staged directory 700" eval '[ "$(find "$STAGE" -type f ! -perm 600 | wc -l)" = 0 ] && [ "$(find "$STAGE" -type d ! -perm 700 | wc -l)" = 0 ]'
  SHOW="(cd <stage> && find . -type f ! -name excel-check-open.ps1 | sort | xargs sha256sum)"
  run "$RUN/stage.sha" bash -c 'cd "$1" && find . -type f ! -name excel-check-open.ps1 | LC_ALL=C sort | xargs sha256sum' _ "$STAGE"
  check "every staged file of the set is generation 1's, byte for byte" cmp -s "$RUN/stage.sha" "$RUN/gen-1.sha"
  check "the staged opener is the repository's at HEAD" same "$(sha256sum <"$STAGE/excel-check-open.ps1" | cut -d' ' -f1)" "$(git show "$TOP:scripts/excel-check-open.ps1" | sha256sum | cut -d' ' -f1)"
  SHOW="find <corpus> -maxdepth 1 -type f -exec sha256sum {} + | cut -c1-64 | sort > <run>/corpus.sha (sha256 alone)"
  run "$RUN/corpus-sha.rc" bash -c 'find "$1" -maxdepth 1 -type f -exec sha256sum {} + | cut -c1-64 | LC_ALL=C sort > "$2/corpus.sha"; wc -l < "$2/corpus.sha"' _ "$CORPUS" "$RUN"
  check "the corpus's 39 workbooks were hashed" same "$(tr -d ' ' <"$RUN/corpus-sha.rc")" 39
  cut -c1-64 "$RUN/stage.sha" | LC_ALL=C sort >"$RUN/stage-hashes"
  check "no staged file has the sha256 of a corpus workbook" same "$(comm -12 "$RUN/stage-hashes" "$RUN/corpus.sha" | wc -l | tr -d ' ')" 0
  accept "the same comparison finds a planted shared hash" same "$(comm -12 <(head -n 1 "$RUN/corpus.sha") "$RUN/corpus.sha" | wc -l | tr -d ' ')" 1
  SHOW="python3 zipfile, stored (ZIP_STORED), every staged file under the folder name excel-check-m10-p3a-$date/, written to <stage>.zip (umask 077)"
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
  check "the zip holds every staged file once, byte for byte, every entry stored, and tests clean" same "$(cat "$RUN/zipcheck")" "entries $N_STAGED; entries whose bytes are the staged file's: $N_STAGED; stored: $N_STAGED; testzip: ok"
  check "the zip is mode 600" same "$(stat -c %a "$ZIP")" 600
  note "the zip (never committed): <stage-root>/excel-check-m10-p3a-$date.zip, $(stat -c %s "$ZIP") bytes, sha256 $(sha256sum <"$ZIP" | cut -d' ' -f1)"
}

size_run() {
  note "## the size figures: the format probe (the budget shown unmoved) and the refs and autofit costs beside the recorded ones"
  build_size() {
    SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked -p size-probe --bin $2 --features $3 --profile size --target $I686"
    run "$RUN/build-size-$1" env CARGO_TARGET_DIR="$TARGET" cargo build --locked -p size-probe --bin "$2" --features "$3" --profile size --target "$I686"
    check "the $1 probe builds" same "$RC" 0
    SHOW="size -A <target-root>/$I686/size/$2"
    run "$RUN/size-$1" size -A "$TARGET/$I686/size/$2"
    check "size -A of the $1 build exits 0" same "$RC" 0
  }
  build_size format probe-emend-format-write-xml emend,xml
  build_size rowcol probe-emend-rowcol-write-xml rowcol
  build_size rowcolrefs probe-emend-rowcol-write-xml rowcol,refs
  build_size read probe-emend-read-write-xml read
  build_size autofit probe-emend-autofit-write-xml autofit
  build_size readautofit probe-emend-readautofit-write-xml autofit
  total() { awk '$1 == "Total" { print $2 }' "$RUN/size-$1"; }
  local fs rc rr rs as ras zx
  fs=$(total format); rc=$(total rowcol); rr=$(total rowcolrefs); rs=$(total read); as=$(total autofit); ras=$(total readautofit)
  run "$RUN/zxline" bash -c 'git show "HEAD:records/size-m8p2-2026-11-10-8065795.md" | grep -F "| \`probe-zip-xml\` | "'
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$RUN/zxline")
  check "every total was read (digits)" eval 'digits "$fs" && digits "$rc" && digits "$rr" && digits "$rs" && digits "$as" && digits "$ras" && digits "$zx"'
  digits "$fs" && digits "$rc" && digits "$rr" && digits "$rs" && digits "$as" && digits "$ras" && digits "$zx" || return 0
  note "format probe: $fs section bytes (recorded $REC_FORMAT, the difference $((fs - REC_FORMAT)))"
  check "the format probe is the recorded $REC_FORMAT: the core is unmoved (ruling H 6)" same "$fs" "$REC_FORMAT"
  note "the budget: $fs - $zx = $((fs - zx)), $((CEILING - (fs - zx))) under the ceiling $CEILING"
  check "the budget is under the ceiling $CEILING" test "$((fs - zx))" -le "$CEILING"
  note "refs cost: rowcol,refs $rr - rowcol $rc = $((rr - rc)) (recorded $REC_REFS, the difference $((rr - rc - REC_REFS)))"
  note "autofit cost over the core: $as - $fs = $((as - fs)) (recorded $REC_AUTOFIT, the difference $((as - fs - REC_AUTOFIT)))"
  note "autofit cost over read: $ras - $rs = $((ras - rs)) (recorded $REC_READAUTOFIT, the difference $((ras - rs - REC_READAUTOFIT)))"
  note "the two fixes are code in the measured paths, so no expected value is ruled for the costs: they are printed for the record"
}

corpus_run() {
  note "## the removal over the corpus, the repair on, each output kept (counts alone)"
  mkdir -p "$RUN/keep-rm"
  SHOW="<target-root>/release/ref-survey --removal <corpus> <run>/keep-rm <run>/refusals-rm.tsv"
  quiet_run "$RUN/rm" "$RS" --removal "$CORPUS" "$RUN/keep-rm" "$RUN/refusals-rm.tsv"
  check "the removal run exits 0" same "$RC" 0
  SHOW="grep -P '^(total|summary|refused)\t' <run>/rm (its count lines alone)"
  run "$RUN/rm-counts" grep -P '^(total|summary|refused)\t' "$RUN/rm"
  check "it says rm_whole yes" same "$(sum_line "$RUN/rm" rm_whole)" yes
  check "the totals hold (no text lost, none naming the removed sheet, read in = read in both, tried = written + refused, written > 0, none unreadable, $WANT_WORKBOOKS workbooks)" rm_ok "$RUN/rm"
  SHOW="git show HEAD:records/logs/m10p3-p2/removal.txt | grep -P '^(total|summary|refused)\t' (0056 P2's run, before this phase)"
  run "$RUN/rm-before" bash -c 'git show HEAD:records/logs/m10p3-p2/removal.txt | grep -P "^(total|summary|refused)\t"'
  check "as many sheets tried, written and refused as 0056 P2's run" same "$(get "$RUN/rm" rm sheets_tried) $(get "$RUN/rm" rm removals_written) $(get "$RUN/rm" rm refused_at_call) $(get "$RUN/rm" rm refused_at_write)" "$(get "$RUN/rm-before" rm sheets_tried) $(get "$RUN/rm-before" rm removals_written) $(get "$RUN/rm-before" rm refused_at_call) $(get "$RUN/rm-before" rm refused_at_write)"
  run "$RUN/keep-count-rm" bash -c 'find "$1" -maxdepth 1 -type f -name "*.xlsx" | wc -l' _ "$RUN/keep-rm"
  check "the outputs kept are as many as the removals written" same "$(tr -d ' ' <"$RUN/keep-count-rm")" "$(get "$RUN/rm" rm removals_written)"
  note "## LibreOffice opening the corpus removal outputs (counted; no name printed)"
  SHOW="for each <run>/keep-rm/*.xlsx: lo_check <it> <run>/lo-rm/<n> <run>/lo-rm/<n>.reason <it> (LO_IMAGE $LO_IMAGE_PIN, LO_TIMEOUT 600); counted"
  run "$RUN/lo-rm.out" bash -c '
    . scripts/lo-check.sh
    LO_IMAGE=$1 LO_TIMEOUT=600
    mkdir -p "$3" || exit 2
    n=0 ok=0 fail=0 err=0
    for f in "$2"/*.xlsx; do
      [ -e "$f" ] || continue
      n=$((n + 1))
      lo_check "$f" "$3/$n" "$3/$n.reason" "$f" >/dev/null 2>&1
      case $? in 0) ok=$((ok + 1));; 1) fail=$((fail + 1));; *) err=$((err + 1));; esac
    done
    echo "opened $n ok $ok fail $fail error $err"' _ "$LO_IMAGE_PIN" "$RUN/keep-rm" "$RUN/lo-rm"
  local kept
  kept=$(tr -d ' ' <"$RUN/keep-count-rm")
  if same "$(tail -n 1 "$RUN/lo-rm.out")" "opened $kept ok $kept fail 0 error 0"; then
    ok "LibreOffice opened every corpus removal output ($kept)"
  else
    finding "LibreOffice did not open every corpus removal output: $(tail -n 1 "$RUN/lo-rm.out")"
  fi
}

scans() {
  note "## the text scans, the privacy scan over $BASE..HEAD, the tree at the end"
  local f
  git diff --name-only "$BASE" "$TOP" >"$RUN/changed-files"
  while IFS= read -r f; do
    git show "$TOP:$f" >"$RUN/scan-file"
    case $f in
      ROADMAP.md | specs/*)
        # Planning's documents: ROADMAP names the corpus's directory since
        # before this phase, so the home-path test is not theirs.
        check "$f: no non-ASCII byte, no U+2014, no address" eval '[ "$(nonascii_bytes "$RUN/scan-file")" = 0 ] && ! grep -q -F "$EMDASH" "$RUN/scan-file" && ! grep -q -E "$EMAIL_RE" "$RUN/scan-file"' ;;
      *)
        check "$f: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$RUN/scan-file")" = 0 ] && ! grep -q -F "$EMDASH" "$RUN/scan-file" && ! grep -q -F "/home/" "$RUN/scan-file" && ! grep -q -E "$EMAIL_RE" "$RUN/scan-file"' ;;
    esac
  done <"$RUN/changed-files"
  check "the files scanned are the twelve the six commits changed" same "$(wc -l <"$RUN/changed-files" | tr -d ' ')" 12
  for f in "$STAGE/manifest.tsv" "$STAGE/checklist.txt"; do
    check "the stage's ${f##*/}: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$f")" = 0 ] && ! grep -q -F "$EMDASH" "$f" && ! grep -q -F "/home/" "$f" && ! grep -q -E "$EMAIL_RE" "$f"'
  done
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p5-p3a-verify.sh"
  run "$RUN/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "this script's text holds no address (grep exit 1, no line)" same "$RC:$(bytes_of "$RUN/email-self")" "1:0"
  check "this script's text: no non-ASCII byte, no U+2014" eval '[ "$(nonascii_bytes "$SELF")" = 0 ] && ! grep -q -F "$EMDASH" "$SELF"'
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
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=target --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo-open --exclude-dir=keep-rm --exclude-dir=lo-rm"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=target --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo-open --exclude-dir=keep-rm --exclude-dir=lo-rm
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
}

remove_target() {
  note "## the run's target removed, the summary's figures read (ruling E 3)"
  if [ -d "$TARGET" ]; then
    SHOW="du -s -B1 <target-root>"
    run "$RUN/target-size" du -s -B1 "$TARGET"
    SHOW='rm -r "${TARGET:?}"'
    run "$RUN/target-rm" rm -r "${TARGET:?}"
  fi
  if [ -e "$TARGET" ]; then note "the run's target is removed: no"; else note "the run's target is removed: yes"; fi
}

main() {
  header || { note "## summary"; note "stopped before building (free space or corpus count)"; return 1; }
  commits || return 1
  gate_run
  tests_run
  gen_run
  entries_run
  case2_run
  lo_run
  stage_run
  size_run
  corpus_run
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "gate log checks all as expected: yes"; else note "gate log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ] || rc=1
  remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TARGET#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$STAGE_ROOT#<stage-root>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/gate.log"
exit "${PIPESTATUS[0]}"
