#!/usr/bin/env bash
# Milestone 12 part 4, round 3's differences
# (specs/0071-excel-check-and-release-0-4-0.md, planning's rulings O and P): the
# driver, made from round 3's (records/logs/m12p4-p2-r3/m12p4-r3-run.sh),
# whose sections it keeps but for the stage (ruling P 5). It checks the
# chain from round 3's code commit: round 3's record, the three doc commits
# with specs/0071's sha256, ruling O's seven commits, ruling P's doc commit
# and its comments commit, and ruling Q's doc commit, each with its files. It runs the gate, the tests
# on both targets, the core's budget and emend-calc's two sizes; the counts
# over the 39; the LibreOffice reference run of the three case files, each
# case's state beside round 3's logged run; the results files of rounds 1,
# 2 and 3 again, per cases file, with today's emend-calc; and round 3's
# route without Excel. Dry run 1's driver had not the 39, LibreOffice or
# the route.
#
# Usage: RUN_DIR=<dir> bash m12p4-p3-run.sh <dry|run> <code commit>
#
# RUN_DIR must not exist and must be under the phase directory. <code
# commit> must be HEAD with the tree clean. Four lanes run side by side: the
# gate's first eight steps and the tests; its ninth step, privacy; the
# sizes; the survey (the 39, LibreOffice, the reread and the route). The
# three that build have each a build directory under RUN_DIR and a third of
# the cores. Each lane writes a file, and the files are put into the log one
# after another, whole. The build directories are removed last. The script
# changes no file of the repository and reads the stages of the three
# rounds without changing them. The mode is printed alone: a dry run and a
# logged run do the same.
#
# The corpus is read by calc-survey --whole alone. The script counts the
# corpus directory's files with find | wc -l and never prints a file name;
# --whole's output goes to a file, and the log prints its sha256, its
# summary lines and counts alone. Every value the cases print is a case's,
# and fictional.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output and nothing else, except where a line says the
# output went to a file; every line the script itself prints begins "# ".
# A check prints "# <what>: as-expected" or "# <what>: no"; a control
# "# control: <what>: ..."; a result that is not a failure of the run
# prints "# FINDING: ...". The roots <target-root>, <size-root>,
# <reread-root>, <run>, <phase>, <build>, <repo>, <corpus>, <work>
# and <home> stand in for the paths. The home-path check reads the whole log once it is written and its
# count is the log's last line.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m12p4-p3-run.sh <dry|run> <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ]; }; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp diff env bash cargo rustc rustup find df rm size podman timeout cp comm python3 nproc"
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
readonly CORPUS=$HOME/emend-testing/corpus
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

readonly EV=crates/emend-calc/src/eval
readonly CSV=tools/calc-survey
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
readonly AHEAD=60
readonly AFTER=14
# Ruling P: its doc commit, and the commit of its item 3.
readonly DOC_P=a85f985
readonly DOC_P_SHA=9b1b4a56d3be18653734b2be2eaada4d73645ae065081859516c79c366f1a211
# Ruling Q: its doc commit, the code commit of the logged run.
readonly DOC_Q=998594b
readonly DOC_Q_SHA=4011f5c648a4f2145afa17af5c053851b0dce95abd3f290fbccefa075b34cb41
readonly COMMENTS="293dbfe:$EV/database.rs,$EV/financial.rs"
# Ruling O's seven commits, O 1 to O 7 in order, with the files each holds.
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
# The three case files; the lines of each; round 3's logged LibreOffice run
# (agree differ refused; records/logs/m12p4-p2-r3/run.log), its output with
# its sha256; and what ruling O moves against it, worked out from that
# output before any run on this code: the eight MROUND halves Excel rounded
# up, rept-7, rept-12 and dsum-14 come to LibreOffice's value; search-14
# and pv-9 leave it.
readonly FILES="0068 0069 0070"
declare -rA WANT_LINES=([0068]=432 [0069]=301 [0070]=146)
declare -rA WAS_LO=([0068]="336 94 0" [0069]="227 58 14" [0070]="85 50 9")
declare -rA WAS_LO_SHA=([0068]=0ece682b8a81c463a246acb407c7f61ae2925e869bc5430c16d896d9f16cd7ec [0069]=271f7563cbebeda90a4f9ffd85dace79f39e3c82bb79c1dc323e530292f11580 [0070]=7fa1e7f12b09b8b5d2754f64b08e11a40bd4e3e0cae24efaf27425f7e89c8c4b)
declare -rA WANT_LO=([0068]="344 86 0" [0069]="228 57 14" [0070]="85 50 9")
declare -rA GAINED=([0068]="mround-19 mround-22 mround-23 mround-24 mround-25 mround-26 mround-27 mround-28 " [0069]="rept-12 rept-7 " [0070]="dsum-14 ")
declare -rA LEFT=([0068]="" [0069]="search-14 " [0070]="pv-9 ")
# The lines rulings K and L add.
declare -rA NEW=([0068]="mround-22 mround-23 mround-24 mround-25 mround-26 mround-27 mround-28 mround-29 mround-30 mround-31 mround-32 mround-33 mround-34 mode-8" [0069]="rept-9 rept-10 rept-11 rept-12 weeknum-15 weeknum-16 weeknum-17 yearfrac-15 yearfrac-16 workday-11 workday-12 workday-13 find-11 search-13 search-14 address-15" [0070]="pv-9 pv-10 fv-9 irr-19 irr-20 irr-21 rate-18 dsum-13 dsum-14")
# The lines whose value changes (round 3's design note, section 3.1), those
# whose tag alone changes, and the one that goes again (ruling L 8).
declare -rA CHANGED=([0068]="mode-7 small-11 mround-17" [0069]="find-10 search-10 search-12 mid-9 replace-10 weeknum-7 weeknum-13 weeknum-14 yearfrac-13 yearfrac-14 address-10 timevalue-6" [0070]="pv-7 fv-6 irr-14 irr-16 dsum-9 dcount-9 dcount-10")
readonly RETAGGED="pv-2 rate-6 nper-2 ppmt-2"
declare -rA AGAIN=([0068]="mround-19" [0069]="" [0070]="$RETAGGED")
# What Excel is sent: the controls, the changed lines, the new lines and
# those that go again, of each file.
readonly SENT="0068r3 0069r3 0070r3"
declare -rA WANT_SENT=([0068r3]=20 [0069r3]=30 [0070r3]=22)
readonly WANT_STAGED=72
# The LibreOffice plant and the Excel route's plant.
readonly LO_PLANT_FILE=0070
readonly LO_PLANT_ID=npv-9
readonly XL_PLANT_FILE=0069r3
readonly XL_PLANT_ID=weeknum-7
# The date the cases are given (specs/0069 ruling J 3).
readonly WANT_DATE=2027-03-09T14:25:36.000
# The base of the line comparison: P2's logged --whole output, sha256 as
# records/logs/m12p3-p2/run.log line 1837 prints it.
readonly BASE_WHOLE=$BUILD/m12p3-p2/logged/whole.txt
readonly BASE_WHOLE_SHA=02ff07cf2fec38cdfe680dc4cb9a527120438b3c71dc499b8bc27467883dde29
# The counts over the 39: records/compare-ironcalc-2026-12-17-f7d5939.md,
# the emend-calc rows (equal through specs/0070 P3).
readonly RECORD=records/compare-ironcalc-2026-12-17-f7d5939.md
readonly WANT_BOOKS=39
# The six keys the new class has in --whole's output, each 0 (the corpus
# calls none of the 89).
readonly NEW_KEY=split_character
# The pinned LibreOffice image and its run, as specs/0065 P4b
# (records/logs/m11p5-p4b/m11p5-p4b-run.sh lines 185-187 and 712-729).
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1
readonly LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
# A building lane's share of the cores.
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
tot() { awk -F '\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
totsum() { awk -F '\t' -v p="$2" '$1 == "total" && index($2, p) == 1 { s += $3; f = 1 } END { if (f) print s + 0; else print "none" }' "$1"; }
# The record's emend-calc row for a set ("written by Excel" or "all"):
# read agree differ kept refused stale, as the table prints them.
record_row() { awk -F' [|] ' -v set="$2" '$1 == "| " set && $3 == "emend-calc" { print $4, $5, $6, $9, $10, substr($11, 1, length($11) - 2) }' "$1"; }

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
  SHOW="find <corpus> -maxdepth 1 -type f | wc -l"
  run "$W/corpus-files" bash -c 'find "$1" -maxdepth 1 -type f | wc -l' _ "$CORPUS"
  SHOW="find <corpus> -maxdepth 1 -type f -regextype posix-extended -regex '.*/[0-9a-f]{12}\\.(xlsx|xlsm|xltx)' | wc -l"
  run "$W/corpus-books" bash -c 'find "$1" -maxdepth 1 -type f -regextype posix-extended -regex ".*/[0-9a-f]{12}\\.(xlsx|xlsm|xltx)" | wc -l' _ "$CORPUS"
  check "the corpus directory directly holds $WANT_BOOKS files, each named as a corpus workbook" same "$(tr -d ' ' <"$W/corpus-files"):$(tr -d ' ' <"$W/corpus-books")" "$WANT_BOOKS:$WANT_BOOKS"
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
  check "ruling P's doc commit $DOC_P holds the spec alone with planning's sha256 ${DOC_P_SHA:0:8}..., its parent $prev" sub 'same "$(names_of "$DOC_P")" "$SPEC " && same "$(blob_sha "$DOC_P" "$SPEC")" "$DOC_P_SHA" && same "$(git rev-parse "$DOC_P^1")" "$(git rev-parse "$prev")"'
  prev=$DOC_P; c=${COMMENTS%%:*}; files="$(echo "${COMMENTS##*:}" | tr ',' ' ') "
  check "the commit $c (ruling P 3) holds exactly $files, its parent $prev" sub 'same "$(names_of "$c")" "$files" && same "$(git rev-parse "$c^1")" "$(git rev-parse "$prev")"'
  SHOW="git diff -U0 $DOC_P $c"
  run "$W/p3" git diff -U0 "$DOC_P" "$c"
  check "it changes comment lines alone" same "$(grep -E '^[-+]' "$W/p3" | grep -v -E '^(---|\+\+\+) ' | grep -c -v -E '^[-+]//!')" 0
  prev=$c
  check "ruling Q's doc commit $DOC_Q holds the spec alone with planning's sha256 ${DOC_Q_SHA:0:8}..., its parent $prev" sub 'same "$(names_of "$DOC_Q")" "$SPEC " && same "$(blob_sha "$DOC_Q" "$SPEC")" "$DOC_Q_SHA" && same "$(git rev-parse "$DOC_Q^1")" "$(git rev-parse "$prev")"'
  prev=$DOC_Q
  check "the last of them is the code commit" same "$(git rev-parse "$prev")" "$CODE"
  SHOW="git diff --name-only $DOC_O $CODE"
  run "$W/changed" git diff --name-only "$DOC_O" "$CODE"
  check "every file changed but the spec is under $EV: no manifest, no lock file, not the core, the tool or its case files" not grep -q -v -E "^($EV/|$SPEC\$)" "$W/changed"
  SHOW="git grep -n -E 'unsafe' $CODE -- <the files changed>"
  # shellcheck disable=SC2046
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- $(grep -E "\.rs$" "$W/changed")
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
  note "## the gate, both targets: steps 1 to 8 (--ci)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh --ci"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh --ci
  check "steps 1 to 8 exit 0" same "$RC" 0
  SHOW="CARGO_TARGET_DIR=<target-root> cargo tree --locked -p emend-calc -e normal --depth 1 --prefix none"
  run "$W/tree" env CARGO_TARGET_DIR="$TR" cargo tree --locked -p emend-calc -e normal --depth 1 --prefix none
  check "emend-calc depends on emend alone" sub 'same "$RC" 0 && same "$(sed -n "2,\$p" "$W/tree" | sed "/^$/d" | cut -d" " -f1 | tr "\n" " ")" "emend "'
}

privacy() {
  note "## the gate's step 9, privacy"
  run "$W/gate-privacy" scripts/check.sh --only privacy
  check "step 9, privacy, exits 0" same "$RC" 0
}

nine() {
  check "the gate printed PASS once for each of its nine steps" same "$(cat "$W/gate" "$W/gate-privacy" | grep -E "$PASS_RE" | awk '{ print $2 }' | sort -u | wc -l | tr -d ' ')" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -E "$PASS_RE" "$RUN/ctl-gate" | awk '{ print $2 }' | sort -u | wc -l | tr -d ' ')" 3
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
# A case's state in a comparison: differ, refused or agree.
state_of() { awk -F '\t' -v id="$2" '($1 == "differ" || $1 == "refused") && $2 == id { print $1; f = 1 } END { if (!f) print "agree" }' "$1"; }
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

whole() {
  note "## the counts over the 39 (the spec's acceptance)"
  local cs=$RT/release/calc-survey wh=$RUN/whole.txt ex al rex ral
  SHOW="CARGO_TARGET_DIR=<reread-root> cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$RT" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  mkdir -p "$RUN/emend-values"
  : >"$RUN/cells.tsv"
  SHOW="CALC_SURVEY_VALUES=<run>/emend-values CALC_SURVEY_CELLS=<run>/cells.tsv <reread-root>/release/calc-survey --whole <corpus>"
  quiet "$wh" env CALC_SURVEY_VALUES="$RUN/emend-values" CALC_SURVEY_CELLS="$RUN/cells.tsv" "$cs" --whole "$CORPUS"
  note "exit $RC; $(wc -l <"$wh") lines; stderr bytes $(wc -c <"$wh.err"); sha256 $(sha256sum <"$wh" | cut -d' ' -f1)"
  check "--whole exits 0 with nothing on stderr" same "$RC:$(wc -c <"$wh.err" | tr -d ' ')" "0:0"
  grep -E '^summary	' "$wh"
  check "--whole read $WANT_BOOKS workbooks, none unreadable, and its summary says whole yes" same "$(tot "$wh" workbook.read) $(tot "$wh" workbook.unreadable) $(awk -F'\t' '$1 == "summary" && $2 == "whole" { print $3 }' "$wh")" "$WANT_BOOKS 0 yes"
  ex="$(tot "$wh" by.whole.excel.read) $(totsum "$wh" by.whole.excel.agree.) $(tot "$wh" by.whole.excel.differ) $(tot "$wh" by.whole.excel.kept) $(totsum "$wh" by.whole.excel.refused.) $(tot "$wh" by.whole.excel.stale)"
  al="$(tot "$wh" whole.read) $(totsum "$wh" whole.agree.) $(tot "$wh" whole.differ) $(tot "$wh" whole.kept) $(totsum "$wh" whole.refused.) $(tot "$wh" whole.stale)"
  note "written by Excel (read agree differ kept refused stale): $ex"
  note "all (read agree differ kept refused stale): $al"
  SHOW="grep -n -E '^[|] (written by Excel|all) [|] [0-9]+ [|] emend-calc [|]' $RECORD"
  run "$W/record-rows" grep -n -E '^[|] (written by Excel|all) [|] [0-9]+ [|] emend-calc [|]' "$RECORD"
  rex=$(record_row "$RECORD" "written by Excel"); ral=$(record_row "$RECORD" all)
  note "the record's emend-calc rows: written by Excel $rex; all $ral"
  accept "the record reader takes six figures for each row (1640 1633 3 2 2 0 and 263528 263043 175 277 3 30, as the record was read when this script was written)" same "$rex|$ral" "1640 1633 3 2 2 0|263528 263043 175 277 3 30"
  check "the Excel-written counts are the record's" same "$ex" "$rex"
  check "the counts over all are the record's" same "$al" "$ral"
  [ "$ex|$al" = "$rex|$ral" ] || finding "the counts over the 39 changed against $RECORD (ruling A 5 / the spec's acceptance)"

  note "### the comparison with P2's logged --whole output"
  SHOW="sha256sum <build>/m12p3-p2/logged/whole.txt"
  run "$W/base-sha" sha256sum "$BASE_WHOLE"
  check "the base is P2's logged output (sha256 ${BASE_WHOLE_SHA:0:8}..., records/logs/m12p3-p2/run.log line 1837)" same "$(cut -d' ' -f1 "$W/base-sha")" "$BASE_WHOLE_SHA"
  SHOW="grep -n -F $NEW_KEY <the fresh output>"
  run "$W/new-key" grep -n -F "$NEW_KEY" "$wh"
  check "the new class adds six lines, one for each key a class has, each 0" same "$(cut -f2,3 "$W/new-key" | sort | tr '\t\n' '= ')" "$(grep -F .computed_criterion "$BASE_WHOLE" | cut -f2 | sed "s/computed_criterion/$NEW_KEY/;s/\$/=0/" | sort | tr '\n' ' ')"
  check "they are six" same "$(wc -l <"$W/new-key" | tr -d ' ')" 6
  grep -v -F "$NEW_KEY" "$wh" >"$RUN/whole-less-six.txt"
  SHOW="cmp <build>/m12p3-p2/logged/whole.txt <the fresh output less those six lines>"
  run "$W/whole-cmp" cmp "$BASE_WHOLE" "$RUN/whole-less-six.txt"
  check "the fresh output less the six is P2's, byte for byte (the corpus calls none of the 89, so the changes move no corpus value)" same "$RC" 0
  [ "$RC" = 0 ] || finding "the --whole output differs from P2's"
}

# LibreOffice's own value for each of the ids given, read from the result
# column of the workbook it wrote: id, tab, the value as stored.
lo_values() {
  python3 -I - "$@" <<'PY'
import re, sys, zipfile
import xml.etree.ElementTree as E
n = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
z = zipfile.ZipFile(sys.argv[1])
ids = set(sys.argv[2:])
ss = ["".join(t.text or "" for t in s.iter(n + "t")) for s in E.fromstring(z.read("xl/sharedStrings.xml"))]
def value(c):
    v = c.find(n + "v")
    if v is None:
        return ""
    return ss[int(v.text)] if c.get("t") == "s" else v.text
for name in z.namelist():
    if re.fullmatch(r"xl/worksheets/sheet[0-9]+\.xml", name):
        for row in E.fromstring(z.read(name)).iter(n + "row"):
            cells = {re.sub("[0-9]", "", c.get("r")): c for c in row}
            if "A" in cells and "B" in cells and value(cells["A"]) in ids:
                print(value(cells["A"]) + "\t" + value(cells["B"]))
PY
}

lo_copy() {
  local label=$1 indir=$2 base=$3 copy=$4 name other
  name=emend-lo-m12p4p3-$$-$label
  SHOW="timeout --signal=KILL $LO_TIMEOUT_S podman run --rm --name <name> --network=none --userns=keep-id -v <in>:/in:ro -v <run>/copies:/out $LO_IMAGE_ID 'macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")'"
  run "$W/lo-$label" timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id \
    -v "$indir":/in:ro -v "$RUN/copies":/out "$LO_IMAGE_ID" \
    "macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")"
  LO_RC=$RC
  if [ "$RC" -eq 124 ] || [ "$RC" -ge 128 ]; then podman rm -f --time 0 "$name" </dev/null >"$W/lo-$label.rm" 2>&1; fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$W/lo-$label" | grep -c .)
  check "LibreOffice on $label: exit 0, the copy written, no output line but the javaldx warning" sub 'same "$LO_RC" 0 && [ -s "$RUN/copies/$copy" ] && same "$other" 0'
}


cases() {
  note "## the reference runs of the three case files (LibreOffice, keyed by case id)"
  local cs=$RT/release/calc-survey f c cmp lines written ag df rf l id st mine
  mkdir -p "$RUN/cases" "$RUN/copies"
  for f in $FILES; do
    c=$CSV/cases/$f.txt; cmp=$RUN/compare-$f.txt
    note "### $f.txt"
    check "the case file read is the committed one" same "$(sha256sum <"$c" | cut -d' ' -f1)" "$(blob_sha "$CODE" "$c")"
    lines=$(grep -c -v -E '^#' "$c")
    check "$f.txt holds ${WANT_LINES[$f]} case lines" same "$lines" "${WANT_LINES[$f]}"
    SHOW="<reread-root>/release/calc-survey --cases-write $c <run>/cases/cases-$f.xlsx"
    run "$W/write-$f" "$cs" --cases-write "$c" "$RUN/cases/cases-$f.xlsx"
    written=$(awk -F '\t' '$1 == "cases" && $2 == "written" { print $3 }' "$W/write-$f")
    check "the generator exits 0 and writes as many cases as the file's case lines ($lines)" sub 'same "$RC" 0 && same "$written" "$lines"'
    SHOW="sha256sum <run>/cases/cases-$f.xlsx"
    run "$W/sha-$f" sha256sum "$RUN/cases/cases-$f.xlsx"
    lo_copy "$f" "$RUN/cases" "cases-$f.xlsx" "cases-$f.xlsx"
    SHOW="<reread-root>/release/calc-survey --cases-compare $c <run>/cases/cases-$f.xlsx <run>/copies/cases-$f.xlsx"
    run "$cmp" "$cs" --cases-compare "$c" "$RUN/cases/cases-$f.xlsx" "$RUN/copies/cases-$f.xlsx"
    check "the comparison exits 0: whole" same "$RC" 0
    check "the cases read equal the cases written ($lines)" same "$(summ "$cmp" cases_read):$(summ "$cmp" cases_written)" "$lines:$lines"
    check "stale, not read, mismatched, not reported and missing are each 0" same "$(zeros "$cmp")" "0 0 0 0 0"
    check "each control, stored as 999, came back 6" sub 'same "$(summ "$cmp" controls_right)" 2 && same "$(grep -c -E "^control	ctl-[12]	6\.0	yes$" "$cmp")" 2'
    check "the comparison names the date the cases were given ($WANT_DATE)" same "$(summ "$cmp" date)" "$WANT_DATE"
    ag=$(summ "$cmp" agree); df=$(summ "$cmp" differ); rf=$(summ "$cmp" refused)
    note "the totals: agree $ag, differ $df, refused $rf; untagged differ $(summ "$cmp" untagged_differ), refused $(summ "$cmp" untagged_refused); tagged agree $(summ "$cmp" tagged_agree)"
    check "agree, differ and refused are the cases read less the two controls" same "$(( ag + df + rf ))" "$(( lines - 2 ))"
    check "no case differs or is refused untagged" same "$(summ "$cmp" untagged_differ):$(summ "$cmp" untagged_refused)" "0:0"
    note "round 3's logged run (agree differ refused): ${WAS_LO[$f]}; expected now: ${WANT_LO[$f]}"
    check "agree, differ and refused are the ones expected" same "$ag $df $rf" "${WANT_LO[$f]}"
    check "round 3's logged output is the one pinned (sha256 ${WAS_LO_SHA[$f]:0:8}...), its figures the ones named" same "$(sha256sum <"$LOGGED/compare-$f.txt" | cut -d' ' -f1) $(summ "$LOGGED/compare-$f.txt" agree) $(summ "$LOGGED/compare-$f.txt" differ) $(summ "$LOGGED/compare-$f.txt" refused)" "${WAS_LO_SHA[$f]} ${WAS_LO[$f]}"
    states "$c" "$LOGGED/compare-$f.txt" >"$W/lo-before-$f"; states "$c" "$cmp" >"$W/lo-now-$f"
    check "the cases that agree with LibreOffice now and did not are ${GAINED[$f]:-none}" same "$(lost "$W/lo-now-$f" "$W/lo-before-$f")" "${GAINED[$f]}"
    check "the cases that agreed and do not now are ${LEFT[$f]:-none}" same "$(lost "$W/lo-before-$f" "$W/lo-now-$f")" "${LEFT[$f]}"
    check "the refused cases are round 3's" same "$(of_state "$W/lo-now-$f" refused)" "$(of_state "$W/lo-before-$f" refused)"
    if [ -n "${NEW[$f]}" ]; then
      # emend-calc's own values, from the workbook Excel would be sent: the
      # results lines are of its rows, which leave out a case not sent.
      SHOW="<reread-root>/release/calc-survey --cases-write $c <run>/cases/mine-$f.xlsx excel"
      run "$W/write-mine-$f" "$cs" --cases-write "$c" "$RUN/cases/mine-$f.xlsx" excel
      SHOW="<reread-root>/release/calc-survey --cases-results $c <run>/cases/mine-$f.xlsx cases-$f.xlsx (output to a file)"
      quiet "$W/mine-$f" "$cs" --cases-results "$c" "$RUN/cases/mine-$f.xlsx" "cases-$f.xlsx"
      check "emend-calc's own values were read, nothing on stderr" same "$RC:$(wc -c <"$W/mine-$f.err" | tr -d ' ')" "0:0"
      note "the lines rulings K and L added to $f.txt (id, formula, emend-calc, LibreOffice's own value as its workbook stores it, state):"
      lo_values "$RUN/copies/cases-$f.xlsx" ${NEW[$f]} >"$W/lo-$f"
      for id in ${NEW[$f]}; do
        st=$(state_of "$cmp" "$id")
        mine=$(awk -F '\t' -v id="$id" '$1 == id { print $6 }' "$W/mine-$f")
        l=$(awk -F '\t' -v id="$id" '$1 == id { print $2 }' "$W/lo-$f")
        printf '#   %s\t%s\t%s\t%s\t%s\n' "$id" "$(awk -F '\t' -v id="$id" '$1 == id { print $3 }' "$c")" "$mine" "$l" "$st"
      done
      check "LibreOffice's own value was read for each new line, once" same "$(awk -F '\t' '$2 != "" { print $1 }' "$W/lo-$f" | sort)" "$(echo ${NEW[$f]} | tr ' ' '\n' | sort)"
      check "where a new line differs, the value read is the comparison's" same "$(for id in ${NEW[$f]}; do awk -F '\t' -v id="$id" '$1 == "differ" && $2 == id { print $2, $6 }' "$cmp"; done | sed -e 's/\.0$//' -e 's/^\([^ ]*\) "\(.*\)"$/\1 \2/')" "$(for id in ${NEW[$f]}; do [ "$(state_of "$cmp" "$id")" = differ ] && awk -F '\t' -v id="$id" '$1 == id { print $1, $2 }' "$W/lo-$f"; done)"
    fi
    note "a case tagged with a cause in LibreOffice that agrees: $(summ "$cmp" cause_tagged_agree)"
    [ "$(summ "$cmp" cause_tagged_agree)" = 0 ] || finding "$f: a case tagged with a cause in LibreOffice agrees: $(summ "$cmp" cause_tagged_agree)"
    while IFS= read -r l; do
      finding "$f: an untagged case: $l"
    done < <(awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 == "-"' "$cmp")
  done
  note "### the spec's control: a planted copy of $LO_PLANT_FILE, one reference value changed"
  c=$CSV/cases/$LO_PLANT_FILE.txt; cmp=$RUN/compare-$LO_PLANT_FILE.txt
  SHOW="<reread-root>/release/calc-survey --cases-plant $c <run>/copies/cases-$LO_PLANT_FILE.xlsx $LO_PLANT_ID <run>/copies/planted.xlsx"
  run "$W/plant" "$cs" --cases-plant "$c" "$RUN/copies/cases-$LO_PLANT_FILE.xlsx" "$LO_PLANT_ID" "$RUN/copies/planted.xlsx"
  check "the plant exits 0" same "$RC" 0
  SHOW="<reread-root>/release/calc-survey --cases-compare $c <run>/cases/cases-$LO_PLANT_FILE.xlsx <run>/copies/planted.xlsx (output to a file, its lines that differ from the comparison's below)"
  quiet "$RUN/compare-planted.txt" "$cs" --cases-compare "$c" "$RUN/cases/cases-$LO_PLANT_FILE.xlsx" "$RUN/copies/planted.xlsx"
  diff "$cmp" "$RUN/compare-planted.txt"
  accept "the planted copy's differences are the comparison's plus exactly one, $LO_PLANT_ID" sub 'same "$(summ "$RUN/compare-planted.txt" differ)" "$(( $(summ "$cmp" differ) + 1 ))" && same "$(grep -c -E "^differ	$LO_PLANT_ID	" "$RUN/compare-planted.txt")" 1'
}

reread() {
  note "## the results of rounds 1, 2 and 3 again, per cases file, with today's emend-calc (ruling O 10)"
  local cs=$RT/release/calc-survey r f k dir sha at x n rc a d q
  mkdir -p "$RUN/reread"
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

excel_route() {
  note "## round 3's route without Excel again, nothing staged: emend-calc's own values stand in for Excel's"
  local cs=$RT/release/calc-survey f c b x n plant rf left id
  mkdir -p "$RUN/excel" "$RUN/sent"
  # The cases of each file that go: the header and the lines, unchanged, but
  # for 0070's not-sent line: dsum-11 is no case of the subset.
  for b in 0068 0069 0070; do
    f=${b}r3
    awk -F '\t' -v ids="ctl-1 ctl-2 ${CHANGED[$b]} ${AGAIN[$b]} ${NEW[$b]}" 'BEGIN { n = split(ids, a, " "); for (i = 1; i <= n; i++) w[a[i]] = 1 } /^# not-sent:/ { next } /^#/ || ($1 in w)' "$CSV/cases/$b.txt" >"$RUN/sent/$f.txt"
    note "$f.txt: $(grep -c -v -E '^#' "$RUN/sent/$f.txt") case lines, sha256 $(sha256sum <"$RUN/sent/$f.txt" | cut -d' ' -f1)"
    check "each line of $f.txt is a line of $b.txt" same "$(grep -v -x -F -f "$CSV/cases/$b.txt" "$RUN/sent/$f.txt" | wc -l | tr -d ' ')" 0
  done
  # A tag no case of the subset carries stays in the header; it lists only.
  printf '# set m12\ncase\tfile\trow\n' >"$RUN/excel/manifest.tsv"
  printf 'case\tfile\trow\tid_read\tkind\tvalue\tformula\tformula2\thasarray\thasspill\tmessage\n' >"$RUN/excel/results-cases12.txt"
  for f in $SENT; do
    c=$RUN/sent/$f.txt; b=cases-$f.xlsx; plant=""
    [ "$f" = "$XL_PLANT_FILE" ] && plant=$XL_PLANT_ID
    SHOW="<reread-root>/release/calc-survey --cases-write <run>/sent/$f.txt <run>/sent/$b excel"
    run "$W/sent-$f" "$cs" --cases-write "$c" "$RUN/sent/$b" excel
    check "$b holds ${WANT_SENT[$f]} cases" same "$RC:$(awk -F '\t' '$2 == "written" { print $3 }' "$W/sent-$f")" "0:${WANT_SENT[$f]}"
    SHOW="<reread-root>/release/calc-survey --cases-manifest <run>/sent/$f.txt $b (output to a file)"
    quiet "$W/manifest-$f" "$cs" --cases-manifest "$c" "$b"
    check "its manifest lines are ${WANT_SENT[$f]}" same "$RC:$(wc -l <"$W/manifest-$f" | tr -d ' ')" "0:${WANT_SENT[$f]}"
    cat "$W/manifest-$f" >>"$RUN/excel/manifest.tsv"
    SHOW="<reread-root>/release/calc-survey --cases-results <run>/sent/$f.txt <run>/sent/$b $b $plant (output to a file)"
    # shellcheck disable=SC2086
    quiet "$W/results-$f" "$cs" --cases-results "$c" "$RUN/sent/$b" "$b" $plant
    check "its results lines are ${WANT_SENT[$f]}, nothing on stderr" same "$RC:$(wc -l <"$W/results-$f" | tr -d ' '):$(wc -c <"$W/results-$f.err" | tr -d ' ')" "0:${WANT_SENT[$f]}:0"
    cat "$W/results-$f" >>"$RUN/excel/results-cases12.txt"
  done
  n=$(( $(wc -l <"$RUN/excel/manifest.tsv") - 2 ))
  note "manifest.tsv: $n case lines, sha256 $(sha256sum <"$RUN/excel/manifest.tsv" | cut -d' ' -f1)"
  check "the manifest holds $WANT_STAGED case lines, and dsum-11 is none of them" same "$n:$(grep -c -E '^dsum-11	' "$RUN/excel/manifest.tsv")" "$WANT_STAGED:0"
  check "the results lines name the manifest's (case, file, row), in its order" same "$(sed 1d "$RUN/excel/results-cases12.txt" | cut -f1-3)" "$(sed 1,2d "$RUN/excel/manifest.tsv")"
  check "no formula sent holds a constant above 9.99999999999999E+307 (rept-7's cause)" same "$(cut -f7 "$RUN/excel/results-cases12.txt" | grep -o -E '[0-9.]+E\+?[0-9]+' | awk '{ if ($1 + 0 > 9.99999999999999e307) n++ } END { print n + 0 }')" 0
  accept "the same test over 1E308 finds it" same "$(echo '="<"&REPT("",1E308)&">"' | grep -o -E '[0-9.]+E\+?[0-9]+' | awk '{ if ($1 + 0 > 9.99999999999999e307) n++ } END { print n + 0 }')" 1
  for f in $SENT; do
    c=$RUN/sent/$f.txt; b=cases-$f.xlsx; x=$RUN/excel-$f.txt; left=0
    note "### --cases-excel, $f"
    SHOW="<reread-root>/release/calc-survey --cases-excel <run>/sent/$f.txt <run>/sent/$b $b <run>/excel/results-cases12.txt"
    run "$x" "$cs" --cases-excel "$c" "$RUN/sent/$b" "$b" "$RUN/excel/results-cases12.txt"
    check "the comparison exits 0: whole, and its first line names the source excel" sub 'same "$RC" 0 && same "$(head -n 1 "$x")" "summary	source	excel"'
    check "stale, not read, mismatched, not reported and missing are each 0; no line of another case" same "$(zeros "$x") $(summ "$x" unknown_lines)" "0 0 0 0 0 0"
    check "each control came back 6; two_step, implicit and array are 0" same "$(summ "$x" controls_right) $(summ "$x" two_step) $(summ "$x" implicit) $(summ "$x" array)" "2 0 0 0"
    rf=$(for id in $(grep -v -E '^#' "$c" | cut -f1); do state_of "$RUN/compare-${f:0:4}.txt" "$id"; done | grep -c -x refused)
    check "the refusals are the LibreOffice run's over the same cases ($rf)" same "$(summ "$x" refused)" "$rf"
    check "not_sent is $left" same "$(summ "$x" not_sent)" "$left"
    if [ "$f" = 0070r3 ]; then
      check "dcount-9 and dcount-10 are 18 in this workbook, whose last row in use is 22, and 237 in the whole file's, whose last is 241 (ruling K 13)" same "$(awk -F '\t' '$1 == "dcount-9" || $1 == "dcount-10" { print $1, $6 }' "$W/results-$f" "$W/mine-0070" | sort | tr '\n' ' ')" "dcount-10 18.0 dcount-10 237.0 dcount-9 18.0 dcount-9 237.0 "
    fi
    if [ "$f" = "$XL_PLANT_FILE" ]; then
      check "one difference, the planted $XL_PLANT_ID" same "$(summ "$x" differ):$(awk -F '\t' '$1 == "differ" { print $2 }' "$x")" "1:$XL_PLANT_ID"
    else
      check "no difference" same "$(summ "$x" differ)" 0
    fi
    check "agree is the cases less the controls, the refusals and the differences" same "$(summ "$x" agree)" "$(( ${WANT_SENT[$f]} - 2 - $(summ "$x" refused) - $(summ "$x" differ) ))"
  done
  note "### the route's control: the results without $XL_PLANT_ID's line"
  grep -v -E "^$XL_PLANT_ID	" "$RUN/excel/results-cases12.txt" >"$RUN/excel/ctl-dropped.txt"
  f=$XL_PLANT_FILE; b=cases-$f.xlsx
  SHOW="<reread-root>/release/calc-survey --cases-excel <run>/sent/$f.txt <run>/sent/$b $b <run>/excel/ctl-dropped.txt (output to a file)"
  quiet "$RUN/excel-dropped.txt" "$cs" --cases-excel "$RUN/sent/$f.txt" "$RUN/sent/$b" "$b" "$RUN/excel/ctl-dropped.txt"
  accept "a case with no results line is missing, and the comparison is not whole (exit 1)" same "$RC:$(summ "$RUN/excel-dropped.txt" cases_missing):$(summ "$RUN/excel-dropped.txt" differ)" "1:1:0"
}

remove_targets() {
  local d
  for d in "$TR" "$SR" "$RT"; do [ -e "$d" ] && rm -rf "$d"; done
  if [ -e "$TR" ] || [ -e "$SR" ] || [ -e "$RT" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M12 part 4 run log of round 3's differences ($SPEC; planning's rulings O and P)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, <size-root> for <run>/size-target and <reread-root> for <run>/reread-target, the build directories of the lanes that build"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <build>/m12p4-p3, the phase's directory"
  note "root: <build> stands for <home>/.cache/emend-build, the phases' directories"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <work> stands for <home>/emend-testing/work, where the three rounds' stages are"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m12p4-p3-run.sh $MODE $AT_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "cargo's jobs in each lane that builds: $CARGO_BUILD_JOBS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

# The checks of the parts that write their own file, by their lines: as
# expected, not as expected, FINDING.
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

lane_tests() { gate; tests; }
lane_privacy() { privacy; }
lane_sizes() { sizes; calc_sizes; }
lane_survey() { whole; cases; reread; excel_route; }

main() {
  local l p a b c rc=0
  local -A pid
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  note "## four lanes, side by side: the gate and the tests; privacy; the sizes; the survey. The output of each follows, whole."
  for l in tests privacy sizes survey; do
    { "lane_$l"; note "lane $l ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 &
    pid[$l]=$!
  done
  for l in tests privacy sizes survey; do wait "${pid[$l]}"; done
  for l in tests privacy sizes survey; do
    cat "$W/lane-$l"
    check "the lane $l ran to its end" grep -q -E "^# lane $l ended " "$W/lane-$l"
    read -r a b c <<<"$(tally "$W/lane-$l")"
    note "lane $l: as expected $a, not as expected $b, FINDING $c"
    OKS=$((OKS + a)); FAILS=$((FAILS + b)); FINDINGS=$((FINDINGS + c))
  done
  nine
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

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RT#<reread-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$WORK#<work>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
