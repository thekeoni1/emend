#!/usr/bin/env bash
# Milestone 14 part 3 P1 (specs/0076-calc-financial-database-and-limits.md,
# ruling A): the driver. It checks the chain from the pushed main; then, in ten
# lanes side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) the
# tests on both targets, the core's budget and the search for the platform's
# routines, (4) to (6) each rule changed in a copy, with the test that fails,
# (7) the whole-workbook recalculation over the 39 against Milestone 14 part
# 2's last logged output, (8) the five older case files at e7eda0b and at the
# code commit, each value that moves listed, (9) the size of the move on i686,
# (10) the values: the reference table made again, 432000 results and 17918
# calls against exact values, IRR and RATE next to -1, the old callers' results on both targets, the
# time of each routine, IRR's and RATE's runs, and Excel's held answers.
#
# Usage: RUN_DIR=<dir> bash m14p3-p1-run.sh <dry|run|rows> <HEAD, the code commit or a doc commit after it>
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
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ] && [ "$MODE" != rows ]; }; then echo "usage: RUN_DIR=<dir> bash m14p3-p1-run.sh <dry|run|rows> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p3-p1
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
# Ruling N 2: every lane's temporary files are on the run's own disk.
export TMPDIR=$RUN/temporary; mkdir "$TMPDIR" || exit 2
cd "$REPO" || exit 2

readonly PUSHED=e7eda0b0895c56a94a379ec717e9cd3b3e0546e0
readonly SPEC=specs/0076-calc-financial-database-and-limits.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="3440d0c:ROADMAP.md,specs/0075-calc-math-and-statistics.md 4d7661c:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md 022015d:specs/0076-calc-financial-database-and-limits.md d6db3fe:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/math.rs,crates/emend-calc/src/eval/math/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/held.txt,crates/emend-calc/src/eval/precise/powers.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc/tests.rs 394591c:specs/0076-calc-financial-database-and-limits.md 8af3f80:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs 3063cf0:specs/0076-calc-financial-database-and-limits.md 0fdb799:specs/0076-calc-financial-database-and-limits.md 0cff57b:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise/reciprocals.txt,crates/emend-calc/src/eval/precise/tests.rs cee5c24:specs/0076-calc-financial-database-and-limits.md d93e9da:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 2deb74b:specs/0076-calc-financial-database-and-limits.md 30c8cc2:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 0aa92dd:specs/0076-calc-financial-database-and-limits.md f2dc6c8:crates/emend-calc/src/eval/precise/tests.rs ad59067:specs/0076-calc-financial-database-and-limits.md ffe764a:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs"
# P1's code, and the commit it follows.
readonly CODE_AT=ffe764a CODE_BEFORE=022015d
# The documents, as planning sent them.
readonly SHAS="3440d0c:ROADMAP.md:1f7a9e93fbdadc59667a25914edad3708f48d379508f316d0d193f056dca1c7d 3440d0c:specs/0075-calc-math-and-statistics.md:db4ce27e69af8bcba8a654b7a277fa6a39acde719ade9e9070a7e833e48f0b67 4d7661c:ROADMAP.md:d4e1092aa6e834a7bfea39f1d60fe337bd93986df99be956d8abe25027e39741 4d7661c:specs/0076-calc-financial-database-and-limits.md:cc38517064abc92cc15742f83ac6bdd61484060ca7dc2f973334c51c4762b038 022015d:specs/0076-calc-financial-database-and-limits.md:f86abc35db00b29577d16e9a69345481a8eee258fd213645d77da99e62bd182a 394591c:specs/0076-calc-financial-database-and-limits.md:ea10cfd9e35e907452c976e795d0da905c1f8498c0c52ace335b401c392ba7bf 3063cf0:specs/0076-calc-financial-database-and-limits.md:5208101465fc6db5c71c8299a0c29f901c927546319fa5c0bd92fb1bf175d70e 0fdb799:specs/0076-calc-financial-database-and-limits.md:410b22369e84f5b7204b3a8f2bfb38d8b4746a28d7d6bb44038933de7112aa1b cee5c24:specs/0076-calc-financial-database-and-limits.md:a5d2335e69efc13939a880be14b6f57ada2ac740c0b064a4f151383559b93b60 2deb74b:specs/0076-calc-financial-database-and-limits.md:4d40ee1fdda2b205911109faa96b762deeb8b8c01c6c09d31cc2fae91157787b 0aa92dd:specs/0076-calc-financial-database-and-limits.md:3f1618591391a89b4606cc5d9b383677f8c3b2f2dd6f7b0ce9e7b0e4b473c091 ad59067:specs/0076-calc-financial-database-and-limits.md:3e83f7a9fdbd5b0906653d9e0423f5524422c6df7a18cea2a8bb5dd3a33367f6"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 516 (records/logs/m14p2-p3/run.log line 1077) and 11 new; the tools' as there.
readonly TESTS="emend-calc:533:--lib calc-survey:151: ref-survey:31:"
readonly NEW_TESTS="eval::precise::tests::the_powers_and_logarithms_give_the_nearest_double eval::precise::tests::the_powers_and_logarithms_give_one_checksum eval::precise::tests::exact_powers_and_logarithms_are_exact eval::precise::tests::a_negative_base_past_34_keeps_its_sign_and_size eval::precise::tests::a_power_halfway_goes_to_the_even_double eval::precise::tests::a_result_below_the_doubles_is_rounded_once_or_0 eval::precise::tests::the_running_discounts_are_the_ones_worked_alone eval::precise::tests::the_held_excel_doubles_of_the_moved_functions eval::financial::tests::the_financial_functions_give_one_checksum eval::tests::a_power_below_the_doubles_is_0_and_a_subnormal_one_is_kept recalc::tests::p1_each_of_the_moved_functions_is_computed_and_written eval::financial::tests::irr_is_refused_where_a_step_reaches_a_rate_of_minus_1 eval::financial::tests::irr_and_rate_have_no_numbers_at_a_rate_of_minus_1 eval::financial::tests::a_run_whose_sum_of_sizes_is_infinite_settles_by_its_value eval::precise::tests::the_reciprocals_nearest_a_middle_are_the_nearest_doubles eval::precise::tests::a_power_of_a_square_on_a_middle_goes_to_the_even_double eval::precise::tests::a_discount_on_the_middle_of_0_and_the_least_double_is_0"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m14p2-p2/run-5.log line 6609 gives its sha256.
readonly BASE=$BUILD/m14p2-p2/logged5/whole.txt
readonly BASE_SHA=71dc9f1d3ea0744c638ba2fcae762ce6f46c0fab692cf2ec112e59caccfcc728
# records/logs/m14p2-p3/run.log line 2212: recalculate not linked, linked;
# the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=385384 SIZE_RECALC=517608 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
readonly OLDER="0068:432:0 0069:301:14 0070:145:9 0074:373:11 0075:790:2"
# This phase's scripts, each with its sha256.
readonly TOOLS="make-powers.py:1d864707249bbf24fbc3d820a80b72765b81a11dabf9daf09057b594920bd8fe reciprocal.py:9cb6996bc28aeb0ea61976c847be6ddcce04492d53f8d1eebd0253153e255022 make-reciprocals.py:65a5d0de4421933f024b366417dbf6803147805537594ef30f2a0db1dc0014d2 probe.rs:e4df7fcfadac6015678a0417678b8b33f5cb88d09668c4cee50a77eda81997bb raw-tail.rs:b9044ae75ad4ea4f970cee4b7df9da299e0d7a2941e9a2c3cd1cf812c4d88812 acc.py:b300ae08d8787e9ce1c7547b33895842b4ff5480e70a15bde67aefa3bfa5b42d fin.py:5bb8b4557d51ff3b0b2104cee49cc194484e548961fbcc3e7988c481bab9fb60 held-list.py:2c22f439e6d08b366016f1869213df13c757accd8a1dc0657b3bd2b790f1931f held.rs:e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 held-count.py:23fbd0c6f51ef6f6aa763888ab40cf969ac4c8559932f0f90513815f2f658133 sweep.py:e0caf6d2ace7c55e3b4ee356aa36cfa12f33b83a8da9df44124c834491ecdd0b settles.py:faeb0f33fdc09b950ef84873004e441d4a20d8c225b3d7a9e4752efbe666484b edge-calls.py:352329dd1b58249f2c67e6787fcab312747f264163a705e34dbb2daf43180e82 edges.py:7aa9c19c03a3bad437259672ecb58ba29256f3e431e6f18f360fabd42533d890 moves.py:ef9542366c90c44f983b92de12b7632db4eb3763d5783e8dcdc75eab0bde8bb8 rows.tsv:f916240edcdaaf45d88b54e3b7ac5a688db82e65f87ba95c3e39618b1c379ef2 squares.py:98173b8778fb7e9494324f48d2054659f7bfaa9dee8ae94fe58daa038a7cbada"
if [ "$MODE" = rows ]; then LANES="changes1 changes2 changes3"; else LANES="gate privacy tests changes1 changes2 changes3 corpus older size values"; fi; readonly LANES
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
  check "recalc.rs, recalc/book.rs, graph.rs, aggregate.rs, functions.rs, numeric.rs, statistics.rs, angles.rs and whole.rs do not change" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/recalc.rs" "$C/recalc/book.rs" "$C/graph.rs" "$C/eval/aggregate.rs" "$C/eval/functions.rs" "$C/eval/numeric.rs" "$C/eval/statistics.rs" "$C/eval/angles.rs" "$C/eval/whole.rs"
  control "eval/math.rs does" not git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/math.rs"
  check "the old callers' reference tables do not change" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/precise/reference.txt" "$C/eval/precise/lists.txt" "$C/eval/precise/kinds.txt" "$C/eval/precise/zeros.txt"
  echo "\$ git diff $CODE_BEFORE $CODE_AT, the lines taken out of the tests"; git diff "$CODE_BEFORE" "$CODE_AT" -- $(git diff --name-only "$CODE_BEFORE" "$CODE_AT" | grep 'tests[.]rs$') | grep -E '^-[^-]' | tee "$W/gone"
  check "they are eight: NPV(1E308,...), a comment and two lines of LOG's test, three expected values, one import comment" same "$(wc -l <"$W/gone")" 8
  for f in $TOOLS; do check "scripts/${f%:*} has its sha256 ${f#*:}" same "$(sha "$PHASE/scripts/${f%:*}")" "${f#*:}"; done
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
  note "## the platform's routines (specs/0076, the first item)"
  search() { # <source directory>: calls outside the tests, comments left out
    grep -rnE '([.]|f64::|f32::)(exp|exp2|exp_m1|ln|ln_1p|log|log2|log10|powf|powi|cbrt|sin|cos|tan|sin_cos|asin|acos|atan|atan2|sinh|cosh|tanh|asinh|acosh|atanh|hypot|mul_add)\b' "$1" --include='*.rs' | grep -v -E '(^|/)tests(/[^:]*)?[.]rs:' | grep -v -E '^[^:]*:[0-9]+: *//'
  }
  echo "\$ the search in $C"; search "$C"
  check "no code of emend-calc outside the tests calls one" same "$(search "$C" | wc -l)" 0
  mkdir "$RUN/ctl/old"; git archive "$PUSHED" "$C" | tar -x -C "$RUN/ctl/old"
  echo "\$ the search at ${PUSHED:0:7}"; search "$RUN/ctl/old" | sed 's#^.*/src/#src/#'
  control "at ${PUSHED:0:7} it finds 16 lines" same "$(search "$RUN/ctl/old" | wc -l)" 16
  printf 'fn a(x: f64) -> f64 {\n    f64::ln(x) + x.powi(2)\n}\n' >"$RUN/ctl/old/planted.rs"
  control "a planted call is found" same "$(search "$RUN/ctl/old" | grep -c planted)" 1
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
  local k=$1 d=$RUN/changes-$1 f n=0 tried=0 name t; f=$d/$C
  mkdir "$d"; git archive "$CODE" | tar -x -C "$d"; cp -r "$f" "$RUN/src-kept-$k"
  attempt() { # <name> <test> <target>
    diff -r "$RUN/src-kept-$k" "$f"; tried=$((tried + 1))
    echo "\$ (cd <run>/changes-$k && cargo test --locked --target $3 -p emend-calc --lib)  # $n: $1"
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target "$3" -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
    grep -E '^test .* \.\.\. FAILED$|^test result|^error|^wrong counts' "$W/change-$k"
    control "$n: without $1, $2 fails, $3" same "$RC:$(grep -c -x -F "test $2 ... FAILED" "$W/change-$k")" 101:1
  }
  restore() { rm -rf "${f:?}"; cp -r "$RUN/src-kept-$k" "$f"; }
  while IFS=$'\t' read -r name _ _ _ t; do
    n=$((n + 1)); [ $((n % 3)) = $((k % 3)) ] || continue
    if python3 -I "$RUN/remove.py" "$RUN/changes.tsv" "$n" "$f"; then
      attempt "$name" "$t" x86_64-unknown-linux-gnu
      # musl's log10 gives the nearest double of the 10000 inputs too: host alone.
      case "$name" in "the platform's exp" | "the platform's powf") attempt "$name" "$t" $I686 ;; esac
    else check "$n: $name: the text is found once" false; fi
    restore
  done <"$RUN/changes.tsv"
  note "changes tried in this lane: $tried"
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/change-$k")" "0:533"
  rm -rf "$d" "$RUN/src-kept-$k"
}
lane_changes1() { changes 1; }
lane_changes2() { changes 2; }
lane_changes3() { changes 3; }

write_changes() {
  cp "$PHASE/scripts/rows.tsv" "$RUN/changes.tsv"
  echo "\$ cat <run>/changes.tsv"; cat "$RUN/changes.tsv"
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
  check "63 rows of rules" same "$(wc -l <"$RUN/changes.tsv")" 63
}

lane_size() {
  local w k x a b pids=""
  note "## the evaluator's consumers, $I686, profile size, each in a directory whose name has one length"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  for w in "start:$PUSHED" "whole:$CODE"; do
    k=${w%%:*}; x=$RUN/size-$k; mkdir "$x" "$x/tree" "$x/out"; git archive "${w#*:}" | tar -x -C "$x/tree"
    bash "$RUN/consumers-four.sh" "$x/tree" "$x/out" "$x/t" >"$W/size-$k" 2>&1 & pids="$pids $!"
  done
  for k in $pids; do wait "$k"; done
  of() { awk -v k="$2" '$1 == k { print $2; f = 1 } END { if (!f) print 0 }' "$RUN/size-$1/out/sizes"; }
  for k in start whole; do
    echo "\$ cat <run>/size-$k/out/sizes"; cat "$RUN/size-$k/out/sizes"
    check "$k: the four build" same "$(wc -l <"$RUN/size-$k/out/sizes")" 4
    note "$k: recalculate not linked $(( $(of $k c-eval) - $(of $k c-lexer) )), linked $(( $(of $k c-recalc) - $(of $k c-edit) ))"
  done
  a=$(( $(of start c-eval) - $(of start c-lexer) )); b=$(( $(of start c-recalc) - $(of start c-edit) ))
  control "49 bytes off is not within the limit" not within $((SIZE_EVAL + 49)) $SIZE_EVAL $SIZE_LIMIT
  check "the start is within $SIZE_LIMIT of the recorded $SIZE_EVAL and $SIZE_RECALC" eval 'within "$a" $SIZE_EVAL $SIZE_LIMIT && within "$b" $SIZE_RECALC $SIZE_LIMIT'
  note "the move alone: not linked $(( $(of whole c-eval) - $(of whole c-lexer) - a )), linked $(( $(of whole c-recalc) - $(of whole c-edit) - b ))"
  rm -rf "$RUN"/size-start "$RUN"/size-whole
}

lane_values() {
  local S=$PHASE/scripts d=$RUN/values v t k f; mkdir "$d" "$d/made" "$d/src"
  note "## the reference table made again"
  run "$W/make" python3 -I -B "$S/make-powers.py" "$d/made"
  check "powers.txt is the committed one, byte for byte" same "$(sha "$d/made/powers.txt")" "$(git show "$CODE:$C/eval/precise/powers.txt" | sha256sum | cut -d' ' -f1)"
  echo "\$ cat <run>/values/made/checksums.txt"; cat "$d/made/checksums.txt"
  check "each of the 8 checksums stands in precise/tests.rs" same "$(awk '{ print $NF }' "$d/made/checksums.txt" | while read -r v; do git show "$CODE:$C/eval/precise/tests.rs" | tr -d _ | grep -c "$v"; done | sort | uniq -c | xargs)" "8 1"
  note "### every double whose reciprocal lies within 28 2^-k of the middle of two doubles, k 102 to 107, by factoring"
  python3 -I -c 'for k in range(102, 108):
  for c in range(1, 29):
    for s in (1, -1): print(2**k + s * c)' >"$d/numbers"
  xargs -P 6 -n 1 factor <"$d/numbers" >"$d/factors"; python3 -I -B "$S/reciprocal.py" "$d/factors" >"$d/reciprocals"
  note "numbers factored $(wc -l <"$d/factors"), doubles found $(wc -l <"$d/reciprocals")"
  check "336 numbers are factored" same "$(wc -l <"$d/factors")" 336
  python3 -I -B "$S/make-reciprocals.py" "$d/reciprocals" >"$d/made/reciprocals.txt"
  check "reciprocals.txt is the committed one, byte for byte" same "$(sha "$d/made/reciprocals.txt")" "$(git show "$CODE:$C/eval/precise/reciprocals.txt" | sha256sum | cut -d' ' -f1)"

  for v in before:$PUSHED after:$CODE; do git show "${v#*:}:$C/eval/precise.rs" | sed '/^#\[cfg(test)\]$/,$d' >"$d/src/${v%%:*}_p.rs"; done
  cat "$d/src/after_p.rs" "$S/raw-tail.rs" >"$d/src/raw.rs"; cp "$S/probe.rs" "$d/src/main.rs"; cp rust-toolchain.toml "$d/"
  printf '[package]\nname = "probe"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n' >"$d/Cargo.toml"
  for t in x86_64-unknown-linux-gnu $I686; do
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-values cargo build --release --target "$t") >"$W/probe-$t" 2>&1; check "the probe builds, $t" same "$?" 0
  done
  P() { "$RUN/t-values/$1/release/probe" "$2" "$3"; }
  note "## each routine and each old caller over the note's inputs, before (${PUSHED:0:7}) and after, on both targets (ruling A 6)"
  for t in x86_64-unknown-linux-gnu $I686; do
    echo "\$ probe sum 40000  # $t"; P "$t" sum 40000 | tee "$d/sum-$t"
    echo "\$ probe moved 40000  # $t: each result of an old caller that moves"; P "$t" moved 40000 | tee "$d/moved-$t"
    check "$t: no result of the seven old callers moves, of 440000" same "$(wc -l <"$d/moved-$t"):$(grep -E '^(sinh|cosh|tanh|asinh|acosh|atanh|geo) ' "$d/sum-$t" | awk '{ r += $3; m += $9 } END { print r, m }')" "0:440000 0"
  done
  own() { awk '{ print $1, $3, $7 }' "$1"; }
  check "the crate's results are the same bits on both targets, 15 checksums" same "$(own "$d/sum-$I686" | wc -l):$(own "$d/sum-$I686")" "15:$(own "$d/sum-x86_64-unknown-linux-gnu")"
  control "the platform's are not" not same "$(awk '{ print $1, $5 }' "$d/sum-$I686")" "$(awk '{ print $1, $5 }' "$d/sum-x86_64-unknown-linux-gnu")"
  note "## against values of 90 digits, 12000 inputs a kind"
  P x86_64-unknown-linux-gnu list 12000 >"$d/list"
  echo "\$ python3 -I acc.py <the list>"; python3 -I -B "$S/acc.py" "$d/list" | tee "$d/acc"
  check "36 kinds, each of the 432000 results after the move the nearest double" same "$(awk -F'|' 'NF == 4 && NR > 1 { split($4, a, ","); n++; r += $2; w += a[1] } END { print n, r, w }' "$d/acc")" "36 432000 432000"
  note "## the running discounts and the time"
  for t in x86_64-unknown-linux-gnu $I686; do
    echo "\$ probe disc 1048576  # $t"; P "$t" disc 1048576 | tee "$d/disc"
    check "$t: each of 1048576 is the one worked by itself" grep -q ': 0$' "$d/disc"
    echo "\$ probe time 200000  # $t, beside the other lanes: nanoseconds a call"; P "$t" time 200000 | cut -d' ' -f1-4
  done
  note "## calls of the whole evaluator, before and after"
  python3 -I -B "$S/held-list.py" "$REPO" >"$d/held.tsv"; python3 -I -B "$S/fin.py" list >"$d/fin.tsv"; python3 -I -B "$S/sweep.py" >"$d/sweep.tsv"
  for f in calls near; do python3 -I -B "$S/edge-calls.py" "$f" >"$d/$f.tsv"; done
  python3 -I -B "$S/squares.py" calls >"$d/squares.tsv"
  awk '{ printf "%s\tPOWER\tPOWER(A1,-1)\t1:1:%s\tn\t0\n", $1, $1 }' "$d/reciprocals" >"$d/recip.tsv"
  wc -l "$d"/*.tsv | sed 's#/.*/##'
  for v in before:$PUSHED after:$CODE; do
    k=${v%%:*}; mkdir "$d/tree-$k"; git archive "${v#*:}" | tar -x -C "$d/tree-$k"; cat "$S/held.rs" >>"$d/tree-$k/$C/eval/financial/tests.rs"
    # A directory of its own: a tree unpacked with its commit's times reads as built.
    for f in held fin sweep recip calls near squares; do
      (cd "$d/tree-$k" && HELD=$d/$f.tsv CARGO_TARGET_DIR=$RUN/t-values-$k cargo test --release --locked -p emend-calc --lib held_answers -- --nocapture) >"$d/$f-$k.out" 2>&1
      check "$k: $f, an answer for each call" same "$(grep -c '^HELD' "$d/$f-$k.out")" "$(wc -l <"$d/$f.tsv")"
    done
  done
  control "the two trees' tests are not one program" not same "$(grep -o '[0-9]* filtered out' "$d/held-before.out")" "$(grep -o '[0-9]* filtered out' "$d/held-after.out")"
  for f in held fin sweep recip calls near squares; do
    (cd "$d/tree-after" && HELD=$d/$f.tsv CARGO_TARGET_DIR=$RUN/t-values-after cargo test --release --locked --target $I686 -p emend-calc --lib held_answers -- --nocapture) >"$d/$f-$I686.out" 2>&1
    check "$f: the same bits on $I686, $(wc -l <"$d/$f.tsv") calls" same "$(grep '^HELD' "$d/$f-$I686.out" | wc -l) $(grep '^HELD' "$d/$f-$I686.out" | sha256sum)" "$(wc -l <"$d/$f.tsv") $(grep '^HELD' "$d/$f-after.out" | sha256sum)"
  done
  check "1/x is the division's double for each of those reciprocals" same "$(python3 -I -c '
import sys
print(sum(float(q[3]) == 1 / int(q[1]) for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[1]) if l.startswith("HELD"))))' "$d/recip-after.out")" "$(wc -l <"$d/recip.tsv")"
  note "### IRR and RATE (specs/0076: a case that settles in one version alone is a finding)"
  python3 -I -B "$S/settles.py" "$d/sweep.tsv" "$d/sweep-before.out" "$d/sweep-after.out"; RC=$?
  check "every call that settles before settles after, and the other way" same "$RC" 0; [ $RC = 0 ] || finding "a run settles in one version alone"
  note "### IRR and RATE next to -1 (rulings B 3, C and D): each call that settles in one version alone, with both results"
  for f in calls near; do echo "\$ python3 -I edges.py <run>/values/$f.tsv <before> <after>"; python3 -I -B "$S/edges.py" "$d/$f.tsv" "$d/$f-before.out" "$d/$f-after.out" | tee "$d/$f-edges"; done
  check "none of the 15630 calls gives -1 now" same "$(cat "$d"/{calls,near}-after.out | grep -c -E '^HELD.*n.-1[.]0$')" 0
  check "IRR settles where it did, 6726 calls" same "$(cat "$d"/{calls,near}-edges | grep '^IRR' | grep -c -- '-1 now refused 0; settled in one alone besides 0,')" 2
  check "RATE: 38 are refused that gave -1, 19 settle in one version alone besides, no rate gained is a root (ruling C 4)" same "$(cat "$d"/{calls,near}-edges | sed -n 's/^RATE:.*-1 now refused \([0-9]*\); settled in one alone besides \([0-9]*\), gained [0-9]*, of them a root \([0-9]*\)$/\1 \2 \3/p' | xargs)" "33 16 0 5 3 0"
  note "### the financial functions and LOG against values of 70 digits"
  (cd "$d" && python3 -I -B "$S/fin.py" score before after) | tee "$d/fin"
  check "ten functions are scored" same "$(grep -c ' | [0-9]' "$d/fin")" 10
  note "### powers on the middle of two doubles, on each target (rulings E 1 and F)"
  printf '%s\n' 'm1:POWER(2,-1075)' 'm2:POWER(-2,-1075)' 'm3:POWER(0.5,1075)' 'm4:POWER(32,-215)' 'm5:POWER(4,-537.5)' 'm6:POWER(9*2^-430,2.5)' 'm7:POWER(25*2^-430,2.5)' 'm8:POWER(2424249,2.5)' 'm9:NPV(8796093022207,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1E308)' | sed -E 's/^([^:]*):(.*)$/\1\tPOWER\t\2\t-\tn\t0/' >"$d/middles.tsv"
  for k in before after; do for t in x86_64-unknown-linux-gnu $I686; do
    echo "\$ $k, $t"; (cd "$d/tree-$k" && HELD=$d/middles.tsv CARGO_TARGET_DIR=$RUN/t-values-$k cargo test --release --locked --target "$t" -p emend-calc --lib held_answers -- --nocapture) 2>"$W/middles-$k-$t" | grep '^HELD' | cut -f2- | tee "$d/middles-$k-$t"
  done; done
  check "2^-1075 and its like are 0 before and after, on both targets" same "$(cat "$d"/middles-*-* | grep -E '^m[1-5]' | cut -f3 | tr -d - | sort | uniq -c | xargs)" "20 0.0"
  check "the three middles of squares go to the even double after, on both targets" same "$(cat "$d"/middles-after-* | grep -E '^m[678]' | cut -f3 | sort | uniq -c | xargs)" "2 6.03e-322 2 7.717e-321 2 9150462864199556.0"
  python3 -I -B "$S/squares.py" score "$d/squares-before.out" "$d/squares-after.out" "$d/squares-$I686.out" | tee "$d/squares-score"
  check "every power of a square is the nearest double, the even one at a middle" grep -q -F ', after 0 (0 at middles), after on the other target 0 (0 at middles)' "$d/squares-score"
  check "a discount of 2^-1075 is 0 before and after, on both targets" same "$(cat "$d"/middles-*-* | grep -E '^m9' | cut -f3 | sort | uniq -c | xargs)" "4 0.0"
  check "the middles after are the same on both targets" same "$(cat "$d/middles-after-$I686")" "$(cat "$d/middles-after-x86_64-unknown-linux-gnu")"
  note "### Excel's held answers"
  (cd "$d" && python3 -I -B "$S/held-count.py" before after) | tee "$d/count"
  check "189 cases, 125 numbers: 74 Excel's double before, 75 after" grep -q -x -E 'all 189 numbers 125 before: double 74 15 digits 99 after: double 75 15 digits 98' "$d/count"
  check "no case that was Excel's double is not after the move" grep -q -x 'lost \[\]' "$d/count"
  check "the one gained is log-10" grep -q -x "gained \['0068/log-10'\]" "$d/count"
  check "no refusal and no kind changed" grep -q -x 'refusals or kinds changed: \[\]' "$d/count"
  check "held.txt holds the 75 of them by name" same "$(git show "$CODE:$C/eval/precise/held.txt" | grep -v '^#' | cut -f1 | sort | sha256sum)" "$(python3 -I -c '
import sys
a = {q[1]: q[2:] for q in (l.rstrip("\n").split("\t") for l in open(sys.argv[2]) if l.startswith("HELD"))}
for l in open(sys.argv[1]):
    q = l.rstrip("\n").split("\t")
    if q[4] == "n" and a[q[0]][0] == "n" and float(a[q[0]][1]) == float(q[5]): print(q[0])' "$d/held.tsv" "$d/held-after.out" | sort | sha256sum)"
  rm -rf "$d"/tree-* "$d/list"
}

lane_older() {
  local T=$RUN/t-older B=$RUN/base-tree now old e k want refused name
  now=$T/release/calc-survey; old=$RUN/t-base/release/calc-survey
  mkdir "$RUN/older" "$B"; git archive "$PUSHED" | tar -x -C "$B"
  note "## the older case files, by calc-survey at ${PUSHED:0:7} and at the argument (specs/0076, what carries from parts 1 and 2)"
  SHOW="CARGO_TARGET_DIR=<run>/t-older cargo build --locked --release -p calc-survey"
  run "$W/build-now" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey; check "calc-survey builds at the argument" same "$RC" 0
  SHOW="(cd <run>/base-tree && CARGO_TARGET_DIR=<run>/t-base cargo build --locked --release -p calc-survey)"
  run "$W/build-old" env -C "$B" CARGO_TARGET_DIR="$RUN/t-base" cargo build --locked --release -p calc-survey; check "calc-survey builds at ${PUSHED:0:7}" same "$RC" 0
  for e in $OLDER; do
    IFS=: read -r k want refused <<<"$e"; name=$RUN/older/$k
    check "$k.txt is one file at both commits" git diff --quiet "$PUSHED" "$CODE" -- "tools/calc-survey/cases/$k.txt"
    "$old" --cases-write "$B/tools/calc-survey/cases/$k.txt" "$name-old.xlsx" excel >/dev/null; "$now" --cases-write "tools/calc-survey/cases/$k.txt" "$name.xlsx" excel >/dev/null
    check "$k: both write one workbook, byte for byte" cmp -s "$name-old.xlsx" "$name.xlsx"
    echo "\$ calc-survey --cases-results tools/calc-survey/cases/$k.txt <run>/older/$k.xlsx $k (each to a file)"
    "$old" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.old"; "$now" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.now"
    note "$k: lines $(wc -l <"$name.old") and $(wc -l <"$name.now"), refused $(grep -c 'refused by emend-calc' "$name.old") and $(grep -c 'refused by emend-calc' "$name.now"), sha256 $(sha "$name.old") and $(sha "$name.now")"
    check "$k: $want lines, $refused refused" same "$(wc -l <"$name.now"):$(grep -c 'refused by emend-calc' "$name.now")" "$want:$refused"
    echo "\$ python3 -I moves.py <run>/older/$k.old <run>/older/$k.now"; python3 -I -B "$PHASE/scripts/moves.py" "$name.old" "$name.now"; RC=$?
    check "$k: only cases that call a moved name move, none changes its kind" same "$RC" 0; [ $RC = 0 ] || finding "$k: a value of another function changed"
  done
  awk -F '\t' -v OFS='\t' 'NR == 2 { $6 = $6 "1" } { print }' "$RUN/older/0068.old" >"$RUN/ctl/older"
  control "with a value of SUM changed in a copy the comparison fails" not python3 -I -B "$PHASE/scripts/moves.py" "$RUN/ctl/older" "$RUN/older/0068.now"
}

lane_corpus() {
  local T=$RUN/t-survey CP=$RUN/corpus-copies fresh=$RUN/whole.txt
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
  check "the base is m14p2-p2's last logged output" same "$(sha "$BASE")" "$BASE_SHA"
  echo "\$ diff <the base> <the fresh output>"; diff "$BASE" "$fresh"; RC=$?
  check "it is the base byte for byte: no count over the 39 changed" same "$RC" 0
  [ "$RC" = 0 ] || finding "the counts over the 39 changed"
  sed '20s/$/1/' "$fresh" >"$RUN/ctl/whole"; control "with one line changed it is not" not cmp -s "$BASE" "$RUN/ctl/whole"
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
  note "specs/0076 P1, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p3-p1, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
  note "script sha256 $(sha "$SELF")"
  note "this script, as run:"; sed 's/^/#     /' "$SELF"
  note "## the environment"
  check "ANTHROPIC_API_KEY is unset" [ -z "${ANTHROPIC_API_KEY+set}" ]
  run "$W/rustc" rustc --version
  check "rustc is the pinned one" grep -q "^rustc $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml) " "$W/rustc"
  # The host's drive holds the disk this runs on; below 42000 MiB nothing starts.
  HOST=$(df -m --output=avail /mnt/p 2>/dev/null | tail -n 1 | tr -d ' '); note "the host's drive: ${HOST:-unread} MiB free"
  check "42000 MiB free on it" [ "${HOST:-0}" -ge 42000 ]
  check "40 GiB free" [ "$(df -B1G --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge 40 ]
  local probe; probe=$(mktemp -d)
  check "a new temporary directory is under the run's (ruling N 2)" same "$(dirname "$probe")" "$RUN/temporary"
  run "$W/df" df -B1G --output=fstype,avail "$TMPDIR"
  check "its disk is no memory disk and has 40 GiB free" space_ok "$W/df"
  printf 'Type Avail\ntmpfs 99\n' >"$RUN/ctl/df-1"; printf 'Type Avail\next4 39\n' >"$RUN/ctl/df-2"
  control "a planted memory disk fails that" not space_ok "$RUN/ctl/df-1"
  control "a planted disk with 39 GiB fails it" not space_ok "$RUN/ctl/df-2"
  if ! space_ok "$W/df" || [ "${HOST:-0}" -lt 42000 ]; then note "stopped before the lanes: no space"
  elif commits && write_changes; then
    for l in $LANES; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in $LANES; do wait "${pid[$l]}"; done
    for l in $LANES; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-* "$RUN"/base-tree "$RUN"/temporary "$RUN"/ctl/old
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$REPO#<repo>#g" -e "s#$TESTING#<testing>#g" -e "s#/mnt/p#<drive>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#     # e: no x\n' >"$RUN/ctl/tally"
{ control "the tally of a planted log is 2 1 1" same "$(tally "$RUN/ctl/tally")" "2 1 1"
  check "no home path and no temporary path in the log" same "$(private_paths "$RUN/run.log")" 0
  printf 'a %s/x\nb /%s/x\nc /var/%s/x\nd <home>/x\n' "$HOME" tmp tmp >"$RUN/ctl/paths"
  control "the same count over a planted text of three such lines and a clean one is 3" same "$(private_paths "$RUN/ctl/paths")" 3; } >>"$RUN/run.log"
read -r a b c <<<"$(tally "$RUN/run.log")"
rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/run.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/run.log"
exit "$rc"
