#!/usr/bin/env bash
# Milestone 10 part 4 P2 (specs/0057-autofit.md, "Phases" P2, "P2: the
# brief's points", rulings B, C and E; specs/0001 "Rules for every phase";
# specs/0054 ruling F; specs/0055 ruling M). Built from part 4 P1's driver
# (the commits, the gate, the tests, clippy and doc, msrv, the survey's
# fixture, the scans) and part 3 P2's (the size figures). No corpus run
# (point 11).
#
# Usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p4-p2-verify.sh gate <head commit>
#
# Writes RUN_DIR/gate.log (RUN_DIR must not exist): the environment line;
# the five commits on P1's record commit 3ee66b2 (ruling F's fix commit,
# HEAD; its parent ruling F's doc commit; its parent the code commit; its
# parent ruling E's doc commit; its parent the doc commit of ruling D and
# the P2 points) and what each holds; the lock unchanged and emend's
# tree; the width table unchanged; the gate; the autofit tests by name and
# count on both targets and the two tools' tests; clippy and doc in three
# feature sets and clippy of the size probes; scripts/msrv.sh; the public
# API as built; the size figures (the format probe and the budget checked;
# the autofit, read and read-and-autofit probes and the feature's two costs
# printed); the survey over a fictional workbook against expected counts,
# with the key grammar check over the three names P2 adds; the text scans,
# the email scan of this script's own text, the privacy range scan and the
# null-byte scan.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input: each compares an
# exact value. No reader's stderr is discarded: each command's stderr goes
# into its output file and the log.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>,
# <run>, <phase>, <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p4-p2-verify.sh gate <head commit>"
MODE=${1:-}
CODE_ARG=${2:-}
RUN=${RUN_DIR:-}
TR=${TARGET_ROOT:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ -z "$TR" ]; then echo "$USAGE" >&2; exit 2; fi
[ "$MODE" = gate ] || { echo "$USAGE" >&2; exit 2; }
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 printf ls uniq size"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p4-p2
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
case "$TR" in "$PHASE"/*) ;; *) echo "TARGET_ROOT is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; the gate mode takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
W=$RUN/gate
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2
export CARGO_TARGET_DIR=$TR

readonly I686=i686-unknown-linux-musl
readonly BASE_SHORT=3ee66b2
# The blobs planning named: ruling D's doc commit (specs/0057 and ROADMAP)
# and ruling E's (specs/0057).
readonly SPEC_D_SHA=710fb7f2af90f6a1453638080b8e9a097463c260aec26124d0e8318a488084af
readonly ROADMAP_D_SHA=a4eaafbb01292adc5cc255fbfb1c6f37ae37e06acd67a58ebd534eb04e592782
readonly SPEC_E_SHA=73aeeee63e70c86743e9e6f86f8f252cdf764ed17ed8bab642f039e5b3e57467
readonly SPEC_F_SHA=d8b9effe90ad5a328bb771f59bb2b9f7aaf624386eb44d2c323485e3aabd561e
readonly WANT_FIX_FILES='crates/emend/src/autofit.rs crates/emend/src/autofit/format.rs tools/autofit-survey/src/main.rs '
readonly WANT_CODE_FILES='crates/emend/Cargo.toml crates/emend/src/autofit.rs crates/emend/src/autofit/format.rs crates/emend/src/lib.rs crates/emend/src/package.rs tools/autofit-survey/src/main.rs tools/size-probe/Cargo.toml tools/size-probe/src/bin/probe-emend-autofit-write-xml.rs tools/size-probe/src/bin/probe-emend-readautofit-write-xml.rs '
readonly WANT_MSRV='0 |0 |0 545|0 1376|0 |0 |0 545|0 1376|'
readonly WANT_AUTOFIT_TESTS='autofit::format::tests::a_serial_the_dates_refuse_shows_as_general autofit::format::tests::everything_else_is_estimated_as_the_wider_of_general_and_the_first_section autofit::format::tests::general_writes_at_most_eleven_characters_and_the_shortest_text autofit::format::tests::the_1904_system_moves_the_dates autofit::format::tests::the_classes_of_the_survey_rule autofit::format::tests::the_custom_codes_the_reader_follows autofit::format::tests::the_rendered_date_and_time_built_ins autofit::format::tests::the_rendered_number_built_ins autofit::format::tests::the_rounding_is_on_the_shortest_decimal_and_a_half_goes_up autofit::tests::a_bold_header_is_measured_in_the_bold_face autofit::tests::a_character_outside_the_table_counts_an_em_when_wide_and_the_mean_else autofit::tests::a_column_outside_the_grid_and_a_part_not_in_the_input_are_refused autofit::tests::a_currency_code_is_rendered_and_not_estimated autofit::tests::a_date_is_rendered_in_the_workbooks_date_system autofit::tests::a_merged_cell_and_a_wrapped_cell_are_counted_and_not_measured autofit::tests::a_number_column_in_each_rendered_format autofit::tests::a_size_falls_back_to_the_default_fonts_then_to_11 autofit::tests::a_string_column_is_fitted_to_its_longest_string autofit::tests::a_substituted_font_is_counted autofit::tests::a_text_is_its_longest_line_its_advances_summed_and_rounded_up autofit::tests::a_width_above_255_is_written_as_255 autofit::tests::a_workbook_with_no_styles_part_is_measured_as_calibri_11 autofit::tests::an_empty_column_gets_no_width_and_no_edit autofit::tests::an_estimated_format_is_counted_and_takes_the_wider_text autofit::tests::an_indent_adds_three_digit_widths_a_level autofit::tests::bold_takes_the_bold_face_and_italic_its_weights autofit::tests::booleans_and_a_formula_without_a_value autofit::tests::every_face_has_units_and_no_zero_advance autofit::tests::the_digits_of_every_face_share_one_advance autofit::tests::the_maximum_digit_width_is_7_for_calibri_11_and_arial_10 autofit::tests::the_monospace_faces_give_every_character_one_advance autofit::tests::the_names_map_to_families_ignoring_ascii_case autofit::tests::the_width_is_pixels_and_padding_over_the_digit_truncated_to_a_256th autofit::tests::the_widths_set_are_written_as_set_column_width_writes_them '
readonly WANT_AUTOFIT_COUNT=34
readonly WANT_TABLE_TOOL_TESTS=6
readonly WANT_SURVEY_TESTS=7
# The size figures checked (part 3 P2's driver): the format probe and the
# budget against probe-zip-xml's 533216 section bytes, read from the record.
readonly WANT_PROBE=989480
readonly WANT_BUDGET=456264
# The public API of point 1 and decision 3, as declared in the code commit.
readonly WANT_API='pub fn text_width(text: &str, font: &Font, default_font: &Font) -> f64 {|pub struct AutofitReport {|pub fn fitted_column_width(&mut self, part: &[u8], column: u32) -> Result<Option<f64>, Error> {|pub fn autofit_column(&mut self, part: &[u8], column: u32) -> Result<Option<f64>, Error> {|pub fn autofit_columns(&mut self, part: &[u8]) -> Result<AutofitReport, Error> {|'
# The font names the survey prints (its FONT_NAMES, ruling A 5, with the
# three P2 adds), and the classes it prints beside them.
readonly FONT_LIST='Calibri|Carlito|Arial|Helvetica|Liberation Sans|Times New Roman|Liberation Serif|Courier New|Liberation Mono|Verdana|Tahoma|Aptos|Aptos Narrow|Calibri Light|Cambria|Segoe UI|Arial Narrow|Georgia|Trebuchet MS|Century Gothic|MS Sans Serif|DejaVu Sans|Noto Sans|Open Sans|Roboto|Helvetica Neue|Times|Courier|Bitstream Vera Sans|other|none|no_style'
# The email pattern of scripts/privacy.sh.
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
# bash's warning when a command substitution drops a NUL byte, assembled
# from two parts so that this script's own text, which the log prints, does
# not hold it whole (specs/0054 ruling F 1).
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
# run <file> <command...>: print "$ <command>" (or SHOW), run it with stdout
# and stderr into <file>, print the file; sets RC.
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
SHOW=""
EMDASH=$(printf '\342\200\224')
# names <file>: the file's lines sorted, each followed by one space; a
# missing file prints "missing".
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
msrv_summary() {
  grep -E '^msrv: cargo \+' "$1" | sed -E 's/.*: exit ([0-9]+)(, tests run ([0-9]+))?$/\1 \3/' | tr '\n' '|'
}
executed_tests() {
  { grep -E '^test result: ' "$1" || true; } |
    awk '{ for (i = 1; i < NF; i++) if ($(i + 1) ~ /^(passed|failed);$/) n += $i } END { print n + 0 }'
}
autofit_ok() { { grep -E '^test autofit::[a-z0-9_:]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test ([a-z0-9_:]+) .*/\1/' | sort | tr '\n' ' '; }

header() {
  note "M10 part 4 P2 $MODE log (specs/0057-autofit.md)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for TARGET_ROOT, under <phase>; every cargo command here builds into it (CARGO_TARGET_DIR)"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p4-p2, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> TARGET_ROOT=<target-root> bash <phase>/scripts/m10p4-p2-verify.sh $MODE $CODE_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

env_check() {
  note "## the environment line (specs/0001 \"Rules for every phase\")"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$W/rustup" rustup --version
  run "$W/pinv" rustc +1.98.1 --version
  run "$W/msrvv" rustc +1.89 --version
}

# gn_ok <commit> <path>: the commit's message, its line breaks folded,
# holds "<path> sha256 <the sha256 of the path's blob at the commit>".
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}

# commits: sets TIP (HEAD, ruling F's fix commit), DOCF (ruling F's doc
# commit), CODE (the code commit), DOCE (ruling E's doc commit), DOCD
# (ruling D's), BASE (3ee66b2).
commits() {
  note "## the commits"
  TIP=$(git rev-parse --verify "$CODE_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOCF=$(git rev-parse --verify "$TIP^1")
  CODE=$(git rev-parse --verify "$DOCF^1")
  DOCE=$(git rev-parse --verify "$CODE^1")
  DOCD=$(git rev-parse --verify "$DOCE^1")
  BASE=$(git rev-parse --verify "$DOCD^1")
  run "$W/log" git log -6 --format='%H %P %s' "$TIP"
  check "the fix commit's subject" same "$(git log -1 --format=%s "$TIP")" "M10 part 4 P2: ruling F fixes (currency signs render, no styles part)"
  check "its parent is ruling F's doc commit" same "$(git log -1 --format=%s "$DOCF")" "M10 part 4 P2: commit planning docs (0057 ruling F)"
  check "whose parent is the code commit, by its subject" same "$(git log -1 --format=%s "$CODE")" "M10 part 4 P2: the autofit feature"
  check "its parent is ruling E's doc commit" same "$(git log -1 --format=%s "$DOCE")" "M10 part 4 P2: commit planning docs (0057 ruling E)"
  check "whose parent is ruling D's doc commit" same "$(git log -1 --format=%s "$DOCD")" "M10 part 4 P2: commit planning docs (0057 ruling D, P1 verification, P2 points; ROADMAP)"
  check "whose parent is P1's record commit 3ee66b2" same "$(git rev-parse --short=7 "$BASE")" "$BASE_SHORT"
  check "each of the five has one parent" same "$(for c in "$TIP" "$DOCF" "$CODE" "$DOCE" "$DOCD"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 1 1 "
  check "the fix commit is HEAD" same "$TIP" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean at the start (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0

  note "## the three doc commits, each naming its files with their sha256 (rule GN)"
  run "$W/docd-names" git diff --name-only "$BASE" "$DOCD"
  check "ruling D's doc commit names ROADMAP.md and specs/0057-autofit.md alone" same "$(names "$W/docd-names")" "ROADMAP.md specs/0057-autofit.md "
  run "$W/docd-msg" git log -1 --format=%B "$DOCD"
  check "its message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOCD" specs/0057-autofit.md
  check "its message names ROADMAP.md with its blob's sha256" gn_ok "$DOCD" ROADMAP.md
  check "the two blobs are the ones planning named" same "$(git show "$DOCD:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1) $(git show "$DOCD:ROADMAP.md" | sha256sum | cut -d' ' -f1)" "$SPEC_D_SHA $ROADMAP_D_SHA"
  run "$W/doce-names" git diff --name-only "$DOCD" "$DOCE"
  check "ruling E's doc commit names specs/0057-autofit.md alone" same "$(names "$W/doce-names")" "specs/0057-autofit.md "
  run "$W/doce-msg" git log -1 --format=%B "$DOCE"
  check "its message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOCE" specs/0057-autofit.md
  check "the blob is the one planning named" same "$(git show "$DOCE:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1)" "$SPEC_E_SHA"
  run "$W/docf-names" git diff --name-only "$CODE" "$DOCF"
  check "ruling F's doc commit names specs/0057-autofit.md alone" same "$(names "$W/docf-names")" "specs/0057-autofit.md "
  run "$W/docf-msg" git log -1 --format=%B "$DOCF"
  check "its message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOCF" specs/0057-autofit.md
  check "the blob is the one planning named" same "$(git show "$DOCF:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1)" "$SPEC_F_SHA"
  accept "the same check refuses a path the message does not name" not gn_ok "$DOCE" README.md

  note "## the code commit: its nine files"
  run "$W/code-stat" git diff --stat "$DOCE" "$CODE"
  run "$W/code-names" git diff --name-only "$DOCE" "$CODE"
  check "the code commit names the nine files alone" same "$(names "$W/code-names")" "$WANT_CODE_FILES"
  run "$W/code-msg" git log -1 --format=%B "$CODE"
  note "## the fix commit: its three files (ruling F 8)"
  run "$W/fix-stat" git diff --stat "$DOCF" "$TIP"
  run "$W/fix-names" git diff --name-only "$DOCF" "$TIP"
  check "the fix commit names the three files alone" same "$(names "$W/fix-names")" "$WANT_FIX_FILES"
  run "$W/fix-msg" git log -1 --format=%B "$TIP"
  check "no commit of the range changes a doc, spec or record but the doc commits' two files" same "$(git diff --name-only "$BASE" "$TIP" -- specs records ROADMAP.md README.md | grep -c -v -E '^(specs/0057-autofit.md|ROADMAP.md)$')" 0
  printf 'a\nb\n' >"$RUN/ctl-names"
  accept "the same reading of a planted two-line list gives exactly 'a b '" same "$(names "$RUN/ctl-names")" "a b "
  accept "the same reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing
}

deps() {
  note "## the lock, emend's tree and the feature (ruling E)"
  SHOW="git diff $BASE_SHORT <fix commit> -- Cargo.lock"
  run "$W/lock-diff" git diff "$BASE" "$TIP" -- Cargo.lock
  check "the lock is unchanged over the range (no diff line)" same "$(wc -c <"$W/lock-diff" | tr -d ' ')" 0
  run "$W/tree-emend" cargo tree --offline -p emend --features autofit -e normal,build --target all --depth 1 --prefix none
  check "emend's tree with autofit is emend, quick-xml and zip" same "$(sed -E 's/ \(.*\)$//; s/ v[0-9.]+$//' "$W/tree-emend" | sort -u | tr '\n' '|')" "emend|quick-xml|zip|"
  printf 'emend v0.1.2\nquick-xml v0.42.0\nttf-parser v0.25.1\nzip v8.6.0\n' >"$RUN/ctl-tree"
  accept "the same reading of a planted tree with a third crate differs" not same "$(sed -E 's/ \(.*\)$//; s/ v[0-9.]+$//' "$RUN/ctl-tree" | sort -u | tr '\n' '|')" "emend|quick-xml|zip|"
  SHOW="git show <fix commit>:crates/emend/Cargo.toml | grep -n -E '^autofit = '"
  run "$W/feature" bash -c 'git show "$1:crates/emend/Cargo.toml" | grep -n -E "^autofit = "' _ "$TIP"
  check "the feature autofit turns on dates and read and nothing else (ruling E)" same "$(sed -E 's/^[0-9]+://' "$W/feature")" 'autofit = ["dates", "read"]'
  SHOW="git show <fix commit>:crates/emend/Cargo.toml | grep -n -E '^default *='"
  run "$W/default" bash -c 'git show "$1:crates/emend/Cargo.toml" | grep -n -E "^default *="' _ "$TIP"
  check "the manifest has no default line, so no feature is on by default (grep exit 1, no line)" same "$RC:$(wc -c <"$W/default" | tr -d ' ')" "1:0"
  printf '[features]\ndefault = ["autofit"]\n' >"$RUN/ctl-default"
  accept "the same grep finds a planted default line" grep -q -E "^default *=" "$RUN/ctl-default"
  SHOW="git diff $BASE_SHORT <fix commit> -- crates/emend/src/autofit/table.rs"
  run "$W/table-diff" git diff "$BASE" "$TIP" -- crates/emend/src/autofit/table.rs
  check "the width table is P1's, unchanged (no diff line)" same "$(wc -c <"$W/table-diff" | tr -d ' ')" 0
}

api() {
  note "## the public API as built (point 1, decision 3)"
  SHOW="git show <fix commit>:crates/emend/src/autofit.rs | grep -E '^ *pub (fn|struct) '"
  run "$W/api" bash -c 'git show "$1:crates/emend/src/autofit.rs" | grep -E "^ *pub (fn|struct) "' _ "$TIP"
  check "the five public items, in this order: text_width, AutofitReport, the three calls" same "$(sed -E 's/^ +//' "$W/api" | tr '\n' '|')" "$WANT_API"
  SHOW="git show <fix commit>:crates/emend/src/lib.rs | grep -n -E -A1 'feature = \"autofit\"'"
  run "$W/api-lib" bash -c 'git show "$1:crates/emend/src/lib.rs" | grep -n -E -A1 "feature = \"autofit\""' _ "$TIP"
  check "lib.rs declares pub mod autofit behind the feature" same "$(sed -E 's/^[0-9]+[:-]//' "$W/api-lib" | tr '\n' '|')" '#[cfg(feature = "autofit")]|pub mod autofit;|'
  SHOW="git show <fix commit>:crates/emend/src/autofit.rs | grep -c -E '^    pub [a-z_]+: u64,$'"
  run "$W/api-report" bash -c 'git show "$1:crates/emend/src/autofit.rs" | grep -c -E "^    pub [a-z_]+: u64,$"' _ "$TIP"
  check "AutofitReport's eight counts are u64 (point 7)" same "$(cat "$W/api-report")" 8
}

gate_run() {
  note "## the gate"
  run "$W/check" scripts/check.sh
  check "scripts/check.sh exits 0" same "$RC" 0
  check "nine PASS lines, one for each step" same "$(grep -c -E "$PASS_RE" "$W/check")" 9
  check "no FAIL or SKIP line" not grep -q -E '^(FAIL|SKIP) ' "$W/check"
}

tests_run() {
  note "## the autofit tests by name and count on both targets, and the tools' tests"
  local t got
  for t in host "$I686"; do
    if [ "$t" = host ]; then
      run "$W/af-$t" cargo test --offline --locked -p emend --features autofit autofit:: -- --test-threads=1
    else
      run "$W/af-$t" cargo test --offline --locked -p emend --features autofit --target "$I686" autofit:: -- --test-threads=1
    fi
    check "autofit tests on $t exit 0" same "$RC" 0
    check "autofit tests on $t: $WANT_AUTOFIT_COUNT run" same "$(executed_tests "$W/af-$t")" "$WANT_AUTOFIT_COUNT"
    got=$(autofit_ok "$W/af-$t")
    check "the $WANT_AUTOFIT_COUNT autofit tests pass by name on $t" same "$got" "$WANT_AUTOFIT_TESTS"
  done
  printf 'test autofit::tests::a_0 ... ok\ntest autofit::format::tests::b_1 ... ok\ntest autofit::tests::c ... FAILED\n' >"$RUN/ctl-names-ok"
  accept "the name reading takes the ok lines of both modules, digits included, and not a failed one" same "$(autofit_ok "$RUN/ctl-names-ok")" "autofit::format::tests::b_1 autofit::tests::a_0 "
  run "$W/wt-tests" cargo test --offline --locked -p width-table
  check "width-table's tests: exit 0, $WANT_TABLE_TOOL_TESTS run" same "$RC $(executed_tests "$W/wt-tests")" "0 $WANT_TABLE_TOOL_TESTS"
  run "$W/sv-tests" cargo test --offline --locked -p autofit-survey
  check "autofit-survey's tests: exit 0, $WANT_SURVEY_TESTS run" same "$RC $(executed_tests "$W/sv-tests")" "0 $WANT_SURVEY_TESTS"
  printf 'test result: ok. 2 passed; 1 failed; 0 ignored\n' >"$RUN/ctl-tests"
  accept "executed_tests counts a planted result line's passed and failed (3)" same "$(executed_tests "$RUN/ctl-tests")" 3

  note "## the whole suite with every feature, threads in parallel (the fixture tests hold the temporary lock)"
  run "$W/all-parallel" cargo test --offline --locked -p emend --all-features
  check "cargo test -p emend --all-features exits 0 with the default threads" same "$RC" 0

  note "## clippy and doc in three feature sets, and clippy of the size probes"
  local set args
  for set in none autofit all; do
    case $set in none) args=(--no-default-features) ;; autofit) args=(--no-default-features --features autofit) ;; all) args=(--all-features) ;; esac
    run "$W/clippy-$set" cargo clippy --offline --locked -p emend "${args[@]}" --all-targets -- -D warnings
    check "clippy -p emend ($set) exits 0" same "$RC" 0
    run "$W/doc-$set" env RUSTDOCFLAGS='-D warnings' cargo doc --offline --locked -p emend --no-deps "${args[@]}"
    check "doc -p emend ($set) exits 0" same "$RC" 0
  done
  run "$W/clippy-probe" cargo clippy --offline --locked -p size-probe --features autofit --bins -- -D warnings
  check "clippy -p size-probe (autofit, its two new probes) exits 0" same "$RC" 0

  note "## scripts/msrv.sh"
  run "$W/msrv" scripts/msrv.sh
  check "msrv exits 0" same "$RC" 0
  note "read: $(msrv_summary "$W/msrv")"
  check "the eight commands: exit 0, tests 545 with no feature and 1374 with every feature, on both targets" same "$(msrv_summary "$W/msrv")" "$WANT_MSRV"
}

size_run() {
  note "## the size figures: the core without autofit checked; the feature's two costs printed (no value ruled for them)"
  local fs rs as ras zx
  build_size() {
    SHOW="cargo build --locked -p size-probe --bin $2 --features $3 --profile size --target $I686"
    run "$W/build-$1" cargo build --locked -p size-probe --bin "$2" --features "$3" --profile size --target "$I686"
    check "the $1 probe builds" same "$RC" 0
    SHOW="size -A <target-root>/$I686/size/$2"
    run "$W/size-$1" size -A "$TR/$I686/size/$2"
    check "size -A of the $1 build exits 0" same "$RC" 0
  }
  build_size format probe-emend-format-write-xml emend,xml
  build_size read probe-emend-read-write-xml read
  build_size autofit probe-emend-autofit-write-xml autofit
  build_size readautofit probe-emend-readautofit-write-xml autofit
  total() { awk '$1 == "Total" { print $2 }' "$W/size-$1"; }
  fs=$(total format); rs=$(total read); as=$(total autofit); ras=$(total readautofit)
  check "the four totals were read (digits)" eval 'digits "$fs" && digits "$rs" && digits "$as" && digits "$ras"'
  local sr=records/size-m8p2-2026-11-10-8065795.md
  SHOW="git show HEAD:$sr | grep -F '| \`probe-zip-xml\` | '"
  run "$W/zxline" bash -c 'git show "HEAD:$1" | grep -F "| \`probe-zip-xml\` | "' _ "$sr"
  # Part 3 P2's reader: the first line of the record's main table (seven
  # fields), its fifth field.
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$W/zxline")
  check "the size record's probe-zip-xml figure was read (digits)" digits "$zx"
  printf 'x  :\nsection   size   addr\n.text   10   0\nTotal   12345\n' >"$RUN/ctl-size"
  accept "the same reader takes exactly 12345 from a planted size output" same "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size")" 12345
  printf '| `probe-zip-xml` | 1 | 2 | 3 |\n| `probe-zip-xml` | x | 11 | 22 | 33 | 44 | 55 |\n' >"$RUN/ctl-zx"
  accept "the zip-xml reader takes the seven-field line's fifth field (33), not a shorter line's" same "$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$RUN/ctl-zx")" 33
  : >"$RUN/ctl-size0"
  check "the fixture ctl-size0 was written empty on purpose (exactly 0 bytes; specs/0054 ruling E)" same "$(wc -c <"$RUN/ctl-size0" | tr -d ' ')" 0
  accept "the same reader over an empty output reads nothing, which the digits check refuses" not digits "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size0")"
  if digits "$fs" && digits "$rs" && digits "$as" && digits "$ras" && digits "$zx"; then
    note "the format probe's sections: $fs; the budget: $fs - $zx = $((fs - zx)), $((458752 - (fs - zx))) under the ceiling 458752"
    note "the read probe's sections: $rs; the autofit probe's: $as; the read-and-autofit probe's: $ras"
    note "the cost of autofit over the core (the autofit probe less the format probe; read and dates come with it): $((as - fs)) (printed, not checked)"
    note "the cost of autofit over a build that has read (the read-and-autofit probe less the read probe): $((ras - rs)) (printed, not checked)"
    check "the format probe's sections are $WANT_PROBE" same "$fs" "$WANT_PROBE"
    check "the budget is $WANT_BUDGET" same "$((fs - zx))" "$WANT_BUDGET"
  fi
}

# key_ok <key>: a survey key is lower-case ASCII words, digits, '_', '.' and
# '+', or the one fixed key with an upper-case letter (cells.type.inlineStr,
# the cell type's own spelling), or one of the font keys followed by a name
# of FONT_LIST.
key_ok() {
  [[ "$1" =~ ^[a-z0-9_.+]+$ ]] && return 0
  [ "$1" = cells.type.inlineStr ] && return 0
  local prefix
  for prefix in font.defined. font.default. cells.font. cols.bestfit_width.cells.font.; do
    case "$1" in "$prefix"*)
      local rest=${1#"$prefix"} n
      local IFS='|'
      for n in $FONT_LIST; do [ "$rest" = "$n" ] && return 0; done
      ;;
    esac
  done
  return 1
}
# keys_bad <survey output>: the number of lines whose key fails key_ok or
# which lack a field.
keys_bad() {
  local id key n bad=0
  while IFS=$'\t' read -r id key n; do
    key_ok "$key" || bad=$((bad + 1))
    [ -n "$id" ] && [ -n "$n" ] || bad=$((bad + 1))
  done <"$1"
  echo "$bad"
}

survey() {
  note "## the survey over a fictional workbook against expected counts, its font list grown by three (gap 5); no corpus run (point 11)"
  run "$W/build-tools" cargo build --offline --locked --release -p autofit-survey
  check "the survey builds" same "$RC" 0
  mkdir -p "$RUN/fixture-corpus"
  local py='import sys, zipfile
d = sys.argv[1]
ct = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"""
styles = """<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="3"><numFmt numFmtId="164" formatCode="0.0%"/><numFmt numFmtId="165" formatCode="&quot;Planted&quot;0"/><numFmt numFmtId="166" formatCode="$#,##0"/></numFmts><fonts count="6"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Gill Sans"/></font><font><sz val="10"/></font><font><sz val="12"/><name val="TIMES"/></font><font><sz val="10"/><name val="courier"/></font><font><sz val="9"/><name val="Bitstream Vera Sans"/></font></fonts><cellStyleXfs count="1"><xf numFmtId="0" fontId="0"/></cellStyleXfs><cellXfs count="4"><xf numFmtId="0" fontId="0"/><xf numFmtId="164" fontId="1"><alignment wrapText="1"/></xf><xf numFmtId="14" fontId="2"><alignment textRotation="90" indent="2"/></xf><xf numFmtId="165" fontId="0"/></cellXfs></styleSheet>"""
sst = """<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><t>plain</t></si><si><r><t>ri</t></r><r><t>ch</t></r></si></sst>"""
sheet = """<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="1" max="2" width="12" bestFit="1" customWidth="1"/></cols><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s" s="1"><v>1</v></c><c r="C1" s="2"><v>45000</v></c></row><row r="2"><c r="A2" s="1"><v>0.5</v></c><c r="B2"><f>A2*2</f></c><c r="D2" s="3"><v>1</v></c></row></sheetData><mergeCells count="1"><mergeCell ref="A2:B2"/></mergeCells></worksheet>"""
with zipfile.ZipFile(d + "/000000000001.xlsx", "w") as z:
    z.writestr("[Content_Types].xml", ct)
    z.writestr("xl/styles.xml", styles)
    z.writestr("xl/sharedStrings.xml", sst)
    z.writestr("xl/worksheets/sheet1.xml", sheet)
'
  SHOW="python3 -I -B -c '<writes the fictional workbook 000000000001.xlsx>' <run>/fixture-corpus"
  run "$W/fixture-err" python3 -I -B -c "$py" "$RUN/fixture-corpus"
  check "the fictional workbook was written" eval '[ "$RC" = 0 ] && [ -s "$RUN/fixture-corpus/000000000001.xlsx" ]'
  SHOW="<target-root>/release/autofit-survey <run>/fixture-corpus > <run>/fixture-survey.tsv"
  run "$W/fixture-survey-err" bash -c '"$1" "$2" >"$3"' _ "$TR/release/autofit-survey" "$RUN/fixture-corpus" "$RUN/fixture-survey.tsv"
  check "the survey exits 0 over it with no output on stderr" same "$RC:$(wc -c <"$W/fixture-survey-err" | tr -d ' ')" "0:0"
  run "$W/fixture-totals" bash -c 'grep -v -E "^000000000001	" "$1" | grep -v -E "	0$"' _ "$RUN/fixture-survey.tsv"
  # The expected totals of the fictional workbook, each its own line: P1's,
  # with the three fonts P2's names add to the styles part (no cell uses
  # them, so only the font.defined counts change), and the currency code
  # $#,##0 defined, fixed under ruling F 2 (no cell uses it).
  printf '%s\n' \
    'total	cells.font.Calibri	2' 'total	cells.font.bold	2' 'total	cells.font.none	1' 'total	cells.font.other	2' \
    'total	cells.formula	1' 'total	cells.formula.no_cache	1' 'total	cells.indented	1' 'total	cells.merged_across	1' \
    'total	cells.number.fmt.builtin.14	1' 'total	cells.number.fmt.custom.fixed	1' 'total	cells.number.fmt.custom.fixed.flags.literal	1' \
    'total	cells.number.fmt.custom.percent	1' 'total	cells.number.fmt.custom.percent.flags.none	1' 'total	cells.rotated	1' \
    'total	cells.string.rich	1' 'total	cells.type.n	3' 'total	cells.type.s	2' 'total	cells.value	5' 'total	cells.wrapped	2' \
    'total	chars.in_table	9' 'total	cols.bestfit_width	1' 'total	cols.bestfit_width.cells.font.Calibri	1' \
    'total	cols.bestfit_width.cells.font.other	2' 'total	cols.bestfit_width.columns	2' 'total	cols.bestfit_width.columns_with_cells	2' \
    'total	cols.bestfit_width.custom_width	1' 'total	cols.elements	1' 'total	cols.with_width	1' 'total	font.default.Calibri	1' \
    'total	font.default.size.11	1' 'total	font.defined.Calibri	1' 'total	font.defined.none	1' 'total	font.defined.other	1' \
    'total	font.defined.Times	1' 'total	font.defined.Courier	1' 'total	font.defined.Bitstream Vera Sans	1' \
    'total	font.defined.other_distinct	1' 'total	merges	1' 'total	merges.across_columns	1' 'total	numfmt.custom.class.fixed	2' \
    'total	numfmt.custom.class.fixed.flags.none	1' \
    'total	numfmt.custom.class.fixed.flags.literal	1' 'total	numfmt.custom.class.percent	1' 'total	numfmt.custom.class.percent.flags.none	1' \
    'total	numfmt.custom.defined	3' 'total	numfmt.custom.flag.literal	1' 'total	sheets	1' 'total	sst.items	2' 'total	sst.rich	1' \
    'total	workbook.no_shared_strings	0' 'total	workbook.read	1' 'summary	workbooks	1' 'summary	other_files	0' 'summary	all_read	yes' \
    | grep -v -E '	0$' >"$RUN/fixture-expected.txt"
  note "expected: the $(wc -l <"$RUN/fixture-expected.txt" | tr -d ' ') non-zero total and summary lines of the fictional workbook, written in this script"
  check "the survey's non-zero totals and summary are exactly the expected lines" same "$(names "$W/fixture-totals")" "$(names "$RUN/fixture-expected.txt")"
  check "no key fails the key grammar in its output" same "$(keys_bad "$RUN/fixture-survey.tsv")" 0
  check "its output holds neither the font name outside the list nor the format code's literal" not grep -q -E 'Gill|Planted' "$RUN/fixture-survey.tsv"
  # Controls: each plants a survey output with one rule broken.
  sed -e 's/^total	font.defined.other	1$/total	font.defined.Gill Sans	1/' "$W/fixture-totals" >"$RUN/ctl-rule-name"
  accept "a planted output printing a name outside the list fails the key grammar (1 line)" same "$(keys_bad "$RUN/ctl-rule-name")" 1
  accept "the same planted output fails the expected-lines comparison" not same "$(names "$RUN/ctl-rule-name")" "$(names "$RUN/fixture-expected.txt")"
  sed -e 's/^total	numfmt.custom.class.fixed	2$/total	numfmt.custom.class.fixed	1/' -e '/^total	numfmt.custom.class.fixed.flags.none	1$/d' "$W/fixture-totals" >"$RUN/ctl-rule-currency"
  printf 'total\tnumfmt.custom.class.other\t1\n' >>"$RUN/ctl-rule-currency"
  accept "a planted output classing the currency code as other (the rule before ruling F) fails the expected-lines comparison" not same "$(names "$RUN/ctl-rule-currency")" "$(names "$RUN/fixture-expected.txt")"
  sed -e '/^total	font.defined.Times	1$/d' "$W/fixture-totals" >"$RUN/ctl-rule-times"
  accept "a planted output that counts the Times font as other, not by name, fails the expected-lines comparison" not same "$(names "$RUN/ctl-rule-times")" "$(names "$RUN/fixture-expected.txt")"
  printf 'total\tcells.font.Times\t1\ntotal\tfont.defined.Courier\t1\ntotal\tfont.default.Bitstream Vera Sans\t1\n' >"$RUN/ctl-rule-good"
  accept "the key grammar passes the three names P2 adds (0 lines)" same "$(keys_bad "$RUN/ctl-rule-good")" 0
  printf 'total\tcells.font.TIMES\t1\ntotal\tcells.font.Courier Std\t1\n' >"$RUN/ctl-rule-case"
  accept "the key grammar refuses a name not spelled as listed (2 lines)" same "$(keys_bad "$RUN/ctl-rule-case")" 2
}

scans() {
  note "## the text scans: the five commits' messages and the files of the range (CLAUDE.md; specs/0001 Scans)"
  local c f
  for c in "$DOCD" "$DOCE" "$CODE" "$DOCF" "$TIP"; do
    git log -1 --format=%B "$c" >"$W/msg-$(git rev-parse --short=7 "$c")"
  done
  local list=("$W"/msg-*)
  git diff --name-only "$BASE" "$TIP" >"$W/changed"
  while IFS= read -r f; do list+=("$REPO/$f"); done <"$W/changed"
  note "the scanned files: the five messages and the $(wc -l <"$W/changed" | tr -d ' ') files of the range"
  local na=0 em=0 rc
  for f in "${list[@]}"; do
    grep -q -P '[^\x00-\x7F]' "$f"; rc=$?
    [ "$rc" -le 1 ] || { bad "the non-ASCII grep over $(basename "$f") ran"; continue; }
    [ "$rc" -eq 1 ] || { na=$((na + 1)); note "non-ASCII in $(basename "$f")"; }
    grep -q -F "$EMDASH" "$f"; rc=$?
    [ "$rc" -le 1 ] || { bad "the U+2014 grep over $(basename "$f") ran"; continue; }
    [ "$rc" -eq 1 ] || { em=$((em + 1)); note "U+2014 in $(basename "$f")"; }
  done
  check "no non-ASCII byte in any scanned file" same "$na" 0
  check "no U+2014 in any scanned file" same "$em" 0
  printf 'a\342\200\224b\n' >"$RUN/ctl-dash"
  accept "the U+2014 grep finds the planted one" grep -q -F "$EMDASH" "$RUN/ctl-dash"
  accept "the non-ASCII grep finds the same planted byte" grep -q -P '[^\x00-\x7F]' "$RUN/ctl-dash"
  printf 'plain\n' >"$RUN/ctl-plain"
  accept "the non-ASCII grep finds nothing in a planted ASCII file" not grep -q -P '[^\x00-\x7F]' "$RUN/ctl-plain"
  check "no message carries a Claude-Session line" not grep -q -F 'Claude-Session' "$W"/msg-*

  note "## the email pattern of scripts/privacy.sh over this script's text"
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p4-p2-verify.sh"
  run "$W/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "the script's text holds no address (grep exit 1, no line)" same "$RC:$(wc -c <"$W/email-self" | tr -d ' ')" "1:0"
  printf 'write to someone%sexample.org\n' '@' >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"

  note "## the privacy range scan"
  SHOW="scripts/privacy.sh --range $BASE_SHORT..HEAD"
  run "$W/privacy" scripts/privacy.sh --range "$BASE..HEAD"
  check "privacy exits 0" same "$RC" 0
  check "privacy: 5 commits, 0 findings" grep -q -E '^privacy: 5 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"

  note "## the work tree at the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD is still the fix commit" same "$(git rev-parse HEAD)" "$TIP"
}

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p4p2)" emend-no-such-tool-m10p4p2 && not tools_missing emend-no-such-tool-m10p4p2 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

null_scan() {
  note "## the null-byte warning (specs/0054 ruling F 1)"
  local n
  n=$(grep -c -F "$NULWARN" "$RUN"/gate/* 2>/dev/null | awk -F: '{ s += $NF } END { print s + 0 }')
  check "no output file of this run holds bash's null-byte warning" same "$n" 0
}

main() {
  header
  env_check
  commits || return 1
  deps
  api
  gate_run
  tests_run
  size_run
  survey
  scans
  guard_controls
  null_scan
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
