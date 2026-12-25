#!/usr/bin/env bash
# Milestone 12 part 4 P4 (specs/0071-excel-check-and-release-0-4-0.md,
# planning's rulings W 6, X 6 and Z 3): the release run of 0.4.0. Made from the release
# driver of 0.3.0 (records/logs/m11p6-p4/m11p6-p4-run.sh), whose steps it
# holds. It pushes nothing and changes nothing in the repository: it reads
# <repo> and the corpus, and writes under <run>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m12p4-p4-run.sh dry|logged <head>
#
# It covers: the commits on 59d5e63 and what each holds; the gate on both
# targets; the tests by count on both targets; emend's docs with warnings
# denied, with no feature, each alone and every feature, and emend-calc's,
# with its public items; the msrv check of both crates; the example on a
# fictional control; the sizes at the release's manifests; the counts over
# the 39; the three Excel rounds read again with the code at HEAD, and from
# them the cases of each of the 141 functions (ruling W 3, functions.py),
# with the page's rows checked against them; the packaging of both crates in
# an archive of HEAD; the documents against their records (texts.py); the
# committed files the pages cite, byte for byte; and the text scans and the
# privacy scan. It leaves the ironcalc comparison out (ruling X 6): that ran
# alone, and the pages are checked against its committed record.
#
# Five lanes run side by side: the gate and the tests; privacy; the sizes;
# msrv; the survey, the docs and the packaging. Each lane that builds has
# its own build directory under <run> and 3 jobs. Each writes a file, and the
# files are put into the log whole, one after another. The checks of the
# documents need the lanes' figures and follow them.
#
# A size or a count that is not the one the pages cite is a FINDING (ruling
# W 6). The run goes on after one, so that one run shows them all.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report; "# info: ..." gates
# nothing. The roots <run>, <phase>, <repo>, <corpus>, <work> and <home>
# stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m12p4-p4-run.sh dry|logged <head>"
[ "$#" -eq 2 ] && { [ "$1" = dry ] || [ "$1" = logged ]; } || { echo "$USAGE" >&2; exit 2; }
MODE=$1
HEAD_ARG=$2
readonly CORPUS=$HOME/emend-testing/corpus
readonly WORK=$HOME/emend-testing/work
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m12p4-p4
RUN=${RUN_DIR:?RUN_DIR names the run directory}
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
# Each lane that builds sets its own.
TARGET=$RUN/target-none
SELF=$(readlink -f "$0")
readonly SCRIPTS=$PHASE/scripts
readonly NOTE=$PHASE/design-note.md
readonly NOTE_SHA=610f4755c4cd7425050ee45cffad6d245daa69633e9e65d7023bf98da6d0ba6c
readonly HELPERS="functions.py texts.py apply-docs.py"
export CARGO_BUILD_JOBS=3
readonly I686=i686-unknown-linux-musl
cd "$REPO" || exit 2

readonly BASE=59d5e63
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly SUBJECTS=(
  "M12 part 4: commit planning docs (0071 ruling W)"
  "M12 part 4 P4: four survey comments name the crate's list (0071 W 5, E 4)"
  "M12 part 4 P4: the ironcalc record script says what the corpus chose (0071 W 2, V 6)"
  "M12 part 4 P4: emend and emend-calc read 0.4.0 (0071 W 5)"
  "M12 part 4 P4: the README for 0.4.0 (0071 W 5)"
  "M12 part 4 P4: docs/calculation.md for 0.4.0 (0071 W 3 to W 5)"
  "M12 part 4 P4: docs/measurements.md and docs/autofit.md for 0.4.0 (0071 W 5)"
  "M12 part 4 P4: the crate documents of emend-calc for 0.4.0 (0071 W 5)"
  "M12 part 4 P4: the CHANGELOG's 0.4.0 section, dated 2026-12-26 (0071 W 5)"
  "M12 part 4 P4: the pages cite the ironcalc rerun at d9a9cb5 (0071 W 7)"
  "M12 part 4: commit planning docs (0071 ruling X)"
  "M12 part 4 P4: the record's title and the comparisons' bullet (0071 X 3)"
  "M12 part 4 P4 record: the ironcalc rerun, the dry run, the cases by function"
  "M12 part 4 P4: the pages at the 0.4.0 manifests' sizes, the rerun (0071 X 5)"
  "M12 part 4: commit planning docs (0071 rulings Y and Z)"
)
readonly WANT_COUNT=${#SUBJECTS[@]}
readonly FILES=(
  "specs/0071-excel-check-and-release-0-4-0.md "
  "tools/calc-survey/src/compare/tests.rs tools/calc-survey/src/compare/whole.rs tools/calc-survey/src/compare/whole/tests.rs "
  "scripts/compare-ironcalc-record.py "
  "Cargo.lock crates/emend-calc/Cargo.toml crates/emend/Cargo.toml "
  "README.md "
  "docs/calculation.md "
  "docs/autofit.md docs/measurements.md "
  "crates/emend-calc/README.md crates/emend-calc/src/lib.rs "
  "CHANGELOG.md "
  "CHANGELOG.md README.md docs/measurements.md "
  "specs/0071-excel-check-and-release-0-4-0.md "
  "CHANGELOG.md scripts/compare-ironcalc-record.py "
  "records/compare-ironcalc-2026-12-25-299ff15.md records/logs/m12p4-p4/README.md records/logs/m12p4-p4/dry1-run.log records/logs/m12p4-p4/functions.txt records/logs/m12p4-p4/ironcalc-dry1-replaced.md records/logs/m12p4-p4/ironcalc-run.log "
  "CHANGELOG.md README.md docs/measurements.md "
  "specs/0071-excel-check-and-release-0-4-0.md "
)
readonly GN1="specs/0071-excel-check-and-release-0-4-0.md 0f873ed9a194010d375597341869e8fad03594e8c90cfa5af5b35c88b1c8652b"
readonly GN11="specs/0071-excel-check-and-release-0-4-0.md 751d08545bc3cde68e1031dcd2a5f99184ffc14c1d1b2c892272cb5be4dca854"
readonly GN15="specs/0071-excel-check-and-release-0-4-0.md 60a06d11b9f1bc65566696ca2b87b3d0b3f43947a71b0af6be46dc5327fed1b6"
readonly RECORD=records/logs/m12p4-p4
readonly IC_RECORD=records/compare-ironcalc-2026-12-25-299ff15.md
# The tests: 2071 of 0.3.0's run (records/logs/m11p6-p4/run.log), and the
# test functions added since by git grep: emend-calc 230 to 352, calc-survey
# 110 to 147; 2071 + 122 + 37 = 2230.
readonly WANT_PASSED=2230
readonly WANT_OKLINES=59
readonly CALC_TESTS=352
readonly WANT_BOOKS=39
readonly CEILING=458752
readonly ZIPXML_WAS=533216
readonly FEATURES="dates rowcol metadata rules tables comments richtext sheetprops images read copy charts refs numfmt autofit cache"
readonly PRIVATE_MODS="aggregate criteria lookup numeric text"
# The sizes the pages cite, at the 0.4.0 manifests: measurements.md [34], and
# cache [24].
declare -rA CITED=([budget]=456360 [autofit]=103960 [autofit_read]=53856 [numfmt]=52528 [cache]=11420 [calc_eval]=332940 [calc_recalc]=481428)
# The three rounds, as records/logs/m12p4-p3/m12p4-p3-run.sh reads them:
# each stage, its results file's sha256, where each cases file is taken
# from, and what each read there: read agree differ refused.
readonly R1=$WORK/excel-check-m12-2026-12-19 R2=$WORK/excel-check-m12-2026-12-22-r2 R3=$WORK/excel-check-m12-2026-12-23-r3
declare -rA RESULTS=([1]=round1-results-cases12.txt [2]=round2-results-cases12.txt [3]=round3-results-cases12.txt)
readonly CSV=tools/calc-survey
declare -rA CASES_AT=([1:0068]="698839a:$CSV/cases/0068.txt" [1:0069]="698839a:$CSV/cases/0069.txt" [1:0070]="698839a:$CSV/cases/0070.txt" [2:0068r2]="adaa354:records/logs/m12p4-p2-r2/cases-0068r2.txt" [2:0069]="6c477ab:$CSV/cases/0069.txt" [2:0070]="6c477ab:$CSV/cases/0070.txt" [3:0068r3]="3eacd82:records/logs/m12p4-p2-r3/cases-0068r3.txt" [3:0069r3]="3eacd82:records/logs/m12p4-p2-r3/cases-0069r3.txt" [3:0070r3]="3eacd82:records/logs/m12p4-p2-r3/cases-0070r3.txt")
declare -rA WANT=([1:0068]="387 385 0 0" [2:0068r2]="41 39 0 0" [2:0069]="285 269 0 14" [2:0070]="136 104 21 9" [3:0068r3]="20 18 0 0" [3:0069r3]="30 25 0 3" [3:0070r3]="22 16 4 0")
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
  note "M12 part 4 P4, run log (specs/0071-excel-check-and-release-0-4-0.md, ruling W 6)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>; <run>/target-<lane> are the lanes' build directories"
  note "root: <phase> stands for <home>/.cache/emend-build/m12p4-p4"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the private corpus; read by calc-survey alone"
  note "root: <work> stands for <home>/emend-testing/work, where the three rounds' stages are"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m12p4-p4-run.sh $MODE $HEAD_ARG"
  note "cargo's jobs in each lane that builds: $CARGO_BUILD_JOBS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  local h
  for h in $HELPERS; do
    note "the helper <phase>/scripts/$h, sha256 $(sha256sum <"$SCRIPTS/$h" | cut -d' ' -f1), as run:"
    sed 's/^/#     /' "$SCRIPTS/$h"
  done
  check "the note is the one ruling W accepts (sha256 ${NOTE_SHA:0:8}...)" same "$(sha256sum <"$NOTE" | cut -d' ' -f1)" "$NOTE_SHA"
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
  local free
  free=$(df -B1 --output=avail "$PHASE" | tail -n 1 | tr -d ' ')
  note "free space of the file system holding <phase>: $free bytes"
  check "at least 40 GiB free before building" [ "$free" -ge $((40 * 1024 * 1024 * 1024)) ]
}

commits() {
  note "## HEAD and the commits on $BASE (ruling V's doc commit)"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
  check "the base is ruling V's doc commit" same "$(git log -1 --format=%s "$BASE")" "M12 part 4: commit planning docs (0071 ruling V)"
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
  for n in 1 11 15; do
    case $n in 1) IFS='|' read -r -a pair <<<"$GN1" ;; 11) IFS='|' read -r -a pair <<<"$GN11" ;; 15) IFS='|' read -r -a pair <<<"$GN15" ;; esac
    for f in "${pair[@]}"; do
      h=${f##* }; f=${f% *}
      check "commit $n names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[$((n - 1))]}" "$f"
      check "and that blob is the one planning named" same "$(git show "${LIST[$((n - 1))]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
    done
  done
  local x
  while IFS= read -r x; do
    check "the record commit's message holds the sha256 of $x" grep -q -x "  $(git show "${LIST[12]}:$x" | sha256sum | cut -d' ' -f1)" "$RUN/msg-12"
    check "HEAD holds $x as that commit has it, but the README, which a later record may extend" eval '[ "${x##*/}" = README.md ] || cmp -s <(git show "${LIST[12]}:$x") <(git show "$TOP:$x")'
  done <"$RUN/files-12"
  for x in dry1-run.log functions.txt ironcalc-run.log ironcalc-dry1-replaced.md; do
    check "the README of $RECORD names $x with its sha256, once" same "$(grep -F "| $x |" "$RECORD/README.md" | grep -c -F "$(sha256sum <"$RECORD/$x" | cut -d' ' -f1)")" 1
  done
  accept "the same count for a name it does not hold is not 1" not same "$(grep -F "| run.txt |" "$RECORD/README.md" | grep -c -F "|")" 1
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$RUN/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is 6f23cdd: nothing is pushed" same "$(git rev-parse 6f23cdd)" "$(cat "$RUN/remote")"
  SHOW="git diff -U0 ${LIST[1]:0:7}^ ${LIST[1]:0:7}"
  run "$RUN/comments" git diff -U0 "${LIST[1]}^" "${LIST[1]}"
  check "the survey's commit changes comment lines alone" same "$(grep -E '^[-+]' "$RUN/comments" | grep -v -E '^(---|\+\+\+) ' | grep -c -v -E '^[-+] *//')" 0
  SHOW="git diff --stat $BASE HEAD -- <the code: crates and tools, less manifests, READMEs, lib.rs and that commit's three files>"
  run "$RUN/code-diff" git diff --stat "$BASE" "$TOP" -- crates tools ':!*.toml' ':!*.md' ':!crates/emend-calc/src/lib.rs' ':!tools/calc-survey/src/compare'
  check "no other source file changed" same "$(bytes_of "$RUN/code-diff")" 0
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[0]}" README.md
  SHOW="git diff $BASE HEAD -- Cargo.lock"
  run "$RUN/lock-diff" git diff "$BASE" "$TOP" -- Cargo.lock
  check "the lock changes in the two versions alone (4 changed lines)" same "$(grep -c -E '^[-+]version = ' "$RUN/lock-diff"):$(grep -c -E '^[-+][^-+]' "$RUN/lock-diff")" "4:4"
  SHOW="git show HEAD:crates/emend-calc/Cargo.toml"
  run "$RUN/calc-manifest" git show "$TOP:crates/emend-calc/Cargo.toml"
  check "emend-calc reads 0.4.0, has no publish = false, depends on emend 0.4.0 by version and path, and states rust-version 1.89" eval 'grep -q -x "version = \"0.4.0\"" "$RUN/calc-manifest" && ! grep -q "^publish" "$RUN/calc-manifest" && grep -q -F "emend = { version = \"0.4.0\", path = \"../emend\"," "$RUN/calc-manifest" && grep -q -x "rust-version = \"1.89\"" "$RUN/calc-manifest"'
  check "emend reads 0.4.0" grep -q -x 'version = "0.4.0"' <(git show "$TOP:crates/emend/Cargo.toml")
  check "emend-calc's licence files are the root's, byte for byte" eval 'cmp -s <(git show "$TOP:LICENSE-MIT") <(git show "$TOP:crates/emend-calc/LICENSE-MIT") && cmp -s <(git show "$TOP:LICENSE-APACHE") <(git show "$TOP:crates/emend-calc/LICENSE-APACHE")'
}

gate_run() {
  note "## the gate at HEAD, both targets: steps 1 to 8"
  SHOW="CARGO_TARGET_DIR=<run>/target-gate scripts/check.sh --ci"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh --ci
  check "steps 1 to 8 exit 0" same "$RC" 0
}

privacy_run() {
  note "## the gate's step 9, privacy, and the scan of the commits on $BASE"
  run "$RUN/gate-privacy" scripts/check.sh --only privacy
  check "step 9, privacy, exits 0" same "$RC" 0
  SHOW="scripts/privacy.sh --range $BASE..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE..$TOP"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$RUN/privacy")" "0:PASS privacy"
  check "it scanned $WANT_COUNT commits with 0 findings" grep -q -E "^privacy: $WANT_COUNT commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"
}

nine() {
  check "the gate printed PASS for each of its nine steps, once" same "$(cat "$RUN/gate" "$RUN/gate-privacy" | grep -E "$PASS_RE" | awk '{ print $2 }' | sort | tr '\n' ' ')" "clippy doc fmt host hygiene i686 licences native privacy "
}

tests_run() {
  note "## the tests by count, both targets"
  local tgt targs
  for tgt in host "$I686"; do
    targs=""; [ "$tgt" = host ] || targs="--target $tgt"
    SHOW="CARGO_TARGET_DIR=<run>/target-${LANE} cargo test --locked --workspace --all-features $targs"
    quiet "$RUN/test-$tgt" env CARGO_TARGET_DIR="$TARGET" cargo test --locked --workspace --all-features $targs
    check "the workspace's tests on $tgt exit 0: $WANT_OKLINES result lines, $WANT_PASSED passed" same "$RC:$(ok_lines "$RUN/test-$tgt"):$(passed_sum "$RUN/test-$tgt")" "0:$WANT_OKLINES:$WANT_PASSED"
    check "emend-calc's library tests on $tgt: $CALC_TESTS passed" same "$(calc_lib_count "$RUN/test-$tgt")" "$CALC_TESTS"
    check "no test line on $tgt says FAILED" same "$(grep -c 'FAILED' "$RUN/test-$tgt")" 0
  done
}

docs_run() {
  note "## the docs with warnings denied: emend with no feature, each alone, every feature; emend-calc"
  local f
  SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<run>/target-${LANE} cargo doc --locked --no-deps -p emend"
  run "$RUN/doc-none" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend
  check "emend's docs with no feature exit 0" same "$RC" 0
  for f in $FEATURES; do
    SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<run>/target-${LANE} cargo doc --locked --no-deps -p emend --features $f"
    run "$RUN/doc-$f" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend --features "$f"
    check "emend's docs with $f alone exit 0" same "$RC" 0
  done
  SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<run>/target-${LANE} cargo doc --locked --no-deps -p emend --all-features"
  run "$RUN/doc-all" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend --all-features
  check "emend's docs with every feature exit 0" same "$RC" 0
  SHOW="RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR=<run>/target-${LANE} cargo doc --locked --no-deps -p emend-calc"
  run "$RUN/doc-calc" env RUSTDOCFLAGS='-D warnings' CARGO_TARGET_DIR="$TARGET" cargo doc --locked --no-deps -p emend-calc
  check "emend-calc's docs exit 0" same "$RC" 0
  note "## the public items of emend-calc, from its docs"
  local m
  for m in $PRIVATE_MODS; do
    check "eval::$m has no page: the module is private" not test -e "$TARGET/doc/emend_calc/eval/$m/index.html"
  done
  accept "the same test finds the page of the public module eval::area" test -e "$TARGET/doc/emend_calc/eval/area/index.html"
  SHOW="the item lists of <run>/target-${LANE}/doc/emend_calc/all.html, by kind and count"
  run "$RUN/all-items" python3 -I -B -c '
import re, sys
s = open(sys.argv[1]).read()
for kind, body in re.findall(r"<h3 id=\"([a-z-]+)\">.*?</h3><ul class=\"all-items\">(.*?)</ul>", s, re.S):
    items = re.findall(r"<a href=\"[^\"]*\">(.*?)</a>", body)
    print(kind, len(items), " ".join(items))
' "$TARGET/doc/emend_calc/all.html"
  check "the kinds and counts are 0.3.0's (records/logs/m11p6-p4): structs 23, enums 17, traits 3, functions 11, constants 11" same "$(awk '{ print $1 ":" $2 }' "$RUN/all-items" | tr '\n' ' ')" "structs:23 enums:17 traits:3 functions:11 constants:11 "
}

msrv_run() {
  note "## the msrv check of both crates with Rust 1.89 (T14, ruling P 2)"
  SHOW="CARGO_TARGET_DIR=<run>/target-${LANE} scripts/msrv.sh"
  quiet "$RUN/msrv" env CARGO_TARGET_DIR="$TARGET" scripts/msrv.sh
  grep -E '^(msrv:|PASS|FAIL)' "$RUN/msrv" | sed 's/^/#   /'
  check "the msrv check exits 0" same "$RC" 0
  check "it passes emend and emend-calc at 1.89, then PASS msrv" same "$(grep -E '^PASS msrv' "$RUN/msrv" | tr '\n' '|')" "PASS msrv emend 1.89|PASS msrv emend-calc 1.89|PASS msrv|"
  check "its sixteen commands each exit 0" same "$(grep -c -E '^msrv: cargo \+1\.89 .*: exit 0' "$RUN/msrv")" 16
}

example_run() {
  note "## the example recalculate on a fictional control (ruling P 7)"
  SHOW="CARGO_TARGET_DIR=<run>/target-${LANE} cargo build --locked -p emend-calc --example recalculate"
  run "$RUN/build-example" env CARGO_TARGET_DIR="$TARGET" cargo build --locked -p emend-calc --example recalculate
  check "the example builds" same "$RC" 0
  SHOW="<run>/target-${LANE}/debug/examples/recalculate $CONTROL1 <run>/example-out.xlsx Sheet1 A1 5"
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
    SHOW="CARGO_TARGET_DIR=<run>/target-${LANE} cargo build --locked -p size-probe --bin $1 --features $2 --profile size --target $I686"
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
  local k
  for k in budget autofit autofit_read numfmt cache calc_eval calc_recalc; do
    if [ "${VAL[$k]}" = "${CITED[$k]}" ]; then ok "$k is the figure the pages cite, ${CITED[$k]}"; else finding "$k is ${VAL[$k]}, and the pages cite ${CITED[$k]}"; fi
  done
  accept "the same comparison refuses the cited figure plus 4" not same "${VAL[budget]}" "$(( CITED[budget] + 4 ))"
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
      SHOW="(cd <run>/consumers && CARGO_TARGET_DIR=<run>/target-${LANE}/consumers-$key cargo build --offline --bin $bin --profile size --target $I686)"
      run "$RUN/build-$key" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$CP" "$TARGET/consumers-$key" "$bin" "$I686"
    else
      SHOW="(cd <run>/consumers && CARGO_TARGET_DIR=<run>/target-${LANE}/consumers-$key cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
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
  note "## the whole-workbook totals by producer at HEAD, by count alone"
  SHOW="CARGO_TARGET_DIR=<run>/target-${LANE} cargo build --locked --release -p calc-survey"
  run "$RUN/build-survey" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  local W=$RUN/whole.txt
  echo "\$ <run>/target-${LANE}/release/calc-survey --whole <corpus> (output to <run>/whole.txt; its total and summary lines below)"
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
  note "## the packaging dry run , as specs/0066 ruling P 8 has it, in an archive of HEAD"
  local A=$RUN/arch
  mkdir -p "$A"
  SHOW="git archive HEAD | tar -x -C <run>/arch"
  run "$RUN/arch-out" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$TOP" "$A"
  check "the archive is written" same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<run>/target-${LANE} cargo package -p emend --list --offline)"
  run "$RUN/pkg-1" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$A" "$TARGET"
  check "command 1 exits 0" same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<run>/target-${LANE} cargo package -p emend-calc --list --offline)"
  run "$RUN/pkg-2" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend-calc --list --offline' _ "$A" "$TARGET"
  note "command 2 exit status: $RC"
  check "command 2 lists the example, the README, the two licences and Cargo.toml" eval 'grep -q -x examples/recalculate.rs "$RUN/pkg-2" && grep -q -x README.md "$RUN/pkg-2" && grep -q -x LICENSE-MIT "$RUN/pkg-2" && grep -q -x LICENSE-APACHE "$RUN/pkg-2" && grep -q -x Cargo.toml "$RUN/pkg-2"'
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<run>/target-${LANE} cargo package -p emend -p emend-calc --offline)"
  run "$RUN/pkg-3" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend -p emend-calc --offline' _ "$A" "$TARGET"
  note "command 3 exit status: $RC"
  note "info: command 3's lines that show how emend-calc's verification reads emend (Packaging, Verifying, Compiling emend, Updating, Locking):"
  grep -E '^ *(Packaging|Packaged|Verifying|Compiling emend|Updating|Locking|Downloading|Downloaded)' "$RUN/pkg-3" | sed 's/^/#   /'
  check "no offline command shows a request (no Updating, Downloading or Downloaded line)" same "$(cat "$RUN/pkg-1" "$RUN/pkg-2" "$RUN/pkg-3" | grep -c -E '^ *(Updating|Downloading|Downloaded) ')" 0
  SHOW="(cd <run>/arch && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=<run>/target-${LANE} cargo publish -p emend --dry-run)"
  run "$RUN/pkg-4" bash -c 'cd "$1" && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR="$2" cargo publish -p emend --dry-run' _ "$A" "$TARGET"
  note "command 4 exit status: $RC"
  if grep -q -F 'emend-calc' "$RUN/pkg-4"; then
    bad "command 4 prints no line naming emend-calc"
  else
    ok "command 4 prints no line naming emend-calc"
  fi
  check "command 4 exits 0 with one 'Packaging emend v0.4.0'" same "$RC:$(grep -c -F 'Packaging emend v0.4.0 ' "$RUN/pkg-4")" "0:1"
  note "info: command 4's warning lines:"
  grep -E '^warning' "$RUN/pkg-4" | sed 's/^/#   /'
}

summ() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
zeros() { echo "$(summ "$1" stale) $(summ "$1" not_read) $(summ "$1" mismatched) $(summ "$1" not_reported) $(summ "$1" cases_missing)"; }

# reread: the three rounds with the code at HEAD, from the results files the
# record holds, then the cases by function (ruling W 3).
reread() {
  note "## the three Excel rounds read again with the code at HEAD, and the cases of each of the 141 functions"
  local cs=$TARGET/release/calc-survey r f k dir res x n
  local -a args=()
  mkdir -p "$RUN/reread"
  for r in 1 2 3; do
    case $r in 1) dir=$R1 ;; 2) dir=$R2 ;; 3) dir=$R3 ;; esac
    res=records/logs/m12p4-excel/${RESULTS[$r]}
    for f in 0068 0068r2 0068r3 0069 0069r3 0070 0070r3; do
      k=$r:$f; [ -n "${CASES_AT[$k]:-}" ] || continue
      x=$RUN/reread/r$r-$f
      git show "${CASES_AT[$k]}" >"$x.cases"
      n=$(grep -c -v -E '^#' "$x.cases")
      echo "\$ <run>/target-$LANE/release/calc-survey --cases-excel <${CASES_AT[$k]}> <work>/${dir##*/}/files/cases-$f.xlsx cases-$f.xlsx $res (its summary, differ and refused lines below)"
      "$cs" --cases-excel "$x.cases" "$dir/files/cases-$f.xlsx" "cases-$f.xlsx" "$res" >"$x.txt" 2>"$x.err"
      RC=$?
      grep -E '^(summary	(cases_read|agree|differ|refused|not_read|not_sent|controls_right)|differ|refused)	' "$x.txt"
      args+=("$r:$x.cases:$x.txt")
      if [ -z "${WANT[$k]:-}" ]; then
        check "round $r, $f: Excel read none of its $n lines (exit 1), as the record says" same "$RC:$(summ "$x.txt" not_read)" "1:$n"
        continue
      fi
      check "round $r, $f: whole (exit 0, nothing on stderr); stale, not read, mismatched, not reported and missing each 0; both controls right" same "$RC:$(bytes_of "$x.err"):$(zeros "$x.txt"):$(summ "$x.txt" controls_right)" "0:0:0 0 0 0 0:2"
      check "round $r, $f: read, agree, differ and refused are the logged run's of P3, ${WANT[$k]}" same "$(summ "$x.txt" cases_read) $(summ "$x.txt" agree) $(summ "$x.txt" differ) $(summ "$x.txt" refused)" "${WANT[$k]}"
    done
  done
  SHOW="python3 -I -B <phase>/scripts/functions.py crates/emend-calc/src/eval/functions.rs docs/calculation.md <run>/functions.txt <the nine comparisons above>"
  run "$RUN/functions.out" python3 -I -B "$SCRIPTS/functions.py" crates/emend-calc/src/eval/functions.rs docs/calculation.md "$RUN/functions.txt" "${args[@]}"
  check "the cases by function were counted, and docs/calculation.md's rows are they (exit 0, no line \"no\")" same "$RC:$(grep -c '^no ' "$RUN/functions.out")" "0:0"
  SHOW="cat <run>/functions.txt"
  run "$RUN/functions.show" cat "$RUN/functions.txt"
  check "it holds a line for each of the 141, its head and the total" same "$(wc -l <"$RUN/functions.txt" | tr -d ' ')" 143
  check "it is $RECORD/functions.txt, the file the page cites, byte for byte" cmp -s "$RUN/functions.txt" "$RECORD/functions.txt"
  sed 's/| 34 of 34 |/| 33 of 34 |/' docs/calculation.md >"$RUN/ctl-page.md"
  python3 -I -B "$SCRIPTS/functions.py" crates/emend-calc/src/eval/functions.rs "$RUN/ctl-page.md" "$RUN/ctl-functions.txt" "${args[@]}" >"$RUN/ctl-functions.out" 2>&1
  accept "the same check refuses a page whose MROUND row says 33 of 34" same "$?:$(grep -c '^no ' "$RUN/ctl-functions.out"):$(grep -c '^info MROUND: ' "$RUN/ctl-functions.out")" "1:1:1"
}

texts_run() {
  note "## the documents against the note, this run's figures, the code and their records"
  local k f d v
  : >"$RUN/values"
  for k in budget under numfmt autofit autofit_read cache calc_eval calc_recalc excel_read excel_agree excel_differ excel_kept excel_refused all_read all_agree all_differ; do
    printf '%s\t%s\n' "$k" "${VAL[$k]:-none}" >>"$RUN/values"
  done
  run "$RUN/values.show" cat "$RUN/values"
  check "every figure was measured" same "$(grep -c 'none$' "$RUN/values")" 0
  for d in before applied; do
    mkdir -p "$RUN/$d/docs" "$RUN/$d/crates/emend-calc"
    for f in README.md docs/calculation.md docs/measurements.md docs/autofit.md CHANGELOG.md crates/emend-calc/README.md; do
      git show "$BASE:$f" >"$RUN/$d/$f"
    done
  done
  git show v0.3.0:crates/emend-calc/src/eval.rs >"$RUN/before/eval-0.3.0.rs"
  SHOW="python3 -I -B <phase>/scripts/apply-docs.py <phase>/design-note.md <run>/applied  (the texts of $BASE)"
  run "$RUN/apply" python3 -I -B "$SCRIPTS/apply-docs.py" "$NOTE" "$RUN/applied"
  check "the note was applied to the texts of $BASE" same "$RC" 0
  SHOW="python3 -I -B <phase>/scripts/texts.py <repo> <run>/before <phase>/design-note.md <run>/applied <run>/values $IC_RECORD"
  run "$RUN/texts" python3 -I -B "$SCRIPTS/texts.py" "$REPO" "$RUN/before" "$NOTE" "$RUN/applied" "$RUN/values" "$IC_RECORD"
  while IFS= read -r f; do finding "${f#finding }"; done < <(grep '^finding ' "$RUN/texts")
  check "the text checks print no line \"no\", and exit 0, or 1 where a figure is a finding" same "$RC:$(grep -c '^no ' "$RUN/texts")" "$(grep -q '^finding ' "$RUN/texts" && echo 1 || echo 0):0"
  # The control's figures are the cited sizes, so that a size that is a
  # finding above does not count in it, with the two plants.
  while IFS=$'\t' read -r k v; do
    case $k in
      excel_refused | calc_eval) v=1 ;;
      under) v=$(( CEILING - CITED[budget] )) ;;
      *) v=${CITED[$k]:-$v} ;;
    esac
    printf '%s\t%s\n' "$k" "$v"
  done <"$RUN/values" >"$RUN/ctl-values"
  python3 -I -B "$SCRIPTS/texts.py" "$REPO" "$RUN/before" "$NOTE" "$RUN/applied" "$RUN/ctl-values" "$IC_RECORD" >"$RUN/ctl-texts" 2>&1
  accept "the same checks over a planted refused count and a planted size give the sum as no and three findings: the size in measurements, the cells in the README and in the page" same "$?:$(grep -c '^no ' "$RUN/ctl-texts"):$(grep -c '^finding ' "$RUN/ctl-texts")" "1:1:3"
}

scans() {
  note "## the text scans, the end"
  local f
  for f in "$SELF" "$SCRIPTS/functions.py" "$SCRIPTS/texts.py" "$SCRIPTS/apply-docs.py"; do
    check "${f##*/}: no non-ASCII byte, no U+2014, no address" eval '[ "$(nonascii_bytes "$f")" = 0 ] && ! grep -q -F "$EMDASH" "$f" && ! grep -q -E "$EMAIL_RE" "$f"'
  done
  printf 'x control%sexample.invalid y\n' "$AT" >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
  SHOW="git grep -c -F <U+2014> HEAD"
  run "$RUN/emdash" git grep -c -F "$EMDASH" "$TOP"
  check "the tree at HEAD holds no U+2014 (exit 1, no output)" same "$RC:$(bytes_of "$RUN/emdash")" "1:0"
  SHOW="git grep -n -E '/home/' HEAD -- crates tools docs README.md CHANGELOG.md"
  run "$RUN/home-paths" git grep -n -E '/home/' "$TOP" -- crates tools docs README.md CHANGELOG.md
  check "no absolute home path in crates, tools or the texts at HEAD (exit 1, no output)" same "$RC:$(bytes_of "$RUN/home-paths")" "1:0"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  check "no lane's output holds bash's NUL warning" same "$(cat "$RUN"/lane-* | grep -c -F "$NULWARN")" 0
}

# The figures a lane measured, handed to the checks of the documents.
keep_values() { local k; for k in "${!VAL[@]}"; do printf '%s\t%s\n' "$k" "${VAL[$k]}"; done >"$RUN/values-$1"; }
lane_gate() { gate_run; tests_run; }
lane_privacy() { privacy_run; }
lane_sizes() { size_run; keep_values sizes; }
lane_msrv() { msrv_run; }
lane_survey() { corpus_run; keep_values survey; reread; docs_run; example_run; packaging_run; }
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

lane_out() {
  local l=$1 a b c
  cat "$RUN/lane-$l"
  check "the lane $l ran to its end" grep -q -E "^# lane $l ended " "$RUN/lane-$l"
  read -r a b c <<<"$(tally "$RUN/lane-$l")"
  note "lane $l: as expected $a, not as expected $b, FINDING $c"
  FAILS=$((FAILS + b)); FINDINGS=$((FINDINGS + c))
}

main() {
  declare -gA SECT=() VAL=()
  local l k v
  local -A pid
  header
  commits || return 1
  readonly TOP
  note "## five lanes, side by side: the gate and the tests; privacy; the sizes; msrv; the survey, the docs and the packaging. The output of each follows, whole."
  for l in gate privacy sizes msrv survey; do
    { LANE=$l; TARGET=$RUN/target-$l; "lane_$l"; note "lane $l ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } >"$RUN/lane-$l" 2>&1 &
    pid[$l]=$!
  done
  for l in gate sizes msrv survey; do wait "${pid[$l]}"; done
  for l in gate sizes msrv survey; do lane_out "$l"; done
  while IFS=$'\t' read -r k v; do VAL[$k]=$v; done < <(cat "$RUN/values-sizes" "$RUN/values-survey")
  texts_run
  for l in gate sizes msrv survey; do [ -d "$RUN/target-$l" ] && rm -r "${RUN:?}/target-$l"; done
  note "the lanes' build directories are removed: $(ls -d "$RUN"/target-* >/dev/null 2>&1 && echo no || echo yes)"
  wait "${pid[privacy]}"
  lane_out privacy
  nine
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$WORK#<work>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
