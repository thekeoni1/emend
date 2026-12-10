#!/usr/bin/env bash
# Milestone 10 part 4 P3 (specs/0057-autofit.md, "Planning verification
# of P2", "P3: the brief's points"; specs/0001 "Rules for every phase";
# specs/0054 ruling F; specs/0055 ruling M). Built from part 4 P2's driver
# (the commits, the gate, the tests, clippy and doc, msrv, the size figures,
# the survey's grammar, the scans), part 4 P1's (the survey over the corpus)
# and part 3 P3's (the open check with the pinned LibreOffice image).
#
# Usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p4-p3-verify.sh gate <head commit> <corpus>
#
# Writes RUN_DIR/gate.log (RUN_DIR must not exist): the environment line;
# the eight commits on P2's record commit 4524dee (the size record and the
# documents' correction of ruling I 2, HEAD; its parent ruling I's doc
# commit; its parent the commit of rulings H 3 and H 4; its parent the
# commit of ruling H 2; its parent ruling H's
# doc commit; its parent the code commit; its parent the commit of the
# three tests; its parent the doc commit) and what each holds; the lock, emend's tree, the feature and ref-survey's
# features; the gate; the autofit tests by name and count on both targets
# and the tools' tests; the whole suite; clippy and doc; scripts/msrv.sh;
# the size figures (the format probe, the budget and the feature's two
# costs checked against the figures the documents cite); the corpus
# comparison of the bestFit columns, with what set each fitted width
# (point 2, ruling H 3); the corpus fit with its refusals by call, its
# cells checked against the survey's value cells (point 3, ruling H 2); the outputs on part 2's sample, the fidelity
# harness and the <cols>-alone check over each, and LibreOffice opening
# each (point 4); the controls of the three modes and of the check over
# fictional workbooks; the survey over the corpus again (point 5); the
# documents' figures against the run's (point 6); the text scans, the email
# scan of this script's own text, the privacy range scan and the null-byte
# scan. Of the corpus the log prints workbook ids, keys and counts alone
# (point 7).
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

USAGE="usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p4-p3-verify.sh gate <head commit> <corpus>"
MODE=${1:-}
CODE_ARG=${2:-}
CORPUS_ARG=${3:-}
RUN=${RUN_DIR:-}
TR=${TARGET_ROOT:-}
if [ "$#" -ne 3 ] || [ -z "$RUN" ] || [ -z "$TR" ]; then echo "$USAGE" >&2; exit 2; fi
[ "$MODE" = gate ] || { echo "$USAGE" >&2; exit 2; }
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 printf ls uniq size comm podman timeout dirname"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p4-p3
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
case "$TR" in "$PHASE"/*) ;; *) echo "TARGET_ROOT is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; the gate mode takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
W=$RUN/gate
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
CORPUS=$(readlink -f "$CORPUS_ARG")
[ -d "$CORPUS" ] || { echo "the corpus directory does not exist" >&2; exit 2; }
cd "$REPO" || exit 2
export CARGO_TARGET_DIR=$TR

readonly I686=i686-unknown-linux-musl
readonly BASE_SHORT=4524dee
# The blobs planning named for the doc commit.
readonly SPEC_SHA=631c9652e6625229379dbcf825368edc2b345efb232768c5aafb0e1ac6d5705c
readonly SPEC_I_SHA=7bd11da8fde6454cb69c9c18a704b6a219695be250957438e10d2a619052e41a
readonly WANT_SIZE_FILES='README.md crates/emend/src/autofit.rs records/size-m10p4-2026-12-10-aefd5db.md '
readonly SPEC_H_SHA=6db2c4ead4179dea1be408113c8522db8a1c1e9da101d8631813533aa86c9380
readonly WANT_EMPTY_FILES='crates/emend/src/autofit.rs '
readonly WANT_DETAIL_FILES='README.md crates/emend/src/autofit.rs tools/ref-survey/src/autofit.rs '
readonly ROADMAP_SHA=9f8d1092a14fc5c5c3328b77a6df547e09833a29bf4da2f55ee7a3569eb8f8d4
readonly WANT_TESTS_FILES='crates/emend/src/autofit.rs '
readonly WANT_CODE_FILES='README.md crates/emend/src/autofit.rs tools/ref-survey/Cargo.toml tools/ref-survey/src/autofit.rs tools/ref-survey/src/main.rs '
readonly WANT_MSRV='0 |0 |0 545|0 1379|0 |0 |0 545|0 1379|'
readonly WANT_AUTOFIT_TESTS='autofit::format::tests::a_serial_the_dates_refuse_shows_as_general autofit::format::tests::everything_else_is_estimated_as_the_wider_of_general_and_the_first_section autofit::format::tests::general_writes_at_most_eleven_characters_and_the_shortest_text autofit::format::tests::the_1904_system_moves_the_dates autofit::format::tests::the_classes_of_the_survey_rule autofit::format::tests::the_custom_codes_the_reader_follows autofit::format::tests::the_rendered_date_and_time_built_ins autofit::format::tests::the_rendered_number_built_ins autofit::format::tests::the_rounding_is_on_the_shortest_decimal_and_a_half_goes_up autofit::tests::a_bold_header_is_measured_in_the_bold_face autofit::tests::a_cell_whose_value_is_empty_is_passed_over_and_not_counted autofit::tests::a_character_outside_the_table_counts_an_em_when_wide_and_the_mean_else autofit::tests::a_column_outside_the_grid_and_a_part_not_in_the_input_are_refused autofit::tests::a_currency_code_is_rendered_and_not_estimated autofit::tests::a_date_is_rendered_in_the_workbooks_date_system autofit::tests::a_malformed_worksheet_is_refused_by_the_read_that_finds_it autofit::tests::a_merged_cell_and_a_wrapped_cell_are_counted_and_not_measured autofit::tests::a_number_column_in_each_rendered_format autofit::tests::a_size_falls_back_to_the_default_fonts_then_to_11 autofit::tests::a_string_column_is_fitted_to_its_longest_string autofit::tests::a_substituted_font_is_counted autofit::tests::a_text_is_its_longest_line_its_advances_summed_and_rounded_up autofit::tests::a_width_above_255_is_written_as_255 autofit::tests::a_workbook_with_no_styles_part_is_measured_as_calibri_11 autofit::tests::an_empty_column_gets_no_width_and_no_edit autofit::tests::an_estimated_format_is_counted_and_takes_the_wider_text autofit::tests::an_indent_adds_three_digit_widths_a_level autofit::tests::autofit_column_is_refused_under_the_one_edit_rule_as_set_column_width_is autofit::tests::bold_takes_the_bold_face_and_italic_its_weights autofit::tests::booleans_and_a_formula_without_a_value autofit::tests::every_face_has_units_and_no_zero_advance autofit::tests::the_digits_of_every_face_share_one_advance autofit::tests::the_maximum_digit_width_is_7_for_calibri_11_and_arial_10 autofit::tests::the_monospace_faces_give_every_character_one_advance autofit::tests::the_names_map_to_families_ignoring_ascii_case autofit::tests::the_width_is_pixels_and_padding_over_the_digit_truncated_to_a_256th autofit::tests::the_widths_set_are_written_as_set_column_width_writes_them '
readonly WANT_AUTOFIT_COUNT=37
readonly WANT_REF_SURVEY_TESTS=30
readonly WANT_SURVEY_TESTS=7
readonly WANT_PROBE=989480
readonly WANT_BUDGET=456264
# The feature's two costs as the size record of ruling I 2 measured them at
# aefd5db and the documents cite them (records/size-m10p4-2026-12-10-aefd5db.md).
readonly WANT_COST_CORE=103276
readonly WANT_COST_READ=53220
readonly WANT_WORKBOOKS=39
readonly WANT_MEMBERS=37
readonly LO_IMAGE_PIN=localhost/emend-lo:25.2.3-2-deb13u6
# The font names the survey prints (its FONT_NAMES with P2's three), and the
# classes it prints beside them.
readonly FONT_LIST='Calibri|Carlito|Arial|Helvetica|Liberation Sans|Times New Roman|Liberation Serif|Courier New|Liberation Mono|Verdana|Tahoma|Aptos|Aptos Narrow|Calibri Light|Cambria|Segoe UI|Arial Narrow|Georgia|Trebuchet MS|Century Gothic|MS Sans Serif|DejaVu Sans|Noto Sans|Open Sans|Roboto|Helvetica Neue|Times|Courier|Bitstream Vera Sans|other|none|no_style'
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

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p4p3)" emend-no-such-tool-m10p4p3 && not tools_missing emend-no-such-tool-m10p4p3 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

null_scan() {
  note "## the null-byte warning (specs/0054 ruling F 1)"
  local n
  n=$(grep -c -F "$NULWARN" "$RUN"/gate/* 2>/dev/null | awk -F: '{ s += $NF } END { print s + 0 }')
  check "no output file of this run holds bash's null-byte warning" same "$n" 0
}

header() {
  note "M10 part 4 P3 $MODE log (specs/0057-autofit.md)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for TARGET_ROOT, under <phase>; every cargo command here builds into it (CARGO_TARGET_DIR)"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p4-p3, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory given as the third argument; of it the log prints workbook ids, keys and counts alone"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> TARGET_ROOT=<target-root> bash <phase>/scripts/m10p4-p3-verify.sh $MODE $CODE_ARG <corpus>"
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
  run "$W/podman" podman --version
}

# gn_ok <commit> <path>: the commit's message, its line breaks folded,
# holds "<path> sha256 <the sha256 of the path's blob at the commit>".
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}

# commits: sets TOP (HEAD, ruling H 3 and 4), EMPTY (ruling H 2), DOCH
# (ruling H's doc commit), TIP (the code commit), TESTS (the three tests),
# DOC (the doc commit), BASE (4524dee).
commits() {
  note "## the commits"
  HEADC=$(git rev-parse --verify "$CODE_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOCI=$(git rev-parse --verify "$HEADC^1")
  TOP=$(git rev-parse --verify "$DOCI^1")
  EMPTY=$(git rev-parse --verify "$TOP^1")
  DOCH=$(git rev-parse --verify "$EMPTY^1")
  TIP=$(git rev-parse --verify "$DOCH^1")
  TESTS=$(git rev-parse --verify "$TIP^1")
  DOC=$(git rev-parse --verify "$TESTS^1")
  BASE=$(git rev-parse --verify "$DOC^1")
  run "$W/log" git log -9 --format='%H %P %s' "$HEADC"
  check "HEAD's subject (ruling I 2)" same "$(git log -1 --format=%s "$HEADC")" "M10 part 4 P3: size record at aefd5db; the documents cite it (ruling I 2)"
  check "its parent is ruling I's doc commit" same "$(git log -1 --format=%s "$DOCI")" "M10 part 4 P3: commit planning docs (0057 ruling I)"
  check "whose parent is the commit of rulings H 3 and H 4" same "$(git log -1 --format=%s "$TOP")" "M10 part 4 P3: what set each compared width; the comparison as it is"
  check "its parent is the commit of ruling H 2" same "$(git log -1 --format=%s "$EMPTY")" "M10 part 4 P3: a cell whose value is empty is passed over (ruling H 2)"
  check "whose parent is ruling H's doc commit" same "$(git log -1 --format=%s "$DOCH")" "M10 part 4 P3: commit planning docs (0057 ruling H)"
  check "whose parent is the code commit, by its subject" same "$(git log -1 --format=%s "$TIP")" "M10 part 4 P3: the corpus comparison tool and the documents"
  check "its parent is the commit of the three tests" same "$(git log -1 --format=%s "$TESTS")" "M10 part 4 P3: the three tests of P2's verification"
  check "whose parent is the doc commit" same "$(git log -1 --format=%s "$DOC")" "M10 part 4 P3: commit planning docs (0057 ruling G, P2 verification, P3 points; ROADMAP)"
  check "whose parent is P2's record commit 4524dee" same "$(git rev-parse --short=7 "$BASE")" "$BASE_SHORT"
  check "each of the eight has one parent" same "$(for c in "$HEADC" "$DOCI" "$TOP" "$EMPTY" "$DOCH" "$TIP" "$TESTS" "$DOC"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 1 1 1 1 1 "
  check "the commit of ruling I 2 is HEAD" same "$HEADC" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean at the start (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0

  note "## the doc commit, naming its files with their sha256 (rule GN)"
  run "$W/doc-names" git diff --name-only "$BASE" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0057-autofit.md alone" same "$(names "$W/doc-names")" "ROADMAP.md specs/0057-autofit.md "
  run "$W/doc-msg" git log -1 --format=%B "$DOC"
  check "its message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOC" specs/0057-autofit.md
  check "its message names ROADMAP.md with its blob's sha256" gn_ok "$DOC" ROADMAP.md
  check "the two blobs are the ones planning named" same "$(git show "$DOC:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1) $(git show "$DOC:ROADMAP.md" | sha256sum | cut -d' ' -f1)" "$SPEC_SHA $ROADMAP_SHA"
  accept "the same check refuses a path the message does not name" not gn_ok "$DOC" README.md
  run "$W/doch-names" git diff --name-only "$TIP" "$DOCH"
  check "ruling H's doc commit names specs/0057-autofit.md alone" same "$(names "$W/doch-names")" "specs/0057-autofit.md "
  run "$W/doch-msg" git log -1 --format=%B "$DOCH"
  check "its message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOCH" specs/0057-autofit.md
  check "the blob is the one planning named" same "$(git show "$DOCH:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1)" "$SPEC_H_SHA"

  note "## the commit of the three tests (point 1)"
  run "$W/tests-stat" git diff --stat "$DOC" "$TESTS"
  run "$W/tests-names" git diff --name-only "$DOC" "$TESTS"
  check "it names crates/emend/src/autofit.rs alone" same "$(names "$W/tests-names")" "$WANT_TESTS_FILES"
  run "$W/tests-msg" git log -1 --format=%B "$TESTS"
  note "## the code commit: the tool and the documents (points 2 to 4 and 6)"
  run "$W/code-stat" git diff --stat "$TESTS" "$TIP"
  run "$W/code-names" git diff --name-only "$TESTS" "$TIP"
  check "the code commit names the five files alone" same "$(names "$W/code-names")" "$WANT_CODE_FILES"
  run "$W/code-msg" git log -1 --format=%B "$TIP"
  SHOW="git diff <tests commit> <code commit> -- crates/emend/src/autofit.rs | grep -E '^[-+]' | grep -v -E '^(\+\+\+|---) ' | grep -c -v -E '^[-+] *//!'"
  run "$W/code-docs-only" bash -c 'git diff "$1" "$2" -- crates/emend/src/autofit.rs | grep -E "^[-+]" | grep -v -E "^(\+\+\+|---) " | grep -c -v -E "^[-+] *//!"' _ "$TESTS" "$TIP"
  check "the code commit changes the autofit module's documentation lines alone (0 other changed lines)" same "$(cat "$W/code-docs-only")" 0
  note "## the commit of ruling H 2: an empty value passed over"
  run "$W/empty-stat" git diff --stat "$DOCH" "$EMPTY"
  run "$W/empty-names" git diff --name-only "$DOCH" "$EMPTY"
  check "it names crates/emend/src/autofit.rs alone" same "$(names "$W/empty-names")" "$WANT_EMPTY_FILES"
  run "$W/empty-msg" git log -1 --format=%B "$EMPTY"
  SHOW="git diff <ruling H doc commit> <ruling H 2 commit> -- crates/emend/src/autofit.rs"
  run "$W/empty-diff" git diff "$DOCH" "$EMPTY" -- crates/emend/src/autofit.rs
  check "its one code line outside the tests passes over an empty value" grep -q -F '+    let value = cell.value.as_deref().filter(|value| !value.is_empty())?;' "$W/empty-diff"
  note "## the commit of rulings H 3 and H 4: the detail and the documents"
  run "$W/detail-stat" git diff --stat "$EMPTY" "$TOP"
  run "$W/detail-names" git diff --name-only "$EMPTY" "$TOP"
  check "it names the three files alone" same "$(names "$W/detail-names")" "$WANT_DETAIL_FILES"
  run "$W/detail-msg" git log -1 --format=%B "$TOP"
  SHOW="git diff <ruling H 2 commit> <HEAD> -- crates/emend/src/autofit.rs | grep -E '^[-+]' | grep -v -E '^(\+\+\+|---) ' | grep -c -v -E '^[-+] *//!'"
  run "$W/detail-docs-only" bash -c 'git diff "$1" "$2" -- crates/emend/src/autofit.rs | grep -E "^[-+]" | grep -v -E "^(\+\+\+|---) " | grep -c -v -E "^[-+] *//!"' _ "$EMPTY" "$TOP"
  check "it changes the autofit module's documentation lines alone (0 other changed lines)" same "$(cat "$W/detail-docs-only")" 0
  note "## ruling I's doc commit and the commit of ruling I 2"
  run "$W/doci-names" git diff --name-only "$TOP" "$DOCI"
  check "ruling I's doc commit names specs/0057-autofit.md alone" same "$(names "$W/doci-names")" "specs/0057-autofit.md "
  run "$W/doci-msg" git log -1 --format=%B "$DOCI"
  check "its message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOCI" specs/0057-autofit.md
  check "the blob is the one planning named" same "$(git show "$DOCI:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1)" "$SPEC_I_SHA"
  run "$W/size-stat" git diff --stat "$DOCI" "$HEADC"
  run "$W/size-names" git diff --name-only "$DOCI" "$HEADC"
  check "the commit of ruling I 2 names the three files alone" same "$(names "$W/size-names")" "$WANT_SIZE_FILES"
  run "$W/size-msg" git log -1 --format=%B "$HEADC"
  SHOW="git diff <ruling I doc commit> <HEAD> -- crates/emend/src/autofit.rs | grep -E '^[-+]' | grep -v -E '^(\+\+\+|---) ' | grep -c -v -E '^[-+] *//!'"
  run "$W/size-docs-only" bash -c 'git diff "$1" "$2" -- crates/emend/src/autofit.rs | grep -E "^[-+]" | grep -v -E "^(\+\+\+|---) " | grep -c -v -E "^[-+] *//!"' _ "$DOCI" "$HEADC"
  check "it changes the autofit module's documentation lines alone (0 other changed lines)" same "$(cat "$W/size-docs-only")" 0
  check "no commit of the range changes a spec or record but the doc commits' files and the size record of ruling I 2" same "$(git diff --name-only "$BASE" "$HEADC" -- specs records ROADMAP.md | grep -c -v -E '^(specs/0057-autofit.md|ROADMAP.md|records/size-m10p4-2026-12-10-aefd5db.md)$')" 0
  printf 'a\nb\n' >"$RUN/ctl-names"
  accept "the same reading of a planted two-line list gives exactly 'a b '" same "$(names "$RUN/ctl-names")" "a b "
  accept "the same reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing
}

deps() {
  note "## the lock, emend's tree, the feature and ref-survey's features"
  SHOW="git diff $BASE_SHORT <HEAD> -- Cargo.lock"
  run "$W/lock-diff" git diff "$BASE" "$HEADC" -- Cargo.lock
  check "the lock is unchanged over the range (no diff line)" same "$(wc -c <"$W/lock-diff" | tr -d ' ')" 0
  run "$W/tree-emend" cargo tree --offline -p emend --features autofit -e normal,build --target all --depth 1 --prefix none
  check "emend's tree with autofit is emend, quick-xml and zip" same "$(sed -E 's/ \(.*\)$//; s/ v[0-9.]+$//' "$W/tree-emend" | sort -u | tr '\n' '|')" "emend|quick-xml|zip|"
  printf 'emend v0.1.2\nquick-xml v0.42.0\nttf-parser v0.25.1\nzip v8.6.0\n' >"$RUN/ctl-tree"
  accept "the same reading of a planted tree with a third crate differs" not same "$(sed -E 's/ \(.*\)$//; s/ v[0-9.]+$//' "$RUN/ctl-tree" | sort -u | tr '\n' '|')" "emend|quick-xml|zip|"
  SHOW="git diff $BASE_SHORT <HEAD> -- crates/emend/Cargo.toml crates/emend/src/autofit/"
  run "$W/emend-diff" git diff "$BASE" "$HEADC" -- crates/emend/Cargo.toml crates/emend/src/autofit/
  check "the crate's manifest, the format reader and the width table are P2's, unchanged (no diff line)" same "$(wc -c <"$W/emend-diff" | tr -d ' ')" 0
  SHOW="git show <HEAD>:tools/ref-survey/Cargo.toml | grep -n -E '^emend = '"
  run "$W/rs-features" bash -c 'git show "$1:tools/ref-survey/Cargo.toml" | grep -n -E "^emend = "' _ "$HEADC"
  check "ref-survey links emend with refs, rowcol and autofit" same "$(sed -E 's/^[0-9]+://' "$W/rs-features")" 'emend = { path = "../../crates/emend", features = ["refs", "rowcol", "autofit"] }'
}

gate_run() {
  note "## the gate"
  run "$W/check" scripts/check.sh
  check "scripts/check.sh exits 0" same "$RC" 0
  check "nine PASS lines, one for each step" same "$(grep -c -E "$PASS_RE" "$W/check")" 9
  check "no FAIL or SKIP line" not grep -q -E '^(FAIL|SKIP) ' "$W/check"
}

tests_run() {
  note "## the autofit tests by name and count on both targets (with rowcol and refs, for the one-edit test), and the tools' tests"
  local t got
  for t in host "$I686"; do
    if [ "$t" = host ]; then
      run "$W/af-$t" cargo test --offline --locked -p emend --features autofit,rowcol,refs autofit:: -- --test-threads=1
    else
      run "$W/af-$t" cargo test --offline --locked -p emend --features autofit,rowcol,refs --target "$I686" autofit:: -- --test-threads=1
    fi
    check "autofit tests on $t exit 0" same "$RC" 0
    check "autofit tests on $t: $WANT_AUTOFIT_COUNT run" same "$(executed_tests "$W/af-$t")" "$WANT_AUTOFIT_COUNT"
    got=$(autofit_ok "$W/af-$t")
    check "the $WANT_AUTOFIT_COUNT autofit tests pass by name on $t" same "$got" "$WANT_AUTOFIT_TESTS"
  done
  check "the names include the three tests of point 1 and the test of ruling H 2" eval 'case "$WANT_AUTOFIT_TESTS" in *autofit::tests::a_cell_whose_value_is_empty_is_passed_over_and_not_counted*autofit::tests::a_malformed_worksheet_is_refused_by_the_read_that_finds_it*autofit::tests::autofit_column_is_refused_under_the_one_edit_rule_as_set_column_width_is*autofit::tests::the_maximum_digit_width_is_7_for_calibri_11_and_arial_10*) true ;; *) false ;; esac'
  printf 'test autofit::tests::a_0 ... ok\ntest autofit::format::tests::b_1 ... ok\ntest autofit::tests::c ... FAILED\n' >"$RUN/ctl-names-ok"
  accept "the name reading takes the ok lines of both modules, digits included, and not a failed one" same "$(autofit_ok "$RUN/ctl-names-ok")" "autofit::format::tests::b_1 autofit::tests::a_0 "
  run "$W/rs-tests" cargo test --offline --locked -p ref-survey
  check "ref-survey's tests: exit 0, $WANT_REF_SURVEY_TESTS run" same "$RC $(executed_tests "$W/rs-tests")" "0 $WANT_REF_SURVEY_TESTS"
  check "the five tests of its autofit module pass" same "$(grep -c -E '^test autofit::tests::[a-z0-9_]+ \.\.\. ok$' "$W/rs-tests")" 5
  run "$W/sv-tests" cargo test --offline --locked -p autofit-survey
  check "autofit-survey's tests: exit 0, $WANT_SURVEY_TESTS run" same "$RC $(executed_tests "$W/sv-tests")" "0 $WANT_SURVEY_TESTS"
  printf 'test result: ok. 2 passed; 1 failed; 0 ignored\n' >"$RUN/ctl-tests"
  accept "executed_tests counts a planted result line's passed and failed (3)" same "$(executed_tests "$RUN/ctl-tests")" 3

  note "## the whole suite with every feature, threads in parallel"
  run "$W/all-parallel" cargo test --offline --locked -p emend --all-features
  check "cargo test -p emend --all-features exits 0 with the default threads" same "$RC" 0

  note "## clippy and doc in three feature sets, and clippy of ref-survey"
  local set args
  for set in none autofit all; do
    case $set in none) args=(--no-default-features) ;; autofit) args=(--no-default-features --features autofit) ;; all) args=(--all-features) ;; esac
    run "$W/clippy-$set" cargo clippy --offline --locked -p emend "${args[@]}" --all-targets -- -D warnings
    check "clippy -p emend ($set) exits 0" same "$RC" 0
    run "$W/doc-$set" env RUSTDOCFLAGS='-D warnings' cargo doc --offline --locked -p emend --no-deps "${args[@]}"
    check "doc -p emend ($set) exits 0" same "$RC" 0
  done
  run "$W/clippy-rs" cargo clippy --offline --locked -p ref-survey --all-targets -- -D warnings
  check "clippy -p ref-survey exits 0" same "$RC" 0

  note "## scripts/msrv.sh"
  run "$W/msrv" scripts/msrv.sh
  check "msrv exits 0" same "$RC" 0
  note "read: $(msrv_summary "$W/msrv")"
  check "the eight commands: exit 0, tests 545 with no feature and 1379 with every feature, on both targets" same "$(msrv_summary "$W/msrv")" "$WANT_MSRV"
}

size_run() {
  note "## the size figures: the core and the feature's two costs, checked against the figures the documents cite"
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
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$W/zxline")
  check "the size record's probe-zip-xml figure was read (digits)" digits "$zx"
  printf '| `probe-zip-xml` | 1 | 2 | 3 |\n| `probe-zip-xml` | x | 11 | 22 | 33 | 44 | 55 |\n' >"$RUN/ctl-zx"
  accept "the zip-xml reader takes the seven-field line's fifth field (33), not a shorter line's" same "$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$RUN/ctl-zx")" 33
  if digits "$fs" && digits "$rs" && digits "$as" && digits "$ras" && digits "$zx"; then
    note "the format probe's sections: $fs; the budget: $fs - $zx = $((fs - zx)), $((458752 - (fs - zx))) under the ceiling 458752"
    note "the read probe's sections: $rs; the autofit probe's: $as; the read-and-autofit probe's: $ras"
    note "the cost of autofit over the core: $((as - fs)); over a build that has read: $((ras - rs))"
    check "the format probe's sections are $WANT_PROBE" same "$fs" "$WANT_PROBE"
    check "the budget is $WANT_BUDGET" same "$((fs - zx))" "$WANT_BUDGET"
    check "the cost over the core is $WANT_COST_CORE, the figure the documents cite" same "$((as - fs))" "$WANT_COST_CORE"
    check "the cost over a build with read is $WANT_COST_READ, the figure the documents cite" same "$((ras - rs))" "$WANT_COST_READ"
  fi
}

# --- the corpus (points 2 to 5) ---

# get <output> <label> <key>: the third field of the line "<label>\t<key>\t...".
get() { awk -F '\t' -v l="$2" -v k="$3" '$1 == l && $2 == k { print $3; f = 1 } END { if (!f) print "missing" }' "$1"; }
# lines_bad <output> <key prefix>: the lines that are not
# "<12-hex id|total|small>\t<prefix><lower-case key>\t<digits>",
# "<id>\tsample\tnone", "<id>\tcolumn\t<n>\t<kind>\t<substituted|named>\t<digits|none>\t<signed decimal>"
# (the comparison's column lines, ruling H 3) or "summary\t<lower-case word>\t<digits, yes, no,
# none or a signed decimal with three places>".
lines_bad() {
  awk -F '\t' -v p="$2" '
    NF == 3 && $1 ~ /^([0-9a-f]{12}|total|small)$/ && index($2, p) == 1 && $2 ~ /^[a-z0-9_.]+$/ && $3 ~ /^[0-9]+$/ { next }
    NF == 3 && $1 ~ /^[0-9a-f]{12}$/ && $2 == "sample" && $3 == "none" { next }
    NF == 7 && $1 ~ /^[0-9a-f]{12}$/ && $2 == "column" && $3 ~ /^[0-9]+$/ && $4 ~ /^(string|number_rendered|number_estimated|boolean|other)$/ && $5 ~ /^(substituted|named)$/ && $6 ~ /^([0-9]+|none)$/ && $7 ~ /^-?[0-9]+\.[0-9][0-9][0-9]$/ { next }
    NF == 3 && $1 == "summary" && $2 ~ /^[a-z0-9_]+$/ && $3 ~ /^([0-9]+|yes|no|none|-?[0-9]+\.[0-9][0-9][0-9])$/ { next }
    { n++ } END { print n + 0 }' "$1"
}
# figures <output> <label>: the label's non-zero lines, as "# figure:" notes.
figures() { awk -F '\t' -v l="$2" '$1 == l && $3 != "0" { print "# figure: " $1 " " $2 " " $3 }' "$1"; }
# sum_ids <output> <key>: the key summed over the id lines.
sum_ids() { awk -F '\t' -v k="$2" '$1 ~ /^[0-9a-f]{12}$/ && $2 == k { s += $3 } END { print s + 0 }' "$1"; }

# The fictional workbooks of the controls, written by python3 into the
# directory given: <dir>/compare (0000000000a1: three bestFit columns, one
# within half a digit width, one more than 5 apart, one with no cell),
# <dir>/fit (0000000000b1 to b5: a sheet that is not well-formed, a cell
# reference the cell reader refuses, a shared strings part whose root is
# not sst (d1: one whose root is left unclosed is read), a style index past cellXfs, and a sheet the fit takes), and
# <dir>/cols (in.xlsx, cols.xlsx differing in <cols> alone, cell.xlsx
# differing in a cell too).
readonly FICTION_PY='import sys, os, zipfile
d = sys.argv[1]
M = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
def book(path, sheet, sst=None, xfs=1):
    ct = ("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>"
          "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">"
          "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>"
          "<Default Extension=\"xml\" ContentType=\"application/xml\"/>"
          "<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>"
          "<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"
          "<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>"
          + ("<Override PartName=\"/xl/sharedStrings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml\"/>" if sst is not None else "")
          + "</Types>")
    root = ("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"
            "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>")
    wb = "<workbook xmlns=\"%s\" xmlns:r=\"%s\"><sheets><sheet name=\"S1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>" % (M, R)
    rels = ("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"
            "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>"
            "<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>"
            + ("<Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings\" Target=\"sharedStrings.xml\"/>" if sst is not None else "")
            + "</Relationships>")
    styles = ("<styleSheet xmlns=\"%s\"><fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>"
              "<fills count=\"1\"><fill><patternFill patternType=\"none\"/></fill></fills><borders count=\"1\"><border/></borders>"
              "<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>"
              "<cellXfs count=\"%d\">%s</cellXfs></styleSheet>") % (M, xfs, "<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>" * xfs)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", ct)
        z.writestr("_rels/.rels", root)
        z.writestr("xl/workbook.xml", wb)
        z.writestr("xl/_rels/workbook.xml.rels", rels)
        z.writestr("xl/styles.xml", styles)
        z.writestr("xl/worksheets/sheet1.xml", "<worksheet xmlns=\"%s\">%s</worksheet>" % (M, sheet))
        if sst is not None:
            z.writestr("xl/sharedStrings.xml", sst)
for sub in ("compare", "fit", "cols"):
    os.makedirs(os.path.join(d, sub), exist_ok=True)
row = "<sheetData><row r=\"1\"><c r=\"A1\"><v>1234567890</v></c><c r=\"B1\"><v>1234567890</v></c></row></sheetData>"
book(os.path.join(d, "compare", "0000000000a1.xlsx"),
     "<cols><col min=\"1\" max=\"1\" width=\"5\" bestFit=\"1\"/><col min=\"2\" max=\"2\" width=\"11.5\" bestFit=\"1\"/>"
     "<col min=\"3\" max=\"3\" width=\"9\" bestFit=\"1\"/></cols>" + row)
f = os.path.join(d, "fit")
book(os.path.join(f, "0000000000b1.xlsx"), "<sheetData><row r=\"1\"></sheetData>")
book(os.path.join(f, "0000000000b2.xlsx"), "<sheetData><row r=\"1\"><c r=\"1A\"><v>1</v></c></row></sheetData>")
book(os.path.join(f, "0000000000b3.xlsx"), "<sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c></row></sheetData>",
     sst="<notsst xmlns=\"%s\"><si><t>x</t></si></notsst>" % M)
book(os.path.join(f, "0000000000b4.xlsx"), "<sheetData><row r=\"1\"><c r=\"A1\" s=\"5\"><v>1</v></c></row></sheetData>")
book(os.path.join(f, "0000000000b5.xlsx"), row)
c = os.path.join(d, "cols")
book(os.path.join(c, "in.xlsx"), row)
book(os.path.join(c, "cols.xlsx"), "<cols><col min=\"1\" max=\"1\" width=\"12\" customWidth=\"1\"/></cols>" + row)
book(os.path.join(c, "cell.xlsx"), "<cols><col min=\"1\" max=\"1\" width=\"12\" customWidth=\"1\"/></cols>" + row.replace("1234567890</v></c></row>", "1234567891</v></c></row>"))
'

corpus_run() {
  note "## the tools for the corpus"
  run "$W/build-tools" cargo build --offline --locked --release -p ref-survey -p xlsx-diff -p autofit-survey
  check "ref-survey, xlsx-diff and autofit-survey build" same "$RC" 0
  RS=$TR/release/ref-survey
  XD=$TR/release/xlsx-diff
  SV=$TR/release/autofit-survey

  note "## the survey over the corpus again, with P2's rule and names (point 5)"
  SHOW="<target-root>/release/autofit-survey <corpus> > <run>/survey.tsv"
  run "$W/survey-err" bash -c '"$1" "$2" >"$3"' _ "$SV" "$CORPUS" "$RUN/survey.tsv"
  check "the survey exits 0 with no output on stderr" same "$RC:$(wc -c <"$W/survey-err" | tr -d ' ')" "0:0"
  SHOW="sha256sum <run>/survey.tsv; wc -l"
  run "$W/survey-sha" bash -c 'sha256sum <"$1"; wc -l <"$1"' _ "$RUN/survey.tsv"
  check "no key of its output fails the key grammar" same "$(keys_bad "$RUN/survey.tsv")" 0
  check "it read every workbook (summary workbooks $WANT_WORKBOOKS, all_read yes)" same "$(get "$RUN/survey.tsv" summary workbooks) $(get "$RUN/survey.tsv" summary all_read)" "$WANT_WORKBOOKS yes"
  SHOW="the non-zero total lines of records/logs/m10p4-p1/survey.txt (P1's) and of <run>/survey.tsv, each sorted; comm -3"
  run "$W/survey-diff" bash -c 'git show "HEAD:records/logs/m10p4-p1/survey.txt" | awk -F "\t" "\$1 == \"total\" && \$3 != \"0\"" | sort >"$2/survey-p1"; awk -F "\t" "\$1 == \"total\" && \$3 != \"0\"" "$1" | sort >"$2/survey-p3"; comm -3 "$2/survey-p1" "$2/survey-p3"' _ "$RUN/survey.tsv" "$RUN"
  # P1's lines alone, then this run's alone: the two custom codes ruling F 2
  # moves from other to fixed and their four number cells.
  printf '%s\n' \
    'total	cells.number.fmt.custom.fixed	523194' 'total	cells.number.fmt.custom.fixed.flags.literal	430' 'total	cells.number.fmt.custom.fixed.flags.none	292' \
    'total	cells.number.fmt.custom.other	365' 'total	cells.number.fmt.custom.other.flags.literal	2' 'total	cells.number.fmt.custom.other.flags.none	2' \
    'total	numfmt.custom.class.fixed	48' 'total	numfmt.custom.class.fixed.flags.literal	17' 'total	numfmt.custom.class.fixed.flags.none	13' \
    'total	numfmt.custom.class.other	14' 'total	numfmt.custom.class.other.flags.literal	1' 'total	numfmt.custom.class.other.flags.none	1' >"$RUN/survey-want-p1"
  printf '%s\n' \
    'total	cells.number.fmt.custom.fixed	523198' 'total	cells.number.fmt.custom.fixed.flags.literal	432' 'total	cells.number.fmt.custom.fixed.flags.none	294' \
    'total	cells.number.fmt.custom.other	361' \
    'total	numfmt.custom.class.fixed	50' 'total	numfmt.custom.class.fixed.flags.literal	18' 'total	numfmt.custom.class.fixed.flags.none	14' \
    'total	numfmt.custom.class.other	12' >"$RUN/survey-want-p3"
  check "the non-zero totals differ from P1's in the class lines ruling F 2 moves alone (12 of P1's, 8 of this run's)" same "$(comm -23 "$RUN/survey-p1" "$RUN/survey-p3" | sort | tr '\n' '|')|$(comm -13 "$RUN/survey-p1" "$RUN/survey-p3" | sort | tr '\n' '|')" "$(sort "$RUN/survey-want-p1" | tr '\n' '|')|$(sort "$RUN/survey-want-p3" | tr '\n' '|')"
  check "the three names P2 adds count 0 in every total" same "$(awk -F '\t' '$1 == "total" && $2 ~ /\.(Times|Courier|Bitstream Vera Sans)$/ && $3 != "0"' "$RUN/survey.tsv" | wc -l | tr -d ' ')" 0

  note "## the comparison of the bestFit columns (point 2)"
  SHOW="<target-root>/release/ref-survey --autofit-compare <corpus>"
  run "$W/compare" "$RS" --autofit-compare "$CORPUS"
  check "the comparison exits 0" same "$RC" 0
  check "every line is an id, total, small or summary line of the mode's form" same "$(lines_bad "$W/compare" compare.)" 0
  local cols el cmp nm rf
  cols=$(get "$W/compare" total compare.columns); el=$(get "$W/compare" total compare.elements)
  cmp=$(get "$W/compare" total compare.compared); nm=$(get "$W/compare" total compare.no_measured_cell); rf=$(get "$W/compare" total compare.refused)
  check "it read the $WANT_WORKBOOKS workbooks, none unreadable" same "$(get "$W/compare" summary workbooks) $(get "$W/compare" total compare.workbooks_unreadable)" "$WANT_WORKBOOKS 0"
  check "its elements and columns are the survey's bestFit elements and columns" same "$el $cols" "$(get "$RUN/survey.tsv" total cols.bestfit_width) $(get "$RUN/survey.tsv" total cols.bestfit_width.columns)"
  check "compared + no measured cell + refused = columns" eval 'digits "$cmp" && digits "$nm" && digits "$rf" && [ $((cmp + nm + rf)) -eq "$cols" ]'
  check "the five buckets sum to the columns compared" same "$(( $(get "$W/compare" total compare.within_half) + $(get "$W/compare" total compare.within_1) + $(get "$W/compare" total compare.within_2) + $(get "$W/compare" total compare.within_5) + $(get "$W/compare" total compare.beyond_5) ))" "$cmp"
  check "wider + narrower + equal = compared" same "$(( $(get "$W/compare" total compare.wider) + $(get "$W/compare" total compare.narrower) + $(get "$W/compare" total compare.equal) ))" "$cmp"
  check "each compared column's cells were fitted alone, with the same width (agrees = compared, unusable 0)" same "$(get "$W/compare" total compare.alone_width_agrees) $(get "$W/compare" total compare.alone_unusable)" "$cmp 0"
  local cc sc
  cc=$(( $(get "$W/compare" total compare.cells.cells_measured) + $(get "$W/compare" total compare.cells.merged) + $(get "$W/compare" total compare.cells.wrapped) + $(get "$W/compare" total compare.cells.rotated) + $(get "$W/compare" total compare.cells.unread) ))
  sc=$(awk -F '\t' '$1 == "total" && index($2, "cols.bestfit_width.cells.font.") == 1 { s += $3 } END { print s + 0 }' "$RUN/survey.tsv")
  check "the columns' cells the fit counts are the survey's value cells of the bestFit columns" same "$cc" "$sc"
  check "one column line per compared column" same "$(awk -F '\t' '$2 == "column"' "$W/compare" | wc -l | tr -d ' ')" "$cmp"
  check "the widest cells by kind sum to the columns compared, none unfound" same "$(( $(get "$W/compare" total compare.widest.string) + $(get "$W/compare" total compare.widest.number_rendered) + $(get "$W/compare" total compare.widest.number_estimated) + $(get "$W/compare" total compare.widest.boolean) + $(get "$W/compare" total compare.widest.other) )) $(get "$W/compare" total compare.widest.unfound)" "$cmp 0"
  check "the widest cells by kind are the column lines' kinds" same "$(for k in string number_rendered number_estimated boolean other; do get "$W/compare" total "compare.widest.$k"; done | tr '\n' ' ')" "$(for k in string number_rendered number_estimated boolean other; do awk -F '\t' -v k="$k" '$2 == "column" && $4 == k' "$W/compare" | wc -l | tr -d ' '; done | tr '\n' ' ')"
  awk -F '\t' '$2 == "column" { print "# column: " $1 " " $3 " " $4 " " $5 " " $6 " " $7 }' "$W/compare"
  check "no column more than 5 apart is set by an estimated number (ruling H 3)" same "$(awk -F '\t' '$2 == "column" && ($7 > 5 || $7 < -5) && $4 == "number_estimated"' "$W/compare" | wc -l | tr -d ' ')" 0
  figures "$W/compare" total
  figures "$W/compare" small
  awk -F '\t' '$1 == "summary" { print "# figure: summary " $2 " " $3 }' "$W/compare"

  note "## the corpus fit, nothing written (point 3)"
  SHOW="<target-root>/release/ref-survey --autofit-fit <corpus>"
  run "$W/fit" "$RS" --autofit-fit "$CORPUS"
  check "the fit exits 0" same "$RC" 0
  check "every line is an id, total, small or summary line of the mode's form" same "$(lines_bad "$W/fit" fit.)" 0
  local sh ft rfd
  sh=$(get "$W/fit" total fit.sheets); ft=$(get "$W/fit" total fit.sheets_fitted); rfd=$(get "$W/fit" total fit.sheets_refused)
  check "it read the $WANT_WORKBOOKS workbooks, none unreadable" same "$(get "$W/fit" summary workbooks) $(get "$W/fit" total fit.workbooks_read) $(get "$W/fit" total fit.workbooks_unreadable)" "$WANT_WORKBOOKS $WANT_WORKBOOKS 0"
  check "its worksheets are the survey's sheets" same "$sh" "$(get "$RUN/survey.tsv" total sheets)"
  check "fitted + refused = worksheets" eval 'digits "$ft" && digits "$rfd" && [ $((ft + rfd)) -eq "$sh" ]'
  check "the refusals by call sum to the refusals" same "$(( $(get "$W/fit" total fit.refused.sheet_settings) + $(get "$W/fit" total fit.refused.workbook) + $(get "$W/fit" total fit.refused.styles) + $(get "$W/fit" total fit.refused.shared_strings) + $(get "$W/fit" total fit.refused.cells) + $(get "$W/fit" total fit.refused.unattributed) ))" "$rfd"
  check "no refusal is unattributed" same "$(get "$W/fit" total fit.refused.unattributed)" 0
  check "two workbooks count more than 1,000,000 cells and are left out of the small lines" same "$(get "$W/fit" summary large_workbooks)" 2
  figures "$W/fit" total
  figures "$W/fit" small
  local fc
  fc=$(( $(get "$W/fit" total fit.report.cells_measured) + $(get "$W/fit" total fit.report.merged) + $(get "$W/fit" total fit.report.wrapped) + $(get "$W/fit" total fit.report.rotated) + $(get "$W/fit" total fit.report.unread) ))
  note "cells the fit counts (its five buckets): $fc; value cells the survey counts: $(get "$RUN/survey.tsv" total cells.value)"
  check "the cells the fit counts are the survey's value cells (ruling H 2: an empty value is passed over)" same "$fc" "$(get "$RUN/survey.tsv" total cells.value)"

  note "## the outputs on part 2's sample (point 4)"
  OUT=$RUN/out
  SHOW="<target-root>/release/ref-survey --autofit-write <corpus> <run>/out"
  run "$W/write" "$RS" --autofit-write "$CORPUS" "$OUT"
  check "the write exits 0" same "$RC" 0
  check "every line is an id, total or summary line of the mode's form" same "$(lines_bad "$W/write" write.)" 0
  local members written
  members=$(get "$W/write" summary sample_members); written=$(get "$W/write" summary written)
  check "the sample has $WANT_MEMBERS members, each written" same "$members $written" "$WANT_MEMBERS $WANT_MEMBERS"
  SHOW="the ids of <run>/out/parts.tsv, and the corpus ids of records/logs/m10p2-p3/comparison.txt (part 2's sample), each sorted and unique"
  run "$W/write-ids" bash -c 'cut -f1 "$1" | sort -u | tr "\n" " "; echo; git show "HEAD:records/logs/m10p2-p3/comparison.txt" | awk -F "\t" "\$1 ~ /^[0-9a-f]{12}\$/ { print \$1 }" | sort -u | tr "\n" " "; echo' _ "$OUT/parts.tsv"
  check "the members are part 2's sample's" eval '[ -n "$(sed -n 1p "$W/write-ids" | tr -d " ")" ] && same "$(sed -n 1p "$W/write-ids")" "$(sed -n 2p "$W/write-ids")"'
  figures "$W/write" total

  note "## the fidelity harness and the <cols>-alone check over each output"
  SHOW="for each line <id> <name> <part> of <run>/out/parts.tsv: xlsx-diff <corpus>/<name> <run>/out/<id>.xlsx > <run>/harness/<id>.tsv; ref-survey --cols-alone <corpus>/<name> <run>/out/<id>.xlsx <part>; counted"
  run "$W/harness" bash -c '
    mkdir -p "$5/harness" || exit 2
    n=0 other=0 xd_same=0 xd_diff=0 xd_err=0 alone=0 not_alone=0 err=0 cols_changed=0 cols_same=0 agree=0
    while IFS="	" read -r id name part; do
      n=$((n + 1))
      "$1" "$3/$name" "$4/$id.xlsx" >"$5/harness/$id.tsv" 2>&1
      xrc=$?
      case $xrc in 0) xd_same=$((xd_same + 1));; 1) xd_diff=$((xd_diff + 1));; *) xd_err=$((xd_err + 1)); echo "harness error $id";; esac
      o=$(awk -F "\t" -v p="$part" "\$1 == \"entry\" && \$3 != \"identical\" && \$2 != p" "$5/harness/$id.tsv" | wc -l)
      [ "$o" -eq 0 ] || { other=$((other + 1)); echo "another entry differs $id"; }
      res=$("$2" --cols-alone "$3/$name" "$4/$id.xlsx" "$part" 2>&1)
      crc=$?
      case $crc in 0) alone=$((alone + 1));; 1) not_alone=$((not_alone + 1)); echo "not cols alone $id";; *) err=$((err + 1)); echo "cols-alone error $id";; esac
      case $res in *"cols_equal	yes"*) cols_same=$((cols_same + 1)); [ "$xrc" = 0 ] && agree=$((agree + 1));; *"cols_equal	no"*) cols_changed=$((cols_changed + 1)); [ "$xrc" = 1 ] && agree=$((agree + 1));; esac
    done <"$4/parts.tsv"
    echo "outputs $n other_entry_differs $other harness_identical $xd_same harness_differs $xd_diff harness_error $xd_err"
    echo "cols_alone $alone not_alone $not_alone error $err cols_changed $cols_changed cols_unchanged $cols_same agree $agree"' _ "$XD" "$RS" "$CORPUS" "$OUT" "$RUN"
  check "the harness ran over every output, and in none does an entry other than the fitted sheet differ" same "$(grep -E '^outputs ' "$W/harness" | awk '{ print $2, $4, $10 }')" "$written 0 0"
  check "every fitted sheet differs from its input in <cols> alone (no other byte, no error)" same "$(grep -E '^cols_alone ' "$W/harness" | awk '{ print $2, $4, $6 }')" "$written 0 0"
  check "the harness and the check agree: an output whose <cols> changed differs, one whose <cols> did not is identical" same "$(grep -E '^cols_alone ' "$W/harness" | awk '{ print $12 }')" "$written"
  local unchanged set0
  unchanged=$(grep -E '^cols_alone ' "$W/harness" | awk '{ print $10 }')
  set0=$(awk -F '\t' '$1 ~ /^[0-9a-f]{12}$/ && $2 == "write.written"' "$W/write" | while IFS=$'\t' read -r id _ _; do [ "$(awk -F '\t' -v i="$id" '$1 == i && $2 == "write.report.columns_set" { print $3 }' "$W/write")" ] || echo "$id"; done | wc -l | tr -d ' ')
  check "the outputs whose <cols> did not change are the outputs where no column was set" same "$unchanged" "$set0"

  note "## every output opened by LibreOffice (scripts/lo-check.sh, lo_check)"
  note "image: $LO_IMAGE_PIN, present locally; no pull, no install, no elevation"
  SHOW="podman image exists $LO_IMAGE_PIN"
  run "$W/lo-image" podman image exists "$LO_IMAGE_PIN"
  check "the pinned image is present" same "$RC" 0
  SHOW="for each <run>/out/<id>.xlsx: lo_check <it> <run>/lo-open/<id> <run>/lo-open/<id>.reason <it> (LO_IMAGE $LO_IMAGE_PIN, LO_TIMEOUT 600); counted"
  run "$W/lo-open" bash -c '
    . scripts/lo-check.sh
    LO_IMAGE=$1 LO_TIMEOUT=600
    mkdir -p "$3" || exit 2
    n=0 ok=0 fail=0 err=0
    for f in "$2"/*.xlsx; do
      [ -e "$f" ] || continue
      b=${f##*/}; b=${b%.xlsx}
      lo_check "$f" "$3/$b" "$3/$b.reason" "$f"
      rc=$?; n=$((n + 1))
      case $rc in 0) ok=$((ok + 1));; 1) fail=$((fail + 1)); echo "fail $b";; *) err=$((err + 1)); echo "error $b";; esac
    done
    echo "opened $n ok $ok fail $fail error $err"' _ "$LO_IMAGE_PIN" "$OUT" "$RUN/lo-open"
  check "every output opened without error (ok = $written, no fail, no error)" same "$(tail -n 1 "$W/lo-open")" "opened $written ok $written fail 0 error 0"

  note "## the controls of the three modes and of the check, over fictional workbooks"
  SHOW="python3 -I -B -c '<writes the fictional workbooks of the controls>' <run>/fiction"
  run "$W/fiction" python3 -I -B -c "$FICTION_PY" "$RUN/fiction"
  check "the fictional workbooks were written" eval '[ "$RC" = 0 ] && [ -s "$RUN/fiction/compare/0000000000a1.xlsx" ] && [ -s "$RUN/fiction/cols/cell.xlsx" ]'
  SHOW="<target-root>/release/ref-survey --autofit-compare <run>/fiction/compare"
  run "$RUN/ctl-compare" "$RS" --autofit-compare "$RUN/fiction/compare"
  # 1234567890 in Calibri 11 is 11.42578125 wide: column 1 (5) is 6.42578125
  # narrower than the fit, beyond 5; column 2 (11.5) 0.07421875 wider,
  # within a half; column 3 has no cell. The mean is 3.17578125.
  accept "a planted workbook's three bestFit columns: 3 columns, 2 compared, 1 with no cell, 1 within a half, 1 beyond 5, 1 wider, 1 narrower, both alone agreeing, mean 3.176" same "$(for k in columns compared no_measured_cell within_half beyond_5 wider narrower alone_width_agrees; do get "$RUN/ctl-compare" total "compare.$k"; done | tr '\n' ' ')$(get "$RUN/ctl-compare" summary signed_mean)" "3 2 1 1 1 1 1 2 3.176"
  accept "its two column lines: a rendered number in a named font, none counted, 6.426 and -0.074" same "$(awk -F '\t' '$2 == "column" { print $3, $4, $5, $6, $7 }' "$RUN/ctl-compare" | tr '\n' '|')" "1 number_rendered named none 6.426|2 number_rendered named none -0.074|"
  SHOW="<target-root>/release/ref-survey --autofit-fit <run>/fiction/fit"
  run "$RUN/ctl-fit" "$RS" --autofit-fit "$RUN/fiction/fit"
  accept "five planted workbooks: refused by sheet_settings, cells, shared_strings and styles in turn, and one fitted; none unattributed" same "$(for i in b1:sheet_settings b2:cells b3:shared_strings b4:styles; do get "$RUN/ctl-fit" "0000000000${i%%:*}" "fit.refused.${i#*:}"; done | tr '\n' ' ')$(get "$RUN/ctl-fit" 0000000000b5 fit.sheets_fitted) $(get "$RUN/ctl-fit" total fit.refused.unattributed)" "1 1 1 1 1 0"
  local cin=$RUN/fiction/cols/in.xlsx
  SHOW="<target-root>/release/ref-survey --cols-alone <run>/fiction/cols/in.xlsx <run>/fiction/cols/cols.xlsx xl/worksheets/sheet1.xml"
  run "$RUN/ctl-cols" "$RS" --cols-alone "$cin" "$RUN/fiction/cols/cols.xlsx" xl/worksheets/sheet1.xml
  accept "a planted output differing in <cols> alone: exit 0, cols_alone yes, cols_equal no" same "$RC $(tr '\n' ' ' <"$RUN/ctl-cols")" "0 cols_alone	yes cols_equal	no "
  SHOW="<target-root>/release/ref-survey --cols-alone <run>/fiction/cols/in.xlsx <run>/fiction/cols/cell.xlsx xl/worksheets/sheet1.xml"
  run "$RUN/ctl-cell" "$RS" --cols-alone "$cin" "$RUN/fiction/cols/cell.xlsx" xl/worksheets/sheet1.xml
  accept "a planted output differing in a cell as well: exit 1, cols_alone no" same "$RC $(head -n 1 "$RUN/ctl-cell")" "1 cols_alone	no"
  SHOW="<target-root>/release/ref-survey --cols-alone <run>/fiction/cols/in.xlsx <run>/fiction/cols/in.xlsx xl/worksheets/nosuch.xml"
  run "$RUN/ctl-nopart" "$RS" --cols-alone "$cin" "$cin" xl/worksheets/nosuch.xml
  accept "a part neither side holds: exit 2" same "$RC" 2
  printf 'x\tother_entry\t3\n' >"$RUN/ctl-lines"
  accept "the line grammar refuses a planted line that is not an id's, a total's or a summary's" same "$(lines_bad "$RUN/ctl-lines" compare.)" 1
  printf 'summary\tsigned_mean\tabc\n000000000001\tcompare.columns\t1\n' >"$RUN/ctl-lines2"
  accept "the line grammar refuses a summary value that is not a number, and passes an id line (1)" same "$(lines_bad "$RUN/ctl-lines2" compare.)" 1
  printf 'entry\txl/a.xml\tchanged\nentry\txl/b.xml\tidentical\n' >"$RUN/ctl-harness"
  accept "the harness reading counts a planted changed entry other than the part, and not the part's" same "$(awk -F '\t' -v p=xl/b.xml '$1 == "entry" && $3 != "identical" && $2 != p' "$RUN/ctl-harness" | wc -l | tr -d ' ') $(awk -F '\t' -v p=xl/a.xml '$1 == "entry" && $3 != "identical" && $2 != p' "$RUN/ctl-harness" | wc -l | tr -d ' ')" "1 0"
  local fake=$RUN/ctl-lo
  mkdir -p "$fake"
  printf 'not a workbook\n' >"$fake/bad.xlsx"
  SHOW="lo_check <run>/ctl-lo/bad.xlsx (a planted file that is not a workbook)"
  run "$RUN/ctl-lo-open" bash -c '. scripts/lo-check.sh; LO_IMAGE=$1 LO_TIMEOUT=600; lo_check "$2/bad.xlsx" "$2/w" "$2/w.reason" "$2/bad.xlsx"; echo "lo_check $?"' _ "$LO_IMAGE_PIN" "$fake"
  accept "the open check does not pass a planted file that is not a workbook (status other than 0)" grep -q -E '^lo_check [12]$' "$RUN/ctl-lo-open"
  COMPARE_OUT=$W/compare FIT_OUT=$W/fit
}

docs_check() {
  note "## the documents' figures against this run's (point 6, ruling H 4)"
  local sheets rf cols within1 far far_str
  sheets=$(get "$FIT_OUT" total fit.sheets); rf=$(get "$FIT_OUT" total fit.sheets_refused)
  cols=$(get "$COMPARE_OUT" total compare.columns)
  within1=$(( $(get "$COMPARE_OUT" total compare.within_half) + $(get "$COMPARE_OUT" total compare.within_1) ))
  far=$(get "$COMPARE_OUT" total compare.beyond_5)
  far_str=$(awk -F '\t' '$2 == "column" && $7 > 5 && $4 == "string" && $5 == "substituted"' "$COMPARE_OUT" | wc -l | tr -d ' ')
  local readme module
  readme=$(git show "$HEADC:README.md" | tr '\n' ' ' | tr -s ' ')
  module=$(git show "$HEADC:crates/emend/src/autofit.rs" | grep -E '^//!' | sed -E 's#^//! ?##' | tr '\n' ' ' | tr -s ' ')
  doc_has() { case "$1" in *"$2"*) true ;; *) false ;; esac; }
  note "read: worksheets $sheets, refused $rf, columns $cols, within 1 $within1, more than 5 apart $far, of them strings in a substituted font fitted wider $far_str"
  check "every column more than 5 apart is a string in a substituted font, fitted wider (the documents say so)" same "$far_str" "$far"
  check "the README's sheets: \"ran on all $sheets worksheets and refused none\"" eval '[ "$rf" = 0 ] && doc_has "$readme" "ran on all $sheets worksheets and refused none"'
  check "the README's columns: \"holds $cols columns whose stored width carries \`bestFit\`\"" doc_has "$readme" "holds $cols columns whose stored width carries \`bestFit\`"
  check "the README's comparison: within 1, within 5, more than 5, wider and narrower" doc_has "$readme" "$within1 came within 1, $(get "$COMPARE_OUT" total compare.within_5) more within 5, and $far were more than 5 apart; $(get "$COMPARE_OUT" total compare.wider) fitted wider and $(get "$COMPARE_OUT" total compare.narrower) narrower. The $far far apart are each fitted to a long string in a substituted font, and fitted wider."
  check "the README's cells: the columns' cells, merged, measured, substituted and estimated" doc_has "$readme" "columns' $(( $(get "$COMPARE_OUT" total compare.cells.cells_measured) + $(get "$COMPARE_OUT" total compare.cells.merged) )) cells with a value, $(get "$COMPARE_OUT" total compare.cells.merged) are merged; of the $(get "$COMPARE_OUT" total compare.cells.cells_measured) measured, $(get "$COMPARE_OUT" total compare.cells.substituted) are in a substituted font and $(get "$COMPARE_OUT" total compare.cells.estimated) in an estimated format"
  check "the README gives no mean" not doc_has "$readme" "signed mean"
  check "the README's outputs: the sample, LibreOffice, <cols> alone and the unchanged ones" doc_has "$readme" "sample of $WANT_MEMBERS corpus workbooks, one sheet each, \`autofit_columns\` was written and LibreOffice opened every output. In $(( WANT_MEMBERS - $(grep -E '^cols_alone ' "$W/harness" | awk '{ print $10 }') )) the fitted sheet differed from its input in its \`<cols>\` element alone, every other entry byte-identical; in the other $(grep -E '^cols_alone ' "$W/harness" | awk '{ print $10 }') no column was set"
  check "the README's sizes: $WANT_COST_CORE and $WANT_COST_READ" doc_has "$readme" "$WANT_COST_CORE over the core probe, and $WANT_COST_READ over a build that has \`read\`"
  check "the README says \"does not hold\" and no longer \"no longer holds\"" eval 'doc_has "$readme" "a sheet name its workbook does not hold" && not doc_has "$readme" "no longer holds"'
  check "the module's figures: sheets, columns, the comparison and the substituted cells" doc_has "$module" "ran on all $sheets worksheets and refused none. The corpus holds $cols columns whose stored width carries \`bestFit\`; fitted and compared with that width, $within1 came within 1 digit width, $(get "$COMPARE_OUT" total compare.within_5) more within 5, and $far were more than 5 apart, each fitted to a long string in a substituted font. Of the $(get "$COMPARE_OUT" total compare.cells.cells_measured) cells measured in them, $(get "$COMPARE_OUT" total compare.cells.substituted) are in a substituted font."
  check "the module gives no mean" not doc_has "$module" "signed mean"
  check "the module's sizes: $WANT_COST_CORE and $WANT_COST_READ" doc_has "$module" "costs $WANT_COST_CORE section bytes over the core probe, \`read\` and \`dates\` coming with it, and $WANT_COST_READ over a build that has \`read\`"
  accept "the same test refuses a figure the README does not hold" not doc_has "$readme" "ran on all 9999 worksheets"
}

scans() {
  note "## the text scans: the eight commits' messages and the files of the range (CLAUDE.md; specs/0001 Scans)"
  local c f
  for c in "$DOC" "$TESTS" "$TIP" "$DOCH" "$EMPTY" "$TOP" "$DOCI" "$HEADC"; do
    git log -1 --format=%B "$c" >"$W/msg-$(git rev-parse --short=7 "$c")"
  done
  local list=("$W"/msg-*)
  git diff --name-only "$BASE" "$HEADC" >"$W/changed"
  while IFS= read -r f; do list+=("$REPO/$f"); done <"$W/changed"
  note "the scanned files: the eight messages and the $(wc -l <"$W/changed" | tr -d ' ') files of the range"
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
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p4-p3-verify.sh"
  run "$W/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "the script's text holds no address (grep exit 1, no line)" same "$RC:$(wc -c <"$W/email-self" | tr -d ' ')" "1:0"
  printf 'write to someone%sexample.org\n' '@' >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"

  note "## the privacy range scan"
  SHOW="scripts/privacy.sh --range $BASE_SHORT..HEAD"
  run "$W/privacy" scripts/privacy.sh --range "$BASE..HEAD"
  check "privacy exits 0" same "$RC" 0
  check "privacy: 8 commits, 0 findings" grep -q -E '^privacy: 8 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"

  note "## the work tree at the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD is still the commit of ruling I 2" same "$(git rev-parse HEAD)" "$HEADC"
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
  gate_run
  tests_run
  size_run
  corpus_run
  docs_check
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

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
