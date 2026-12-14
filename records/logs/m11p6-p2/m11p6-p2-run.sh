#!/usr/bin/env bash
# Milestone 11 part 6 P2 (specs/0066-excel-check-and-release-0-3-0.md, "The
# set, the scripts and the stage (P2)", the brief's points and planning's
# rulings A to D), the run without Excel. Built on the helpers of Milestone
# 10's P2 driver (records/logs/m10p5-p2). It pushes nothing and changes
# nothing in the repository: it reads <repo> and the corpus (for sha256
# alone), writes under <run>, and writes the stage and its zip under the
# stage root it is given.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m11p6-p2-run.sh gate <head> <corpus> <stage root>
#
# It covers: the eight commits on 52d303d and what each holds (the two doc
# commits by rule GN; the evaluator's change a module document alone; the
# opener's diff removing its param line alone); the gate on both targets;
# the generator's tests by name and the comparison's test; two generations
# of the set, every file by sha256, byte-identical; the set's counts, its
# manifest, its built column, its edits and their branches in the opener,
# the sentinel absent from every result, the unit tests' cases carried (C
# 10), the values the generator gives where the list's [rule] value
# differs (A 10); every output against its input, entry by entry; every
# input and output opened by LibreOffice by the pinned image with no
# network, and LibreOffice's values of the inputs classed by the comparison
# for information alone (C 9); the comparison's eight controls over the
# generated results and an identity run (C 8); the stage and its zip; the
# text scans, the privacy scan, the tree clean at the start and the end;
# whether a library crate changed (the core's budget is measured only then).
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

USAGE="usage: RUN_DIR=<run> m11p6-p2-run.sh gate <head> <corpus> <stage root>"
[ "$#" -eq 4 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
STAGE_ROOT=$(readlink -f "$4")
[ -d "$STAGE_ROOT" ] || { echo "the stage root is not a directory" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p6-p2
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$RUN/target"
SELF=$(readlink -f "$0")
readonly LOVALUES=$PHASE/scripts/lo-values.py
readonly UNTAKEN=$PHASE/scripts/untaken.py
cd "$REPO" || exit 2

readonly BASE=52d303d
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1
readonly LO_DIGEST=sha256:6ce8008ad50505701eaddf421e22b469d31a5701af1344739a25fde8a4fab484
readonly LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
readonly SUBJECTS=(
  "M11 part 6 P2: commit planning docs (0066 rulings A, B, P1 verification, P2 brief; ROADMAP)"
  "M11 part 6 P2: commit planning docs (0066 ruling C, the design note)"
  "M11 part 6 P2: the evaluator's module document states ruling H 1 (0066 A 9)"
  "M11 part 6 P2: the generator's M11 mode (0066 ruling C)"
  "M11 part 6 P2: the opener's read11 and excel11 modes, the comparison's set11 modes"
  "M11 part 6 P2: the generator's module document links its unit module"
  "M11 part 6 P2: commit planning docs (0066 ruling D)"
  "M11 part 6 P2: ruling D's fixes to the generator and the opener (0066 D 2 to D 4, D 8)"
)
readonly WANT_COUNT=8
readonly FILES=(
  "ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "
  "specs/0066-excel-check-and-release-0-3-0.md "
  "crates/emend-calc/src/eval.rs "
  "Cargo.lock tools/excel-set/Cargo.toml tools/excel-set/src/m11.rs tools/excel-set/src/m11/items.rs tools/excel-set/src/m11/tests.rs tools/excel-set/src/m11/unit.rs tools/excel-set/src/main.rs "
  "scripts/excel-check-compare-test.py scripts/excel-check-compare.py scripts/excel-check-open.ps1 tools/excel-set/src/m11.rs tools/excel-set/src/m11/tests.rs "
  "tools/excel-set/src/m11.rs "
  "specs/0066-excel-check-and-release-0-3-0.md "
  "scripts/excel-check-open.ps1 tools/excel-set/src/m11.rs tools/excel-set/src/m11/items.rs tools/excel-set/src/m11/tests.rs "
)
readonly GN1="ROADMAP.md 705232792f1cf18055ed77d43cf739eeed50b00c9c30aa9d7474560c395eb83a|specs/0066-excel-check-and-release-0-3-0.md 989f7b75e9d7936ef07fa34e85625325889101c85131880519f79107c27acbf6"
readonly GN2="specs/0066-excel-check-and-release-0-3-0.md b4d3234e5ec88c90f9ecfc05f99c532927e0da24f4815146ff124aebc069d9fd"
readonly GN7="specs/0066-excel-check-and-release-0-3-0.md 34094f1bfec2739dac3a592f489f74603dfb7dea0fab4f3a4fd7818f594c4011"
readonly GEN_TESTS="m11::tests::the_set_is_made_twice_the_same m11::tests::no_result_is_the_sentinel_and_every_case_has_its_lines m11::tests::the_texts_refuse_a_result_that_is_the_sentinel m11::tests::every_function_and_rule_item_is_in_the_set m11::tests::every_unit_case_is_carried_once m11::tests::every_input_formula_holds_the_sentinel_or_a_given_value m11::tests::a_substitution_must_occur_exactly_once m11::tests::texts_are_escaped_to_ascii m11::tests::a_case_id_names_its_item m11::tests::numbers_are_written_as_the_shortest_text_of_their_double"
readonly GEN_LINE="m11 set: 28 workbooks (cycle 3, eye 5, function 2, prompt 2, recalc 13, rule 3), 1003 cases, 18 edits"
readonly N_BOOKS=28
readonly N_GEN_FILES=62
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
  note "M11 part 6 P2, run log (specs/0066-excel-check-and-release-0-3-0.md, P2, rulings A to D)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p6-p2"
  note "root: <target-root> stands for <run>/target"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names; read for sha256 alone"
  note "root: <stage-root> stands for the directory the stage and its zip are written in"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p6-p2-run.sh gate $HEAD_ARG <corpus> <stage-root>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "the helper <phase>/scripts/lo-values.py, sha256 $(sha256sum <"$LOVALUES" | cut -d' ' -f1), as run:"
  sed 's/^/#     /' "$LOVALUES"
  note "the helper <phase>/scripts/untaken.py, sha256 $(sha256sum <"$UNTAKEN" | cut -d' ' -f1), as run:"
  sed 's/^/#     /' "$UNTAKEN"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version; podman --version'
  SHOW="command -v pwsh powershell powershell.exe"
  run "$RUN/pwsh" bash -c 'command -v pwsh powershell powershell.exe; true'
  note "what PowerShell this machine reaches is printed above; there is no Excel here, and this script runs neither PowerShell nor the opener (ruling C 11)"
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
    check "commit $((i + 1)) ($s) message: no line but the trailer looks like a trailer" same "$(grep -c -E '^[A-Za-z-]+:' "$RUN/msg-$i")" 1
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
  f=${GN7% *}; h=${GN7##* }
  check "commit 7 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[6]}" "$f"
  check "and that blob is the one planning named" same "$(git show "${LIST[6]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[1]}" README.md
  SHOW="git diff ${LIST[2]}^ ${LIST[2]} -- crates/emend-calc/src/eval.rs | grep -E '^[-+][^-+]'"
  run "$RUN/eval-lines" bash -c 'git diff "$1^" "$1" -- crates/emend-calc/src/eval.rs | grep -E "^[-+][^-+]"' _ "${LIST[2]}"
  check "commit 3 changes the evaluator's module document alone: 2 lines out, 4 in, each a //! line (A 9)" same "$(grep -c '^-//!' "$RUN/eval-lines") $(grep -c '^+//!' "$RUN/eval-lines") $(wc -l <"$RUN/eval-lines" | tr -d ' ')" "2 4 6"
  SHOW="git diff $BASE HEAD -- scripts/excel-check-open.ps1 scripts/excel-check-compare.py scripts/excel-check-compare-test.py | grep -E '^-[^-]'"
  run "$RUN/script-removed" bash -c 'git diff "$1" "$2" -- scripts/excel-check-open.ps1 scripts/excel-check-compare.py scripts/excel-check-compare-test.py | grep -E "^-[^-]"' _ "$BASE" "$TOP"
  check "the scripts' change removes one line, the opener's old param line, so the older modes' lines stand (C 5)" same "$(cat "$RUN/script-removed")" '-param([ValidateSet("open", "read", "excel")][string]$Mode = "open")'
  check "the tool is not published (publish = false)" eval 'git show "$TOP:tools/excel-set/Cargo.toml" | grep -q -x "publish = false"'
  run "$RUN/lock-diff" git diff "$BASE" "$TOP" -- Cargo.lock
  check "Cargo.lock gains one line, the tool's dependency on emend-calc, and no crate" same "$(grep -v '^+++ ' "$RUN/lock-diff" | grep -c '^+') $(grep -v '^--- ' "$RUN/lock-diff" | grep -c '^-') $(grep -c '^+ "emend-calc",$' "$RUN/lock-diff")" "1 0 1"
  SHOW="git diff --name-only $BASE HEAD -- crates/emend crates/emend-calc"
  run "$RUN/lib-files" git diff --name-only "$BASE" "$TOP" -- crates/emend crates/emend-calc
  check "no file of the core (crates/emend) changed; the core's budget is not measured (the brief)" same "$(grep -c '^crates/emend/' "$RUN/lib-files")" 0
  note "info: emend-calc changed in its module document alone (commit 3); its code is unchanged"
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the generator's tests, both targets, and the comparison's test"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set"
  run "$RUN/test-gen" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set
  check "the generator's tests exit 0, 16 passed" same "$RC:$(result_count "$RUN/test-gen")" "0:16"
  local t
  for t in $GEN_TESTS; do
    check "$t passes" grep -q -x -F "$t" <(passed_names "$RUN/test-gen")
  done
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set --target i686-unknown-linux-musl"
  run "$RUN/test-gen-i686" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set --target i686-unknown-linux-musl
  check "the generator's tests on i686-unknown-linux-musl exit 0, 16 passed" same "$RC:$(result_count "$RUN/test-gen-i686")" "0:16"
  SHOW="python3 -I -B scripts/excel-check-compare-test.py"
  run "$RUN/test-compare" python3 -I -B scripts/excel-check-compare-test.py
  check "the comparison's test exits 0, PASS, 46 ok and no FAIL" same "$RC $(tail -n 1 "$RUN/test-compare") $(grep -c '^ok ' "$RUN/test-compare") $(grep -c '^FAIL ' "$RUN/test-compare")" "0 excel-check-compare-test: PASS 46 0"
}

gen_run() {
  note "## two generations of the set"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p excel-set -p xlsx-diff"
  run "$RUN/build-tools" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p excel-set -p xlsx-diff
  check "the tools build" same "$RC" 0
  GEN=$TARGET/release/excel-set
  XD=$TARGET/release/xlsx-diff
  local g
  for g in 1 2; do
    SHOW="<target-root>/release/excel-set m11 <run>/gen-$g"
    run "$RUN/gen-$g.out" "$GEN" m11 "$RUN/gen-$g"
    check "generation $g exits 0: $GEN_LINE" same "$RC $(cat "$RUN/gen-$g.out")" "0 $GEN_LINE"
    SHOW="(cd <run>/gen-$g && find . -type f | sort | xargs sha256sum)"
    run "$RUN/gen-$g.sha" bash -c 'cd "$1" && find . -type f | LC_ALL=C sort | xargs sha256sum' _ "$RUN/gen-$g"
  done
  check "the two generations hold the same $N_GEN_FILES files, byte for byte by sha256" eval 'cmp -s "$RUN/gen-1.sha" "$RUN/gen-2.sha" && [ "$(wc -l <"$RUN/gen-1.sha")" = "$N_GEN_FILES" ]'
  SET=$RUN/gen-1
  check "the manifest's first line names the set (# set m11) and its header follows" same "$(head -n 2 "$SET/manifest.tsv" | tr '\n' '|')" "# set m11|case	file	group	built	sheet	cell	edits|"
  SHOW="tail -n +3 <run>/gen-1/manifest.tsv | cut -f2,3,4,7 | sort -u"
  run "$RUN/books" bash -c 'tail -n +3 "$1/manifest.tsv" | cut -f2,3,4,7 | LC_ALL=C sort -u' _ "$SET"
  check "the manifest names $N_BOOKS files, each with one group, one built and one edits value" same "$(wc -l <"$RUN/books" | tr -d ' ') $(cut -f1 "$RUN/books" | sort -u | wc -l | tr -d ' ')" "$N_BOOKS $N_BOOKS"
  check "every file the manifest names is in files/input and files/output" eval '( for f in $(cut -f1 "$RUN/books"); do [ -f "$SET/files/input/$f" ] && [ -f "$SET/files/output/$f" ] || exit 1; done )'
  check "and the two directories hold those files alone" same "$(ls "$SET/files/input" | wc -l | tr -d ' ') $(ls "$SET/files/output" | wc -l | tr -d ' ')" "$N_BOOKS $N_BOOKS"
  note "the substitutions named in the built column (C 4):"
  cut -f3 "$RUN/books" | tr '+' '\n' | LC_ALL=C sort | uniq -c | sed 's/^/#   /'
  SHOW="tail -n +2 <run>/gen-1/edits.tsv | cut -f4 | sort | uniq -c"
  run "$RUN/edit-kinds" bash -c 'tail -n +2 "$1/edits.tsv" | cut -f4 | LC_ALL=C sort | uniq -c' _ "$SET"
  check "the edits are 18, of kinds n and f alone, which the opener makes" same "$(awk '{ s += $1 } END { print s }' "$RUN/edit-kinds") $(awk '{ print $2 }' "$RUN/edit-kinds" | tr '\n' ' ')" "18 f n "
  local k
  for k in n b f; do
    check "the opener's excel11 has a branch for the edit kind $k" grep -q -F "\"$k\" { \$c." <(git show "$TOP:scripts/excel-check-open.ps1")
  done
  check "the files with edits are those the manifest marks edits yes" same "$(tail -n +2 "$SET/edits.tsv" | cut -f1 | LC_ALL=C sort -u | tr '\n' ' ')" "$(awk -F '\t' '$4 == "yes" { print $1 }' "$RUN/books" | LC_ALL=C sort -u | tr '\n' ' ')"
  SHOW="grep -c -P '\\tnot computed\\t' <run>/gen-1/results-emend.txt"
  run "$RUN/sentinel" grep -c -P '\tnot computed\t' "$SET/results-emend.txt"
  check "no result equals the sentinel (C 2)" same "$(cat "$RUN/sentinel")" 0
  # A file with edits gives a pre line for each case its input holds; a new
  # formula an edit writes (an empty formula in cases.tsv) has none.
  check "the results hold one post line per case (1003) and a pre line per case of a file with edits that its input holds" same "$(grep -c -P '\tpost\t' "$SET/results-emend.txt") $(grep -c -P '\tpre\t' "$SET/results-emend.txt")" "1003 $(awk -F '\t' 'NR == FNR { if (FNR > 2 && $7 == "yes") e[$1] = 1; next } FNR > 1 && e[$1] && $6 != ""' "$SET/manifest.tsv" "$SET/cases.tsv" | wc -l | tr -d ' ')"
  SHOW="tail -n +2 <run>/gen-1/results-emend.txt | cut -f5,8 | sort | uniq -c"
  run "$RUN/classes" bash -c 'tail -n +2 "$1/results-emend.txt" | cut -f5,8 | LC_ALL=C sort | uniq -c' _ "$SET"
  run "$RUN/checklist-lines" grep -c '____$' "$SET/checklist.txt"
  check "manifest.tsv and edits.tsv hold no quote character (D 4)" same "$(cat "$SET/manifest.tsv" "$SET/edits.tsv" | grep -c '"')" 0
  check "and edits.tsv writes a quote by its escape (R82's edit)" grep -q -F 'INDIRECT(\u0022A1\u0022)' "$SET/edits.tsv"
  printf 'x\t"y"\n' >"$RUN/ctl-quote"
  accept "the same count finds a planted quote" same "$(grep -c '"' "$RUN/ctl-quote")" 1
  check "no sheet name in the manifest holds a backslash (D 4)" same "$(tail -n +3 "$SET/manifest.tsv" | cut -f5 | grep -c -F '\\')" 0
  check "the manifest's groups are cycle, eye, function, prompt, recalc and rule (D 2)" same "$(cut -f2 "$RUN/books" | LC_ALL=C sort -u | tr '\n' ' ')" "cycle eye function prompt recalc rule "
  check "the cycle files are R79 c, d and f and the prompt files R82 and R83 (D 2)" same "$(awk -F '\t' '$2 == "cycle" || $2 == "prompt" { print $1 }' "$RUN/books" | tr '\n' ' ')" "cycle-R79c.xlsx cycle-R79d.xlsx cycle-R79f.xlsx prompt-R82.xlsx prompt-R83.xlsx "
  check "the opener turns alerts off for the group cycle alone (D 2)" same "$(git show "$TOP:scripts/excel-check-open.ps1" | grep -c -F '$cycle = $head.group -eq "cycle"') $(git show "$TOP:scripts/excel-check-open.ps1" | grep -c -F '"alone"')" "1 0"
  check "the opener writes machine-<mode>.txt (D 3)" grep -q -F '$machine = Join-Path $here ("machine-" + $Mode + ".txt")' <(git show "$TOP:scripts/excel-check-open.ps1")
  check "the checklist holds 13 lines to fill (5 eye, 3 cycle, 2 prompt, 3 for every file)" same "$(cat "$RUN/checklist-lines")" 13
  note "## the unit tests' cases (C 10), per function: carried, not carried"
  SHOW="tail -n +2 <run>/gen-1/carried.tsv | awk: per function, carried and not carried"
  run "$RUN/carried" awk -F '\t' 'NR > 1 { if ($6 ~ /^carried /) c[$1]++; else n[$1]++; seen[$1] = 1 } END { for (f in seen) printf "%s carried %d not %d\n", f, c[f], n[f] }' "$SET/carried.tsv"
  check "371 cases, all carried, none not carried" same "$(awk -F '\t' 'NR > 1 && $6 ~ /^carried /' "$SET/carried.tsv" | wc -l | tr -d ' ') $(awk -F '\t' 'NR > 1 && $6 !~ /^carried /' "$SET/carried.tsv" | wc -l | tr -d ' ')" "371 0"
  SHOW="python3 -I -B <phase>/scripts/untaken.py crates/emend-calc/src/eval <run>/gen-1/carried.tsv"
  run "$RUN/untaken" python3 -I -B "$UNTAKEN" crates/emend-calc/src/eval "$SET/carried.tsv"
  check "the count of the assertions the extraction did not take ran (D 9)" same "$RC $(grep -c ' duplicate ' "$RUN/untaken")" "0 29"
  note "info: per function, the test literals calling it that were not carried: the same text as a carried case of its file (duplicate), built by format!, in a for loop's array, or another form; information for the stop report (D 9)"
  note "## the generator's values where the list's value differs (A 10), from results-emend.txt"
  SHOW="grep -P '^(R12a|R12e|R15c|R56b|R80a)\\t' <run>/gen-1/results-emend.txt"
  run "$RUN/a10" grep -P '^(R12a|R12e|R15c|R56b|R80a)\t' "$SET/results-emend.txt"
  check "R12e, the branch not taken that holds a refused date text, gives the taken branch's 1 (D 8)" grep -q -P '^R12e\trules.xlsx\tR12\tZ3\tpost\tn\t1.0\twritten\t' "$SET/results-emend.txt"
  note "info: the list gives R12a 1, R15c #N/A, R56b #NUM!, R80a stale; the lines above are the generator's (A 10: the generator's values replace [rule] values)"
}

entries_run() {
  note "## every output against its input, entry by entry (tools/xlsx-diff)"
  local f got extra
  for f in $(cut -f1 "$RUN/books"); do
    SHOW="<target-root>/release/xlsx-diff <run>/gen-1/files/input/$f <run>/gen-1/files/output/$f"
    run "$RUN/diff-$f" "$XD" "$SET/files/input/$f" "$SET/files/output/$f"
    got=$(touched "$RUN/diff-$f" | tr '\n' ' ')
    extra=$(touched "$RUN/diff-$f" | grep -c -v -E "$ALLOWED_RE")
    if same "$extra" 0; then
      ok "$f: the entries that differ are a sheet's values, the workbook's flag or the chain dropped: [${got}]"
    else
      finding "$f: an entry differs that the call should not touch: [$got]"
    fi
    check "$f: no flagged entry, no added entry, order preserved" eval '[ "$(awk -F "\t" "\$1 == \"archive\" && \$2 == \"flagged\" { print \$3 }" "$RUN/diff-$f")" = 0 ] && [ "$(awk -F "\t" "\$1 == \"archive\" && \$2 == \"added\" { print \$3 }" "$RUN/diff-$f")" = 0 ] && grep -q -x -F "archive	order_preserved	yes" "$RUN/diff-$f"'
  done
  printf 'entry\txl/worksheets/sheet1.xml\tchanged\nentry\txl/styles.xml\tchanged\nentry\txl/calcChain.xml\tdropped\n' >"$RUN/ctl-touched"
  accept "the reading refuses a planted change to the styles part and passes a sheet and the chain" same "$(touched "$RUN/ctl-touched" | grep -c -v -E "$ALLOWED_RE")" 1
}

# lo_copy <label> <in dir> <file> <copy>: as P4b's driver: the pinned image's
# macro opens the file from <in dir>, mounted read only, recalculates and
# stores <copy> in <run>/lo/copies; no network.
LO_N=0
lo_copy() {
  local label=$1 indir=$2 base=$3 copy=$4 rc name other written
  LO_N=$((LO_N + 1))
  name=emend-lo-m11p6-$$-$LO_N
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
  note "lo: $label: exit $rc; copy written: $written; stderr lines other than the javaldx line: $other"
  LO_OK=0
  if [ "$rc" = 0 ] && [ "$written" = yes ] && [ "$other" = 0 ]; then LO_OK=1; fi
}

lo_run() {
  note "## LibreOffice: every input and output opened and recalculated by the pinned image, no network"
  note "plan: rootless podman, no elevation; the image by its id $LO_IMAGE_ID, digest $LO_DIGEST"
  SHOW="podman image inspect --format '{{.Id}}|{{.Digest}}' $LO_IMAGE_ID"
  run "$RUN/lo-image" podman image inspect --format '{{.Id}}|{{.Digest}}' "$LO_IMAGE_ID"
  check "the pinned image is present with its digest" same "$(cat "$RUN/lo-image")" "$LO_IMAGE_ID|$LO_DIGEST"
  mkdir -p "$RUN/lo/copies"
  local f stem side okc=0 notc=0 group
  for f in $(cut -f1 "$RUN/books"); do
    stem=${f%.xlsx}
    group=$(awk -F '\t' -v f="$f" '$1 == f { print $2; exit }' "$RUN/books")
    for side in input output; do
      lo_copy "$side $f" "$SET/files/$side" "$f" "$stem-$side.xlsx"
      if [ "$LO_OK" = 1 ]; then
        okc=$((okc + 1))
      else
        notc=$((notc + 1))
        if [ "$group" = eye ]; then
          note "info: LibreOffice did not open $side $f, a file Excel would not write (A 3): recorded, no finding"
        else
          finding "LibreOffice did not open $side $f"
        fi
      fi
    done
  done
  note "LibreOffice opened and copied $okc of $((N_BOOKS * 2)) files; not $notc"
  mkdir -p "$RUN/ctl-lo"
  printf 'not a workbook\n' >"$RUN/ctl-lo/bad.xlsx"
  lo_copy "control: a planted file that is not a workbook" "$RUN/ctl-lo" bad.xlsx bad-copy.xlsx
  accept "LibreOffice's open does not pass a planted file that is not a workbook" same "$LO_OK" 0
  note "## LibreOffice's values of the inputs, classed by the comparison: information alone (C 9)"
  SHOW="python3 -I -B <phase>/scripts/lo-values.py <run>/gen-1/manifest.tsv <run>/lo/copies <run>/lo/results-lo.txt"
  run "$RUN/lo-values" python3 -I -B "$LOVALUES" "$SET/manifest.tsv" "$RUN/lo/copies" "$RUN/lo/results-lo.txt"
  check "the values were read" same "$RC" 0
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <run>/gen-1/results-emend.txt <run>/lo/results-lo.txt --manifest ... --cases ... --out <run>/lo/compare-lo.tsv"
  run "$RUN/lo-compare" python3 -I -B scripts/excel-check-compare.py set11 "$SET/results-emend.txt" "$RUN/lo/results-lo.txt" --manifest "$SET/manifest.tsv" --cases "$SET/cases.tsv" --out "$RUN/lo/compare-lo.tsv"
  check "the comparison ran on LibreOffice's values" same "$RC" 0
  note "info: LibreOffice gives no value after an edit, so a file with edits is compared before it (phase pre) and its post rows are missing by design"
  SHOW="awk: LibreOffice's classes by group and phase, the post rows of files with edits left out"
  run "$RUN/lo-classes" awk -F '\t' 'NR == FNR { if (FNR > 2) { g[$1] = $3; e[$1] = $7 } ; next } FNR > 1 && !(e[$2] == "yes" && $7 == "post") { n[g[$2] " " $7 " " $8]++ } END { for (k in n) print k, n[k] }' "$SET/manifest.tsv" "$RUN/lo/compare-lo.tsv"
  SHOW="awk: LibreOffice's differences (differ_value, differ_kind, pre_differ) by item, the post rows of files with edits left out (D 10)"
  run "$RUN/lo-items" bash -c 'awk -F "\t" '"'"'NR == FNR { if (FNR > 2) e[$1] = $7; next } FNR > 1 && !(e[$4] == "yes" && $7 == "post") && ($8 == "differ_value" || $8 == "differ_kind" || $8 == "pre_differ") { n[$3]++ } END { for (k in n) print k, n[k] }'"'"' "$1" "$2" | LC_ALL=C sort' _ "$SET/manifest.tsv" "$RUN/lo/compare-lo.tsv"
  note "info: LibreOffice's differences over the items: $(awk '{ s += $2 } END { print s + 0 }' "$RUN/lo-items") in $(wc -l <"$RUN/lo-items" | tr -d ' ') items"
  note "info: the counts above gate nothing (C 9); the record's README counts them by item (D 10)"
}

compare_run() {
  note "## the comparison's controls over the generated results (C 8)"
  SHOW="python3 -I -B scripts/excel-check-compare.py set11-controls <run>/gen-1/results-emend.txt --manifest ... --cases ..."
  run "$RUN/controls" python3 -I -B scripts/excel-check-compare.py set11-controls "$SET/results-emend.txt" --manifest "$SET/manifest.tsv" --cases "$SET/cases.tsv"
  check "set11-controls exits 0 with eight controls, each yes" same "$RC $(grep -c '^control [1-8] .*: yes$' "$RUN/controls") $(grep -c ': no$' "$RUN/controls")" "0 8 0"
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
  SHOW="python3 -I -B scripts/excel-check-compare.py set11 <run>/gen-1/results-emend.txt <run>/identity.txt --manifest ... --cases ... --out <run>/identity-compare.tsv"
  run "$RUN/identity" python3 -I -B scripts/excel-check-compare.py set11 "$SET/results-emend.txt" "$RUN/identity.txt" --manifest "$SET/manifest.tsv" --cases "$SET/cases.tsv" --out "$RUN/identity-compare.tsv"
  check "emend's results against themselves: exit 0, gate 0" eval '[ "$RC" = 0 ] && grep -q -E "; gate 0$" "$RUN/identity"'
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
  run "$RUN/stage-files" bash -c 'cd "$1" && find . -type f | sed "s#^\./##" | LC_ALL=C sort' _ "$STAGE"
  check "the stage holds the set's $N_GEN_FILES files and the two scripts" same "$(wc -l <"$RUN/stage-files" | tr -d ' ')" "$((N_GEN_FILES + 2))"
  check "every staged file is mode 600 and every staged directory 700" eval '[ "$(find "$STAGE" -type f ! -perm 600 | wc -l)" = 0 ] && [ "$(find "$STAGE" -type d ! -perm 700 | wc -l)" = 0 ]'
  SHOW="(cd <stage> && find . -type f ! -name excel-check-open.ps1 ! -name excel-check-compare.py | sort | xargs sha256sum)"
  run "$RUN/stage.sha" bash -c 'cd "$1" && find . -type f ! -name excel-check-open.ps1 ! -name excel-check-compare.py | LC_ALL=C sort | xargs sha256sum' _ "$STAGE"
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
  for f in scripts/excel-check-open.ps1 scripts/excel-check-compare.py scripts/excel-check-compare-test.py tools/excel-set/src/main.rs tools/excel-set/src/m11.rs tools/excel-set/src/m11/items.rs tools/excel-set/src/m11/unit.rs tools/excel-set/src/m11/tests.rs tools/excel-set/Cargo.toml crates/emend-calc/src/eval.rs; do
    git show "$TOP:$f" >"$RUN/scan-file"
    check "$f: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$RUN/scan-file")" = 0 ] && ! grep -q -F "$EMDASH" "$RUN/scan-file" && ! grep -q -F "/home/" "$RUN/scan-file" && ! grep -q -E "$EMAIL_RE" "$RUN/scan-file"'
  done
  for f in manifest.tsv edits.tsv cases.tsv results-emend.txt checklist.txt carried.tsv; do
    check "the stage's $f: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$STAGE/$f")" = 0 ] && ! grep -q -F "$EMDASH" "$STAGE/$f" && ! grep -q -F "/home/" "$STAGE/$f" && ! grep -q -E "$EMAIL_RE" "$STAGE/$f"'
  done
  for f in "$SELF" "$LOVALUES"; do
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
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=target --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=target --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo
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
