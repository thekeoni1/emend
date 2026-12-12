#!/usr/bin/env bash
# Milestone 11 part 1 P1 (specs/0061-calc-survey-and-parser.md, "The survey
# (P1)", and planning's P1 brief): the gate at the code commit, the
# calculation survey over the corpus on the host, its agreement with
# Milestone 10 part 1's survey where the two count the same thing, the
# printing rule checked over the survey's own output, and the record.
#
# Usage: RUN_DIR=<dir> bash m11p1-p1-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/survey.txt (the survey's stdout) and
# RUN_DIR/record.md (RUN_DIR must not exist and must be under the phase
# directory). <code commit> must be HEAD and the tree clean; its parent is
# the doc commit. It builds into RUN_DIR/target and removes it last. It
# changes no file of the repository; the record and survey.txt are copied
# into the tree by hand after the run.
#
# The corpus is read by the survey alone. This script counts the corpus
# directory's files with find | wc -l and never prints a file name. The
# survey's output goes to survey.txt and is not printed into the log; the
# log prints its sha256, its line counts and the checks over it.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else, except where a
# line says the output went to a file; every line the script itself prints
# begins "# ". A check prints "# <what>: as-expected" or "# <what>: no"; a
# control "# control: <what>: ..."; a result that is not a failure of the
# run prints "# FINDING: ...". The roots <target-root>, <run>, <phase>,
# <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m11p1-p1-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm basename env bash cargo rustc rustup find df du rm"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p1-p1
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly W=$RUN/work
readonly OUT=$RUN/survey.txt
readonly REC=$RUN/record.md
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main), the local 0060 close-out record commit
# that the doc commit follows, and the doc commit's three files with the
# brief's sha256.
readonly BASE=3f3f6b62b5a21a46ef530ec65d60fc4fec5c1949
readonly PREV=6af546393625f48e048d23608f9edce35dd2e561
readonly DOC_FILES="ROADMAP.md specs/0060-size-figures-at-one-commit.md specs/0061-calc-survey-and-parser.md "
readonly DOC_SHAS="58c174b9a23440b3028d390c2a680e3a2cdc7528b16c4ecee3d45c0ac83a99ac b5f231ee07031ce044efbbddf3725e9d497be1360a82c5db0e92934d1622682b 967447b9459c6d21da926ec4925665c4d4de151c0db8d6fdb48135669f2086e6 "
readonly M10=records/logs/m10p1-p2/survey.txt
readonly FUNCS=tools/ref-survey/src/functions.rs
readonly WANT_BOOKS=39
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'

FAILS=0
OKS=0
FINDINGS=0
STOP=0
FINDING_TEXT=()
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); FINDING_TEXT+=("$1"); }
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
EMDASH=$(printf '\342\200\224')
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
blob_sha() { git show "$1:$2" | sha256sum | cut -d' ' -f1; }
# total <file> <key>: the count of a "total" line, or "none".
total() { awk -F'\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
summary() { awk -F'\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }

header() {
  note "M11 part 1 P1 run log (specs/0061-calc-survey-and-parser.md, \"The survey (P1)\"; planning's P1 brief)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p1-p1, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p1-p1-run.sh $MODE $AT_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

env_check() {
  note "## the environment"
  SHOW="df -B1 --output=avail <phase>"
  run "$W/free" df -B1 --output=avail "$PHASE"
  local free
  free=$(tail -n 1 "$W/free" | tr -d ' ')
  digits "$free" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building"; return 1; fi
  ok "at least 40 GiB free before building"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; return 1; fi
  ok "ANTHROPIC_API_KEY is unset"
  local v
  for v in CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_CRATES_IO_TOKEN; do
    if [ -n "${!v+set}" ]; then note "$v: present"; bad "$v is absent"; else note "$v: absent"; ok "$v is absent"; fi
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

# commits: sets CODE, DOC.
commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOC=$(git rev-parse --verify "$CODE^1")
  run "$W/log" git log -3 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the doc commit's parent is $PREV (the 0060 close-out record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  check "that commit's parent is $BASE (main, pushed)" same "$(git rev-parse "$PREV^1")" "$BASE"
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$CODE" "$DOC"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  run "$W/doc-names" git diff --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md, specs/0060 and specs/0061 alone" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's three files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  run "$W/code-names" git diff --name-only "$DOC" "$CODE"
  check "the code commit names Cargo.lock, Cargo.toml and tools/calc-survey alone" same "$(names "$W/code-names")" "Cargo.lock Cargo.toml tools/calc-survey/Cargo.toml tools/calc-survey/src/analyse.rs tools/calc-survey/src/book.rs tools/calc-survey/src/main.rs "
  SHOW="git diff --name-only $BASE $CODE -- crates/emend"
  run "$W/emend-names" git diff --name-only "$BASE" "$CODE" -- crates/emend
  check "crates/emend (its sources, manifest and template) unchanged since ${BASE:0:7} (no name)" same "$RC:$(wc -c <"$W/emend-names" | tr -d ' ')" "0:0"
  # The lock file's packages, before and after: exactly calc-survey added.
  git show "$BASE:Cargo.lock" | grep -E '^name = ' | sort >"$W/lock-base"
  git show "$CODE:Cargo.lock" | grep -E '^name = ' | sort >"$W/lock-code"
  SHOW="comm -3 <the lock's package names at ${BASE:0:7}> <at the code commit>"
  run "$W/lock-comm" comm -3 "$W/lock-base" "$W/lock-code"
  check "the root lock file gains calc-survey and no other package, and loses none" eval '[ -s "$W/lock-base" ] && same "$(tr -d "\t" <"$W/lock-comm")" "name = \"calc-survey\""'
  SHOW="git diff $DOC $CODE -- Cargo.toml"
  run "$W/root-diff" git diff "$DOC" "$CODE" -- Cargo.toml
  check "the root manifest's one change is the member tools/calc-survey" same "$(grep -E '^[-+][^-+]' "$W/root-diff" | tr '\n' '|')" '+    "tools/calc-survey",|'
  check "the tool's manifest says publish = false and depends on emend alone (zip a dev-dependency)" eval 'm=$(git show "$CODE:tools/calc-survey/Cargo.toml"); printf "%s\n" "$m" | grep -q -x "publish = false" && same "$(printf "%s\n" "$m" | awk "/^\\[dependencies\\]/ { on = 1; next } /^\\[/ { on = 0 } on && /=/" )" "emend = { path = \"../../crates/emend\", features = [\"refs\", \"metadata\"] }"'
  check "no U+2014 and no non-ASCII byte in the code commit's files" eval 'for f in $(cat "$W/code-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
}

gate() {
  note "## the gate, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root>/main scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR/main" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
  note "## the survey's tests on both targets"
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p calc-survey"
  run "$W/test-host" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p calc-survey
  check "the survey's tests pass on the host (exit 0, 'test result: ok. 30 passed')" eval 'same "$RC" 0 && grep -q -E "^test result: ok\. 30 passed; 0 failed" "$W/test-host"'
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked -p calc-survey --target i686-unknown-linux-musl"
  run "$W/test-i686" env CARGO_TARGET_DIR="$TR/main" cargo test --locked -p calc-survey --target i686-unknown-linux-musl
  check "the survey's tests pass on i686 (exit 0, 'test result: ok. 30 passed')" eval 'same "$RC" 0 && grep -q -E "^test result: ok\. 30 passed; 0 failed" "$W/test-i686"'
}

# The allowed lines of the survey's output: the rule lines exactly as
# `--rules` prints them; then an id, total or summary, a key, and a count
# (or yes or no for a summary). A key is lower case, digits, _ and dots,
# or function.<NAME> / volatile.<NAME> whose NAME is on the standard's list.
# allowed_bad <file> <rules file> <list file>: prints the count of lines
# that are not allowed.
allowed_bad() {
  local f=$1 rules=$2 list=$3 nr
  nr=$(wc -l <"$rules" | tr -d ' ')
  {
    head -n "$nr" "$f" | cmp -s - "$rules" || echo "rules"
    tail -n +"$((nr + 1))" "$f" | awk -F'\t' -v list="$list" '
      BEGIN { while ((getline n < list) > 0) ok[n] = 1 }
      {
        if (NF != 3) { print "fields"; next }
        if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
        if ($1 == "summary") { if ($2 !~ /^[a-z_]+$/ || $3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
        if ($3 !~ /^[0-9]+$/) { print "count"; next }
        if ($2 ~ /^(function|volatile)\.[A-Z0-9.]+$/) { n = $2; sub(/^[a-z]+\./, "", n); if (!(n in ok)) print "name"; next }
        if ($2 !~ /^[a-z0-9_]+(\.[a-z0-9_]+)*$/) print "key"
      }'
  } | wc -l | tr -d ' '
}

survey() {
  note "## the survey over the corpus, on the host"
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo build --locked --release -p calc-survey"
  run "$W/build" env CARGO_TARGET_DIR="$TR/main" cargo build --locked --release -p calc-survey
  check "the survey builds (exit 0)" same "$RC" 0
  local bin=$TR/main/release/calc-survey
  SHOW="<target-root>/main/release/calc-survey --rules"
  run "$W/rules" "$bin" --rules
  check "--rules exits 0 and prints twelve rule lines" same "$RC:$(wc -l <"$W/rules" | tr -d ' ')" "0:12"
  echo "\$ <target-root>/main/release/calc-survey <corpus> (stdout to <run>/survey.txt, not printed here; stderr below)"
  "$bin" "$CORPUS" >"$OUT" 2>"$W/survey.err"
  SURVEY_RC=$?
  cat "$W/survey.err"
  note "survey exit status: $SURVEY_RC"
  note "survey.txt: $(wc -l <"$OUT" | tr -d ' ') lines; $(grep -c '^rule' "$OUT") rule, $(grep -c -E '^[0-9a-f]{12}	' "$OUT") by workbook id, $(grep -c '^total' "$OUT") total, $(grep -c '^summary' "$OUT") summary; sha256 $(sha256sum <"$OUT" | cut -d' ' -f1)"
  check "the survey exits 0 with nothing on stderr" same "$SURVEY_RC:$(wc -c <"$W/survey.err" | tr -d ' ')" "0:0"
  check "the survey read $WANT_BOOKS workbooks and no other file, and is whole" same "$(summary "$OUT" workbooks):$(summary "$OUT" other_files):$(total "$OUT" workbook.read):$(total "$OUT" workbook.unreadable):$(summary "$OUT" whole)" "$WANT_BOOKS:0:$WANT_BOOKS:0:yes"
  check "the plan accounts for every formula cell" same "$(summary "$OUT" plan_accounts_for_every_formula_cell):$(summary "$OUT" planned)" "yes:$(summary "$OUT" formula_cells)"
  run "$W/summary" grep '^summary' "$OUT"

  note "## the printing rule over the survey's own output"
  grep -E '^    "[A-Z0-9.]+",$' "$FUNCS" | tr -d ' ",' >"$W/list"
  note "the standard's list read from $FUNCS: $(wc -l <"$W/list" | tr -d ' ') names"
  check "the list holds the standard's names (more than 300, SUM among them, sorted)" eval '[ "$(wc -l <"$W/list" | tr -d " ")" -gt 300 ] && grep -q -x SUM "$W/list" && sort -c "$W/list"'
  check "every line of survey.txt is an allowed line (count of others 0)" same "$(allowed_bad "$OUT" "$W/rules" "$W/list")" 0
  { cat "$W/rules"; printf 'total\tfunction.SUM\t3\n'; } >"$RUN/ctl-good.txt"
  accept "a planted output of the rules and one listed function reads 0" same "$(allowed_bad "$RUN/ctl-good.txt" "$W/rules" "$W/list")" 0
  { cat "$W/rules"; printf 'total\tfunction.SECRETNAME\t1\n0123456789ab\tholds.no_function\tsome text\nfree text\n'; } >"$RUN/ctl-bad.txt"
  accept "a planted output with an unlisted name, a text count and a free line reads exactly 3" same "$(allowed_bad "$RUN/ctl-bad.txt" "$W/rules" "$W/list")" 3
  { head -n 3 "$W/rules"; printf 'total\tfunction.SUM\t3\n'; } >"$RUN/ctl-rules.txt"
  accept "a planted output whose rule lines are cut short reads at least 1" not same "$(allowed_bad "$RUN/ctl-rules.txt" "$W/rules" "$W/list")" 0

  note "## the agreement with Milestone 10 part 1's survey ($M10), read from that file"
  local pair m10key mykey a b
  for pair in "summary:workbooks:summary:workbooks" "total:place.cell_formula:total:formula.texts" "total:formulas.shared_member:total:formula.shared_member" "total:formulas.array:total:formula.array" "total:formulas.data_table:total:formula.data_table" "total:formulas.shared_master:total:formula.shared_master"; do
    IFS=: read -r _ m10key _ mykey <<<"$pair"
    if [ "${pair%%:*}" = summary ]; then a=$(summary "$M10" "$m10key"); b=$(summary "$OUT" "$mykey"); else a=$(total "$M10" "$m10key"); b=$(total "$OUT" "$mykey"); fi
    note "M10 $m10key $a; this survey $mykey $b"
    check "both were read (digits)" eval 'digits "$a" && digits "$b"'
    if [ "$a" != "$b" ]; then
      finding "this survey's $mykey is $b, Milestone 10 part 1's $m10key is $a: a STOP"
      STOP=1
    fi
  done
  # Function calls: M10's spans.function counts function spans over every
  # formula place (cells, defined names, print areas and titles, CF, DV,
  # charts, tables, ext), and its file has no split by place; this survey
  # counts cells alone. So a cell-only count at most M10's is reported as a
  # FINDING for planning's ruling, not a stop; a count above it is a stop.
  a=$(total "$M10" spans.function); b=$(total "$OUT" calls.function)
  note "M10 spans.function (all formula places) $a; this survey calls.function (worksheet cells alone) $b"
  check "both were read (digits)" eval 'digits "$a" && digits "$b"'
  if digits "$a" && digits "$b" && [ "$b" -le "$a" ]; then
    [ "$a" = "$b" ] || finding "function calls: this survey's calls.function (cells alone) is $b, Milestone 10 part 1's spans.function (all formula places) is $a, a difference of $((a - b)) outside worksheet cells as far as these files show; for ruling, not a stop"
  else
    finding "function calls: this survey's calls.function is $b, above Milestone 10 part 1's spans.function $a over all places: a STOP"
    STOP=1
  fi
  check "M10's cell formulas and function calls read 262987 and 6568, the spec's figures" same "$(total "$M10" place.cell_formula):$(total "$M10" spans.function)" "262987:6568"
  printf 'total\tspans.function\t6568\nsummary\tworkbooks\t39\n' >"$RUN/ctl-m10.txt"
  accept "the readers take exactly 6568 and 39 from a planted file, and none for an absent key" same "$(total "$RUN/ctl-m10.txt" spans.function):$(summary "$RUN/ctl-m10.txt" workbooks):$(total "$RUN/ctl-m10.txt" nothing)" "6568:39:none"
}

record() {
  note "## the record"
  local date short name g
  date=$(date -u +%Y-%m-%d); short=$(git rev-parse --short=7 "$CODE")
  name="calc-survey-$date-$short.md"
  t() { total "$OUT" "$1"; }
  {
    printf '# The calculation survey: %s-%s\n\n' "$date" "$short"
    printf 'Milestone 11 part 1 P1 (`specs/0061-calc-survey-and-parser.md`, "The\n'
    printf 'survey (P1)"): `tools/calc-survey` at %s over the corpus\n' "$CODE"
    printf 'of %s workbooks, run once by `records/logs/m11p1-p1/run.log`. Its whole\n' "$(summary "$OUT" workbooks)"
    printf 'output is `records/logs/m11p1-p1/survey.txt`; every figure below is a\n'
    printf '`total` or `summary` line of that file. The counting rules are the\n'
    printf 'file'"'"'s first twelve lines, repeated here.\n\n'
    printf '## The counting rules\n\n'
    awk -F'\t' '{ printf "%s. %s\n", $2, $3 }' "$W/rules"
    printf '\n## Agreement with Milestone 10 part 1\n\n'
    printf '| This survey | Count | `records/logs/m10p1-p2/survey.txt` | Count |\n| --- | --- | --- | --- |\n'
    printf '| workbooks | %s | workbooks | %s |\n' "$(summary "$OUT" workbooks)" "$(summary "$M10" workbooks)"
    printf '| `formula.texts` | %s | `place.cell_formula` | %s |\n' "$(t formula.texts)" "$(total "$M10" place.cell_formula)"
    printf '| `calls.function` | %s | `spans.function` | %s |\n' "$(t calls.function)" "$(total "$M10" spans.function)"
    printf '| `formula.shared_master` | %s | `formulas.shared_master` | %s |\n' "$(t formula.shared_master)" "$(total "$M10" formulas.shared_master)"
    printf '| `formula.shared_member` | %s | `formulas.shared_member` | %s |\n' "$(t formula.shared_member)" "$(total "$M10" formulas.shared_member)"
    printf '| `formula.array` | %s | `formulas.array` | %s |\n' "$(t formula.array)" "$(total "$M10" formulas.array)"
    printf '| `formula.data_table` | %s | `formulas.data_table` | %s |\n' "$(t formula.data_table)" "$(total "$M10" formulas.data_table)"
    printf '\n## The plan\n\n'
    printf 'Each formula cell is under one plan key (rule 12): %s formula cells,\n' "$(summary "$OUT" formula_cells)"
    printf '%s planned.\n\n' "$(summary "$OUT" planned)"
    printf '| Part | Key | Formula cells |\n| --- | --- | --- |\n'
    printf '| 2, no function | `plan.part2` | %s |\n' "$(t plan.part2)"
    printf '| 3 and 4, listed functions | `plan.part3_4` | %s |\n' "$(t plan.part3_4)"
    printf '| 5, names, tables, shared members | `plan.part5` | %s |\n' "$(t plan.part5)"
    for g in unlexed no_cached array data_table other_workbook other_function volatile unread_token deleted_sheet unresolved_name member_without_master; do
      printf '| kept | `plan.kept.%s` | %s |\n' "$g" "$(t "plan.kept.$g")"
    done
    for g in workbook sheet formula holds cached name span calls function volatile op lit token depth args refs refcount area max plan; do
      printf '\n## `%s.`\n\n| Key | Total |\n| --- | --- |\n' "$g"
      awk -F'\t' -v g="$g." '$1 == "total" && index($2, g) == 1 { printf "| `%s` | %s |\n", $2, $3 }' "$OUT"
    done
  } >"$REC"
  RECNAME=$name
  note "the record's name: records/$name"
  note "the record's sha256: $(sha256sum <"$REC" | cut -d' ' -f1)"
  check "the record is not empty and is ASCII alone, with no U+2014" eval '[ -s "$REC" ] && [ -z "$(LC_ALL=C tr -d "\n -~" <"$REC")" ] && [ "$(grep -c -F "$EMDASH" "$REC")" = 0 ]'
  check "every total line of survey.txt is a row of the record (key and count)" eval '[ "$(grep -c "^total" "$OUT")" -gt 0 ] && same "$(awk -F"\t" "\$1 == \"total\" { print \"| \`\" \$2 \"\` | \" \$3 \" |\" }" "$OUT" | grep -v -x -F -f "$REC" | wc -l | tr -d " ")" 0'
  note "the record, as written:"
  sed 's/^/#     /' "$REC"
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m11)" emend-no-such-tool-m11 && not tools_missing emend-no-such-tool-m11 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

remove_target() {
  note "## the run's target removed, last"
  if [ -d "$TR" ]; then
    SHOW="du -s -B1 <target-root>"
    run "$W/target-size" du -s -B1 "$TR"
    SHOW='rm -r "${TR:?}"'
    run "$W/target-rm" rm -r "${TR:?}"
  fi
  if [ -e "$TR" ]; then note "the run's target is removed: no"; else note "the run's target is removed: yes"; fi
}

main() {
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  gate
  survey
  record
  end_checks
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "FINDING lines: $FINDINGS"
  note "STOP: $STOP"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$STOP" -eq 0 ] || rc=1
  remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
