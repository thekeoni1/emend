#!/usr/bin/env bash
# Milestone 11 part 6 P4 (specs/0066-excel-check-and-release-0-3-0.md,
# "The release texts and the manifests (P4)", planning's rulings O and P),
# the run of the release texts, the manifests and the packaging dry run. It
# pushes nothing and changes nothing in the repository: it reads <repo> and
# the corpus, and writes under <run> and the one phase target (ruling P 10).
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m11p6-p4-run.sh gate <head> <corpus>
#
# It covers: the environment line; the thirteen commits on the Excel record
# (30f2861) and what each holds, the two doc commits by rule GN; the gate on
# both targets; the tests by count on both targets; emend's docs with
# warnings denied, with no feature, each feature alone and every feature,
# and emend-calc's; the msrv check of both crates (T14); the example run on
# a fictional control; the public items of emend-calc (T15, ruling P 1); the
# text checks (the snippets, the markers, the records cited); the sizes at
# HEAD (ruling P 6); the whole-workbook totals by producer at HEAD, by count
# alone (ruling P 5); the packaging commands 1 to 4 of note G in an archive
# of HEAD (ruling P 8: the run stops if a line shows a request naming
# emend-calc); the text scans, the privacy scan, the tree clean at the start
# and the end; the phase target's size.
#
# Changes after the first dry run (ruling Q 8), each named here:
# Q 2: the commits are those on the Excel record's commit 30f2861 up to
#   the Q 2 and Q 3 to Q 6 commits (16), with their subjects and files.
# Q 3: the run measures the Excel-written cells refused (marker
#   excel_refused) and passes it to texts.py, which proves agree +
#   differ + kept + refused = read.
#
# Changes for the logged run (ruling R 3), each named here:
# R 3: the commit list grows by the ruling R doc commit and the commit
#   that fills the markers (18), with GN for the doc commit; texts.py
#   reads the markers in the texts before that commit and proves each
#   text at HEAD is that text with this run's figures and the date. A
#   figure that differs from its text is a FINDING and the run stops.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script; "# info: ..." gates nothing. The roots <run>, <phase>, <repo>,
# <corpus>, <target-root> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m11p6-p4-run.sh gate <head> <corpus>"
[ "$#" -eq 3 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p6-p4
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$PHASE/target"
mkdir -p "$TARGET" || exit 2
SELF=$(readlink -f "$0")
readonly TEXTS=$PHASE/scripts/texts.py
readonly I686=i686-unknown-linux-musl
cd "$REPO" || exit 2

readonly BASE=30f2861
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly SUBJECTS=(
  "M11 part 6 P4: commit planning docs (0066 ruling O; ROADMAP)"
  "M11 part 6 P4: commit planning docs (0066 ruling P)"
  "M11 part 6 P4: the module texts state what Excel did not read (0066 M 1 to M 3)"
  "M11 part 6 P4: emend's docs build with no feature (0066 P4, the crate documents)"
  "M11 part 6 P4: emend-calc's five modules with no public item made private (0066 P 1)"
  "M11 part 6 P4: emend-calc states Rust 1.89, and the msrv check covers it (0066 A 11, T14)"
  "M11 part 6 P4: emend and emend-calc read 0.3.0; emend-calc's package fields, README and licences (0066 P4)"
  "M11 part 6 P4: the example recalculate, packaged with emend-calc (0066 P 7)"
  "M11 part 6 P4: the README for 0.3.0 (0066 P4, rulings P 1, P 4 to P 7)"
  "M11 part 6 P4: docs/calculation.md, the page on formula calculation (0066 P4, rulings P 1, P 3, P 4)"
  "M11 part 6 P4: docs/measurements.md and docs/autofit.md for 0.3.0 (0066 P4, rulings P 5, P 6)"
  "M11 part 6 P4: the crate documents of emend and emend-calc agree with the README (0066 P4, ruling P 1)"
  "M11 part 6 P4: the CHANGELOG's entries for 0.3.0, under Unreleased (0066 P4, ruling P 9)"
  "M11 part 6 P4: commit planning docs (0066 ruling Q)"
  "M11 part 6 P4: the example binds its two counts and prints them by name (0066 Q 2)"
  "M11 part 6 P4: the texts give the refused cells and the formulas Excel does not load as the records do (0066 Q 3 to Q 6)"
  "M11 part 6 P4: commit planning docs (0066 ruling R)"
  "M11 part 6 P4: the texts carry the measured figures and the CHANGELOG its date (0066 R 1, R 2)"
)
readonly WANT_COUNT=18
readonly FILES=(
  "ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "
  "specs/0066-excel-check-and-release-0-3-0.md "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/value.rs "
  "crates/emend/src/package.rs "
  "crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/functions.rs "
  ".github/workflows/msrv.yml README.md crates/emend-calc/Cargo.toml scripts/check.sh scripts/msrv.sh "
  "Cargo.lock crates/emend-calc/Cargo.toml crates/emend-calc/LICENSE-APACHE crates/emend-calc/LICENSE-MIT crates/emend-calc/README.md crates/emend/Cargo.toml "
  "crates/emend-calc/Cargo.toml crates/emend-calc/README.md crates/emend-calc/examples/recalculate.rs "
  "README.md "
  "docs/calculation.md "
  "docs/autofit.md docs/measurements.md "
  "crates/emend-calc/src/lib.rs crates/emend/src/lib.rs "
  "CHANGELOG.md "
  "specs/0066-excel-check-and-release-0-3-0.md "
  "README.md crates/emend-calc/README.md crates/emend-calc/examples/recalculate.rs "
  "README.md docs/calculation.md docs/measurements.md "
  "specs/0066-excel-check-and-release-0-3-0.md "
  "CHANGELOG.md README.md docs/calculation.md docs/measurements.md "
)
readonly GN1="specs/0066-excel-check-and-release-0-3-0.md 801489ace1ff6326b96c8daaae908ebf77606f2c37e08fcbf943fd4f7358e622|ROADMAP.md 7316acbb06e97680280016da22d085f0656d424fa9bef04088121072bf094cd5"
readonly GN2="specs/0066-excel-check-and-release-0-3-0.md 561c9d9e3b8b19722b4ce04e9d01d95b736ad39ba1f1f101d75793b0a18c0dd6"
readonly GN17="specs/0066-excel-check-and-release-0-3-0.md 7c0a2e6c24badd04eb61c5f8b10ff7d74c6ec8140466e05a27bb072ba5874a4d"
readonly GN14="specs/0066-excel-check-and-release-0-3-0.md 6e71bb3d7fe8d9cd444663834d78962750b96c8e48a5ca8f029a135281cc1c63"
readonly WANT_PASSED=2071
readonly WANT_OKLINES=59
readonly CALC_TESTS=230
readonly WANT_BOOKS=39
readonly CEILING=458752
readonly ZIPXML_WAS=533216
readonly FEATURES="dates rowcol metadata rules tables comments richtext sheetprops images read copy charts refs numfmt autofit cache"
readonly PRIVATE_MODS="aggregate criteria lookup numeric text"
readonly CONTROL1=tools/calc-survey/tests/fixtures/recalc-control-1.xlsx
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
# quiet: as run, but the output is not printed (a long listing); its line
# count and its last lines are.
quiet() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*} (output to a file, not printed whole: $(basename "$f"))"
  "$@" >"$f" 2>&1
  RC=$?
  note "exit $RC; $(wc -l <"$f" | tr -d ' ') lines; the last 5:"
  tail -n 5 "$f" | sed 's/^/#   /'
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
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
passed_sum() { grep -o -E '^test result: ok\. [0-9]+ passed' "$1" | awk '{ s += $4 } END { print s + 0 }'; }
ok_lines() { grep -c '^test result: ok' "$1"; }
calc_lib_count() { awk '/Running unittests src\/lib.rs .*emend_calc-/ { f = 1; next } f && /^test result: ok\./ { print $4; exit }' "$1"; }
prop_shared() { [ "$1" = shared ]; }
keep_one() { [ "$1" = 1 ]; }
tot() { awk -F '\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print 0 }' "$1"; }
totsum() { awk -F '\t' -v p="$2" '$1 == "total" && index($2, p) == 1 { s += $3 } END { print s + 0 }' "$1"; }

header() {
  note "M11 part 6 P4, run log (specs/0066-excel-check-and-release-0-3-0.md, rulings O and P)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p6-p4"
  note "root: <target-root> stands for <phase>/target, the one target of the phase (ruling P 10)"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names; read by calc-survey alone"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p6-p4-run.sh gate $HEAD_ARG <corpus>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "the helper <phase>/scripts/${TEXTS##*/}, sha256 $(sha256sum <"$TEXTS" | cut -d' ' -f1), as run:"
  sed 's/^/#     /' "$TEXTS"
  note "## the environment line: the root's mount propagation and the keepalive"
  SHOW="findmnt -no PROPAGATION /"
  run "$RUN/propagation" findmnt -no PROPAGATION /
  check "the root's mount propagation is shared" prop_shared "$(cat "$RUN/propagation")"
  accept "the same check refuses private" not prop_shared private
  SHOW="pgrep -fc '^/usr/bin/sleep 2147483647\$'"
  run "$RUN/keepalive" pgrep -fc '^/usr/bin/sleep 2147483647$'
  check "the keepalive count is 1" keep_one "$(cat "$RUN/keepalive")"
  accept "the same check refuses 2" not keep_one 2
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version; rustc +1.89 --version'
  note "info: the phase target's size at the start: $(du -sb "$TARGET" | cut -f1) bytes"
}

commits() {
  note "## HEAD and the commits on $BASE (the Excel record)"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
  check "the base is the Excel record's commit" same "$(git log -1 --format=%s "$BASE")" "M11 part 6 record: the Excel check of Milestone 11, round 2's returned files, checks"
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
    check "commit $((i + 1)) ($s) message: no line but the trailer is a name, a colon and a space" same "$(grep -c -E '^[A-Za-z-]+: ' "$RUN/msg-$i")" 1
  done
  local pair f h n
  for n in 1 2 14 17; do
    case $n in
      1) IFS='|' read -r -a pair <<<"$GN1" ;;
      2) IFS='|' read -r -a pair <<<"$GN2" ;;
      14) IFS='|' read -r -a pair <<<"$GN14" ;;
      17) IFS='|' read -r -a pair <<<"$GN17" ;;
    esac
    for f in "${pair[@]}"; do
      h=${f##* }; f=${f% *}
      check "commit $n names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[$((n - 1))]}" "$f"
      check "and that blob is the one planning named" same "$(git show "${LIST[$((n - 1))]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
    done
  done
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[0]}" README.md
  SHOW="git diff $BASE HEAD -- Cargo.lock"
  run "$RUN/lock-diff" git diff "$BASE" "$TOP" -- Cargo.lock
  check "the lock changes in the two versions alone (4 changed lines)" same "$(grep -c -E '^[-+]version = ' "$RUN/lock-diff"):$(grep -c -E '^[-+][^-+]' "$RUN/lock-diff")" "4:4"
  SHOW="git show HEAD:crates/emend-calc/Cargo.toml"
  run "$RUN/calc-manifest" git show "$TOP:crates/emend-calc/Cargo.toml"
  check "emend-calc reads 0.3.0, has no publish = false, depends on emend 0.3.0 by version and path, and states rust-version 1.89" eval 'grep -q -x "version = \"0.3.0\"" "$RUN/calc-manifest" && ! grep -q "^publish" "$RUN/calc-manifest" && grep -q -F "emend = { version = \"0.3.0\", path = \"../emend\"," "$RUN/calc-manifest" && grep -q -x "rust-version = \"1.89\"" "$RUN/calc-manifest"'
  check "emend reads 0.3.0" grep -q -x 'version = "0.3.0"' <(git show "$TOP:crates/emend/Cargo.toml")
  check "emend-calc's licence files are the root's, byte for byte" eval 'cmp -s <(git show "$TOP:LICENSE-MIT") <(git show "$TOP:crates/emend-calc/LICENSE-MIT") && cmp -s <(git show "$TOP:LICENSE-APACHE") <(git show "$TOP:crates/emend-calc/LICENSE-APACHE")'
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the tests by count, both targets"
  local tgt targs
  for tgt in host "$I686"; do
    targs=""; [ "$tgt" = host ] || targs="--target $tgt"
    SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked --workspace --all-features $targs"
    quiet "$RUN/test-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked --workspace --all-features $targs
    check "the workspace's tests on $tgt exit 0: $WANT_OKLINES result lines, $WANT_PASSED passed" same "$RC:$(ok_lines "$RUN/test-$tgt"):$(passed_sum "$RUN/test-$tgt")" "0:$WANT_OKLINES:$WANT_PASSED"
    check "emend-calc's library tests on $tgt: $CALC_TESTS passed" same "$(calc_lib_count "$RUN/test-$tgt")" "$CALC_TESTS"
    check "no test line on $tgt says FAILED" same "$(grep -c 'FAILED' "$RUN/test-$tgt")" 0
  done
}

docs_run() {
  note "## the docs with warnings denied: emend with no feature, each alone, every feature; emend-calc"
  local f
  SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<target-root> cargo doc --locked --no-deps -p emend"
  run "$RUN/doc-none" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend
  check "emend's docs with no feature exit 0" same "$RC" 0
  for f in $FEATURES; do
    SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<target-root> cargo doc --locked --no-deps -p emend --features $f"
    run "$RUN/doc-$f" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend --features "$f"
    check "emend's docs with $f alone exit 0" same "$RC" 0
  done
  SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<target-root> cargo doc --locked --no-deps -p emend --all-features"
  run "$RUN/doc-all" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend --all-features
  check "emend's docs with every feature exit 0" same "$RC" 0
  SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<target-root> cargo doc --locked --no-deps -p emend-calc"
  run "$RUN/doc-calc" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend-calc
  check "emend-calc's docs exit 0" same "$RC" 0
  note "## the public items of emend-calc (T15, ruling P 1), from its docs"
  local m
  for m in $PRIVATE_MODS; do
    check "eval::$m has no page: the module is private" not test -e "$TARGET/doc/emend_calc/eval/$m/index.html"
  done
  accept "the same test finds the page of the public module eval::area" test -e "$TARGET/doc/emend_calc/eval/area/index.html"
  SHOW="the item lists of <target-root>/doc/emend_calc/all.html, by kind and count"
  run "$RUN/all-items" python3 -I -B -c '
import re, sys
s = open(sys.argv[1]).read()
for kind, body in re.findall(r"<h3 id=\"([a-z-]+)\">.*?</h3><ul class=\"all-items\">(.*?)</ul>", s, re.S):
    items = re.findall(r"<a href=\"[^\"]*\">(.*?)</a>", body)
    print(kind, len(items), " ".join(items))
' "$TARGET/doc/emend_calc/all.html"
  check "the kinds and counts are those of note A: structs 23, enums 17, traits 3, functions 11, constants 11" same "$(awk '{ print $1 ":" $2 }' "$RUN/all-items" | tr '\n' ' ')" "structs:23 enums:17 traits:3 functions:11 constants:11 "
}

msrv_run() {
  note "## the msrv check of both crates with Rust 1.89 (T14, ruling P 2)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/msrv.sh"
  quiet "$RUN/msrv" env CARGO_TARGET_DIR="$TARGET" scripts/msrv.sh
  grep -E '^(msrv:|PASS|FAIL)' "$RUN/msrv" | sed 's/^/#   /'
  check "the msrv check exits 0" same "$RC" 0
  check "it passes emend and emend-calc at 1.89, then PASS msrv" same "$(grep -E '^PASS msrv' "$RUN/msrv" | tr '\n' '|')" "PASS msrv emend 1.89|PASS msrv emend-calc 1.89|PASS msrv|"
  check "its sixteen commands each exit 0" same "$(grep -c -E '^msrv: cargo \+1\.89 .*: exit 0' "$RUN/msrv")" 16
}

example_run() {
  note "## the example recalculate on a fictional control (ruling P 7)"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked -p emend-calc --example recalculate"
  run "$RUN/build-example" env CARGO_TARGET_DIR="$TARGET" cargo build --locked -p emend-calc --example recalculate
  check "the example builds" same "$RC" 0
  SHOW="<target-root>/debug/examples/recalculate $CONTROL1 <run>/example-out.xlsx Sheet1 A1 5"
  run "$RUN/example" "$TARGET/debug/examples/recalculate" "$CONTROL1" "$RUN/example-out.xlsx" Sheet1 A1 5
  check "it exits 0 and prints 1 written, 0 kept" same "$RC:$(cat "$RUN/example")" "0:1 written, 0 kept"
  SHOW="python3: the cells A1 and B1 of the output's sheet1.xml"
  run "$RUN/example-cells" python3 -I -B -c '
import re, sys, zipfile
s = zipfile.ZipFile(sys.argv[1]).read("xl/worksheets/sheet1.xml").decode()
print("\n".join(re.findall(r"<c r=\"[AB]1\".*?</c>", s)))
' "$RUN/example-out.xlsx"
  check "A1 holds 5 and B1 its formula A1*3 with the cached value 15" same "$(tr '\n' '|' <"$RUN/example-cells")" '<c r="A1"><v>5</v></c>|<c r="B1"><f>A1*3</f><v>15</v></c>|'
}

size_run() {
  note "## the sizes at HEAD (ruling P 6), i686 musl, profile size, section bytes"
  local SR=$RUN/size p feat
  mkdir -p "$SR"
  for p in "probe-zip-xml xml" "probe-emend-format-write-xml emend,xml" "probe-emend-read-write-xml read" "probe-emend-autofit-write-xml autofit" "probe-emend-readautofit-write-xml autofit"; do
    set -- $p
    SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked -p size-probe --bin $1 --features $2 --profile size --target $I686"
    run "$RUN/build-$1" env CARGO_TARGET_DIR="$TARGET" cargo build --locked -p size-probe --bin "$1" --features "$2" --profile size --target "$I686"
    check "$1 builds" same "$RC" 0
    cp "$TARGET/$I686/size/$1" "$SR/$1"
    SHOW="size -A <run>/size/$1"
    run "$RUN/size-$1" size -A "$SR/$1"
    SECT[$1]=$(total_of "$RUN/size-$1")
    check "the $1 figure was read (digits)" digits "${SECT[$1]:-x}"
  done
  check "probe-zip-xml is the size record's 533216" same "${SECT[probe-zip-xml]:-x}" "$ZIPXML_WAS"
  consumers
  local fmt=${SECT[probe-emend-format-write-xml]:-0}
  VAL[budget]=$(( fmt - ${SECT[probe-zip-xml]:-0} ))
  VAL[under]=$(( CEILING - VAL[budget] ))
  VAL[autofit]=$(( ${SECT[probe-emend-autofit-write-xml]:-0} - fmt ))
  VAL[autofit_read]=$(( ${SECT[probe-emend-readautofit-write-xml]:-0} - ${SECT[probe-emend-read-write-xml]:-0} ))
  VAL[numfmt]=$(( ${SECT[nf-numfmt]:-0} - ${SECT[nf-dates]:-0} ))
  VAL[cache]=$(( ${SECT[k-cache]:-0} - ${SECT[k-core]:-0} ))
  VAL[calc_eval]=$(( ${SECT[c-eval]:-0} - ${SECT[c-lexer]:-0} ))
  VAL[calc_recalc]=$(( ${SECT[c-recalc]:-0} - ${SECT[c-edit]:-0} ))
  note "the core's budget at HEAD: probe-emend-format-write-xml $fmt - probe-zip-xml ${SECT[probe-zip-xml]:-0} = ${VAL[budget]}, ${VAL[under]} under the ceiling $CEILING"
  check "the budget is under the ceiling" [ "${VAL[budget]}" -le "$CEILING" ]
  note "autofit over the core probe: probe-emend-autofit-write-xml ${SECT[probe-emend-autofit-write-xml]:-0} - $fmt = ${VAL[autofit]}"
  note "autofit over a build that has read: probe-emend-readautofit-write-xml ${SECT[probe-emend-readautofit-write-xml]:-0} - probe-emend-read-write-xml ${SECT[probe-emend-read-write-xml]:-0} = ${VAL[autofit_read]}"
  note "numfmt over a build that has dates: numfmt consumer ${SECT[nf-numfmt]:-0} - dates consumer ${SECT[nf-dates]:-0} = ${VAL[numfmt]}"
  note "cache over the core: cache consumer ${SECT[k-cache]:-0} - core consumer without the feature ${SECT[k-core]:-0} = ${VAL[cache]} (the core consumer with the feature on, its calls not linked: ${SECT[k-core-on]:-0})"
  note "emend-calc over emend with refs, without the call recalculate: eval consumer ${SECT[c-eval]:-0} - lexer consumer ${SECT[c-lexer]:-0} = ${VAL[calc_eval]}"
  note "emend-calc over emend with refs, with recalculate: recalc consumer ${SECT[c-recalc]:-0} - edit consumer ${SECT[c-edit]:-0} = ${VAL[calc_recalc]}"
}

# consumers: the numfmt, cache and calc consumers of parts 5 and 6's runs
# (records/logs/m11p5-p3, m11p5-p4b, m11p6-p3b), built from <repo> at HEAD.
consumers() {
  local CP=$RUN/consumers b bin feat
  mkdir -p "$CP/src"
  cp "$REPO/Cargo.lock" "$CP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$CP/rust-toolchain.toml"
  cat >"$CP/Cargo.toml" <<EOT
[package]
name = "p4-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$REPO/crates/emend" }
emend-calc = { path = "$REPO/crates/emend-calc", optional = true }

[features]
dates = ["emend/dates"]
numfmt = ["emend/numfmt"]
cache = ["emend/cache"]
refs = ["emend/refs"]
calc = ["emend/refs", "dep:emend-calc"]

[[bin]]
name = "dates"
path = "src/dates.rs"
required-features = ["dates"]

[[bin]]
name = "numfmt"
path = "src/numfmt.rs"
required-features = ["numfmt"]

[[bin]]
name = "core"
path = "src/core.rs"

[[bin]]
name = "cache"
path = "src/cache.rs"
required-features = ["cache"]

[[bin]]
name = "lexer"
path = "src/lexer.rs"
required-features = ["refs"]

[[bin]]
name = "eval"
path = "src/eval.rs"
required-features = ["calc"]

[[bin]]
name = "edit"
path = "src/edit.rs"
required-features = ["refs"]

[[bin]]
name = "recalc"
path = "src/recalc.rs"
required-features = ["calc"]

EOT
  sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml" >>"$CP/Cargo.toml"
  cat >"$CP/src/dates.rs" <<'EOF'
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
  cat >"$CP/src/numfmt.rs" <<'EOF'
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
  cat >"$CP/src/core.rs" <<'EOF'
//! The core alone: a workbook made from emend's template, A1 set to the
//! number on the command line and B1 to the formula A1*3, written and
//! opened again, B1 set to a value with emend's own call, written again;
//! the output's length printed. Built with and without the feature cache.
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
  cat >"$CP/src/cache.rs" <<'EOF'
//! The core with the feature's calls: the core consumer's workbook, opened
//! again, B1's cached value set beside its formula as a text with a space
//! at its end, C1 given a new formula with its value; the output's length
//! printed.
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
  cat >"$CP/src/edit.rs" <<'EOF'
//! emend with refs, editing: a workbook made from emend's template, A1
//! set to the first number on the command line and B1 to the formula
//! A1*3, written and opened again, A1 then set to the second number with
//! emend's own call, written again; the output's length printed. The
//! recalc consumer is this one with the second edit made through
//! emend-calc's public call.
use std::io::Cursor;

use emend::cells::{CellRef, Value};
use emend::package::Package;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let mut args = std::env::args().skip(1);
    let first: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let second: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(4.0);
    let a1 = CellRef { row: 1, col: 1 };
    let b1 = CellRef { row: 1, col: 2 };
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, a1, Value::Number(first));
    package.set_cell(SHEET, b1, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    package.set_cell(SHEET, a1, Value::Number(second));
    let mut again = Vec::new();
    package.write_to(&mut again).expect("written again");
    println!("{}", again.len());
}
EOF
  cat >"$CP/src/recalc.rs" <<'EOF'
//! emend-calc's public call: the edit consumer's workbook, its second
//! edit made through recalc::recalculate with no date; the cells written,
//! of them unchanged, the first value written, and whether the call set
//! the flag.
use std::io::Cursor;

use emend::cells::{CellRef, Value};
use emend::package::Package;
use emend_calc::recalc::{Edit, Flag, To, recalculate};

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let mut args = std::env::args().skip(1);
    let first: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let second: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(4.0);
    let a1 = CellRef { row: 1, col: 1 };
    let b1 = CellRef { row: 1, col: 2 };
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, a1, Value::Number(first));
    package.set_cell(SHEET, b1, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    let edits = [Edit {
        sheet: "Sheet1".to_string(),
        cell: a1,
        to: To::Number(second),
    }];
    match recalculate(&mut package, &edits, None) {
        Ok(report) => {
            let mut again = Vec::new();
            package.write_to(&mut again).expect("written again");
            let value = report
                .written
                .first()
                .map(|(_, v)| format!("{v:?}"))
                .unwrap_or_default();
            let flag = if report.flag == Flag::Untouched { "untouched" } else { "set" };
            println!("{} {} {value} {flag}", report.written.len(), report.unchanged);
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(3);
        }
    }
}
EOF
  note "the consumers' manifest, as written into <run>/consumers:"
  sed -e "s#$REPO#<repo>#g" "$CP/Cargo.toml" | sed 's/^/#     /'
  local s
  for s in dates numfmt core cache lexer eval edit recalc; do note "src/$s.rs:"; sed 's/^/#     /' "$CP/src/$s.rs"; done
  for b in "nf-dates dates dates" "nf-numfmt numfmt numfmt" "k-core core -" "k-core-on core cache" "k-cache cache cache" "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do
    set -- $b; local key=$1; bin=$2; feat=$3
    if [ "$feat" = - ]; then
      SHOW="(cd <run>/consumers && CARGO_TARGET_DIR=<target-root>/consumers-$key cargo build --offline --bin $bin --profile size --target $I686)"
      run "$RUN/build-$key" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$CP" "$TARGET/consumers-$key" "$bin" "$I686"
    else
      SHOW="(cd <run>/consumers && CARGO_TARGET_DIR=<target-root>/consumers-$key cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
      run "$RUN/build-$key" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$CP" "$TARGET/consumers-$key" "$bin" "$I686" "$feat"
    fi
    check "the $key consumer builds (exit 0, no warning)" eval '[ "$RC" = 0 ] && [ "$(grep -c -E "^warning" "$RUN/build-$key")" = 0 ]'
    cp "$TARGET/consumers-$key/$I686/size/$bin" "$RUN/size/$key" 2>/dev/null
    SHOW="size -A <run>/size/$key"
    run "$RUN/size-$key" size -A "$RUN/size/$key"
    SECT[$key]=$(total_of "$RUN/size-$key")
    check "the $key figure was read (digits)" digits "${SECT[$key]:-x}"
  done
  pairs() { awk '/^name = /{n=$3} /^version = /{print n, $3}' "$1" | sort; }
  SHOW="comm -23 <the consumers' lock's name and version pairs> <the repository's>"
  run "$RUN/lock-pairs" comm -23 <(pairs "$CP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the consumers use is at the repository's locked version (the one other pair is p4-size)" same "$(cat "$RUN/lock-pairs")" '"p4-size" "0.0.0"'
  SHOW="<run>/size/nf-numfmt 45000 'dddd, mmmm d, yyyy'"
  run "$RUN/nf-run" "$RUN/size/nf-numfmt" 45000 'dddd, mmmm d, yyyy'
  check "the i686 numfmt consumer runs: 2023-3-15 and Wednesday, March 15, 2023" same "$RC:$(tr '\n' '|' <"$RUN/nf-run")" "0:2023-3-15|Wednesday, March 15, 2023|"
  SHOW="<run>/size/c-eval '1+2&\"x\"'"
  run "$RUN/eval-run" "$RUN/size/c-eval" '1+2&"x"'
  check "the i686 evaluator consumer runs: the text's length 7 and the value 3x" same "$RC:$(tr '\n' ' ' <"$RUN/eval-run")" "0:7 3x "
  SHOW="<run>/size/c-recalc 2 4"
  run "$RUN/recalc-run" "$RUN/size/c-recalc" 2 4
  check "the i686 recalc consumer runs the public call: one cell written, none unchanged, 12, the flag untouched" same "$RC:$(tr '\n' ' ' <"$RUN/recalc-run")" "0:1 0 Number(12.0) untouched "
  SHOW="<run>/size/k-cache 2"
  run "$RUN/k-run" "$RUN/size/k-cache" 2
  check "the i686 cache consumer runs: exit 0 and a length (digits)" eval '[ "$RC" = 0 ] && digits "$(tr -d "\n" <"$RUN/k-run")"'
}

corpus_run() {
  note "## the whole-workbook totals by producer at HEAD (ruling P 5), by count alone"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$RUN/build-survey" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  local W=$RUN/whole.txt
  echo "\$ <target-root>/release/calc-survey --whole <corpus> (output to <run>/whole.txt; its total and summary lines below)"
  "$TARGET/release/calc-survey" --whole "$CORPUS" >"$W" 2>"$RUN/whole.err"
  RC=$?
  note "exit $RC; $(wc -l <"$W" | tr -d ' ') lines; stderr lines $(wc -l <"$RUN/whole.err" | tr -d ' ')"
  check "--whole exits 0 with nothing on stderr" same "$RC:$(bytes_of "$RUN/whole.err")" "0:0"
  grep -E '^(total|summary)	' "$W" | sed 's/^/#   /'
  check "every line is a total, a summary or a function line of counts and keys (no cell position)" same "$(awk -F '\t' '$1 != "total" && $1 != "summary" && $1 != "function" && $1 != "workbook" && $1 !~ /^[0-9a-f]{12}$/' "$W" | wc -l | tr -d ' ')" 0
  VAL[excel_read]=$(tot "$W" by.whole.excel.read)
  VAL[excel_agree]=$(totsum "$W" by.whole.excel.agree.)
  VAL[excel_differ]=$(tot "$W" by.whole.excel.differ)
  VAL[excel_kept]=$(tot "$W" by.whole.excel.kept)
  VAL[excel_refused]=$(totsum "$W" by.whole.excel.refused.)
  check "the Excel-written cells refused are the two name_area cells of ruling Q 3 (2, all name_area)" same "${VAL[excel_refused]}:$(tot "$W" by.whole.excel.refused.name_area)" "2:2"
  VAL[all_read]=$(( $(tot "$W" by.whole.excel.read) + $(tot "$W" by.whole.other.read) + $(tot "$W" by.whole.absent.read) ))
  VAL[all_agree]=$(( $(totsum "$W" by.whole.excel.agree.) + $(totsum "$W" by.whole.other.agree.) + $(totsum "$W" by.whole.absent.agree.) ))
  VAL[all_differ]=$(( $(tot "$W" by.whole.excel.differ) + $(tot "$W" by.whole.other.differ) + $(tot "$W" by.whole.absent.differ) ))
  note "the workbooks Excel wrote: read ${VAL[excel_read]}, agree ${VAL[excel_agree]}, differ ${VAL[excel_differ]}, kept ${VAL[excel_kept]}, refused $(totsum "$W" by.whole.excel.refused), stale $(tot "$W" by.whole.excel.stale)"
  note "all workbooks: read ${VAL[all_read]}, agree ${VAL[all_agree]}, differ ${VAL[all_differ]}"
  check "the Excel-written figures add up: read = agree + differ + kept + refused + stale" same "${VAL[excel_read]}" "$(( VAL[excel_agree] + VAL[excel_differ] + VAL[excel_kept] + $(totsum "$W" by.whole.excel.refused) + $(tot "$W" by.whole.excel.stale) ))"
  check "the Excel-written cells that differ are the three merged-range cells of ruling G 3 (3)" same "${VAL[excel_differ]}" 3
  check "the cells read in all are the survey's 263528" same "${VAL[all_read]}" 263528
}

packaging_run() {
  note "## the packaging dry run (note G, ruling P 8), in an archive of HEAD"
  local A=$RUN/arch
  mkdir -p "$A"
  SHOW="git archive HEAD | tar -x -C <run>/arch"
  run "$RUN/arch-out" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$TOP" "$A"
  check "the archive is written" same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root> cargo package -p emend --list --offline)"
  run "$RUN/pkg-1" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$A" "$TARGET"
  check "command 1 exits 0" same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root> cargo package -p emend-calc --list --offline)"
  run "$RUN/pkg-2" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend-calc --list --offline' _ "$A" "$TARGET"
  note "command 2 exit status: $RC"
  check "command 2 lists the example, the README, the two licences and Cargo.toml" eval 'grep -q -x examples/recalculate.rs "$RUN/pkg-2" && grep -q -x README.md "$RUN/pkg-2" && grep -q -x LICENSE-MIT "$RUN/pkg-2" && grep -q -x LICENSE-APACHE "$RUN/pkg-2" && grep -q -x Cargo.toml "$RUN/pkg-2"'
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root> cargo package -p emend -p emend-calc --offline)"
  run "$RUN/pkg-3" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend -p emend-calc --offline' _ "$A" "$TARGET"
  note "command 3 exit status: $RC"
  note "info: command 3's lines that show how emend-calc's verification reads emend (Packaging, Verifying, Compiling emend, Updating, Locking):"
  grep -E '^ *(Packaging|Packaged|Verifying|Compiling emend|Updating|Locking|Downloading|Downloaded)' "$RUN/pkg-3" | sed 's/^/#   /'
  check "no offline command shows a request (no Updating, Downloading or Downloaded line)" same "$(cat "$RUN/pkg-1" "$RUN/pkg-2" "$RUN/pkg-3" | grep -c -E '^ *(Updating|Downloading|Downloaded) ')" 0
  SHOW="(cd <run>/arch && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=<target-root> cargo publish -p emend --dry-run)"
  run "$RUN/pkg-4" bash -c 'cd "$1" && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR="$2" cargo publish -p emend --dry-run' _ "$A" "$TARGET"
  note "command 4 exit status: $RC"
  if grep -q -F 'emend-calc' "$RUN/pkg-4"; then
    bad "command 4 prints no line naming emend-calc (ruling P 8: the run stops here)"
    STOPPED=1
    return 1
  fi
  ok "command 4 prints no line naming emend-calc (ruling P 8)"
  check "command 4 exits 0 with one 'Packaging emend v0.3.0'" same "$RC:$(grep -c -F 'Packaging emend v0.3.0 ' "$RUN/pkg-4")" "0:1"
  note "info: command 4's warning lines:"
  grep -E '^warning' "$RUN/pkg-4" | sed 's/^/#   /'
}

texts_run() {
  note "## the texts (ruling P 3 to P 7): the snippets, the markers and their measured figures, the records cited"
  local k
  : >"$RUN/values"
  for k in budget under numfmt autofit autofit_read cache calc_eval calc_recalc excel_read excel_agree excel_differ excel_kept excel_refused all_read all_agree all_differ; do
    printf '%s\t%s\n' "$k" "${VAL[$k]:-none}" >>"$RUN/values"
  done
  local B=$RUN/before f
  mkdir -p "$B/docs" "$B/crates/emend-calc"
  for f in README.md docs/calculation.md docs/measurements.md docs/autofit.md CHANGELOG.md crates/emend-calc/README.md; do
    git show "$TOP~1:$f" >"$B/$f"
  done
  note "the texts before the fill are those of HEAD~1 ($(git rev-parse --short=7 "$TOP~1")), written into <run>/before"
  SHOW="python3 -I -B <phase>/scripts/texts.py <repo> <run>/values <run>/before"
  run "$RUN/texts" python3 -I -B "$TEXTS" "$REPO" "$RUN/values" "$RUN/before"
  local nf
  nf=$(grep -c '^finding ' "$RUN/texts")
  if [ "$nf" != 0 ]; then
    finding "$nf text(s) carry a figure that differs from this run's (ruling R 3: the run stops)"
    return 1
  fi
  check "the text checks exit 0" same "$RC" 0
  sed -E 's/^excel_refused\t.*/excel_refused\t1/' "$RUN/values" >"$RUN/ctl-values"
  python3 -I -B "$TEXTS" "$REPO" "$RUN/ctl-values" "$RUN/before" >"$RUN/ctl-texts" 2>&1
  accept "the same checks refuse a planted refused count of 1: the sum fails and the texts that carry it are findings (exit 1)" same "$?:$(grep -c '^no agree + differ + kept + refused = read' "$RUN/ctl-texts"):$(grep -c -E '^finding [^:]+: a figure' "$RUN/ctl-texts")" "1:1:3"
  note "info: the markers stand until the commit after this dry run's stop writes them (ruling P 9 and the stop)"
}

scans() {
  note "## the text scans, the privacy scan, the end"
  local f
  for f in "$SELF" "$TEXTS"; do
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
  SHOW="git grep -n -E '/home/' HEAD -- crates tools docs README.md CHANGELOG.md"
  run "$RUN/home-paths" git grep -n -E '/home/' "$TOP" -- crates tools docs README.md CHANGELOG.md
  check "no absolute home path in crates, tools or the texts at HEAD (exit 1, no output)" same "$RC:$(bytes_of "$RUN/home-paths")" "1:0"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=arch --exclude-dir=size --exclude-dir=consumers"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=arch --exclude-dir=size --exclude-dir=consumers
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
  note "info: the phase target's size at the end: $(du -sb "$TARGET" | cut -f1) bytes; the run directory's: $(du -sb "$RUN" | cut -f1) bytes"
}

main() {
  declare -gA SECT=() VAL=()
  STOPPED=0
  header
  commits || return 1
  gate_run
  tests_run
  docs_run
  msrv_run
  example_run
  size_run
  corpus_run
  texts_run || { note "the run stops here (ruling R 3)"; return 1; }
  packaging_run || { note "the run stops here (ruling P 8)"; return 1; }
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TARGET#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
