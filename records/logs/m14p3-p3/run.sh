#!/usr/bin/env bash
# Milestone 14 part 3 P3 (specs/0076-calc-financial-database-and-limits.md,
# ruling N): the driver. It checks the chain from the pushed main; then, in
# lanes side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) the
# tests on both targets, the core's budget and the search for the platform's
# routines, (4) to (8) each rule changed in a copy, with the test that fails,
# (9) the whole-workbook recalculation over the 39 against Milestone 14 part
# 2's last logged output, (10) the five older case files at e7eda0b and at the
# code commit, each value that moves listed, and against P2's last logged
# results, (11) the size of the phase on i686, (12) the values, on both
# targets: 54000 calls of the seven database functions, FIXED and DOLLAR and
# 2003 of MIRR below a rate of -1 against second implementations in exact
# arithmetic, and P2's 65798 calls again.
#
# Usage: RUN_DIR=<dir> bash m14p3-p3-run.sh <dry|run|rows> <HEAD, the code commit or a doc commit after it>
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
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ] && [ "$MODE" != rows ]; }; then echo "usage: RUN_DIR=<dir> bash m14p3-p3-run.sh <dry|run|rows> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p3-p3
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
readonly CHAIN="3440d0c:ROADMAP.md,specs/0075-calc-math-and-statistics.md 4d7661c:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md 022015d:specs/0076-calc-financial-database-and-limits.md d6db3fe:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/math.rs,crates/emend-calc/src/eval/math/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/held.txt,crates/emend-calc/src/eval/precise/powers.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc/tests.rs 394591c:specs/0076-calc-financial-database-and-limits.md 8af3f80:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs 3063cf0:specs/0076-calc-financial-database-and-limits.md 0fdb799:specs/0076-calc-financial-database-and-limits.md 0cff57b:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise/reciprocals.txt,crates/emend-calc/src/eval/precise/tests.rs cee5c24:specs/0076-calc-financial-database-and-limits.md d93e9da:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 2deb74b:specs/0076-calc-financial-database-and-limits.md 30c8cc2:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 0aa92dd:specs/0076-calc-financial-database-and-limits.md f2dc6c8:crates/emend-calc/src/eval/precise/tests.rs ad59067:specs/0076-calc-financial-database-and-limits.md ffe764a:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 633c617:records/logs/m14p3-p1/README.md,records/logs/m14p3-p1/bounds.txt,records/logs/m14p3-p1/callers.md,records/logs/m14p3-p1/design-note.md,records/logs/m14p3-p1/dry-1-trees.txt,records/logs/m14p3-p1/dry-1.log,records/logs/m14p3-p1/finding-discount.md,records/logs/m14p3-p1/finding-middles.md,records/logs/m14p3-p1/finding-rate.md,records/logs/m14p3-p1/finding-size.md,records/logs/m14p3-p1/finding-tie.md,records/logs/m14p3-p1/finding-zero.md,records/logs/m14p3-p1/independent-check-1.md,records/logs/m14p3-p1/independent-check-2.md,records/logs/m14p3-p1/independent-check-3.md,records/logs/m14p3-p1/independent-check-4.md,records/logs/m14p3-p1/mean-middles.txt,records/logs/m14p3-p1/run-1.log,records/logs/m14p3-p1/run-1.sh,records/logs/m14p3-p1/run-2.log,records/logs/m14p3-p1/run-2.sh,records/logs/m14p3-p1/run-3.log,records/logs/m14p3-p1/run-3.sh,records/logs/m14p3-p1/run-4.log,records/logs/m14p3-p1/run-4.sh,records/logs/m14p3-p1/run-5.log,records/logs/m14p3-p1/run-5.sh,records/logs/m14p3-p1/scripts/acc.py,records/logs/m14p3-p1/scripts/bound.py,records/logs/m14p3-p1/scripts/edge-calls.py,records/logs/m14p3-p1/scripts/edges.py,records/logs/m14p3-p1/scripts/fin.py,records/logs/m14p3-p1/scripts/held-count.py,records/logs/m14p3-p1/scripts/held-list.py,records/logs/m14p3-p1/scripts/held.rs,records/logs/m14p3-p1/scripts/make-powers.py,records/logs/m14p3-p1/scripts/make-reciprocals.py,records/logs/m14p3-p1/scripts/mean-middles.rs,records/logs/m14p3-p1/scripts/moves.py,records/logs/m14p3-p1/scripts/near.py,records/logs/m14p3-p1/scripts/old-bounds.py,records/logs/m14p3-p1/scripts/probe.rs,records/logs/m14p3-p1/scripts/raw-tail.rs,records/logs/m14p3-p1/scripts/reciprocal.py,records/logs/m14p3-p1/scripts/rows-56.txt,records/logs/m14p3-p1/scripts/rows-58.txt,records/logs/m14p3-p1/scripts/rows-62.txt,records/logs/m14p3-p1/scripts/rows.txt,records/logs/m14p3-p1/scripts/settles.py,records/logs/m14p3-p1/scripts/squares.py,records/logs/m14p3-p1/scripts/sweep.py,records/logs/m14p3-p1/stop-report.md,records/logs/m14p3-p1/times.txt 436b58f:CHANGELOG.md,ROADMAP.md,docs/calculation.md,specs/0076-calc-financial-database-and-limits.md 473ecde:crates/emend-calc/src/eval/precise.rs e4e5f58:specs/0076-calc-financial-database-and-limits.md 3addf69:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/dates.rs,crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/loans.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/recalc/tests.rs 21a3508:specs/0076-calc-financial-database-and-limits.md 808dae6:crates/emend-calc/src/eval/precise.rs 62f504f:specs/0076-calc-financial-database-and-limits.md 9e78794:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/precise.rs 81b9230:records/logs/m14p3-p2/README.md,records/logs/m14p3-p2/design-note.md,records/logs/m14p3-p2/dry-1.log,records/logs/m14p3-p2/dry-1.sh,records/logs/m14p3-p2/finding-mirr.md,records/logs/m14p3-p2/independent-check-1.md,records/logs/m14p3-p2/independent-check-2.md,records/logs/m14p3-p2/rows-trial.log,records/logs/m14p3-p2/run-1.log,records/logs/m14p3-p2/run-1.sh,records/logs/m14p3-p2/run-2.log,records/logs/m14p3-p2/run-2.sh,records/logs/m14p3-p2/scripts/bound.py,records/logs/m14p3-p2/scripts/eleven-1.py,records/logs/m14p3-p2/scripts/eleven.py,records/logs/m14p3-p2/scripts/held.rs,records/logs/m14p3-p2/scripts/make-loans.py,records/logs/m14p3-p2/scripts/make-rows.py,records/logs/m14p3-p2/scripts/moves.py,records/logs/m14p3-p2/scripts/rows-142.txt,records/logs/m14p3-p2/scripts/rows-148.txt,records/logs/m14p3-p2/scripts/rows.txt,records/logs/m14p3-p2/scripts/turned.py,records/logs/m14p3-p2/stop-report.md 78d3e42:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md ee419ae:specs/0076-calc-financial-database-and-limits.md 0e35dc6:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs 13927a2:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/aggregate/tests.rs,crates/emend-calc/src/eval/lookup/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc.rs,crates/emend-calc/src/recalc/book.rs,crates/emend-calc/src/recalc/tests.rs,tools/calc-survey/src/compare.rs,tools/calc-survey/src/compare/tests.rs,tools/calc-survey/src/compare/whole.rs,tools/calc-survey/src/compare/whole/tests.rs 850bf37:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs 113c8c7:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/database.rs,crates/emend-calc/src/eval/database/tests.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/information.rs,crates/emend-calc/src/eval/information/tests.rs,crates/emend-calc/src/eval/text.rs,crates/emend-calc/src/eval/text/tests.rs,crates/emend-calc/src/graph.rs,crates/emend-calc/src/graph/tests.rs,crates/emend-calc/src/recalc/tests.rs 49fd160:specs/0076-calc-financial-database-and-limits.md"
# P3's code, and the commit it follows.
readonly CODE_AT=113c8c7 CODE_BEFORE=ee419ae
# The documents, as planning sent them.
readonly SHAS="3440d0c:ROADMAP.md:1f7a9e93fbdadc59667a25914edad3708f48d379508f316d0d193f056dca1c7d 3440d0c:specs/0075-calc-math-and-statistics.md:db4ce27e69af8bcba8a654b7a277fa6a39acde719ade9e9070a7e833e48f0b67 4d7661c:ROADMAP.md:d4e1092aa6e834a7bfea39f1d60fe337bd93986df99be956d8abe25027e39741 4d7661c:specs/0076-calc-financial-database-and-limits.md:cc38517064abc92cc15742f83ac6bdd61484060ca7dc2f973334c51c4762b038 022015d:specs/0076-calc-financial-database-and-limits.md:f86abc35db00b29577d16e9a69345481a8eee258fd213645d77da99e62bd182a 394591c:specs/0076-calc-financial-database-and-limits.md:ea10cfd9e35e907452c976e795d0da905c1f8498c0c52ace335b401c392ba7bf 3063cf0:specs/0076-calc-financial-database-and-limits.md:5208101465fc6db5c71c8299a0c29f901c927546319fa5c0bd92fb1bf175d70e 0fdb799:specs/0076-calc-financial-database-and-limits.md:410b22369e84f5b7204b3a8f2bfb38d8b4746a28d7d6bb44038933de7112aa1b cee5c24:specs/0076-calc-financial-database-and-limits.md:a5d2335e69efc13939a880be14b6f57ada2ac740c0b064a4f151383559b93b60 2deb74b:specs/0076-calc-financial-database-and-limits.md:4d40ee1fdda2b205911109faa96b762deeb8b8c01c6c09d31cc2fae91157787b 0aa92dd:specs/0076-calc-financial-database-and-limits.md:3f1618591391a89b4606cc5d9b383677f8c3b2f2dd6f7b0ce9e7b0e4b473c091 ad59067:specs/0076-calc-financial-database-and-limits.md:3e83f7a9fdbd5b0906653d9e0423f5524422c6df7a18cea2a8bb5dd3a33367f6 436b58f:CHANGELOG.md:5b360025d068926f9f95b7b5f37bb519c771bdc037384557be6f59825fcbf9cb 436b58f:ROADMAP.md:eeb5e42a7bc40a906961f13f188ad552a440a0c9501bc69fd13c28fe648321e1 436b58f:docs/calculation.md:4e5bacb0499c5a3ee22e65fe833892992e92d86006100b75d6035f7a4c6e0945 436b58f:specs/0076-calc-financial-database-and-limits.md:b6c7521b28d226be7e8397520b25f3b97fdfb09d162737e889b867d6bb9a9676 e4e5f58:specs/0076-calc-financial-database-and-limits.md:3cdd309ba45ba667040f415331eed117f5859773ec14b479434ac8f4a1fd8527 21a3508:specs/0076-calc-financial-database-and-limits.md:10899eaae2017a096a7825066882f19866f2399de9e80d5672e26962b5faad43 62f504f:specs/0076-calc-financial-database-and-limits.md:bb1ca96eadd6a1fa077cccc463e369e89e49132fbc553daecc96f7219e2321d4 78d3e42:ROADMAP.md:a56c6eda6f340b9983692b6708cb289b9718faa20866e7694384907e3a05f9c0 78d3e42:specs/0076-calc-financial-database-and-limits.md:01df80a5e619ee7c14462da251e5f1bbce4045d46145cea18ea6a8f10103361e ee419ae:specs/0076-calc-financial-database-and-limits.md:670255f6d58398e9fed967ab65b798d546531c9960474d76f87634e93af46efb 49fd160:specs/0076-calc-financial-database-and-limits.md:39f04a8cef01ade348468b7e5a78b2600f6fe3f7a80cee0b5d63f94eb738b082"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 569 and calc-survey's 151 (records/logs/m14p3-p2/run-2.log), 20 and 1 new.
readonly TESTS="emend-calc:589:--lib calc-survey:152: ref-survey:31:"
readonly NEW_TESTS="eval::aggregate::tests::subtotals_cells_answer_for_a_sheet_as_the_callers eval::database::tests::the_seven_give_the_examples_of_the_pages_and_the_standard eval::database::tests::the_seven_by_what_the_records_that_pass_hold eval::database::tests::the_seven_by_the_form_of_the_field eval::database::tests::the_seven_refuse_and_end_as_the_five eval::finance_more::tests::mirr_below_a_rate_of_minus_1_keeps_the_size_and_the_sign eval::information::tests::isref_and_areas_of_each_form_of_argument eval::information::tests::a_comma_with_no_parentheses_of_its_own_is_an_argument_too_many eval::information::tests::type_of_each_kind_of_value eval::information::tests::error_type_of_each_error eval::lookup::tests::indirect_to_a_sheet_not_held_or_another_workbook_is_ref eval::text::tests::fixed_rounds_and_writes_its_decimals eval::text::tests::dollar_writes_a_currency_and_parentheses_below_0 eval::text::tests::fixeds_and_dollars_argument_counts graph::tests::p3_type_error_type_and_the_seven_read_every_cell_of_their_areas graph::tests::p3_a_comma_in_any_other_argument_gives_its_edges recalc::tests::indirect_reads_the_sheets_the_workbook_holds recalc::tests::p3_each_of_the_13_is_computed_and_written_and_fed_by_each_argument recalc::tests::p3_the_four_follow_what_an_edit_changes recalc::tests::p3_isref_and_areas_of_their_own_cell_are_no_cycle_and_not_fed"
# The older readers of the pairs and flows; their files do not change.
readonly OLD_READERS="eval::financial::tests::the_financial_functions_give_one_checksum eval::financial::tests::irr_is_refused_where_a_step_reaches_a_rate_of_minus_1 eval::numeric::tests::slope_reads_pairs eval::numeric::tests::slope_takes_both_arguments_as_arrays eval::numeric::tests::intercept_and_correl_read_pairs_as_slope_does eval::numeric::tests::intercept_and_correl_take_both_arguments_as_arrays eval::numeric::tests::covariances_errors eval::numeric::tests::p2_the_pairs_of_the_pages eval::numeric::tests::forecast_reads_x_first_and_its_limits eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays eval::financial::tests::irr_settles_at_the_root_npv_takes_to_0 eval::financial::tests::irr_and_rate_have_no_numbers_at_a_rate_of_minus_1 eval::financial::tests::irr_errors_and_refusals"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m14p2-p2/run-5.log line 6609 gives its sha256.
readonly BASE=$BUILD/m14p2-p2/logged5/whole.txt
readonly BASE_SHA=71dc9f1d3ea0744c638ba2fcae762ce6f46c0fab692cf2ec112e59caccfcc728
# records/logs/m14p3-p2/run-2.log: P2's code, recalculate not linked, linked;
# the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=395808 SIZE_RECALC=527144 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
# P2's results at 9e78794: records/logs/m14p3-p2/run-2.log, the sha256 of each.
readonly P2_RESULTS="0068:093724a550377b3a1d9ba7f9673949effc843662fcb887bab8235cbab5ee1e65 0069:e64202bd982b44d595e152c492a3a62bed7288ad0538993470f6dda1450d8b99 0070:6a8f179f099f176d0cd888356705813c54eebff9419c81074cc28c4bd71e4b08 0074:0e2ca7f35e56d4fd944e1ccb992a016ef03eefe747c8f5c9a003b7ebacb99d7e 0075:ea73710ee4aff0160455476959a754c3bdecad5c83cb45bb37b5d05215edc989"
readonly OLDER="0068:432:0 0069:301:12 0070:145:9 0074:373:11 0075:790:2"
# This phase's scripts, each with its sha256.
readonly TOOLS="thirteen.py:0fd6041469383fc7ef3c6e21e80d6c2be3d7d2a1087da01cc28e7d4b6548ea7d mirr-below.py:e757ec122e852793ad4ed26c7a230b9e77f668bf19169b2c3e9c2087dacea4af mirr-below.tsv:29f19982ffde487eb1108711fcef91a14ee7828e9cc8ba35854eed9b28d421a8 eleven.py:45dc0b59c56297fea1bf96eec3ae566916b876dd347dd54f2d6db18eb510bf15 held.rs:e40dc89708d11220ea8513eb8528f6110e71a02060335abb67baaa758730cc38 moves.py:04c42937a72513cb0467796fbd5e19d753677dd3efc12cace99edb5e6e857e73 make-rows.py:e379000ee19e744e8adc1ac370afedc472419e331191cb479dcc6b79869fa755 rows.tsv:37b6348af2eca268116df2c369da43d68f5da4fc121d6fea73bf2079a29444a6"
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
  local still=""; for f in eval/{financial,numeric,math,statistics,angles,whole,precise,lookup}.rs eval/precise/{reference,lists,kinds,zeros,held,powers,reciprocals,loans}.txt eval/{financial,numeric,math,statistics,precise}/tests.rs lib.rs; do still="$still $C/$f"; done
  # shellcheck disable=SC2086
  check "the evaluator's other modules, the eight reference tables and the older readers' tests do not change" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- $still
  check "each of those files exists" same "$(git ls-tree --name-only "$CODE_AT" $still | wc -l)" 22
  check "nothing outside emend-calc and calc-survey changes" same "$(git diff --name-only "$CODE_BEFORE" "$CODE_AT" | grep -v -E '^(crates/emend-calc|tools/calc-survey)/src/')" ""
  control "eval/database.rs does change" not git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/database.rs"
  echo "\$ git diff $CODE_BEFORE $CODE_AT, the lines taken out of the tests"; git diff "$CODE_BEFORE" "$CODE_AT" -- $(git diff --name-only "$CODE_BEFORE" "$CODE_AT" | grep 'tests[.]rs$') | grep -E '^-[^-]' | tee "$W/gone"
  check "they are the 11 that the report names" same "$(wc -l <"$W/gone")" 11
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
    check "$tgt ran calc-survey's compare::whole::tests::indirect_reads_the_sheets_the_workbook_holds" grep -q -x -F "test compare::whole::tests::indirect_reads_the_sheets_the_workbook_holds ... ok" "$W/test-calc-survey-$tgt"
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
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/change-$k")" "0:589"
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
  check "135 rows of rules" same "$(wc -l <"$RUN/changes.tsv")" 135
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
  local S=$PHASE/scripts d=$RUN/values t k f; mkdir "$d"
  note "## the values against second implementations of the rules"
  python3 -I -B "$S/thirteen.py" list "$d/thirteen.tsv"; python3 -I -B "$S/eleven.py" list "$d/eleven.tsv"; python3 -I -B "$S/mirr-below.py" make >"$d/mirr.tsv"
  check "mirr-below.py gives the calls of the trial" cmp -s "$d/mirr.tsv" "$S/mirr-below.tsv"
  mkdir "$d/tree"; git archive "$CODE" | tar -xm -C "$d/tree"; cat "$S/held.rs" >>"$d/tree/$C/eval/financial/tests.rs"
  for t in x86_64-unknown-linux-gnu $I686; do for k in thirteen mirr eleven; do
    (cd "$d/tree" && HELD=$d/$k.tsv CARGO_TARGET_DIR=$RUN/t-values cargo test --release --locked --target "$t" -p emend-calc --lib held_answers -- --nocapture) >"$d/$k-$t.out" 2>&1
    check "$k, $t: an answer for each of the $(wc -l <"$d/$k.tsv") calls" same "$(grep -c '^HELD' "$d/$k-$t.out")" "$(wc -l <"$d/$k.tsv")"
  done; done
  for k in thirteen mirr eleven; do
    grep '^HELD' "$d/$k-x86_64-unknown-linux-gnu.out" >"$d/$k.out"
    check "$k: the same bits on both targets" same "$(grep '^HELD' "$d/$k-$I686.out" | sha256sum)" "$(sha256sum <"$d/$k.out")"
  done
  note "## the seven of databases, FIXED and DOLLAR"
  echo "\$ python3 -I thirteen.py score <the calls> <the answers>"; python3 -I -B "$S/thirteen.py" score "$d/thirteen.tsv" "$d/thirteen.out" | tee "$d/score"; RC=${PIPESTATUS[0]}
  check "each of the 54000 values holds: a text, a logical or an error exactly, a number within 1E-14 of it" same "$RC:$(grep -c '^calls 54000 not held 0 ;' "$d/score")" 0:1
  check "nine functions are scored" same "$(grep -E '^[A-Z]+ \| ' "$d/score" | wc -l)" 9
  awk -F '\t' -v OFS='\t' '/^HELD/ && $3 == "n" { $4 = sprintf("%.17g", 3 * $4 + 7) } /^HELD/ && $3 == "v" && $4 ~ /^"/ { sub(/"$/, "0\"", $4) } { print }' "$d/thirteen.out" >"$RUN/ctl/thirteen"
  python3 -I -B "$S/thirteen.py" score "$d/thirteen.tsv" "$RUN/ctl/thirteen" >"$RUN/ctl/score"; RC=$?
  echo "\$ each number as 3x + 7 and each text with a 0 more, scored"; grep '^calls ' "$RUN/ctl/score"
  control "values of each of the nine fail there (ruling M 2)" same "$RC:$(grep '^calls ' "$RUN/ctl/score" | sed 's/.*by function: //' | awk '{ for (i = 1; i < NF; i += 2) if ($(i + 1) < 800) b++; print NF / 2, b + 0 }')" "1:9 0"
  note "## MIRR below a rate of -1 (rulings M 1 and N 2)"
  echo "\$ python3 -I mirr-below.py score <the answers>"; python3 -I -B "$S/mirr-below.py" score "$d/mirr.out" | tee "$d/score-mirr"
  right() { grep -v '^B' "$1" | grep -c -E "'wrong': 0, 'num_for_value': 0, 'value_for_error': 0,"; }
  check "each of the 2003 values holds: no wrong number, no error for a value, no value for an error" same "$(right "$d/score-mirr"):$(grep -v '^B' "$d/score-mirr" | tr -c '0-9a-z_\n' ' ' | awk '{ for (i = 1; i < NF; i++) if ($i ~ /^(right|error_right)$/) s += $(i + 1) } END { print s }')" 2:2003
  awk -F '\t' -v OFS='\t' '/^HELD/ && $3 == "n" { $4 = sprintf("%.17g", 3 * $4 + 7) } { print }' "$d/mirr.out" >"$RUN/ctl/mirr.out"
  python3 -I -B "$S/mirr-below.py" score "$RUN/ctl/mirr.out" >"$RUN/ctl/score-mirr"; echo "\$ each number as 3x + 7, scored"; grep -v '^B' "$RUN/ctl/score-mirr"
  control "there neither list holds" same "$(right "$RUN/ctl/score-mirr")" 0
  mkdir "$d/tree-before"; git archive "$CODE_BEFORE" | tar -xm -C "$d/tree-before"; cat "$S/held.rs" >>"$d/tree-before/$C/eval/financial/tests.rs"
  (cd "$d/tree-before" && HELD=$d/mirr.tsv CARGO_TARGET_DIR=$RUN/t-values-before cargo test --release --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib held_answers -- --nocapture) >"$d/mirr-before.out" 2>&1
  python3 -I -B "$S/mirr-below.py" score "$d/mirr-before.out" >"$d/score-before"; echo "\$ mirr-below.py score, at $CODE_BEFORE"; grep -v '^B' "$d/score-before"
  control "at $CODE_BEFORE neither list holds" same "$(right "$d/score-before")" 0
  note "## P2's eleven again"
  echo "\$ python3 -I eleven.py score <the calls> <the answers>"; python3 -I -B "$S/eleven.py" score "$d/eleven.tsv" "$d/eleven.out" | tee "$d/score-eleven"; RC=${PIPESTATUS[0]}
  check "every rule holds in P2's 65798 calls" same "$RC:$(grep -c '^calls 65798 rules not held 0 ; CUMIPMT and CUMPRINC not the nearest double: 0 ;' "$d/score-eleven")" 0:1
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
    check "$k: only cases that call a moved name move, none changes its kind but INDIRECT refused and now #REF!" same "$RC" 0; [ $RC = 0 ] || finding "$k: a value of another function changed"
    if [ "$k" = 0069 ]; then
      check "0069: P2's last logged results are those of ${PUSHED:0:7}, byte for byte" same "$(sha "$name.old")" "$(tr ' ' '\n' <<<"$P2_RESULTS" | sed -n "s/^$k://p")"
      check "0069: of its lines two alone differ, INDIRECT to a sheet not there and to another workbook, #REF! (ruling N 3)" same "$(diff "$name.old" "$name.now" | grep '^>' | cut -c3- | cut -f1,6 | tr '\t\n' '  ')" "indirect-9 #REF! indirect-10 #REF! "
    else check "$k: the results are P2's last logged ones, byte for byte" same "$(sha "$name.now")" "$(tr ' ' '\n' <<<"$P2_RESULTS" | sed -n "s/^$k://p")"; fi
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
  local names='SLN|SYD|DB|DDB|EFFECT|NOMINAL|CUMIPMT|CUMPRINC|ISPMT|MIRR|XNPV|DCOUNTA|DGET|DPRODUCT|DSTDEV|DSTDEVP|DVAR|DVARP|TYPE|ERROR[.]TYPE|ISREF|AREAS|FIXED|DOLLAR'
  own() { grep -E "[.]($names)[.	]|^function	($names)	" "$1"; }
  rest() { grep -v -E "[.]($names)[.	]|^function	($names)	" "$1"; }
  echo "\$ diff <the base> <the fresh output>, the lines of P2's eleven names and the 13 counted alone"; note "their lines: $(own "$BASE" | wc -l) in the base, $(own "$fresh" | wc -l) now"; own "$fresh" | sed -E "s/[.]($names)([.	])/.NAME\2/; s/^function	($names)	/function	NAME	/" | sort | uniq -c
  diff "$BASE" <(rest "$fresh"); RC=$?
  check "without the 192 lines of the 24 names it is the base byte for byte: no count over the 39 changed" same "$RC:$(own "$fresh" | wc -l):$(own "$BASE" | wc -l)" 0:192:0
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
  note "specs/0076 P3, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p3-p3, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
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
