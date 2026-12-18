#!/usr/bin/env bash
# Milestone 12 part 2 P3 (specs/0069-calc-functions-fourth-set.md, "Lookup
# (P3)", planning's ruling G 8): the phase driver, made from P2's
# (records/logs/m12p2-p2/m12p2-p2-run.sh). It checks the chain from main
# as pushed through P1's and P2's commits and records to P3's four commits
# (the doc commit of ruling E, P2's verification and ruling F; the carry
# of ruling F 1 to 3; the doc commit of ruling G; the commit of HLOOKUP,
# LOOKUP, COLUMNS, ADDRESS and HYPERLINK; the commit of INDIRECT and the
# class reference_style_not_read), runs the gate, runs emend-calc's tests
# by module and calc-survey's and ref-survey's tests on both targets,
# reads the core's budget, and compares the counts of a fresh calc-survey
# --whole over the 39 corpus workbooks with the emend-calc rows of
# records/compare-ironcalc-2026-12-17-f7d5939.md and, line by line, with
# the --whole output of P2's logged run, the lines of the 6 new functions
# and of the new class taken out first. A count may change only in a
# workbook that calls one of the six (ruling G 6): each changed line is
# printed (a workbook's id, a key, the count before and after) with
# whether the workbook calls one of the six, read from the fresh output's
# lines <id> whole.fn.<F>.read; a changed line elsewhere is a FINDING. The
# new class's 6 lines are printed.
#
# Usage: RUN_DIR=<dir> bash m12p2-p3-run.sh run <code commit>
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

USAGE="usage: RUN_DIR=<dir> bash m12p2-p3-run.sh run <code commit>"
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
readonly PHASE=$BUILD/m12p2-p3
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

# main as pushed (specs/0068's close-out, ruling K), the phase's base; P1's
# and P2's commits and records as their records name them; P3's two doc
# commits with their files and planning's sha256; the carry and the two
# code commits with their files.
readonly PUSHED=11d5812c130ee2615552a6288d013bf5bec87c2d
readonly DOC1=953ca914f209b106086b056dd0d8162181ddf0d2
readonly CARRY1=4fbb582f4deb0ecd39363c81a35ae89ec7e74026
readonly DOC2=616fbb5c11eb0626426d4c91e5d022d85a3475ca
readonly P1CODE=27da055ec7494914883e8639295f004cc45cae6f
readonly P1REC=6b5edef8eb98d841f7099a420be753b84e3bc2ee
readonly DOC3=f7ff44db4b1b2df0d3bfc29c4c83dfd7cc017efc
readonly CARRY=c6c4eb1aa4ab005a6832ce7819dd7bf79e2df741
readonly DOC4=ccf74ae9be7c9f66c53ab0d63ffb29e75ad6b580
readonly P2CODE=059f7448f45e7d3f940e73045c6a17e64884ffe7
readonly P2REC=cb243753874a4ea4fd79cb2fb3399101b37359fd
readonly DOC5=6ed18452c8f23dc58c0b58b8d7356fa2c649b8f7
readonly DOC5_FILES="ROADMAP.md specs/0069-calc-functions-fourth-set.md "
readonly DOC5_SHAS="bed3a05869b2afb4630af541bf1d3d99a6c7f23381633ebf092449366fb5219d 0a73d3e569230e2c35e69767d09a1744e969afa64b79ab133b95fccc24038a62 "
readonly CARRY2=9f8e11af9e9e135d2a3a78774a73c65df45f6a59
readonly CARRY2_FILES="crates/emend-calc/src/eval/dates/tests.rs "
readonly DOC6=65fd4dc9d16417e2b19671fe96eaa0cfa65e6a88
readonly DOC6_FILES="specs/0069-calc-functions-fourth-set.md "
readonly DOC6_SHAS="4d4bdaebbf1ba6809f1af736fa0b0acb224ce36c4a629c1728d9a98c4406152f "
readonly CODE1=1b5fa9567a1d7de2c5d2012967870a76cebe9520
readonly CODE1_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs crates/emend-calc/src/eval/lookup.rs crates/emend-calc/src/eval/lookup/tests.rs crates/emend-calc/src/graph.rs "
readonly CODE_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/dates/tests.rs crates/emend-calc/src/eval/functions.rs crates/emend-calc/src/eval/functions/tests.rs crates/emend-calc/src/eval/lookup/tests.rs crates/emend-calc/src/eval/names.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/graph.rs crates/emend-calc/src/recalc.rs crates/emend-calc/src/recalc/tests.rs tools/calc-survey/src/compare/whole.rs "
# The one tool file changed since main as pushed: calc-survey's whole.rs,
# P2's forwarder of now (P2's record) and P3's doc line naming INDIRECT
# beside OFFSET (the design note, item 6).
readonly TOOL_FILE=tools/calc-survey/src/compare/whole.rs
# The 6 (specs/0069, "The fourth set", lookup). The corpus calls neither
# ADDRESS nor INDIRECT (records/logs/m10p1-p2/survey.txt: total
# calls.ADDRESS 0, calls.INDIRECT 0), so their lines are 0; the others'
# lines are printed. The new class (ruling G 4).
readonly NEW_FNS="HLOOKUP LOOKUP COLUMNS ADDRESS HYPERLINK INDIRECT"
readonly OTHER_FNS="ADDRESS INDIRECT"
readonly NEW_COUNT=6
readonly NEW_CLASS=reference_style_not_read
readonly NEW_CLASS_LINES=6
# Each new function gives 7 total lines (whole.fn.<F>.{read, agree, differ,
# refused, stale, excel_agree}, whole.changed.fn.<F>) and one function
# line.
readonly NEW_LINES_WANT=$((NEW_COUNT * 8))
# The base of the line comparison: P2's logged --whole output
# (records/logs/m12p2-p2/run.log line 1705 gives its sha256).
readonly BASE_WHOLE=$BUILD/m12p2-p2/logged/whole.txt
readonly BASE_WHOLE_SHA=75990b36df4283fec516edec56063eb116685df4e02cfa968c6a436b01e5c9d7
readonly RECORD=records/compare-ironcalc-2026-12-17-f7d5939.md
readonly WANT_BOOKS=39
# The core's budget as last recorded: records/logs/m11p6-p4/README.md line
# 141 (456344), unchanged through specs/0068 and specs/0069 P1 and P2
# (records/logs/m12p2-p1, records/logs/m12p2-p2).
readonly BUDGET_WANT=456344
# emend-calc's tests: P2's 293 (records/logs/m12p2-p2/run.log), the
# carry's none (its lines join existing tests), the first code commit's 8
# (eval::lookup) and the second's 6 (3 in eval::lookup, 3 in recalc), by
# module at the code commit.
readonly CALC_TESTS=307
readonly CALC_MODS="eval:34 eval::aggregate:22 eval::area:7 eval::criteria:11 eval::dates:38 eval::functions:17 eval::information:7 eval::lookup:22 eval::math:13 eval::names:17 eval::numeric:9 eval::statistics:6 eval::table:6 eval::text:26 graph:17 parser:17 recalc:28 value:10"
readonly TOOL_TESTS=124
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
  check "the code commit's parent is ${CODE1:0:7} (the commit of the five)" same "$(git rev-parse "$CODE^1")" "$CODE1"
  check "${CODE1:0:7}'s parent is ${DOC6:0:7} (the doc commit of ruling G)" same "$(git rev-parse "$CODE1^1")" "$DOC6"
  check "${DOC6:0:7}'s parent is ${CARRY2:0:7} (the carry of ruling F 1 to 3)" same "$(git rev-parse "$DOC6^1")" "$CARRY2"
  check "${CARRY2:0:7}'s parent is ${DOC5:0:7} (the doc commit of ruling E, P2's verification and ruling F)" same "$(git rev-parse "$CARRY2^1")" "$DOC5"
  check "${DOC5:0:7}'s parent is ${P2REC:0:7} (P2's record)" same "$(git rev-parse "$DOC5^1")" "$P2REC"
  check "${P2REC:0:7}'s parent is ${P2CODE:0:7} (P2's code)" same "$(git rev-parse "$P2REC^1")" "$P2CODE"
  check "${P2CODE:0:7}'s parent is ${DOC4:0:7} (the doc commit of ruling D)" same "$(git rev-parse "$P2CODE^1")" "$DOC4"
  check "${DOC4:0:7}'s parent is ${CARRY:0:7} (the carry of ruling C 2 and 3)" same "$(git rev-parse "$DOC4^1")" "$CARRY"
  check "${CARRY:0:7}'s parent is ${DOC3:0:7} (the doc commit of ruling B, P1's verification and ruling C)" same "$(git rev-parse "$CARRY^1")" "$DOC3"
  check "${DOC3:0:7}'s parent is ${P1REC:0:7} (P1's record)" same "$(git rev-parse "$DOC3^1")" "$P1REC"
  check "${P1REC:0:7}'s parent is ${P1CODE:0:7} (P1's code)" same "$(git rev-parse "$P1REC^1")" "$P1CODE"
  check "${P1CODE:0:7}'s parent is ${DOC2:0:7} (the doc commit of ruling A)" same "$(git rev-parse "$P1CODE^1")" "$DOC2"
  check "${DOC2:0:7}'s parent is ${CARRY1:0:7} (the carry of specs/0068 ruling J 1)" same "$(git rev-parse "$DOC2^1")" "$CARRY1"
  check "${CARRY1:0:7}'s parent is ${DOC1:0:7} (the doc commit of the specs and ROADMAP)" same "$(git rev-parse "$CARRY1^1")" "$DOC1"
  check "${DOC1:0:7}'s parent is ${PUSHED:0:7} (main as pushed, specs/0068's close-out)" same "$(git rev-parse "$DOC1^1")" "$PUSHED"
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is ${PUSHED:0:7}" same "$(cat "$W/remote")" "$PUSHED"
  check "each message from ${DOC1:0:7} to the code commit is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line" sub '
    for c in "$CODE" "$CODE1" "$DOC6" "$CARRY2" "$DOC5" "$P2REC" "$P2CODE" "$DOC4" "$CARRY" "$DOC3" "$P1REC" "$P1CODE" "$DOC2" "$CARRY1" "$DOC1"; do message_ok "$(git log -1 --format=%B "$c")" || exit 1; done'
  accept "the same test over a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  accept "the same test over a planted message with a body line \"Changed: x\" in its last paragraph fails" not message_ok "$(printf 'x\n\nChanged: x\n%s\n' "$COAUTH")"
  check "the doc commit ${DOC5:0:7} holds exactly $DOC5_FILES" same "$(names_of "$DOC5")" "$DOC5_FILES"
  i=0; for f in $DOC5_FILES; do i=$((i + 1)); check "$f at ${DOC5:0:7} has planning's sha256" same "$(blob_sha "$DOC5" "$f")" "$(echo $DOC5_SHAS | cut -d' ' -f$i)"; done
  check "the carry ${CARRY2:0:7} holds exactly $CARRY2_FILES" same "$(names_of "$CARRY2")" "$CARRY2_FILES"
  SHOW="git show --numstat --format= $CARRY2"
  run "$W/carry-numstat" git show --numstat --format= "$CARRY2"
  check "the carry adds test lines alone (ruling F 1 to 3: tests alone)" sub 'awk "\$2 != 0 { exit 1 } END { if (NR != 1) exit 1 }" "$W/carry-numstat"'
  check "the doc commit ${DOC6:0:7} holds exactly $DOC6_FILES" same "$(names_of "$DOC6")" "$DOC6_FILES"
  check "specs/0069 at ${DOC6:0:7} has ruling G's sha256" same "$(blob_sha "$DOC6" specs/0069-calc-functions-fourth-set.md)" "$(echo $DOC6_SHAS | cut -d' ' -f1)"
  check "the commit of the five ${CODE1:0:7} holds exactly its six files" same "$(names_of "$CODE1")" "$CODE1_FILES"
  check "the code commit holds exactly its eleven files" same "$(names_of "$CODE")" "$CODE_FILES"
  SHOW="git diff --name-only $PUSHED $CODE -- crates/emend Cargo.lock Cargo.toml crates/emend-calc/Cargo.toml tools"
  run "$W/core" git diff --name-only "$PUSHED" "$CODE" -- crates/emend Cargo.lock Cargo.toml crates/emend-calc/Cargo.toml tools
  check "the core, the manifests and the lock file are untouched from ${PUSHED:0:7} to the code commit, and of the tools $TOOL_FILE alone changes" same "$(cat "$W/core")" "$TOOL_FILE"
  SHOW="git show --numstat --format= $CODE -- $TOOL_FILE"
  run "$W/tool-numstat" git show --numstat --format= "$CODE" -- "$TOOL_FILE"
  check "the code commit changes one line of $TOOL_FILE (its doc line naming INDIRECT)" sub 'awk "\$1 != 1 || \$2 != 1 { exit 1 } END { if (NR != 1) exit 1 }" "$W/tool-numstat"'
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc
  check "the one mention of unsafe in emend-calc is lib.rs's #![forbid(unsafe_code)]" sub '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -E "^[0-9a-f]+:crates/emend-calc/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$" "$W/unsafe"'
  check "no U+2014 and no byte outside printable ASCII, tab and newline in the files P3's five commits hold" sub '
    for f in $(echo $CODE_FILES $CODE1_FILES $CARRY2_FILES $DOC5_FILES $DOC6_FILES | tr " " "\n" | sort -u); do
      git show "$CODE:$f" >"$W/blob" || exit 1
      [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1
      [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1
    done'
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
  SHOW="git grep -n -F -e 'FUNCTIONS: [(&str, Function, usize, usize); 128]' -e 'pub const ALL: [Class; 19]' $CODE -- crates/emend-calc/src"
  run "$W/counts" git grep -n -F -e 'FUNCTIONS: [(&str, Function, usize, usize); 128]' -e 'pub const ALL: [Class; 19]' "$CODE" -- crates/emend-calc/src
  check "the code commit has 128 functions and 19 classes (ruling G 8), each declared once" sub '[ "$(wc -l <"$W/counts" | tr -d " ")" = 2 ] && grep -q "/functions\.rs:" "$W/counts" && grep -q "/eval\.rs:" "$W/counts"'
  SHOW="git grep -c -F 'evaluates the 52 functions' $CODE -- crates/emend-calc/src/lib.rs"
  run "$W/lib52" git grep -c -F 'evaluates the 52 functions' "$CODE" -- crates/emend-calc/src/lib.rs
  check "lib.rs's \"52\" stays until part 4 (specs/0068 ruling A 4; part 2 writes no document sentence)" grep -q -E ':1$' "$W/lib52"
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

# The lines of a --whole output that name one of the 6: the total and
# workbook lines whole.fn.<F>.<part> and whole.changed.fn.<F>, and the
# function line.
fns_re() { echo "$1" | tr ' ' '|'; }
new_re() { echo "^((total|[0-9a-f]{12})	whole[.](changed[.])?fn[.]($(fns_re "$NEW_FNS"))([.][a-z_]+)?	|function	($(fns_re "$NEW_FNS"))	)"; }
new_lines() { grep -E "$(new_re)" "$1"; }
# The lines of the new class: a key whose last part is the class's key.
class_lines() { grep -E "^[a-z0-9]+	[a-z_.]*[.]${NEW_CLASS}	" "$1"; }
without_new() { grep -v -E "$(new_re)" "$1" | grep -v -E "^[a-z0-9]+	[a-z_.]*[.]${NEW_CLASS}	"; }
# The new lines that are totals or function lines (6 x 8), and those that
# are a workbook's.
new_agg() { new_lines "$1" | grep -E '^(total|function)	'; }
new_books() { new_lines "$1" | grep -v -E '^(total|function)	'; }
# Of the lines of ADDRESS and INDIRECT, those not 0 (a total or a workbook
# line) or not "unproven" (a function line).
others_not_zero() { new_lines "$1" | grep -E "^[a-z0-9]+	(whole[.](changed[.])?fn[.]|)($(fns_re "$OTHER_FNS"))([.][a-z_]+)?	" | awk -F'\t' '($1 == "function" && $3 != "unproven") || ($1 != "function" && $3 != "0")' | wc -l | tr -d ' '; }
# The workbooks that call one of the six: the ids of the fresh output's
# lines <id> whole.fn.<F>.read above 0, F one of the six.
six_books() { awk -F'\t' -v fns=" $NEW_FNS " '$1 ~ /^[0-9a-f]{12}$/ && $2 ~ /^whole[.]fn[.][A-Z]+[.]read$/ && $3 > 0 { split($2, p, "."); if (index(fns, " " p[3] " ")) print $1 }' "$1" | sort -u; }
# The changed lines of two outputs, the new lines taken out of each: one
# line "<id or kind> <key> <before> <after> <calls one of the six:
# yes|no|->" for each key whose count differs or that one side lacks
# ("none"). A workbook's line names whether the workbook calls one of the
# six (by the first file, the fresh output's such workbooks); a total's,
# "-".
changed() {
  # The three files are told apart by their order; an empty one would be
  # skipped, so each is given with a first line: the list with a header,
  # the outputs as they are (never empty).
  awk -F'\t' -v OFS='\t' '
    FNR == 1 { file++ }
    file == 1 { if (FNR > 1) six[$1] = 1; next }
    file == 2 { k = $1 OFS $2; b[k] = $3; seen[k] = 1; next }
    { k = $1 OFS $2; a[k] = $3; seen[k] = 1 }
    END {
      for (k in seen) {
        x = (k in b) ? b[k] : "none"; y = (k in a) ? a[k] : "none"
        if (x != y) { split(k, p, OFS); c = (p[1] ~ /^[0-9a-f]{12}$/) ? ((p[1] in six) ? "yes" : "no") : "-"; print p[1], p[2], x, y, c }
      }
    }' <(echo "six:"; cat "$1") "$2" "$3" | sort
}
# Of the changed lines, those not explained by the six (ruling G 6): a
# workbook's line in a workbook that calls none of them; a total whose
# change is not the sum of its key's changes in the workbooks; any other
# line (a summary or function line).
unexplained() {
  awk -F'\t' '
    $5 == "yes" { d[$2] += ($4 == "none" ? 0 : $4) - ($3 == "none" ? 0 : $3); next }
    $5 == "no" { bad++; next }
    $1 == "total" { t[$2] = ($4 == "none" ? 0 : $4) - ($3 == "none" ? 0 : $3); next }
    { bad++ }
    END { for (k in t) if (t[k] != d[k]) bad++; for (k in d) if (!(k in t) && d[k] != 0) bad++; print bad + 0 }' "$1"
}

whole() {
  note "## the counts over the 39 (the spec's acceptance; ruling G 6)"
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
  RECORD_SAME=no
  [ "$ex|$al" = "$rex|$ral" ] && RECORD_SAME=yes
  note "the counts over the 39 are the record's: $RECORD_SAME (a change may come from workbooks that call one of the six alone; the line comparison below says whether it does, ruling G 6)"

  note "### the line comparison with P2's logged --whole output (ruling G 6)"
  SHOW="sha256sum <build>/m12p2-p2/logged/whole.txt"
  run "$W/base-sha" sha256sum "$BASE_WHOLE"
  check "the base is P2's logged output (sha256 ${BASE_WHOLE_SHA:0:8}...)" same "$(cut -d' ' -f1 "$W/base-sha")" "$BASE_WHOLE_SHA"
  check "the base names none of the 6 and not the new class (0 lines)" same "$(new_lines "$BASE_WHOLE" | wc -l | tr -d ' ') $(class_lines "$BASE_WHOLE" | wc -l | tr -d ' ')" "0 0"
  note "total and function lines of the 6 in the fresh output: $(new_agg "$wh" | wc -l | tr -d ' ') (want $NEW_LINES_WANT: 6 x 7 total lines, 6 function lines)"
  check "the fresh output gains exactly $NEW_LINES_WANT total and function lines for the 6" same "$(new_agg "$wh" | wc -l | tr -d ' ')" "$NEW_LINES_WANT"
  note "the total and function lines of the 6:"
  new_agg "$wh"
  note "the workbook lines of the 6 in the fresh output: $(new_books "$wh" | wc -l | tr -d ' ')"
  new_books "$wh"
  check "each line of ADDRESS and INDIRECT is 0 (a total or a workbook line) or unproven (a function line)" same "$(others_not_zero "$wh")" 0
  note "the new class's lines in the fresh output (ruling G 6):"
  class_lines "$wh"
  check "the new class $NEW_CLASS has $NEW_CLASS_LINES lines, each a total of 0" sub 'same "$(class_lines "$wh" | wc -l | tr -d " ")" "$NEW_CLASS_LINES" && same "$(class_lines "$wh" | awk -F"\t" "\$1 != \"total\" || \$3 != \"0\"" | wc -l | tr -d " ")" 0'
  six_books "$wh" >"$W/six-books"
  note "the workbooks that call one of the six (a line <id> whole.fn.<F>.read above 0): $(wc -l <"$W/six-books" | tr -d ' ')"
  cat "$W/six-books"
  without_new "$wh" >"$W/rest.txt"
  changed "$W/six-books" "$BASE_WHOLE" "$W/rest.txt" >"$W/changed"
  note "the changed lines, the 6's and the new class's taken out (id or kind, key, before, after, the workbook calls one of the six): $(wc -l <"$W/changed" | tr -d ' ')"
  cat "$W/changed"
  UNEXPLAINED=$(unexplained "$W/changed")
  check "every changed line is in a workbook that calls one of the six, or a total that is the sum of such lines (ruling G 6)" same "$UNEXPLAINED" 0
  [ "$UNEXPLAINED" = 0 ] || finding "$UNEXPLAINED changed line(s) of the --whole output not explained by a workbook that calls one of the six (printed above: ids, keys and counts)"
  check "the counts over the 39 are the record's, or the line comparison explains each change by the six" sub '[ "$RECORD_SAME" = yes ] || [ "$UNEXPLAINED" = 0 ]'
  SHOW="diff <build>/m12p2-p2/logged/whole.txt <the fresh output without the new lines>"
  run "$W/rest-diff" diff "$BASE_WHOLE" "$W/rest.txt"
  note "the rest is the base, byte for byte: $([ "$RC" = 0 ] && echo yes || echo no)"
  printf 'total\twhole.fn.LOOKUP.read\t0\nabcdef012345\twhole.fn.LOOKUP.read\t2\ntotal\twhole.fn.VLOOKUP.read\t0\ntotal\twhole.fn.COLUMN.read\t0\nfunction\tINDIRECT\tunproven\nabcdef012345\twhole.fn.ADDRESS.agree\t1\nfunction\tSUM\tproven\ntotal\twhole.fn.SUM.read\t3\ntotal\twhole.changed.fn.COLUMNS\t0\ntotal\twhole.refused.reference_style_not_read\t0\ntotal\tby.whole.excel.refused.reference_style_not_read\t0\n' >"$RUN/ctl-new.txt"
  accept "of a planted output, the reader takes the five lines of the 6 (not VLOOKUP's, COLUMN's or SUM's)" same "$(new_lines "$RUN/ctl-new.txt" | wc -l | tr -d ' ')" 5
  accept "of them, the one of ADDRESS and INDIRECT that is not 0 is counted (1), so the check fails on it" same "$(others_not_zero "$RUN/ctl-new.txt")" 1
  accept "the class reader takes the planted output's two lines of the new class, and the rest keeps 4 lines" same "$(class_lines "$RUN/ctl-new.txt" | wc -l | tr -d ' ') $(without_new "$RUN/ctl-new.txt" | wc -l | tr -d ' ')" "2 4"
  printf 'abcdef012345\twhole.fn.VLOOKUP.read\t3\n111111111111\twhole.fn.HYPERLINK.read\t1\n222222222222\twhole.fn.LOOKUP.read\t0\n' >>"$RUN/ctl-new.txt"
  accept "the planted output's workbooks that call one of the six are abcdef012345 and 111111111111 (not 222222222222, whose count is 0)" same "$(six_books "$RUN/ctl-new.txt" | tr '\n' ' ')" "111111111111 abcdef012345 "
  printf 'abcdef012345\n' >"$RUN/ctl-six"
  printf 'total\twhole.kept.other_function\t5\ntotal\twhole.agree.computed\t1\nabcdef012345\twhole.kept.other_function\t2\n111111111111\twhole.read\t4\nsummary\twhole\tyes\n' >"$RUN/ctl-base"
  printf 'total\twhole.kept.other_function\t3\ntotal\twhole.agree.computed\t3\nabcdef012345\twhole.agree.computed\t2\n111111111111\twhole.read\t4\nsummary\twhole\tyes\n' >"$RUN/ctl-fresh"
  changed "$RUN/ctl-six" "$RUN/ctl-base" "$RUN/ctl-fresh" >"$RUN/ctl-changed"
  accept "of a planted pair whose change is a calling workbook's two lines and the two totals they sum to, four lines change and none is unexplained" same "$(wc -l <"$RUN/ctl-changed" | tr -d ' ') $(unexplained "$RUN/ctl-changed")" "4 0"
  printf 'total\twhole.kept.other_function\t3\ntotal\twhole.agree.computed\t3\nabcdef012345\twhole.agree.computed\t2\n111111111111\twhole.read\t5\nsummary\twhole\tyes\n' >"$RUN/ctl-fresh2"
  changed "$RUN/ctl-six" "$RUN/ctl-base" "$RUN/ctl-fresh2" >"$RUN/ctl-changed2"
  accept "the same pair with one more change, in a workbook that calls none of the six, gives that line (no) and one unexplained" same "$(grep -c -E '	no$' "$RUN/ctl-changed2") $(unexplained "$RUN/ctl-changed2")" "1 1"
  printf 'total\twhole.kept.other_function\t4\ntotal\twhole.agree.computed\t3\nabcdef012345\twhole.agree.computed\t2\n111111111111\twhole.read\t4\nsummary\twhole\tyes\n' >"$RUN/ctl-fresh3"
  changed "$RUN/ctl-six" "$RUN/ctl-base" "$RUN/ctl-fresh3" >"$RUN/ctl-changed3"
  accept "the same pair with a total that is not the sum of the calling workbook's change gives one unexplained" same "$(unexplained "$RUN/ctl-changed3")" 1
}

remove_targets() {
  local d
  for d in "$TR" "$SR"; do [ -e "$d" ] && rm -rf "$d"; done
  if [ -e "$TR" ] || [ -e "$SR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M12 part 2 P3 run log (specs/0069-calc-functions-fourth-set.md, \"Lookup (P3)\"; planning's ruling G)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory"
  note "root: <size-root> stands for <run>/size-target, the size builds' directory"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <build>/m12p2-p3, the phase's directory"
  note "root: <build> stands for <home>/.cache/emend-build, the phases' directories"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m12p2-p3-run.sh $MODE $AT_ARG"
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
