#!/usr/bin/env bash
# Milestone 12 part 4, round 3's differences
# (specs/0071-excel-check-and-release-0-4-0.md, planning's ruling O): the
# driver, made from round 3's (records/logs/m12p4-p2-r3/m12p4-r3-run.sh),
# whose environment, gate, tests, budget and size sections it keeps. It
# checks the chain from round 3's code commit: round 3's record, the three
# doc commits with specs/0071's sha256, and ruling O's seven commits, each
# with its files. It runs the gate, the tests on both targets, the core's
# budget and emend-calc's two sizes, and reads the results files of rounds
# 1, 2 and 3 again, per cases file, with today's emend-calc. Ruling O 10
# names no other part, so round 3's counts over the 39, its LibreOffice
# run, its route without Excel and its stage are not here.
#
# Usage: RUN_DIR=<dir> bash m12p4-p3-run.sh <dry|run> <code commit>
#
# RUN_DIR must not exist and must be under the phase directory. <code
# commit> must be HEAD with the tree clean. Three lanes run side by side,
# each with its own build directory under RUN_DIR and a third of the cores:
# the gate and the tests; the sizes; the reread. Each writes a file, and the
# files are put into the log one after another, whole. The build
# directories are removed last. The script changes no file of the
# repository, reads no corpus workbook, and reads the stages of the three
# rounds without changing them. The mode is printed alone: a dry run and a
# logged run do the same.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output and nothing else, except where a line says the
# output went to a file; every line the script itself prints begins "# ".
# A check prints "# <what>: as-expected" or "# <what>: no"; a control
# "# control: <what>: ..."; a result that is not a failure of the run
# prints "# FINDING: ...". The roots <target-root>, <size-root>,
# <reread-root>, <run>, <phase>, <build>, <repo>, <work> and <home> stand in for the
# paths. The home-path check reads the whole log once it is written and its
# count is the log's last line.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m12p4-p3-run.sh <dry|run> <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp diff env bash cargo rustc rustup find df rm size cp comm nproc"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly BUILD=$HOME/.cache/emend-build
readonly PHASE=$BUILD/m12p4-p3
readonly WORK=$HOME/emend-testing/work
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly RT=$RUN/reread-target
readonly W=$RUN/work
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# main as pushed; round 3's code commit, the base of this chain, and its
# record; the doc commits after it (round 3 verified, rulings N and O) with
# specs/0071's sha256 (planning's messages), and ROADMAP.md's in the first.
readonly PUSHED=6f23cdd5033b986a6c17baca896d732e1b6a1f19
readonly SPEC=specs/0071-excel-check-and-release-0-4-0.md
readonly R3_CODE=2bc2757
readonly R3_RECORD=3eacd82
readonly DOCS="ad99fe4:fdc76778d4314983022bbce0f1101c20d02707423766d01455e8ae1f8e4b8263 9e75cf0:201f7ff4d27771d14c6336cb7847077966c9126bada6229c269c7e9a60122f7c a670e73:66e59db890e5d25fe24bc392fda4b9347890cde68472ab44fe793c137310915f"
readonly ROADMAPS="ad99fe4:bf1f1dc0a7f65a16c090202bd7b279a31e43a50cd86832c388ee5d1710444574"
readonly DOC_O=a670e73
readonly AHEAD=57
readonly AFTER=11
# Ruling O's seven commits, O 1 to O 7 in order, with the files each holds.
readonly EV=crates/emend-calc/src/eval
readonly CSV=tools/calc-survey
readonly SEVEN="6d43e2c:$EV/math.rs,$EV/math/tests.rs 8634cda:$EV/text.rs,$EV/text/tests.rs c436468:$EV/financial.rs,$EV/financial/tests.rs 9d61e1d:$EV/financial.rs,$EV/financial/tests.rs 393d992:$EV/criteria.rs,$EV/text.rs,$EV/text/tests.rs f37eedb:$EV/lookup.rs,$EV/lookup/tests.rs db93d17:$EV/database.rs,$EV/database/tests.rs"
# The three rounds: the stage, its results file's sha256, and where each
# cases file is taken from (a commit and a path).
readonly R1=$WORK/excel-check-m12-2026-12-19
readonly R1_SHA=79c6f4fe22649490d2fc5749e3666d774b87141b697ccd1bb8e7ba79a515b5df
readonly R2=$WORK/excel-check-m12-2026-12-22-r2
readonly R2_SHA=3ff5ed95fd85954a7f000be6644ea66bd17ddce11b58cbed66d5f0f45803cf19
readonly R3=$WORK/excel-check-m12-2026-12-23-r3
readonly R3_SHA=35febe58cb1562e80da2186e4da3cec5e9f9b8cd2a0902d1cbf14ee83a3a0ac9
declare -rA CASES_AT=([1:0068]="698839a:$CSV/cases/0068.txt" [1:0069]="698839a:$CSV/cases/0069.txt" [1:0070]="698839a:$CSV/cases/0070.txt" [2:0068r2]="adaa354:records/logs/m12p4-p2-r2/cases-0068r2.txt" [2:0069]="6c477ab:$CSV/cases/0069.txt" [2:0070]="6c477ab:$CSV/cases/0070.txt" [3:0068r3]="3eacd82:records/logs/m12p4-p2-r3/cases-0068r3.txt" [3:0069r3]="3eacd82:records/logs/m12p4-p2-r3/cases-0069r3.txt" [3:0070r3]="3eacd82:records/logs/m12p4-p2-r3/cases-0070r3.txt")
# The same comparison before ruling O's commits, with emend-calc as at
# 2bc2757: rounds 1 and 2 from round 3's logged run, round 3 from the
# comparison ruling O was read from. Each with its sha256.
readonly LOGGED=$BUILD/m12p4-p2-r3/logged
readonly READ3=$BUILD/m12p4-p2-r3-excel
declare -rA BEFORE=([1:0068]="$LOGGED/round1/excel-0068.txt" [2:0068r2]="$LOGGED/round2/excel-0068r2.txt" [2:0069]="$LOGGED/round2/excel-0069.txt" [2:0070]="$LOGGED/round2/excel-0070.txt" [3:0068r3]="$READ3/part-0068r3.txt" [3:0069r3]="$READ3/part-0069r3.txt" [3:0070r3]="$READ3/part-0070r3.txt")
declare -rA BEFORE_SHA=([1:0068]=5c488b3916d75571948d9b350a82bed15e327a55173d32c7acd392709f7b3e87 [2:0068r2]=0d935a4f99b69b2a0dad54c0054c266bd506b5b7f0bc4c0b7ec2f28b965a70b5 [2:0069]=d1016505243a0bf49115e8dd0f6f82af21ff1e3ccedef434f74a70314e867597 [2:0070]=c7b65af63efd62f4a0b4c52ad630121a55e321bd88fc1175c9295fd1dc968f8d [3:0068r3]=eb80406ba166c540fca62a5a9372f0cab29a94207a32fbbad8eaf519091bbf9b [3:0069r3]=d939e242d840046794b8f23be752fd659ae0ef975befc8058974103d7352b0a4 [3:0070r3]=83ec19a4bb50a54af672ab6767a85913e86cea248fbdaac082816e1d396f91ca)
# What each reads now: read agree differ refused. Round 1's 0068 and round
# 2's 0070 as before; mround-19 and rept-7 of round 2 agree; round 3 less
# the four of ruling O 8, with its three refusals.
declare -rA WANT=([1:0068]="387 385 0 0" [2:0068r2]="41 39 0 0" [2:0069]="285 269 0 14" [2:0070]="136 104 21 9" [3:0068r3]="20 18 0 0" [3:0069r3]="30 25 0 3" [3:0070r3]="22 16 4 0")
declare -rA DIFFER3=([0068r3]="" [0069r3]="" [0070r3]="nper-2 ppmt-2 pv-2 rate-6 ")
declare -rA REFUSED3=([0068r3]="" [0069r3]="mid-9 replace-10 timevalue-6 " [0070r3]="")
# The core's budget: records/logs/m12p3-p3/run.log (456344).
readonly BUDGET_WANT=456344
# The tests: emend-calc's 351 of round 3 and the one MROUND's commit adds;
# calc-survey's 149, 31 in the cases module, and ref-survey's 31, untouched.
readonly CALC_TESTS=352
readonly CALC_MODS="eval:34 eval::aggregate:22 eval::area:7 eval::criteria:11 eval::database:20 eval::dates:39 eval::financial:16 eval::functions:17 eval::information:9 eval::lookup:22 eval::math:15 eval::names:17 eval::numeric:9 eval::statistics:7 eval::table:6 eval::text:27 graph:18 parser:17 recalc:29 value:10"
readonly TOOL_TESTS=149
readonly CASES_TESTS=31
readonly SURVEY_TESTS=31
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
# The trailer.
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly CONSUMERS_SRC=$REPO/records/logs/m11p6-p4/m11p6-p4-run.sh
# The sizes round 3 measured (records/logs/m12p4-p2-r3/run.log lines 2800
# and 2801).
readonly CALC_EVAL_WAS=330900
readonly CALC_RECALC_WAS=479628
# Each lane's share of the cores.
CARGO_BUILD_JOBS=$(( ($(nproc) + 2) / 3 ))
export CARGO_BUILD_JOBS

FAILS=0
OKS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
sub() { ( eval "$1" ); }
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
# quiet: as run, but stdout kept in the file and stderr in <file>.err, not
# printed.
quiet() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  note "(output to a file, not printed)"
  "$@" >"$f" 2>"$f.err"
  RC=$?
  SHOW=""
}
SHOW=""
EMDASH=$(printf '\342\200\224')
blob_sha() { git show "$1:$2" | sha256sum | cut -d' ' -f1; }
names_of() { git show --name-only --format= "$1" | sort | tr '\n' ' '; }
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }
# message_ok <message> [<trailer>]
message_ok() {
  local m=$1 want=${2:-$COAUTH} last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  [ "$(printf "%s\n" "$last" | grep -c -x -F "$want")" = 1 ] || return 1
  [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$want" ] || return 1
  ! printf "%s\n" "$m" | grep -q -i -E "^Claude-Session:"
}

env_check() {
  note "## the environment"
  SHOW="df -B1 --output=avail <phase>"
  run "$W/free" df -B1 --output=avail "$PHASE"
  local free
  free=$(tail -n 1 "$W/free" | tr -d ' ')
  digits "$free" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under 40 GiB"
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building"; return 1; fi
  ok "at least 40 GiB free before building"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; return 1; fi
  ok "ANTHROPIC_API_KEY is unset"
  local v
  for v in CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_CRATES_IO_TOKEN; do
    if [ -n "${!v+set}" ]; then bad "$v is absent"; else ok "$v is absent"; fi
  done
  run "$W/rustup" rustup --version
  run "$W/rustc" rustc --version
  check "rustc is the pinned 1.98.1 (rust-toolchain.toml)" grep -q -E '^rustc 1\.98\.1 ' "$W/rustc"
}

commits() {
  note "## the commits"
  local code d c sha files want prev
  code=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  CODE=$code
  run "$W/log" git log --format='%H %P %s' "$R3_CODE..$CODE"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  check "the argument is HEAD" same "$(git rev-parse HEAD)" "$CODE"
  [ "$(git rev-parse HEAD)" = "$CODE" ] && [ ! -s "$W/status" ] || return 1
  check "${PUSHED:0:7} is $AHEAD commits behind the code commit, none of them a merge" sub 'same "$(git rev-list --count "$PUSHED..$CODE")" "$AHEAD" && same "$(git rev-list --min-parents=2 --count "$PUSHED..$CODE")" 0'
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is ${PUSHED:0:7}: nothing is pushed" same "$(cat "$W/remote")" "$PUSHED"
  check "each of the $AFTER messages after $R3_CODE is ASCII alone with one trailer, the Co-Authored-By line, and no Claude-Session line" sub '
    same "$(git rev-list --count "$R3_CODE..$CODE")" "$AFTER" || exit 1
    for c in $(git rev-list "$R3_CODE..$CODE"); do message_ok "$(git log -1 --format=%B "$c")" || exit 1; done'
  accept "the same test over a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  check "round 3's record $R3_RECORD holds its record's directory alone, its parent $R3_CODE" sub 'not grep -q -v -E "^records/logs/m12p4-p2-r3/" <(git show --name-only --format= "$R3_RECORD") && same "$(git rev-parse "$R3_RECORD^1")" "$(git rev-parse "$R3_CODE")"'
  prev=$R3_RECORD
  for d in $DOCS; do
    c=${d%%:*}; sha=${d##*:}; want="$SPEC "; case "$ROADMAPS" in *"$c:"*) want="ROADMAP.md $SPEC " ;; esac
    check "the doc commit $c holds exactly $want, specs/0071 with planning's sha256 ${sha:0:8}..., its parent $prev" sub 'same "$(names_of "$c")" "$want" && same "$(blob_sha "$c" "$SPEC")" "$sha" && same "$(git rev-parse "$c^1")" "$(git rev-parse "$prev")"'
    prev=$c
  done
  for d in $ROADMAPS; do
    check "ROADMAP.md at ${d%%:*} has planning's sha256" same "$(blob_sha "${d%%:*}" ROADMAP.md)" "${d##*:}"
  done
  check "the last doc commit is ruling O's, $DOC_O" same "$prev" "$DOC_O"
  for d in $SEVEN; do
    c=${d%%:*}; files="$(echo "${d##*:}" | tr ',' ' ') "
    check "the commit $c holds exactly $files, its parent $prev" sub 'same "$(names_of "$c")" "$files" && same "$(git rev-parse "$c^1")" "$(git rev-parse "$prev")"'
    prev=$c
  done
  check "they are seven" same "$(echo $SEVEN | wc -w | tr -d ' ')" 7
  check "the last of them is the code commit" same "$(git rev-parse "$prev")" "$CODE"
  SHOW="git diff --name-only $DOC_O $CODE"
  run "$W/changed" git diff --name-only "$DOC_O" "$CODE"
  check "every file changed is under $EV: no manifest, no lock file, not the core, the tool or its case files" not grep -q -v -E "^$EV/" "$W/changed"
  SHOW="git grep -n -E 'unsafe' $CODE -- <the files changed>"
  # shellcheck disable=SC2046
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- $(cat "$W/changed")
  check "no mention of unsafe in the files changed" same "$(wc -c <"$W/unsafe" | tr -d ' ')" 0
  check "no U+2014 and no byte outside printable ASCII, tab and newline in the files changed since round 3's code commit, its record apart" sub '
    for f in $(git diff --name-only "$R3_CODE" "$CODE" | grep -v "^records/"); do
      git show "$CODE:$f" >"$W/blob" || exit 1
      [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1
      [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1
    done'
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
}

gate() {
  note "## the gate, both targets: steps 1 to 8 (--ci) and step 9 (--only privacy), side by side"
  local ppid prc
  scripts/check.sh --only privacy >"$W/gate-privacy" 2>&1 &
  ppid=$!
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh --ci"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh --ci
  check "steps 1 to 8 exit 0" same "$RC" 0
  wait "$ppid"; prc=$?
  echo "\$ scripts/check.sh --only privacy"
  cat "$W/gate-privacy"
  check "step 9, privacy, exits 0" same "$prc" 0
  check "the gate printed PASS once for each of its nine steps" same "$(cat "$W/gate" "$W/gate-privacy" | grep -E "$PASS_RE" | awk '{ print $2 }' | sort -u | wc -l | tr -d ' ')" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -E "$PASS_RE" "$RUN/ctl-gate" | awk '{ print $2 }' | sort -u | wc -l | tr -d ' ')" 3
  SHOW="CARGO_TARGET_DIR=<target-root> cargo tree --locked -p emend-calc -e normal --depth 1 --prefix none"
  run "$W/tree" env CARGO_TARGET_DIR="$TR" cargo tree --locked -p emend-calc -e normal --depth 1 --prefix none
  check "emend-calc depends on emend alone" sub 'same "$RC" 0 && same "$(sed -n "2,\$p" "$W/tree" | sed "/^$/d" | cut -d" " -f1 | tr "\n" " ")" "emend "'
}

passed() { awk '/^test result: ok\./ { s += $4 } END { print s + 0 }' "$1"; }
failed_any() { grep -q -E '^test result: FAILED|^error' "$1"; }

tests() {
  note "## the tests on both targets"
  local spec label want args tgt f m mod n
  for tgt in host "$I686"; do
    for spec in "emend-calc|$CALC_TESTS|-p emend-calc --lib" "calc-survey|$TOOL_TESTS|-p calc-survey" "ref-survey|$SURVEY_TESTS|-p ref-survey"; do
      label=${spec%%|*}; want=${spec#*|}; want=${want%%|*}; args=${spec##*|}
      f="$W/test-$label-$tgt"
      if [ "$tgt" = host ]; then
        SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked $args"
        # shellcheck disable=SC2086
        run "$f" env CARGO_TARGET_DIR="$TR" cargo test --locked $args
      else
        SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked --target $I686 $args"
        # shellcheck disable=SC2086
        run "$f" env CARGO_TARGET_DIR="$TR" cargo test --locked --target "$I686" $args
      fi
      check "$label's tests on $tgt pass, $want of them" sub 'same "$RC" 0 && not failed_any "$f" && same "$(passed "$f")" "$want"'
    done
    check "calc-survey on $tgt: the cases module ran $CASES_TESTS tests, each ok" same "$(grep -c -E "^test cases::tests::[a-z0-9_]+ \.\.\. ok$" "$W/test-calc-survey-$tgt")" "$CASES_TESTS"
    f="$W/test-emend-calc-$tgt"
    for m in $CALC_MODS; do
      mod=${m%:*}; n=${m##*:}
      check "emend-calc on $tgt: module $mod ran $n tests, each ok" same "$(grep -c -E "^test ${mod}::(tests::)?[a-z0-9_]+ \.\.\. ok$" "$f")" "$n"
    done
  done
  printf 'test result: ok. 5 passed; 0 failed\ntest result: ok. 2 passed; 0 failed\n' >"$RUN/ctl-passed"
  accept "the passed count over a planted output of two result lines is 7" same "$(passed "$RUN/ctl-passed")" 7
  printf 'test eval::tests::a ... ok\ntest eval::aggregate::tests::b ... ok\ntest eval::tests::c ... FAILED\n' >"$RUN/ctl-mod"
  accept "the module count over a planted output counts eval's ok line alone (1), not its submodule's or a failed one" same "$(grep -c -E "^test eval::(tests::)?[a-z0-9_]+ \.\.\. ok$" "$RUN/ctl-mod")" 1
}

sizes() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
    # shellcheck disable=SC2086
    set -- $b; label=$1; bin=$2; feat=$3
    SHOW="CARGO_TARGET_DIR=<size-root> cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
    run "$W/build-$label" env CARGO_TARGET_DIR="$SR" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    check "the $label build exits 0 with no warning" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$label")" 0'
    SHOW="size -A <size-root>/$I686/size/$bin"
    run "$W/size-$label" size -A "$SR/$I686/size/$bin"
    f="$W/size-$label"; SECT[$label]=$(total_of "$f")
    check "the $label figure was read (digits) and the binary is stripped" sub 'digits "${SECT[$label]}" && same "$(unstripped_of "$f")" 0'
  done
  printf 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n' >"$RUN/ctl-size"
  accept "the readers take exactly 12345 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 1"
  BUDGET=$(( ${SECT[format]:-0} - ${SECT[zipxml]:-0} ))
  note "the budget: probe-emend-format-write-xml ${SECT[format]} - probe-zip-xml ${SECT[zipxml]} = $BUDGET"
  check "the core's budget is unchanged at $BUDGET_WANT" same "$BUDGET" "$BUDGET_WANT"
}

calc_sizes() {
  note "## the size of emend-calc's consumers (the spec's Size, ruling I 7), $I686, profile size, section bytes"
  local CP=$RUN/consumers b bin feat key
  mkdir -p "$CP/src" "$RUN/size"
  cp "$REPO/Cargo.lock" "$CP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$CP/rust-toolchain.toml"
  cat >"$CP/Cargo.toml" <<EOT
[package]
name = "p4-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$REPO/crates/emend" }
emend-calc = { path = "$REPO/crates/emend-calc", optional = true }

[features]
refs = ["emend/refs"]
calc = ["emend/refs", "dep:emend-calc"]

[[bin]]
name = "lexer"
path = "src/lexer.rs"
required-features = ["refs"]

[[bin]]
name = "eval"
path = "src/eval.rs"
required-features = ["calc"]

[[bin]]
name = "edit"
path = "src/edit.rs"
required-features = ["refs"]

[[bin]]
name = "recalc"
path = "src/recalc.rs"
required-features = ["calc"]

EOT
  sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml" >>"$CP/Cargo.toml"
  sed -n '/^  cat >"$CP\/src\/lexer.rs" <<.EOF.$/,/^EOF$/p' "$CONSUMERS_SRC" | sed '1d;$d' >"$CP/src/lexer.rs"
  sed -n '/^  cat >"$CP\/src\/eval.rs" <<.EOF.$/,/^EOF$/p' "$CONSUMERS_SRC" | sed '1d;$d' >"$CP/src/eval.rs"
  sed -n '/^  cat >"$CP\/src\/edit.rs" <<.EOF.$/,/^EOF$/p' "$CONSUMERS_SRC" | sed '1d;$d' >"$CP/src/edit.rs"
  sed -n '/^  cat >"$CP\/src\/recalc.rs" <<.EOF.$/,/^EOF$/p' "$CONSUMERS_SRC" | sed '1d;$d' >"$CP/src/recalc.rs"
  note "the four consumers' sources are taken from records/logs/m11p6-p4/m11p6-p4-run.sh, as specs/0069 P4 took them for the figures they are set beside; the manifest, as written into <run>/consumers:"
  sed -e "s#$REPO#<repo>#g" "$CP/Cargo.toml" | sed 's/^/#     /'
  local s
  for s in lexer eval edit recalc; do
    check "src/$s.rs was taken (not empty)" [ -s "$CP/src/$s.rs" ]
    note "src/$s.rs:"; sed 's/^/#     /' "$CP/src/$s.rs"
  done
  for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do
    # shellcheck disable=SC2086
    set -- $b; key=$1; bin=$2; feat=$3
    SHOW="(cd <run>/consumers && CARGO_TARGET_DIR=<size-root>/consumers-$key cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
    run "$W/build-$key" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$CP" "$SR/consumers-$key" "$bin" "$I686" "$feat"
    check "the $key consumer builds (exit 0, no warning)" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$key")" 0'
    cp "$SR/consumers-$key/$I686/size/$bin" "$RUN/size/$key" 2>/dev/null
    SHOW="size -A <run>/size/$key"
    run "$W/size-$key" size -A "$RUN/size/$key"
    SECT[$key]=$(total_of "$W/size-$key")
    check "the $key figure was read (digits) and the binary is stripped" sub 'digits "${SECT[$key]:-x}" && same "$(unstripped_of "$W/size-$key")" 0'
  done
  pairs() { awk '/^name = /{n=$3} /^version = /{print n, $3}' "$1" | sort; }
  SHOW="comm -23 <the consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs" comm -23 <(pairs "$CP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the consumers use is at the repository's locked version (the one other pair is p4-size)" same "$(cat "$W/lock-pairs")" '"p4-size" "0.0.0"'
  SHOW="<run>/size/c-eval '1+2&\"x\"'"
  run "$W/eval-run" "$RUN/size/c-eval" '1+2&"x"'
  check "the i686 evaluator consumer runs: the text's length 7 and the value 3x" same "$RC:$(tr '\n' ' ' <"$W/eval-run")" "0:7 3x "
  SHOW="<run>/size/c-recalc 2 4"
  run "$W/recalc-run" "$RUN/size/c-recalc" 2 4
  check "the i686 recalc consumer runs the public call: one cell written, none unchanged, 12, the flag untouched" same "$RC:$(tr '\n' ' ' <"$W/recalc-run")" "0:1 0 Number(12.0) untouched "
  local ev=$(( ${SECT[c-eval]:-0} - ${SECT[c-lexer]:-0} )) rc=$(( ${SECT[c-recalc]:-0} - ${SECT[c-edit]:-0} ))
  note "emend-calc over emend with refs, without the call recalculate: eval consumer ${SECT[c-eval]:-0} - lexer consumer ${SECT[c-lexer]:-0} = $ev; round 3 $CALC_EVAL_WAS (records/logs/m12p4-p2-r3/run.log line 2800); change $(( ev - CALC_EVAL_WAS ))"
  note "emend-calc over emend with refs, with recalculate: recalc consumer ${SECT[c-recalc]:-0} - edit consumer ${SECT[c-edit]:-0} = $rc; round 3 $CALC_RECALC_WAS (line 2801); change $(( rc - CALC_RECALC_WAS ))"
  check "both figures were measured (digits, above 0)" sub '[ "$ev" -gt 0 ] && [ "$rc" -gt 0 ]'
}

# A compare output's summary value.
summ() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
# The counts that must be 0 for a comparison to be whole, beside the stale
# count (ruling A 1).
zeros() { echo "$(summ "$1" stale) $(summ "$1" not_read) $(summ "$1" mismatched) $(summ "$1" not_reported) $(summ "$1" cases_missing)"; }

# states <cases file> <comparison output>: each case but the controls, with
# its state: differ, refused, not_read, stale, mismatched, not_sent or
# agree.
states() {
  awk -F '\t' 'NR == FNR { if ($1 ~ /^(differ|refused|not_read|stale|mismatched|not_sent)$/) s[$2] = $1; next }
    /^#/ || $1 ~ /^ctl-/ { next } { print $1 "\t" (($1 in s) ? s[$1] : "agree") }' "$2" "$1"
}
# lost <before> <now>: the cases that agreed before and do not now, sorted.
lost() { awk -F '\t' 'NR == FNR { b[$1] = $2; next } b[$1] == "agree" && $2 != "agree" { print $1 }' "$1" "$2" | sort | tr '\n' ' '; }
of_state() { awk -F '\t' -v s="$2" '$2 == s { print $1 }' "$1" | sort | tr '\n' ' '; }

reread() {
  note "## the results of rounds 1, 2 and 3 again, per cases file, with today's emend-calc (ruling O 10)"
  local cs=$RT/release/calc-survey r f k dir sha at x n rc a d q
  mkdir -p "$RUN/reread"
  SHOW="CARGO_TARGET_DIR=<reread-root> cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$RT" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  for r in 1 2 3; do
    case $r in 1) dir=$R1; sha=$R1_SHA ;; 2) dir=$R2; sha=$R2_SHA ;; 3) dir=$R3; sha=$R3_SHA ;; esac
    note "### round $r"
    SHOW="sha256sum <work>/${dir##*/}/results-cases12.txt"
    run "$W/results-sha-$r" sha256sum "$dir/results-cases12.txt"
    check "round $r's results file is the one planning read" same "$(cut -d' ' -f1 "$W/results-sha-$r")" "$sha"
    for f in 0068 0068r2 0068r3 0069 0069r3 0070 0070r3; do
      k=$r:$f; at=${CASES_AT[$k]:-}; [ -n "$at" ] || continue
      x=$RUN/reread/r$r-$f
      git show "$at" >"$x.cases"
      n=$(grep -c -v -E '^#' "$x.cases")
      SHOW="<reread-root>/release/calc-survey --cases-excel <${at}> <work>/${dir##*/}/files/cases-$f.xlsx cases-$f.xlsx <work>/${dir##*/}/results-cases12.txt (its summary, differ, refused and stale lines below)"
      quiet "$x.txt" "$cs" --cases-excel "$x.cases" "$dir/files/cases-$f.xlsx" "cases-$f.xlsx" "$dir/results-cases12.txt"
      rc=$RC
      grep -E '^(summary|differ|refused|stale)	' "$x.txt"
      if [ -z "${WANT[$k]:-}" ]; then
        check "round $r, $f: not whole (exit 1), its $n open-error lines each not_read, none mismatched, as before" same "$rc:$(summ "$x.txt" not_read):$(summ "$x.txt" mismatched):$(grep -c -E '^not_read	.*	open-error: Unable to get the Open property' "$x.txt")" "1:$n:0:$n"
        continue
      fi
      check "round $r, $f: whole (exit 0, nothing on stderr); stale, not read, mismatched, not reported and missing each 0; both controls right" same "$rc:$(wc -c <"$x.txt.err" | tr -d ' '):$(zeros "$x.txt"):$(summ "$x.txt" controls_right)" "0:0:0 0 0 0 0:2"
      check "round $r, $f: read, agree, differ and refused are ${WANT[$k]}" same "$(summ "$x.txt" cases_read) $(summ "$x.txt" agree) $(summ "$x.txt" differ) $(summ "$x.txt" refused)" "${WANT[$k]}"
      check "round $r, $f: the comparison before ruling O's commits is the one pinned (sha256 ${BEFORE_SHA[$k]:0:8}...)" same "$(sha256sum <"${BEFORE[$k]}" | cut -d' ' -f1)" "${BEFORE_SHA[$k]}"
      states "$x.cases" "${BEFORE[$k]}" >"$x.before"; states "$x.cases" "$x.txt" >"$x.now"
      check "round $r, $f: the states read are the summary's (agree, differ, refused), before and now" same "$(for q in before now; do for a in agree differ refused; do grep -c -E "	$a\$" "$x.$q"; done; done | tr '\n' ' ')" "$(for q in "${BEFORE[$k]}" "$x.txt"; do for a in agree differ refused; do summ "$q" $a; done; done | tr '\n' ' ')"
      note "round $r, $f: agree now and not before: $(lost "$x.now" "$x.before")"
      check "round $r, $f: no case that agreed before differs or is refused now" same "$(lost "$x.before" "$x.now")" ""
      if [ "$r" = 3 ]; then
        check "round 3, $f: the differences are ruling O 8's: ${DIFFER3[$f]:-none}" same "$(of_state "$x.now" differ)" "${DIFFER3[$f]}"
        check "round 3, $f: the refusals are ruling O 8's: ${REFUSED3[$f]:-none}" same "$(of_state "$x.now" refused)" "${REFUSED3[$f]}"
      fi
    done
  done
  accept "the test for a lost agreement, with now and before exchanged over round 3's 0069r3, finds the three ruling O changed" same "$(lost "$RUN/reread/r3-0069r3.now" "$RUN/reread/r3-0069r3.before")" "address-15 rept-12 search-14 "
}

remove_targets() {
  local d
  for d in "$TR" "$SR" "$RT"; do [ -e "$d" ] && rm -rf "$d"; done
  if [ -e "$TR" ] || [ -e "$SR" ] || [ -e "$RT" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M12 part 4 run log of round 3's differences ($SPEC; planning's ruling O)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, <size-root> for <run>/size-target and <reread-root> for <run>/reread-target, the three lanes' build directories"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <build>/m12p4-p3, the phase's directory"
  note "root: <build> stands for <home>/.cache/emend-build, the phases' directories"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <work> stands for <home>/emend-testing/work, where the three rounds' stages are"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m12p4-p3-run.sh $MODE $AT_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "cargo's jobs in each lane: $CARGO_BUILD_JOBS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

# The checks of the parts that write their own file, by their lines: as
# expected, not as expected, FINDING.
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

lane_tests() { gate; tests; }
lane_sizes() { sizes; calc_sizes; }
lane_reread() { reread; }

main() {
  local l p a b c rc=0
  local -A pid
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  note "## three lanes, side by side: the gate and the tests; the sizes; the reread. The output of each follows, whole."
  for l in tests sizes reread; do
    { "lane_$l"; note "lane $l ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 &
    pid[$l]=$!
  done
  for l in tests sizes reread; do wait "${pid[$l]}"; done
  for l in tests sizes reread; do
    cat "$W/lane-$l"
    check "the lane $l ran to its end" grep -q -E "^# lane $l ended " "$W/lane-$l"
    read -r a b c <<<"$(tally "$W/lane-$l")"
    note "lane $l: as expected $a, not as expected $b, FINDING $c"
    OKS=$((OKS + a)); FAILS=$((FAILS + b)); FINDINGS=$((FINDINGS + c))
  done
  printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#   e: no x\n' >"$RUN/ctl-tally"
  accept "the tally of a planted lane is 2 as expected, 1 not, 1 FINDING" same "$(tally "$RUN/ctl-tally")" "2 1 1"
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "FINDING lines: $FINDINGS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] || rc=1
  remove_targets
  return "$rc"
}

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RT#<reread-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$WORK#<work>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
