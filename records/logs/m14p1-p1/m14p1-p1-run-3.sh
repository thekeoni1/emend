#!/usr/bin/env bash
# Milestone 14 part 1 P1 (specs/0074-calc-newer-functions.md, ruling A): the
# driver. It checks the chain from the pushed main; then, in four lanes side
# by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) emend-calc's,
# calc-survey's and ref-survey's tests on both targets and the core's budget,
# (4) the corpus: the calls of the two newer functions stored bare, as two
# counts, and the counts of the whole-workbook recalculation over the 39
# against Milestone 12's last logged output.
#
# Usage: RUN_DIR=<dir> bash m14p1-p1-run.sh <dry|run> <HEAD, the code commit or a doc commit after it>
#
# The corpus (specs/0073 ruling A 1): no tool gets a path under it. It is
# held against its manifest, copied under RUN_DIR, the copies are read and
# deleted, and it is held against its manifest again; a difference is a
# FINDING and stops the lane. A bare name's count that is not 0 is a FINDING
# (specs/0074 ruling A 3). The log holds counts and hashes alone.
#
# Log form (specs/0050 ruling H): "$ <command>" is followed by its output;
# the script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail; umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0
MODE=${1:-} AT=${2:-} RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "usage: RUN_DIR=<dir> bash m14p1-p1-run.sh <dry|run> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p1-p1
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
cd "$REPO" || exit 2

readonly PUSHED=dd3c9f748b2fa2490b142865d0806c01145fdeec
readonly SPEC=specs/0074-calc-newer-functions.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="c667a48:ROADMAP.md,$SPEC 4e1e84e:$SPEC f920245:$C/eval.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/lookup/tests.rs,$C/eval/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 8456dcc:$SPEC e639435:$SPEC 1792557:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-dry1.py,records/logs/m14p1-p1/count-bare.py,records/logs/m14p1-p1/design-note.md,records/logs/m14p1-p1/dry1-run.log,records/logs/m14p1-p1/dry2-run.log,records/logs/m14p1-p1/independent-check-1.md,records/logs/m14p1-p1/m14p1-p1-run-dry1.sh,records/logs/m14p1-p1/m14p1-p1-run-dry2.sh,records/logs/m14p1-p1/m14p1-p1-run.sh,records/logs/m14p1-p1/run.log,records/logs/m14p1-p1/stop-report-2.md,records/logs/m14p1-p1/stop-report.md 0b03da2:$SPEC 4e20965:$C/eval/functions/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 2665186:$SPEC dc7824f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-2.py,records/logs/m14p1-p1/dry3-run.log,records/logs/m14p1-p1/independent-check-2.md,records/logs/m14p1-p1/m14p1-p1-run-2.sh,records/logs/m14p1-p1/run-2.log,records/logs/m14p1-p1/stop-report-3.md cf5cb57:$SPEC 17a38df:$C/recalc/tests.rs"
# The code commit (ruling F's test), and the one the fix follows (ruling D).
readonly CODE_AT=17a38df BEFORE_FIX=f920245
# The documents, as planning sent them.
readonly SHAS="c667a48:ROADMAP.md:442ba83180f8ee105fa315a7bbbd89bc27c37de364dcec4351998cfd0ce7d6d7 c667a48:$SPEC:67b0aad28dceabe641211c45fa5a4f9178ac1844c8c3519bac83c3678c99c89c 4e1e84e:$SPEC:61553536ab89ebaa4d8d6cd30dd67738521f31001c812cf847059619490a48c8 8456dcc:$SPEC:d04f4cf7fbf5b91dbe17ea44241a2b9e7260414b36dfbea4ca7a7a27cd0da1d0 e639435:$SPEC:0421e2a88411f1a19877f5675974b7a66a7326c1e39f954431e8fa782b4c1d31 0b03da2:$SPEC:ac40317a95eccc2e41b8810bbc1a68e73810403640542458eac8392f4856231c 2665186:$SPEC:567b35102ac09125b556990d274f8701a053b50208093dee64157fef8bc5d2b6 cf5cb57:$SPEC:bc869424d69a9a3c3f3674affb1f1b28fd1a6b4029a8dbd837c56aeeba05df21"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 352 (records/logs/m12p4-p3/run.log) and the seven of P1; the
# tools' as there.
readonly TESTS="emend-calc:359:--lib calc-survey:149: ref-survey:31:"
readonly FIX_TEST=recalc::tests::an_outer_subtotal_skips_a_cell_that_calls_a_prefixed_subtotal
readonly NEW_TESTS="eval::functions::tests::a_newer_function_is_recognised_by_its_stored_name_and_refused parser::tests::a_newer_function_reads_as_one_call_of_its_stored_name recalc::tests::a_newer_function_is_known_by_its_stored_name_alone recalc::tests::a_prefixed_volatile_function_is_fed_by_every_edit eval::functions::tests::the_newer_names_are_the_ones_the_design_note_gives $FIX_TEST recalc::tests::a_name_in_a_branch_not_taken_is_kept_unless_the_set_or_newer_has_it"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m12p4-p3/run.log line 2621 gives its sha256.
readonly BASE=$BUILD/m12p4-p3/logged/whole.txt
readonly BASE_SHA=790b2c0dbb2a41b066b1b5501c0607d85548aaec0098824ed0bf37a1800fef82
readonly KEY=not_yet_computed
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
  note "### the fix's test on the code before the fix, $BEFORE_FIX (ruling D 1), in a copy of the tree"
  mkdir "$RUN/before-fix"; git archive "$CODE" | tar -x -C "$RUN/before-fix"
  git show "$BEFORE_FIX:$C/recalc.rs" >"$RUN/before-fix/$C/recalc.rs"
  SHOW="(cd <run>/before-fix && cargo test --locked -p emend-calc --lib $FIX_TEST)"
  run "$W/before-fix" bash -c 'cd "$1" && CARGO_TARGET_DIR=$2 cargo test --locked -p emend-calc --lib "$3"' _ "$RUN/before-fix" "$RUN/t-before" "$FIX_TEST"
  control "it fails there, with 103 for 3" same "$RC:$(grep -E '^ *(left|right): ' "$W/before-fix" | tr -d ' ' | paste -sd' ')" '101:left:{"U5":Number(103.0)} right:{"U5":Number(3.0)}'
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
  note "### the calls of the two names stored bare (ruling A 3)"
  mkdir "$RUN/ctl/books"
  python3 -I - "$RUN/ctl/books/planted.xlsx" <<'EOT'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w") as z:
    z.writestr("xl/worksheets/sheet1.xml", "<f>NETWORKDAYS.INTL(A1,A2)+networkdays.intl(A1,A2,1)</f><f>1+WORKDAY.INTL(A1,3)</f><f>WORKDAY(A1,3)+NETWORKDAYS(A1,A2)</f>")
    z.writestr("xl/worksheets/sheet2.xml", "<f>WORKDAY.INTL(A1,3)</f>".encode("utf-16"))
    z.writestr("xl/printerSettings/printerSettings1.bin", b"\xff\xfe\x00\xd8a\x00\x00")
EOT
  SHOW="count-bare.py <a planted workbook>"; run "$W/bare-ctl" python3 -I "$PHASE/scripts/count-bare.py" "$RUN/ctl/books"
  control "the planted workbook's counts are 2 and 2, a UTF-16 part and a binary part that does not decode among its parts" same "$(paste -sd' ' "$W/bare-ctl")" "workbooks 1 NETWORKDAYS.INTL 2 WORKDAY.INTL 2"
  SHOW="count-bare-dry1.py <the same planted workbook>"; run "$W/bare-old" python3 -I "$PHASE/scripts/count-bare-dry1.py" "$RUN/ctl/books"
  control "the first dry run's script fails on it with a UnicodeDecodeError (ruling B 2)" same "$RC:$(tail -n 1 "$W/bare-old" | cut -d: -f1)" 1:UnicodeDecodeError
  SHOW="count-bare.py <copies>"; run "$W/bare" python3 -I "$PHASE/scripts/count-bare.py" "$CP"
  check "the count exits 0, 39 workbooks read" same "$RC:$(head -n 1 "$W/bare")" "0:workbooks 39"
  [ "$RC" = 0 ] || { finding "the bare names were not counted: a fault of the script, no count read"; : >"$W/not-counted"; }
  check "both counts are 0" same "$(sed 1d "$W/bare" | paste -sd' ')" "NETWORKDAYS.INTL 0 WORKDAY.INTL 0"
  [ -e "$W/not-counted" ] || [ "$(sed 1d "$W/bare" | paste -sd' ')" = "NETWORKDAYS.INTL 0 WORKDAY.INTL 0" ] || finding "a bare name is called in the corpus: the phase stops for planning's ruling (ruling A 3)"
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
  echo "\$ grep -F $KEY <the fresh output>"; grep -F "$KEY" "$fresh" | tee "$W/new-key"
  n=$(grep -c -F split_character "$BASE")
  check "the new class adds a line for each key a class has ($n), each 0" same "$(sort "$W/new-key")" "$(grep -F split_character "$BASE" | sed "s/split_character/$KEY/" | sort)"
  grep -v -F "$KEY" "$fresh" >"$RUN/whole-less-new.txt"
  echo "\$ cmp <the base> <the fresh output less those lines>"; cmp "$BASE" "$RUN/whole-less-new.txt" 2>&1; RC=${PIPESTATUS[0]}
  check "the rest is the base byte for byte: no count over the 39 changed" same "$RC" 0
  [ "$RC" = 0 ] || finding "the counts over the 39 changed"
  sed 's/	0$/	1/' "$BASE" >"$RUN/ctl/whole"; control "a copy of the base with counts changed is not equal" not cmp -s "$BASE" "$RUN/ctl/whole"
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
  note "specs/0074 P1, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p1-p1, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
  note "script sha256 $(sha "$SELF"); count-bare.py sha256 $(sha "$PHASE/scripts/count-bare.py"); count-bare-dry1.py sha256 $(sha "$PHASE/scripts/count-bare-dry1.py")"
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
  rm -rf "$RUN"/t-before "$RUN"/t-gate "$RUN"/t-tests "$RUN"/t-survey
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
