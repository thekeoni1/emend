#!/usr/bin/env bash
# Milestone 11 part 1 P2 (specs/0061-calc-survey-and-parser.md, "The parser
# (P2)", planning's ruling B and P2 brief): the gate at the code commit
# with the new member, the crate's tests on both targets, the parser's
# corpus proof on the host, the printing rule over the proof's own output,
# the core's budget probe, the parser's section bytes for information, and
# the record.
#
# Usage: RUN_DIR=<dir> bash m11p1-p2-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/proof.txt (the proof's stdout) and
# RUN_DIR/record.md (RUN_DIR must not exist and must be under the phase
# directory). <code commit> must be HEAD and the tree clean; its parent is
# the doc commit. It builds into RUN_DIR/target and RUN_DIR/size-target and
# removes both last. It changes no file of the repository; the record and
# proof.txt are copied into the tree by hand after the run.
#
# The corpus is read by the proof alone. This script counts the corpus
# directory's files with find | wc -l and never prints a file name. The
# proof's output goes to proof.txt and is not printed into the log; the log
# prints its sha256, its line counts and the checks over it.
#
# The parser's section bytes (for information, the spec's "Size"): two
# throwaway consumers written into RUN_DIR, outside the repository, one
# calling emend::refs::spans and one emend_calc::parser::parse and
# print_back, each built for i686 musl with the workspace's size profile
# (copied into their manifest) against the repository's crates by path,
# with the repository's lock file and toolchain file copied beside them and
# cargo offline. Their difference is printed and gates nothing.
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
# run prints "# FINDING: ...". The roots <target-root>, <size-root>, <run>,
# <phase>, <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m11p1-p2-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm basename env bash cargo rustc rustup find df du rm cp stat size"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p1-p2
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly W=$RUN/work
readonly OUT=$RUN/proof.txt
readonly REC=$RUN/record.md
readonly BINS=$RUN/bins
readonly CP=$RUN/calc-size
mkdir -p "$W" "$BINS" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main); the P1 record commit the doc commit
# follows; the doc commit's two files with the brief's sha256.
readonly BASE=3f3f6b62b5a21a46ef530ec65d60fc4fec5c1949
readonly PREV=ae1ba27f0475b60012400ec9c23535085905fbf3
readonly DOC_FILES="ROADMAP.md specs/0061-calc-survey-and-parser.md "
readonly DOC_SHAS="3280f5d44d5b16d660e2406447699b573985cac9a01b6bbc71a35064088a897b 40b84395b8b01743598b88a5014ed7bddc1cb857737b2c07e74673f0257a89fc "
readonly CODE_FILES="Cargo.lock Cargo.toml crates/emend-calc/Cargo.toml crates/emend-calc/src/lib.rs crates/emend-calc/src/parser.rs crates/emend-calc/src/parser/tests.rs tools/calc-survey/Cargo.toml tools/calc-survey/src/main.rs tools/calc-survey/src/proof.rs "
readonly P1_SURVEY=records/logs/m11p1-p1/survey.txt
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly CRATE_TESTS=17
readonly TOOL_TESTS=33
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'

FAILS=0
OKS=0
FINDINGS=0
STOP=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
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
EMDASH=$(printf '\342\200\224')
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
blob_sha() { git show "$1:$2" | sha256sum | cut -d' ' -f1; }
# total <file> <key>: the count of a "total" line, or "none".
total() { awk -F'\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
summary() { awk -F'\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
# The readers of a `size -A` output: the Total line's figure and the count
# of symbol or debug sections (0 when stripped).
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }

header() {
  note "M11 part 1 P2 run log (specs/0061-calc-survey-and-parser.md, \"The parser (P2)\"; planning's ruling B and P2 brief)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository's packages"
  note "root: <size-root> stands for <run>/size-target, this run's build directory for the size builds"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p1-p2, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p1-p2-run.sh $MODE $AT_ARG"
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
  run "$W/log" git log -4 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the doc commit's parent is $PREV (the P1 record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  SHOW="git merge-base --is-ancestor $BASE $PREV"
  run "$W/ancestor" git merge-base --is-ancestor "$BASE" "$PREV"
  check "$BASE (main, pushed) is an ancestor of the P1 record" same "$RC" 0
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$CODE" "$DOC"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  run "$W/doc-names" git diff --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0061 alone" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's two files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  run "$W/code-names" git diff --name-only "$DOC" "$CODE"
  check "the code commit names the root manifest and lock, crates/emend-calc and tools/calc-survey alone" same "$(names "$W/code-names")" "$CODE_FILES"
  SHOW="git diff --name-only $BASE $CODE -- crates/emend"
  run "$W/emend-names" git diff --name-only "$BASE" "$CODE" -- crates/emend
  check "crates/emend (its sources, manifest and template) unchanged since ${BASE:0:7} (no name)" same "$RC:$(wc -c <"$W/emend-names" | tr -d ' ')" "0:0"
  # The lock file's packages, before and after: exactly emend-calc added.
  git show "$DOC:Cargo.lock" | grep -E '^name = ' | sort >"$W/lock-doc"
  git show "$CODE:Cargo.lock" | grep -E '^name = ' | sort >"$W/lock-code"
  SHOW="comm -3 <the lock's package names at the doc commit> <at the code commit>"
  run "$W/lock-comm" comm -3 "$W/lock-doc" "$W/lock-code"
  check "the root lock file gains emend-calc and no other package, and loses none (the proof is a mode of calc-survey, not a new package)" eval '[ -s "$W/lock-doc" ] && same "$(tr -d "\t" <"$W/lock-comm")" "name = \"emend-calc\""'
  SHOW="git diff $DOC $CODE -- Cargo.toml"
  run "$W/root-diff" git diff "$DOC" "$CODE" -- Cargo.toml
  check "the root manifest's one change is the member crates/emend-calc" same "$(grep -E '^[-+][^-+]' "$W/root-diff" | tr '\n' '|')" '+    "crates/emend-calc",|'
  check "emend-calc's manifest: publish = false, edition and rust-version from the workspace, and emend with refs its one dependency" eval '
    m=$(git show "$CODE:crates/emend-calc/Cargo.toml")
    printf "%s\n" "$m" | grep -q -x "publish = false" &&
    printf "%s\n" "$m" | grep -q -x "edition.workspace = true" &&
    printf "%s\n" "$m" | grep -q -x "rust-version.workspace = true" &&
    same "$(printf "%s\n" "$m" | awk "/^\\[/ { on = (\$0 ~ /dependencies\\]\$/) ; next } on && /=/")" "emend = { path = \"../emend\", features = [\"refs\"] }"'
  check "calc-survey's dependencies are emend and emend-calc alone (zip a dev-dependency)" same "$(git show "$CODE:tools/calc-survey/Cargo.toml" | awk '/^\[dependencies\]/ { on = 1; next } /^\[/ { on = 0 } on && /=/' | cut -d' ' -f1 | tr '\n' ' ')" "emend emend-calc "
  SHOW="git grep -n unsafe $CODE -- crates/emend-calc/src"
  run "$W/unsafe" git grep -n unsafe "$CODE" -- crates/emend-calc/src
  check "the one line of crates/emend-calc/src holding \"unsafe\" is the crate's #![forbid(unsafe_code)]" same "$(cut -d: -f2- "$W/unsafe")" "crates/emend-calc/src/lib.rs:8:#![forbid(unsafe_code)]"
  check "no U+2014 and no non-ASCII byte in the code commit's files" eval 'for f in $(cat "$W/code-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
}

gate() {
  note "## the gate, both targets, with the new member"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
  note "## emend-calc's and calc-survey's tests on both targets"
  local pkg want t
  for pkg in "emend-calc:$CRATE_TESTS" "calc-survey:$TOOL_TESTS"; do
    want=${pkg#*:}; pkg=${pkg%%:*}
    SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p $pkg"
    run "$W/test-$pkg-host" env CARGO_TARGET_DIR="$TR" cargo test --locked -p "$pkg"
    check "$pkg's tests pass on the host (exit 0, 'test result: ok. $want passed')" eval 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$W/test-$pkg-host"'
    SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p $pkg --target $I686"
    run "$W/test-$pkg-i686" env CARGO_TARGET_DIR="$TR" cargo test --locked -p "$pkg" --target "$I686"
    check "$pkg's tests pass on i686 (exit 0, 'test result: ok. $want passed')" eval 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$W/test-$pkg-i686"'
  done
  for t in the_depth_limit_holds_at_the_limit_and_refuses_one_past_it the_parser_print_and_drop_need_a_small_stack_at_the_limit the_print_back_is_the_text_byte_for_byte_over_a_generated_set each_refusal_class every_pair_of_binary_operators_groups_by_precedence_then_left_to_right; do
    check "the test $t passed on both targets" eval 'grep -q -x "test parser::tests::$t ... ok" "$W/test-emend-calc-host" && grep -q -x "test parser::tests::$t ... ok" "$W/test-emend-calc-i686"'
  done
  SHOW="git grep -n 'pub const MAX_DEPTH' $CODE -- crates/emend-calc/src"
  run "$W/depth" git grep -n 'pub const MAX_DEPTH' "$CODE" -- crates/emend-calc/src
  check "the depth limit is 64 (at least 64, ruling B 1)" same "$(sed -E 's/.*MAX_DEPTH: usize = ([0-9]+);$/\1/' "$W/depth")" 64
}

# allowed_bad <file>: the count of lines of a proof output that are not an
# id, total or summary, a fixed lower-case key, and a count (or yes or no
# for a summary).
allowed_bad() {
  awk -F'\t' '
    {
      if (NF != 3) { print "fields"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ /^[a-z_]+(\.[a-z_]+)*$/) { print "key"; next }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}

proof() {
  note "## the parser's corpus proof, on the host"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "the proof tool builds (exit 0)" same "$RC" 0
  local bin=$TR/release/calc-survey
  echo "\$ <target-root>/release/calc-survey --proof <corpus> (stdout to <run>/proof.txt, not printed here; stderr below)"
  "$bin" --proof "$CORPUS" >"$OUT" 2>"$W/proof.err"
  PROOF_RC=$?
  cat "$W/proof.err"
  note "proof exit status: $PROOF_RC"
  note "proof.txt: $(wc -l <"$OUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$OUT") by workbook id, $(grep -c '^total' "$OUT") total, $(grep -c '^summary' "$OUT") summary; sha256 $(sha256sum <"$OUT" | cut -d' ' -f1)"
  run "$W/summary" grep -E '^(summary|total)' "$OUT"
  check "the proof exits 0 with nothing on stderr" same "$PROOF_RC:$(wc -c <"$W/proof.err" | tr -d ' ')" "0:0"
  check "the proof read $WANT_BOOKS workbooks and no other file, and is whole" same "$(summary "$OUT" workbooks):$(summary "$OUT" other_files):$(total "$OUT" workbook.read):$(total "$OUT" workbook.unreadable):$(summary "$OUT" whole)" "$WANT_BOOKS:0:$WANT_BOOKS:0:yes"
  local texts read parsed refused unequal equal byclass
  texts=$(total "$P1_SURVEY" formula.texts)
  read=$(total "$OUT" proof.read); parsed=$(total "$OUT" proof.parsed); refused=$(total "$OUT" proof.refused)
  unequal=$(total "$OUT" proof.unequal); equal=$(total "$OUT" proof.equal)
  byclass=$(awk -F'\t' '$1 == "total" && $2 ~ /^refused\./ { n += $3 } END { print n + 0 }' "$OUT")
  note "P1's survey ($P1_SURVEY) formula.texts $texts; the proof: read $read, parsed $parsed, equal $equal, unequal $unequal, refused $refused (by class, summed: $byclass)"
  check "the counts were read (digits)" eval 'digits "$texts" && digits "$read" && digits "$parsed" && digits "$refused" && digits "$unequal" && digits "$equal"'
  check "formulas read equal P1's formula.texts, read from its survey.txt" same "$read" "$texts"
  check "P1's formula.texts is 262987, the spec's figure" same "$texts" 262987
  check "read = parsed + refused" same "$read" "$((parsed + refused))"
  check "parsed = printed back equal + unequal" same "$parsed" "$((equal + unequal))"
  check "the refusals by class sum to the refusals" same "$byclass" "$refused"
  if [ "$unequal" != 0 ]; then finding "the proof printed back $unequal formula texts unequal: a STOP"; STOP=1; fi
  check "printed back unequal is 0" same "$unequal" 0
  awk -F'\t' '$1 == "total" && $2 ~ /^refused\./ && $3 > 0 { print $2 "\t" $3 }' "$OUT" >"$W/classes"
  if [ -s "$W/classes" ]; then
    note "refusal classes with formulas (for the maintainer when more than a handful, decision 3):"
    sed 's/^/#     /' "$W/classes"
  else
    note "refusal classes with formulas: none"
  fi
  printf 'total\trefused.too_deep\t2\ntotal\tproof.read\t5\n' >"$RUN/ctl-proof.txt"
  accept "the readers take exactly 2 and 5 from a planted file, and none for an absent key" same "$(total "$RUN/ctl-proof.txt" refused.too_deep):$(total "$RUN/ctl-proof.txt" proof.read):$(total "$RUN/ctl-proof.txt" nothing)" "2:5:none"

  note "## the printing rule over the proof's own output"
  check "every line of proof.txt is an allowed line (count of others 0)" same "$(allowed_bad "$OUT")" 0
  printf 'total\tproof.read\t3\n0123456789ab\trefused.unclosed\t1\nsummary\twhole\tyes\n' >"$RUN/ctl-good.txt"
  accept "a planted output of three allowed lines reads 0" same "$(allowed_bad "$RUN/ctl-good.txt")" 0
  printf 'total\tproof.read\tSUM(A1)\n0123456789ab\tSheet One\t1\nfree text\ntotal\tfunction.SUM\t1\n' >"$RUN/ctl-bad.txt"
  accept "a planted output with a text count, a spaced key, a free line and an upper-case key reads exactly 4" same "$(allowed_bad "$RUN/ctl-bad.txt")" 4
}

# The core's budget probe and the parser's section bytes.
sizes() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
    set -- $b; label=$1; bin=$2; feat=$3
    SHOW="CARGO_TARGET_DIR=<size-root> cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
    run "$W/build-$label" env CARGO_TARGET_DIR="$SR" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    check "the $label build exits 0 with no warning" eval 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$label")" 0'
    SHOW="cp <size-root>/$I686/size/$bin <run>/bins/$label"
    run "$W/cp-$label" cp "$SR/$I686/size/$bin" "$BINS/$label"
    SHOW="size -A <run>/bins/$label"
    run "$W/size-$label" size -A "$BINS/$label"
    f="$W/size-$label"; SECT[$label]=$(total_of "$f")
    check "the $label figure was read (digits) and the binary is stripped" eval 'digits "${SECT[$label]}" && same "$(unstripped_of "$f")" 0'
  done
  printf 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n' >"$RUN/ctl-size"
  accept "the readers take exactly 12345 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 1"
  BUDGET=$(( ${SECT[format]:-0} - ${SECT[zipxml]:-0} ))
  note "the budget: probe-emend-format-write-xml ${SECT[format]} - probe-zip-xml ${SECT[zipxml]} = $BUDGET"
  check "the core's budget is unchanged at $BUDGET_WANT" same "$BUDGET" "$BUDGET_WANT"

  note "## the parser's section bytes, for information (gates nothing)"
  mkdir -p "$CP/src"
  cp "$REPO/Cargo.lock" "$CP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$CP/rust-toolchain.toml"
  cat >"$CP/Cargo.toml" <<EOF
[package]
name = "calc-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$REPO/crates/emend", features = ["refs"] }
emend-calc = { path = "$REPO/crates/emend-calc", optional = true }

[features]
calc = ["dep:emend-calc"]

[[bin]]
name = "lexer"
path = "src/lexer.rs"

[[bin]]
name = "parser"
path = "src/parser.rs"
required-features = ["calc"]

EOF
  sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml" >>"$CP/Cargo.toml"
  cat >"$CP/src/lexer.rs" <<'EOF'
//! The lexer alone: the spans of the text on the command line.
fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    match emend::refs::spans(&text) {
        Ok(spans) => println!("{}", spans.len()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
EOF
  cat >"$CP/src/parser.rs" <<'EOF'
//! The parser: the text on the command line parsed and printed back.
fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    match emend_calc::parser::parse(&text) {
        Ok(formula) => println!("{}", emend_calc::parser::print_back(&formula).len()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
EOF
  note "the consumers' manifest, as written into <run>/calc-size:"
  sed -e "s#$REPO#<repo>#g" "$CP/Cargo.toml" | sed 's/^/#     /'
  note "src/lexer.rs:"; sed 's/^/#     /' "$CP/src/lexer.rs"
  note "src/parser.rs:"; sed 's/^/#     /' "$CP/src/parser.rs"
  for b in "lexer -" "parser calc"; do
    set -- $b; bin=$1; feat=$2
    if [ "$feat" = - ]; then
      SHOW="(cd <run>/calc-size && CARGO_TARGET_DIR=<size-root>/calc cargo build --offline --bin $bin --profile size --target $I686)"
      run "$W/build-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$CP" "$SR/calc" "$bin" "$I686"
    else
      SHOW="(cd <run>/calc-size && CARGO_TARGET_DIR=<size-root>/calc cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
      run "$W/build-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$CP" "$SR/calc" "$bin" "$I686" "$feat"
    fi
    check "the $bin consumer builds (exit 0, no warning)" eval 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$bin")" 0'
    SHOW="size -A <size-root>/calc/$I686/size/$bin"
    run "$W/size-$bin" size -A "$SR/calc/$I686/size/$bin"
    SECT[$bin]=$(total_of "$W/size-$bin")
  done
  # Each package of the consumers' lock file at the repository's version:
  # its name and version pairs, less the repository's, are calc-size's
  # alone (cargo drops from the copy the packages the consumers do not use).
  pairs() { awk '/^name = /{n=$3} /^version = /{print n, $3}' "$1" | sort; }
  SHOW="comm -23 <the consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs" comm -23 <(pairs "$CP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the consumers use is at the repository's locked version (the one other pair is calc-size)" same "$(cat "$W/lock-pairs")" '"calc-size" "0.0.0"'
  if digits "${SECT[lexer]:-x}" && digits "${SECT[parser]:-x}"; then
    note "the parser's section bytes (information): parser consumer ${SECT[parser]} - lexer consumer ${SECT[lexer]} = $(( SECT[parser] - SECT[lexer] ))"
    PARSER_BYTES=$(( SECT[parser] - SECT[lexer] ))
  else
    note "the parser's section bytes (information): not read"
    PARSER_BYTES=none
  fi
}

record() {
  note "## the record"
  local date short name g
  date=$(date -u +%Y-%m-%d); short=$(git rev-parse --short=7 "$CODE")
  name="calc-parser-$date-$short.md"
  t() { total "$OUT" "$1"; }
  {
    printf '# The parser'"'"'s corpus proof: %s-%s\n\n' "$date" "$short"
    printf 'Milestone 11 part 1 P2 (`specs/0061-calc-survey-and-parser.md`, "The\n'
    printf 'parser (P2)", planning'"'"'s ruling B): `emend_calc::parser` at\n'
    printf '%s, proved over the corpus of %s workbooks by\n' "$CODE" "$(summary "$OUT" workbooks)"
    printf '`calc-survey --proof`, run once by `records/logs/m11p1-p2/run.log`. Its\n'
    printf 'whole output is `records/logs/m11p1-p2/proof.txt`; every count below is a\n'
    printf '`total` or `summary` line of that file.\n\n'
    printf '## The proof\n\n| Count | Formula texts |\n| --- | --- |\n'
    printf '| read (P1'"'"'s `formula.texts`: %s) | %s |\n' "$(total "$P1_SURVEY" formula.texts)" "$(t proof.read)"
    printf '| parsed | %s |\n| printed back equal | %s |\n| printed back unequal | %s |\n| refused | %s |\n' "$(t proof.parsed)" "$(t proof.equal)" "$(t proof.unequal)" "$(t proof.refused)"
    printf '\n## Refusals by class\n\n| Class | Formula texts |\n| --- | --- |\n'
    awk -F'\t' '$1 == "total" && $2 ~ /^refused\./ { printf "| `%s` | %s |\n", $2, $3 }' "$OUT"
    printf '\n## Sizes (%s, the size profile)\n\n' "$I686"
    printf '| Figure | Section bytes |\n| --- | --- |\n'
    printf '| `probe-zip-xml` | %s |\n| `probe-emend-format-write-xml` | %s |\n| the core'"'"'s budget (the difference) | %s |\n' "${SECT[zipxml]}" "${SECT[format]}" "$BUDGET"
    printf '| the lexer consumer | %s |\n| the parser consumer | %s |\n| the parser'"'"'s section bytes, for information (the difference) | %s |\n' "${SECT[lexer]:-none}" "${SECT[parser]:-none}" "$PARSER_BYTES"
    printf '\nThe depth limit is `MAX_DEPTH` = 64; the parser, the print-back and the\n'
    printf 'drop of a tree do not recurse.\n'
  } >"$REC"
  note "the record's name: records/$name"
  note "the record's sha256: $(sha256sum <"$REC" | cut -d' ' -f1)"
  check "the record is not empty and is ASCII alone, with no U+2014" eval '[ -s "$REC" ] && [ -z "$(LC_ALL=C tr -d "\n -~" <"$REC")" ] && [ "$(grep -c -F "$EMDASH" "$REC")" = 0 ]'
  check "every refused.<class> total line of proof.txt is a row of the record" eval '[ "$(grep -c "^total	refused\." "$OUT")" -gt 0 ] && same "$(awk -F"\t" "\$1 == \"total\" && \$2 ~ /^refused\\./ { print \"| \`\" \$2 \"\` | \" \$3 \" |\" }" "$OUT" | grep -v -x -F -f "$REC" | wc -l | tr -d " ")" 0'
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

remove_targets() {
  note "## the run's build directories removed, last"
  local d
  for d in "$TR" "$SR"; do
    if [ -d "$d" ]; then
      SHOW="du -s -B1 $( [ "$d" = "$TR" ] && echo '<target-root>' || echo '<size-root>')"
      run "$W/du" du -s -B1 "$d"
      SHOW="rm -r $( [ "$d" = "$TR" ] && echo '<target-root>' || echo '<size-root>')"
      run "$W/rm" rm -r "${d:?}"
    fi
  done
  if [ -e "$TR" ] || [ -e "$SR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

main() {
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  gate
  proof
  sizes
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
  remove_targets
  return "$rc"
}

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
