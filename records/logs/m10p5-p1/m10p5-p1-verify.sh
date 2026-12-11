#!/usr/bin/env bash
# Milestone 10 part 5 P1 (specs/0058-excel-check-and-release-0-2-0.md, "The
# two core fixes (P1)" and planning's ruling A at P1's stop), the logged
# verification. Built on the helpers of part 4's close script (sha256
# df5def6a...). It pushes nothing and changes nothing in the repository: it
# reads <repo> and the corpus, and writes only under <run>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m10p5-p1-verify.sh gate <head> <corpus>
#
# It covers ruling A 5: the six commits on 4b0a364 and what each holds (the
# two doc commits by rule GN); each message; the gate; the core's tests with
# no feature and with every feature on both targets, the five tests of the
# fix by name; ref-survey's tests; the planted-part check (the test of eight
# parts, each read refused); the corpus runs (part 3's rename round trip and
# removal, part 2's round trip on both axes, part 4's fit and survey), each
# output byte-identical to its committed record, so no refusal the records
# do not hold; the sheet name counts as P1 measured them; the core budget at
# HEAD against the ceiling 458752; the README holding no sentence that the
# reader is lenient; the privacy scan over e4b213b..HEAD; the text scans;
# the tree clean at the start and the end; no NUL warning in any output.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script. The roots <run>, <phase>, <repo>, <corpus>, <target-root> and
# <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m10p5-p1-verify.sh gate <head> <corpus>"
[ "$#" -eq 3 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p5-p1
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$RUN/target"
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE=4b0a364
readonly PUSHED=e4b213b
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly I686=i686-unknown-linux-musl
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
# The six commits on 4b0a364, oldest first, with their subjects.
readonly SUBJECTS=(
  "M10 part 5 P1: commit planning docs (0058; 0057 ruling K, close-out verification; ROADMAP)"
  "M10 part 5 P1: ref-survey --sheet-name-rules, the measurement of finding 1"
  "M10 part 5 P1: commit planning docs (0058 ruling A)"
  "M10 part 5 P1: the stream refuses an element open at the end of the input (ruling A 2 to 4)"
  "M10 part 5 P1: the planted-part check as a test (ruling A 5)"
)
readonly WANT_COUNT=5
# Each commit's files, sorted, each followed by a space.
readonly FILES=(
  "ROADMAP.md specs/0057-autofit.md specs/0058-excel-check-and-release-0-2-0.md "
  "tools/ref-survey/src/main.rs tools/ref-survey/src/sheet_runs.rs "
  "specs/0058-excel-check-and-release-0-2-0.md "
  "crates/emend/src/package.rs crates/emend/src/package/tests.rs crates/emend/src/package/tests/tables.rs crates/emend/src/xml.rs crates/emend/src/xml/tests.rs "
  "crates/emend/src/package/tests.rs "
)
readonly GN1="ROADMAP.md e154bc18e1bf5dde3d8a400695fe7962e6eb6fd248966a66d4a84b0e095e64a3|specs/0057-autofit.md ea7f8dd717534fbafa3f15fa76e9bbf1c8f408fa8541bce980dde342c7cf2c18|specs/0058-excel-check-and-release-0-2-0.md 17157cb1b8b2d7afde1f85b9a94d854fab2b1504093cb4ad8079e550f60d77e8"
readonly GN3="specs/0058-excel-check-and-release-0-2-0.md c930f79bdf9403f16f538b9119f048c43f3cd46df67c6dbf67bc1f81503e3d27"
# The fix's tests by name, and where each is compiled.
readonly NEW_TESTS_CORE="xml::tests::an_element_open_at_the_end_of_the_input_is_refused xml::tests::the_two_accepted_classes_are_accepted_and_reconstruct package::tests::a_part_whose_root_is_not_closed_is_refused_by_a_reader_and_a_rewrite"
readonly NEW_TESTS_ALL="$NEW_TESTS_CORE package::tests::tables::an_unclosed_table_part_is_refused_whole_and_its_head_still_read package::tests::each_of_eight_planted_parts_left_open_is_refused_by_its_reader"
readonly WANT_TESTS_NONE=546
readonly WANT_TESTS_ALL=1382
readonly WANT_REF_SURVEY_TESTS=31
# The committed records the corpus runs must equal, byte for byte.
readonly REC_RENAME=records/logs/m10p3-p2/rename.txt
readonly REC_REMOVAL=records/logs/m10p3-p2/removal.txt
readonly REC_ROWS=records/logs/m10p2-p2/round-trip-rows.txt
readonly REC_COLUMNS=records/logs/m10p2-p2/round-trip-columns.txt
readonly REC_FIT=records/logs/m10p4-p3/fit.txt
readonly REC_SURVEY=records/logs/m10p4-p3/survey.txt
readonly CEILING=458752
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
# get <file> <first field> <second field>: the third field of the line.
get() { awk -F '\t' -v a="$2" -v b="$3" '$1 == a && $2 == b { print $3; exit }' "$1"; }
# passed_names <test output>: the names of the tests that passed, sorted.
passed_names() { sed -n -E 's/^test (.*) \.\.\. ok$/\1/p' "$1" | sort; }
# result_count <test output>: the passed count of its first "test result" line.
result_count() { sed -n -E 's/^test result: ok\. ([0-9]+) passed;.*/\1/p' "$1" | head -n 1; }

header() {
  note "M10 part 5 P1, gate log (specs/0058-excel-check-and-release-0-2-0.md, ruling A)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p5-p1"
  note "root: <target-root> stands for <run>/target"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m10p5-p1-verify.sh gate $HEAD_ARG <corpus>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version'
}

commits() {
  note "## HEAD and the commits on $BASE"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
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
  done
  local pair f h
  IFS='|' read -r -a pair <<<"$GN1"
  for f in "${pair[@]}"; do
    h=${f##* }; f=${f% *}
    check "commit 1 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[0]}" "$f"
    check "and that blob is the one planning named" same "$(git show "${LIST[0]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  done
  f=${GN3% *}; h=${GN3##* }
  check "commit 3 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[2]}" "$f"
  check "and that blob is the one planning named" same "$(git show "${LIST[2]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[2]}" README.md
  SHOW="git diff -U0 <commit 3> <commit 4> -- crates/emend/src/xml.rs"
  run "$RUN/fix-diff" git diff -U0 "${LIST[2]}" "${LIST[3]}" -- crates/emend/src/xml.rs
  check "the fix counts open elements and refuses at the end with one open" eval 'grep -q -F "+            Event::Start(_) => self.open += 1," "$RUN/fix-diff" && grep -q -F "+                if self.open > 0 {" "$RUN/fix-diff" && grep -q -F "+                    return Err(Error::Xml(index));" "$RUN/fix-diff"'
  SHOW="git diff -U0 <commit 3> <commit 4> -- crates/emend/src/package.rs"
  run "$RUN/fix-pkg" git diff -U0 "${LIST[2]}" "${LIST[3]}" -- crates/emend/src/package.rs
  check "in package.rs the fix changes comment lines alone (ruling A 3)" same "$(grep -E '^[-+]' "$RUN/fix-pkg" | grep -v -E '^(\+\+\+|---) ' | grep -c -v -E '^[-+][[:space:]]*//')" 0
  check "and its old line, which said the parser refuses an unclosed root, is gone" same "$(git show "$TOP:crates/emend/src/package.rs" | grep -c -F "nowhere to put an addition. The parser")" 0
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the core's tests, no feature and every feature, on both targets; the fix's tests by name"
  local target set want t
  for target in host "$I686"; do
    for set in none all; do
      local -a args=(test --locked -p emend)
      [ "$set" = all ] && args+=(--all-features)
      [ "$target" != host ] && args+=(--target "$target")
      SHOW="CARGO_TARGET_DIR=<target-root> cargo ${args[*]} -- --test-threads=1"
      run "$RUN/test-$set-$target" env CARGO_TARGET_DIR="$TARGET" cargo "${args[@]}" -- --test-threads=1
      check "the tests ($set, $target) exit 0" same "$RC" 0
      if [ "$set" = none ]; then want=$WANT_TESTS_NONE; else want=$WANT_TESTS_ALL; fi
      check "the library's tests ($set, $target): $want passed" same "$(result_count "$RUN/test-$set-$target")" "$want"
      local names_now=$NEW_TESTS_CORE
      [ "$set" = all ] && names_now=$NEW_TESTS_ALL
      for t in $names_now; do
        check "$t passes ($set, $target)" grep -q -x -F "$t" <(passed_names "$RUN/test-$set-$target")
      done
    done
  done
  note "the planted-part check (ruling A 5): the test of eight parts above, every feature, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p ref-survey"
  run "$RUN/test-ref-survey" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p ref-survey
  check "ref-survey's tests exit 0, $WANT_REF_SURVEY_TESTS passed" same "$RC:$(result_count "$RUN/test-ref-survey")" "0:$WANT_REF_SURVEY_TESTS"
  check "its name-rule test passes" grep -q -F "test sheet_runs::tests::name_rule_keys_each_message_and_nothing_else ... ok" "$RUN/test-ref-survey"
}

corpus_run() {
  note "## the corpus runs, each output against its committed record"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p ref-survey -p autofit-survey"
  run "$RUN/build-tools" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p ref-survey -p autofit-survey
  check "the tools build" same "$RC" 0
  local B=$TARGET/release/ref-survey A=$TARGET/release/autofit-survey
  local n
  n=$(find "$CORPUS" -maxdepth 1 -type f | wc -l | tr -d ' ')
  check "the corpus holds 39 workbooks" same "$n" 39
  mkdir -p "$RUN/keep-removal"
  SHOW="<target-root>/release/ref-survey --rename-round-trip <corpus> <run>/rename-refusals > <run>/rename.txt"
  run "$RUN/rename.rc" bash -c '"$1" --rename-round-trip "$2" "$3/rename-refusals" > "$3/rename.txt"' _ "$B" "$CORPUS" "$RUN"
  check "the rename round trip exits 0" same "$RC" 0
  SHOW="<target-root>/release/ref-survey --removal <corpus> <run>/keep-removal <run>/removal-refusals > <run>/removal.txt"
  run "$RUN/removal.rc" bash -c '"$1" --removal "$2" "$3/keep-removal" "$3/removal-refusals" > "$3/removal.txt"' _ "$B" "$CORPUS" "$RUN"
  check "the removal run exits 0" same "$RC" 0
  local axis
  for axis in rows columns; do
    SHOW="<target-root>/release/ref-survey --round-trip $axis <corpus> > <run>/round-trip-$axis.txt"
    run "$RUN/rt-$axis.rc" bash -c '"$1" --round-trip "$2" "$3" > "$4/round-trip-$2.txt"' _ "$B" "$axis" "$CORPUS" "$RUN"
    check "the round trip on $axis exits 0" same "$RC" 0
  done
  SHOW="<target-root>/release/ref-survey --autofit-fit <corpus> > <run>/fit.txt"
  run "$RUN/fit.rc" bash -c '"$1" --autofit-fit "$2" > "$3/fit.txt"' _ "$B" "$CORPUS" "$RUN"
  check "the fit exits 0" same "$RC" 0
  SHOW="<target-root>/release/autofit-survey <corpus> > <run>/survey.txt"
  run "$RUN/survey.rc" bash -c '"$1" "$2" > "$3/survey.txt"' _ "$A" "$CORPUS" "$RUN"
  check "the survey exits 0" same "$RC" 0
  local pair out rec
  for pair in "rename.txt $REC_RENAME" "removal.txt $REC_REMOVAL" "round-trip-rows.txt $REC_ROWS" "round-trip-columns.txt $REC_COLUMNS" "fit.txt $REC_FIT" "survey.txt $REC_SURVEY"; do
    out=${pair%% *}; rec=${pair#* }
    run "$RUN/sha-$out" bash -c 'sha256sum < "$1" | cut -d" " -f1; git show "HEAD:$2" | sha256sum | cut -d" " -f1' _ "$RUN/$out" "$rec"
    if cmp -s "$RUN/$out" <(git show "HEAD:$rec"); then
      ok "$out is byte-identical to $rec (no refusal the records do not hold)"
    else
      finding "$out differs from $rec: a corpus part the fix refuses, or another change; STOP (ruling A 5)"
      SHOW="diff <record> <run>/$out | head -40"
      run "$RUN/diff-$out" bash -c 'diff <(git show "HEAD:$1") "$2" | head -40' _ "$rec" "$RUN/$out"
    fi
  done
  accept "the same comparison refuses a record that differs in one byte" eval 'not cmp -s "$RUN/fit.txt" <(git show "HEAD:$REC_FIT" | sed "1s/./x/")'
  check "the removal run's rm_whole is yes" same "$(get "$RUN/removal.txt" summary rm_whole)" yes
  check "the rename run's rn_whole is yes" same "$(get "$RUN/rename.txt" summary rn_whole)" yes

  note "## the sheet name counts (finding 1), as P1 measured them"
  SHOW="<target-root>/release/ref-survey --sheet-name-rules <corpus> > <run>/names.txt"
  run "$RUN/names.rc" bash -c '"$1" --sheet-name-rules "$2" > "$3/names.txt"' _ "$B" "$CORPUS" "$RUN"
  check "the name-rule run exits 0" same "$RC" 0
  run "$RUN/names-totals" grep -E '^(total|summary)' "$RUN/names.txt"
  check "112 sheets, 111 accepted, 1 refused, under history, 0 other, 0 unreadable" same \
    "$(get "$RUN/names.txt" total name.sheets) $(get "$RUN/names.txt" total name.accepted) $(get "$RUN/names.txt" total name.refused) $(get "$RUN/names.txt" total name.refused.history) $(get "$RUN/names.txt" total name.refused.other) $(get "$RUN/names.txt" total name.workbook_unreadable)" \
    "112 111 1 1 0 0"
}

size_run() {
  note "## the core budget at HEAD"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked -p size-probe --bin probe-emend-format-write-xml --features emend,xml --profile size --target $I686"
  run "$RUN/build-format" env CARGO_TARGET_DIR="$TARGET" cargo build --locked -p size-probe --bin probe-emend-format-write-xml --features emend,xml --profile size --target "$I686"
  check "the format probe builds" same "$RC" 0
  SHOW="size -A <target-root>/$I686/size/probe-emend-format-write-xml"
  run "$RUN/size-format" size -A "$TARGET/$I686/size/probe-emend-format-write-xml"
  check "size -A exits 0" same "$RC" 0
  local fs zx
  fs=$(awk '$1 == "Total" { print $2 }' "$RUN/size-format")
  run "$RUN/zxline" bash -c 'git show "HEAD:records/size-m8p2-2026-11-10-8065795.md" | grep -F "| \`probe-zip-xml\` | "'
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$RUN/zxline")
  check "the format probe's total and probe-zip-xml's were read (digits)" eval 'digits "$fs" && digits "$zx"'
  if digits "$fs" && digits "$zx"; then
    note "the format probe's sections: $fs (P2 of part 4: 989480; the difference: $((fs - 989480)))"
    note "the budget: $fs - $zx = $((fs - zx)), $((CEILING - (fs - zx))) under the ceiling $CEILING"
    check "the budget is under the ceiling $CEILING" test "$((fs - zx))" -le "$CEILING"
  fi
}

docs_check() {
  note "## the README's limits"
  SHOW="git grep -n -i -E 'unclosed|left open|not closed|lenient' HEAD -- README.md"
  run "$RUN/readme-lenient" git grep -n -i -E 'unclosed|left open|not closed|lenient' HEAD -- README.md
  check "the README holds no sentence that a reader takes an unclosed part (grep exit 1, no line), so its limits stay as they are" same "$RC:$(bytes_of "$RUN/readme-lenient")" "1:0"
}

scans() {
  note "## the privacy scan over $PUSHED..HEAD, the text scans, the tree at the end"
  SHOW="scripts/privacy.sh --range $PUSHED..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$PUSHED..$TOP"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$RUN/privacy")" "0:PASS privacy"
  check "it scanned 6 commits with 0 findings" grep -q -E '^privacy: 6 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$RUN/privacy"
  SHOW="git grep -c -F <U+2014> HEAD"
  run "$RUN/emdash" git grep -c -F "$EMDASH" "$TOP"
  check "the tree at HEAD holds no U+2014 (exit 1, no output)" same "$RC:$(bytes_of "$RUN/emdash")" "1:0"
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p5-p1-verify.sh"
  run "$RUN/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "this script's text holds no address (grep exit 1, no line)" same "$RC:$(bytes_of "$RUN/email-self")" "1:0"
  printf 'x control%sexample.invalid y\n' "$AT" >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=target --exclude-dir=keep-removal"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=target --exclude-dir=keep-removal
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
}

main() {
  header
  commits || return 1
  gate_run
  tests_run
  corpus_run
  size_run
  docs_check
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "gate log checks all as expected: yes"; else note "gate log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TARGET#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/gate.log"
exit "${PIPESTATUS[0]}"
