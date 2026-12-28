#!/usr/bin/env bash
# Milestone 14 part 1 P4 (specs/0074-calc-newer-functions.md, rulings O to
# Q): the driver. It checks the chain from the pushed main and that no code
# outside tests and the case file changes from d9a3a62; then, in six lanes
# side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) emend-calc's,
# calc-survey's and ref-survey's tests on both targets and the core's budget,
# (4) each rule of ruling O 1 changed in a copy, with the test that fails,
# (5) the reference run: the older case files at dd3c9f7 and at the code
# commit, then 0074.txt through the pinned LibreOffice image, (6) the size of
# the evaluator's consumers at both commits.
#
# Usage: RUN_DIR=<dir> bash m14p1-p4-run.sh <dry|run> <HEAD, the code commit or a doc commit after it>
#
# No corpus is read (ruling P 2); every case is fictional.
#
# Log form (specs/0050 ruling H): "$ <command>" is followed by its output;
# the script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail; umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0
MODE=${1:-} AT=${2:-} RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "usage: RUN_DIR=<dir> bash m14p1-p4-run.sh <dry|run> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build
readonly PHASE=$BUILD/m14p1-p4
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
readonly CHAIN="c667a48:ROADMAP.md,$SPEC 4e1e84e:$SPEC f920245:$C/eval.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/lookup/tests.rs,$C/eval/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 8456dcc:$SPEC e639435:$SPEC 1792557:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-dry1.py,records/logs/m14p1-p1/count-bare.py,records/logs/m14p1-p1/design-note.md,records/logs/m14p1-p1/dry1-run.log,records/logs/m14p1-p1/dry2-run.log,records/logs/m14p1-p1/independent-check-1.md,records/logs/m14p1-p1/m14p1-p1-run-dry1.sh,records/logs/m14p1-p1/m14p1-p1-run-dry2.sh,records/logs/m14p1-p1/m14p1-p1-run.sh,records/logs/m14p1-p1/run.log,records/logs/m14p1-p1/stop-report-2.md,records/logs/m14p1-p1/stop-report.md 0b03da2:$SPEC 4e20965:$C/eval/functions/tests.rs,$C/recalc.rs,$C/recalc/tests.rs 2665186:$SPEC dc7824f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/count-bare-2.py,records/logs/m14p1-p1/dry3-run.log,records/logs/m14p1-p1/independent-check-2.md,records/logs/m14p1-p1/m14p1-p1-run-2.sh,records/logs/m14p1-p1/run-2.log,records/logs/m14p1-p1/stop-report-3.md cf5cb57:$SPEC 17a38df:$C/recalc/tests.rs dcfd22f:records/logs/m14p1-p1/README.md,records/logs/m14p1-p1/independent-check-3.md,records/logs/m14p1-p1/m14p1-p1-run-3.sh,records/logs/m14p1-p1/run-3.log bbb5a8b:ROADMAP.md,$SPEC 49cbe83:$SPEC 2739c43:$C/eval.rs,$C/eval/aggregate.rs,$C/eval/aggregate/tests.rs,$C/eval/criteria.rs,$C/eval/criteria/tests.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/information.rs,$C/eval/information/tests.rs,$C/eval/join.rs,$C/eval/join/tests.rs,$C/eval/lookup.rs,$C/eval/lookup/tests.rs,$C/eval/lookup/xlookup.rs,$C/eval/lookup/xlookup/tests.rs,$C/eval/tests.rs,$C/eval/text.rs,$C/eval/text/tests.rs,$C/parser/tests.rs,$C/recalc.rs,$C/recalc/book.rs,$C/recalc/tests.rs f99d61b:$SPEC 78d14a9:$C/graph.rs,$C/graph/tests.rs,$C/recalc/tests.rs cb47d29:$SPEC ddf642c:records/logs/m14p1-p2/README.md,records/logs/m14p1-p2/design-note.md,records/logs/m14p1-p2/dry1-run.log,records/logs/m14p1-p2/dry2-run.log,records/logs/m14p1-p2/independent-check.md,records/logs/m14p1-p2/m14p1-p2-run.sh,records/logs/m14p1-p2/run.log,records/logs/m14p1-p2/stop-report-2.md,records/logs/m14p1-p2/stop-report.md 986fb58:CHANGELOG.md,ROADMAP.md,docs/calculation.md,$SPEC d95e6a7:$SPEC d9a3a62:$C/eval.rs,$C/eval/aggregate.rs,$C/eval/aggregate/tests.rs,$C/eval/dates.rs,$C/eval/dates/tests.rs,$C/eval/functions.rs,$C/eval/functions/tests.rs,$C/eval/lookup/tests.rs,$C/eval/lookup/xlookup/tests.rs,$C/eval/math.rs,$C/eval/math/tests.rs,$C/eval/numeric.rs,$C/eval/numeric/tests.rs,$C/eval/statistics.rs,$C/eval/tests.rs,$C/graph/tests.rs,$C/parser/tests.rs,$C/recalc/tests.rs fc11ba0:$SPEC 118820d:$SPEC 1b77485:records/logs/m14p1-p3/README.md,records/logs/m14p1-p3/design-note.md,records/logs/m14p1-p3/dry1-run.log,records/logs/m14p1-p3/failed-run.log,records/logs/m14p1-p3/independent-check.md,records/logs/m14p1-p3/m14p1-p3-run-failed.sh,records/logs/m14p1-p3/m14p1-p3-run.sh,records/logs/m14p1-p3/run.log,records/logs/m14p1-p3/stop-report.md 0ff86cd:ROADMAP.md,specs/0074-calc-newer-functions.md 79ff413:specs/0074-calc-newer-functions.md 76a2f23:crates/emend-calc/src/eval/dates/tests.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/recalc/tests.rs 27d51b7:tools/calc-survey/cases/0074.txt,tools/calc-survey/src/cases/tests.rs fb5a808:specs/0074-calc-newer-functions.md 87c826f:tools/calc-survey/cases/0074.txt,tools/calc-survey/src/cases/tests.rs"
# P4's code, the last commit whose crates and tools a build saw, and the
# commit before the driver's base.
readonly CODE_AT=87c826f CODE_P3=d9a3a62 CODE_BEFORE=d95e6a7
# What may differ from CODE_P3 under anything but specs, records and
# documents (ruling P 2).
readonly MAY="$C/eval/dates/tests.rs $C/eval/functions/tests.rs $C/eval/numeric/tests.rs $C/recalc/tests.rs tools/calc-survey/cases/0074.txt tools/calc-survey/src/cases/tests.rs"
# The documents, as planning sent them.
readonly SHAS="c667a48:ROADMAP.md:442ba83180f8ee105fa315a7bbbd89bc27c37de364dcec4351998cfd0ce7d6d7 c667a48:$SPEC:67b0aad28dceabe641211c45fa5a4f9178ac1844c8c3519bac83c3678c99c89c 4e1e84e:$SPEC:61553536ab89ebaa4d8d6cd30dd67738521f31001c812cf847059619490a48c8 8456dcc:$SPEC:d04f4cf7fbf5b91dbe17ea44241a2b9e7260414b36dfbea4ca7a7a27cd0da1d0 e639435:$SPEC:0421e2a88411f1a19877f5675974b7a66a7326c1e39f954431e8fa782b4c1d31 0b03da2:$SPEC:ac40317a95eccc2e41b8810bbc1a68e73810403640542458eac8392f4856231c 2665186:$SPEC:567b35102ac09125b556990d274f8701a053b50208093dee64157fef8bc5d2b6 cf5cb57:$SPEC:bc869424d69a9a3c3f3674affb1f1b28fd1a6b4029a8dbd837c56aeeba05df21 bbb5a8b:ROADMAP.md:5e55f28b6d850abe75cdd7eba548c686187b6abd41d5a1ff2483eee244545c2a bbb5a8b:$SPEC:7f63a96c98d70cd89d5bcf092a06774429c4f5b25bbd70d3219aae86320de2c2 49cbe83:$SPEC:7f5a1cb950d0e7bc99721e768c1789388145c35aa65073da27a91d65d254d93e f99d61b:$SPEC:84f7b63e0e9115067dec9d240ec4d5e16cd0f340ff02f54a00448a5df12eb172 cb47d29:$SPEC:1508b2de024af039b46c67f049e1f77e82ecbe8cac0edab5ceac8357524eb37e 986fb58:ROADMAP.md:1f25c3a617673534805f88be0afc2281ab468928bb97f90586329d98be41fe90 986fb58:CHANGELOG.md:864ca85faf6cde48600409cf720bff104d0e8a380743f27847451efa6d78cdc8 986fb58:docs/calculation.md:60cc9b258a2a48d909a688b2ce14d99ee2fc3765e039e3086788bcaf49569dc3 986fb58:$SPEC:bc8dd9fc706e62436181bd55427e25192d1774a730dbb97403700230a9dfa6d7 d95e6a7:$SPEC:ff0bb17765f592f744ea625d0ccbde184decf5b7f076b8126faa8f798031edc4 fc11ba0:$SPEC:676c16e7e89f9e13138e3f3f8551d888a54d1e8d21c199ae7487a4f4c2bb2dba 118820d:$SPEC:12173fa5842f60938375315dd91e28480dfa6c6e8fef051b4c6ed62039e6e0c3 0ff86cd:ROADMAP.md:2d05bf745a7f5267c160c1dd65a6c84fd70881696ab62e7529e0655ed4e2e0ae 0ff86cd:$SPEC:6171b908ab703a04f142a204c5d7bb4320eaa2e3484a2824c3f8fa07b62d0d54 79ff413:$SPEC:e33ce1e85694459fde3f505b7f608689441286e049884c6f2b786c8e004cdbcb fb5a808:$SPEC:172ba9334c0e8cbd5ddfbc75baacbf818bbad4d800b48d4e4b8e2903c632e409"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# P3's 429 and 149 (records/logs/m14p1-p3/run.log), five and one new.
readonly TESTS="emend-calc:434:--lib calc-survey:150: ref-survey:31:"
readonly NEW_TESTS="eval::dates::tests::p3_days_of_a_text_with_no_year_and_no_today_is_refused eval::dates::tests::p3_workday_intl_judges_seven_days_off_before_the_start eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here eval::numeric::tests::p3_a_covariance_past_the_doubles_is_num recalc::tests::p3_days_of_a_text_with_no_year_and_no_date_given_is_reported"
readonly CASE_TEST=cases::tests::the_file_of_specs_0074_reads_and_covers_the_31_and_each_tag
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/size-m13p2-2026-12-26-531c777.md: recalculate not linked, linked;
# the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=332940 SIZE_RECALC=463316 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused, as the design note's probe had them.
readonly OLDER="0068:432:0 0069:301:14 0070:145:9"
readonly CASES=tools/calc-survey/cases/0074.txt
# The date --cases-compare gives; a case whose copy value is a number that agrees.
readonly WANT_DATE=2027-03-09T14:25:36.000 PLANT_ID=networkdays-intl-1
# The totals of ruling Q 6: agree, differ, refused, and those with no tag.
readonly TOTALS="265 99 11 0 0"
# The cases written to be refused, each tagged.
readonly REFUSALS="days-15 days-17 days-4 unichar-2 xlookup-16 xlookup-18 xlookup-27 xlookup-28 xlookup-29 xlookup-37 xmatch-3"
# Each case's tag and the probe line it is taken from (ruling P 1), or P4's
# dry run (ruling Q 2).
readonly MAP=$PHASE/scripts/cases-map-2.tsv
readonly MAP_SHA=6f87682f6e1c06101da413f0f71275aec4a716d830eda83e6904870e6575eb20
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1 LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
CARGO_BUILD_JOBS=$(( ($(nproc) + 3) / 4 )); export CARGO_BUILD_JOBS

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
only() { # <commit> <commit>: the files that differ, but for specs, records and documents
  git diff --name-only "$1" "$2" | grep -v -E '^(specs|records|docs)/|^(ROADMAP|CHANGELOG|README)\.md$' | sort | paste -sd' '
}
within() { local d=$(( $1 - $2 )); [ "${d#-}" -le "$3" ]; }
summ() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }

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
  check "from $CODE_P3 on, the four test files, the case file and its test alone differ (ruling P 2)" same "$(only "$CODE_P3" "$CODE")" "$MAY"
  control "from $CODE_BEFORE on, other files do too" not same "$(only "$CODE_BEFORE" "$CODE")" "$MAY"
  git diff --unified=0 27d51b7 "$CODE" -- "$CASES" | grep -E '^[-+][^-+#]' | cut -f1-4 | cut -c2- | sort | uniq -c | awk '{ print $1, $2 }' >"$W/tags"
  check "since the dry run three case lines change, each in its tag alone (ruling Q 5)" same "$(paste -sd' ' "$W/tags")" "2 isformula-6 2 numbervalue-11 2 numbervalue-19"
  check "the crates and the manifests at ${PUSHED:0:7} are those of the last size record's trims, 6eaee2d" git diff --quiet 6eaee2d "$PUSHED" -- crates Cargo.toml Cargo.lock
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
  for tgt in x86_64-unknown-linux-gnu $I686; do check "$tgt ran $CASE_TEST" grep -q -x -F "test $CASE_TEST ... ok" "$W/test-calc-survey-$tgt"; done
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

lane_removals() { # ruling O 1
  note "## each rule of ruling O 1 changed, one at a time, in a copy of the tree"
  local d=$RUN/removals f n=0 name mode t; f=$d/$C
  mkdir "$d"; git archive "$CODE" | tar -x -C "$d"; cp -r "$f" "$RUN/src-kept"
  cat >"$RUN/change.py" <<'PY'
"""change.py <mode> <source dir>: one change of a rule; the text stands where expected or the script fails."""
import re, sys
mode, src = sys.argv[1], sys.argv[2]
def edit(path, f):
    text = open(src + "/" + path, encoding="ascii").read()
    new = f(text)
    if new == text:
        sys.exit("nothing changed")
    open(src + "/" + path, "w", encoding="ascii").write(new)
def once(text, old, new, start=0):
    if text.count(old, start) < 1:
        sys.exit("the text is not there")
    i = text.index(old, start)
    return text[:i] + new + text[i + len(old):]
def limits(which, way):
    seen = 0
    def move(m):
        nonlocal seen
        seen += 1
        step = 2 if m[2] in ("_XLFN.IFS", "_XLFN.MAXIFS", "_XLFN.MINIFS") else 1
        a, b = int(m[4]), int(m[5])
        if which == "fewest":
            a = max(0, a + way * step)
        else:
            b = max(0, b + way * step)
        return f"{m[1]}{m[2]}{m[3]}{a}, {b}{m[6]}"
    def f(text):
        text = re.sub(r'(\(")(_XLFN\.[A-Z.]+|NETWORKDAYS\.INTL|WORKDAY\.INTL)(", Function::\w+, )(\d+), (\d+)(\))', move, text)
        if seen != 31:
            sys.exit(f"{seen} entries, not 31")
        return text
    edit("eval/functions.rs", f)
if mode.startswith(("fewest", "most")):
    which, way = mode.split(":")
    limits(which, int(way))
elif mode == "covariance":
    edit("eval/numeric.rs", lambda t: once(t, "Ok(Value::number(across / over))", "Ok(Value::Number(across / over))"))
elif mode == "days":
    edit("eval/dates.rs", lambda t: once(t, "Err(refuse(Class::TodayNotGiven, at))", "Err(refuse(Class::DateTextNotRead, at))", t.index("fn days<C")))
elif mode == "workday":
    arm = "        // No day works: \"1111111\" is an invalid text here.\n        Ok(off) if working_days(&off) == 0 => return Ok(Value::Error(ErrorValue::Value)),\n"
    range_ = "        return Ok(Value::Error(ErrorValue::Num));\n    };\n"
    def f(text):
        at = text.index("fn work_day<")
        text = once(text, arm, "", at)
        return once(text, range_, range_ + "    if working_days(&off) == 0 {\n        return Ok(Value::Error(ErrorValue::Value));\n    }\n", at)
    edit("eval/dates.rs", f)
else:
    sys.exit("no such mode")
PY
  while IFS=$'\t' read -r name mode t; do
    n=$((n + 1))
    python3 -I "$RUN/change.py" "$mode" "$f" || { check "$n: $name: the change is made" false; continue; }
    diff -r "$RUN/src-kept" "$f"
    SHOW="(cd <run>/removals && cargo test --locked -p emend-calc --lib)  # $n: $name"
    echo "\$ $SHOW"; SHOW=""
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-removals cargo test --locked -p emend-calc --lib) >"$W/removal" 2>&1; RC=$?
    grep -E '^test .* \.\.\. FAILED$|^test result|^error|^wrong counts' "$W/removal"
    control "with $name, $t fails" same "$RC:$(grep -c -x -F "test $t ... FAILED" "$W/removal")" 101:1
    case "$mode" in fewest*|most*) control "its message names each of the 31" same "$(grep '^wrong counts' "$W/removal" | grep -o '<[^>]*>' | sort -u | wc -l)" 31 ;; esac
    rm -rf "$f"; cp -r "$RUN/src-kept" "$f"
  done <<'ROWS'
every fewest of the 31 raised	fewest:1	eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here
every fewest of the 31 lowered	fewest:-1	eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here
every most of the 31 raised	most:1	eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here
every most of the 31 lowered	most:-1	eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here
WORKDAY.INTL's seven days off judged after its start	workday	eval::dates::tests::p3_workday_intl_judges_seven_days_off_before_the_start
a COVARIANCE given without the check for a number past the doubles	covariance	eval::numeric::tests::p3_a_covariance_past_the_doubles_is_num
DAYS's text with no year refused as date_text_not_read	days	eval::dates::tests::p3_days_of_a_text_with_no_year_and_no_today_is_refused
the same, through recalculate	days	recalc::tests::p3_days_of_a_text_with_no_year_and_no_date_given_is_reported
ROWS
  check "8 changes tried" same "$n" 8
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-removals cargo test --locked -p emend-calc --lib) >"$W/removal" 2>&1; RC=$?
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/removal")" "0:434"
  rm -rf "$d" "$RUN/src-kept"
}

lane_reference() {
  local T=$RUN/t-survey B=$RUN/base-tree now old e k want refused cmp=$RUN/compare.txt pl=$RUN/compare-planted.txt lines name other l
  now=$T/release/calc-survey; old=$RUN/t-base/release/calc-survey
  mkdir "$RUN/older" "$RUN/cases" "$RUN/copies" "$B"; git archive "$PUSHED" | tar -x -C "$B"
  note "## the older case files, by calc-survey at ${PUSHED:0:7} and at the argument (ruling P 5)"
  SHOW="CARGO_TARGET_DIR=<run>/t-survey cargo build --locked --release -p calc-survey"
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
  note "not compared: a refusal's class; dsum-11, not sent to Excel. The files have no case of NETWORKDAYS, RANK or SLOPE"

  note "## the reference run over $CASES"
  lines=$(grep -c -v '^#' "$CASES")
  SHOW="calc-survey --cases-write $CASES <run>/cases/cases.xlsx"; run "$W/write" "$now" --cases-write "$CASES" "$RUN/cases/cases.xlsx"
  check "as many cases written as the file's case lines ($lines)" same "$RC:$(awk -F '\t' '$2 == "written" { print $3 }' "$W/write")" "0:$lines"
  note "one container, no network, the cases mounted read only; not run again"
  name=emend-lo-m14p1p4-$$
  SHOW="timeout --signal=KILL $LO_TIMEOUT_S podman run --rm --name <name> --network=none --userns=keep-id -v <run>/cases:/in:ro -v <run>/copies:/out $LO_IMAGE_ID 'macro:///Standard.Corpus.Convert(\"/in/cases.xlsx\",\"/out/cases.xlsx\",\"Calc MS Excel 2007 XML\",\"\")'"
  run "$W/lo" timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id -v "$RUN/cases":/in:ro -v "$RUN/copies":/out "$LO_IMAGE_ID" 'macro:///Standard.Corpus.Convert("/in/cases.xlsx","/out/cases.xlsx","Calc MS Excel 2007 XML","")'
  if [ "$RC" -eq 124 ] || [ "$RC" -ge 128 ]; then podman rm -f --time 0 "$name" </dev/null >"$W/lo-rm" 2>&1; fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$W/lo" | grep -c .)
  check "LibreOffice: exit 0, the copy written, no line but the javaldx warning" same "$RC:$([ -s "$RUN/copies/cases.xlsx" ] && echo copy):$other" 0:copy:0
  SHOW="calc-survey --cases-compare $CASES <run>/cases/cases.xlsx <run>/copies/cases.xlsx"; run "$cmp" "$now" --cases-compare "$CASES" "$RUN/cases/cases.xlsx" "$RUN/copies/cases.xlsx"
  check "the comparison is whole" same "$RC" 0
  control "the cases read equal the cases written" same "$(summ "$cmp" cases_read):$(summ "$cmp" cases_written)" "$lines:$lines"
  check "no copy cell is stale, not read, mismatched or not reported" same "$(summ "$cmp" stale) $(summ "$cmp" not_read) $(summ "$cmp" mismatched) $(summ "$cmp" not_reported)" "0 0 0 0"
  control "each control, stored as 999, came back 6" same "$(grep -c -x -E 'control	ctl-[12]	6\.0	yes' "$cmp")" 2
  check "the date given is $WANT_DATE" same "$(summ "$cmp" date)" "$WANT_DATE"
  check "agree, differ and refused are the cases less the two controls" same "$(( $(summ "$cmp" agree) + $(summ "$cmp" differ) + $(summ "$cmp" refused) ))" "$(( lines - 2 ))"
  check "the function lines are the 31 and add up to the same" same "$(awk -F '\t' '$1 == "function" { n++; s += $3 } END { print n + 0, s + 0 }' "$cmp")" "31 $(( lines - 2 ))"
  check "no copy value is #NAME?: the image computes all 31" not grep -q '	#NAME?$' "$cmp"
  SHOW="calc-survey --cases-plant $CASES <run>/copies/cases.xlsx $PLANT_ID <run>/copies/planted.xlsx"; run "$W/plant" "$now" --cases-plant "$CASES" "$RUN/copies/cases.xlsx" "$PLANT_ID" "$RUN/copies/planted.xlsx"
  "$now" --cases-compare "$CASES" "$RUN/cases/cases.xlsx" "$RUN/copies/planted.xlsx" >"$pl" 2>&1
  echo "\$ diff <the comparison> <the planted copy's>"; diff "$cmp" "$pl"
  control "one wrong value planted is one difference more, by its id" same "$(( $(summ "$pl" differ) - $(summ "$cmp" differ) )):$(grep -c "^differ	$PLANT_ID	" "$pl"):$(grep -c "^differ	$PLANT_ID	" "$cmp")" 1:1:0
  note "### by function: read agree differ refused"; awk -F '\t' '$1 == "function" { printf "#   %s %s %s %s %s\n", $2, $3, $4, $5, $6 }' "$cmp"
  note "### the differences and refusals with a tag"; awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 != "-" { print "#   " $0 }' "$cmp"
  check "the refusals are the eleven the cases are written for" same "$(awk -F '\t' '$1 == "refused" { print $2 }' "$cmp" | sort | paste -sd' ')" "$REFUSALS"
  note "### the tagged cases that agree, by tag"; grep '^tagged_agree	' "$cmp"
  check "no case tagged with a LibreOffice cause agrees" same "$(summ "$cmp" cause_tagged_agree)" 0
  [ "$(summ "$cmp" cause_tagged_agree)" = 0 ] || finding "a case tagged with a LibreOffice cause agrees"
  note "### the LibreOffice causes, each with its probe line, or the dry run's (rulings P 1 and Q 2)"
  check "the map is the one the case file was written with" same "$(sha "$MAP")" "$MAP_SHA"
  awk -F '\t' '$2 ~ /^LO-/ { print "#   " $0 }' "$MAP"
  check "the map's tags are the file's, by id" same "$(cut -f1,2 "$MAP" | sort | sha256sum)" "$(grep -v '^#' "$CASES" | awk -F '\t' '$2 != "control" { print $1 "\t" $5 }' | sort | sha256sum)"
  check "each LibreOffice cause is from a probe line or the dry run" same "$(awk -F '\t' '$2 ~ /^LO-/ && $3 !~ /^(p[23] c[0-9]+|p4 dry1)$/' "$MAP" | wc -l)" 0
  note "### the differences and refusals with no tag"
  while IFS= read -r l; do finding "an untagged case: $l"; done < <(awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 == "-"' "$cmp")
  check "agree, differ, refused, and the last two untagged, are $TOTALS (ruling Q 6)" same "$(summ "$cmp" agree) $(summ "$cmp" differ) $(summ "$cmp" refused) $(summ "$cmp" untagged_differ) $(summ "$cmp" untagged_refused)" "$TOTALS"
  note "untagged: differ $(summ "$cmp" untagged_differ), refused $(summ "$cmp" untagged_refused)"
}

lane_size() {
  local w c x=$RUN/size a b
  note "## the evaluator's consumers, $I686, profile size, both commits in turn at one path (ruling P 6)"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  for w in "start:$PUSHED" "end:$CODE"; do
    c=${w#*:}; w=${w%%:*}
    mkdir "$x" "$x/tree" "$x/out"; git archive "$c" | tar -x -C "$x/tree"
    echo "\$ bash consumers-four.sh <run>/size/tree <run>/size/out <run>/size/t  # $w, ${c:0:7}"
    bash "$RUN/consumers-four.sh" "$x/tree" "$x/out" "$x/t"; RC=$?
    check "$w: the four build" same "$RC:$(wc -l <"$x/out/sizes")" 0:4
    cat "$x/out/sizes"; cp "$x/out/sizes" "$RUN/sizes-$w"; rm -rf "$x"
  done
  of() { awk -v k="$2" '$1 == k { print $2; f = 1 } END { if (!f) print 0 }' "$RUN/sizes-$1"; }
  cost() { echo "$(( $(of "$1" c-eval) - $(of "$1" c-lexer) )) $(( $(of "$1" c-recalc) - $(of "$1" c-edit) ))"; }
  read -r a b <<<"$(cost start)"
  note "at ${PUSHED:0:7}: recalculate not linked $a, linked $b; recorded $SIZE_EVAL and $SIZE_RECALC"
  control "49 bytes off is not within the limit" not within $((SIZE_EVAL + 49)) $SIZE_EVAL $SIZE_LIMIT
  if within "$a" $SIZE_EVAL $SIZE_LIMIT && within "$b" $SIZE_RECALC $SIZE_LIMIT; then check "both are within $SIZE_LIMIT of the recorded" true
  else check "both are within $SIZE_LIMIT of the recorded" false; finding "the start's sizes are not the recorded ones: no change is given"; return; fi
  read -r c w <<<"$(cost end)"
  note "at ${CODE:0:7}: not linked $c, a change of $((c - a)); linked $w, a change of $((w - b))"
}

space_ok() { awk 'NR == 2 { ok = $1 != "tmpfs" && $2 >= 40 } END { exit !ok }' "$1"; }
private_paths() { grep -c -E -e "$HOME(/|\$)" -e '/(var/)?tmp/[A-Za-z0-9]' "$1"; } # the home directory, or a file under a temporary one
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local l a b c; local -A pid
  note "specs/0074 P4, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo> and <home> stand for RUN_DIR, <build>/m14p1-p4, <home>/.cache/emend-build, <home>/emend and the home directory"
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
    for l in gate privacy tests removals reference size; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in gate privacy tests removals reference size; do wait "${pid[$l]}"; done
    for l in gate privacy tests removals reference size; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-removals "$RUN"/t-gate "$RUN"/t-tests "$RUN"/t-survey "$RUN"/t-base "$RUN"/base-tree "$RUN"/temporary
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#     # e: no x\n' >"$RUN/ctl/tally"
{ control "the tally of a planted log is 2 1 1" same "$(tally "$RUN/ctl/tally")" "2 1 1"
  check "no home path and no temporary path in the log" same "$(private_paths "$RUN/run.log")" 0
  printf 'a %s/x\nb /%s/x\nc /var/%s/x\nd <home>/x\n' "$HOME" tmp tmp >"$RUN/ctl/paths"
  control "the same count over a planted text of three such lines and a clean one is 3" same "$(private_paths "$RUN/ctl/paths")" 3; } >>"$RUN/run.log"
read -r a b c <<<"$(tally "$RUN/run.log")"
rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/run.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/run.log"
exit "$rc"
