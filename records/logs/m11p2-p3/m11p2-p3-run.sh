#!/usr/bin/env bash
# Milestone 11 part 2 P3 (specs/0062-calc-values-and-operators.md, "The
# comparison (P3)", planning's rulings J and K; P2's driver 884856eb with
# its commits' checks, test counts and named tests changed, and the
# survey and the comparison added): the commits, the gate, the tests of
# the lexer, the repair, emend-calc, calc-survey and ref-survey on both
# targets, calc-survey's survey at the code commit and at the doc commit
# (the plan's rule moved into a shared step; the output must not move),
# the parser's corpus proof against records/logs/m11p1-p2/proof.txt, the
# comparison (ruling K: formulas read must be 260730), the core's budget,
# and the section bytes of the parser and of the evaluator, with the
# evaluator consumer's delta over the refs-alone consumer (ruling K 8).
#
# Usage: RUN_DIR=<dir> bash m11p2-p3-run.sh run <code commit>
#
# Writes RUN_DIR/run.log, RUN_DIR/survey.txt and RUN_DIR/survey-base.txt
# (calc-survey's survey at the code commit and at the doc commit),
# RUN_DIR/proof.txt (the parser's proof) and RUN_DIR/compare.txt (the
# comparison). RUN_DIR must not exist and must be under the phase
# directory. <code commit> must be HEAD and the tree clean; its parent is
# the doc commit. The doc commit's tree is taken out with git archive into
# RUN_DIR/base (no worktree, no change to the repository's state). Builds
# go into RUN_DIR/target, RUN_DIR/base-target and RUN_DIR/size-target,
# removed last; the size consumers' package is written into
# RUN_DIR/calc-size. The script changes no file of the repository.
#
# The corpus is read by the surveys, the proof and the comparison alone.
# This script counts the corpus directory's files with find | wc -l and
# never prints a file name. Their outputs go to files; the log prints their
# sha256, their total and summary lines (ids, keys and counts alone), and
# the checks over them.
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
# run prints "# FINDING: ..."; a STOP line names a stop of ruling K 6. The
# roots <target-root>, <base-root>, <size-root>, <run>, <phase>, <repo>,
# <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m11p2-p3-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm env bash cargo rustc rustup find df du rm cp size tar"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p2-p3
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly BR=$RUN/base-target
readonly BASE_TREE=$RUN/base
readonly SURVEY=$RUN/survey.txt
readonly SURVEY_BASE=$RUN/survey-base.txt
readonly CMPOUT=$RUN/compare.txt
readonly W=$RUN/work
readonly CP=$RUN/calc-size
readonly BINS=$RUN/bins
readonly OUT=$RUN/proof.txt
mkdir -p "$W" "$BINS" "$BASE_TREE" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main); P2's record commit, the doc commit's
# parent; the doc commit and its two files with the brief's sha256; the
# code commit's seven files (ruling K 2 and ruling J).
readonly BASE=0228977a2b704ec1fe09031a3292fa88185e281d
readonly PREV=5d0161d1b5ffdb6548db8f21cec9691d4b4981bc
readonly DOC_FULL=64a76ffd64c5e0c6f787f80191ff7e790b88c326
readonly DOC_FILES="ROADMAP.md specs/0062-calc-values-and-operators.md "
readonly DOC_SHAS="7c6b8e118c93338aa995668d8054f49bacd43602b9e1fae4d677c182e1c172d9 cceb13f2f50b67fb0096f627a8c6f59e0140c20ab6304a9c961a6d020387eda7 "
readonly CODE_FILES="crates/emend-calc/src/eval.rs crates/emend-calc/src/eval/tests.rs crates/emend-calc/src/value.rs tools/calc-survey/src/book.rs tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/tests.rs tools/calc-survey/src/main.rs "
readonly PART2_WANT=260730
# P3's first code commit, the parent of P3a's (ruling L 2), and P3a's files.
readonly P3CODE=657d88a887a656a26e3724d2987f3af3abce6e93
readonly P3A_FILES="tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/tests.rs "
# P3a's commit, the parent of P3b's (ruling M).
readonly P3A=af2a4aff22dd7c2703a65e676da3042cdeb8a905
readonly P2_PROOF=records/logs/m11p1-p2/proof.txt
readonly PARSER_WAS=24164
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly REFS_TESTS=58
readonly REPAIR_TESTS=31
readonly CALC_TESTS=51
readonly CALC_PARSER=17
readonly CALC_EVAL=24
readonly CALC_VALUE=10
readonly TOOL_TESTS=48
readonly TOOL_COMPARE=15
readonly SURVEY_TESTS=31
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"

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
  DOC=$DOC_FULL
  run "$W/log" git log -4 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${P3A:0:7} (P3a, ruling M)" same "$(git rev-parse "$CODE^1")" "$P3A"
  check "${P3A:0:7}'s parent is ${P3CODE:0:7} (P3's first code commit, ruling L 2)" same "$(git rev-parse "$P3A^1")" "$P3CODE"
  check "${P3CODE:0:7}'s parent is ${DOC:0:7} (the doc commit)" same "$(git rev-parse "$P3CODE^1")" "$DOC"
  SHOW="git diff --name-only $P3CODE $P3A"
  run "$W/p3a-names" git diff --name-only "$P3CODE" "$P3A"
  check "P3a names compare.rs and its tests alone (ruling L 2: tools/calc-survey alone)" same "$(names "$W/p3a-names")" "$P3A_FILES"
  check "P3a's message names ruling L" eval 'git log -1 --format=%B "$P3A" | grep -q -F "ruling L"'
  SHOW="git diff --name-only $P3A $CODE"
  run "$W/p3b-names" git diff --name-only "$P3A" "$CODE"
  check "P3b names compare.rs and its tests alone (ruling M: tools/calc-survey alone)" same "$(names "$W/p3b-names")" "$P3A_FILES"
  check "P3b's message names ruling M" eval 'git log -1 --format=%B "$CODE" | grep -q -F "ruling M"'
  check "the doc commit's parent is ${PREV:0:7} (P2's record, local)" same "$(git rev-parse "$DOC^1")" "$PREV"
  check "${BASE:0:7} (main, pushed) is an ancestor of P2's record" git merge-base --is-ancestor "$BASE" "$PREV"
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$CODE" "$P3A" "$P3CODE" "$DOC"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  SHOW="git diff --name-only $PREV $DOC"
  run "$W/doc-names" git diff --name-only "$PREV" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0062 alone (ruling G 1)" same "$(names "$W/doc-names")" "$DOC_FILES"
  check "the doc commit's two files have the brief's sha256" same "$(for f in $DOC_FILES; do blob_sha "$DOC" "$f"; done | tr '\n' ' ')" "$DOC_SHAS"
  check "the doc commit's message names each file with its sha256 (rule GN)" eval '
    m=$(git log -1 --format=%B "$DOC"); i=0
    for f in $DOC_FILES; do i=$((i + 1)); h=$(echo $DOC_SHAS | cut -d" " -f$i)
      printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
  SHOW="git diff --name-only $DOC $CODE"
  run "$W/code-names" git diff --name-only "$DOC" "$CODE"
  check "the code commit names calc-survey's book.rs, main.rs and compare with its tests, and emend-calc's eval.rs, eval/tests.rs and value.rs, alone (ruling K 2, ruling J)" same "$(names "$W/code-names")" "$CODE_FILES"
  SHOW="git diff --name-only $DOC $CODE -- crates/emend Cargo.toml Cargo.lock tools/calc-survey/Cargo.toml crates/emend-calc/Cargo.toml"
  run "$W/no-other" git diff --name-only "$DOC" "$CODE" -- crates/emend Cargo.toml Cargo.lock tools/calc-survey/Cargo.toml crates/emend-calc/Cargo.toml
  check "nothing in crates/emend and no manifest or lock changed (no name)" same "$RC:$(wc -c <"$W/no-other" | tr -d ' ')" "0:0"
  SHOW="git diff -U0 $DOC $CODE -- crates/emend-calc/src/eval.rs crates/emend-calc/src/value.rs | grep -E '^[-+][^-+]'"
  run "$W/calc-src-diff" bash -c 'git diff -U0 "$1" "$2" -- crates/emend-calc/src/eval.rs crates/emend-calc/src/value.rs | grep -E "^[-+][^-+]"' _ "$DOC" "$CODE"
  check "every changed line of emend-calc's eval.rs and value.rs is a doc comment (no logic change, ruling J 4)" eval '[ -s "$W/calc-src-diff" ] && [ "$(grep -c -v -E "^[-+]//!" "$W/calc-src-diff")" = 0 ]'
  printf '+//! a doc line\n-    let x = 1;\n' >"$RUN/ctl-docdiff"
  accept "the same count over a planted diff with one code line is 1" same "$(grep -c -v -E "^[-+]//!" "$RUN/ctl-docdiff")" 1
  git show "$CODE:crates/emend-calc/src/value.rs" >"$W/value.rs"
  git show "$CODE:crates/emend-calc/src/eval.rs" >"$W/eval-doc.rs"
  check "value.rs states the full lower-case mapping, and no longer the simple rule (ruling J 1)" eval 'grep -q -F "full mapping" "$W/value.rs" && ! grep -q -F "simple rule" "$W/value.rs"'
  check "eval.rs states that a chain's range, union or intersection operator is refused before its operands (ruling J 2)" grep -q -F "before any of its operands is read" "$W/eval-doc.rs"
  check "eval.rs states the #NAME? and the #NUM! rules (ruling J 3)" eval 'grep -q -E "^//!.*#NAME\?" "$W/eval-doc.rs" && grep -q -E "^//!.*1E999.*#NUM!" "$W/eval-doc.rs"'
  SHOW="git grep -n -F 'fn a_chains_range_union_or_intersection_is_refused_before_its_operands' $CODE -- crates/emend-calc/src/eval/tests.rs"
  run "$W/ruling-j" git grep -n -F 'fn a_chains_range_union_or_intersection_is_refused_before_its_operands' "$CODE" -- crates/emend-calc/src/eval/tests.rs
  check "ruling J 2's test is defined once" same "$(wc -l <"$W/ruling-j" | tr -d ' ')" 1
  SHOW="git grep -n -E 'book::step|book::plan_key|fn step|step\(formula' $CODE -- tools/calc-survey/src"
  run "$W/shared-step" git grep -n -E 'book::step|book::plan_key|fn step|step\(formula' "$CODE" -- tools/calc-survey/src
  check "the survey and the comparison take the plan through the one step: book.rs defines step and calls it, compare.rs calls book::step and book::plan_key (ruling K 2)" eval '
    grep -q -E "tools/calc-survey/src/book.rs:[0-9]+:pub\(crate\) fn step\(" "$W/shared-step" &&
    grep -q -E "tools/calc-survey/src/book.rs:[0-9]+:.*match step\(formula, &ctx\)" "$W/shared-step" &&
    grep -q -E "tools/calc-survey/src/compare.rs:[0-9]+:.*book::step\(formula, &ctx\)" "$W/shared-step" &&
    grep -q -E "tools/calc-survey/src/compare.rs:[0-9]+:.*book::plan_key\(" "$W/shared-step"'
  SHOW="git show $CODE:crates/emend-calc/Cargo.toml | sed -n '/^\\[dependencies\\]/,\$p'"
  run "$W/calc-deps" bash -c 'git show "$1:crates/emend-calc/Cargo.toml" | sed -n "/^\[dependencies\]/,\$p"' _ "$CODE"
  check "emend-calc depends on emend with refs alone, and on nothing else (ruling G 2)" same "$(grep -v -E '^(#|$)' "$W/calc-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../emend", features = ["refs"] }|'
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc
  check "the one mention of unsafe in emend-calc is lib.rs's #![forbid(unsafe_code)]" eval '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -F "crates/emend-calc/src/lib.rs:10:#![forbid(unsafe_code)]" "$W/unsafe"'
  SHOW="git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' $CODE -- crates/emend-calc"
  run "$W/corpus-grep" git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' "$CODE" -- crates/emend-calc
  grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' "$W/corpus-grep" >"$W/corpus-code"
  note "lines above that are comments: $(( $(wc -l <"$W/corpus-grep") - $(wc -l <"$W/corpus-code") )); code lines: $(wc -l <"$W/corpus-code" | tr -d ' ')"
  check "emend-calc and its tests name no corpus and open no file in a code line (0 code lines)" same "$(wc -c <"$W/corpus-code" | tr -d ' ')" 0
  printf 'abc:crates/x.rs:3://! the corpus\nabc:crates/x.rs:4:    std::fs::read("corpus")\n' | grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' >"$RUN/ctl-corpus"
  accept "the comment filter over a planted grep output keeps exactly the one code line" same "$(wc -l <"$RUN/ctl-corpus" | tr -d ' ')" 1
  # calls <file>: the code lines (not comments) that call eval_one and evaluate.
  calls() { grep -v -E '^[[:space:]]*//' "$1" | awk '/eval_one\(/{a++} /evaluate\(/{b++} END{print a+0, b+0}'; }
  git show "$CODE:crates/emend-calc/src/eval.rs" >"$W/eval.rs"
  note "calls in eval.rs's code lines (eval_one, evaluate): $(calls "$W/eval.rs")"
  check "eval.rs calls eval_one once (from evaluate's loop) and evaluate never: the evaluator does not recurse" same "$(calls "$W/eval.rs")" "1 0"
  check "P3's first code commit's message names rulings J and K" eval 'git log -1 --format=%B "$P3CODE" | grep -q -F "Ruling J" && git log -1 --format=%B "$P3CODE" | grep -q -F "ruling K"'
  check "no U+2014 and no non-ASCII byte in the code commit's files" eval 'for f in $(cat "$W/code-names"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
  printf 'fn eval_one(x: u8) {\n    // eval_one(x) in a comment\n    eval_one(x)\n}\nfn evaluate() { eval_one(1) }\n' >"$RUN/ctl-rec.rs"
  accept "the call count over a planted file (a definition line, a comment, a self call, an evaluate definition calling eval_one) is 3 1" same "$(calls "$RUN/ctl-rec.rs")" "3 1"
}

gate() {
  note "## the gate, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
}

# tests: each set on the host and on i686; "<label>|<want>|<cargo args>".
tests() {
  note "## the tests on both targets"
  local spec label want args tgt f t
  for spec in \
    "refs|$REFS_TESTS|-p emend --features refs,rowcol --lib refs::" \
    "repair|$REPAIR_TESTS|-p emend --features refs,rowcol --lib refs::repair::" \
    "emend-calc|$CALC_TESTS|-p emend-calc --lib" \
    "calc-survey|$TOOL_TESTS|-p calc-survey" \
    "ref-survey|$SURVEY_TESTS|-p ref-survey"; do
    label=${spec%%|*}; want=${spec#*|}; want=${want%%|*}; args=${spec##*|}
    for tgt in host "$I686"; do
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
      check "$label tests on $tgt: exit 0, 'test result: ok. $want passed; 0 failed'" eval 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$f"'
    done
  done
  for t in a_digit_after_an_open_error_value_starts_no_row_range an_open_error_value_needs_a_boundary each_error_value_ends_where_the_value_ends a_qualified_error_value_ends_where_the_value_ends a_deleted_sheet_qualifier_is_still_read_as_one other_text_after_a_hash_is_read_as_before joined_spans_are_the_input_for_every_formula_here; do
    check "the lexer test $t passed on both targets" eval 'grep -q -x "test refs::tests::$t ... ok" "$W/test-refs-host" && grep -q -x "test refs::tests::$t ... ok" "$W/test-refs-$I686"'
  done
  local m mod want TF
  # The per-module count, read through $mod, $want and $TF (ruling H (a)).
  local COUNT='same "$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-emend-calc
  for m in "parser $CALC_PARSER" "eval $CALC_EVAL" "value $CALC_VALUE"; do
    mod=${m% *}; want=${m#* }
    check "emend-calc's $mod tests: $want ok on each target" eval "$COUNT"
  done
  for t in eval::tests::a_chains_range_union_or_intersection_is_refused_before_its_operands eval::tests::each_refusal_class eval::tests::evaluation_needs_a_small_stack eval::tests::errors_pass_through_the_left_first eval::tests::add_for_every_pair_of_kinds eval::tests::concatenate_for_every_pair_of_kinds eval::tests::less_for_every_pair_of_kinds value::tests::general_format_to_fifteen_digits value::tests::texts_that_read_as_numbers parser::tests::each_refusal_class parser::tests::the_parser_print_and_drop_need_a_small_stack_at_the_limit; do
    check "the emend-calc test $t passed on both targets" eval 'grep -q -x "test $t ... ok" "$W/test-emend-calc-host" && grep -q -x "test $t ... ok" "$W/test-emend-calc-$I686"'
  done
  TF=$W/test-calc-survey; mod=compare; want=$TOOL_COMPARE
  check "calc-survey's compare tests: $want ok on each target" eval "$COUNT"
  for t in compare::tests::the_stored_digits_of_a_numbers_text compare::tests::the_digit_bands_by_outcome_and_of_the_precedents compare::tests::the_producer_is_read_from_the_extended_properties compare::tests::the_gap_against_the_operands_shows_cancellation compare::tests::a_literal_counts_as_an_operand_and_a_formula_precedent_is_counted compare::tests::the_survey_and_the_comparison_count_the_same_part2_cells compare::tests::only_the_plans_part2_cells_are_read compare::tests::the_printout_holds_ids_keys_and_counts_alone compare::tests::refusals_by_class_and_the_callers_reasons book::tests::every_formula_cell_is_planned_once; do
    check "the calc-survey test $t passed on both targets" eval 'grep -q -x "test $t ... ok" "$W/test-calc-survey-host" && grep -q -x "test $t ... ok" "$W/test-calc-survey-$I686"'
  done
  printf 'test eval::tests::a ... ok\ntest eval::tests::b ... FAILED\ntest value::tests::c ... ok\n' >"$RUN/ctl-tests-host"
  cp "$RUN/ctl-tests-host" "$RUN/ctl-tests-$I686"
  # The same string through check's path, with mod=eval and want=1 (ruling H (b)).
  TF=$RUN/ctl-tests; mod=eval; want=1
  accept "the per-module count, the same eval'd string as the checks, over a planted output on each target (one ok, one failed, one other module) is 1" eval "$COUNT"
}

# allowed_bad <file> <key regex>: the count of lines that are not an id,
# total or summary, a key, and a count (or yes or no for a summary).
allowed_bad() {
  awk -F'\t' -v kre="$2" '
    {
      if (NF != 3) { print "fields"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ kre) { print "key"; next }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}
readonly PROOF_KEY_RE='^[a-z_]+([.][a-z_]+)*$'

readonly CMP_KEY_RE='^[a-z0-9_]+([.][a-z0-9_-]+)*$'
readonly SURVEY_KEY_RE='^[A-Za-z0-9_]+([.][A-Za-z0-9_]+)*$'

# survey: calc-survey's survey at the code commit and at the doc commit.
survey() {
  note "## calc-survey's survey at the code commit"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build-survey" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "calc-survey builds at the code commit (exit 0)" same "$RC" 0
  echo "\$ <target-root>/release/calc-survey <corpus> (stdout to <run>/survey.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" "$CORPUS" >"$SURVEY" 2>"$W/survey.err"
  local rc=$?
  cat "$W/survey.err"
  note "survey exit status: $rc; survey.txt: $(wc -l <"$SURVEY" | tr -d ' ') lines; sha256 $(sha256sum <"$SURVEY" | cut -d' ' -f1)"
  check "the survey exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/survey.err" | tr -d ' ')" "0:0"
  grep -v '^rule	' "$SURVEY" >"$W/survey-counts"
  check "every count line of survey.txt is an allowed line (count of others 0)" same "$(allowed_bad "$W/survey-counts" "$SURVEY_KEY_RE")" 0
  PART2=$(total "$SURVEY" plan.part2)
  note "the survey's total plan.part2: $PART2"
  check "the survey's plan.part2 is $PART2_WANT" same "$PART2" "$PART2_WANT"
  run "$W/survey-sum" grep -E '^summary	' "$SURVEY"

  note "## calc-survey's survey at the doc commit (before the shared step), from git archive"
  SHOW="git archive $DOC | tar -x -C <run>/base"
  run "$W/archive" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$DOC" "$BASE_TREE"
  check "the doc commit's tree was taken out (exit 0)" same "$RC" 0
  SHOW="(cd <run>/base && CARGO_TARGET_DIR=<base-root> cargo build --locked --release -p calc-survey)"
  run "$W/build-base" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --locked --release -p calc-survey' _ "$BASE_TREE" "$BR"
  check "calc-survey builds at the doc commit (exit 0)" same "$RC" 0
  echo "\$ <base-root>/release/calc-survey <corpus> (stdout to <run>/survey-base.txt, not printed here; stderr below)"
  "$BR/release/calc-survey" "$CORPUS" >"$SURVEY_BASE" 2>"$W/survey-base.err"
  rc=$?
  cat "$W/survey-base.err"
  note "survey at the doc commit: exit status $rc; $(wc -l <"$SURVEY_BASE" | tr -d ' ') lines; sha256 $(sha256sum <"$SURVEY_BASE" | cut -d' ' -f1)"
  check "the survey at the doc commit exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/survey-base.err" | tr -d ' ')" "0:0"
  SHOW="cmp <run>/survey-base.txt <run>/survey.txt"
  run "$W/base-cmp" cmp "$SURVEY_BASE" "$SURVEY"
  check "the survey's whole output is the same bytes before and after the shared step" same "$RC" 0
}

# comparison: calc-survey --compare (ruling K).
comparison() {
  note "## the comparison (ruling K)"
  echo "\$ <target-root>/release/calc-survey --compare <corpus> (stdout to <run>/compare.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --compare "$CORPUS" >"$CMPOUT" 2>"$W/compare.err"
  local rc=$?
  cat "$W/compare.err"
  note "comparison exit status: $rc; compare.txt: $(wc -l <"$CMPOUT" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$CMPOUT") by workbook id, $(grep -c '^total	' "$CMPOUT") total, $(grep -c '^summary	' "$CMPOUT") summary; sha256 $(sha256sum <"$CMPOUT" | cut -d' ' -f1)"
  check "the comparison exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/compare.err" | tr -d ' ')" "0:0"
  check "every line of compare.txt is an allowed line: an id, total or summary, a key, a count (count of others 0)" same "$(allowed_bad "$CMPOUT" "$CMP_KEY_RE")" 0
  note "the comparison's total and summary lines (keys and counts):"
  run "$W/compare-tot" grep -E '^(total|summary)	' "$CMPOUT"
  local read
  read=$(summary "$CMPOUT" formulas_read)
  note "formulas read: $read; the survey's plan.part2: ${PART2:-none}; required: $PART2_WANT"
  if [ "$read" = "$PART2_WANT" ]; then
    ok "formulas read is $PART2_WANT (ruling K 6)"
  else
    bad "formulas read is $PART2_WANT (ruling K 6)"
    finding "formulas read is $read, not $PART2_WANT (ruling K 6)"
    note "STOP: ruling K 6"
    STOP=$((STOP + 1))
  fi
  check "formulas read equals the survey's plan.part2 at the code commit" same "$read" "${PART2:-none}"
  check "the workbooks are $WANT_BOOKS and the comparison is whole: read = evaluated + refused + unparsed, evaluated = agree + differ" same "$(summary "$CMPOUT" workbooks):$(summary "$CMPOUT" read_is_evaluated_plus_refused_plus_unparsed):$(summary "$CMPOUT" evaluated_is_agree_plus_differ):$(summary "$CMPOUT" whole)" "$WANT_BOOKS:yes:yes:yes"
  note "evaluated $(summary "$CMPOUT" evaluated), refused $(summary "$CMPOUT" refused), unparsed $(summary "$CMPOUT" unparsed), agree $(summary "$CMPOUT" agree), differ $(summary "$CMPOUT" differ) (a difference does not stop the run, ruling K 7)"
  printf 'total\tgap.1e-15_to_1e-12\t2\n0123456789ab\tdiffer.error.div0_na\t1\nsummary\tformulas_read\t5\n' >"$RUN/ctl-cmp-good.txt"
  accept "a planted comparison output of three allowed lines reads 0, and its formulas read is 5" same "$(allowed_bad "$RUN/ctl-cmp-good.txt" "$CMP_KEY_RE"):$(summary "$RUN/ctl-cmp-good.txt" formulas_read)" "0:5"
  printf 'total\tSheet One\t1\n0123456789ab\tagree.text\tabzz\nA1\tx\t1\n' >"$RUN/ctl-cmp-bad.txt"
  accept "a planted output with a spaced key, a text count and an address in the first field reads exactly 3" same "$(allowed_bad "$RUN/ctl-cmp-bad.txt" "$CMP_KEY_RE")" 3
}

proof() {
  note "## the parser's corpus proof"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p calc-survey"
  run "$W/build-proof" env CARGO_TARGET_DIR="$TR" cargo build --locked --release -p calc-survey
  check "calc-survey builds (exit 0)" same "$RC" 0
  echo "\$ <target-root>/release/calc-survey --proof <corpus> (stdout to <run>/proof.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --proof "$CORPUS" >"$OUT" 2>"$W/proof.err"
  local rc=$?
  cat "$W/proof.err"
  note "proof exit status: $rc"
  note "proof.txt: $(wc -l <"$OUT" | tr -d ' ') lines; sha256 $(sha256sum <"$OUT" | cut -d' ' -f1)"
  run "$W/proof-tot" grep -E '^(summary|total)	' "$OUT"
  check "the proof exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/proof.err" | tr -d ' ')" "0:0"
  check "every line of proof.txt is an allowed line (count of others 0)" same "$(allowed_bad "$OUT" "$PROOF_KEY_RE")" 0
  local read parsed equal unequal refused
  read=$(total "$OUT" proof.read); parsed=$(total "$OUT" proof.parsed); equal=$(total "$OUT" proof.equal)
  unequal=$(total "$OUT" proof.unequal); refused=$(total "$OUT" proof.refused)
  note "the proof: read $read, parsed $parsed, printed back equal $equal, unequal $unequal, refused $refused"
  check "read 262987, parsed 262987, printed back equal 262987, unequal 0, refused 0" same "$read:$parsed:$equal:$unequal:$refused" "262987:262987:262987:0:0"
  check "the proof read $WANT_BOOKS workbooks and is whole" same "$(summary "$OUT" workbooks):$(summary "$OUT" whole)" "$WANT_BOOKS:yes"
  SHOW="cmp $P2_PROOF <run>/proof.txt"
  run "$W/proof-cmp" cmp "$P2_PROOF" "$OUT"
  check "proof.txt is the same bytes as ${P2_PROOF}'s" same "$RC" 0
  printf 'total\tproof.read\t2\n' >"$RUN/ctl-cmp-a"; printf 'total\tproof.read\t3\n' >"$RUN/ctl-cmp-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-cmp-a" "$RUN/ctl-cmp-b"
  printf 'total\tproof.read\t5\n0123456789ab\tproof.read\t2\nsummary\twhole\tyes\n' >"$RUN/ctl-good.txt"
  accept "a planted proof output of three allowed lines reads 0" same "$(allowed_bad "$RUN/ctl-good.txt" "$PROOF_KEY_RE")" 0
  printf 'total\tproof.read\tA1:B2\n0123456789ab\tSheet One\t1\nfree text\n' >"$RUN/ctl-bad.txt"
  accept "a planted output with a text count, a spaced key and a free line reads exactly 3" same "$(allowed_bad "$RUN/ctl-bad.txt" "$PROOF_KEY_RE")" 3
  printf 'total\tproof.read\t5\n' >"$RUN/ctl-proof.txt"
  accept "the reader takes exactly 5 from a planted file, and none for an absent key" same "$(total "$RUN/ctl-proof.txt" proof.read):$(total "$RUN/ctl-proof.txt" nothing)" "5:none"
}

sizes() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
    set -- $b; label=$1; bin=$2; feat=$3
    SHOW="CARGO_TARGET_DIR=<size-root> cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
    run "$W/build-$label" env CARGO_TARGET_DIR="$SR" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    check "the $label build exits 0 with no warning" eval 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$label")" 0'
    SHOW="size -A <size-root>/$I686/size/$bin"
    run "$W/size-$label" size -A "$SR/$I686/size/$bin"
    f="$W/size-$label"; SECT[$label]=$(total_of "$f")
    check "the $label figure was read (digits) and the binary is stripped" eval 'digits "${SECT[$label]}" && same "$(unstripped_of "$f")" 0'
  done
  printf 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n' >"$RUN/ctl-size"
  accept "the readers take exactly 12345 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 1"
  BUDGET=$(( ${SECT[format]:-0} - ${SECT[zipxml]:-0} ))
  note "the budget: probe-emend-format-write-xml ${SECT[format]} - probe-zip-xml ${SECT[zipxml]} = $BUDGET"
  check "the core's budget is unchanged at $BUDGET_WANT" same "$BUDGET" "$BUDGET_WANT"

  note "## the parser's and the evaluator's section bytes, for information (gates nothing; rulings G 5 and K 8)"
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

[[bin]]
name = "eval"
path = "src/eval.rs"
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
  cat >"$CP/src/eval.rs" <<'EOF'
//! The parser and the evaluator: the text on the command line parsed,
//! printed back and evaluated, every cell empty; the value as `&` prints it.
use emend_calc::eval::{Cell, Cells, evaluate};
use emend_calc::value::Value;

struct Empty;

impl Cells for Empty {
    fn value(&mut self, _cell: &Cell) -> Option<Value> {
        Some(Value::Empty)
    }
}

fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    match emend_calc::parser::parse(&text) {
        Ok(formula) => {
            println!("{}", emend_calc::parser::print_back(&formula).len());
            match evaluate(&formula, &mut Empty) {
                Ok(v) => match v.to_text() {
                    Ok(t) => println!("{t}"),
                    Err(e) => println!("{e}"),
                },
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(3);
                }
            }
        }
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
  note "src/eval.rs:"; sed 's/^/#     /' "$CP/src/eval.rs"
  for b in "lexer -" "parser calc" "eval calc"; do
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
    check "the $bin figure was read (digits) and the binary is stripped" eval 'digits "${SECT[$bin]:-x}" && same "$(unstripped_of "$W/size-$bin")" 0'
  done
  pairs() { awk '/^name = /{n=$3} /^version = /{print n, $3}' "$1" | sort; }
  SHOW="comm -23 <the consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs" comm -23 <(pairs "$CP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the consumers use is at the repository's locked version (the one other pair is calc-size)" same "$(cat "$W/lock-pairs")" '"calc-size" "0.0.0"'
  SHOW="<size-root>/calc/$I686/size/eval '1+2&\"x\"'"
  run "$W/eval-run" "$SR/calc/$I686/size/eval" '1+2&"x"'
  check "the i686 evaluator consumer runs: exit 0, the text's length 7 and the value 3x" same "$RC:$(tr '\n' ' ' <"$W/eval-run")" "0:7 3x "
  if digits "${SECT[lexer]:-x}" && digits "${SECT[parser]:-x}" && digits "${SECT[eval]:-x}"; then
    note "the parser's section bytes (information): parser consumer ${SECT[parser]} - lexer consumer ${SECT[lexer]} = $(( SECT[parser] - SECT[lexer] )); specs/0061's record: $PARSER_WAS; difference $(( SECT[parser] - SECT[lexer] - PARSER_WAS ))"
    note "the evaluator's section bytes (information): eval consumer ${SECT[eval]} - parser consumer ${SECT[parser]} = $(( SECT[eval] - SECT[parser] ))"
    note "the parser and the evaluator together (information): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] ))"
    note "ruling K 8: the delta of the consumer that links emend-calc with its evaluator over the consumer that links emend with refs alone: ${SECT[eval]} - ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] )) section bytes"
  else
    note "the section bytes (information): not read"
  fi
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m11p3)" emend-no-such-tool-m11p3 && not tools_missing emend-no-such-tool-m11p3 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

remove_targets() {
  note "## the run's build directories removed, last"
  local d n
  for d in "$TR" "$SR" "$BR" "$BASE_TREE"; do
    case "$d" in "$TR") n='<target-root>' ;; "$SR") n='<size-root>' ;; "$BR") n='<base-root>' ;; *) n='<run>/base' ;; esac
    if [ -d "$d" ]; then
      SHOW="du -s -B1 $n"; run "$W/du" du -s -B1 "$d"
      SHOW="rm -r $n"; run "$W/rm" rm -r "${d:?}"
    fi
  done
  if [ -e "$TR" ] || [ -e "$SR" ] || [ -e "$BR" ] || [ -e "$BASE_TREE" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}

header() {
  note "M11 part 2 P3 run log (specs/0062-calc-values-and-operators.md, \"The comparison (P3)\"; planning's rulings J and K)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <size-root> stands for <run>/size-target, the size builds' directories"
  note "root: <base-root> stands for <run>/base-target, the build directory for the doc commit's tree"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p2-p3, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p2-p3-run.sh $MODE $AT_ARG"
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
  survey
  proof
  comparison
  sizes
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

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$BR#<base-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
