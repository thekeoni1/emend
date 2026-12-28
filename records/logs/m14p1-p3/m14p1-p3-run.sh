#!/usr/bin/env bash
# Milestone 14 part 1 P3 (specs/0074-calc-newer-functions.md, rulings K and
# L): the driver. It checks the chain from the pushed main; then, in five
# lanes side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3)
# emend-calc's, calc-survey's and ref-survey's tests on both targets and the
# core's budget, (4) each new argument place and check removed in a copy,
# with the test that fails without it, (5) the counts of the whole-workbook
# recalculation over the 39 against Milestone 12's last logged output.
#
# Usage: RUN_DIR=<dir> bash m14p1-p3-run.sh <dry|run> <HEAD, the code commit or a doc commit after it>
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
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "usage: RUN_DIR=<dir> bash m14p1-p3-run.sh <dry|run> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p1-p3
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
# Ruling N 2: every lane's temporary files are on the run's own disk.
export TMPDIR=$RUN/temporary; mkdir "$TMPDIR" || exit 2
cd "$REPO" || exit 2

readonly PUSHED=dd3c9f748b2fa2490b142865d0806c01145fdeec
readonly SPEC=specs/0074-calc-newer-functions.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="c667a48:ROADMAP.md,$SPEC 4e1e84e:$SPEC f920245:$C/eval.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/lookup/tests.rs,$C/eval/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 8456dcc:$SPEC e639435:$SPEC 1792557:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-dry1.py,records/logs/m14p1-p1/count-bare.py,records/logs/m14p1-p1/design-note.md,records/logs/m14p1-p1/dry1-run.log,records/logs/m14p1-p1/dry2-run.log,records/logs/m14p1-p1/independent-check-1.md,records/logs/m14p1-p1/m14p1-p1-run-dry1.sh,records/logs/m14p1-p1/m14p1-p1-run-dry2.sh,records/logs/m14p1-p1/m14p1-p1-run.sh,records/logs/m14p1-p1/run.log,records/logs/m14p1-p1/stop-report-2.md,records/logs/m14p1-p1/stop-report.md 0b03da2:$SPEC 4e20965:$C/eval/functions/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 2665186:$SPEC dc7824f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-2.py,records/logs/m14p1-p1/dry3-run.log,records/logs/m14p1-p1/independent-check-2.md,records/logs/m14p1-p1/m14p1-p1-run-2.sh,records/logs/m14p1-p1/run-2.log,records/logs/m14p1-p1/stop-report-3.md cf5cb57:$SPEC 17a38df:$C/recalc/tests.rs dcfd22f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/independent-check-3.md,records/logs/m14p1-p1/m14p1-p1-run-3.sh,records/logs/m14p1-p1/run-3.log bbb5a8b:ROADMAP.md,$SPEC 49cbe83:$SPEC 2739c43:$C/eval.rs,$C/eval/aggregate.rs,$C/eval/aggregate/tests.rs,$C/eval/criteria.rs,$C/eval/criteria/tests.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/information.rs,$C/eval/information/tests.rs,$C/eval/join.rs,$C/eval/join/tests.rs,$C/eval/lookup.rs,$C/eval/lookup/tests.rs,$C/eval/lookup/xlookup.rs,$C/eval/lookup/xlookup/tests.rs,$C/eval/tests.rs,$C/eval/text.rs,$C/eval/text/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/book.rs,$C/recalc/tests.rs f99d61b:$SPEC 78d14a9:$C/graph.rs,$C/graph/tests.rs,$C/recalc/tests.rs cb47d29:$SPEC ddf642c:records/logs/m14p1-p2/README.md,records/logs/m14p1-p2/design-note.md,records/logs/m14p1-p2/dry1-run.log,records/logs/m14p1-p2/dry2-run.log,records/logs/m14p1-p2/independent-check.md,records/logs/m14p1-p2/m14p1-p2-run.sh,records/logs/m14p1-p2/run.log,records/logs/m14p1-p2/stop-report-2.md,records/logs/m14p1-p2/stop-report.md 986fb58:CHANGELOG.md,ROADMAP.md,docs/calculation.md,$SPEC d95e6a7:$SPEC d9a3a62:$C/eval.rs,$C/eval/aggregate.rs,$C/eval/aggregate/tests.rs,$C/eval/dates.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/lookup/tests.rs,$C/eval/lookup/xlookup/tests.rs,$C/eval/math.rs,$C/eval/math/tests.rs,$C/eval/numeric.rs,$C/eval/numeric/tests.rs,$C/eval/statistics.rs,$C/eval/tests.rs,$C/graph/tests.rs,$C/parser/tests.rs,$C/recalc/tests.rs fc11ba0:$SPEC 118820d:$SPEC"
# P3's code, and the commit it follows.
readonly CODE_AT=d9a3a62 CODE_BEFORE=d95e6a7
# The documents, as planning sent them.
readonly SHAS="c667a48:ROADMAP.md:442ba83180f8ee105fa315a7bbbd89bc27c37de364dcec4351998cfd0ce7d6d7 c667a48:$SPEC:67b0aad28dceabe641211c45fa5a4f9178ac1844c8c3519bac83c3678c99c89c 4e1e84e:$SPEC:61553536ab89ebaa4d8d6cd30dd67738521f31001c812cf847059619490a48c8 8456dcc:$SPEC:d04f4cf7fbf5b91dbe17ea44241a2b9e7260414b36dfbea4ca7a7a27cd0da1d0 e639435:$SPEC:0421e2a88411f1a19877f5675974b7a66a7326c1e39f954431e8fa782b4c1d31 0b03da2:$SPEC:ac40317a95eccc2e41b8810bbc1a68e73810403640542458eac8392f4856231c 2665186:$SPEC:567b35102ac09125b556990d274f8701a053b50208093dee64157fef8bc5d2b6 cf5cb57:$SPEC:bc869424d69a9a3c3f3674affb1f1b28fd1a6b4029a8dbd837c56aeeba05df21 bbb5a8b:ROADMAP.md:5e55f28b6d850abe75cdd7eba548c686187b6abd41d5a1ff2483eee244545c2a bbb5a8b:$SPEC:7f63a96c98d70cd89d5bcf092a06774429c4f5b25bbd70d3219aae86320de2c2 49cbe83:$SPEC:7f5a1cb950d0e7bc99721e768c1789388145c35aa65073da27a91d65d254d93e f99d61b:$SPEC:84f7b63e0e9115067dec9d240ec4d5e16cd0f340ff02f54a00448a5df12eb172 cb47d29:$SPEC:1508b2de024af039b46c67f049e1f77e82ecbe8cac0edab5ceac8357524eb37e 986fb58:ROADMAP.md:1f25c3a617673534805f88be0afc2281ab468928bb97f90586329d98be41fe90 986fb58:CHANGELOG.md:864ca85faf6cde48600409cf720bff104d0e8a380743f27847451efa6d78cdc8 986fb58:docs/calculation.md:60cc9b258a2a48d909a688b2ce14d99ee2fc3765e039e3086788bcaf49569dc3 986fb58:$SPEC:bc8dd9fc706e62436181bd55427e25192d1774a730dbb97403700230a9dfa6d7 d95e6a7:$SPEC:ff0bb17765f592f744ea625d0ccbde184decf5b7f076b8126faa8f798031edc4 fc11ba0:$SPEC:676c16e7e89f9e13138e3f3f8551d888a54d1e8d21c199ae7487a4f4c2bb2dba 118820d:$SPEC:12173fa5842f60938375315dd91e28480dfa6c6e8fef051b4c6ed62039e6e0c3"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 408 (records/logs/m14p1-p2/run.log), 23 new and 2 of the
# removed list gone; the tools' as there.
readonly TESTS="emend-calc:429:--lib calc-survey:149: ref-survey:31:"
readonly NEW_TESTS="eval::aggregate::tests::rank_avg_is_the_mean_of_the_ranks_of_equal_numbers eval::dates::tests::a_weekend_not_listed_and_the_order_of_errors eval::dates::tests::days_from_the_second_date_to_the_first eval::dates::tests::each_weekend_number_and_text_gives_its_days_off eval::dates::tests::isoweeknum_is_weeknums_type_21 eval::dates::tests::networkdays_intl_counts_the_days_that_work eval::dates::tests::workday_intl_equals_a_walk_a_day_at_a_time eval::dates::tests::workday_intls_other_rules eval::functions::tests::a_newer_function_is_found_by_its_stored_name_alone eval::functions::tests::a_second_name_gives_what_the_older_one_gives eval::functions::tests::p2_switch_compares_its_values_exactly eval::lookup::xlookup::tests::p2_an_expression_over_an_area_is_refused_as_an_array_argument eval::lookup::xlookup::tests::p2_one_value_is_a_line_of_one eval::lookup::xlookup::tests::p2_xlookup_over_areas_of_another_sheet eval::math::tests::ceiling_math_and_floor_math_by_sign_and_mode eval::numeric::tests::covariance_over_the_count_and_over_one_less eval::numeric::tests::covariances_errors graph::tests::p2_a_ranges_corners_inside_rows_give_their_edges recalc::tests::a_weekend_text_and_a_holiday_in_cells_are_fed_by_their_edits recalc::tests::an_edit_read_by_each_argument_of_the_seventeen_is_not_missed recalc::tests::days_of_a_text_not_read_is_reported recalc::tests::p2_isformula_of_a_kept_formula_an_edit_feeds_is_stale recalc::tests::the_seventeen_are_computed_in_their_stored_form_and_kept_in_the_other"
# The functions of P2 and P3, as `--whole` names them.
readonly NEWER="_XLFN.IFS _XLFN.IFNA _XLFN.XOR _XLFN.SWITCH _XLFN.CONCAT _XLFN.TEXTJOIN _XLFN.NUMBERVALUE _XLFN.UNICHAR _XLFN.UNICODE _XLFN.MAXIFS _XLFN.MINIFS _XLFN.XLOOKUP _XLFN.XMATCH _XLFN.ISFORMULA _XLFN.STDEV.S _XLFN.STDEV.P _XLFN.VAR.S _XLFN.VAR.P _XLFN.MODE.SNGL _XLFN.PERCENTILE.INC _XLFN.QUARTILE.INC _XLFN.RANK.EQ _XLFN.RANK.AVG _XLFN.COVARIANCE.P _XLFN.COVARIANCE.S _XLFN.CEILING.MATH _XLFN.FLOOR.MATH _XLFN.ISOWEEKNUM _XLFN.DAYS NETWORKDAYS.INTL WORKDAY.INTL"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m12p4-p3/run.log line 2621 gives its sha256.
readonly BASE=$BUILD/m12p4-p3/logged/whole.txt
readonly BASE_SHA=790b2c0dbb2a41b066b1b5501c0607d85548aaec0098824ed0bf37a1800fef82
# The class added since that output.
readonly KEYS=lookup_not_computed
CARGO_BUILD_JOBS=$(( ($(nproc) + 2) / 3 )); export CARGO_BUILD_JOBS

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
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is ${PUSHED:0:7}: nothing is pushed" same "$(cat "$W/remote")" "$PUSHED"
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
  check "recalc.rs, recalc/book.rs and graph.rs do not change in P3" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/recalc.rs" "$C/recalc/book.rs" "$C/graph.rs"
  control "eval.rs does" not git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval.rs"
  git grep -n -E 'NotYetComputed|not_yet_computed|\bNEWER\b' "$CODE" -- "$C" >"$W/newer"
  check "NEWER and not_yet_computed are gone from the crate (ruling L 8)" same "$(wc -c <"$W/newer")" 0
  control "the same search finds them at $CODE_BEFORE" git grep -q -E 'NotYetComputed|not_yet_computed|\bNEWER\b' "$CODE_BEFORE" -- "$C"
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

lane_removals() { # rulings K 2 and K 3
  note "## each new argument place and check removed, one at a time, in a copy of the tree"
  local d=$RUN/removals f n=0 name t; f=$d/$C
  mkdir "$d"; git archive "$CODE" | tar -x -C "$d"; cp -r "$f" "$RUN/src-kept"
  cat >"$RUN/removals.tsv" <<'ROWS'
XLOOKUP's lookup area as an array place (P2)	eval.rs	Function::XLookup => i == 1 || i == 2,	Function::XLookup => i == 2,	eval::lookup::xlookup::tests::p2_an_expression_over_an_area_is_refused_as_an_array_argument
XLOOKUP's return area as an array place (P2)	eval.rs	Function::XLookup => i == 1 || i == 2,	Function::XLookup => i == 1,	eval::lookup::xlookup::tests::p2_an_expression_over_an_area_is_refused_as_an_array_argument
XMATCH's array place (P2)	eval.rs	 | Function::XMatch => i == 1,	 => i == 1,	eval::lookup::xlookup::tests::p2_an_expression_over_an_area_is_refused_as_an_array_argument
the COVARIANCEs' first array place	eval.rs	Function::CovarianceP | Function::CovarianceS => true,	Function::CovarianceP | Function::CovarianceS => i == 1,	eval::numeric::tests::covariances_errors
the COVARIANCEs' second array place	eval.rs	Function::CovarianceP | Function::CovarianceS => true,	Function::CovarianceP | Function::CovarianceS => i == 0,	eval::numeric::tests::covariances_errors
PERCENTILE.INC's array place, shared	eval.rs	        | Function::Percentile\n        | Function::Quartile => i == 0,	        | Function::Quartile => i == 0,	eval::functions::tests::a_second_name_gives_what_the_older_one_gives
QUARTILE.INC's array place, shared	eval.rs	        | Function::Percentile\n        | Function::Quartile => i == 0,	        | Function::Percentile => i == 0,	eval::functions::tests::a_second_name_gives_what_the_older_one_gives
COVARIANCE.S's check of one pair	eval/numeric.rs	if over <= 0.0 {	if n <= 0.0 {	eval::numeric::tests::covariances_errors
the size of the significance	eval/math.rs	second.abs() };	second };	eval::math::tests::ceiling_math_and_floor_math_by_sign_and_mode
a significance written empty	eval/math.rs	let no_step = matches!(args.get(1), None | Some(Item::Missing));	let no_step = args.get(1).is_none();	eval::math::tests::ceiling_math_and_floor_math_by_sign_and_mode
a significance of 0	eval/math.rs	if s == 0.0 {\n                // FLOOR's	if s < 0.0 {\n                // FLOOR's	eval::math::tests::ceiling_math_and_floor_math_by_sign_and_mode
the mode for an n below 0 alone	eval/math.rs	let turned = n < 0.0 && 	let turned = 	eval::math::tests::ceiling_math_and_floor_math_by_sign_and_mode
ISOWEEKNUM's refusal of a boolean	eval/dates.rs	\n                | Function::IsoWeekNum\n	\n	eval::dates::tests::isoweeknum_is_weeknums_type_21
DAYS's text branch	eval/dates.rs	            Value::Text(t) => match text_to_date(t, epoch, cells.today()) {\n                DateText::Serial(s) => Ok(s),	            Value::Text(t) if t.is_empty() => match text_to_date(t, epoch, cells.today()) {\n                DateText::Serial(s) => Ok(s),	eval::dates::tests::days_from_the_second_date_to_the_first
DAYS's check of the range	eval/dates.rs	serials.map(|n| whole_day(n, epoch));	serials.map(|n| Some(n.trunc() as i64));	eval::dates::tests::days_from_the_second_date_to_the_first
a weekend written empty	eval/dates.rs	None | Some(Item::Missing) => return Ok(Ok(	None => return Ok(Ok(	eval::dates::tests::a_weekend_not_listed_and_the_order_of_errors
the weekend's refusal of a boolean	eval/dates.rs	Value::Boolean(_) => return Ok(Err(ErrorValue::Value)),\n        Value::Text(t) => {	Value::Boolean(_) => 1.0,\n        Value::Text(t) => {	eval::dates::tests::a_weekend_not_listed_and_the_order_of_errors
the weekend's number check	eval/dates.rs	return Ok(Err(ErrorValue::Num));	return Ok(Ok(SATURDAY_AND_SUNDAY));	eval::dates::tests::a_weekend_not_listed_and_the_order_of_errors
the weekend's length check	eval/dates.rs	if t.len() != 7 {	if t.len() > 99 {	eval::dates::tests::a_weekend_not_listed_and_the_order_of_errors
the weekend's character check	eval/dates.rs	_ => return Ok(Err(ErrorValue::Value)),\n                };	_ => true,\n                };	eval::dates::tests::a_weekend_not_listed_and_the_order_of_errors
WORKDAY.INTL's check of seven days off	eval/dates.rs	if working_days(&off) == 0 =>	if working_days(&off) > 7 =>	eval::dates::tests::workday_intls_other_rules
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
  while IFS=$'\t' read -r name _ _ _ t; do
    n=$((n + 1))
    python3 -I "$RUN/remove.py" "$RUN/removals.tsv" "$n" "$f" || { check "$n: $name: the text is found once" false; continue; }
    diff -r "$RUN/src-kept" "$f"
    SHOW="(cd <run>/removals && cargo test --locked -p emend-calc --lib)  # $n: $name"
    echo "\$ $SHOW"; SHOW=""
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-removals cargo test --locked -p emend-calc --lib) >"$W/removal" 2>&1; RC=$?
    grep -E '^test .* \.\.\. FAILED$|^test result|^error' "$W/removal"
    control "without $name, $t fails" same "$RC:$(grep -c -x -F "test $t ... FAILED" "$W/removal")" 101:1
    rm -rf "$f"; cp -r "$RUN/src-kept" "$f"
  done <"$RUN/removals.tsv"
  check "21 removals tried" same "$n" 21
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-removals cargo test --locked -p emend-calc --lib) >"$W/removal" 2>&1; RC=$?
  check "the copy with nothing removed passes" same "$RC:$(passed "$W/removal")" "0:429"
  rm -rf "$d" "$RUN/src-kept"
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
  local f k added=$RUN/added.txt rest=$RUN/whole-less-new.txt
  grep -E '\.fn\.DMIN(\.|	)|^function	DMIN	' "$BASE" >"$W/dmin"; grep -F split_character "$BASE" >"$W/split"
  check "the base has eight lines of DMIN and six of split_character, each 0 or unproven" same "$(wc -l <"$W/dmin"):$(wc -l <"$W/split"):$(cat "$W/dmin" "$W/split" | grep -c -v -E '	(0|unproven)$')" 8:6:0
  { for f in $NEWER; do sed "s/DMIN/$f/" "$W/dmin"; done; for k in $KEYS; do sed "s/split_character/$k/" "$W/split"; done; } | sort >"$added"
  check "they are 31 x 8 + 6 = 254 lines" same "$(sort -u "$added" | wc -l)" 254
  echo "\$ grep -E '_XLFN|[.]INTL|$KEYS' <the fresh output>"; grep -E "_XLFN|[.]INTL|$KEYS" "$fresh" | tee "$W/new-lines"
  check "no line names not_yet_computed" not grep -q not_yet_computed "$fresh"
  check "the lines of the 31 and of the class are those 254, each 0 or unproven" same "$(sort "$W/new-lines" | sha256sum)" "$(sha256sum <"$added")"
  grep -v -x -F -f "$added" "$fresh" >"$rest"
  echo "\$ cmp <the base> <the fresh output less those lines>"; cmp "$BASE" "$rest" 2>&1; RC=${PIPESTATUS[0]}
  check "the rest is the base byte for byte: no count over the 39 changed" same "$RC" 0
  echo "\$ diff <the base> <the fresh output less those lines>"; diff "$BASE" "$rest"
  [ "$RC" = 0 ] || finding "the counts over the 39 changed: the phase stops for planning's reading (ruling I 6)"
  sed 's/\(_XLFN.XLOOKUP.read	\)0$/\11/' "$fresh" | grep -v -x -F -f "$added" >"$RUN/ctl/whole"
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
  note "specs/0074 P3, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p1-p3, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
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
  elif commits; then
    for l in gate privacy tests removals corpus; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in gate privacy tests removals corpus; do wait "${pid[$l]}"; done
    for l in gate privacy tests removals corpus; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-removals "$RUN"/t-gate "$RUN"/t-tests "$RUN"/t-survey "$RUN"/temporary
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
