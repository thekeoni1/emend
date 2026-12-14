#!/usr/bin/env bash
# Milestone 11 part 5 P4b (specs/0065-calc-recalculation.md, "The
# harness and the second proof"; planning's rulings Q, R and S, with
# ruling P 3's two points). P4a's logged driver 2cbc9556 (the record
# records/logs/m11p5-p4a) with its helpers, its gate, its proof and its
# comparisons kept, each output now compared with P4a's record by cmp
# (ruling Q 8; --whole whole now, since P4a's record holds the K 5 keys),
# the checks of P4a's own commits replaced by the range's below, and the
# harness of ruling R 4 to R 11 added. Each ruling is cited by its spec.
#
# Dry run 5 follows ruling W (dry run 4, 97f36196's copy at f845497,
# followed ruling V; dry run 3, c02061cb's copy at d9752d9,
# followed ruling U; dry run 2, a38338f0's copy at 963a3da, followed
# ruling T; dry run 1, d6f9a8c7's copy at 0e0187f; before it the
# rehearsal, which ruling T 8 names a dry run).
#
# The fourteen commits of the range from P4a's record 56117a2 (local; the
# base, main pushed, is 8bd8b75): P4b's doc commit 7f22523 (specs/0065
# and ROADMAP.md, each named with its sha256; ruling R 1); emend's commit
# of rulings Q 4 and Q 5 (Cached::check public, a quiet formula edit with
# no chain); emend-calc's commit of ruling P 3 and Q 1 to Q 5; ruling S's
# doc commit 79baa76 (specs/0065 alone; ruling S 10); the harness 0f9fffa:
# calc-survey's modes --recalc-harness, --recalc-compare and
# --recalc-controls, the two controls under its tests/fixtures/, and
# quick-xml added to calc-survey, whose one line is the lock's one change;
# 0e0187f, after the rehearsal (a dry run by ruling T 8): the second
# pass counts each difference's kinds and its gap's band; ruling T's doc
# commit fb93c5d (specs/0065 alone); and the code commit of ruling T 3 to
# T 5: the second pass splits each new difference by evaluating its
# formula from LibreOffice's copy, and counts the formula cells not
# written by how the copy agrees with the output (963a3da); ruling U's doc
# commit 2c18272 (specs/0065 alone); and the code commit of ruling U 2,
# U 4, U 5 and U 7: the third control, fictional, and the count under each
# new difference (d9752d9). Ruling U 2 removes dry run 2's STOP on the
# split's `own` cells that call no function; the count stays and is
# printed. Then ruling V's doc commit 5e1bd4e (specs/0065 alone) and the
# code commit of ruling V 3 and V 4: PMT's growth by ln_1p and exp_m1,
# and control 3 generated again with it. Ruling V 5: the comparison,
# the criteria count, --functions, --graph and --whole are compared with
# P4a's record by cmp and each line that differs is printed; they may
# differ on PMT's cells. Ruling V 6: control 3's PMT form gates. Ruling
# V 9: three xlsx files are left out of the text check. Then ruling W's
# doc commit 2992b70 (specs/0065 alone) and the code commit of ruling
# W 4: the second pass's agreement digits_15_two_step for a value read
# from a LibreOffice copy. Ruling W 5: control 3's PMT form and number
# form each gate. Ruling W 7: the two PMT tests are emend-calc's.
#
# Then the gate; the tests of the lexer, the repair, autofit and numfmt,
# emend with the feature off and on, emend-calc (per module), calc-survey
# and ref-survey on both targets; the parser's proof, the comparison, the
# criteria count, the survey, --functions, --graph and --whole, each the
# same bytes as P4a's record (rulings R 11 and Q 8); the harness (ruling
# R 4 to R 10, S): the first pass over the corpus, LibreOffice by the
# pinned image's macro on each output, each unedited input and the two
# controls, the second pass, and the open check on each output; the
# core's budget (456360); and the sizes of ruling M 13 again, for
# information.
#
# Usage: RUN_DIR=<dir> bash m11p5-p4b-run.sh run <code commit>
#
# Writes RUN_DIR/run.log and the outputs proof.txt, compare.txt,
# criteria.txt, survey.txt, functions.txt, graph.txt, whole.txt,
# harness.txt and lo.txt. The harness's outputs, its manifest and
# LibreOffice's copies hold corpus content: they go to RUN_DIR/scratch,
# under the phase directory and outside the repository, and are never
# printed (ruling S 8).
# RUN_DIR must not exist and must be under the phase directory. <code
# commit> must be HEAD and the tree clean, and must be the commit of
# ruling W 4; its parents back to P4a's record 56117a2 are the thirteen
# commits named above, in reverse order. Builds go into RUN_DIR/target and
# RUN_DIR/size-target, removed last; the size consumers' packages are
# written into RUN_DIR/calc-size and RUN_DIR/cache-size. The script
# changes no file of the repository.
#
# The corpus is read by the calc-survey runs and, mounted read only, by
# LibreOffice's container (ruling S 5). This script counts the corpus
# directory's files with find | wc -l, finds an input by its id, and never
# prints a file name: a workbook is named by its id alone.
# The outputs go to files; the log prints their sha256, the summary lines,
# any line of an output that differs from its record (ids, keys and counts
# alone), and the checks over them. No name, sheet name or formula text
# of a workbook is printed (ruling M 15): every output holds ids, fixed
# keys and counts alone, which the line checks confirm.
#
# The container (ruling R 9): the plan is printed before the first
# container command; the image is named by its id, which the log shows
# with its digest; --network=none; rootless podman, nothing elevated.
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

USAGE="usage: RUN_DIR=<dir> bash m11p5-p4b-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm diff env bash cargo rustc rustup find df du rm cp size podman timeout python3 basename dirname"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p5-p4b
readonly CORPUS=$HOME/emend-testing/corpus
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly SR=$RUN/size-target
readonly W=$RUN/work
readonly CP=$RUN/calc-size
readonly KP=$RUN/cache-size
readonly BINS=$RUN/bins
readonly OUT=$RUN/proof.txt
readonly CMPOUT=$RUN/compare.txt
readonly CRITOUT=$RUN/criteria.txt
readonly SURVOUT=$RUN/survey.txt
readonly FNOUT=$RUN/functions.txt
readonly GRAPHOUT=$RUN/graph.txt
readonly WHOLEOUT=$RUN/whole.txt
readonly HARNOUT=$RUN/harness.txt
readonly LOOUT=$RUN/lo.txt
readonly SCR=$RUN/scratch
mkdir -p "$W" "$BINS" "$SCR/copies" "$SCR/controls" "$SCR/open" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The last pushed commit (main); P4a's record; the two doc commits with
# their files' sha256 as planning's messages gave them; emend's and
# emend-calc's commits of rulings P 3 and Q. The code commit is the
# argument.
readonly BASE=8bd8b759ccdc218d19653b318d3edd05684d3fcc
readonly PREV=56117a24610951b12dc005f2a6a28ab746c4c31a
readonly DOCR_FULL=7f22523fd7bb566e3bd3b52f02a4eaa4b6fe3a72
readonly QEM_FULL=eac782b9a6f587fb7aa8d7f503cf4b70f82a19c4
readonly QCALC_FULL=c002f351fa0070426251658a99870c44f9ea77bc
readonly DOCS_FULL=79baa76d74900e1ff240d2dbd1c3d19520211916
readonly HARN_FULL=0f9fffa9e2bed3bd070e5c1ef4359e8a21003fae
readonly GAP_FULL=0e0187f355b2a08457ffdc85e390cae202a73907
readonly DOCT_FULL=fb93c5dfd4d474c964367a9681fa8f938207a858
readonly SPLIT_FULL=963a3da0ecafcd8339ce3f420a5652c49db0296d
readonly DOCU_FULL=2c1827220c810919826160e2c72cc5329d1abd39
readonly UC_FULL=d9752d945f102e56b391462836e07f50f865fbde
readonly DOCV_FULL=5e1bd4eff3636488f1048f7e3a55e5940c6bb422
readonly VC_FULL=f845497ed438c5fb0af5e0a9f18d9b90520a7211
readonly DOCW_FULL=2992b70cd681c618a5ec3531543721a501551b3f
readonly DOC_FILES="ROADMAP.md specs/0065-calc-recalculation.md "
readonly DOCR_SHAS="c09aa6841bf5ced758d55e17beb9edd0304874059433ef8ebfcd847c95b34387 9561385d62dc254866473d5f05d3cfe5d46d648735c396ffc474127d8d00180c "
readonly DOCS_FILES="specs/0065-calc-recalculation.md "
readonly DOCS_SHAS="e92bc5154b2ab0a55124ce327d7430acdec84121314d809f0175803b137a249e "
readonly DOCT_SHAS="62c416412173fdd6c84c8160281705a199f26cd410bb34766024291a94d7f043 "
readonly DOCU_SHAS="96aa200239d3484fe3e8a1948649ddad85a56494c89e4ff46226d4fa4d211874 "
readonly DOCV_SHAS="222e3dc51ba183191ba6348b8b7b31452ed0498d36182ab28c89c8d95ccd7bef "
readonly DOCW_SHAS="93d74a17cc6f03fc2a1d6399ac3e220181e1cbcabf75ac3e3324ddb39db5dbba "
readonly QEM_FILES="crates/emend/src/cache.rs crates/emend/src/package/tests/cache.rs "
readonly QCALC_FILES="crates/emend-calc/src/recalc.rs crates/emend-calc/src/recalc/book.rs crates/emend-calc/src/recalc/tests.rs "
readonly HARN_FILES="Cargo.lock tools/calc-survey/Cargo.toml tools/calc-survey/src/compare.rs tools/calc-survey/src/compare/whole.rs tools/calc-survey/src/harness.rs tools/calc-survey/src/harness/tests.rs tools/calc-survey/src/main.rs tools/calc-survey/tests/fixtures/README.md tools/calc-survey/tests/fixtures/recalc-control-1.xlsx tools/calc-survey/tests/fixtures/recalc-control-2.xlsx "
readonly GAP_FILES="tools/calc-survey/src/compare.rs tools/calc-survey/src/harness.rs tools/calc-survey/src/harness/tests.rs "
readonly SPLIT_FILES="tools/calc-survey/src/compare/whole.rs tools/calc-survey/src/harness.rs tools/calc-survey/src/harness/tests.rs "
readonly U_FILES="tools/calc-survey/src/compare/whole.rs tools/calc-survey/src/harness.rs tools/calc-survey/src/harness/tests.rs tools/calc-survey/src/main.rs tools/calc-survey/tests/fixtures/README.md tools/calc-survey/tests/fixtures/recalc-control-3.xlsx "
readonly V_FILES="crates/emend-calc/src/eval/numeric.rs crates/emend-calc/src/eval/numeric/tests.rs tools/calc-survey/src/harness/tests.rs tools/calc-survey/tests/fixtures/README.md tools/calc-survey/tests/fixtures/recalc-control-3.xlsx "
readonly W_FILES="tools/calc-survey/src/harness.rs tools/calc-survey/src/harness/tests.rs "
readonly CONTROLS="tools/calc-survey/tests/fixtures/recalc-control-1.xlsx tools/calc-survey/tests/fixtures/recalc-control-2.xlsx tools/calc-survey/tests/fixtures/recalc-control-3.xlsx"
readonly CONTROL_SHAS="5e84e0cfa6f1fe32c993f31cdbcae34ad0620181688b60ba3aac03e70e8d4f4e baf661060b94a5a7d93e6a096e5624ea4196474ff244fc94cff35667f9f067f4 68ac6764cc3ec8d1172107adc173530b03d30f9dd90cf1f8412f1d9be517dcc9"
# The pinned LibreOffice image (records/libreoffice-2026-09-15.md), by its
# id; its digest as podman lists it (ruling R 9).
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1
readonly LO_DIGEST=sha256:6ce8008ad50505701eaddf421e22b469d31a5701af1344739a25fde8a4fab484
readonly LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
readonly WANT_KEYS="function name table array area range_operator union_operator intersection_operator cell_refused argument_count unbounded_area array_argument today_not_given date_text_not_read format_code_not_read cycle "
# The records each output is compared with, byte for byte (rulings R 11
# and Q 8): P4a's.
readonly RECORD=records/logs/m11p5-p4a
readonly P2_PROOF=$RECORD/proof.txt
readonly REC_COMPARE=$RECORD/compare.txt
readonly REC_COMPARE_SHA=f343334871e8ff80a33ace54052009fd432ecd6b844e1be457aecabe03b1a2a0
readonly REC_CRITERIA=$RECORD/criteria.txt
readonly REC_CRITERIA_SHA=eb36d239e943ff4f9f4969d64b6259869b70818fdcdda5db1569f4d705a2720b
readonly REC_GRAPH=$RECORD/graph.txt
readonly REC_GRAPH_SHA=c8f25d927cb43b0a6283415e3d8455279b90e0f2f1c657bb4b8acf2ef80473f8
readonly REC_SURVEY=$RECORD/survey.txt
readonly REC_SURVEY_SHA=d6b96f2cb8a1d8b3fb9635dc567c2b2c38c8f525b896062352b12d4c04f09ce9
readonly REC_FUNCTIONS=$RECORD/functions.txt
readonly REC_FUNCTIONS_SHA=41e3d00c021dd689f28f88ba5e7e506eb4baaed6ee6f4cd5c621fdfae91e8a15
readonly REC_PROOF_SHA=fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca
readonly REC_WHOLE=$RECORD/whole.txt
readonly REC_WHOLE_SHA=49eaa611b4448bda2cbb4ef68a2abeb712598d9d1b58fd2d053656931f0195db
# P4a's record's figures (run.log), for the differences printed.
readonly EVAL_OVER_LEXER_WAS=241022
readonly RECALC_OVER_EDIT_WAS=396966
readonly GRAPH_WAS=22868
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly LEXER_TESTS=27
readonly REPAIR_TESTS=31
readonly AUTOFIT_TESTS=40
readonly AUTOFIT_MOD=27
readonly NUMFMT_MOD=13
readonly EMEND_OFF_TESTS=546
readonly EMEND_ON_TESTS=558
readonly CACHE_TESTS=12
readonly CALC_TESTS=226
readonly CALC_PARSER=17
readonly CALC_EVAL=35
readonly CALC_AGGREGATE=14
readonly CALC_AREA=7
readonly CALC_CRITERIA=9
readonly CALC_DATES=29
readonly CALC_FUNCTIONS=15
readonly CALC_LOOKUP=11
readonly CALC_NAMES=14
readonly CALC_NUMERIC=6
readonly CALC_TABLE=6
readonly CALC_TEXT=13
readonly CALC_VALUE=10
readonly CALC_GRAPH=17
readonly CALC_RECALC=23
readonly HARNESS_TESTS=18
readonly TOOL_TESTS=109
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
# A check's shell text, run in a subshell: an exit in it ends the
# subshell alone (specs/0063 ruling P 2).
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
# A commit message: ASCII alone; its last paragraph (after the last blank
# line) holds one line of the form "Name: value", and it is the
# Co-Authored-By line; no line anywhere is a Claude-Session line
# (specs/0063 ruling P 1).
message_ok() {
  local m=$1 last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  [ "$(printf "%s\n" "$last" | grep -c -x -F "$COAUTH")" = 1 ] || return 1
  [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || return 1
  ! printf "%s\n" "$m" | grep -q -i -E "^Claude-Session:"
}


commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOCR=$DOCR_FULL; QEM=$QEM_FULL; QCALC=$QCALC_FULL; DOCS=$DOCS_FULL; HARN=$HARN_FULL; GAP=$GAP_FULL; DOCT=$DOCT_FULL; SPLIT=$SPLIT_FULL; DOCU=$DOCU_FULL; UC=$UC_FULL; DOCV=$DOCV_FULL; VC=$VC_FULL; DOCW=$DOCW_FULL
  run "$W/log" git log -15 --format='%H %P %s' "$CODE"
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$CODE" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  check "the code commit's parent is ${DOCW:0:7} (ruling W's doc commit)" same "$(git rev-parse "$CODE^1")" "$DOCW"
  check "${DOCW:0:7}'s parent is ${VC:0:7} (ruling V's code)" same "$(git rev-parse "$DOCW^1")" "$VC"
  check "${VC:0:7}'s parent is ${DOCV:0:7} (ruling V's doc commit)" same "$(git rev-parse "$VC^1")" "$DOCV"
  check "${DOCV:0:7}'s parent is ${UC:0:7} (ruling U's code)" same "$(git rev-parse "$DOCV^1")" "$UC"
  check "${UC:0:7}'s parent is ${DOCU:0:7} (ruling U's doc commit)" same "$(git rev-parse "$UC^1")" "$DOCU"
  check "${DOCU:0:7}'s parent is ${SPLIT:0:7} (ruling T 3 to T 5)" same "$(git rev-parse "$DOCU^1")" "$SPLIT"
  check "${SPLIT:0:7}'s parent is ${DOCT:0:7} (ruling T's doc commit)" same "$(git rev-parse "$SPLIT^1")" "$DOCT"
  check "${DOCT:0:7}'s parent is ${GAP:0:7} (the differences' kinds and gaps)" same "$(git rev-parse "$DOCT^1")" "$GAP"
  check "${GAP:0:7}'s parent is ${HARN:0:7} (the harness)" same "$(git rev-parse "$GAP^1")" "$HARN"
  check "${HARN:0:7}'s parent is ${DOCS:0:7} (ruling S's doc commit)" same "$(git rev-parse "$HARN^1")" "$DOCS"
  check "${DOCS:0:7}'s parent is ${QCALC:0:7} (emend-calc's commit of P 3 and Q)" same "$(git rev-parse "$DOCS^1")" "$QCALC"
  check "${QCALC:0:7}'s parent is ${QEM:0:7} (emend's commit of Q 4 and Q 5)" same "$(git rev-parse "$QCALC^1")" "$QEM"
  check "${QEM:0:7}'s parent is ${DOCR:0:7} (P4b's doc commit)" same "$(git rev-parse "$QEM^1")" "$DOCR"
  check "${DOCR:0:7}'s parent is ${PREV:0:7} (P4a's record, local)" same "$(git rev-parse "$DOCR^1")" "$PREV"
  SHOW="git rev-list --count $BASE..$PREV"
  run "$W/base-count" git rev-list --count "$BASE..$PREV"
  check "${BASE:0:7} (main, pushed) is an ancestor of ${PREV:0:7}, 29 commits before it" sub 'git merge-base --is-ancestor "$BASE" "$PREV" && same "$(cat "$W/base-count")" 29'
  check "the range from ${PREV:0:7} holds fourteen commits" same "$(git rev-list --count "$PREV..$CODE")" 14
  check "each message is ASCII alone, its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line (specs/0063 ruling P 1)" sub '
    for c in "$CODE" "$DOCW" "$VC" "$DOCV" "$UC" "$DOCU" "$SPLIT" "$DOCT" "$GAP" "$HARN" "$DOCS" "$QCALC" "$QEM" "$DOCR"; do
      message_ok "$(git log -1 --format=%B "$c")" || exit 1
    done'
  SHOW="git log -1 --format=%B <each commit of the range> | grep -c -E '^[A-Za-z-]+: '"
  run "$W/trailer-like" bash -c 'for c in "$@"; do printf "%s %s\n" "${c:0:7}" "$(git log -1 --format=%B "$c" | grep -c -E "^[A-Za-z-]+: ")"; done' _ "$DOCR" "$QEM" "$QCALC" "$DOCS" "$HARN" "$GAP" "$DOCT" "$SPLIT" "$DOCU" "$UC" "$DOCV" "$VC" "$DOCW" "$CODE"
  check "no message body line of the range's commits begins as a trailer but the Co-Authored-By line (counts 1 1 1 1 1 1 1 1 1 1 1 1 1 1)" same "$(cut -d' ' -f2 "$W/trailer-like" | tr '\n' ' ')" "1 1 1 1 1 1 1 1 1 1 1 1 1 1 "
  accept "a planted message with a body line that begins \"word: \" passes message_ok" message_ok "$(printf "Subject\n\nA body that wraps so a line\noutcome: begins with a word.\n\n%s\n" "$COAUTH")"
  accept "a planted message with two trailers in its last paragraph fails" not message_ok "$(printf "Subject\n\nBody.\n\nReviewed-by: someone\n%s\n" "$COAUTH")"
  accept "a planted message with a Claude-Session line fails" not message_ok "$(printf "Subject\n\nBody.\nClaude-Session: x\n\n%s\n" "$COAUTH")"
  accept "a failing check in a subshell counts one no and leaves the script running" not sub 'exit 1'
  # The doc commit is read through docc, not d: check's own local d (its
  # description) would shadow it in a sub text.
  # The message names each file: by its path and full sha256 in 7f22523
  # and 79baa76 (full); fb93c5d's names specs/0065 and the sha256's first
  # eight digits (short), as it was written.
  local docc shas spec from to want label cite files form
  for spec in "$PREV|$DOCR|$DOC_FILES|$DOCR_SHAS|ruling R 1|full" "$QCALC|$DOCS|$DOCS_FILES|$DOCS_SHAS|ruling S 10|full" "$GAP|$DOCT|$DOCS_FILES|$DOCT_SHAS|ruling T 9|short" "$SPLIT|$DOCU|$DOCS_FILES|$DOCU_SHAS|ruling U 9|full" "$UC|$DOCV|$DOCS_FILES|$DOCV_SHAS|ruling V 10|full" "$VC|$DOCW|$DOCS_FILES|$DOCW_SHAS|ruling W 9|full"; do
    IFS='|' read -r from docc files shas cite form <<<"$spec"
    SHOW="git diff --no-renames --name-only $from $docc"
    run "$W/doc-names-${docc:0:7}" git diff --no-renames --name-only "$from" "$docc"
    check "the doc commit ${docc:0:7} names $(echo $files) alone ($cite)" same "$(names "$W/doc-names-${docc:0:7}")" "$files"
    check "the doc commit ${docc:0:7}'s files have the brief's sha256" same "$(for f in $files; do blob_sha "$docc" "$f"; done | tr '\n' ' ')" "$shas"
    if [ "$form" = full ]; then
    check "the doc commit ${docc:0:7}'s message names each file with its sha256 (rule GN)" sub '
      m=$(git log -1 --format=%B "$docc"); i=0
      for f in $files; do i=$((i + 1)); h=$(echo $shas | cut -d" " -f$i)
        printf "%s\n" "$m" | grep -q -x -F "$f sha256 $h" || exit 1; done'
    else
    check "the doc commit ${docc:0:7}'s message names specs/0065 with its sha256's first eight digits and ROADMAP unchanged" sub '
      m=$(git log -1 --format=%B "$docc"); h=$(echo $shas | cut -d" " -f1)
      printf "%s\n" "$m" | grep -q -F "specs/0065 sha256 ${h:0:8}" && printf "%s\n" "$m" | grep -q -F "ROADMAP unchanged at c09aa684"'
    fi
  done
  for spec in "$DOCR|$QEM|$QEM_FILES|emend's Q 4 and Q 5: cache.rs and its tests|Q 4, Q 5" \
    "$QEM|$QCALC|$QCALC_FILES|emend-calc's P 3 and Q: recalc.rs, recalc/book.rs and recalc/tests.rs|P 3, Q 1 to Q 5" \
    "$DOCS|$HARN|$HARN_FILES|the harness: the lock, calc-survey's manifest, compare.rs, whole.rs, harness.rs and its tests, main.rs and the two controls with their README|R 4 to R 11, S" \
    "$HARN|$GAP|$GAP_FILES|the differences' kinds and gaps: compare.rs, harness.rs and its tests|kinds and gap" \
    "$DOCT|$SPLIT|$SPLIT_FILES|ruling T 3 to T 5: whole.rs, harness.rs and its tests|T 3 to T 5" \
    "$DOCU|$UC|$U_FILES|ruling U: whole.rs, harness.rs and its tests, main.rs, the fixtures README and the third control|U 2, U 4, U 5, U 7" \
    "$DOCV|$VC|$V_FILES|ruling V 3 and V 4: numeric.rs and its tests, and control 3 generated again with its README and test|V 3, V 4" \
    "$DOCW|$CODE|$W_FILES|ruling W 4: harness.rs and its tests|W 4"; do
    IFS='|' read -r from to want label cite <<<"$spec"
    SHOW="git diff --no-renames --name-only $from $to"
    run "$W/names-${to:0:7}" git diff --no-renames --name-only "$from" "$to"
    check "the commit of $label alone" same "$(names "$W/names-${to:0:7}")" "$want"
    check "the commit ${to:0:7}'s subject names $cite" sub "git log -1 --format=%B \"$to\" | head -n 1 | grep -q -F \"$cite\""
  done
  SHOW="git diff $PREV $CODE -- Cargo.toml Cargo.lock"
  run "$W/ws-diff" git diff "$PREV" "$CODE" -- Cargo.toml Cargo.lock
  check "the workspace's manifest does not change and the lock's one change is calc-survey's edge to quick-xml, already in the lock (no package added)" same "$(grep -E '^[+-][^+-]|^[+-]$' "$W/ws-diff" | tr '\n' '|')" '+ "quick-xml",|'
  check "the lock's quick-xml is 0.42.0, as the core pins it" sub 'git show "$CODE:Cargo.lock" | grep -A1 -x -F "name = \"quick-xml\"" | grep -q -x -F "version = \"0.42.0\""'
  SHOW="git diff --no-renames --name-only $PREV $CODE -- crates/emend"
  run "$W/core-names" git diff --no-renames --name-only "$PREV" "$CODE" -- crates/emend
  check "the files of crates/emend the range changes are emend's commit's (cache.rs and its tests, behind the feature)" same "$(names "$W/core-names")" "$QEM_FILES"
  SHOW="git show $CODE:crates/emend-calc/Cargo.toml | sed -n '/^\\[dependencies\\]/,\$p'"
  run "$W/calc-deps" bash -c 'git show "$1:crates/emend-calc/Cargo.toml" | sed -n "/^\[dependencies\]/,\$p"' _ "$CODE"
  check "emend-calc keeps its one dependency, emend, with refs, dates, numfmt, metadata, tables and cache" same "$(grep -v -E '^(#|$)' "$W/calc-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../emend", features = ["refs", "dates", "numfmt", "metadata", "tables", "cache"] }|'
  SHOW="git show $CODE:tools/calc-survey/Cargo.toml | sed -n '/^\\[dependencies\\]/,/^\$/p'"
  run "$W/tool-deps" bash -c 'git show "$1:tools/calc-survey/Cargo.toml" | sed -n "/^\[dependencies\]/,/^\$/p"' _ "$CODE"
  check "calc-survey depends on emend with refs, metadata, tables and cache, on emend-calc, and on quick-xml pinned as the core pins it, alone" same "$(grep -v -E '^(#|$)' "$W/tool-deps" | tr '\n' '|')" '[dependencies]|emend = { path = "../../crates/emend", features = ["refs", "metadata", "tables", "cache"] }|emend-calc = { path = "../../crates/emend-calc" }|quick-xml = { version = "=0.42.0", default-features = false }|'
  SHOW="git grep -n -E 'unsafe' $CODE -- crates/emend-calc tools/calc-survey crates/emend/src/cache.rs"
  run "$W/unsafe" git grep -n -E 'unsafe' "$CODE" -- crates/emend-calc tools/calc-survey crates/emend/src/cache.rs
  check "the one mention of unsafe in emend-calc, calc-survey and emend's cache.rs is emend-calc's lib.rs's #![forbid(unsafe_code)]" sub '[ "$(wc -l <"$W/unsafe" | tr -d " ")" = 1 ] && grep -q -E "^[0-9a-f]+:crates/emend-calc/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$" "$W/unsafe"'
  SHOW="git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' $CODE -- crates/emend-calc crates/emend/src/cache.rs crates/emend/src/package/tests/cache.rs"
  run "$W/corpus-grep" git grep -n -i -E 'corpus|emend-testing|std::fs|File::open|read_dir|env::args' "$CODE" -- crates/emend-calc crates/emend/src/cache.rs crates/emend/src/package/tests/cache.rs
  grep -v -E '^[^:]+:[^:]+:[0-9]+:[[:space:]]*//' "$W/corpus-grep" >"$W/corpus-code"
  note "lines above that are comments: $(( $(wc -l <"$W/corpus-grep") - $(wc -l <"$W/corpus-code") )); code lines: $(wc -l <"$W/corpus-code" | tr -d ' ')"
  check "emend-calc, emend's cache.rs and their tests name no corpus and open no file in a code line (0 code lines)" same "$(wc -c <"$W/corpus-code" | tr -d ' ')" 0
  git show "$CODE:crates/emend-calc/src/recalc.rs" >"$W/recalc.rs"
  calls() { grep -v -E '^[[:space:]]*//' "$1" | awk '/eval_one\(/{a++} /evaluate\(/{b++} END{print a+0, b+0}'; }
  check "recalc.rs calls evaluate once and eval_one never (ruling M 7)" same "$(calls "$W/recalc.rs")" "0 1"
  check "recalc.rs builds the graph once and runs it once (ruling M 4)" same "$(grep -v -E '^[[:space:]]*//' "$W/recalc.rs" | grep -c -E 'graph::(build|run)\(')" 2
  SHOW="git show $CODE:crates/emend-calc/src/recalc.rs | grep -E '^pub (fn|enum|struct) '"
  run "$W/recalc-pub" bash -c 'git show "$1:crates/emend-calc/src/recalc.rs" | grep -E "^pub (fn|enum|struct) "' _ "$CODE"
  check "the module's one public call is still recalculate (the bounded form is crate-private)" same "$(grep -c -E '^pub fn ' "$W/recalc-pub"):$(grep -E '^pub fn ' "$W/recalc-pub" | cut -c1-21)" "1:pub fn recalculate<R:"
  SHOW="git show $CODE:crates/emend-calc/src/eval.rs | grep -E '^ *Class::[A-Za-z]+ => \"[a-z_]+\",\$'"
  run "$W/keys" bash -c 'git show "$1:crates/emend-calc/src/eval.rs" | grep -E "^ *Class::[A-Za-z]+ => \"[a-z_]+\",\$"' _ "$CODE"
  check "the refusal keys are the sixteen in the same order" same "$(sed -E 's/.*=> "([a-z_]+)",$/\1/' "$W/keys" | tr '\n' ' ')" "$WANT_KEYS"
  SHOW="git grep -n -E '(SystemTime|Instant)::now|chrono|Local::now' $CODE -- crates/emend-calc crates/emend/src/cache.rs crates/emend/src/package/tests/cache.rs tools/calc-survey/src/harness.rs"
  run "$W/clock" git grep -n -E '(SystemTime|Instant)::now|chrono|Local::now' "$CODE" -- crates/emend-calc crates/emend/src/cache.rs crates/emend/src/package/tests/cache.rs tools/calc-survey/src/harness.rs
  check "no file of emend-calc, of the feature, nor the harness reads a clock" same "$(wc -c <"$W/clock" | tr -d ' ')" 0
  SHOW="git show $CODE:tools/calc-survey/src/harness.rs | grep -n -E 'Command|process::|podman|soffice'"
  run "$W/harness-proc" bash -c 'git show "$1:tools/calc-survey/src/harness.rs" | grep -n -E "Command|process::|podman|soffice"' _ "$CODE"
  check "the harness starts no process and names no container (the driver runs LibreOffice)" same "$(wc -c <"$W/harness-proc" | tr -d ' ')" 0
  local f i=0 want_sha
  for f in $CONTROLS; do
    i=$((i + 1)); want_sha=$(echo $CONTROL_SHAS | cut -d' ' -f$i)
    check "the control $(basename "$f") is committed with sha256 ${want_sha:0:8}, as its README names it" sub 'same "$(blob_sha "$CODE" "$f")" "$want_sha" && git show "$CODE:tools/calc-survey/tests/fixtures/README.md" | grep -q -F "$want_sha"'
  done
  SHOW="git diff --no-renames --name-only $PREV $CODE"
  run "$W/range-names" git diff --no-renames --name-only "$PREV" "$CODE"
  note "the range's files: $(wc -l <"$W/range-names" | tr -d ' ')"
  check "the range changes the fourteen commits' files and no other" same "$(sort "$W/range-names" | tr '\n' ' ')" "$(printf '%s\n' $DOC_FILES $DOCS_FILES $QEM_FILES $QCALC_FILES $HARN_FILES $GAP_FILES $SPLIT_FILES $U_FILES $V_FILES $W_FILES | sort -u | tr '\n' ' ')"
  grep -v -E '\.xlsx$' "$W/range-names" >"$W/range-text"
  check "no U+2014 and no non-ASCII byte in any text file the range changes (the three controls are zip archives, checked by their sha256)" sub '[ -s "$W/range-text" ] && for f in $(cat "$W/range-text"); do git show "$CODE:$f" >"$W/blob"; [ "$(grep -c -F "$EMDASH" "$W/blob")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$W/blob")" ] || exit 1; done'
  check "the files left out of that test are the three controls alone (ruling V 9)" same "$(grep -c -E '\.xlsx$' "$W/range-names")" 3
  printf 'x \342\200\224 y\n' >"$RUN/ctl-emdash"
  accept "the same test over a planted file with one U+2014 fails" not sub 'f="$RUN/ctl-emdash"; [ "$(grep -c -F "$EMDASH" "$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n\t -~" <"$f")" ] || exit 1'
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
# emend's lib with the feature off is run alone (-p emend), so no other
# package's request turns the feature on (ruling N 2).
tests() {
  note "## the tests on both targets"
  local spec label want args tgt f t
  for spec in \
    "lexer|$LEXER_TESTS|-p emend --features refs,rowcol --lib refs:: -- --skip refs::repair::" \
    "repair|$REPAIR_TESTS|-p emend --features refs,rowcol --lib refs::repair::" \
    "autofit|$AUTOFIT_TESTS|-p emend --features autofit --lib -- autofit:: numfmt::" \
    "emend-off|$EMEND_OFF_TESTS|-p emend --lib" \
    "emend-on|$EMEND_ON_TESTS|-p emend --features cache --lib" \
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
      check "$label tests on $tgt: exit 0, 'test result: ok. $want passed; 0 failed'" sub 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$f"'
    done
  done
  local m mod want TF
  # The per-module count, read through $mod, $want and $TF (specs/0062
  # ruling H 1).
  local COUNT='same "$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::tests::[a-z0-9_]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-emend-calc
  for m in "parser $CALC_PARSER" "eval $CALC_EVAL" "eval::aggregate $CALC_AGGREGATE" "eval::area $CALC_AREA" "eval::criteria $CALC_CRITERIA" "eval::dates $CALC_DATES" "eval::functions $CALC_FUNCTIONS" "eval::lookup $CALC_LOOKUP" "eval::names $CALC_NAMES" "eval::numeric $CALC_NUMERIC" "eval::table $CALC_TABLE" "eval::text $CALC_TEXT" "value $CALC_VALUE" "graph $CALC_GRAPH" "recalc $CALC_RECALC"; do
    mod=${m% *}; want=${m#* }
    check "emend-calc's $mod tests: $want ok on each target" eval "$COUNT"
  done
  # The feature's tests are the module package::tests::cache itself, so
  # they are counted by its name with no ::tests:: after it (dry run 1's
  # defect: COUNT adds one).
  local KC='same "$(grep -c -E "^test package::tests::cache::[a-z0-9_]+ \.\.\. ok$" "$W/test-emend-on-host"):$(grep -c -E "^test package::tests::cache::[a-z0-9_]+ \.\.\. ok$" "$W/test-emend-on-$I686")" "$CACHE_TESTS:$CACHE_TESTS"'
  check "emend's feature tests (package::tests::cache): $CACHE_TESTS ok on each target with the feature on" eval "$KC"
  check "with the feature off no test of the feature runs, on either target" same "$(grep -c -E '^test package::tests::cache::' "$W/test-emend-off-host"):$(grep -c -E '^test package::tests::cache::' "$W/test-emend-off-$I686")" "0:0"
  check "the feature adds its $CACHE_TESTS tests and no other: with it on, $EMEND_ON_TESTS = $EMEND_OFF_TESTS + $CACHE_TESTS" same "$EMEND_ON_TESTS" "$((EMEND_OFF_TESTS + CACHE_TESTS))"
  # autofit's and the renderer's own tests, by their modules' first name.
  local AF='same "$(grep -c -E "^test $mod::[a-z0-9_:]+ \.\.\. ok$" "$TF-host"):$(grep -c -E "^test $mod::[a-z0-9_:]+ \.\.\. ok$" "$TF-$I686")" "$want:$want"'
  TF=$W/test-autofit
  for m in "autofit $AUTOFIT_MOD" "numfmt $NUMFMT_MOD"; do
    mod=${m% *}; want=${m#* }
    check "emend's $mod tests: $want ok on each target" eval "$AF"
  done
  # Ruling N 2: the formula rule, byte for byte, with the feature off and
  # through emend's own calls with it on.
  for t in package::tests::replacing_a_normal_formula_drops_the_chain_in_the_same_write package::tests::replacing_a_formula_without_a_chain_changes_the_sheet_and_the_flag_alone package::tests::a_written_formula_drops_the_chain_and_sets_the_flag package::tests::a_value_edit_that_removes_no_formula_keeps_the_chain package::tests::a_formula_overridden_by_a_number_leaves_the_chain_and_calc_pr package::tests::recalculate_on_open_then_a_written_formula_writes_the_attribute_once; do
    check "the emend test $t passed with the feature off and on, on both targets (ruling N 2)" sub 'for s in off on; do grep -q -x "test $t ... ok" "$W/test-emend-$s-host" && grep -q -x "test $t ... ok" "$W/test-emend-$s-$I686" || exit 1; done'
  done
  for t in package::tests::cache::a_cached_value_is_written_beside_a_normal_formula_kept_byte_for_byte package::tests::cache::the_formula_element_is_copied_as_written package::tests::cache::a_shared_master_and_a_member_take_a_cached_value package::tests::cache::a_value_is_written_where_the_old_stood_or_after_the_formula package::tests::cache::a_cell_without_a_normal_or_shared_formula_is_refused package::tests::cache::a_value_the_format_cannot_carry_and_a_second_value_edit_are_refused package::tests::cache::a_cached_value_leaves_the_chain_and_the_flag package::tests::cache::a_new_formula_with_its_value_drops_the_chain_and_not_the_flag package::tests::cache::a_formula_replaced_by_a_value_drops_the_chain_and_not_the_flag package::tests::cache::emends_own_formula_edits_keep_the_rule_with_the_feature_on package::tests::cache::a_quiet_formula_edit_without_a_chain_changes_the_sheet_alone package::tests::cache::check_refuses_what_the_write_refuses; do
    check "the emend test $t passed on both targets (rulings M 3, N 2, Q 4 and Q 5)" sub 'grep -q -x "test $t ... ok" "$W/test-emend-on-host" && grep -q -x "test $t ... ok" "$W/test-emend-on-$I686"'
  done
  TF=$W/test-emend-calc
  for t in eval::numeric::tests::pmt_keeps_the_digits_of_a_small_rate eval::numeric::tests::pmt_at_a_rate_of_minus_1_and_below_takes_the_power_as_written recalc::tests::a_chain_a_name_a_table_column_and_a_shared_member_are_written recalc::tests::a_value_equal_to_the_cached_one_is_still_written_and_counted recalc::tests::a_cycle_left_and_a_kept_formula_upstream_set_the_flag recalc::tests::a_cycle_that_reads_another_cell_is_computed recalc::tests::the_formulas_fed_by_every_edit recalc::tests::a_new_formula_drops_the_chain_and_not_the_flag recalc::tests::a_formula_replaced_by_a_value_drops_the_chain_and_not_the_flag recalc::tests::a_new_formula_not_computed_is_written_without_a_value_and_sets_the_flag recalc::tests::a_number_reads_back_as_the_double_computed recalc::tests::an_edit_of_a_cell_in_a_shared_formula_or_of_no_sheet_records_nothing recalc::tests::a_text_value_and_a_text_result recalc::tests::a_formula_replaced_by_a_new_formula recalc::tests::a_name_whose_text_calls_offset_feeds_its_reader_by_every_edit recalc::tests::a_name_inside_a_name_is_looked_into recalc::tests::a_name_whose_text_does_not_parse_feeds_its_reader_which_is_not_written recalc::tests::a_reader_of_a_cell_an_array_formula_fills_is_stale_when_the_edit_reaches_it recalc::tests::an_array_formula_whose_range_cannot_be_read_makes_its_sheet_stale recalc::tests::offset_reaching_a_formula_the_edit_does_not_feed_reads_its_cached_value recalc::tests::a_filled_cell_the_edits_do_not_reach_reads_as_cached_in_any_order recalc::tests::the_cells_filled_in_a_workbook_are_bounded_together recalc::tests::a_data_table_and_an_array_without_text_are_reported_by_their_kind recalc::tests::a_new_formula_without_a_chain_changes_the_sheet_alone recalc::tests::a_computed_value_the_format_cannot_carry_is_not_written; do
    check "the emend-calc test $t passed on both targets (rulings M 10, N 4, O 3 to O 5, P 3 and Q 1 to Q 5)" sub 'grep -q -x "test $t ... ok" "$W/test-emend-calc-host" && grep -q -x "test $t ... ok" "$W/test-emend-calc-$I686"'
  done
  check "calc-survey's harness tests: $HARNESS_TESTS ok on each target" same "$(grep -c -E '^test harness::tests::[a-z0-9_]+ \.\.\. ok$' "$W/test-calc-survey-host"):$(grep -c -E '^test harness::tests::[a-z0-9_]+ \.\.\. ok$' "$W/test-calc-survey-$I686")" "$HARNESS_TESTS:$HARNESS_TESTS"
  for t in harness::tests::runs_a_and_b_take_the_first_cell_read_and_the_one_read_most harness::tests::there_is_no_run_b_when_the_cell_read_most_is_the_first harness::tests::a_sheet_with_a_range_that_cannot_be_read_gives_no_cell harness::tests::a_run_writes_its_output_and_manifest_with_no_finding harness::tests::the_sheet_check_refuses_any_other_difference harness::tests::the_workbook_check_allows_the_flag_alone harness::tests::a_manifest_value_survives_a_tab_and_a_line_break harness::tests::the_controls_cache_a_wrong_value_and_differ_by_the_flag_alone harness::tests::the_second_pass_agrees_with_copies_that_hold_emends_values harness::tests::a_cell_written_on_another_sheet_is_checked_and_listed_by_its_position harness::tests::the_committed_controls_are_the_generators harness::tests::a_gap_is_banded_by_its_relative_size harness::tests::a_new_difference_is_split_by_evaluating_the_copy_and_cells_not_written_are_counted harness::tests::a_formulas_operators_are_classed harness::tests::control_3_is_the_committed_fixture_and_its_run_writes_both_forms harness::tests::a_copy_that_rounds_near_zero_to_zero_and_moves_a_balance_is_counted harness::tests::under_a_new_difference_are_the_fed_functions_and_the_moved_cells_it_reads harness::tests::a_copys_value_is_the_double_rounded_to_16_digits_then_15; do
    check "the calc-survey test $t passed on both targets (rulings R 4 to R 7, S 1 to S 9)" sub 'grep -q -x "test $t ... ok" "$W/test-calc-survey-host" && grep -q -x "test $t ... ok" "$W/test-calc-survey-$I686"'
  done
  for t in compare::whole::tests::a_cell_of_an_unmarked_component_that_reads_itself_is_left_on_a_cycle compare::whole::tests::a_stale_cell_is_not_counted_as_reading_a_kept_cell compare::whole::tests::each_differ_cell_is_counted_by_its_cached_digits compare::whole::tests::a_component_on_a_cycle_is_evaluated_by_what_its_cells_read compare::whole::tests::each_formula_cell_gets_one_outcome_from_computed_precedents; do
    check "the calc-survey test $t passed on both targets (rulings K 5, L 6 and L 7)" sub 'grep -q -x "test $t ... ok" "$W/test-calc-survey-host" && grep -q -x "test $t ... ok" "$W/test-calc-survey-$I686"'
  done
  check "the lexer's set ran no repair test on either target (the repair tests run once)" same "$(grep -c -E '^test refs::repair::' "$W/test-lexer-host"):$(grep -c -E '^test refs::repair::' "$W/test-lexer-$I686")" "0:0"
  printf 'test eval::tests::a ... ok\ntest eval::tests::b ... FAILED\ntest value::tests::c ... ok\ntest eval::area::tests::d ... ok\n' >"$RUN/ctl-tests-host"
  cp "$RUN/ctl-tests-host" "$RUN/ctl-tests-$I686"
  TF=$RUN/ctl-tests; mod=eval; want=1
  accept "the per-module count, the same eval'd string as the checks, over a planted output on each target (one ok, one failed, one other module, one submodule) is 1" eval "$COUNT"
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

# same_as_record <label> <output> <record>: the output is the record's
# bytes; when not, the lines that differ are printed (ids, keys and counts
# alone: every output here holds nothing else) and named by workbook id.
same_as_record() {
  local label=$1 out=$2 rec=$3 v5=${4:-}
  SHOW="cmp $rec <run>/$(basename "$out")"
  run "$W/cmp-$label" cmp "$rec" "$out"
  if [ -n "$v5" ]; then
    # Ruling V 5: the output may differ from P4a's record on PMT's cells;
    # each line that differs is printed (ids, keys and counts alone, the
    # lines of two outputs that pass the line checks).
    if [ "$RC" = 0 ]; then
      note "$label is the same bytes as ${rec}'s (ruling V 5)"
    else
      SHOW="diff $rec <run>/$(basename "$out")"
      run "$W/diff-$label" diff "$rec" "$out"
      note "$label differs from ${rec} in $(grep -c -E '^[<>] ' "$W/diff-$label") lines (ruling V 5; above, < the record's, > this run's); of them, lines whose key names PMT: $(grep -E '^[<>] ' "$W/diff-$label" | grep -c -i -E '(^|[.	])pmt([.	]|$)'), others: $(grep -E '^[<>] ' "$W/diff-$label" | grep -c -v -i -E '(^|[.	])pmt([.	]|$)')"
    fi
    return 0
  fi
  check "$label is the same bytes as ${rec}'s" same "$RC" 0
  if [ "$RC" != 0 ]; then
    SHOW="diff $rec <run>/$(basename "$out")"
    run "$W/diff-$label" diff "$rec" "$out"
    note "the workbook ids of the lines that differ: $(grep -E '^[<>] [0-9a-f]{12}	' "$W/diff-$label" | cut -c3-14 | sort -u | tr '\n' ' ')"
    finding "$label differs from its record in $(grep -c -E '^[<>] ' "$W/diff-$label") lines (above, < the record's, > this run's)"
  fi
}

# The 52 listed functions of the corpus (byfunction's FIRST_SET and
# PART_4): a key of the comparison may hold one of them, upper case.
readonly FN52="IF|IFERROR|AND|NOT|TRUE|FALSE|NA|ISNUMBER|CHOOSE|ABS|MOD|ROUND|SUM|AVERAGE|MIN|MAX|COUNTA|LARGE|RANK|SUBTOTAL|SUMPRODUCT|SUMIF|SUMIFS|COUNTIF|COUNTIFS|AVERAGEIF|INDEX|MATCH|VLOOKUP|ROW|ROWS|COLUMN|OFFSET|DATE|DATEVALUE|DAY|EDATE|EOMONTH|MONTH|NETWORKDAYS|TODAY|WEEKDAY|YEAR|LEFT|LEN|LOWER|TEXT|TRIM|UPPER|VALUE|PMT|SLOPE"
readonly CMP_KEY_RE='^[a-z0-9_]+([.][a-z0-9_-]+)*$'

# calc <label> <mode or -> <output>: one calc-survey run over the corpus,
# its stdout to the output and its stderr printed; sets RC.
calc() {
  local label=$1 mode=$2 out=$3
  if [ "$mode" = - ]; then
    echo "\$ <target-root>/release/calc-survey <corpus> (stdout to <run>/$(basename "$out"), not printed here; stderr below)"
    "$TR/release/calc-survey" "$CORPUS" >"$out" 2>"$W/$label.err"
  else
    echo "\$ <target-root>/release/calc-survey $mode <corpus> (stdout to <run>/$(basename "$out"), not printed here; stderr below)"
    "$TR/release/calc-survey" "$mode" "$CORPUS" >"$out" 2>"$W/$label.err"
  fi
  RC=$?
  cat "$W/$label.err"
  note "$label exit status: $RC; $(basename "$out"): $(wc -l <"$out" | tr -d ' ') lines; $(grep -c -E '^[0-9a-f]{12}	' "$out") by workbook id, $(grep -c '^total	' "$out") total, $(grep -c '^summary	' "$out") summary; sha256 $(sha256sum <"$out" | cut -d' ' -f1)"
  check "$label exits 0 with nothing on stderr" same "$RC:$(wc -c <"$W/$label.err" | tr -d ' ')" "0:0"
}

# outputs: the comparison, the criteria count, the survey and its count
# by function, each the same bytes as P4a's record (rulings R 11, Q 8).
outputs() {
  note "## the comparison, the criteria count, the survey and --functions, each against P4a's record (rulings R 11 and Q 8)"
  check "the comparison's record is the one recorded (sha256 ${REC_COMPARE_SHA:0:8})" same "$(sha256sum <"$REC_COMPARE" | cut -d' ' -f1)" "$REC_COMPARE_SHA"
  check "the criteria count's record is the one recorded (sha256 ${REC_CRITERIA_SHA:0:8})" same "$(sha256sum <"$REC_CRITERIA" | cut -d' ' -f1)" "$REC_CRITERIA_SHA"
  local spec mode out rec label
  for spec in "compare|--compare|$CMPOUT|$REC_COMPARE" "criteria|--criteria|$CRITOUT|$REC_CRITERIA" "survey|-|$SURVOUT|$REC_SURVEY" "functions|--functions|$FNOUT|$REC_FUNCTIONS"; do
    IFS='|' read -r label mode out rec <<<"$spec"
    calc "$label" "$mode" "$out"
    if [ "$label" = survey ]; then same_as_record "$label" "$out" "$rec"; else same_as_record "$label" "$out" "$rec" v5; fi
  done
  check "compare.txt and criteria.txt hold no key of the class cycle (the graph's; ruling I 12)" same "$(grep -c -E 'refused[.]cycle' "$CMPOUT" "$CRITOUT" | cut -d: -f2 | tr '\n' ' ')" "0 0 "
  printf 'total\tproof.read\t2\n' >"$RUN/ctl-rec-a"; printf 'total\tproof.read\t3\n' >"$RUN/ctl-rec-b"
  accept "cmp refuses two planted outputs one count apart" not cmp -s "$RUN/ctl-rec-a" "$RUN/ctl-rec-b"
}

# graph: calc-survey --graph, against P4a's record (ruling Q 8).
readonly GRAPH_KEY_RE='^[a-z0-9_]+([.][a-z0-9_]+)*$'
graph() {
  note "## the --graph count against P4a's record (ruling Q 8)"
  check "the graph count's record is the one recorded (sha256 ${REC_GRAPH_SHA:0:8})" same "$(sha256sum <"$REC_GRAPH" | cut -d' ' -f1)" "$REC_GRAPH_SHA"
  calc graph --graph "$GRAPHOUT"
  check "every line of graph.txt is an allowed line (count of others 0)" same "$(allowed_bad "$GRAPHOUT" "$GRAPH_KEY_RE")" 0
  same_as_record graph "$GRAPHOUT" "$REC_GRAPH" v5
  note "the tool's own graph of P1 (graph.txt): cells $(total "$GRAPHOUT" graph.cells), edges $(total "$GRAPHOUT" graph.edges), cells in a cycle $(total "$GRAPHOUT" graph.cells.in_cycle), of them reading themselves $(total "$GRAPHOUT" graph.cells.reads_itself), cycles $(total "$GRAPHOUT" graph.cycles), kept $(total "$GRAPHOUT" graph.cells.kept), reading a kept cell $(total "$GRAPHOUT" graph.cells.reading_kept)"
}


# The keys of --whole: fixed words, or a listed function's name in its
# places (ruling I 13).
readonly WHOLE_KEY_RE="^([a-z0-9_]+([.][a-z0-9_]+)*|whole[.]fn[.](${FN52})[.](read|agree|differ|refused|stale|excel_agree)|whole[.]changed[.]fn[.](${FN52})|whole[.]cycle[.]edge[.](reference|table)[.](direct|name)[.]((${FN52})[.][0-9]+|none[.]none))\$"
readonly DIGITS_RE='^whole[.]differ[.]digits[.](1_to_12|13_to_15|16|17_or_more|none)[.](yes|no|no_digits)$'
# whole: calc-survey --whole, against P4a's record, whole (ruling Q 8).
whole() {
  note "## the whole workbook: --whole against P4a's record (ruling Q 8)"
  check "the whole.txt record is the one recorded (sha256 ${REC_WHOLE_SHA:0:8})" same "$(sha256sum <"$REC_WHOLE" | cut -d' ' -f1)" "$REC_WHOLE_SHA"
  calc whole --whole "$WHOLEOUT"
  grep -v -E '^function	' "$WHOLEOUT" >"$W/whole-counts"
  grep -E '^function	' "$WHOLEOUT" >"$W/whole-functions"
  check "every line of whole.txt but its function lines is an allowed line: an id, total or summary, a key, a count (count of others 0)" same "$(allowed_bad "$W/whole-counts" "$WHOLE_KEY_RE")" 0
  same_as_record whole "$WHOLEOUT" "$REC_WHOLE" v5
  check "--whole read $WANT_BOOKS workbooks and is whole" same "$(summary "$WHOLEOUT" workbooks):$(summary "$WHOLEOUT" whole)" "$WANT_BOOKS:yes"
  note "the 52 functions under --whole: proven $(grep -c '	proven$' "$W/whole-functions"), unproven $(grep -c '	unproven$' "$W/whole-functions")"
}

# The harness's lines: a workbook id, total or summary, a key and a count
# (yes or no for a summary); a finding line "finding", an id, a run kind
# (a or b), a check and a count; a control line "control", its number, a
# fixed key, yes or no. Nothing else (ruling S 8).
harness_bad() {
  awk -F'\t' '
    $1 == "finding" { if (NF != 5 || $2 !~ /^[0-9a-f]{12}$/ || $3 !~ /^(a|b)$/ || $4 !~ /^[a-z_]+$/ || $5 !~ /^[0-9]+$/) print "finding"; next }
    $1 == "control" { if (NF != 4 || $2 !~ /^(1|2|3)$/ || $3 !~ /^[a-z0-9_]+$/ || $4 !~ /^(yes|no)$/) print "control"; next }
    {
      if (NF != 3) { print "fields"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ /^[a-z0-9_]+([.][a-z0-9_]+)*$/) { print "key"; next }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}

# lo_copy <label> <in dir> <file> <copy>: LibreOffice by the pinned image's
# macro (ruling S 5): the file opened from <in dir>, mounted read only,
# recalculated and stored as <copy> in the copies directory; no network.
# Prints one line: the label, the exit status, whether the copy was
# written, and how many stderr lines are not the allowed javaldx line.
# Sets LO_OK to 1 when the status is 0, the copy is written and stderr
# holds no other line; a run that times out is killed and its container
# removed by name, as lo-check.sh does.
LO_N=0
lo_copy() {
  local label=$1 indir=$2 base=$3 copy=$4 rc name other written
  LO_N=$((LO_N + 1))
  name=emend-lo-p4b-$$-$LO_N
  timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id \
    -v "$indir":/in:ro -v "$SCR/copies":/out "$LO_IMAGE_ID" \
    "macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")" \
    </dev/null >"$W/lo-$LO_N.out" 2>"$W/lo-$LO_N.err" 3>&-
  rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -ge 128 ]; then
    podman rm -f --time 0 "$name" </dev/null >"$W/lo-$LO_N.rm" 2>&1 3>&-
  fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$W/lo-$LO_N.err" | grep -c .)
  if [ -s "$SCR/copies/$copy" ]; then written=yes; else written=no; fi
  note "lo: $label: exit $rc; copy written: $written; stderr lines other than the javaldx line: $other; stdout lines: $(wc -l <"$W/lo-$LO_N.out" | tr -d ' ')"
  LO_OK=0
  if [ "$rc" = 0 ] && [ "$written" = yes ] && [ "$other" = 0 ]; then LO_OK=1; fi
}

harness() {
  note "## the harness, first pass (rulings R 4, R 5 and S 1 to S 4, S 8)"
  echo "\$ <target-root>/release/calc-survey --recalc-harness <corpus> <run>/scratch (stdout to <run>/harness.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --recalc-harness "$CORPUS" "$SCR" >"$HARNOUT" 2>"$W/harness.err"
  local rc=$?
  cat "$W/harness.err"
  note "harness exit status: $rc; harness.txt: $(wc -l <"$HARNOUT" | tr -d ' ') lines; sha256 $(sha256sum <"$HARNOUT" | cut -d' ' -f1)"
  check "the first pass exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/harness.err" | tr -d ' ')" "0:0"
  check "every line of harness.txt is an allowed line: ids, run kinds, keys, counts, booleans (count of others 0; ruling S 8)" same "$(harness_bad "$HARNOUT")" 0
  printf '0123456789ab\tharness.a.runs\t1\nfinding\t0123456789ab\ta\tsheet\t1\nfinding\tSheet1\ta\tsheet\t1\n0123456789ab\tB7\t1\n' >"$RUN/ctl-harness.txt"
  accept "of four planted lines, the finding naming a sheet and the line with a cell for a key are refused (2)" same "$(harness_bad "$RUN/ctl-harness.txt")" 2
  note "the first pass's summary lines:"
  grep '^summary	' "$HARNOUT" | sed 's/^/#   /'
  check "the first pass read $WANT_BOOKS workbooks, wrote its manifest and is whole" same "$(summary "$HARNOUT" workbooks):$(summary "$HARNOUT" manifest_written):$(summary "$HARNOUT" whole)" "$WANT_BOOKS:yes:yes"
  note "the first pass's totals that are not 0 (ruling R 5: by run kind and by producer):"
  awk -F'\t' '$1 == "total" && $3 != 0' "$HARNOUT" | sed 's/^/#   /'
  local runs_a runs_b runs outs lines
  runs_a=$(total "$HARNOUT" harness.a.runs); runs_b=$(total "$HARNOUT" harness.b.runs)
  runs=$((runs_a + runs_b))
  outs=$(find "$SCR/out" -maxdepth 1 -type f -name '*.xlsx' 2>/dev/null | wc -l | tr -d ' ')
  lines=$(grep -c '^run	' "$SCR/manifest.tsv")
  note "runs: a $runs_a, b $runs_b; outputs written $outs; manifest run lines $lines"
  check "each run but one whose write failed wrote one output and one manifest run line" same "$outs:$lines" "$(( runs - $(total "$HARNOUT" harness.a.write_fails) - $(total "$HARNOUT" harness.b.write_fails) )):$(( runs - $(total "$HARNOUT" harness.a.write_fails) - $(total "$HARNOUT" harness.b.write_fails) ))"
  check "the workbooks with no cell to edit, with a run a, with no graph and unreadable make all $WANT_BOOKS" same "$(( $(total "$HARNOUT" harness.no_cell) + runs_a + $(total "$HARNOUT" harness.graph.too_many_edges) + $(total "$HARNOUT" harness.unreadable) ))" "$WANT_BOOKS"
  local f
  while IFS=$'\t' read -r _ id kind chk n; do
    finding "the first pass: workbook $id, run $kind, check $chk failed ($n)"
  done < <(grep '^finding	' "$HARNOUT")
  note "the first pass's findings: $(grep -c '^finding	' "$HARNOUT")"

  note "## the controls (ruling R 7)"
  local i=0 c
  for c in $CONTROLS; do
    i=$((i + 1))
    cp "$REPO/$c" "$SCR/controls/control-$i.xlsx"
  done
  mkdir -p "$W/gen"
  SHOW="<target-root>/release/calc-survey --recalc-controls <run>/work/gen"
  run "$W/gen.txt" "$TR/release/calc-survey" --recalc-controls "$W/gen"
  check "the generator writes the three controls the same bytes as the committed ones (rulings S 9 and U 4)" sub 'same "$RC" 0 && cmp -s "$W/gen/control-1.xlsx" "$SCR/controls/control-1.xlsx" && cmp -s "$W/gen/control-2.xlsx" "$SCR/controls/control-2.xlsx" && cmp -s "$W/gen/control-3.xlsx" "$SCR/controls/control-3.xlsx"'
  cp "$W/gen/control-3-out.xlsx" "$W/gen/control-3.tsv" "$SCR/controls/"
  note "control 3's run (ruling U 5): its output and manifest copied from the generator into <run>/scratch/controls; written cells by sheet position: $(cut -f2 "$SCR/controls/control-3.tsv" | sort | uniq -c | tr -s ' ' | tr '\n' ';')"

  note "## LibreOffice: the plan (ruling R 9), printed before the first container command"
  note "plan: rootless podman, no elevation; the image by its id $LO_IMAGE_ID, digest $LO_DIGEST (records/libreoffice-2026-09-15.md)"
  note "plan: each container runs with --network=none and --userns=keep-id, its input directory mounted read only at /in (the corpus for an unedited input, <run>/scratch/out for an output, <run>/scratch/controls for a control) and <run>/scratch/copies at /out"
  note "plan: the image's macro Standard.Corpus.Convert loads the file (the profile recalculates an xlsx on load, OOXMLRecalcMode 0), calls calculateAll, stores the copy with the filter Calc MS Excel 2007 XML, and quits; each run under timeout $LO_TIMEOUT_S s, a run that times out killed and its container removed by name; none run again (ruling S 7)"
  note "plan: then the open check of scripts/lo-check.sh on each output (ruling R 8), with the same image"
  SHOW="podman --version"
  run "$W/podman-version" podman --version
  SHOW="podman image inspect --format '{{.Id}}|{{.Digest}}' $LO_IMAGE_ID"
  run "$W/image" podman image inspect --format '{{.Id}}|{{.Digest}}' "$LO_IMAGE_ID"
  check "the image is the pinned one, by id and digest" same "$(cat "$W/image")" "$LO_IMAGE_ID|$LO_DIGEST"

  note "## LibreOffice on the controls, the outputs and the unedited inputs (rulings R 6, R 7, S 5 and S 7)"
  local fails=0 conv=0 base id stem
  local -a found
  for i in 1 2; do
    lo_copy "control-$i" "$SCR/controls" "control-$i.xlsx" "control-$i.xlsx"
    conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); finding "LibreOffice on control-$i did not write a clean copy"; }
  done
  for f in $(find "$SCR/out" -maxdepth 1 -type f -name '*.xlsx' | sort); do
    base=$(basename "$f"); stem=${base%.xlsx}
    lo_copy "$stem" "$SCR/out" "$base" "$base"
    conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); finding "LibreOffice on the output $stem did not write a clean copy (ruling S 7)"; }
  done
  for id in $(grep -E '^[0-9a-f]{12}	harness\.a\.runs	' "$HARNOUT" | cut -f1 | sort -u); do
    mapfile -t found < <(find "$CORPUS" -maxdepth 1 -type f -name "$id.*")
    if [ "${#found[@]}" != 1 ]; then
      bad "the input of $id is one corpus file"; continue
    fi
    lo_copy "$id-input" "$CORPUS" "$(basename "${found[0]}")" "$id-input.xlsx"
    conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); finding "LibreOffice on the unedited input of $id did not write a clean copy (ruling S 7)"; }
  done
  note "LibreOffice runs: $conv; not clean: $fails"
  lo_copy "control-3-out" "$SCR/controls" "control-3-out.xlsx" "control-3-out.xlsx"
  conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); note "LibreOffice on control 3's output did not write a clean copy (ruling U 6: it gates nothing)"; }
  note "LibreOffice runs with control 3's: $conv"
  check "LibreOffice ran 3 controls, each output and each input with a run ($((3 + outs + runs_a)))" same "$conv" "$((3 + outs + runs_a))"

  note "## the harness, second pass (rulings R 6, R 7, S 5 to S 7)"
  echo "\$ <target-root>/release/calc-survey --recalc-compare <run>/scratch (stdout to <run>/lo.txt, not printed here; stderr below)"
  "$TR/release/calc-survey" --recalc-compare "$SCR" >"$LOOUT" 2>"$W/lo.err"
  rc=$?
  cat "$W/lo.err"
  note "second pass exit status: $rc; lo.txt: $(wc -l <"$LOOUT" | tr -d ' ') lines; sha256 $(sha256sum <"$LOOUT" | cut -d' ' -f1)"
  check "the second pass printed nothing on stderr" same "$(wc -c <"$W/lo.err" | tr -d ' ')" 0
  check "every line of lo.txt is an allowed line (count of others 0; ruling S 8)" same "$(harness_bad "$LOOUT")" 0
  note "the controls:"
  grep '^control	' "$LOOUT" | sed 's/^/#   /'
  if same "$(grep -c -E '^control	[12]	(input_caches_999|copy_holds_6)	yes$' "$LOOUT")" 4 && same "$rc" 0; then
    ok "both controls: the input caches 999 at B1 and LibreOffice's copy holds 6 (ruling R 7)"
  else
    bad "both controls: the input caches 999 at B1 and LibreOffice's copy holds 6 (ruling R 7)"
    STOP=$((STOP + 1)); note "STOP: a control failed: the second proof counts for nothing (rulings R 7 and S 5)"
  fi
  note "the second pass's summary lines:"
  grep '^summary	' "$LOOUT" | sed 's/^/#   /'
  note "the second pass's totals that are not 0 (by run kind and by producer):"
  awk -F'\t' '$1 == "total" && $3 != 0' "$LOOUT" | sed 's/^/#   /'
  check "the second pass read every run of the manifest" same "$(summary "$LOOUT" runs)" "$lines"
  note "## the split of each new difference (ruling T 3 to T 7)"
  local k split_sum
  for k in a b; do
    split_sum=$(( $(total "$LOOUT" lo.$k.split.reads) + $(total "$LOOUT" lo.$k.split.own) + $(total "$LOOUT" lo.$k.split.unevaluated) + $(total "$LOOUT" lo.$k.split.copy_unloaded) ))
    note "run $k: differ.new $(total "$LOOUT" lo.$k.differ.new): reads $(total "$LOOUT" lo.$k.split.reads), own $(total "$LOOUT" lo.$k.split.own), unevaluated $(total "$LOOUT" lo.$k.split.unevaluated), copy not loaded $(total "$LOOUT" lo.$k.split.copy_unloaded); of own, no function $(total "$LOOUT" lo.$k.split.own.no_function)"
    check "run $k: every new difference is split once (reads + own + unevaluated + copy not loaded = differ.new; ruling T 6)" same "$split_sum" "$(total "$LOOUT" lo.$k.differ.new)"
  done
  note "ruling U 2: own is not reliable for a formula that subtracts (the copy's operands are rounded to 15 digits); no STOP on it"
  note "## under each new difference (ruling U 7; a cell counts under each key that holds)"
  for k in a b; do
    note "run $k: under.none $(total "$LOOUT" lo.$k.under.none), under.not_written_differ $(total "$LOOUT" lo.$k.under.not_written_differ), under.no_graph $(total "$LOOUT" lo.$k.under.no_graph); under a function: $(awk -F'\t' -v k="lo.$k.under.fn." '$1 == "total" && index($2, k) == 1 { printf "%s %s; ", substr($2, length(k) + 1), $3 }' "$LOOUT")"
  done
  note "## control 3 (rulings U 4 to U 6; a measurement that gates nothing; fictional, so its values are printed, ruling U 9)"
  note "$(grep -E '^control	3	' "$LOOUT")"
  awk -F'\t' '$1 == "total" && $2 ~ /^control3[.]/' "$LOOUT" | sed 's/^/#   /'
  local form
  for form in pmt number; do
    if [ "$(total "$LOOUT" control3.$form.differ)" = 0 ]; then
      ok "control 3's $form form: 0 cells differ (rulings V 6 and W 5)"
    else
      finding "control 3's $form form: $(total "$LOOUT" control3.$form.differ) cells differ (rulings V 6 and W 5)"
    fi
  done
  if [ -s "$SCR/control-3-values.tsv" ]; then
    note "control 3's values, each written cell and each cell near 0 (<run>/scratch/control-3-values.tsv, $(wc -l <"$SCR/control-3-values.tsv" | tr -d ' ') lines):"
    sed 's/^/#   /' "$SCR/control-3-values.tsv"
  else
    note "control 3's values: not written"
  fi
  while IFS=$'\t' read -r _ id kind chk n; do
    finding "the second pass: workbook $id, run $kind, check $chk ($n)"
  done < <(grep '^finding	' "$LOOUT")
  note "the second pass's findings: $(grep -c '^finding	' "$LOOUT")"

  note "## the open check on each output (ruling R 8)"
  # shellcheck disable=SC1091
  . "$REPO/scripts/lo-check.sh"
  LO_IMAGE=$LO_IMAGE_ID
  LO_TIMEOUT=$LO_TIMEOUT_S
  local okc=0 failc=0 errc=0 orc
  for f in $(find "$SCR/out" -maxdepth 1 -type f -name '*.xlsx' | sort); do
    base=$(basename "$f"); stem=${base%.xlsx}
    lo_check "$f" "$SCR/open/$stem" "$SCR/open/$stem.reason" "$f"
    orc=$?
    case "$orc" in
      0) okc=$((okc + 1)); note "open: $stem: ok" ;;
      1) failc=$((failc + 1)); note "open: $stem: fail: $(cat "$SCR/open/$stem.reason")"; finding "the output $stem failed the open check" ;;
      *) errc=$((errc + 1)); note "open: $stem: error: $(cat "$SCR/open/$stem.reason")"; finding "the open check of the output $stem did not run" ;;
    esac
  done
  note "the open check: ok $okc, fail $failc, error $errc"
  check "the open check ran on each output ($outs)" same "$((okc + failc + errc))" "$outs"
}

sizes() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f
  declare -gA SECT
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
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

  note "## the sizes of ruling M 13 again with the code commit, for information (ruling R 11; gates nothing)"
  mkdir -p "$CP/src"
  cp "$REPO/Cargo.lock" "$CP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$CP/rust-toolchain.toml"
  cat >"$CP/Cargo.toml" <<EOT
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
name = "eval"
path = "src/eval.rs"
required-features = ["calc"]

[[bin]]
name = "edit"
path = "src/edit.rs"

[[bin]]
name = "recalc"
path = "src/recalc.rs"
required-features = ["calc"]

EOT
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
  cat >"$CP/src/edit.rs" <<'EOF'
//! emend with refs, editing: a workbook made from emend's template, A1
//! set to the first number on the command line and B1 to the formula
//! A1*3, written and opened again, A1 then set to the second number with
//! emend's own call, written again; the output's length printed. The
//! recalc consumer is this one with the second edit made through
//! emend-calc's public call.
use std::io::Cursor;

use emend::cells::{CellRef, Value};
use emend::package::Package;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let mut args = std::env::args().skip(1);
    let first: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let second: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(4.0);
    let a1 = CellRef { row: 1, col: 1 };
    let b1 = CellRef { row: 1, col: 2 };
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, a1, Value::Number(first));
    package.set_cell(SHEET, b1, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    package.set_cell(SHEET, a1, Value::Number(second));
    let mut again = Vec::new();
    package.write_to(&mut again).expect("written again");
    println!("{}", again.len());
}
EOF
  cat >"$CP/src/recalc.rs" <<'EOF'
//! emend-calc's public call: the edit consumer's workbook, its second
//! edit made through recalc::recalculate with no date; the output's
//! length is not printed, but the cells written, of them unchanged, the
//! first value written, and whether the call set the flag.
use std::io::Cursor;

use emend::cells::{CellRef, Value};
use emend::package::Package;
use emend_calc::recalc::{Edit, Flag, To, recalculate};

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let mut args = std::env::args().skip(1);
    let first: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let second: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(4.0);
    let a1 = CellRef { row: 1, col: 1 };
    let b1 = CellRef { row: 1, col: 2 };
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, a1, Value::Number(first));
    package.set_cell(SHEET, b1, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    let edits = [Edit {
        sheet: "Sheet1".to_string(),
        cell: a1,
        to: To::Number(second),
    }];
    match recalculate(&mut package, &edits, None) {
        Ok(report) => {
            let mut again = Vec::new();
            package.write_to(&mut again).expect("written again");
            let value = report
                .written
                .first()
                .map(|(_, v)| format!("{v:?}"))
                .unwrap_or_default();
            let flag = if report.flag == Flag::Untouched { "untouched" } else { "set" };
            println!("{} {} {value} {flag}", report.written.len(), report.unchanged);
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(3);
        }
    }
}
EOF
  note "the consumers' manifest, as written into <run>/calc-size:"
  sed -e "s#$REPO#<repo>#g" "$CP/Cargo.toml" | sed 's/^/#     /'
  local s
  for s in lexer eval edit recalc; do note "src/$s.rs:"; sed 's/^/#     /' "$CP/src/$s.rs"; done
  for b in "lexer -" "eval calc" "edit -" "recalc calc"; do
    set -- $b; bin=$1; feat=$2
    if [ "$feat" = - ]; then
      SHOW="(cd <run>/calc-size && CARGO_TARGET_DIR=<size-root>/calc cargo build --offline --bin $bin --profile size --target $I686)"
      run "$W/build-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$CP" "$SR/calc" "$bin" "$I686"
    else
      SHOW="(cd <run>/calc-size && CARGO_TARGET_DIR=<size-root>/calc cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
      run "$W/build-$bin" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$CP" "$SR/calc" "$bin" "$I686" "$feat"
    fi
    check "the $bin consumer builds (exit 0, no warning)" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-$bin")" 0'
    SHOW="size -A <size-root>/calc/$I686/size/$bin"
    run "$W/size-$bin" size -A "$SR/calc/$I686/size/$bin"
    SECT[$bin]=$(total_of "$W/size-$bin")
    check "the $bin figure was read (digits) and the binary is stripped" sub 'digits "${SECT[$bin]:-x}" && same "$(unstripped_of "$W/size-$bin")" 0'
  done
  pairs() { awk '/^name = /{n=$3} /^version = /{print n, $3}' "$1" | sort; }
  SHOW="comm -23 <the consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs" comm -23 <(pairs "$CP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the consumers use is at the repository's locked version (the one other pair is calc-size)" same "$(cat "$W/lock-pairs")" '"calc-size" "0.0.0"'
  SHOW="<size-root>/calc/$I686/size/eval '1+2&\"x\"'"
  run "$W/eval-run" "$SR/calc/$I686/size/eval" '1+2&"x"'
  check "the i686 evaluator consumer runs: exit 0, the text's length 7 and the value 3x" same "$RC:$(tr '\n' ' ' <"$W/eval-run")" "0:7 3x "
  SHOW="<size-root>/calc/$I686/size/edit 2 4"
  run "$W/edit-run" "$SR/calc/$I686/size/edit" 2 4
  check "the i686 edit consumer runs: exit 0 and a length (digits)" sub 'same "$RC" 0 && digits "$(tr -d "\n" <"$W/edit-run")"'
  SHOW="<size-root>/calc/$I686/size/recalc 2 4"
  run "$W/recalc-run" "$SR/calc/$I686/size/recalc" 2 4
  check "the i686 recalc consumer runs the public call: exit 0; one cell written (B1), none unchanged, the value 12, the flag untouched" same "$RC:$(tr '\n' ' ' <"$W/recalc-run")" "0:1 0 Number(12.0) untouched "
  SHOW="<size-root>/calc/$I686/size/recalc 4 4"
  run "$W/recalc-run2" "$SR/calc/$I686/size/recalc" 4 4
  check "the i686 recalc consumer with A1 set to the value it held: B1 is written though its value, 12, is computed from what it cached as empty; exit 0, 1 0 Number(12.0) untouched" same "$RC:$(tr '\n' ' ' <"$W/recalc-run2")" "0:1 0 Number(12.0) untouched "

  note "## the feature cache's own cost over the core (ruling M 13)"
  mkdir -p "$KP/src"
  cp "$REPO/Cargo.lock" "$KP/Cargo.lock"
  cp "$REPO/rust-toolchain.toml" "$KP/rust-toolchain.toml"
  cat >"$KP/Cargo.toml" <<EOT
[package]
name = "cache-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
emend = { path = "$REPO/crates/emend" }

[features]
cache = ["emend/cache"]

[[bin]]
name = "core"
path = "src/core.rs"

[[bin]]
name = "cache"
path = "src/cache.rs"
required-features = ["cache"]

EOT
  sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml" >>"$KP/Cargo.toml"
  cat >"$KP/src/core.rs" <<'EOF'
//! The core alone: a workbook made from emend's template, A1 set to the
//! number on the command line and B1 to the formula A1*3, written and
//! opened again, B1 set to a value with emend's own call, written again;
//! the output's length printed. Built with and without the feature.
use std::io::Cursor;

use emend::cells::{CellRef, Value};
use emend::package::Package;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let n: f64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, CellRef { row: 1, col: 1 }, Value::Number(n));
    package.set_cell(SHEET, CellRef { row: 1, col: 2 }, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    package.set_cell(SHEET, CellRef { row: 1, col: 2 }, Value::Number(n * 3.0));
    let mut again = Vec::new();
    package.write_to(&mut again).expect("written again");
    println!("{}", again.len());
}
EOF
  cat >"$KP/src/cache.rs" <<'EOF'
//! The core with the feature's three calls: the core consumer's workbook,
//! opened again, B1's cached value set beside its formula, C1 given a new
//! formula with its value and, when a second argument is given, B1's
//! formula replaced by a value instead; the output's length printed.
use std::io::Cursor;

use emend::cache::Cached;
use emend::cells::{CellRef, Value};
use emend::package::Package;

const SHEET: &[u8] = b"xl/worksheets/sheet1.xml";

fn main() {
    let mut args = std::env::args().skip(1);
    let n: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2.0);
    let replace = args.next().is_some();
    let mut out = Vec::new();
    let mut package = Package::new().expect("the template");
    package.set_cell(SHEET, CellRef { row: 1, col: 1 }, Value::Number(n));
    package.set_cell(SHEET, CellRef { row: 1, col: 2 }, Value::Formula("A1*3".to_string()));
    package.write_to(&mut out).expect("written");
    let mut package = Package::open(Cursor::new(out)).expect("it opens");
    if replace {
        package.replace_formula(SHEET, CellRef { row: 1, col: 2 }, Value::Number(n * 3.0));
    } else {
        package.set_cached_value(SHEET, CellRef { row: 1, col: 2 }, Cached::Number(n * 3.0));
    }
    package.set_formula_with_value(
        SHEET,
        CellRef { row: 1, col: 3 },
        "B1+1".to_string(),
        Cached::Number(n * 3.0 + 1.0),
    );
    let mut again = Vec::new();
    package.write_to(&mut again).expect("written again");
    println!("{}", again.len());
}
EOF
  note "the consumers' manifest, as written into <run>/cache-size:"
  sed -e "s#$REPO#<repo>#g" "$KP/Cargo.toml" | sed 's/^/#     /'
  for s in core cache; do note "src/$s.rs:"; sed 's/^/#     /' "$KP/src/$s.rs"; done
  for b in "core core -" "core-on core cache" "cache cache cache"; do
    set -- $b; label=$1; bin=$2; feat=$3
    if [ "$feat" = - ]; then
      SHOW="(cd <run>/cache-size && CARGO_TARGET_DIR=<size-root>/cache-$label cargo build --offline --bin $bin --profile size --target $I686)"
      run "$W/build-k-$label" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --profile size --target "$4"' _ "$KP" "$SR/cache-$label" "$bin" "$I686"
    else
      SHOW="(cd <run>/cache-size && CARGO_TARGET_DIR=<size-root>/cache-$label cargo build --offline --bin $bin --features $feat --profile size --target $I686)"
      run "$W/build-k-$label" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo build --offline --bin "$3" --features "$5" --profile size --target "$4"' _ "$KP" "$SR/cache-$label" "$bin" "$I686" "$feat"
    fi
    check "the $label consumer builds (exit 0, no warning)" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$W/build-k-$label")" 0'
    SHOW="size -A <size-root>/cache-$label/$I686/size/$bin"
    run "$W/size-k-$label" size -A "$SR/cache-$label/$I686/size/$bin"
    SECT[k-$label]=$(total_of "$W/size-k-$label")
    check "the $label figure was read (digits) and the binary is stripped" sub 'digits "${SECT[k-$label]:-x}" && same "$(unstripped_of "$W/size-k-$label")" 0'
  done
  SHOW="comm -23 <the cache consumers' lock's name and version pairs> <the repository's>"
  run "$W/lock-pairs-k" comm -23 <(pairs "$KP/Cargo.lock") <(pairs "$REPO/Cargo.lock")
  check "every package the cache consumers use is at the repository's locked version (the one other pair is cache-size)" same "$(cat "$W/lock-pairs-k")" '"cache-size" "0.0.0"'
  local k
  for k in core core-on; do
    SHOW="<size-root>/cache-$k/$I686/size/core 2"
    run "$W/k-run-$k" "$SR/cache-$k/$I686/size/core" 2
  done
  check "the i686 core consumer gives the same output with the feature off and on: exit 0, the same length (digits)" sub 'digits "$(tr -d "\n" <"$W/k-run-core")" && same "$(cat "$W/k-run-core")" "$(cat "$W/k-run-core-on")"'
  SHOW="<size-root>/cache-cache/$I686/size/cache 2"
  run "$W/k-run-cache" "$SR/cache-cache/$I686/size/cache" 2
  check "the i686 cache consumer runs the cached value and the new formula: exit 0 and a length (digits)" sub 'same "$RC" 0 && digits "$(tr -d "\n" <"$W/k-run-cache")"'
  SHOW="<size-root>/cache-cache/$I686/size/cache 2 replace"
  run "$W/k-run-cache2" "$SR/cache-cache/$I686/size/cache" 2 replace
  check "the i686 cache consumer runs the formula replaced by a value and the new formula: exit 0 and a length (digits)" sub 'same "$RC" 0 && digits "$(tr -d "\n" <"$W/k-run-cache2")"'

  if digits "${SECT[lexer]:-x}" && digits "${SECT[eval]:-x}" && digits "${SECT[edit]:-x}" && digits "${SECT[recalc]:-x}"; then
    note "emend-calc over emend with refs, without the public call linked (information): eval consumer ${SECT[eval]} - lexer consumer ${SECT[lexer]} = $(( SECT[eval] - SECT[lexer] )); P4a's record: $EVAL_OVER_LEXER_WAS; difference $(( SECT[eval] - SECT[lexer] - EVAL_OVER_LEXER_WAS ))"
    note "emend-calc over emend with refs, with the public call linked (information): recalc consumer ${SECT[recalc]} - edit consumer ${SECT[edit]} = $(( SECT[recalc] - SECT[edit] )) (the call, the parser, the evaluator, the graph, and the code of emend's readers and of the feature cache it reaches); P4a's record: $RECALC_OVER_EDIT_WAS; difference $(( SECT[recalc] - SECT[edit] - RECALC_OVER_EDIT_WAS ))"
    note "the edit consumer over the lexer consumer (information, what emend's editing adds to a build of emend with refs): ${SECT[edit]} - ${SECT[lexer]} = $(( SECT[edit] - SECT[lexer] ))"
  else
    note "the sizes of emend-calc (information): not read"
  fi
  if digits "${SECT[k-core]:-x}" && digits "${SECT[k-core-on]:-x}" && digits "${SECT[k-cache]:-x}"; then
    note "the feature cache turned on, its calls not linked (information): core consumer with the feature ${SECT[k-core-on]} - without ${SECT[k-core]} = $(( SECT[k-core-on] - SECT[k-core] ))"
    note "the feature's three calls linked (information): cache consumer ${SECT[k-cache]} - core consumer with the feature ${SECT[k-core-on]} = $(( SECT[k-cache] - SECT[k-core-on] ))"
    note "the feature's own cost over the core (information): cache consumer ${SECT[k-cache]} - core consumer without the feature ${SECT[k-core]} = $(( SECT[k-cache] - SECT[k-core] ))"
  else
    note "the feature's cost (information): not read"
  fi
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    sub 'same "$(tools_missing git emend-no-such-tool-m11p5p4b)" emend-no-such-tool-m11p5p4b && not tools_missing emend-no-such-tool-m11p5p4b >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    sub 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

remove_targets() {
  note "## the run's build directories removed, last"
  local d n
  for d in "$TR" "$SR"; do
    case "$d" in "$TR") n='<target-root>' ;; *) n='<size-root>' ;; esac
    if [ -d "$d" ]; then
      SHOW="du -s -B1 $n"; run "$W/du" du -s -B1 "$d"
      SHOW="rm -r $n"; run "$W/rm" rm -r "${d:?}"
    fi
  done
  if [ -e "$TR" ] || [ -e "$SR" ]; then note "the run's build directories are removed: no"; else note "the run's build directories are removed: yes"; fi
}


header() {
  note "M11 part 5 P4b run log (specs/0065-calc-recalculation.md, \"The harness and the second proof\"; planning's rulings Q, R and S, with P 3; the phase's rulings are R and S, its code points P 3 and Q)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory for the repository at the code commit"
  note "root: <size-root> stands for <run>/size-target, the size builds' directories"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p5-p4b, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the directory that directly holds the corpus workbooks"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m11p5-p4b-run.sh $MODE $AT_ARG"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

record_shas() {
  note "## P4a's records of the outputs (ruling Q 8)"
  check "the survey's, --functions' and the proof's records are the ones recorded (sha256 ${REC_SURVEY_SHA:0:8}, ${REC_FUNCTIONS_SHA:0:8}, ${REC_PROOF_SHA:0:8})" same "$(sha256sum <"$REC_SURVEY" | cut -d' ' -f1) $(sha256sum <"$REC_FUNCTIONS" | cut -d' ' -f1) $(sha256sum <"$P2_PROOF" | cut -d' ' -f1)" "$REC_SURVEY_SHA $REC_FUNCTIONS_SHA $REC_PROOF_SHA"
}

main() {
  header
  env_check || { note "## summary"; note "stopped before building"; note "run log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "run log checks all as expected: no"; return 1; }
  gate
  tests
  record_shas
  proof
  outputs
  graph
  whole
  harness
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

scrub() { sed -u -e "s#$SR#<size-root>#g" -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
