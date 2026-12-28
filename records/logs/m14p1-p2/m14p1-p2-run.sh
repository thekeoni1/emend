#!/usr/bin/env bash
# Milestone 14 part 1 P2 (specs/0074-calc-newer-functions.md, rulings H and
# I): the driver. It checks the chain from the pushed main; then, in four lanes side
# by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) emend-calc's,
# calc-survey's and ref-survey's tests on both targets, the sorted check's
# test without the check, the fix's tests without the fix, and the core's budget, (4) the counts of the
# whole-workbook recalculation over the 39 against Milestone 12's last logged
# output (ruling H 7).
#
# Usage: RUN_DIR=<dir> bash m14p1-p2-run.sh <dry|run> <HEAD, the code commit or a doc commit after it>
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
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "usage: RUN_DIR=<dir> bash m14p1-p2-run.sh <dry|run> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p1-p2
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
cd "$REPO" || exit 2

readonly PUSHED=dd3c9f748b2fa2490b142865d0806c01145fdeec
readonly SPEC=specs/0074-calc-newer-functions.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="c667a48:ROADMAP.md,$SPEC 4e1e84e:$SPEC f920245:$C/eval.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/lookup/tests.rs,$C/eval/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 8456dcc:$SPEC e639435:$SPEC 1792557:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-dry1.py,records/logs/m14p1-p1/count-bare.py,records/logs/m14p1-p1/design-note.md,records/logs/m14p1-p1/dry1-run.log,records/logs/m14p1-p1/dry2-run.log,records/logs/m14p1-p1/independent-check-1.md,records/logs/m14p1-p1/m14p1-p1-run-dry1.sh,records/logs/m14p1-p1/m14p1-p1-run-dry2.sh,records/logs/m14p1-p1/m14p1-p1-run.sh,records/logs/m14p1-p1/run.log,records/logs/m14p1-p1/stop-report-2.md,records/logs/m14p1-p1/stop-report.md 0b03da2:$SPEC 4e20965:$C/eval/functions/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 2665186:$SPEC dc7824f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-2.py,records/logs/m14p1-p1/dry3-run.log,records/logs/m14p1-p1/independent-check-2.md,records/logs/m14p1-p1/m14p1-p1-run-2.sh,records/logs/m14p1-p1/run-2.log,records/logs/m14p1-p1/stop-report-3.md cf5cb57:$SPEC 17a38df:$C/recalc/tests.rs dcfd22f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/independent-check-3.md,records/logs/m14p1-p1/m14p1-p1-run-3.sh,records/logs/m14p1-p1/run-3.log bbb5a8b:ROADMAP.md,$SPEC 49cbe83:$SPEC 2739c43:$C/eval.rs,$C/eval/aggregate.rs,$C/eval/aggregate/tests.rs,$C/eval/criteria.rs,$C/eval/criteria/tests.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/information.rs,$C/eval/information/tests.rs,$C/eval/join.rs,$C/eval/join/tests.rs,$C/eval/lookup.rs,$C/eval/lookup/tests.rs,$C/eval/lookup/xlookup.rs,$C/eval/lookup/xlookup/tests.rs,$C/eval/tests.rs,$C/eval/text.rs,$C/eval/text/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/book.rs,$C/recalc/tests.rs f99d61b:$SPEC 78d14a9:$C/graph.rs,$C/graph/tests.rs,$C/recalc/tests.rs cb47d29:$SPEC"
# The last code commit, ruling I's fix; the one before P2's code; and the
# one the fix follows.
readonly CODE_AT=78d14a9 CODE_BEFORE=49cbe83 BEFORE_FIX=2739c43
# The documents, as planning sent them.
readonly SHAS="c667a48:ROADMAP.md:442ba83180f8ee105fa315a7bbbd89bc27c37de364dcec4351998cfd0ce7d6d7 c667a48:$SPEC:67b0aad28dceabe641211c45fa5a4f9178ac1844c8c3519bac83c3678c99c89c 4e1e84e:$SPEC:61553536ab89ebaa4d8d6cd30dd67738521f31001c812cf847059619490a48c8 8456dcc:$SPEC:d04f4cf7fbf5b91dbe17ea44241a2b9e7260414b36dfbea4ca7a7a27cd0da1d0 e639435:$SPEC:0421e2a88411f1a19877f5675974b7a66a7326c1e39f954431e8fa782b4c1d31 0b03da2:$SPEC:ac40317a95eccc2e41b8810bbc1a68e73810403640542458eac8392f4856231c 2665186:$SPEC:567b35102ac09125b556990d274f8701a053b50208093dee64157fef8bc5d2b6 cf5cb57:$SPEC:bc869424d69a9a3c3f3674affb1f1b28fd1a6b4029a8dbd837c56aeeba05df21 bbb5a8b:ROADMAP.md:5e55f28b6d850abe75cdd7eba548c686187b6abd41d5a1ff2483eee244545c2a bbb5a8b:$SPEC:7f63a96c98d70cd89d5bcf092a06774429c4f5b25bbd70d3219aae86320de2c2 49cbe83:$SPEC:7f5a1cb950d0e7bc99721e768c1789388145c35aa65073da27a91d65d254d93e f99d61b:$SPEC:84f7b63e0e9115067dec9d240ec4d5e16cd0f340ff02f54a00448a5df12eb172 cb47d29:$SPEC:1508b2de024af039b46c67f049e1f77e82ecbe8cac0edab5ceac8357524eb37e"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 359 (records/logs/m14p1-p1/run-3.log) the forty of P2 and the
# nine of ruling I's fix; the tools' as there.
readonly TESTS="emend-calc:408:--lib calc-survey:149: ref-survey:31:"
readonly SORT_TEST=eval::lookup::xlookup::tests::a_binary_search_of_an_unsorted_line_is_refused
# Ruling I 5: each fails with the graph before the fix. The one of ruling I 4
# passes there too.
readonly FIX_TESTS="graph::tests::a_call_or_an_operand_inside_row_gives_its_edges_and_a_reference_none recalc::tests::an_edit_read_by_a_call_inside_row_is_not_missed recalc::tests::an_edit_read_by_a_call_inside_column_is_not_missed recalc::tests::an_edit_read_by_a_call_inside_rows_is_not_missed recalc::tests::an_edit_read_by_a_call_inside_columns_is_not_missed recalc::tests::an_edit_read_by_a_call_in_a_names_text_inside_row_is_not_missed recalc::tests::a_cell_that_reads_itself_through_row_is_computed_beside_a_call recalc::tests::a_call_not_computed_inside_rows_and_columns_is_reported"
readonly OFFSET_TEST=recalc::tests::an_edit_read_by_a_call_in_offsets_first_argument_is_not_missed
readonly NEW_TESTS="$FIX_TESTS $OFFSET_TEST eval::criteria::tests::maxifs_and_minifs_over_the_numbers_matched eval::criteria::tests::maxifs_and_minifs_with_no_number_an_error_and_other_shapes eval::functions::tests::ifna_catches_na_alone eval::functions::tests::ifs_takes_the_first_true_conditions_value eval::functions::tests::switch_takes_the_first_equal_values_result eval::functions::tests::the_newer_lazy_functions_argument_counts eval::functions::tests::xor_is_true_for_an_odd_number_of_trues eval::information::tests::isformula_is_what_the_caller_says eval::information::tests::isformula_of_an_area_is_of_one_cell eval::join::tests::an_area_of_delimiters_is_used_in_turn eval::join::tests::an_expression_over_an_area_gives_one_cell eval::join::tests::concat_joins_values_and_areas_row_by_row eval::join::tests::concat_past_the_limit_is_value eval::join::tests::empty_cells_past_those_in_use_are_counted_not_read eval::join::tests::textjoin_ignores_empty_items_or_counts_them eval::join::tests::textjoins_errors eval::join::tests::the_argument_counts_and_a_refused_cell eval::lookup::xlookup::tests::a_binary_search_of_a_sorted_line eval::lookup::xlookup::tests::a_binary_search_of_an_unsorted_line_is_refused eval::lookup::xlookup::tests::a_sorted_line_may_hold_every_kind eval::lookup::xlookup::tests::an_arguments_error_is_the_result eval::lookup::xlookup::tests::an_empty_value_finds_the_first_empty_cell eval::lookup::xlookup::tests::an_exact_match_compares_values_of_one_kind eval::lookup::xlookup::tests::modes_not_listed_and_modes_written_empty eval::lookup::xlookup::tests::the_argument_counts eval::lookup::xlookup::tests::the_next_smaller_and_the_next_larger eval::lookup::xlookup::tests::the_shapes_not_computed eval::lookup::xlookup::tests::wildcards_under_mode_2_alone eval::lookup::xlookup::tests::xlookup_gives_the_cell_beside_the_value_found eval::lookup::xlookup::tests::xlookups_result_is_a_reference eval::text::tests::numbervalue_reads_a_text_by_its_separators eval::text::tests::numbervalues_separators_and_other_values eval::text::tests::unichar_at_each_boundary eval::text::tests::unicode_gives_the_first_code_point recalc::tests::a_control_character_of_unichar_is_unwritable_as_chars_is recalc::tests::a_prefixed_name_in_a_defined_names_text_is_refused_where_it_is_reached recalc::tests::isformula_follows_the_edits_and_the_arrays recalc::tests::isformula_of_another_sheets_cells recalc::tests::the_fourteen_are_computed_in_their_stored_form_and_kept_bare recalc::tests::xlookup_reads_and_is_fed_by_cells_of_the_same_run"
# The functions computed in P2, as `--whole` names them.
readonly FOURTEEN="IFS IFNA XOR SWITCH CONCAT TEXTJOIN NUMBERVALUE UNICHAR UNICODE MAXIFS MINIFS XLOOKUP XMATCH ISFORMULA"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m12p4-p3/run.log line 2621 gives its sha256.
readonly BASE=$BUILD/m12p4-p3/logged/whole.txt
readonly BASE_SHA=790b2c0dbb2a41b066b1b5501c0607d85548aaec0098824ed0bf37a1800fef82
# The classes added since that output, in P1 and in P2.
readonly KEYS="not_yet_computed lookup_not_computed"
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
  SHOW="git diff $CODE_BEFORE $CODE_AT -- $C/eval/lookup.rs | grep '^-[^-]'"
  run "$W/lookup-removed" bash -c 'git diff "$1" "$2" -- "$3" | grep "^-[^-]"' _ "$CODE_BEFORE" "$CODE_AT" "$C/eval/lookup.rs"
  check "MATCH's file loses no line but one of its module comment (ruling H 3)" same "$(cat "$W/lookup-removed")" '-//! and is in `super`).'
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
  note "### the test of an unsorted line, in a copy of the tree whose sorted check passes every line (ruling H 3)"
  mkdir "$RUN/mutant"; git archive "$CODE" | tar -x -C "$RUN/mutant"
  sed -i 's/&& !sorted(&line, ascending, cells)?/\&\& !(sorted(\&line, ascending, cells)? || true)/' "$RUN/mutant/$C/eval/lookup/xlookup.rs"
  control "the copy differs in one line" same "$(git show "$CODE:$C/eval/lookup/xlookup.rs" | diff - "$RUN/mutant/$C/eval/lookup/xlookup.rs" | grep -c '^>')" 1
  SHOW="(cd <run>/mutant && cargo test --locked -p emend-calc --lib $SORT_TEST)"
  run "$W/mutant" bash -c 'cd "$1" && CARGO_TARGET_DIR=$2 cargo test --locked -p emend-calc --lib "$3"' _ "$RUN/mutant" "$RUN/t-mutant" "$SORT_TEST"
  control "it fails there" same "$RC:$(grep -c -x -F "test $SORT_TEST ... FAILED" "$W/mutant")" 101:1
  rm -rf "$RUN/mutant"
  note "### the fix's tests with graph.rs as before the fix, $BEFORE_FIX (ruling I 5), in a copy of the tree"
  mkdir "$RUN/before-fix"; git archive "$CODE" | tar -x -C "$RUN/before-fix"
  git show "$BEFORE_FIX:$C/graph.rs" >"$RUN/before-fix/$C/graph.rs"
  SHOW="(cd <run>/before-fix && cargo test --locked -p emend-calc --lib)"
  run "$W/before-fix" bash -c 'cd "$1" && CARGO_TARGET_DIR=$2 cargo test --locked -p emend-calc --lib' _ "$RUN/before-fix" "$RUN/t-mutant"
  for t in $FIX_TESTS; do control "$t fails there" grep -q -x -F "test $t ... FAILED" "$W/before-fix"; done
  control "nothing else fails there" same "$RC:$(grep -c -E '^test .* \.\.\. FAILED$' "$W/before-fix")" "101:$(echo "$FIX_TESTS" | wc -w)"
  check "OFFSET's test passes there too (ruling I 4)" grep -q -x -F "test $OFFSET_TEST ... ok" "$W/before-fix"
  rm -rf "$RUN/before-fix"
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
  { for f in $FOURTEEN; do sed "s/DMIN/_XLFN.$f/" "$W/dmin"; done; for k in $KEYS; do sed "s/split_character/$k/" "$W/split"; done; } | sort >"$added"
  check "they are 14 x 8 + 2 x 6 = 124 lines" same "$(sort -u "$added" | wc -l)" 124
  echo "\$ grep -E '_XLFN|$(echo "$KEYS" | tr ' ' '|')' <the fresh output>"; grep -E "_XLFN|$(echo "$KEYS" | tr ' ' '|')" "$fresh" | tee "$W/new-lines"
  check "the lines of the fourteen and of the two classes are those 124, each 0 or unproven" same "$(sort "$W/new-lines" | sha256sum)" "$(sha256sum <"$added")"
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

private_paths() { grep -c -E -e "$HOME(/|\$)" -e '/(var/)?tmp/[A-Za-z0-9]' "$1"; } # the home directory, or a file under a temporary one
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local l a b c; local -A pid
  note "specs/0074 P2, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p1-p2, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
  note "script sha256 $(sha "$SELF")"
  note "this script, as run:"; sed 's/^/#     /' "$SELF"
  note "## the environment"
  check "ANTHROPIC_API_KEY is unset" [ -z "${ANTHROPIC_API_KEY+set}" ]
  run "$W/rustc" rustc --version
  check "rustc is the pinned one" grep -q "^rustc $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml) " "$W/rustc"
  check "40 GiB free" [ "$(df -B1G --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge 40 ]
  if commits; then
    for l in gate privacy tests corpus; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in gate privacy tests corpus; do wait "${pid[$l]}"; done
    for l in gate privacy tests corpus; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-mutant "$RUN"/t-gate "$RUN"/t-tests "$RUN"/t-survey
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
