#!/usr/bin/env bash
# Milestone 14 part 2 P3 (specs/0075-calc-math-and-statistics.md, rulings T 5, U and V):
# the driver. It checks the commits since P2's code and that no crate changes from it;
# then, in six lanes side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3)
# emend-calc's, calc-survey's and ref-survey's tests on both targets and the core's
# budget, (4) the reference run: 0075.txt through the pinned LibreOffice image, and its
# numbers against the exact values made by exact.py, (5) the older case files at 39461a2
# and at the code commit, and Excel's 44 recorded answers, (6) the size of the
# evaluator's consumers at four commits, in turn at one path.
#
# Usage: RUN_DIR=<dir> bash m14p2-p3-run.sh <dry|run> <HEAD, the code commit or a doc commit after it>
#
# Since the dry run at eb1ca5d (ruling V 1): ten cases change their tag, the test its list of
# causes, and this script its chain and the hashes of the map and of the sentences.
#
# No corpus is read (ruling U 6); every case is fictional.
#
# Log form (specs/0050 ruling H): "$ <command>" is followed by its output;
# the script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail; umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0
MODE=${1:-} AT=${2:-} RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "usage: RUN_DIR=<dir> bash m14p2-p3-run.sh <dry|run> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build
readonly PHASE=$BUILD/m14p2-p3
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
# Ruling N 2: every lane's temporary files are on the run's own disk.
export TMPDIR=$RUN/temporary; mkdir "$TMPDIR" || exit 2
cd "$REPO" || exit 2

readonly PUSHED=39461a29bf166e33a75d9925752fe9ae2fd5e560
readonly SPEC=specs/0075-calc-math-and-statistics.md
# P2's code, whose chain from the pushed main records/logs/m14p2-p2/run.log checks; the fix; P1's code.
readonly CODE_AT=dcd7f33 FIX=ec8b926 CODE_BEFORE=bf26eef BEFORE=42
# The commits after it, in order: hash, and its files. P2's record is 58 files of one directory.
readonly RECORD=873a149
readonly CHAIN="d56053e:CHANGELOG.md,ROADMAP.md,docs/calculation.md,specs/0075-calc-math-and-statistics.md 63bf1aa:CHANGELOG.md,specs/0075-calc-math-and-statistics.md eb1ca5d:tools/calc-survey/cases/0075.txt,tools/calc-survey/src/cases/tests.rs 14faffd:specs/0075-calc-math-and-statistics.md ed467b7:tools/calc-survey/cases/0075.txt,tools/calc-survey/src/cases/tests.rs"
# The documents, as planning sent them.
readonly SHAS="d56053e:CHANGELOG.md:c631d9d341f367fad344e161acb98eab84b74e338b75ae87c51889c49cd46c4a d56053e:ROADMAP.md:012b4296b514125d0008e087e0c7c6adea4d5926c00edd38c77f2831c6864f07 d56053e:docs/calculation.md:27ebb42e37c5df9c3bafdb549ab9ef65031531dcce5af26668213af47d854745 d56053e:specs/0075-calc-math-and-statistics.md:286aa11a167f666f86f05c6c35b9f0864f9b95d51d07dbc9a3b0d1b28450158d 63bf1aa:CHANGELOG.md:a1b36b4b07e8e6730edc7537556b969741c4402a00110ccd6d7b37a10f5eef67 63bf1aa:specs/0075-calc-math-and-statistics.md:5a87b700514bc47a4c39626be6dcafa335c6af9dd48c7ce898e81a027767b443 14faffd:specs/0075-calc-math-and-statistics.md:1b0e747861d101e9fbe5716d2de2e956ba407a85e1dd28f09967200ad259ff8e"
# What may differ from CODE_AT under anything but specs, records and documents (ruling U 6).
readonly MAY="tools/calc-survey/cases/0075.txt tools/calc-survey/src/cases/tests.rs"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# P2's 516 and 150 (records/logs/m14p2-p2/run.log), one new.
readonly TESTS="emend-calc:516:--lib calc-survey:151: ref-survey:31:"
readonly CASE_TEST=cases::tests::the_file_of_specs_0075_reads_and_covers_the_47_the_fixed_and_each_tag
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# Recalculate not linked, linked: 39461a2's as records/logs/m14p1-p4/run.log line 3088 has them, and
# dcd7f33's as P2's fifth logged run; the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=353152 SIZE_RECALC=488320 WHOLE_EVAL=385384 WHOLE_RECALC=517608 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
readonly OLDER="0068:432:0 0069:301:14 0070:145:9 0074:373:11"
readonly CASES=tools/calc-survey/cases/0075.txt
# The date --cases-compare gives; a case whose copy value is a number that agrees.
readonly WANT_DATE=2027-03-09T14:25:36.000 PLANT_ID=acos-1
# Agree, differ, refused, and those with no tag, as the two probes' forms add up.
readonly TOTALS="534 256 2 0 0"
# The two cases refused as array arithmetic.
readonly REFUSALS="pearson-13 sumxmy2-13"
# Each case's tag and the probe line it is taken from; each LO- cause's sentence; exact values and the cause of each miss.
readonly MAP=$PHASE/scripts/cases-map.txt SENTENCES=$PHASE/scripts/page-sentences.txt EXACT=$PHASE/scripts/exact.py CAUSES=$PHASE/scripts/exact-causes.txt
readonly MAP_SHA=8a3b4beb17862e628b2bd62b43c3a2fda405ea55c0314628be182d3b8b5b579e SENTENCES_SHA=939c0fca901d5f3524dd9dafe53d9a0cb23d722cad4428642b157588c6fdd4ce
readonly EXACT_SHA=e63d92da9b823d7ef010b3db6e9607cce7d12e63429ea3aefa0c7735b6f2bf53 CAUSES_SHA=5a55dc916e7a6055ece630f07d37a4b449ba35ae8c5b7949ae206b64e6b20cc2
# A case the exact value agrees with, for the control.
readonly BIT_ID=kurt-1
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1 LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
LANES="gate privacy tests older size reference"; readonly LANES
CARGO_BUILD_JOBS=4; export CARGO_BUILD_JOBS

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
only() { # <commit> <commit>: the files that differ, but for specs, records and documents
  git diff --name-only "$1" "$2" | grep -v -E '^(specs|records|docs)/|^(ROADMAP|CHANGELOG|README)\.md$' | sort | paste -sd' '
}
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
  check "$CODE_AT is $BEFORE commits after it" same "$(git rev-list --count "$PUSHED..$CODE_AT")" "$BEFORE"
  check "$RECORD follows it, 58 files of P2's record alone" same "$(git rev-parse "$RECORD^@"):$(git show --name-only --format= "$RECORD" | grep -c '^records/logs/m14p2-p2/'):$(git show --name-only --format= "$RECORD" | wc -l)" "$(git rev-parse $CODE_AT):58:58"
  check "$RECORD's message is ASCII with one trailer, the Co-Authored-By line" message_ok "$(git log -1 --format=%B "$RECORD")"
  prev=$RECORD
  for e in $CHAIN; do
    c=${e%%:*}; files=${e#*:}; n=$((n + 1))
    check "$c holds exactly its files, $(echo "$files" | tr ',' ' ')" same "$(names_of "$c")" "$files"
    check "$c follows ${prev:0:7}" same "$(git rev-parse "$c^@")" "$(git rev-parse "$prev")"
    check "$c's message is ASCII with one trailer, the Co-Authored-By line" message_ok "$(git log -1 --format=%B "$c")"
    prev=$c
  done
  control "a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  check "the last of the $n is the argument, or specs alone differ" same "$(git diff --name-only "$prev" "$CODE" | grep -v '^specs/')" ""
  check "from $CODE_AT on, the case file and its test alone differ outside specs, records and documents (ruling U 6)" same "$(only "$CODE_AT" "$CODE")" "$MAY"
  control "from $CODE_BEFORE on, other files do too" not same "$(only "$CODE_BEFORE" "$CODE")" "$MAY"
  check "the crates and the manifests are $CODE_AT's" git diff --quiet "$CODE_AT" "$CODE" -- crates Cargo.toml Cargo.lock
  control "they are not ${PUSHED:0:7}'s" not git diff --quiet "$PUSHED" "$CODE" -- crates Cargo.toml Cargo.lock
  git diff --unified=0 eb1ca5d "$CODE" -- "$CASES" | grep -E '^[-+][^-+#]' >"$W/tags"
  check "since the dry run ten case lines change, each from LO-equal-numbers to K1-equal-decimals and in nothing else (ruling V 1)" same "$(grep -c '^-.*	LO-equal-numbers$' "$W/tags"):$(grep -c '^+.*	K1-equal-decimals$' "$W/tags"):$(wc -l <"$W/tags"):$(cut -c2- "$W/tags" | cut -f1-4 | sort | uniq -c | awk '$1 == 2' | wc -l)" 10:10:20:10
  for e in $SHAS; do
    IFS=: read -r c p f <<<"$e"
    check "$p at $c has planning's sha256 ${f:0:8}..." same "$(git show "$c:$p" | sha256sum | cut -d' ' -f1)" "$f"
  done
  for f in $(git diff --name-only "$CODE_AT" "$CODE" -- tools specs docs ROADMAP.md CHANGELOG.md); do
    git show "$CODE:$f" >"$W/blob"; check "$f is ASCII" plain_ascii "$W/blob"
  done
  printf 'x \342\200\224 y\n' >"$RUN/ctl/dash"; control "a planted U+2014 fails" not plain_ascii "$RUN/ctl/dash"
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
    check "$tgt ran $CASE_TEST" grep -q -x -F "test $CASE_TEST ... ok" "$W/test-calc-survey-$tgt"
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

lane_reference() {
  local T=$RUN/t-survey now f t p s cmp=$RUN/compare.txt pl=$RUN/compare-planted.txt lines name other l
  now=$T/release/calc-survey
  mkdir "$RUN/cases" "$RUN/copies"
  note "## calc-survey at the argument"
  SHOW="CARGO_TARGET_DIR=<run>/t-survey cargo build --locked --release -p calc-survey"
  run "$W/build-ref" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey; check "calc-survey builds at the argument" same "$RC" 0
  note "## the reference run over $CASES"
  lines=$(grep -c -v '^#' "$CASES")
  SHOW="calc-survey --cases-write $CASES <run>/cases/cases.xlsx"; run "$W/write" "$now" --cases-write "$CASES" "$RUN/cases/cases.xlsx"
  check "as many cases written as the file's case lines ($lines)" same "$RC:$(awk -F '\t' '$2 == "written" { print $3 }' "$W/write")" "0:$lines"
  note "one container, no network, the cases mounted read only; not run again"
  name=emend-lo-m14p2p3-$$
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
  check "the function lines are the 57 and add up to the same" same "$(awk -F '\t' '$1 == "function" { n++; s += $3 } END { print n + 0, s + 0 }' "$cmp")" "57 $(( lines - 2 ))"
  check "no copy value is #NAME?: the image computes all 57" not grep -q '	#NAME?$' "$cmp"
  SHOW="calc-survey --cases-plant $CASES <run>/copies/cases.xlsx $PLANT_ID <run>/copies/planted.xlsx"; run "$W/plant" "$now" --cases-plant "$CASES" "$RUN/copies/cases.xlsx" "$PLANT_ID" "$RUN/copies/planted.xlsx"
  "$now" --cases-compare "$CASES" "$RUN/cases/cases.xlsx" "$RUN/copies/planted.xlsx" >"$pl" 2>&1
  echo "\$ diff <the comparison> <the planted copy's>"; diff "$cmp" "$pl"
  control "one wrong value planted is one difference more, by its id" same "$(( $(summ "$pl" differ) - $(summ "$cmp" differ) )):$(grep -c "^differ	$PLANT_ID	" "$pl"):$(grep -c "^differ	$PLANT_ID	" "$cmp")" 1:1:0
  note "### agreeing, by the way they agree"; grep "^agree	" "$cmp"
  note "### by function: read agree differ refused"; awk -F '\t' '$1 == "function" { printf "#   %s %s %s %s %s\n", $2, $3, $4, $5, $6 }' "$cmp"
  note "### the differences and refusals with a tag"; awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 != "-" { print "#   " $0 }' "$cmp"
  check "the refusals are the two of array arithmetic (specs/0063 ruling I)" same "$(awk -F '\t' '$1 == "refused" { print $2 }' "$cmp" | sort | paste -sd' ')" "$REFUSALS"
  note "### the tagged cases that agree, by tag"; grep '^tagged_agree	' "$cmp"
  check "no case tagged with a LibreOffice cause agrees" same "$(summ "$cmp" cause_tagged_agree)" 0
  [ "$(summ "$cmp" cause_tagged_agree)" = 0 ] || finding "a case tagged with a LibreOffice cause agrees"
  note "### the LibreOffice causes, each with its probe line (ruling U 2): case, tag, probe line, emend-calc, LibreOffice"
  check "the map is the one the case file was written with" same "$(sha "$MAP")" "$MAP_SHA"
  awk -F '\t' '$2 ~ /^LO-/ { print "#   " $0 }' "$MAP"
  check "the map's tags are the file's, by id" same "$(cut -f1,2 "$MAP" | sort | sha256sum)" "$(grep -v '^#' "$CASES" | awk -F '\t' '$2 != "control" { print $1 "\t" $5 }' | sort | sha256sum)"
  check "each LibreOffice cause is from a probe line that differs" same "$(awk -F '\t' '$2 ~ /^LO-/ && ($3 !~ /^probe[12] / || $5 == "agrees")' "$MAP" | wc -l)" 0
  check "each LibreOffice value is the probe's, by id" same "$(awk -F '\t' '$5 != "agrees" { print $1 "\t" $5 "\t" $4 }' "$MAP" | sort | sha256sum)" "$(awk -F '\t' '$1 == "differ" || $1 == "refused" { print $2 "\t" $5 "\t" $6 }' "$cmp" | sort | sha256sum)"
  note "### the sentence each cause departs from: cause, function, source, words"
  check "the list of sentences is the one held" same "$(sha "$SENTENCES")" "$SENTENCES_SHA"
  while IFS=$'\t' read -r t f p s; do
    echo "#   $t	$f	$p	$s"; p=${p/<build>/$BUILD}
    check "$t, $f: the source has it" grep -q -F -e "$s" "$p"
  done < <(awk -F '\t' '{ n = split($0, q, FS); s = q[4]; for (i = 5; i <= n; i++) s = s FS q[i]; print q[1] FS q[2] FS q[3] FS s }' "$SENTENCES")
  check "each cause and function of the file has one, and no other" same "$(grep -v '^#' "$CASES" | awk -F '\t' '$5 ~ /^LO-/ { print $5 "\t" $2 }' | sort -u | sha256sum)" "$(cut -f1,2 "$SENTENCES" | sort -u | sha256sum)"
  note "### the differences and refusals with no tag"
  while IFS= read -r l; do finding "an untagged case: $l"; done < <(awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 == "-"' "$cmp")
  check "agree, differ, refused, and the last two untagged, are $TOTALS, the probes' sum" same "$(summ "$cmp" agree) $(summ "$cmp" differ) $(summ "$cmp" refused) $(summ "$cmp" untagged_differ) $(summ "$cmp" untagged_refused)" "$TOTALS"
  note "untagged: differ $(summ "$cmp" untagged_differ), refused $(summ "$cmp" untagged_refused)"
  note "## the second reference: the double nearest the exact value of the inputs' doubles (ruling U 1)"
  check "exact.py and the list of causes are the ones held" same "$(sha "$EXACT") $(sha "$CAUSES")" "$EXACT_SHA $CAUSES_SHA"
  run "$W/python" python3 -I -c 'import sys, decimal; print("Python", sys.version.split()[0], "decimal", decimal.__version__, "libmpdec", decimal.__libmpdec_version__)'
  "$now" --cases-write "$CASES" "$RUN/cases/sent.xlsx" excel >/dev/null; "$now" --cases-results "$CASES" "$RUN/cases/sent.xlsx" 0075 >"$RUN/results.txt"
  SHOW="python3 -I exact.py $CASES <run>/results.txt"; run "$W/exact" python3 -I "$EXACT" "$CASES" "$RUN/results.txt"
  check "it ends" same "$RC" 0
  check "it reads each number emend-calc gives to a case sent, computes each, and each is one double or a miss" same "$(awk -F '\t' '$1 == "count" { c[$2] = $3 } END { print c["read"], c["not_computed"], c["same_double"] + c["miss"] }' "$W/exact")" "$(awk -F '\t' '$5 == "n" && $1 !~ /^ctl-/ && !/refused by emend-calc/ { n++ } END { print n, 0, n }' "$RUN/results.txt")"
  python3 -I "$EXACT" "$CASES" "$RUN/results.txt" "$BIT_ID" >"$RUN/ctl/exact"
  control "one last bit of $BIT_ID changed is one miss more, by its id" same "$(grep -c '^miss' "$RUN/ctl/exact"):$(grep -c "^miss	$BIT_ID	" "$RUN/ctl/exact"):$(grep -c "^miss	$BIT_ID	" "$W/exact")" "$(( $(grep -c '^miss' "$W/exact") + 1 )):1:0"
  note "### each miss with its cause: case, limit or design, the cause, the module, its words"
  while IFS=$'\t' read -r f; do
    if t=$(awk -F '\t' -v i="$f" '$1 == i' "$CAUSES") && [ -n "$t" ]; then
      echo "#   $t"; check "$f: the module has the words" grep -q -F -e "$(cut -f5 <<<"$t")" "$(cut -f4 <<<"$t")"
    else finding "a miss of the second reference with no cause: $(grep "^miss	$f	" "$W/exact")"; fi
  done < <(awk -F '\t' '$1 == "miss" { print $2 }' "$W/exact")
  check "each cause's case is a miss" same "$(cut -f1 "$CAUSES" | sort | paste -sd' ')" "$(awk -F '\t' '$1 == "miss" { print $2 }' "$W/exact" | sort | paste -sd' ')"
}

lane_older() {
  local T=$RUN/t-older B=$RUN/base-tree now old e k want refused name moved v
  now=$T/release/calc-survey; old=$RUN/t-base/release/calc-survey
  mkdir "$RUN/older" "$B"; git archive "$PUSHED" | tar -x -C "$B"
  note "## the older case files, by calc-survey at ${PUSHED:0:7} and at the argument (specs/0075, what carries from part 1)"
  SHOW="CARGO_TARGET_DIR=<run>/t-older cargo build --locked --release -p calc-survey"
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
    moved=$(diff "$name.old" "$name.now" | grep '^>' | cut -c3- | cut -f1 | xargs); want=""
    [ "$k" != 0074 ] || want="covariance-p-9 covariance-s-6"
    check "$k: the values that move are ruling L 4's: ${want:-none}" same "$moved" "$want"; [ "$moved" = "$want" ] || finding "$k: an older value changed that no ruling names"
  done
  note "### the older name's cases beside Excel's recorded answers for the functions of the fix (ruling L 7)"
  python3 -I - "$RUN/older" records/logs/m12p4-excel >"$W/excel" <<'PY'
"""The answers of round*-results-cases12.txt for the functions the fix touches,
over the same formula, beside the value of each commit."""
import glob, re, sys
older, answers = sys.argv[1:]
def values(name):
    rows = (l.rstrip("\n").split("\t") for l in open(name))
    return {f[0]: (f[4], f[5], re.sub(r"\d+", "#", f[6])) for f in rows if len(f) > 6}
old, now = values(older + "/0068.old"), values(older + "/0068.now")
touched = re.compile(r"(stdevp?|varp?|intercept|correl|slope|subtotal|covariance)-")
read = first = last = 0
def same(a, kind, value):
    return a[0] == kind and (float(a[1]) == float(value) if kind == "n" else a[1] == value)
for path in sorted(glob.glob(answers + "/round*-results-cases12.txt")):
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if len(f) < 7 or not touched.match(f[0]) or f[0] not in old: continue
        if re.sub(r"\d+", "#", f[6]) != old[f[0]][2]: print("another formula", f[0]); continue
        a, b = same(old[f[0]], f[4], f[5]), same(now[f[0]], f[4], f[5])
        read += 1; first += a; last += b
        if not (a and b): print(f[0], "Excel", f[5], "39461a2", old[f[0]][1], "the argument", now[f[0]][1])
print(f"answers {read}, equal at 39461a2 {first}, equal at the argument {last}")
PY
  cat "$W/excel"
  check "44 answers, 41 equal at both commits" grep -q -x "answers 44, equal at 39461a2 41, equal at the argument 41" "$W/excel"
  awk -F '\t' -v OFS='\t' 'NR == 5 { $6 = $6 "1" } { print }' "$RUN/older/0068.old" >"$RUN/ctl/older"
  control "with one value changed in a copy the comparison fails, by one line" same "$(cmp -s "$RUN/ctl/older" "$RUN/older/0068.now"; echo $?):$(diff "$RUN/ctl/older" "$RUN/older/0068.now" | grep -c '^<')" 1:1
}

lane_size() {
  local w c x=$RUN/size k a b l
  note "## the evaluator's consumers, $I686, profile size, four commits in turn at one path (ruling T 5)"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  of() { awk -v k="$2" '$1 == k { print $2; f = 1 } END { if (!f) print 0 }' "$RUN/sizes-$1"; }
  for w in "start:$PUSHED" "part1:$CODE_BEFORE" "fixed:$FIX" "whole:$CODE"; do
    c=${w#*:}; k=${w%%:*}
    mkdir "$x" "$x/tree" "$x/out"; git archive "$c" | tar -x -C "$x/tree"
    echo "\$ bash consumers-four.sh <run>/size/tree <run>/size/out <run>/size/t  # $k, ${c:0:7}"
    bash "$RUN/consumers-four.sh" "$x/tree" "$x/out" "$x/t"; RC=$?
    check "$k: the four build" same "$RC:$(wc -l <"$x/out/sizes")" 0:4
    cat "$x/out/sizes"; cp "$x/out/sizes" "$RUN/sizes-$k"; rm -rf "$x"
    note "$k: recalculate not linked $(( $(of $k c-eval) - $(of $k c-lexer) )), linked $(( $(of $k c-recalc) - $(of $k c-edit) ))"
  done
  control "49 bytes off is not within the limit" not within $((SIZE_EVAL + 49)) $SIZE_EVAL $SIZE_LIMIT
  for w in "start:$SIZE_EVAL:$SIZE_RECALC" "whole:$WHOLE_EVAL:$WHOLE_RECALC"; do
    IFS=: read -r k a b <<<"$w"
    if within "$(( $(of $k c-eval) - $(of $k c-lexer) ))" "$a" $SIZE_LIMIT && within "$(( $(of $k c-recalc) - $(of $k c-edit) ))" "$b" $SIZE_LIMIT; then check "$k is within $SIZE_LIMIT of the recorded $a and $b" true
    else check "$k is within $SIZE_LIMIT of the recorded $a and $b" false; finding "$k: the sizes are not the recorded ones"; fi
  done
  for l in "P1's 24 over ${PUSHED:0:7}:part1:start" "the fix over P1:fixed:part1" "the 23 over the fix:whole:fixed" "all over ${PUSHED:0:7}:whole:start"; do
    IFS=: read -r l k c <<<"$l"
    note "$l: not linked $(( $(of "$k" c-eval) - $(of "$c" c-eval) - $(of "$k" c-lexer) + $(of "$c" c-lexer) )), linked $(( $(of "$k" c-recalc) - $(of "$c" c-recalc) - $(of "$k" c-edit) + $(of "$c" c-edit) ))"
  done
}

space_ok() { awk 'NR == 2 { ok = $1 != "tmpfs" && $2 >= 40 } END { exit !ok }' "$1"; }
drive_ok() { awk 'NR == 2 { ok = $1 == "/mnt/p" && $2 >= 42000 } END { exit !ok }' "$1"; } # the drive that holds the machine's image, MiB
private_paths() { grep -c -E -e "$HOME(/|\$)" -e '/(var/)?tmp/[A-Za-z0-9]' "$1"; } # the home directory, or a file under a temporary one
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local l a b c; local -A pid
  note "specs/0075 P3, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <drive> and <home> stand for RUN_DIR, <build>/m14p2-p3, <home>/.cache/emend-build, <home>/emend, the mount point of the drive that holds the image of this machine and the home directory"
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
  run "$W/drive" df -m --output=target,avail /mnt/p
  check "the drive that holds the machine's image has 42000 MiB free (ruling Q 5)" drive_ok "$W/drive"
  printf 'Mounted Avail\n/mnt/p 42000\n' >"$RUN/ctl/drive-1"; printf 'Mounted Avail\n/mnt/p 41999\n' >"$RUN/ctl/drive-2"; printf 'Mounted Avail\n/ 99999\n' >"$RUN/ctl/drive-3"
  control "a planted drive with 42000 passes that" drive_ok "$RUN/ctl/drive-1"
  control "a planted drive with 41999 fails it" not drive_ok "$RUN/ctl/drive-2"
  control "a drive that is not mounted fails it" not drive_ok "$RUN/ctl/drive-3"
  if ! space_ok "$W/df" || ! drive_ok "$W/drive"; then note "stopped before the lanes: no space"
  elif commits; then
    for l in $LANES; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in $LANES; do wait "${pid[$l]}"; done
    for l in $LANES; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-* "$RUN"/base-tree "$RUN"/size "$RUN"/temporary
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$REPO#<repo>#g" -e "s#/mnt/p#<drive>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#     # e: no x\n' >"$RUN/ctl/tally"
{ control "the tally of a planted log is 2 1 1" same "$(tally "$RUN/ctl/tally")" "2 1 1"
  check "no home path and no temporary path in the log" same "$(private_paths "$RUN/run.log")" 0
  check "the drive's mount point is not in the log (ruling T 3)" same "$(grep -c -F "$(printf "/%s/" mnt)" "$RUN/run.log")" 0
  printf 'a %s/x\nb /%s/x\nc /var/%s/x\nd <home>/x\n' "$HOME" tmp tmp >"$RUN/ctl/paths"
  control "the same count over a planted text of three such lines and a clean one is 3" same "$(private_paths "$RUN/ctl/paths")" 3; } >>"$RUN/run.log"
read -r a b c <<<"$(tally "$RUN/run.log")"
rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/run.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/run.log"
exit "$rc"
