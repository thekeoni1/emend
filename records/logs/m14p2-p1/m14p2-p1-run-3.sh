#!/usr/bin/env bash
# Milestone 14 part 2 P1 (specs/0075-calc-math-and-statistics.md, rulings A to I):
# the driver. It checks the chain from the pushed main; then, in ten lanes
# side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) emend-calc's,
# calc-survey's and ref-survey's tests on both targets and the core's budget,
# (4) to (6) each rule changed in a copy, with the test that fails, (7) the
# counts of the whole-workbook recalculation over the 39 against Milestone
# 12's last logged output, (8) the older case files at 39461a2 and at the code
# commit, (9) the size on i686 of the evaluator's consumers, and what the
# 128-bit steps taken out and the routines add, (10) COMBIN and PERMUT against
# exact whole numbers, and the reference tables made again.
# What changed since the logged run at 96ab708 (ruling D): the branch below
# 2^-27 out of six routines, reference values for two branches, and comments
# (c058210, dbd7493); a test for each of four rules (868ca17); a row for each
# branch of precise.rs, angles.rs and whole.rs that a change can show. Ruling E:
# a condition of LCM and two cubes out, a value and a row for the third quotient
# (6608788); the mode rows reads no remote. Ruling F: COMBIN in one order, ln 2 a
# pair, two values of ATAN2 and a row for each of two terms (5ba4bab). Ruling G: a row that moves
# COMBIN's limit (a7ccac9). Ruling H: ATANH's branch below 2^-27 back (8d3fd18), a
# row for it, and a lane, dense, that holds the routines against f277c20's.
# The mode rows runs the lanes (4) to (6) alone (ruling B 5).
#
# Usage: RUN_DIR=<dir> bash m14p2-p1-run.sh <dry|run|rows> <HEAD, the code commit or a doc commit after it>
#
# The corpus (specs/0073 ruling A 1): no tool gets a path under it. It is
# held against its manifest, copied under RUN_DIR, the copies are read and
# deleted, and it is held against its manifest again; a difference is a
# FINDING and stops the lane. The log holds counts and hashes alone.
#
# Log form (specs/0050 ruling H): "$ <command>" is followed by its output;
# the script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail; umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0
MODE=${1:-} AT=${2:-} RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ] && [ "$MODE" != rows ]; }; then echo "usage: RUN_DIR=<dir> bash m14p2-p1-run.sh <dry|run|rows> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p2-p1
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
# Ruling N 2: every lane's temporary files are on the run's own disk.
export TMPDIR=$RUN/temporary; mkdir "$TMPDIR" || exit 2
cd "$REPO" || exit 2

readonly PUSHED=39461a29bf166e33a75d9925752fe9ae2fd5e560
readonly SPEC=specs/0075-calc-math-and-statistics.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="dcaa102:ROADMAP.md,specs/0074-calc-newer-functions.md,specs/0075-calc-math-and-statistics.md 45a19d2:specs/0075-calc-math-and-statistics.md d36eef0:crates/emend-calc/src/eval/functions/tests.rs b71577d:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/angles.rs,crates/emend-calc/src/eval/angles/tests.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/math.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs,crates/emend-calc/src/eval/whole/reference.txt,crates/emend-calc/src/eval/whole/tests.rs,crates/emend-calc/src/recalc/tests.rs 6216500:crates/emend-calc/src/eval/angles.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs,crates/emend-calc/src/eval/whole/tests.rs b00c772:specs/0075-calc-math-and-statistics.md e7d3a7d:crates/emend-calc/src/eval/whole/tests.rs f277c20:crates/emend-calc/src/eval/whole.rs,crates/emend-calc/src/eval/whole/exact.txt,crates/emend-calc/src/eval/whole/tests.rs 96ab708:specs/0075-calc-math-and-statistics.md 0f32ae5:records/logs/m14p2-p1/README.md,records/logs/m14p2-p1/design-note.md,records/logs/m14p2-p1/dry1-run.log,records/logs/m14p2-p1/dry2-run.log,records/logs/m14p2-p1/fix-1.diff,records/logs/m14p2-p1/independent-check.md,records/logs/m14p2-p1/m14p2-p1-run.sh,records/logs/m14p2-p1/run.log,records/logs/m14p2-p1/sizes.md,records/logs/m14p2-p1/stop-report-2.md,records/logs/m14p2-p1/stop-report.md a4ca8b9:specs/0075-calc-math-and-statistics.md c058210:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs 868ca17:crates/emend-calc/src/eval/angles/tests.rs,crates/emend-calc/src/eval/whole/reference.txt,crates/emend-calc/src/eval/whole/tests.rs dbd7493:crates/emend-calc/src/eval/precise.rs 1b37501:specs/0075-calc-math-and-statistics.md 6608788:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs 8f4ec17:specs/0075-calc-math-and-statistics.md 5ba4bab:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs b5834d6:specs/0075-calc-math-and-statistics.md a7ccac9:crates/emend-calc/src/eval/whole/tests.rs d10eec8:specs/0075-calc-math-and-statistics.md 8d3fd18:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs eeb86ee:specs/0075-calc-math-and-statistics.md"
# P1's code, and the commit it follows.
readonly CODE_AT=8d3fd18 CODE_BEFORE=45a19d2
# The documents, as planning sent them.
readonly SHAS="dcaa102:ROADMAP.md:90908c355d86d7b688f97e83cbf9ff5fb562b3730843f7699d05b4b814e18197 dcaa102:specs/0074-calc-newer-functions.md:a77f63894bef651de3709191ab76d0a35051ee4b76f478e57fddb4807fba5a4d dcaa102:specs/0075-calc-math-and-statistics.md:6d92e7a8c2d2ae1bd6b132b5018f88d6c04bb457989469e8b7c82877f8059d32 45a19d2:specs/0075-calc-math-and-statistics.md:b9a5b0813552d43b328dce8773ac811c8e897d4c27013ece2b5a53cb9bde0ede b00c772:specs/0075-calc-math-and-statistics.md:503c9036f6b688a1bf19ab39000abc1965497e985092aa447399cc7ab9e3ee7c 96ab708:specs/0075-calc-math-and-statistics.md:88ecba735f38c0665eeeef701815dc2ae6d243915b2b2beef231aab42ee8d22c a4ca8b9:specs/0075-calc-math-and-statistics.md:5236a637011ff0de33901fec1804562707065525d6f43c1db2616c44ba2bc0e5 1b37501:specs/0075-calc-math-and-statistics.md:4625fe326a615c925a1f91e3677bd3d562eeb4553dd4d8ebb2c002b0224e1ffb 8f4ec17:specs/0075-calc-math-and-statistics.md:8f0d73542fef4f6d60718a6b5d2bc19619a11c2669e7f02859d6704fa1b861fa b5834d6:specs/0075-calc-math-and-statistics.md:38893c08da1f81a4ede1e656239343192a406e7b32897c94d7d1fbd47347ff99 d10eec8:specs/0075-calc-math-and-statistics.md:2c7adc27928d40f6365b08793c172fe5e7b444d6206af7db7cf6a13dfb8e8a7d eeb86ee:specs/0075-calc-math-and-statistics.md:06fc334cbb3ea83de0da69f775cc9e5003b325c166a666668d2dd0f9aeeb994f"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 434 (records/logs/m14p1-p4/run.log) and 22 new; the tools' as there.
readonly TESTS="emend-calc:456:--lib calc-survey:150: ref-survey:31:"
readonly NEW_TESTS="eval::angles::tests::the_angles_and_their_limits eval::angles::tests::atan2_takes_x_first_over_the_quadrants_and_axes eval::angles::tests::the_hyperbolic_and_their_limits eval::angles::tests::degrees_radians_and_sqrtpi eval::angles::tests::a_result_of_0_is_never_minus_0 eval::angles::tests::each_kind_of_value_is_read_as_arithmetic_reads_it eval::precise::tests::the_precise_routines_give_the_nearest_double eval::precise::tests::the_precise_routines_give_one_checksum eval::precise::tests::an_odd_routine_gives_a_small_argument_back eval::precise::tests::past_the_doubles_is_infinite eval::whole::tests::even_and_odd_go_away_from_0 eval::whole::tests::factorials_combin_and_permut_are_the_nearest_double eval::whole::tests::every_result_below_2_53_is_exact eval::whole::tests::fact_combin_and_permut_and_their_limits eval::whole::tests::quotient_drops_the_fraction eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits eval::whole::tests::p1_booleans_in_the_four eval::whole::tests::p1_first_error_in_argument_order eval::whole::tests::an_argument_is_no_array_place eval::functions::tests::p1_argument_counts_written_here recalc::tests::p1_each_of_the_24_is_computed_and_written recalc::tests::p1_each_argument_feeds_its_call"
# The 31 of part 1, as `--whole` names them.
readonly NEWER="_XLFN.IFS _XLFN.IFNA _XLFN.XOR _XLFN.SWITCH _XLFN.CONCAT _XLFN.TEXTJOIN _XLFN.NUMBERVALUE _XLFN.UNICHAR _XLFN.UNICODE _XLFN.MAXIFS _XLFN.MINIFS _XLFN.XLOOKUP _XLFN.XMATCH _XLFN.ISFORMULA _XLFN.STDEV.S _XLFN.STDEV.P _XLFN.VAR.S _XLFN.VAR.P _XLFN.MODE.SNGL _XLFN.PERCENTILE.INC _XLFN.QUARTILE.INC _XLFN.RANK.EQ _XLFN.RANK.AVG _XLFN.COVARIANCE.P _XLFN.COVARIANCE.S _XLFN.CEILING.MATH _XLFN.FLOOR.MATH _XLFN.ISOWEEKNUM _XLFN.DAYS NETWORKDAYS.INTL WORKDAY.INTL"
# The 24 of this phase.
readonly P1="SIN COS TAN ASIN ACOS ATAN ATAN2 SINH COSH TANH ASINH ACOSH ATANH DEGREES RADIANS SQRTPI EVEN ODD FACT COMBIN PERMUT QUOTIENT GCD LCM"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m12p4-p3/run.log line 2621 gives its sha256.
readonly BASE=$BUILD/m12p4-p3/logged/whole.txt
readonly BASE_SHA=790b2c0dbb2a41b066b1b5501c0607d85548aaec0098824ed0bf37a1800fef82
# The class added since that output.
readonly KEYS=lookup_not_computed
# records/logs/m14p1-p4/run.log line 3088: recalculate not linked, linked;
# the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=353152 SIZE_RECALC=488320 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
readonly OLDER="0068:432:0 0069:301:14 0070:145:9 0074:373:11"
if [ "$MODE" = rows ]; then LANES="changes1 changes2 changes3"; else LANES="gate privacy tests changes1 changes2 changes3 corpus older size choices dense"; fi; readonly LANES
CARGO_BUILD_JOBS=2; export CARGO_BUILD_JOBS

note() { echo "# $*"; }
check() { local d=$1; shift; if "$@"; then note "$d: as-expected"; else note "$d: no"; fi; }
control() { local d=$1; shift; check "control: $d" "$@"; }
not() { ! "$@"; }
same() { [ "$1" = "$2" ]; }
finding() { note "FINDING: $1"; }
run() { local f=$1; shift; echo "\$ ${SHOW:-$*}"; "$@" >"$f" 2>&1; RC=$?; cat "$f"; SHOW=""; }
SHOW=""
sha() { sha256sum "$1" | cut -d' ' -f1; }
names_of() { git show --name-only --format= "$1" | sort | paste -sd,; }
message_ok() { # ASCII, one trailer, the Co-Authored-By line, last
  [ -z "$(printf %s "$1" | tr -d '\n -~')" ] || return 1
  [ "$(printf '%s\n' "$1" | grep -c -E '^[A-Za-z-]+: ')" = 1 ] || return 1
  [ "$(printf '%s\n' "$1" | sed '/^$/d' | tail -n 1)" = "$COAUTH" ]
}
plain_ascii() { [ -z "$(tr -d '\n\t -~' <"$1")" ]; }
passed() { awk '/^test result: ok\./ { s += $4 } END { print s + 0 }' "$1"; }
clean_tests() { not grep -q -E '^test result: FAILED|^error' "$1"; }
within() { local d=$(( $1 - $2 )); [ "${d#-}" -le "$3" ]; }
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
intact() { # <testing directory>: its corpus against its manifest, by sha256
  [ "$(find "$1/corpus" -maxdepth 1 -type f | wc -l)" = 39 ] || return 1
  [ "$(awk 'NR > 1' "$1/manifest.tsv" | wc -l)" = 39 ] || return 1
  awk -F'\t' -v c="$1/corpus/" 'NR > 1 { print $2 "  " c $1 "." $4 }' "$1/manifest.tsv" | sha256sum -c --quiet >/dev/null 2>&1
}

commits() {
  note "## the commits"
  local c files prev=$PUSHED n=0 e f p
  CODE=$(git rev-parse --verify "$AT^{commit}") || { check "the argument is a commit" false; return 1; }
  run "$W/log" git log --format='%H %s' "$PUSHED..$CODE"
  run "$W/status" git status --porcelain
  check "the work tree is clean" same "$(wc -c <"$W/status")" 0
  check "the argument is HEAD" same "$(git rev-parse HEAD)" "$CODE"
  [ ! -s "$W/status" ] && [ "$(git rev-parse HEAD)" = "$CODE" ] || return 1
  if [ "$MODE" != rows ]; then
    SHOW="git ls-remote origin refs/heads/main | cut -f1"
    run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
    check "origin's main is ${PUSHED:0:7}: nothing is pushed" same "$(cat "$W/remote")" "$PUSHED"
  else note "the mode rows reads no remote"; fi
  for e in $CHAIN; do
    c=${e%%:*}; files=${e#*:}; n=$((n + 1))
    check "$c holds exactly its files, $(echo "$files" | tr ',' ' ')" same "$(names_of "$c")" "$files"
    check "$c follows ${prev:0:7}" same "$(git rev-parse "$c^@")" "$(git rev-parse "$prev")"
    check "$c's message is ASCII with one trailer, the Co-Authored-By line" message_ok "$(git log -1 --format=%B "$c")"
    prev=$c
  done
  control "a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  check "the last of the $n is the argument" same "$(git rev-parse "$prev")" "$CODE"
  check "nothing but the spec differs between the code commit $CODE_AT and the argument" same "$(git diff --name-only "$CODE_AT" "$CODE" | grep -v -x -F "$SPEC")" ""
  for e in $SHAS; do
    IFS=: read -r c p f <<<"$e"
    check "$p at $c has planning's sha256 ${f:0:8}..." same "$(git show "$c:$p" | sha256sum | cut -d' ' -f1)" "$f"
  done
  for f in $(git diff --name-only "$PUSHED" "$CODE"); do
    git show "$CODE:$f" >"$W/blob"; check "$f is ASCII" plain_ascii "$W/blob"
  done
  printf 'x \342\200\224 y\n' >"$RUN/ctl/dash"; control "a planted U+2014 fails" not plain_ascii "$RUN/ctl/dash"
  check "recalc.rs, recalc/book.rs, graph.rs and aggregate.rs do not change in P1" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/recalc.rs" "$C/recalc/book.rs" "$C/graph.rs" "$C/eval/aggregate.rs"
  control "eval/math.rs does" not git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/math.rs"
  run "$W/unsafe" git grep -n unsafe "$CODE" -- crates/emend-calc/src
  check "the one mention of unsafe in emend-calc is its forbid line" same "$(cut -d: -f2,4- "$W/unsafe")" "$C/lib.rs:#![forbid(unsafe_code)]"
}

lane_gate() {
  note "## the gate, steps 1 to 8"
  SHOW="CARGO_TARGET_DIR=<run>/t-gate scripts/check.sh --ci"
  run "$W/gate" env CARGO_TARGET_DIR="$RUN/t-gate" scripts/check.sh --ci
  check "steps 1 to 8 exit 0" same "$RC" 0
  check "eight PASS lines, one for each step" same "$(grep -E '^PASS ' "$W/gate" | awk '{ print $2 }' | paste -sd' ')" "host i686 fmt clippy doc native licences hygiene"
  run "$W/tree" cargo tree --locked -p emend-calc --all-features --target all -e normal,build,dev --depth 1 --prefix none
  check "emend-calc depends on emend alone: every feature, every target, build and test dependencies included" same "$(sed 1d "$W/tree" | sed '/^$/d' | cut -d' ' -f1 | paste -sd' ')" emend
}

lane_privacy() {
  note "## the gate, step 9"
  run "$W/privacy" scripts/check.sh --only privacy
  check "step 9 exits 0 with its PASS line" same "$RC:$(grep -c -E '^PASS privacy' "$W/privacy")" 0:1
}

lane_tests() {
  note "## the tests on both targets"
  local tgt e p want extra f t b T=$RUN/t-tests
  for tgt in x86_64-unknown-linux-gnu $I686; do
    for e in $TESTS; do
      IFS=: read -r p want extra <<<"$e"; f=$W/test-$p-$tgt
      SHOW="CARGO_TARGET_DIR=<run>/t-tests cargo test --locked --target $tgt -p $p $extra"
      # shellcheck disable=SC2086
      run "$f" env CARGO_TARGET_DIR="$T" cargo test --locked --target "$tgt" -p "$p" $extra
      check "$p on $tgt: exit 0, $want passed" same "$RC:$(passed "$f")" "0:$want"
      check "$p on $tgt: no failure line" clean_tests "$f"
    done
    for t in $NEW_TESTS; do check "$tgt ran $t" grep -q -x -F "test $t ... ok" "$W/test-emend-calc-$tgt"; done
  done
  printf 'test result: ok. 5 passed; 0 failed\ntest result: FAILED. 1 passed; 1 failed\n' >"$RUN/ctl/tests"
  control "a planted failure is seen, and its line not counted as passed" same "$(passed "$RUN/ctl/tests"):$(clean_tests "$RUN/ctl/tests" && echo clean || echo failed)" 5:failed
  note "## the core's budget, $I686, profile size"
  for b in "probe-zip-xml xml" "probe-emend-format-write-xml emend,xml"; do
    # shellcheck disable=SC2086
    set -- $b
    SHOW="CARGO_TARGET_DIR=<run>/t-tests cargo build --locked -p size-probe --bin $1 --features $2 --profile size --target $I686"
    run "$W/build-$1" env CARGO_TARGET_DIR="$T" cargo build --locked -p size-probe --bin "$1" --features "$2" --profile size --target $I686
    check "$1 builds" same "$RC" 0
    SHOW="size -A <run>/t-tests/$I686/size/$1"
    run "$W/size-$1" size -A "$T/$I686/size/$1"
  done
  local x y; x=$(total_of "$W/size-probe-emend-format-write-xml"); y=$(total_of "$W/size-probe-zip-xml")
  note "the budget: ${x:-none} - ${y:-none} = $(( ${x:-0} - ${y:-0} ))"
  check "the core's budget is $BUDGET, unchanged" same "$(( ${x:-0} - ${y:-0} ))" "$BUDGET"
}

changes() { # <1 to 3>: every third row, the counts and the i686 row in the last; ruling A and part 1's
  note "## each rule changed, one at a time, in a copy of the tree: rows $1, $(($1 + 3)) and on"
  local k=$1 d=$RUN/changes-$1 f n=0 tried=0 name t mode; f=$d/$C
  mkdir "$d"; git archive "$CODE" | tar -x -C "$d"; cp -r "$f" "$RUN/src-kept-$k"
  attempt() { # <name> <test> <target>
    diff -r "$RUN/src-kept-$k" "$f"; tried=$((tried + 1))
    echo "\$ (cd <run>/changes-$k && cargo test --locked --target $3 -p emend-calc --lib)  # $n: $1"
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target "$3" -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
    grep -E '^test .* \.\.\. FAILED$|^test result|^error|^wrong counts' "$W/change-$k"
    control "$n: without $1, $2 fails, $3" same "$RC:$(grep -c -x -F "test $2 ... FAILED" "$W/change-$k")" 101:1
  }
  stopped() { # <name> <test>: ruling B 4, the test of the largest calls under a time limit
    local way
    diff -r "$RUN/src-kept-$k" "$f"; tried=$((tried + 1))
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib --no-run) >"$W/change-$k" 2>&1; check "$n: the copy without $1 builds" same "$?" 0
    for way in changed kept; do
      [ $way = changed ] || { restore; (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib --no-run) >"$W/change-$k" 2>&1; }
      echo "\$ (cd <run>/changes-$k && timeout --kill-after=5 60 cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib $2 -- --exact)  # $n: $1, $way"
      (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k timeout --kill-after=5 60 cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib "$2" -- --exact) >"$W/change-$k" 2>&1; RC=$?
      grep -E '^test |^error' "$W/change-$k"; note "exit $RC; 124 is out of time"
      if [ $way = changed ]; then control "$n: without $1, $2 fails or runs out of 60 seconds" same "$([ $RC = 124 ] || { [ $RC = 101 ] && grep -q -x -F "test $2 ... FAILED" "$W/change-$k"; }; echo $?)" 0
      else check "$n: with it the same test passes within the limit" same "$RC:$(passed "$W/change-$k")" 0:1; fi
    done
  }
  restore() { rm -rf "${f:?}"; cp -r "$RUN/src-kept-$k" "$f"; }
  while IFS=$'\t' read -r name _ _ _ t; do
    n=$((n + 1)); [ $((n % 3)) = $((k % 3)) ] || continue
    if python3 -I "$RUN/remove.py" "$RUN/changes.tsv" "$n" "$f"; then
      case "$name" in
        "the loop's stop"* | "COMBIN by the smaller"*) stopped "$name" "$t" ;;
        *) attempt "$name" "$t" x86_64-unknown-linux-gnu ;;
      esac
      case "$name" in *"library's sinh") attempt "$name" "$t" $I686 ;; esac
    else check "$n: $name: the text is found once" false; fi
    restore
  done <"$RUN/changes.tsv"
  if [ "$k" = 3 ]; then
    for mode in fewest:1 fewest:-1 most:1 most:-1; do
      n="counts $mode"
      python3 -I "$RUN/counts.py" "$mode" "$f" "$P1" || { check "$n: the 24 counts are moved" false; continue; }
      attempt "each ${mode%:*} of the 24 as written, moved by ${mode#*:}," eval::functions::tests::p1_argument_counts_written_here x86_64-unknown-linux-gnu
      control "its message names each of the 24" same "$(grep '^wrong counts' "$W/change-$k" | grep -o '<[^>]*>' | sort -u | wc -l)" 24
      restore
    done
  fi
  note "changes tried in this lane: $tried"
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/change-$k")" "0:456"
  rm -rf "$d" "$RUN/src-kept-$k"
}
lane_changes1() { changes 1; }
lane_changes2() { changes 2; }
lane_changes3() { changes 3; }

write_changes() {
  cat >"$RUN/changes.tsv" <<'ROWS'
SIN's limit of 2^27	eval/angles.rs	Function::Sin | Function::Cos | Function::Tan => x.abs()	Function::Cos | Function::Tan => x.abs()	eval::angles::tests::the_angles_and_their_limits
COS's limit of 2^27	eval/angles.rs	Function::Sin | Function::Cos | Function::Tan => x.abs()	Function::Sin | Function::Tan => x.abs()	eval::angles::tests::the_angles_and_their_limits
TAN's limit of 2^27	eval/angles.rs	Function::Sin | Function::Cos | Function::Tan => x.abs()	Function::Sin | Function::Cos => x.abs()	eval::angles::tests::the_angles_and_their_limits
2^27 itself outside	eval/angles.rs	x.abs() >= LARGEST_ANGLE	x.abs() > LARGEST_ANGLE	eval::angles::tests::the_angles_and_their_limits
ASIN's domain	eval/angles.rs	Function::Asin | Function::Acos => x.abs()	Function::Acos => x.abs()	eval::angles::tests::the_angles_and_their_limits
ACOS's domain	eval/angles.rs	Function::Asin | Function::Acos => x.abs()	Function::Asin => x.abs()	eval::angles::tests::the_angles_and_their_limits
ACOSH's domain	eval/angles.rs	Function::Acosh => x < 1.0,	Function::Acosh => x < 0.0,	eval::angles::tests::the_hyperbolic_and_their_limits
ATANH's domain	eval/angles.rs	Function::Atanh => x.abs() >= 1.0,	Function::Atanh => false,	eval::angles::tests::the_hyperbolic_and_their_limits
ATAN2(0,0)	eval/angles.rs	if f == Function::Atan2 && x == 0.0	if false && x == 0.0	eval::angles::tests::atan2_takes_x_first_over_the_quadrants_and_axes
ATAN2's x first	eval/angles.rs	precise::atan2(y, x)	precise::atan2(x, y)	eval::angles::tests::atan2_takes_x_first_over_the_quadrants_and_axes
a result never -0	eval/angles.rs	Value::number(result + 0.0)	Value::number(result)	eval::angles::tests::a_result_of_0_is_never_minus_0
DEGREES's one factor	eval/angles.rs	x * (180.0 / PI)	x * 180.0 / PI	eval::angles::tests::degrees_radians_and_sqrtpi
SQRTPI's refusal of a boolean	eval/angles.rs	f != Function::SqrtPi	true	eval::whole::tests::p1_booleans_in_the_four
QUOTIENT's refusal of a boolean	eval/whole.rs	f != Function::Quotient	true	eval::whole::tests::p1_booleans_in_the_four
GCD's and LCM's refusal of a boolean	eval/whole.rs	if matches!(arg, Item::Value(Value::Boolean(_)))	if matches!(arg, Item::Value(Value::Boolean(_))) && false	eval::whole::tests::p1_booleans_in_the_four
the whole part of the 15-digit decimal	eval/whole.rs	let n = if n.fract() == 0.0 { n } else { fifteen(n) };\n	\n	eval::whole::tests::fact_combin_and_permut_and_their_limits
a whole number kept in the whole part	eval/whole.rs	let n = if n.fract() == 0.0 { n } else { fifteen(n) };	let n = fifteen(n);	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
EVEN's and ODD's 15-digit decimal	eval/whole.rs	fifteen(n.abs())\n	n.abs()\n	eval::whole::tests::even_and_odd_go_away_from_0
a whole number kept in EVEN and ODD	eval/whole.rs	let size = if n.fract() == 0.0 {	let size = if n == 0.0 {	eval::whole::tests::even_and_odd_go_away_from_0
ODD from 2^53	eval/whole.rs	if size >= LIMIT as f64 {	if size < 0.0 {	eval::whole::tests::even_and_odd_go_away_from_0
FACT below 0	eval/whole.rs	n if n < 0.0 => NUM,	n if n < -9.0 => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
COMBIN's number below 0	eval/whole.rs	n if n < 0.0 || k < 0.0 || k > n => NUM,	n if k < 0.0 || k > n && n >= 0.0 => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
COMBIN's count below 0	eval/whole.rs	n if n < 0.0 || k < 0.0 || k > n => NUM,	n if n < 0.0 || k > n => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
COMBIN's count above the number	eval/whole.rs	n if n < 0.0 || k < 0.0 || k > n => NUM,	n if n < 0.0 || k < 0.0 => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
PERMUT's number of 0	eval/whole.rs	n if n <= 0.0 || k < 0.0 || k > n => NUM,	n if n < 0.0 || k < 0.0 || k > n => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
PERMUT's count below 0	eval/whole.rs	n if n <= 0.0 || k < 0.0 || k > n => NUM,	n if n <= 0.0 || k > n => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
PERMUT's count above the number	eval/whole.rs	n if n <= 0.0 || k < 0.0 || k > n => NUM,	n if n <= 0.0 || k < 0.0 => NUM,	eval::whole::tests::fact_combin_and_permut_and_their_limits
the whole part before the range	eval/whole.rs	Function::Fact => match whole(n) {	Function::Fact => match if n < 0.0 { -1.0 } else { whole(n) } {	eval::whole::tests::fact_combin_and_permut_and_their_limits
a count of 1	eval/whole.rs	if k == 1.0 {	if k < 0.0 {	eval::whole::tests::fact_combin_and_permut_and_their_limits
the largest result	eval/whole.rs	f64::MAX * DOWN * 2.0	f64::MAX * DOWN * 0.5	eval::whole::tests::factorials_combin_and_permut_are_the_nearest_double
QUOTIENT by 0	eval/whole.rs	Function::Quotient if second == 0.0	Function::Quotient if second < -1e300	eval::whole::tests::quotient_drops_the_fraction
GCD's and LCM's number below 0	eval/whole.rs	if n < 0.0 || n >= LIMIT as f64 {	if n >= LIMIT as f64 {	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
GCD's and LCM's number from 2^53	eval/whole.rs	if n < 0.0 || n >= LIMIT as f64 {	if n < 0.0 {	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
LCM's result from 2^53	eval/whole.rs	Some(multiple) if multiple < LIMIT => multiple,	Some(multiple) => multiple,	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
a 0 in LCM over a result past 2^53	eval/whole.rs	(past && !zero)	past	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
the standard library's sinh	eval/precise.rs	pub(super) fn sinh(x: f64) -> f64 {\n	pub(super) fn sinh(x: f64) -> f64 {\n    if x.abs() < 1000.0 {\n        return x.sinh();\n    }\n	eval::precise::tests::the_precise_routines_give_one_checksum
the last terms of a series	eval/precise.rs	(first, first);\n    while term.0.abs() > total.0.abs() * 1e-33 {	(first, first);\n    while term.0.abs() > total.0.abs() * 1e-15 {	eval::precise::tests::the_precise_routines_give_one_checksum
the routine for a large number under the root	eval/precise.rs	if x > 1e8 {	if x > 1e300 {	eval::precise::tests::the_precise_routines_give_the_nearest_double
ATAN2 of two large numbers	eval/precise.rs	power_of_two(-600)	1.0	eval::precise::tests::the_precise_routines_give_the_nearest_double
ATAN2 of two small numbers	eval/precise.rs	            power_of_two(600)\n	            1.0\n	eval::precise::tests::the_precise_routines_give_the_nearest_double
the low part of COMBIN's quotient	eval/whole.rs	wide = wide.div(Pair::new(done));	wide = Pair::new(wide.double() / done);	eval::whole::tests::factorials_combin_and_permut_are_the_nearest_double
the low part of a product	eval/whole.rs	wide = wide.mul(factor);	wide = Pair::new(wide.mul(factor).double());	eval::whole::tests::every_result_below_2_53_is_exact
the loop's stop at a factor too large for a pair	eval/whole.rs	if !within {	if !within && !wide.double().is_nan() {	eval::whole::tests::fact_combin_and_permut_and_their_limits
ATANH below -1	eval/angles.rs	Function::Atanh => x.abs() >= 1.0,	Function::Atanh => x >= 1.0 || x == -1.0,	eval::angles::tests::the_hyperbolic_and_their_limits
RADIANS's one factor	eval/angles.rs	x * (PI / 180.0)	x * PI / 180.0	eval::angles::tests::degrees_radians_and_sqrtpi
COMBIN by the smaller count	eval/whole.rs	if k > n / 2.0 { n - k } else { k }	k	eval::whole::tests::fact_combin_and_permut_and_their_limits
the exact difference past 2^53	eval/whole.rs	Pair::sum(n, -done)	Pair::new(n - done)	eval::whole::tests::factorials_combin_and_permut_are_the_nearest_double
a quotient below 2^-60 as it is	eval/precise.rs	if q.abs() < 1.0 / (1u64 << 60) as f64 {	if false {	eval::precise::tests::the_precise_routines_give_the_nearest_double
the second term of a large ASINH and ACOSH	eval/precise.rs	            .add(Pair::new(0.25 * one / x / x))\n	    // nothing\n	eval::precise::tests::the_precise_routines_give_the_nearest_double
the sign of that term	eval/precise.rs	0.25 * one / x / x	0.25 / x / x	eval::precise::tests::the_precise_routines_give_the_nearest_double
ASINH's argument below 2^-27	eval/precise.rs	pub(super) fn asinh(x: f64) -> f64 {\n    if x.abs() < SMALL {\n        return x;\n    }\n	pub(super) fn asinh(x: f64) -> f64 {\n	eval::precise::tests::the_precise_routines_give_the_nearest_double
SINH's series near 0	eval/precise.rs	if size < 0.3 {\n        series(Pair::new(size), product	if false {\n        series(Pair::new(size), product	eval::precise::tests::the_precise_routines_give_the_nearest_double
TANH's series near 0	eval/precise.rs	if size < 0.3 {\n        let square	if false {\n        let square	eval::precise::tests::the_precise_routines_give_the_nearest_double
a root of 0	eval/precise.rs	if self.0 <= 0.0 {	if false {	eval::precise::tests::the_precise_routines_give_the_nearest_double
the first quarter	eval/precise.rs	0 => (sine, cosine),	0 => (cosine, sine),	eval::precise::tests::the_precise_routines_give_the_nearest_double
the second quarter	eval/precise.rs	1 => (cosine, sine.scale(-1.0)),	1 => (cosine, sine),	eval::precise::tests::the_precise_routines_give_the_nearest_double
the third quarter	eval/precise.rs	2 => (sine.scale(-1.0), cosine.scale(-1.0)),	2 => (sine, cosine),	eval::precise::tests::the_precise_routines_give_the_nearest_double
the fourth quarter	eval/precise.rs	_ => (cosine.scale(-1.0), sine),	_ => (cosine, sine),	eval::precise::tests::the_precise_routines_give_the_nearest_double
the last terms of the exponential	eval/precise.rs	(r, r, 2.0);\n    while term.0.abs() > total.0.abs() * 1e-33 {	(r, r, 2.0);\n    while term.0.abs() > total.0.abs() * 1e-12 {	eval::precise::tests::the_precise_routines_give_one_checksum
the nearer axis	eval/precise.rs	let steep = y.0.abs() > x.0.abs();	let steep = false;	eval::precise::tests::the_precise_routines_give_the_nearest_double
an angle below 0	eval/precise.rs	if y.0 < 0.0 { from.scale(-1.0) } else { from }	from	eval::precise::tests::the_precise_routines_give_the_nearest_double
an x below 0	eval/precise.rs	} else if x.0 < 0.0 {	} else if false {	eval::precise::tests::the_precise_routines_give_the_nearest_double
the stop at 2^-1000	eval/precise.rs	.max(-1000)	.max(-4000)	eval::precise::tests::past_the_doubles_is_infinite
a large result in two steps	eval/precise.rs	x.double() * power_of_two(k / 2) * power_of_two(k - k / 2)	x.double() * power_of_two(k)	eval::precise::tests::the_precise_routines_give_the_nearest_double
SINH from 1000	eval/precise.rs	} else if size < 1000.0 {\n        let (sine, _, k)	} else if true {\n        let (sine, _, k)	eval::precise::tests::past_the_doubles_is_infinite
COSH from 1000	eval/precise.rs	if x.abs() >= 1000.0 {	if false {	eval::precise::tests::past_the_doubles_is_infinite
TANH from 1000	eval/precise.rs	} else if size < 1000.0 {\n        let (sine, cosine, _)	} else if true {\n        let (sine, cosine, _)	eval::precise::tests::the_precise_routines_give_the_nearest_double
the sixteen's argument error	eval/angles.rs	Err(e) => return Ok(Value::Error(e)),	Err(_) => return Ok(Value::Error(ErrorValue::Num)),	eval::angles::tests::each_kind_of_value_is_read_as_arithmetic_reads_it
2^27 below 0	eval/angles.rs	Function::Tan => x.abs()	Function::Tan => x	eval::angles::tests::the_angles_and_their_limits
ASIN and ACOS below -1	eval/angles.rs	Function::Asin | Function::Acos => x.abs()	Function::Asin | Function::Acos => x	eval::angles::tests::the_angles_and_their_limits
ATAN2's x of 0 in its check	eval/angles.rs	 && x == 0.0 && y == 0.0	 && y == 0.0	eval::angles::tests::atan2_takes_x_first_over_the_quadrants_and_axes
ATAN2's y of 0 in its check	eval/angles.rs	 && x == 0.0 && y == 0.0	 && x == 0.0	eval::angles::tests::atan2_takes_x_first_over_the_quadrants_and_axes
GCD and LCM apart	eval/whole.rs	if matches!(f, Function::Gcd | Function::Lcm) {	if false {	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
the six's argument error	eval/whole.rs	Err(e) => return Ok(Value::Error(e)),	Err(_) => return Ok(NUM),	eval::whole::tests::p1_first_error_in_argument_order
EVEN apart from ODD	eval/whole.rs	let size = if odd {	let size = if true {	eval::whole::tests::even_and_odd_go_away_from_0
EVEN and ODD below 0	eval/whole.rs	if n < 0.0 { -size } else { size }	size	eval::whole::tests::even_and_odd_go_away_from_0
a whole part never -0	eval/whole.rs	n.trunc() + 0.0	n.trunc()	eval::whole::tests::quotient_drops_the_fraction
the largest result at each step of COMBIN	eval/whole.rs	 * if divide { done } else { 1.0 };	;	eval::whole::tests::factorials_combin_and_permut_are_the_nearest_double
COMBIN's division	eval/whole.rs	        if divide {\n            wide	        if false {\n            wide	eval::whole::tests::factorials_combin_and_permut_are_the_nearest_double
GCD apart from LCM	eval/whole.rs	Some(r) if f == Function::Gcd => common(r, n),	Some(r) if f == Function::Lcm => common(r, n),	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
a 0 before a common divisor	eval/whole.rs	Some(_) if zero => 0,	Some(_) if false => 0,	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
a product past 2^64 in LCM	eval/whole.rs	(r / common(r, n)).checked_mul(n)	Some((r / common(r, n)).wrapping_mul(n) % LIMIT)	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
GCD's and LCM's argument error first	eval/whole.rs	Some(e) => Value::Error(e),\n        None if outside	Some(_) if outside => NUM,\n        Some(e) => Value::Error(e),\n        None if outside	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
GCD and LCM of no number	eval/whole.rs	result.unwrap_or(0)	result.unwrap_or(1)	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
the common divisor's loop	eval/whole.rs	while b != 0 {	if b != 0 {	eval::whole::tests::gcd_and_lcm_numbers_areas_and_limits
the third quotient	eval/precise.rs	ordered(q, r).add(Pair::new(left.0 / o.0))	ordered(q, r)	eval::precise::tests::the_precise_routines_give_the_nearest_double
the last low part of a sum of pairs	eval/precise.rs	ordered(u.0, u.1 + t.1)	ordered(u.0, u.1)	eval::precise::tests::the_precise_routines_give_the_nearest_double
the step before it	eval/precise.rs	let u = ordered(s.0, s.1 + t.0);	let u = Pair(s.0, s.1 + t.0);	eval::precise::tests::the_precise_routines_give_the_nearest_double
the limit at the half of COMBIN	eval/whole.rs	k > n / 2.0	k > n / 1.5	eval::whole::tests::fact_combin_and_permut_and_their_limits
ATANH's argument below 2^-27	eval/precise.rs	pub(super) fn atanh(x: f64) -> f64 {\n    if x.abs() < SMALL {\n        return x;\n    }\n	pub(super) fn atanh(x: f64) -> f64 {\n	eval::precise::tests::the_precise_routines_give_the_nearest_double
ATANH's argument, in the test of every power of 2	eval/precise.rs	pub(super) fn atanh(x: f64) -> f64 {\n    if x.abs() < SMALL {\n        return x;\n    }\n	pub(super) fn atanh(x: f64) -> f64 {\n	eval::precise::tests::an_odd_routine_gives_a_small_argument_back
ROWS
  cat >"$RUN/remove.py" <<'PY'
"""One removal: remove.py <removals.tsv> <row from 1> <source dir>. The text is replaced where it stands exactly once."""
import sys
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="ascii")]
name, path, old, new, test = rows[int(sys.argv[2]) - 1]
old, new = (t.replace("\\n", "\n") for t in (old, new))
path = sys.argv[3] + "/" + path
text = open(path, encoding="ascii").read()
if text.count(old) != 1:
    sys.exit(f"{name}: the text stands {text.count(old)} times")
open(path, "w", encoding="ascii").write(text.replace(old, new))
PY
  cat >"$RUN/counts.py" <<'PY'
"""counts.py <fewest|most>:<by> <source dir> <names>: moves that count of each named function."""
import re, sys
which, by = sys.argv[1].split(":")
path = sys.argv[2] + "/eval/functions.rs"
text = open(path, encoding="ascii").read()
for name in sys.argv[3].split():
    def move(m):
        a, b = int(m[2]), int(m[3])
        if which == "fewest":
            a = max(0, a + int(by))
        else:
            b = max(0, b + int(by))
        return f"{m[1]}{a}, {b})"
    text, n = re.subn(r'(\("%s", Function::\w+, )(\d+), (\d+)\)' % name, move, text)
    if n != 1:
        sys.exit(f"{name}: {n} entries")
open(path, "w", encoding="ascii").write(text)
PY
  check "91 rows of rules" same "$(wc -l <"$RUN/changes.tsv")" 91
}

variant() { # std <tree>: std's routines put in
  python3 -I - "$1" "$2/$C/eval" <<'PY'
import sys
which, at = sys.argv[1:]
def cut(text, a, b, new):
    assert text.count(a) == 1, a
    i = text.index(a)
    return text[:i] + new + text[text.index(b, i):]
if which == "std":
    path = at + "/angles.rs"; t = open(path).read()
    for f in "sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh".split():
        assert t.count(f"precise::{f}(x)") == 1, f
        t = t.replace(f"precise::{f}(x)", f"x.{f}()")
    t = t.replace("precise::atan2(y, x)", "y.atan2(x)")
open(path, "w").write(t)
PY
}

lane_size() {
  local w k x a b c l pids=""
  note "## the evaluator's consumers, $I686, profile size, each in a directory whose name has one length"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  for w in "start:$PUSHED" "whole:$CODE" "steps:6216500" "stds_:$CODE"; do
    k=${w%%:*}; x=$RUN/size-$k; mkdir "$x" "$x/tree" "$x/out"; git archive "${w#*:}" | tar -x -C "$x/tree"
    [ $k != stds_ ] || variant std "$x/tree" || { check "$k: the change is made" false; return; }
  done
  echo "\$ diff <the code's> <the copy with std's routines>"; diff "$RUN/size-whole/tree/$C/eval/angles.rs" "$RUN/size-stds_/tree/$C/eval/angles.rs"
  for w in "start whole" "steps stds_"; do
    pids=""
    for k in $w; do x=$RUN/size-$k; bash "$RUN/consumers-four.sh" "$x/tree" "$x/out" "$x/t" >"$W/size-$k" 2>&1 & pids="$pids $!"; done
    for k in $pids; do wait "$k"; done
  done
  of() { awk -v k="$2" '$1 == k { print $2; f = 1 } END { if (!f) print 0 }' "$RUN/size-$1/out/sizes"; }
  for k in start whole steps stds_; do
    echo "\$ cat <run>/size-$k/out/sizes"; cat "$RUN/size-$k/out/sizes"
    check "$k: the four build" same "$(wc -l <"$RUN/size-$k/out/sizes")" 4
    note "$k: recalculate not linked $(( $(of $k c-eval) - $(of $k c-lexer) )), linked $(( $(of $k c-recalc) - $(of $k c-edit) ))"
  done
  a=$(( $(of start c-eval) - $(of start c-lexer) )); b=$(( $(of start c-recalc) - $(of start c-edit) ))
  control "49 bytes off is not within the limit" not within $((SIZE_EVAL + 49)) $SIZE_EVAL $SIZE_LIMIT
  if within "$a" $SIZE_EVAL $SIZE_LIMIT && within "$b" $SIZE_RECALC $SIZE_LIMIT; then check "the start is within $SIZE_LIMIT of the recorded $SIZE_EVAL and $SIZE_RECALC" true
  else check "the start is within $SIZE_LIMIT of the recorded $SIZE_EVAL and $SIZE_RECALC" false; finding "the start's sizes are not the recorded ones"; fi
  for l in "the 24 over ${PUSHED:0:7}:whole:start" "6216500, with the 128-bit steps, over the code:steps:whole" "the routines over std's:whole:stds_"; do
    IFS=: read -r l k c <<<"$l"
    note "$l: not linked $(( $(of "$k" c-eval) - $(of "$c" c-eval) - $(of "$k" c-lexer) + $(of "$c" c-lexer) )), linked $(( $(of "$k" c-recalc) - $(of "$c" c-recalc) - $(of "$k" c-edit) + $(of "$c" c-edit) ))"
  done
  note "### the 128-bit routines linked, by the names of the same program built with its symbols"
  for k in steps whole; do
    (cd "$RUN/size-$k/out/consumers" && CARGO_PROFILE_SIZE_STRIP=false CARGO_TARGET_DIR=$RUN/size-$k/t cargo build --offline --bin eval --features calc --profile size --target $I686) >"$W/sym-$k" 2>&1
    nm "$RUN/size-$k/t/$I686/size/eval" | awk '{ print $NF }' | sort -u >"$RUN/names-$k"
    echo "\$ nm <the program at $k> | grep -E '^__.*(ti|tidf|dfti)[0-9]?$'"; grep -E '^__.*(ti|tidf|dfti)[0-9]?$' "$RUN/names-$k"
  done
  check "no 128-bit division, remainder or conversion is linked" not grep -q -E '^__.*(ti|tidf|dfti)[0-9]?$|specialized_div_rem|u128_div' "$RUN/names-whole"
  control "at 6216500 the search finds them" grep -q -E '^__.*(ti|tidf|dfti)[0-9]?$' "$RUN/names-steps"
  control "the same names in 64 bits are found" grep -q -E '^__u?divdi3$' "$RUN/names-whole"
  rm -rf "$RUN"/size-start "$RUN"/size-whole "$RUN"/size-steps "$RUN"/size-stds_
}

lane_dense() {
  local d=$RUN/dense v
  note "## every routine as at f277c20 and as at the argument, over inputs dense in every power of 2 of its domain (ruling H 3)"
  mkdir "$d" "$d/src"
  cat >"$d/src/main.rs" <<'RS'
// Every routine of three precise.rs over inputs dense in every power of 2 of
// its domain: old (f277c20), new (the argument) and ctl (a copy without
// ATANH's branch). Prints each input where new or ctl is not old, and counts.
#![allow(dead_code)]
mod ctl;
mod new;
mod old;
use std::hint::black_box as bb;
type One = fn(f64) -> f64;
type Two = fn(f64, f64) -> f64;
struct Draw(u64);
impl Draw {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    /// A number from 2^e to 2^(e + 1), e from -1074, of the sign asked for.
    fn from(&mut self, e: i32, below_0: bool) -> f64 {
        let bits = if e < -1022 { let first = 1u64 << (e + 1074); first | self.next() >> 12 & (first - 1) }
            else { ((e + 1023) as u64) << 52 | self.next() >> 12 };
        f64::from_bits(bits | u64::from(below_0) << 63)
    }
}
/// The numbers tried in one power of 2: more where a result is neither the
/// argument nor a limit.
fn many(e: i32, n: u64) -> u64 { if (-120..=70).contains(&e) { n } else { n / 20 } }
struct Tally { name: &'static str, read: u64, powers: u64, new: u64, ctl: u64, lines: Vec<String> }
impl Tally {
    fn see(&mut self, x: f64, y: f64, r: [f64; 3]) {
        self.read += 1;
        let b = r.map(f64::to_bits);
        for (k, who) in [(1, "new"), (2, "ctl")] {
            if b[k] != b[0] {
                let c = if k == 1 { &mut self.new } else { &mut self.ctl };
                *c += 1;
                if k == 1 || *c <= 20 { self.lines.push(format!("{who} {} {:016x} {:016x} {:016x} {:016x}", self.name, x.to_bits(), y.to_bits(), b[0], b[k])); }
            }
        }
    }
}
fn one(name: &'static str, f: [One; 3], n: u64) -> Tally {
    let mut t = Tally { name, read: 0, powers: 0, new: 0, ctl: 0, lines: vec![] };
    let mut d = Draw(0x9e37_79b9_7f4a_7c15 ^ name.bytes().fold(7, |h, c| h * 31 + u64::from(c)));
    let all = |x: f64| { let x = bb(x); [f[0](x), f[1](x), f[2](x)] };
    let (low, high) = match name {
        "sin" | "cos" | "tan" => (-1074, 26),
        "asin" | "acos" | "atanh" => (-1074, -1),
        "sinh" | "cosh" => (-1074, 9),
        "acosh" => (0, 1023),
        _ => (-1074, 1023),
    };
    for e in low..=high {
        t.powers += 1;
        for i in 0..many(e, n) { let x = d.from(e, i & 1 == 1 && name != "acosh"); t.see(x, 0.0, all(x)); }
    }
    // The powers of 2 of the distance from 1, where these have an edge.
    if matches!(name, "asin" | "acos" | "atanh" | "acosh") {
        for e in -53..=-2 {
            t.powers += 1;
            for i in 0..n {
                let by = d.from(e, false);
                let x = if name == "acosh" { 1.0 + by } else if i & 1 == 1 { by - 1.0 } else { 1.0 - by };
                if x.abs() != 1.0 { t.see(x, 0.0, all(x)); }
            }
        }
    }
    // Beside the multiples of pi/2, k from every power of 2.
    if matches!(name, "sin" | "cos" | "tan") {
        for e in 0..=26 {
            t.powers += 1;
            for i in 0..n / 4 {
                let x = d.from(e, i & 1 == 1).trunc() * std::f64::consts::FRAC_PI_2;
                let x = f64::from_bits(x.to_bits() + (d.next() >> 61)); // up to 7 doubles on
                if x.abs() < 134_217_728.0 { t.see(x, 0.0, all(x)); }
            }
        }
    }
    t
}
fn two(name: &'static str, f: [Two; 3], n: u64) -> Tally {
    let mut t = Tally { name, read: 0, powers: 0, new: 0, ctl: 0, lines: vec![] };
    let mut d = Draw(0x1234_5678_9abc_def1);
    // Every power of 2 of the quotient, the second number's drawn beside it.
    for q in -2097..=2097 {
        t.powers += 1;
        for i in 0..many(q, n) {
            let (l, h) = ((-1074).max(-1074 - q), 1023.min(1023 - q));
            let b = l + (d.next() >> 33) as i32 % (h - l + 1);
            let (y, x) = (d.from(b + q, i & 1 == 1), d.from(b, i & 2 == 2));
            let (y, x) = (bb(y), bb(x));
            t.see(y, x, [f[0](y, x), f[1](y, x), f[2](y, x)]);
        }
    }
    t
}
fn main() {
    let n: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    macro_rules! ones { ($($f:ident)*) => { [$((stringify!($f), [old::$f as One, new::$f as One, ctl::$f as One])),*] } }
    let jobs = ones!(sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh);
    let out: Vec<Tally> = std::thread::scope(|s| {
        let mut h: Vec<_> = jobs.into_iter().map(|(name, f)| s.spawn(move || one(name, f, n))).collect();
        h.push(s.spawn(move || two("atan2", [old::atan2, new::atan2, ctl::atan2], n)));
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for t in &out { println!("count {} {} {} {} {}", t.name, t.powers, t.read, t.new, t.ctl); }
    for t in &out { for l in &t.lines { println!("{l}"); } }
}
RS
  cat >"$d/dense.py" <<'PY'
"""Each input where the results differ, with its value to 60 digits by the
reference maker, and which of the two is the double nearest to it.
Usage: dense.py <the maker> <the comparison's output> <new or ctl>"""
import importlib.util, struct, sys
from decimal import Decimal as D
s = importlib.util.spec_from_file_location("maker", sys.argv[1]); m = importlib.util.module_from_spec(s); s.loader.exec_module(m)
u = lambda h: struct.unpack(">d", bytes.fromhex(h))[0]
worse = better = neither = 0
for line in open(sys.argv[2]):
    who, *f = line.split()
    if who != sys.argv[3]: continue
    name, a, b, old, now = f
    v = m.atan2(D(u(a)), D(u(b))) if name == "atan2" else m.F[name](D(u(a)))
    right = f"{m.bits(m.nearest(v) + 0.0):016x}"
    if old == right: worse += 1; say = "WORSE: f277c20 has the nearest, this has not"
    elif now == right: better += 1; say = "better: this has the nearest, f277c20 has not"
    else: neither += 1; say = "neither has the nearest"
    print(f"{name} {a} {b}: f277c20 {old}, this {now}, the value {v:.59e}: {say}")
print(f"{sys.argv[3]}: worse {worse}, better {better}, neither {neither}")
PY
  printf '[package]
name = "dense"
version = "0.0.0"
edition = "2024"
[workspace]
[profile.release]
opt-level = 3
' >"$d/Cargo.toml"; cp rust-toolchain.toml "$d/"
  for v in old:f277c20 new:$CODE ctl:$CODE; do git show "${v#*:}:$C/eval/precise.rs" | sed '/^#\[cfg(test)\]$/,$d' >"$d/src/${v%%:*}.rs"; done
  python3 -I - "$d/src/ctl.rs" <<'PY'
import sys
p = sys.argv[1]; t = open(p).read()
i = t.index("pub(super) fn atanh"); j = t.index("    if x.abs() < SMALL {", i); k = t.index("    let size", j)
assert j - i < 50 and k - j < 60
open(p, "w").write(t[:j] + t[k:])
PY
  echo "\$ diff <the argument's> <ctl, without ATANH's branch>"; diff "$d/src/new.rs" "$d/src/ctl.rs"
  echo "\$ diff <f277c20's> <the argument's>"; diff "$d/src/old.rs" "$d/src/new.rs"
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-dense cargo build --release) >"$W/dense-build" 2>&1; RC=$?; grep -E '^(error|warning: unused)' "$W/dense-build"
  check "the comparison builds" same "$RC" 0
  echo "\$ dense 200000 (its counts: routine, powers of 2, inputs, results of the argument that are not f277c20's, of ctl)"
  "$RUN/t-dense/release/dense" 200000 >"$W/dense-out" 2>"$W/dense-err"; RC=$?; grep '^count' "$W/dense-out"; cat "$W/dense-err"
  check "it exits 0 with thirteen counts" same "$RC:$(grep -c '^count' "$W/dense-out")" 0:13
  echo "\$ python3 -I dense.py <the maker> <its output> new"; python3 -I "$d/dense.py" "$PHASE/scripts/make-reference.py" "$W/dense-out" new >"$W/dense-new"; cat "$W/dense-new"
  echo "\$ python3 -I dense.py <the maker> <its output> ctl"; python3 -I "$d/dense.py" "$PHASE/scripts/make-reference.py" "$W/dense-out" ctl >"$W/dense-ctl"; cat "$W/dense-ctl"
  check "each differing input has its line" same "$(grep -c '^[a-z0-9]* [0-9a-f]\{16\} ' "$W/dense-new")" "$(awk '/^count/ { s += $5 } END { print s + 0 }' "$W/dense-out")"
  if grep -q '^new: worse 0,' "$W/dense-new"; then check "no result that f277c20 had as the nearest double is another now" true; else check "no result that f277c20 had as the nearest double is another now" false; finding "a wrong value: what was taken out comes back (ruling H 3)"; fi
  control "without ATANH's branch the comparison finds wrong values, of atanh alone" same "$(grep -c -E '^ctl: worse [1-9]' "$W/dense-ctl"):$(awk '/^count/ && $6 > 0 { print $2 }' "$W/dense-out" | xargs)" 1:atanh
  rm -rf "$d"
}

lane_choices() {
  local v d t
  note "## COMBIN and PERMUT against exact whole numbers"
  python3 -I - "$RUN/choices.txt" <<'PY'
"""Every COMBIN(n,k), n to 1100, k to n/2, and PERMUT(n,k), n to 400, k to n or
the first past 10^310; the nearest double is Python's float() of the whole number."""
import struct, sys
out = open(sys.argv[1], "w")
def put(divide, n, k, whole):
    try:
        bits = struct.pack(">d", float(whole)).hex()
    except OverflowError:
        bits = "past"
    out.write(f"{divide} {n} {k} {bits}\n")
for n in range(1, 1101):
    c = 1
    for k in range(n // 2 + 1):
        put(1, n, k, c)
        c = c * (n - k) // (k + 1)
for n in range(1, 401):
    p = 1
    for k in range(n + 1):
        put(0, n, k, p)
        p *= n - k
        if p > 10**310:
            break
PY
  note "$(python3 --version); $(wc -l <"$RUN/choices.txt") values"
  for v in whole wrong; do
    d=$RUN/choices-$v; mkdir "$d"; git archive "$CODE" | tar -x -C "$d"
    [ $v != wrong ] || sed -i 's|wide = wide.div(Pair::new(done));|wide = Pair::new(wide.double() / done);|' "$d/$C/eval/whole.rs"
    cat >>"$d/$C/eval/whole/tests.rs" <<'RS'

#[test]
fn all_choices() {
    let (mut read, mut bad) = (0, 0);
    for line in std::fs::read_to_string(std::env::var("CHOICES").unwrap()).unwrap().lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let got = match super::choices(f[1].parse().unwrap(), f[2].parse().unwrap(), f[0] == "1") {
            Value::Number(x) => format!("{:016x}", x.to_bits()),
            _ => "past".to_owned(),
        };
        read += 1;
        bad += usize::from(got != f[3]);
    }
    println!("read {read}, not the nearest {bad}");
}
RS
    echo "\$ (cd <run>/choices-$v && cargo test --release --locked -p emend-calc --lib all_choices -- --nocapture)"
    (cd "$d" && CHOICES=$RUN/choices.txt CARGO_TARGET_DIR=$RUN/t-choices cargo test --release --locked -p emend-calc --lib all_choices -- --nocapture) >"$W/choices-$v" 2>&1
    grep -E '^read|^error|^test result' "$W/choices-$v"
  done
  check "the code gives the nearest double each time" grep -q -x "read $(wc -l <"$RUN/choices.txt"), not the nearest 0" "$W/choices-whole"
  control "with the quotient's low part dropped it does not" grep -q -E '^read [0-9]+, not the nearest [1-9]' "$W/choices-wrong"
  note "### the reference tables, made again and held against the committed ones"
  mkdir "$RUN/reference"
  check "the maker's sha256 is 243ca9806869f6a33f4a4a27020391a1e488aa462082cb59600d5cff36fc46f6" same "$(sha "$PHASE/scripts/make-reference.py")" 243ca9806869f6a33f4a4a27020391a1e488aa462082cb59600d5cff36fc46f6
  run "$W/make" python3 -I "$PHASE/scripts/make-reference.py" "$RUN/reference"
  for d in "values.txt precise" "whole.txt whole" "exact.txt whole exact.txt"; do
    read -r v d t <<<"$d"; t=${t:-reference.txt}
    git show "$CODE:$C/eval/$d/$t" | grep -v '^#' >"$W/table-$d"
    check "$d/$t is $v made again, $(wc -l <"$W/table-$d") lines" same "$(sha "$W/table-$d")" "$(grep -v '^#' "$RUN/reference/$v" | sha256sum | cut -d' ' -f1)"
  done
  echo "\$ cat <run>/reference/checksums.txt"; cat "$RUN/reference/checksums.txt"
  check "each of the 13 checksums stands in precise/tests.rs" same "$(cut -d' ' -f4 "$RUN/reference/checksums.txt" | while read -r v; do git show "$CODE:$C/eval/precise/tests.rs" | tr -d _ | grep -c -i "$v"; done | sort | uniq -c | xargs)" "13 1"
  rm -rf "$RUN"/choices-whole "$RUN"/choices-wrong "$RUN/choices.txt"
}

lane_older() {
  local T=$RUN/t-older B=$RUN/base-tree now old e k want refused name
  now=$T/release/calc-survey; old=$RUN/t-base/release/calc-survey
  mkdir "$RUN/older" "$B"; git archive "$PUSHED" | tar -x -C "$B"
  note "## the older case files, by calc-survey at ${PUSHED:0:7} and at the argument (specs/0075, what carries from part 1)"
  SHOW="CARGO_TARGET_DIR=<run>/t-older cargo build --locked --release -p calc-survey"
  run "$W/build-now" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey; check "calc-survey builds at the argument" same "$RC" 0
  SHOW="(cd <run>/base-tree && CARGO_TARGET_DIR=<run>/t-base cargo build --locked --release -p calc-survey)"
  run "$W/build-old" env -C "$B" CARGO_TARGET_DIR="$RUN/t-base" cargo build --locked --release -p calc-survey; check "calc-survey builds at ${PUSHED:0:7}" same "$RC" 0
  for e in $OLDER; do
    IFS=: read -r k want refused <<<"$e"; name=$RUN/older/$k
    check "$k.txt is one file at both commits" git diff --quiet "$PUSHED" "$CODE" -- "tools/calc-survey/cases/$k.txt"
    "$old" --cases-write "tools/calc-survey/cases/$k.txt" "$name-old.xlsx" excel >/dev/null; "$now" --cases-write "tools/calc-survey/cases/$k.txt" "$name.xlsx" excel >/dev/null
    check "$k: both write one workbook, byte for byte" cmp -s "$name-old.xlsx" "$name.xlsx"
    echo "\$ calc-survey --cases-results tools/calc-survey/cases/$k.txt <run>/older/$k.xlsx $k (each to a file)"
    "$old" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.old"; "$now" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.now"
    note "$k: lines $(wc -l <"$name.old") and $(wc -l <"$name.now"), refused $(grep -c 'refused by emend-calc' "$name.old") and $(grep -c 'refused by emend-calc' "$name.now"), sha256 $(sha "$name.old") and $(sha "$name.now")"
    check "$k: $want lines, $refused refused" same "$(wc -l <"$name.now"):$(grep -c 'refused by emend-calc' "$name.now")" "$want:$refused"
    diff "$name.old" "$name.now"
    if cmp -s "$name.old" "$name.now"; then check "$k: every value is the one of ${PUSHED:0:7}" true; else check "$k: every value is the one of ${PUSHED:0:7}" false; finding "$k: an older value changed"; fi
  done
  awk -F '\t' -v OFS='\t' 'NR == 5 { $6 = $6 "1" } { print }' "$RUN/older/0068.old" >"$RUN/ctl/older"
  control "with one value changed in a copy the comparison fails, by one line" same "$(cmp -s "$RUN/ctl/older" "$RUN/older/0068.now"; echo $?):$(diff "$RUN/ctl/older" "$RUN/older/0068.now" | grep -c '^<')" 1:1
}

lane_corpus() {
  local T=$RUN/t-survey CP=$RUN/corpus-copies fresh=$RUN/whole.txt n
  note "## the corpus, on copies"
  sha "$TESTING/manifest.tsv" >"$W/manifest-before"
  if ! intact "$TESTING"; then check "the corpus equals its manifest before the run" false; finding "the corpus is not its manifest's; nothing read"; return; fi
  check "the corpus, 39 files, equals its manifest before the run" true
  mkdir "$CP" && cp "$TESTING"/corpus/* "$CP/"
  check "39 copies" same "$(find "$CP" -type f | wc -l)" 39
  note "### the whole-workbook recalculation"
  SHOW="CARGO_TARGET_DIR=<run>/t-survey cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  echo "\$ calc-survey --whole <copies> (output to a file)"
  env -u CALC_SURVEY_VALUES -u CALC_SURVEY_CELLS "$T/release/calc-survey" --whole "$CP" >"$fresh" 2>"$W/whole.err"; RC=$?
  note "exit $RC; $(wc -l <"$fresh") lines; stderr bytes $(wc -c <"$W/whole.err"); sha256 $(sha "$fresh")"
  check "--whole exits 0 with nothing on stderr" same "$RC:$(wc -c <"$W/whole.err")" 0:0
  grep -E '^summary	' "$fresh"
  check "its summary says whole yes" grep -q -x 'summary	whole	yes' "$fresh"
  check "the base is m12p4-p3's logged output" same "$(sha "$BASE")" "$BASE_SHA"
  # Ruling H 7: the lines the base cannot have. Each function's are DMIN's
  # eight of the base, each class's split_character's six, all 0 or unproven.
  local f k names added=$RUN/added.txt rest=$RUN/whole-less-new.txt
  grep -E '\.fn\.DMIN(\.|	)|^function	DMIN	' "$BASE" >"$W/dmin"; grep -F split_character "$BASE" >"$W/split"
  check "the base has eight lines of DMIN and six of split_character, each 0 or unproven" same "$(wc -l <"$W/dmin"):$(wc -l <"$W/split"):$(cat "$W/dmin" "$W/split" | grep -c -v -E '	(0|unproven)$')" 8:6:0
  { for f in $NEWER $P1; do sed "s/DMIN/$f/" "$W/dmin"; done; for k in $KEYS; do sed "s/split_character/$k/" "$W/split"; done; } | sort >"$added"
  check "they are 55 x 8 + 6 = 446 lines" same "$(sort -u "$added" | wc -l)" 446
  names=$(echo "$NEWER $P1" | sed 's/[.]/[.]/g; s/ /|/g')
  echo "\$ grep -E '(fn[.]|^function<tab>)(<the 55 names>)([.]|<tab>)|$KEYS' <the fresh output>"; grep -E "(fn[.]|^function	)($names)([.]|	)|$KEYS" "$fresh" | tee "$W/new-lines"
  check "no line names not_yet_computed" not grep -q not_yet_computed "$fresh"
  check "the lines of the 55 and of the class are those 446, each 0 or unproven" same "$(sort "$W/new-lines" | sha256sum)" "$(sha256sum <"$added")"
  check "the base has no line of the 24" not grep -q -E "(fn[.]|^function	)($(echo "$P1" | tr ' ' '|'))([.]|	)" "$BASE"
  grep -v -x -F -f "$added" "$fresh" >"$rest"
  echo "\$ cmp <the base> <the fresh output less those lines>"; cmp "$BASE" "$rest" 2>&1; RC=${PIPESTATUS[0]}
  check "the rest is the base byte for byte: no count over the 39 changed" same "$RC" 0
  echo "\$ diff <the base> <the fresh output less those lines>"; diff "$BASE" "$rest"
  [ "$RC" = 0 ] || finding "the counts over the 39 changed: the phase stops for planning's reading (ruling I 6)"
  sed 's/\(fn.COMBIN.read	\)0$/\11/' "$fresh" | grep -v -x -F -f "$added" >"$RUN/ctl/whole"
  control "with one of those lines counting 1 the rest is not the base" same "$(cmp -s "$BASE" "$RUN/ctl/whole"; echo $?):$(diff "$BASE" "$RUN/ctl/whole" | grep -c '^[<>]')" 1:1
  if intact "$TESTING"; then check "the corpus equals its manifest after the run" true; else check "the corpus equals its manifest after the run" false; finding "THE CORPUS CHANGED"; fi
  check "the manifest is the one before the run" same "$(sha "$TESTING/manifest.tsv")" "$(cat "$W/manifest-before")"
  mkdir "$RUN/ctl/t" "$RUN/ctl/t/corpus"; cp "$TESTING/manifest.tsv" "$RUN/ctl/t/"; cp "$CP"/* "$RUN/ctl/t/corpus/"
  control "the copies pass the same test" intact "$RUN/ctl/t"
  printf x >>"$(find "$RUN/ctl/t/corpus" -type f | sort | head -n 1)"
  control "one copy with a byte added fails it" not intact "$RUN/ctl/t"
  rm -rf "$CP" "$RUN/ctl/t"
  check "the copies are deleted" [ ! -e "$CP" ]
}

space_ok() { awk 'NR == 2 { ok = $1 != "tmpfs" && $2 >= 40 } END { exit !ok }' "$1"; }
private_paths() { grep -c -E -e "$HOME(/|\$)" -e '/(var/)?tmp/[A-Za-z0-9]' "$1"; } # the home directory, or a file under a temporary one
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local l a b c; local -A pid
  note "specs/0075 P1, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p2-p1, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
  note "script sha256 $(sha "$SELF")"
  note "this script, as run:"; sed 's/^/#     /' "$SELF"
  note "## the environment"
  check "ANTHROPIC_API_KEY is unset" [ -z "${ANTHROPIC_API_KEY+set}" ]
  run "$W/rustc" rustc --version
  check "rustc is the pinned one" grep -q "^rustc $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml) " "$W/rustc"
  check "40 GiB free" [ "$(df -B1G --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge 40 ]
  local probe; probe=$(mktemp -d)
  check "a new temporary directory is under the run's (ruling N 2)" same "$(dirname "$probe")" "$RUN/temporary"
  run "$W/df" df -B1G --output=fstype,avail "$TMPDIR"
  check "its disk is no memory disk and has 40 GiB free" space_ok "$W/df"
  printf 'Type Avail\ntmpfs 99\n' >"$RUN/ctl/df-1"; printf 'Type Avail\next4 39\n' >"$RUN/ctl/df-2"
  control "a planted memory disk fails that" not space_ok "$RUN/ctl/df-1"
  control "a planted disk with 39 GiB fails it" not space_ok "$RUN/ctl/df-2"
  if ! space_ok "$W/df"; then note "stopped before the lanes: no space"
  elif commits && write_changes; then
    for l in $LANES; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in $LANES; do wait "${pid[$l]}"; done
    for l in $LANES; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-* "$RUN"/base-tree "$RUN"/temporary
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$REPO#<repo>#g" -e "s#$TESTING#<testing>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#     # e: no x\n' >"$RUN/ctl/tally"
{ control "the tally of a planted log is 2 1 1" same "$(tally "$RUN/ctl/tally")" "2 1 1"
  check "no home path and no temporary path in the log" same "$(private_paths "$RUN/run.log")" 0
  printf 'a %s/x\nb /%s/x\nc /var/%s/x\nd <home>/x\n' "$HOME" tmp tmp >"$RUN/ctl/paths"
  control "the same count over a planted text of three such lines and a clean one is 3" same "$(private_paths "$RUN/ctl/paths")" 3; } >>"$RUN/run.log"
read -r a b c <<<"$(tally "$RUN/run.log")"
rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/run.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/run.log"
exit "$rc"
