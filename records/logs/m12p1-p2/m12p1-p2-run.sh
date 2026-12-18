#!/usr/bin/env bash
# Milestone 12 part 1 P2 (specs/0068-calc-functions-third-set.md, "Math
# (P2)", planning's rulings C and D): the phase driver, P1's driver
# (records/logs/m12p1-p1/m12p1-p1-run.sh) with its constants and its commit
# chain changed. It checks the four commits of the phase (the doc commit of
# ruling B, the P1 verification and ruling C; the carry of ruling C 3,
# tests alone; the doc commit of ruling D; the commit of the sixteen of
# math), that ROUND's tests are unchanged (ruling D 2), runs the gate,
# runs emend-calc's tests by module and calc-survey's and ref-survey's
# tests on both targets, reads the core's budget, and compares the counts
# of a fresh calc-survey --whole over the 39 corpus workbooks with the
# emend-calc rows of records/compare-ironcalc-2026-12-17-f7d5939.md and,
# line by line, with P1's logged --whole output, the lines of the 16 new
# functions taken out first (each 0, or "unproven"). Every expected figure
# is cited by the record it comes from (ruling C 6). The driver has one
# mode, run (ruling D 7).
#
# Usage: RUN_DIR=<dir> bash m12p1-p2-run.sh run <code commit>
#
# RUN_DIR must not exist and must be under the phase directory. <code
# commit> must be HEAD with the tree clean. Builds go into RUN_DIR/target
# and RUN_DIR/size-target, removed last. The script changes no file of
# the repository.
#
# The corpus is read by calc-survey --whole alone. The script counts the
# corpus directory's files with find | wc -l and never prints a file name;
# --whole's output goes to a file, and the log prints its sha256, its
# summary lines and the lines the comparison takes out or finds different
# (workbook ids, keys and counts alone).
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output and nothing else, except where a line says the
# output went to a file; every line the script itself prints begins "# ".
# A check prints "# <what>: as-expected" or "# <what>: no"; a control
# "# control: <what>: ..."; a result that is not a failure of the run
# prints "# FINDING: ...". The roots <target-root>, <size-root>, <run>,
# <phase>, <build>, <repo>, <corpus> and <home> stand in for the paths. The
# home-path check reads the whole log once it is written and its count is
# the log's last line.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m12p1-p2-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp diff env bash cargo rustc rustup find df rm size"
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
readonly PHASE=$BUILD/m12p1-p2
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly W=$RUN/work
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# main as pushed (specs/0067's close-out); P1's record commit, local, the
# phase's base (records/logs/m12p1-p1 at bd674f9); the doc commit of
# ruling B, the P1 verification and ruling C with its files and the
# brief's sha256; the carry; the doc commit of ruling D; the code commit's
# files.
readonly PUSHED=9611f1583d1561110723ee9bf412e0818b537be2
readonly PREV=bd674f9f830a1d757d371eeb24cf761b500da1d8
readonly PREV_AHEAD=6
readonly DOC1=be1e30bc23777b375615341a3a0d2e5673773318
readonly DOC1_FILES="ROADMAP.md specs/0068-calc-functions-third-set.md "
readonly DOC1_SHAS="15c2346a52fa376ca200393789dae22a042cfc234f5ed8c357ea5f0099d64f1d 8f786e51cfac4df0a05d047dfe7f0710a42c64168fae21d12e744653385dc1a9 "
readonly CARRY=ad0d0053a9eb62ac36e0dbc00a234d5a104f702d
readonly CARRY_FILES="crates/emend-calc/src/eval/aggregate/tests.rs "
readonly DOC2=d3ba6c01c28ddb79d37def441b8ef9438d583977
readonly DOC2_FILES="specs/0068-calc-functions-third-set.md "
readonly DOC2_SHAS="4a314545af26bc7fb7c8ca182a03907cb9d6544314a0ccee7c417c88a5a394a0 "
readonly MATH_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs crates/emend-calc/src/eval/math.rs crates/emend-calc/src/eval/math/tests.rs "
# The 16 (specs/0068, "The third set", its third group).
readonly NEW_FNS="ROUNDUP ROUNDDOWN INT TRUNC CEILING FLOOR SQRT POWER EXP LN LOG LOG10 SIGN PI MROUND SUMSQ"
readonly NEW_COUNT=16
# Each new function gives 7 total lines (whole.fn.<F>.{read, agree, differ,
# refused, stale, excel_agree}, whole.changed.fn.<F>) and one function line.
readonly NEW_LINES_WANT=$((NEW_COUNT * 8))
# The base of the line comparison: P1's logged --whole output, sha256 as
# records/logs/m12p1-p1/run.log line 1503 prints it.
readonly BASE_WHOLE=$BUILD/m12p1-p1/logged/whole.txt
readonly BASE_WHOLE_SHA=1307bfcc4890a994b7a5e584006946da05a17e434f7119f52d1149be98f98fd3
# The counts over the 39: records/compare-ironcalc-2026-12-17-f7d5939.md,
# the emend-calc rows (equal in records/logs/m12p1-p1/run.log 1523-1524).
readonly RECORD=records/compare-ironcalc-2026-12-17-f7d5939.md
readonly WANT_BOOKS=39
# The core's budget: records/logs/m12p1-p1/run.log line 1481 (456344).
readonly BUDGET_WANT=456344
# emend-calc's tests: P1's 253 (records/logs/m12p1-p1/run.log line 770),
# the carry's 1 (aggregate) and P2's 10 (math), at the code commit.
readonly CALC_TESTS=264
readonly CALC_MODS="eval:34 eval::aggregate:20 eval::area:7 eval::criteria:11 eval::dates:29 eval::functions:17 eval::information:7 eval::lookup:11 eval::math:10 eval::names:17 eval::numeric:9 eval::statistics:5 eval::table:6 eval::text:13 graph:17 parser:17 recalc:24 value:10"
# calc-survey's and ref-survey's tests: records/logs/m12p1-p1/run.log
# lines 899 and 941; the tools are untouched in P2.
readonly TOOL_TESTS=118
readonly SURVEY_TESTS=31
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"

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
tot() { awk -F '\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
totsum() { awk -F '\t' -v p="$2" '$1 == "total" && index($2, p) == 1 { s += $3; f = 1 } END { if (f) print s + 0; else print "none" }' "$1"; }
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }
# The record's emend-calc row for a set ("written by Excel" or "all"):
# read agree differ kept refused stale, as the table prints them.
record_row() { awk -F' [|] ' -v set="$2" '$1 == "| " set && $3 == "emend-calc" { print $4, $5, $6, $9, $10, substr($11, 1, length($11) - 2) }' "$1"; }

message_ok() {
  local m=$1 last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  [ "$(printf "%s\n" "$last" | grep -c -x -F "$COAUTH")" = 1 ] || return 1
  [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || return 1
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
  local code f i
  code=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  CODE=$code
  run "$W/log" git log -6 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${DOC2:0:7} (the doc commit of ruling D)" same "$(git rev-parse "$CODE^1")" "$DOC2"
  check "${DOC2:0:7}'s parent is ${CARRY:0:7} (the carry of ruling C 3)" same "$(git rev-parse "$DOC2^1")" "$CARRY"
  check "${CARRY:0:7}'s parent is ${DOC1:0:7} (the doc commit of ruling B, the P1 verification and ruling C)" same "$(git rev-parse "$CARRY^1")" "$DOC1"
  check "${DOC1:0:7}'s parent is ${PREV:0:7} (P1's record, local)" same "$(git rev-parse "$DOC1^1")" "$PREV"
  SHOW="git rev-list --count $PUSHED..$PREV"
  run "$W/base-count" git rev-list --count "$PUSHED..$PREV"
  check "${PUSHED:0:7} (main, pushed) is an ancestor of ${PREV:0:7}, $PREV_AHEAD commits before it" sub 'git merge-base --is-ancestor "$PUSHED" "$PREV" && same "$(cat "$W/base-count")" "$PREV_AHEAD"'
  check "each message is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line" sub '
    for c in "$CODE" "$DOC2" "$CARRY" "$DOC1"; do message_ok "$(git log -1 --format=%B "$c")" || exit 1; done'
  accept "the same test over a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  accept "the same test over a planted message with a body line \"Changed: x\" in its last paragraph fails" not message_ok "$(printf 'x\n\nChanged: x\n%s\n' "$COAUTH")"
  check "the doc commit ${DOC1:0:7} holds exactly $DOC1_FILES" same "$(names_of "$DOC1")" "$DOC1_FILES"
  i=0; for f in $DOC1_FILES; do i=$((i + 1)); check "$f at ${DOC1:0:7} has the brief's sha256" same "$(blob_sha "$DOC1" "$f")" "$(echo $DOC1_SHAS | cut -d' ' -f$i)"; done
  check "the carry ${CARRY:0:7} holds exactly $CARRY_FILES" same "$(names_of "$CARRY")" "$CARRY_FILES"
  SHOW="git diff --numstat $DOC1 $CARRY"
  run "$W/carry-numstat" git diff --numstat "$DOC1" "$CARRY"
  check "the carry adds lines and removes none (tests alone)" sub 'same "$(wc -l <"$W/carry-numstat" | tr -d " ")" 1 && same "$(cut -f2 "$W/carry-numstat")" 0'
  check "the doc commit ${DOC2:0:7} holds exactly $DOC2_FILES" same "$(names_of "$DOC2")" "$DOC2_FILES"
  check "specs/0068 at ${DOC2:0:7} has ruling D's sha256" same "$(blob_sha "$DOC2" specs/0068-calc-functions-third-set.md)" "$(echo $DOC2_SHAS | cut -d' ' -f1)"
  check "the code commit holds exactly its five files" same "$(names_of "$CODE")" "$MATH_FILES"
  SHOW="git diff -U0 $PREV $CODE -- crates/emend-calc/src/eval/functions/tests.rs"
  run "$W/round-tests" git diff -U0 "$PREV" "$CODE" -- crates/emend-calc/src/eval/functions/tests.rs
  check "ruling D 2: functions/tests.rs changes only in the two lines of the table's count (a comment and its assertion), so ROUND's tests are unchanged" sub '[ "$(grep -c -E "^[-+][^-+]" "$W/round-tests")" = 4 ] && [ "$(grep -E "^[-+][^-+]" "$W/round-tests" | grep -c -v -E "FUNCTIONS\.len\(\)|^[-+] +// ")" = 0 ]'
  printf -- "-    assert_eq!(ev(\"ROUND(2.675,2)\"), \"2.68\");\n+    assert_eq!(ev(\"ROUND(2.675,2)\"), \"2.67\");\n-    // x\n+    // y\n" >"$RUN/ctl-round"
  accept "the same test over a planted diff that changes a ROUND assertion fails" not sub '[ "$(grep -c -E "^[-+][^-+]" "$RUN/ctl-round")" = 4 ] && [ "$(grep -E "^[-+][^-+]" "$RUN/ctl-round" | grep -c -v -E "FUNCTIONS\.len\(\)|^[-+] +// ")" = 0 ]'
  SHOW="git diff --name-only $PREV $CODE -- crates/emend Cargo.lock Cargo.toml crates/emend-calc/Cargo.toml tools"
  run "$W/core" git diff --name-only "$PREV" "$CODE" -- crates/emend Cargo.lock Cargo.toml crates/emend-calc/Cargo.toml tools
  check "the core, the manifests, the lock file and the tools are untouched from ${PREV:0:7} to the code commit" same "$(wc -c <"$W/core" | tr -d ' ')" 0
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc
  check "the one mention of unsafe in emend-calc is lib.rs's #![forbid(unsafe_code)]" sub '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -E "^[0-9a-f]+:crates/emend-calc/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$" "$W/unsafe"'
  check "no U+2014 and no byte outside printable ASCII, tab and newline in the files the four commits hold" sub '
    for f in $(echo $MATH_FILES $CARRY_FILES $DOC1_FILES | tr " " "\n" | sort -u); do
      git show "$CODE:$f" >"$W/blob" || exit 1
      [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1
      [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1
    done'
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
  SHOW="git grep -c -F 'evaluates the 52 functions' $CODE -- crates/emend-calc/src/lib.rs"
  run "$W/lib52" git grep -c -F 'evaluates the 52 functions' "$CODE" -- crates/emend-calc/src/lib.rs
  check "lib.rs's \"52\" stays until part 4 (ruling A 4)" grep -q -E ':1$' "$W/lib52"
}

gate() {
  note "## the gate, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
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

# The lines of a --whole output that name one of the 16: the total lines
# whole.fn.<F>.<part> and whole.changed.fn.<F>, and the function line.
new_re() { echo "^(total	whole[.](changed[.])?fn[.]($(echo $NEW_FNS | tr ' ' '|'))([.][a-z_]+)?	|function	($(echo $NEW_FNS | tr ' ' '|'))	)"; }
new_lines() { grep -E "$(new_re)" "$1"; }
without_new() { grep -v -E "$(new_re)" "$1"; }
# Of the new lines, those not 0 (a total) or not "unproven" (a function).
new_not_zero() { new_lines "$1" | awk -F'\t' '($1 == "total" && $3 != "0") || ($1 == "function" && $3 != "unproven")' | wc -l | tr -d ' '; }

whole() {
  note "## the counts over the 39 (ruling A 5, ruling D 7)"
  local cs=$TR/release/calc-survey wh=$RUN/whole.txt ex al rex ral
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  mkdir -p "$RUN/emend-values"
  : >"$RUN/cells.tsv"
  SHOW="CALC_SURVEY_VALUES=<run>/emend-values CALC_SURVEY_CELLS=<run>/cells.tsv <target-root>/release/calc-survey --whole <corpus>"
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

  note "### the line comparison with P1's logged --whole output"
  SHOW="sha256sum <build>/m12p1-p1/logged/whole.txt"
  run "$W/base-sha" sha256sum "$BASE_WHOLE"
  check "the base is P1's logged output (sha256 ${BASE_WHOLE_SHA:0:8}..., records/logs/m12p1-p1/run.log line 1503)" same "$(cut -d' ' -f1 "$W/base-sha")" "$BASE_WHOLE_SHA"
  check "the base names none of the 16 (0 lines)" same "$(new_lines "$BASE_WHOLE" | wc -l | tr -d ' ')" 0
  note "lines of the 16 in the fresh output: $(new_lines "$wh" | wc -l | tr -d ' ') (want $NEW_LINES_WANT: 16 x 7 total lines and 16 function lines)"
  check "the fresh output gains exactly $NEW_LINES_WANT lines for the 16" same "$(new_lines "$wh" | wc -l | tr -d ' ')" "$NEW_LINES_WANT"
  check "each of them is 0 (a total) or unproven (a function line)" same "$(new_not_zero "$wh")" 0
  new_lines "$wh" | awk -F'\t' '($1 == "total" && $3 != "0") || ($1 == "function" && $3 != "unproven")'
  without_new "$wh" >"$W/rest.txt"
  SHOW="diff <build>/m12p1-p1/logged/whole.txt <the fresh output without the 16's lines>"
  run "$W/rest-diff" diff "$BASE_WHOLE" "$W/rest.txt"
  check "the rest is the base, byte for byte" same "$RC" 0
  [ "$RC" = 0 ] || finding "the --whole output differs from P1's beyond the 16's lines (printed above: ids, keys and counts)"
  printf 'total\twhole.fn.LOG.read\t0\ntotal\twhole.fn.INTERCEPT.read\t0\nfunction\tLOG10\tunproven\ntotal\twhole.changed.fn.INT\t1\nfunction\tSUM\tproven\ntotal\twhole.fn.SUM.read\t3\ntotal\twhole.fn.PI.excel_agree\t2\n' >"$RUN/ctl-new.txt"
  accept "of a planted output, the reader takes the four lines of the 16 (not INTERCEPT's or SUM's)" same "$(new_lines "$RUN/ctl-new.txt" | wc -l | tr -d ' ')" 4
  accept "of them, the two that are not 0 are counted (2), so the check fails on them" same "$(new_not_zero "$RUN/ctl-new.txt")" 2
  accept "the rest of the planted output is the three other lines" same "$(without_new "$RUN/ctl-new.txt" | wc -l | tr -d ' ')" 3
}

remove_targets() {
  local d
  for d in "$TR" "$SR"; do [ -e "$d" ] && rm -rf "$d"; done
  if [ -e "$TR" ] || [ -e "$SR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M12 part 1 P2 run log (specs/0068-calc-functions-third-set.md, \"Math (P2)\"; planning's rulings C and D)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory"
  note "root: <size-root> stands for <run>/size-target, the size builds' directory"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <build>/m12p1-p2, the phase's directory"
  note "root: <build> stands for <home>/.cache/emend-build, the phases' directories"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m12p1-p2-run.sh $MODE $AT_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

main() {
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  gate
  tests
  sizes
  whole
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "FINDING lines: $FINDINGS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] || rc=1
  remove_targets
  return "$rc"
}

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
