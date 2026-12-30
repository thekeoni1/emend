#!/usr/bin/env bash
# Milestone 14 part 3 P2 (specs/0076-calc-financial-database-and-limits.md,
# ruling J): the driver. It checks the chain from the pushed main; then, in
# lanes side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) the
# tests on both targets, the core's budget and the search for the platform's
# routines, (4) to (8) each rule changed in a copy, with the test that fails,
# (9) the whole-workbook recalculation over the 39 against Milestone 14 part
# 2's last logged output, (10) the five older case files at e7eda0b and at the
# code commit, each value that moves listed, and against P1's last logged
# results, (11) the size of the phase on i686, (12) the values: the reference
# loans made again, the bound of CUMIPMT and CUMPRINC, and 65798 calls of the
# eleven against a second implementation of 80 digits, on both targets.
#
# Usage: RUN_DIR=<dir> bash m14p3-p2-run.sh <dry|run|rows> <HEAD, the code commit or a doc commit after it>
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
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ] && [ "$MODE" != rows ]; }; then echo "usage: RUN_DIR=<dir> bash m14p3-p2-run.sh <dry|run|rows> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p3-p2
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
readonly CHAIN="3440d0c:ROADMAP.md,specs/0075-calc-math-and-statistics.md 4d7661c:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md 022015d:specs/0076-calc-financial-database-and-limits.md d6db3fe:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/math.rs,crates/emend-calc/src/eval/math/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/held.txt,crates/emend-calc/src/eval/precise/powers.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc/tests.rs 394591c:specs/0076-calc-financial-database-and-limits.md 8af3f80:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs 3063cf0:specs/0076-calc-financial-database-and-limits.md 0fdb799:specs/0076-calc-financial-database-and-limits.md 0cff57b:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise/reciprocals.txt,crates/emend-calc/src/eval/precise/tests.rs cee5c24:specs/0076-calc-financial-database-and-limits.md d93e9da:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 2deb74b:specs/0076-calc-financial-database-and-limits.md 30c8cc2:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 0aa92dd:specs/0076-calc-financial-database-and-limits.md f2dc6c8:crates/emend-calc/src/eval/precise/tests.rs ad59067:specs/0076-calc-financial-database-and-limits.md ffe764a:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 633c617:records/logs/m14p3-p1/README.md,records/logs/m14p3-p1/bounds.txt,records/logs/m14p3-p1/callers.md,records/logs/m14p3-p1/design-note.md,records/logs/m14p3-p1/dry-1-trees.txt,records/logs/m14p3-p1/dry-1.log,records/logs/m14p3-p1/finding-discount.md,records/logs/m14p3-p1/finding-middles.md,records/logs/m14p3-p1/finding-rate.md,records/logs/m14p3-p1/finding-size.md,records/logs/m14p3-p1/finding-tie.md,records/logs/m14p3-p1/finding-zero.md,records/logs/m14p3-p1/independent-check-1.md,records/logs/m14p3-p1/independent-check-2.md,records/logs/m14p3-p1/independent-check-3.md,records/logs/m14p3-p1/independent-check-4.md,records/logs/m14p3-p1/mean-middles.txt,records/logs/m14p3-p1/run-1.log,records/logs/m14p3-p1/run-1.sh,records/logs/m14p3-p1/run-2.log,records/logs/m14p3-p1/run-2.sh,records/logs/m14p3-p1/run-3.log,records/logs/m14p3-p1/run-3.sh,records/logs/m14p3-p1/run-4.log,records/logs/m14p3-p1/run-4.sh,records/logs/m14p3-p1/run-5.log,records/logs/m14p3-p1/run-5.sh,records/logs/m14p3-p1/scripts/acc.py,records/logs/m14p3-p1/scripts/bound.py,records/logs/m14p3-p1/scripts/edge-calls.py,records/logs/m14p3-p1/scripts/edges.py,records/logs/m14p3-p1/scripts/fin.py,records/logs/m14p3-p1/scripts/held-count.py,records/logs/m14p3-p1/scripts/held-list.py,records/logs/m14p3-p1/scripts/held.rs,records/logs/m14p3-p1/scripts/make-powers.py,records/logs/m14p3-p1/scripts/make-reciprocals.py,records/logs/m14p3-p1/scripts/mean-middles.rs,records/logs/m14p3-p1/scripts/moves.py,records/logs/m14p3-p1/scripts/near.py,records/logs/m14p3-p1/scripts/old-bounds.py,records/logs/m14p3-p1/scripts/probe.rs,records/logs/m14p3-p1/scripts/raw-tail.rs,records/logs/m14p3-p1/scripts/reciprocal.py,records/logs/m14p3-p1/scripts/rows-56.txt,records/logs/m14p3-p1/scripts/rows-58.txt,records/logs/m14p3-p1/scripts/rows-62.txt,records/logs/m14p3-p1/scripts/rows.txt,records/logs/m14p3-p1/scripts/settles.py,records/logs/m14p3-p1/scripts/squares.py,records/logs/m14p3-p1/scripts/sweep.py,records/logs/m14p3-p1/stop-report.md,records/logs/m14p3-p1/times.txt 436b58f:CHANGELOG.md,ROADMAP.md,docs/calculation.md,specs/0076-calc-financial-database-and-limits.md 473ecde:crates/emend-calc/src/eval/precise.rs e4e5f58:specs/0076-calc-financial-database-and-limits.md 3addf69:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/dates.rs,crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/loans.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/recalc/tests.rs 21a3508:specs/0076-calc-financial-database-and-limits.md 808dae6:crates/emend-calc/src/eval/precise.rs 62f504f:specs/0076-calc-financial-database-and-limits.md 9e78794:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/precise.rs"
# P2's code, and the commit it follows.
readonly CODE_AT=9e78794 CODE_BEFORE=e4e5f58
# The documents, as planning sent them.
readonly SHAS="3440d0c:ROADMAP.md:1f7a9e93fbdadc59667a25914edad3708f48d379508f316d0d193f056dca1c7d 3440d0c:specs/0075-calc-math-and-statistics.md:db4ce27e69af8bcba8a654b7a277fa6a39acde719ade9e9070a7e833e48f0b67 4d7661c:ROADMAP.md:d4e1092aa6e834a7bfea39f1d60fe337bd93986df99be956d8abe25027e39741 4d7661c:specs/0076-calc-financial-database-and-limits.md:cc38517064abc92cc15742f83ac6bdd61484060ca7dc2f973334c51c4762b038 022015d:specs/0076-calc-financial-database-and-limits.md:f86abc35db00b29577d16e9a69345481a8eee258fd213645d77da99e62bd182a 394591c:specs/0076-calc-financial-database-and-limits.md:ea10cfd9e35e907452c976e795d0da905c1f8498c0c52ace335b401c392ba7bf 3063cf0:specs/0076-calc-financial-database-and-limits.md:5208101465fc6db5c71c8299a0c29f901c927546319fa5c0bd92fb1bf175d70e 0fdb799:specs/0076-calc-financial-database-and-limits.md:410b22369e84f5b7204b3a8f2bfb38d8b4746a28d7d6bb44038933de7112aa1b cee5c24:specs/0076-calc-financial-database-and-limits.md:a5d2335e69efc13939a880be14b6f57ada2ac740c0b064a4f151383559b93b60 2deb74b:specs/0076-calc-financial-database-and-limits.md:4d40ee1fdda2b205911109faa96b762deeb8b8c01c6c09d31cc2fae91157787b 0aa92dd:specs/0076-calc-financial-database-and-limits.md:3f1618591391a89b4606cc5d9b383677f8c3b2f2dd6f7b0ce9e7b0e4b473c091 ad59067:specs/0076-calc-financial-database-and-limits.md:3e83f7a9fdbd5b0906653d9e0423f5524422c6df7a18cea2a8bb5dd3a33367f6 436b58f:CHANGELOG.md:5b360025d068926f9f95b7b5f37bb519c771bdc037384557be6f59825fcbf9cb 436b58f:ROADMAP.md:eeb5e42a7bc40a906961f13f188ad552a440a0c9501bc69fd13c28fe648321e1 436b58f:docs/calculation.md:4e5bacb0499c5a3ee22e65fe833892992e92d86006100b75d6035f7a4c6e0945 436b58f:specs/0076-calc-financial-database-and-limits.md:b6c7521b28d226be7e8397520b25f3b97fdfb09d162737e889b867d6bb9a9676 e4e5f58:specs/0076-calc-financial-database-and-limits.md:3cdd309ba45ba667040f415331eed117f5859773ec14b479434ac8f4a1fd8527 21a3508:specs/0076-calc-financial-database-and-limits.md:10899eaae2017a096a7825066882f19866f2399de9e80d5672e26962b5faad43 62f504f:specs/0076-calc-financial-database-and-limits.md:bb1ca96eadd6a1fa077cccc463e369e89e49132fbc553daecc96f7219e2321d4"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 533 (records/logs/m14p3-p1/run-5.log) and 36 new; the tools' as there.
readonly TESTS="emend-calc:569:--lib calc-survey:151: ref-survey:31:"
readonly NEW_TESTS="eval::finance_more::tests::the_examples_of_the_pages_and_the_standard eval::finance_more::tests::sln_divides_by_the_life eval::finance_more::tests::syd_has_the_periods_from_1_to_the_life eval::finance_more::tests::db_truncates_the_period_and_the_month_and_not_the_life eval::finance_more::tests::db_limits eval::finance_more::tests::db_a_rate_of_1_and_one_below_0 eval::finance_more::tests::db_rounds_a_half_of_its_rate_away_from_0 eval::finance_more::tests::ddb_stops_at_the_salvage eval::finance_more::tests::ddb_limits_and_a_period_that_is_not_whole eval::finance_more::tests::effect_and_nominal_truncate_the_count_and_not_the_rate eval::finance_more::tests::the_cumulative_two_over_some_periods eval::finance_more::tests::the_cumulative_two_truncate_the_counts_and_not_the_type eval::finance_more::tests::the_cumulative_two_have_limits eval::finance_more::tests::ispmt_is_computed_at_any_period eval::finance_more::tests::mirr_takes_its_values_as_irr_does eval::finance_more::tests::mirr_at_rates_of_minus_1_and_below_and_far_above eval::finance_more::tests::mirr_over_a_long_flow_stays_in_the_doubles eval::finance_more::tests::mirr_of_a_flow_whose_values_of_one_sign_are_late eval::finance_more::tests::xnpv_pairs_by_place eval::finance_more::tests::xnpv_takes_numbers_alone eval::finance_more::tests::xnpv_empty_places_past_the_last_cell_in_use eval::finance_more::tests::xnpv_a_rate_of_0_or_below_is_num eval::finance_more::tests::xnpv_dates_are_whole_days_of_the_date_system eval::finance_more::tests::a_logical_is_no_number_in_five_and_1_or_0_in_six eval::finance_more::tests::an_error_in_each_place_is_the_result_the_first_first eval::finance_more::tests::the_eleven_have_their_argument_counts eval::finance_more::tests::the_values_and_the_dates_are_array_places eval::finance_more::tests::a_date_text_is_read_as_arithmetic_reads_it eval::finance_more::tests::no_result_is_a_zero_below_0 eval::finance_more::tests::past_the_doubles_is_num eval::finance_more::tests::the_eleven_give_one_checksum eval::precise::tests::what_a_loan_pays_is_the_nearest_double eval::precise::tests::a_first_periods_interest_on_a_middle_goes_to_the_even_double eval::precise::tests::what_a_loan_pays_past_the_exponential recalc::tests::finance_each_of_the_11_is_computed_and_written recalc::tests::finance_each_argument_feeds_its_call"
# The older readers of the two shared readings (ruling J 10); their files do not change.
readonly OLD_READERS="eval::financial::tests::the_financial_functions_give_one_checksum eval::financial::tests::irr_is_refused_where_a_step_reaches_a_rate_of_minus_1 eval::numeric::tests::slope_reads_pairs eval::numeric::tests::slope_takes_both_arguments_as_arrays eval::numeric::tests::intercept_and_correl_read_pairs_as_slope_does eval::numeric::tests::intercept_and_correl_take_both_arguments_as_arrays eval::numeric::tests::covariances_errors eval::numeric::tests::p2_the_pairs_of_the_pages eval::numeric::tests::forecast_reads_x_first_and_its_limits eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays eval::financial::tests::irr_settles_at_the_root_npv_takes_to_0 eval::financial::tests::irr_and_rate_have_no_numbers_at_a_rate_of_minus_1 eval::financial::tests::irr_errors_and_refusals"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m14p2-p2/run-5.log line 6609 gives its sha256.
readonly BASE=$BUILD/m14p2-p2/logged5/whole.txt
readonly BASE_SHA=71dc9f1d3ea0744c638ba2fcae762ce6f46c0fab692cf2ec112e59caccfcc728
# records/logs/m14p3-p1/run-5.log: P1's code, recalculate not linked, linked;
# the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=379348 SIZE_RECALC=511508 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
# P1's results at ffe764a: records/logs/m14p3-p1/run-5.log, the sha256 of each.
readonly P1_RESULTS="0068:093724a550377b3a1d9ba7f9673949effc843662fcb887bab8235cbab5ee1e65 0069:e64202bd982b44d595e152c492a3a62bed7288ad0538993470f6dda1450d8b99 0070:6a8f179f099f176d0cd888356705813c54eebff9419c81074cc28c4bd71e4b08 0074:0e2ca7f35e56d4fd944e1ccb992a016ef03eefe747c8f5c9a003b7ebacb99d7e 0075:ea73710ee4aff0160455476959a754c3bdecad5c83cb45bb37b5d05215edc989"
readonly OLDER="0068:432:0 0069:301:14 0070:145:9 0074:373:11 0075:790:2"
# This phase's scripts, each with its sha256.
readonly TOOLS="eleven.py:45dc0b59c56297fea1bf96eec3ae566916b876dd347dd54f2d6db18eb510bf15 turned.py:926bb461e7e15eab87268873eea8ee514c876fc5b11194c4aab808aa2bc5d856 bound.py:f5c3af6e7da2edda6286c69e0aea087a7fcb9162ce829ccd3a85454205937205 make-loans.py:4f049ace24b4cf10468df24b369001e1cf708d3b3cdb2a1bb67e07a0384b9b33 held.rs:e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 moves.py:ef9542366c90c44f983b92de12b7632db4eb3763d5783e8dcdc75eab0bde8bb8 make-rows.py:9d50bc04affe5a80c1510c44da5aab70623ab58ae293e97c587e17c98de26f8b rows.tsv:d63ecc33f4c88c19c5610f197d6d900987fc7337ad487ea9e2f3127940f42cde"
if [ "$MODE" = rows ]; then LANES="changes1 changes2 changes3 changes4 changes5"; else LANES="gate privacy tests changes1 changes2 changes3 changes4 changes5 corpus older size values"; fi; readonly LANES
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
  local still=""; for f in recalc.rs recalc/book.rs graph.rs eval/aggregate.rs eval/math.rs eval/statistics.rs eval/angles.rs eval/whole.rs eval/precise/{reference,lists,kinds,zeros,held,powers,reciprocals}.txt eval/numeric/tests.rs eval/financial/tests.rs; do still="$still $C/$f"; done
  # shellcheck disable=SC2086
  check "recalc.rs, recalc/book.rs, graph.rs, aggregate.rs, math.rs, statistics.rs, angles.rs, whole.rs, the seven older reference tables and the older readers' tests do not change" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- $still
  check "each of those files exists" same "$(git ls-tree --name-only "$CODE_AT" $still | wc -l)" 17
  control "eval/numeric.rs does change" not git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/numeric.rs"
  echo "\$ git diff $CODE_BEFORE $CODE_AT, the lines taken out of the tests"; git diff "$CODE_BEFORE" "$CODE_AT" -- $(git diff --name-only "$CODE_BEFORE" "$CODE_AT" | grep 'tests[.]rs$') | grep -E '^-[^-]' | tee "$W/gone"
  check "they are two: the count of functions and the comment above it" same "$(wc -l <"$W/gone")" 2
  for f in $TOOLS; do check "scripts/${f%:*} has its sha256 ${f#*:}" same "$(sha "$PHASE/scripts/${f%:*}")" "${f#*:}"; done
  can_panic() { # <source directory>: what can panic by its word, outside the tests and not under cfg(test) on the line before
    find "$1" -name '*.rs' ! -name tests.rs ! -path '*/tests/*' -print0 | sort -z | xargs -0 awk '
      FNR == 1 { before = "" }
      /(assert|assert_eq|assert_ne|panic|unreachable|todo|unimplemented)!|[.]unwrap[(][)]|[.]expect[(]/ && $0 !~ /^ *[/][/]/ && before !~ /^ *#[[]cfg[(]test[)][]]$/ { print FILENAME ": " $0 }
      { before = $0 }'
  }
  note "no code of emend-calc outside the tests can panic by an assertion or its like (ruling K 3)"
  mkdir "$RUN/ctl/panic-now" "$RUN/ctl/panic-old"; git archive "$CODE" "$C" | tar -x -C "$RUN/ctl/panic-now"; git archive 3addf69 "$C" | tar -x -C "$RUN/ctl/panic-old"
  check "the search finds none at the argument" same "$(can_panic "$RUN/ctl/panic-now" | wc -l)" 0
  control "at 3addf69 it finds the two debug_asserts" same "$(can_panic "$RUN/ctl/panic-old" | grep -c debug_assert):$(can_panic "$RUN/ctl/panic-old" | wc -l)" 2:2
  rm -rf "$RUN/ctl/panic-now" "$RUN/ctl/panic-old"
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
    for t in $NEW_TESTS $OLD_READERS; do check "$tgt ran $t" grep -q -x -F "test $t ... ok" "$W/test-emend-calc-$tgt"; done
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

changes() { # <1 to 5>: every fifth row
  note "## each rule changed, one at a time, in a copy of the tree: rows $1, $(($1 + 5)) and on"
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
  while read -r t; do
    n=$((n + 1)); name=$(sed -n ${n}p "$RUN/changes.tsv" | cut -f1); [ $((n % 5)) = $((k % 5)) ] || continue
    if python3 -I "$RUN/remove.py" "$RUN/changes.tsv" "$n" "$f"; then
      attempt "$name" "$t" x86_64-unknown-linux-gnu
    else check "$n: $name: the text is found once" false; fi
    restore
  done < <(cut -f5 "$RUN/changes.tsv")
  note "changes tried in this lane: $tried"
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/change-$k")" "0:569"
  rm -rf "$d" "$RUN/src-kept-$k"
}
lane_changes1() { changes 1; }
lane_changes2() { changes 2; }
lane_changes3() { changes 3; }
lane_changes4() { changes 4; }
lane_changes5() { changes 5; }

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
  python3 -I -B "$PHASE/scripts/make-rows.py" "$REPO/$C" "$RUN/ctl/rows"
  check "make-rows.py gives the same rows from the tree" cmp -s "$RUN/ctl/rows" "$RUN/changes.tsv"
  check "153 rows of rules, the two of ruling I 3 among them" same "$(wc -l <"$RUN/changes.tsv"):$(grep -c -E "^(the power of 2 test of power|the root.s square is the number)	" "$RUN/changes.tsv")" 153:2
}

lane_size() {
  local w k x a b pids=""
  note "## the evaluator's consumers, $I686, profile size, each in a directory whose name has one length"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  for w in "start:$CODE_BEFORE" "whole:$CODE"; do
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
  note "the phase alone: not linked $(( $(of whole c-eval) - $(of whole c-lexer) - a )), linked $(( $(of whole c-recalc) - $(of whole c-edit) - b ))"
  rm -rf "$RUN"/size-start "$RUN"/size-whole
}

lane_values() {
  local S=$PHASE/scripts d=$RUN/values t f; mkdir "$d"
  note "## the reference loans made again"
  python3 -I -B -c 'import runpy, sys; sys.path.insert(0, sys.argv[1]); runpy.run_path(sys.argv[1] + "/make-loans.py")' "$S" >"$d/loans.txt" 2>"$d/loans.err"; RC=$?; cat "$d/loans.err"
  check "loans.txt is the committed one, byte for byte" same "$RC:$(sha "$d/loans.txt")" "0:$(git show "$CODE:$C/eval/precise/loans.txt" | sha256sum | cut -d' ' -f1)"
  check "it holds 600 loans" same "$(grep -c -v '^#' "$d/loans.txt")" 600
  note "## the bound of CUMIPMT and CUMPRINC, worked from the operations (ruling J 3)"
  echo "\$ python3 -I bound.py"; python3 -I -B "$S/bound.py" | tee "$d/bound"
  check "every part is below 2^-88 of itself" grep -q -x 'all below 2^-88: True' "$d/bound"
  note "## the eleven against a second implementation of the rules"
  python3 -I -B "$S/eleven.py" list "$d/calls.tsv"
  mkdir "$d/tree"; git archive "$CODE" | tar -xm -C "$d/tree"; cat "$S/held.rs" >>"$d/tree/$C/eval/financial/tests.rs"
  for t in x86_64-unknown-linux-gnu $I686; do
    (cd "$d/tree" && HELD=$d/calls.tsv CARGO_TARGET_DIR=$RUN/t-values cargo test --release --locked --target "$t" -p emend-calc --lib held_answers -- --nocapture) >"$d/$t.out" 2>&1
    check "$t: an answer for each of the $(wc -l <"$d/calls.tsv") calls" same "$(grep -c '^HELD' "$d/$t.out")" "$(wc -l <"$d/calls.tsv")"
  done
  check "the same bits on both targets" same "$(grep '^HELD' "$d/$I686.out" | sha256sum)" "$(grep '^HELD' "$d/x86_64-unknown-linux-gnu.out" | sha256sum)"
  echo "\$ python3 -I eleven.py score <the calls> <the answers>"; python3 -I -B "$S/eleven.py" score "$d/calls.tsv" "$d/x86_64-unknown-linux-gnu.out" | tee "$d/score"; RC=${PIPESTATUS[0]}
  check "every rule holds in 65798 calls, each number of the nine lies within 1E-12 of the sizes of its terms unless counted under the limit, and CUMIPMT and CUMPRINC give the nearest double wherever they give a number" same "$RC:$(grep -c '^calls 65798 rules not held 0 ; CUMIPMT and CUMPRINC not the nearest double: 0 ;' "$d/score")" 0:1
  check "eleven functions are scored" same "$(grep -E '^[A-Z]+ \| ' "$d/score" | cut -d' ' -f1 | sort -u | wc -l)" 11
  awk -F '\t' -v OFS='\t' '/^HELD/ && $2 ~ /^CUMIPMT-/ && $3 == "n" && !x { $4 = $4 * 1.0000001; x = 1 } { print }' "$d/x86_64-unknown-linux-gnu.out" >"$RUN/ctl/answers"
  python3 -I -B "$S/eleven.py" score "$d/calls.tsv" "$RUN/ctl/answers" >"$RUN/ctl/score"; RC=$?
  control "with one answer of CUMIPMT moved by 1E-7 of it the score fails" same "$RC:$(grep -c 'not the nearest double: 1 ;' "$RUN/ctl/score")" 1:1
  awk -F '\t' -v OFS='\t' '/^HELD/ && $2 !~ /^CUM/ && $3 == "n" { $4 = sprintf("%.17g", 3 * $4 + 7) } { print }' "$d/x86_64-unknown-linux-gnu.out" >"$RUN/ctl/nine"
  python3 -I -B "$S/eleven.py" score "$d/calls.tsv" "$RUN/ctl/nine" >"$RUN/ctl/score-nine"; RC=$?; echo "\$ the numbers of the nine as 3x + 7, scored"; grep -E '^calls ' "$RUN/ctl/score-nine"
  control "with the numbers of the nine changed the score fails (ruling L 2), $RC" same "$RC" 1
  grep '^rules or values not held, by function:' "$RUN/ctl/score-nine"
  control "values of each of the nine fail there, and none of the two" same "$(grep '^rules or values not held, by function:' "$RUN/ctl/score-nine" | sed 's/.*: //' | awk '{ for (i = 1; i < NF; i += 2) if ($i ~ /^CUM/ ? $(i + 1) != 0 : $(i + 1) < 1000) b++; print NF / 2, b + 0 }')" "11 0"
  note "## MIRR before the patch, at 808dae6 (ruling L 3)"
  mkdir "$d/tree-before"; git archive 808dae6 | tar -xm -C "$d/tree-before"; cat "$S/held.rs" >>"$d/tree-before/$C/eval/financial/tests.rs"
  (cd "$d/tree-before" && HELD=$d/calls.tsv CARGO_TARGET_DIR=$RUN/t-values-before cargo test --release --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib held_answers -- --nocapture) >"$d/before.out" 2>&1
  python3 -I -B "$S/eleven.py" score "$d/calls.tsv" "$d/before.out" >"$d/score-before"; RC=$?; echo "\$ python3 -I eleven.py score, at 808dae6"; grep -E '^(calls|MIRR \|) ?' "$d/score-before"
  control "at 808dae6 the score fails with 46 values, all of MIRR" same "$RC:$(grep -c '^calls 65798 rules not held 46 ;' "$d/score-before"):$(grep -E '^[A-Z]+-[0-9]+ .*wants ' "$d/score-before" | grep -v -c '^MIRR-')" 1:1:0
  echo "\$ python3 -I turned.py <the answers at 808dae6> <the answers now>"; python3 -I -B "$S/turned.py" "$d/before.out" "$d/x86_64-unknown-linux-gnu.out" | tee "$d/turned"
  check "no call of the other ten moved" grep -q 'calls of the other ten that moved 0$' "$d/turned"
  rm -rf "$d/tree" "$d/tree-before"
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
    check "$k: the results are P1's last logged ones, byte for byte" same "$(sha "$name.now")" "$(tr ' ' '\n' <<<"$P1_RESULTS" | sed -n "s/^$k://p")"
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
  local names='SLN|SYD|DB|DDB|EFFECT|NOMINAL|CUMIPMT|CUMPRINC|ISPMT|MIRR|XNPV'
  own() { grep -E "[.]($names)[.	]|^function	($names)	" "$1"; }
  rest() { grep -v -E "[.]($names)[.	]|^function	($names)	" "$1"; }
  echo "\$ diff <the base> <the fresh output>, the eleven names' lines counted alone"; note "their lines: $(own "$BASE" | wc -l) in the base, $(own "$fresh" | wc -l) now"; own "$fresh" | sed -E "s/[.]($names)([.	])/.NAME\2/; s/^function	($names)	/function	NAME	/" | sort | uniq -c
  diff "$BASE" <(rest "$fresh"); RC=$?
  check "without the 88 lines of the eleven names it is the base byte for byte: no count over the 39 changed" same "$RC:$(own "$fresh" | wc -l):$(own "$BASE" | wc -l)" 0:88:0
  [ "$RC" = 0 ] || finding "the counts over the 39 changed"
  sed '20s/$/1/' "$fresh" >"$RUN/ctl/whole"; control "with one line changed it is not" not cmp -s "$BASE" <(rest "$RUN/ctl/whole")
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
  note "specs/0076 P2, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p3-p2, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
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
