#!/usr/bin/env bash
# Milestone 10 part 5 P2 (specs/0058-excel-check-and-release-0-2-0.md, "The
# set, the scripts and the stage (P2)", the brief's point 7, and planning's
# ruling C), the logged verification without Excel. Built on the helpers of
# P1's driver (records/logs/m10p5-p1/m10p5-p1-verify.sh). It pushes nothing
# and changes nothing in the repository: it reads <repo> and the corpus (for
# sha256 alone), writes under <run>, and writes the stage and its zip under
# the stage root it is given.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m10p5-p2-verify.sh gate <head> <corpus> <stage root>
#
# It covers point 7: the four commits on 41f61e4 and what each holds (the
# two doc commits by rule GN), each message, the opener's diff adding lines
# alone; the gate; the generator's tests by name; the comparison's test; two
# generations, every file of each by sha256, byte-identical; the manifest's
# three inputs built by substitution (ruling C 2); every output opened in
# LibreOffice headless; in every output the entries its edit does not touch
# byte-identical to the input's, and the entries it touches exactly those
# listed below; the stage holding exactly the listed files, each the
# generation's or the repository's by sha256, modes 700 and 600, and no
# file whose sha256 is a corpus workbook's; the zip, stored, read back, its
# bytes and sha256; the text scans of the scripts, the tool and this driver;
# what PowerShell the machine reaches, printed, the opener not run here; the
# privacy scan over 41f61e4..HEAD; the tree clean at the start and the end;
# no NUL warning in any output.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report, not a failure of the
# script. The roots <run>, <phase>, <repo>, <corpus>, <stage-root>,
# <target-root> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m10p5-p2-verify.sh gate <head> <corpus> <stage root>"
[ "$#" -eq 4 ] && [ "$1" = gate ] || { echo "$USAGE" >&2; exit 2; }
HEAD_ARG=$2
CORPUS=$(readlink -f "$3")
STAGE_ROOT=$(readlink -f "$4")
[ -d "$STAGE_ROOT" ] || { echo "the stage root is not a directory" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p5-p2
RUN=${RUN_DIR:?RUN_DIR names the run directory}
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TARGET="$RUN/target"
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE=41f61e4
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
readonly LO_IMAGE_PIN=localhost/emend-lo:25.2.3-2-deb13u6
readonly SUBJECTS=(
  "M10 part 5 P2: commit planning docs (0058 ruling B, P1 verification, P2 brief; ROADMAP)"
  "M10 part 5 P2: commit planning docs (0058 ruling C)"
  "M10 part 5 P2: the Excel set generator, tools/excel-set (points 2 to 4, ruling C)"
  "M10 part 5 P2: the opener's read and excel modes, the comparison and its test"
)
readonly WANT_COUNT=4
readonly FILES=(
  "ROADMAP.md specs/0058-excel-check-and-release-0-2-0.md "
  "specs/0058-excel-check-and-release-0-2-0.md "
  "Cargo.lock Cargo.toml tools/excel-set/Cargo.toml tools/excel-set/src/main.rs tools/excel-set/src/tests.rs "
  "scripts/excel-check-compare-test.py scripts/excel-check-compare.py scripts/excel-check-open.ps1 "
)
readonly GN1="ROADMAP.md 5bb9806ffe4d9c41e44b0b763c10000d6da3f5d382f5970a0a4aec9b6ca8f3ed|specs/0058-excel-check-and-release-0-2-0.md cd8c0a7924fb99be5d135c52f1279237c8a4874314b1ca0b47a3c9ed3123da15"
readonly GN2="specs/0058-excel-check-and-release-0-2-0.md b82c123ab0cf3dc27aba95f172607e1238c17f579efc95960c1a9107bd0f2e3c"
readonly GEN_TESTS="tests::each_substitution_changes_its_text_and_nothing_else tests::the_three_substituted_inputs_hold_their_substitution tests::two_generations_are_byte_identical tests::the_manifest_names_the_set tests::the_outputs_hold_their_edit"
# Each output's entries that differ from its input, as "<state>:<entry>"
# sorted and space-separated: what its edit requires and nothing else.
readonly TOUCHED=(
  "c01a-rename-quoted-new|changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c01b-rename-bare-new|changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c01c-rename-quoted-old|changed:xl/charts/chart1.xml changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c02-remove|changed:[Content_Types].xml changed:xl/_rels/workbook.xml.rels changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml dropped:xl/worksheets/sheet3.xml"
  "c03a-insert-rows|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c03b-delete-rows|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c03c-insert-columns|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c03d-delete-columns|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml"
  "c04-rules-first-cell-deleted|changed:xl/workbook.xml changed:xl/worksheets/sheet1.xml"
  "c05-08-calibri-11-fitted|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml changed:xl/worksheets/sheet3.xml changed:xl/worksheets/sheet4.xml"
  "c05-08-arial-10-fitted|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml changed:xl/worksheets/sheet3.xml changed:xl/worksheets/sheet4.xml"
  "c05-08-aptos-narrow-11-fitted|changed:xl/worksheets/sheet1.xml changed:xl/worksheets/sheet2.xml changed:xl/worksheets/sheet3.xml changed:xl/worksheets/sheet4.xml"
  "c09-history-unedited|"
)
# The stage's files, sorted, relative to the stage.
readonly STAGED="checklist.txt excel-check-open.ps1 files/input/c01-rename.xlsx files/input/c02-remove.xlsx files/input/c03-shift.xlsx files/input/c04-rules.xlsx files/input/c05-08-aptos-narrow-11.xlsx files/input/c05-08-arial-10.xlsx files/input/c05-08-calibri-11.xlsx files/input/c09-history.xlsx files/output/c01a-rename-quoted-new.xlsx files/output/c01b-rename-bare-new.xlsx files/output/c01c-rename-quoted-old.xlsx files/output/c02-remove.xlsx files/output/c03a-insert-rows.xlsx files/output/c03b-delete-rows.xlsx files/output/c03c-insert-columns.xlsx files/output/c03d-delete-columns.xlsx files/output/c04-rules-first-cell-deleted.xlsx files/output/c05-08-aptos-narrow-11-fitted.xlsx files/output/c05-08-arial-10-fitted.xlsx files/output/c05-08-calibri-11-fitted.xlsx files/output/c09-history-unedited.xlsx manifest.tsv "
readonly N_STAGED=24
EMDASH=$(printf '\342\200\224')
NULWARN="ignored null"
NULWARN="$NULWARN byte"
readonly NULWARN

FAILS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
same() { [ "$1" = "$2" ]; }
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
SHOW=""
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
bytes_of() { if [ -f "$1" ]; then wc -c <"$1" | tr -d ' '; else echo missing; fi; }
nonascii_bytes() {
  [ -s "$1" ] || { echo "empty or missing"; return; }
  tr -d '\t\n -~' <"$1" | wc -c | tr -d ' '
}
trailers_ok() {
  [ "$(grep -c '^Co-Authored-By:' "$1")" = 1 ] &&
    [ "$(grep -c '^Claude-Session:' "$1")" = 0 ] &&
    [ "$(sed -e '/^$/d' "$1" | tail -n 1)" = "$COAUTH" ]
}
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}
passed_names() { sed -n -E 's/^test (.*) \.\.\. ok$/\1/p' "$1" | sort; }
result_count() { sed -n -E 's/^test result: ok\. ([0-9]+) passed;.*/\1/p' "$1" | head -n 1; }
# touched <xlsx-diff output>: its entries other than identical, sorted.
touched() { awk -F '\t' '$1 == "entry" && $3 != "identical" { print $3 ":" $2 }' "$1" | sort | tr '\n' ' ' | sed 's/ $//'; }

header() {
  note "M10 part 5 P2, gate log (specs/0058-excel-check-and-release-0-2-0.md, P2 point 7, ruling C)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p5-p2"
  note "root: <target-root> stands for <run>/target"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory the maintainer names; read for sha256 alone"
  note "root: <stage-root> stands for the directory the stage and its zip are written in"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m10p5-p2-verify.sh gate $HEAD_ARG <corpus> <stage-root>"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version'
  SHOW="command -v pwsh powershell powershell.exe"
  run "$RUN/pwsh" bash -c 'command -v pwsh powershell powershell.exe; true'
  note "what PowerShell this machine reaches is printed above; there is no Excel to drive here, and this script runs neither PowerShell nor the opener (point 7)"
}

commits() {
  note "## HEAD and the commits on $BASE"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits" same "$(git rev-list --count "$BASE..$TOP")" "$WANT_COUNT"
  check "the range is a straight line" same "$(git rev-list --min-parents=2 "$BASE..$TOP" | wc -l | tr -d ' ')" 0
  mapfile -t LIST < <(git rev-list --reverse "$BASE..$TOP")
  local i c s
  for i in "${!SUBJECTS[@]}"; do
    c=${LIST[$i]:-none}
    s=$(git rev-parse --short=7 "$c" 2>/dev/null || echo none)
    check "commit $((i + 1)) ($s) has the subject: ${SUBJECTS[$i]}" same "$(git log -1 --format=%s "$c" 2>/dev/null)" "${SUBJECTS[$i]}"
    run "$RUN/files-$i" git diff --name-only "$c^" "$c"
    check "commit $((i + 1)) ($s) names exactly: ${FILES[$i]}" same "$(names "$RUN/files-$i")" "${FILES[$i]}"
    run "$RUN/msg-$i" git log -1 --format=%B "$c"
    check "commit $((i + 1)) ($s) message: no non-ASCII byte" same "$(nonascii_bytes "$RUN/msg-$i")" 0
    check "commit $((i + 1)) ($s) message: one Co-Authored-By line, last, no Claude-Session line" trailers_ok "$RUN/msg-$i"
  done
  local pair f h
  IFS='|' read -r -a pair <<<"$GN1"
  for f in "${pair[@]}"; do
    h=${f##* }; f=${f% *}
    check "commit 1 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[0]}" "$f"
    check "and that blob is the one planning named" same "$(git show "${LIST[0]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  done
  f=${GN2% *}; h=${GN2##* }
  check "commit 2 names $f with its blob's sha256 (rule GN)" gn_ok "${LIST[1]}" "$f"
  check "and that blob is the one planning named" same "$(git show "${LIST[1]}:$f" | sha256sum | cut -d' ' -f1)" "$h"
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[1]}" README.md
  SHOW="git diff --numstat $BASE HEAD -- scripts/excel-check-open.ps1"
  run "$RUN/opener-numstat" git diff --numstat "$BASE" "$TOP" -- scripts/excel-check-open.ps1
  check "the opener's change adds lines and removes none, so the open mode's lines stand (point 4)" eval '[ "$(cut -f2 "$RUN/opener-numstat")" = 0 ] && [ "$(cut -f1 "$RUN/opener-numstat")" -gt 0 ]'
  SHOW="diff <$BASE's opener> <HEAD's opener> | grep -E '^[0-9]'"
  run "$RUN/opener-hunks" bash -c 'diff <(git show "$1:scripts/excel-check-open.ps1") <(git show "$2:scripts/excel-check-open.ps1") | grep -E "^[0-9]"; true' _ "$BASE" "$TOP"
  check "and the diff is one block of 186 lines added after the old file's line 38, before its first statement" same "$(cat "$RUN/opener-hunks")" "38a39,224"
  check "the tool is not published (publish = false)" eval 'git show "$TOP:tools/excel-set/Cargo.toml" | grep -q -x "publish = false"'
  run "$RUN/lock-diff" git diff "$BASE" "$TOP" -- Cargo.lock
  check "Cargo.lock gains the tool's own entry alone, no crate (7 added lines, 0 removed)" same "$(grep -v '^+++ ' "$RUN/lock-diff" | grep -c '^+') $(grep -v '^--- ' "$RUN/lock-diff" | grep -c '^-') $(grep -c '^+name = "excel-set"$' "$RUN/lock-diff")" "7 0 1"
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TARGET" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
}

tests_run() {
  note "## the generator's tests and the comparison's test"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo test --locked -p excel-set"
  run "$RUN/test-gen" env CARGO_TARGET_DIR="$TARGET" cargo test --locked -p excel-set
  check "the generator's tests exit 0, 5 passed" same "$RC:$(result_count "$RUN/test-gen")" "0:5"
  local t
  for t in $GEN_TESTS; do
    check "$t passes" grep -q -x -F "$t" <(passed_names "$RUN/test-gen")
  done
  SHOW="python3 -I -B scripts/excel-check-compare-test.py"
  run "$RUN/test-compare" python3 -I -B scripts/excel-check-compare-test.py
  check "the comparison's test exits 0, PASS, 19 ok and no FAIL" same "$RC $(tail -n 1 "$RUN/test-compare") $(grep -c '^ok ' "$RUN/test-compare") $(grep -c '^FAIL ' "$RUN/test-compare")" "0 excel-check-compare-test: PASS 19 0"
}

gen_run() {
  note "## two generations"
  SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked --release -p excel-set -p xlsx-diff"
  run "$RUN/build-tools" env CARGO_TARGET_DIR="$TARGET" cargo build --locked --release -p excel-set -p xlsx-diff
  check "the tools build" same "$RC" 0
  GEN=$TARGET/release/excel-set
  XD=$TARGET/release/xlsx-diff
  local g
  for g in 1 2; do
    SHOW="<target-root>/release/excel-set <run>/gen-$g"
    run "$RUN/gen-$g.out" "$GEN" "$RUN/gen-$g"
    check "generation $g exits 0: inputs 8 (3 by substitution); cases 13; outputs 13; manifest items 353" same "$RC $(cat "$RUN/gen-$g.out")" "0 inputs 8 (3 by substitution); cases 13; outputs 13; manifest items 353"
    SHOW="(cd <run>/gen-$g && find . -type f | sort | xargs sha256sum)"
    run "$RUN/gen-$g.sha" bash -c 'cd "$1" && find . -type f | LC_ALL=C sort | xargs sha256sum' _ "$RUN/gen-$g"
  done
  check "the two generations hold the same 23 files, byte for byte by sha256 (point 3)" eval 'cmp -s "$RUN/gen-1.sha" "$RUN/gen-2.sha" && [ "$(wc -l <"$RUN/gen-1.sha")" = 23 ]'
  SET=$RUN/gen-1
  SHOW="cut -f2,5 <run>/gen-1/manifest.tsv | sort -u"
  run "$RUN/built" bash -c 'tail -n +2 "$1/manifest.tsv" | cut -f2,5 | LC_ALL=C sort -u' _ "$SET"
  check "the manifest marks exactly the three inputs of ruling C 1 as built by substitution (ruling C 2)" same "$(awk -F '\t' '$2 == "substitution" { print $1 }' "$RUN/built" | tr '\n' ' ')" "c05-08-aptos-narrow-11.xlsx c05-08-arial-10.xlsx c09-history.xlsx "
  check "and every other input as built by calls" same "$(awk -F '\t' '$2 == "calls"' "$RUN/built" | wc -l | tr -d ' ')" 5
  SHOW="cut -f1 <run>/gen-1/manifest.tsv | uniq -c"
  run "$RUN/cases" bash -c 'tail -n +2 "$1/manifest.tsv" | cut -f1 | uniq -c' _ "$SET"
  SHOW="cut -f7 <run>/gen-1/manifest.tsv | sort | uniq -c"
  run "$RUN/kinds" bash -c 'tail -n +2 "$1/manifest.tsv" | cut -f7 | LC_ALL=C sort | uniq -c' _ "$SET"
  run "$RUN/checklist-lines" grep -c ': $' "$SET/checklist.txt"
  check "the checklist holds 24 lines to fill (point 8)" same "$(cat "$RUN/checklist-lines")" 24
}

entries_run() {
  note "## every output against its input, entry by entry (tools/xlsx-diff)"
  local line case out want input got
  for line in "${TOUCHED[@]}"; do
    out=${line%%|*}; want=${line#*|}
    input=$(awk -F '\t' -v o="$out.xlsx" '$3 == o { print $2; exit }' "$SET/manifest.tsv")
    SHOW="<target-root>/release/xlsx-diff <run>/gen-1/files/input/$input <run>/gen-1/files/output/$out.xlsx"
    run "$RUN/diff-$out" "$XD" "$SET/files/input/$input" "$SET/files/output/$out.xlsx"
    got=$(touched "$RUN/diff-$out")
    if same "$got" "$want"; then
      ok "$out: the entries its edit touches are exactly [${want}], every other entry identical"
    else
      finding "$out: the entries that differ are [$got], not [$want]"
    fi
    check "$out: no flagged entry, no added entry, order preserved" eval '[ "$(awk -F "\t" "\$1 == \"archive\" && \$2 == \"flagged\" { print \$3 }" "$RUN/diff-$out")" = 0 ] && [ "$(awk -F "\t" "\$1 == \"archive\" && \$2 == \"added\" { print \$3 }" "$RUN/diff-$out")" = 0 ] && grep -q -x -F "archive	order_preserved	yes" "$RUN/diff-$out"'
  done
  printf 'entry\txl/a.xml\tchanged\nentry\txl/b.xml\tidentical\nentry\txl/c.xml\tdropped\n' >"$RUN/ctl-touched"
  accept "the reading lists a planted changed and dropped entry and not an identical one" same "$(touched "$RUN/ctl-touched")" "changed:xl/a.xml dropped:xl/c.xml"
}

lo_run() {
  note "## every output opened by LibreOffice (scripts/lo-check.sh, lo_check)"
  note "image: $LO_IMAGE_PIN, present locally; no pull, no install, no elevation"
  SHOW="podman image exists $LO_IMAGE_PIN"
  run "$RUN/lo-image" podman image exists "$LO_IMAGE_PIN"
  check "the pinned image is present" same "$RC" 0
  SHOW="for each <run>/gen-1/files/output/<name>.xlsx: lo_check <it> <run>/lo-open/<name> <run>/lo-open/<name>.reason <it> (LO_IMAGE $LO_IMAGE_PIN, LO_TIMEOUT 600); counted"
  run "$RUN/lo-open.out" bash -c '
    . scripts/lo-check.sh
    LO_IMAGE=$1 LO_TIMEOUT=600
    mkdir -p "$3" || exit 2
    n=0 ok=0 fail=0 err=0
    for f in "$2"/*.xlsx; do
      [ -e "$f" ] || continue
      b=${f##*/}; b=${b%.xlsx}
      lo_check "$f" "$3/$b" "$3/$b.reason" "$f"
      rc=$?; n=$((n + 1))
      case $rc in 0) ok=$((ok + 1));; 1) fail=$((fail + 1)); echo "fail $b";; *) err=$((err + 1)); echo "error $b";; esac
    done
    echo "opened $n ok $ok fail $fail error $err"' _ "$LO_IMAGE_PIN" "$SET/files/output" "$RUN/lo-open"
  if same "$(tail -n 1 "$RUN/lo-open.out")" "opened 13 ok 13 fail 0 error 0"; then
    ok "every output opened without error (13 ok, no fail, no error)"
  else
    finding "LibreOffice did not open every output: $(tail -n 1 "$RUN/lo-open.out")"
  fi
  local fake=$RUN/ctl-lo
  mkdir -p "$fake"
  printf 'not a workbook\n' >"$fake/bad.xlsx"
  SHOW="lo_check <run>/ctl-lo/bad.xlsx (a planted file that is not a workbook)"
  run "$RUN/ctl-lo-open" bash -c '. scripts/lo-check.sh; LO_IMAGE=$1 LO_TIMEOUT=600; lo_check "$2/bad.xlsx" "$2/w" "$2/w.reason" "$2/bad.xlsx"; echo "lo_check $?"' _ "$LO_IMAGE_PIN" "$fake"
  accept "the open check does not pass a planted file that is not a workbook (status other than 0)" grep -q -E '^lo_check [12]$' "$RUN/ctl-lo-open"
}

stage_run() {
  note "## the stage and its zip"
  local date
  date=$(date -u +%Y-%m-%d)
  STAGE=$STAGE_ROOT/excel-check-m10-$date
  ZIP=$STAGE.zip
  note "the stage: <stage-root>/excel-check-m10-$date, the zip beside it"
  if [ -e "$STAGE" ] || [ -e "$ZIP" ]; then
    bad "the stage and the zip are not there before this run"
    return
  fi
  ok "the stage and the zip are not there before this run"
  SHOW="mkdir -m 700 <stage>; (umask 077; cp -r <run>/gen-1/. <stage>/; git show HEAD:scripts/excel-check-open.ps1 > <stage>/excel-check-open.ps1)"
  run "$RUN/stage" bash -c 'set -e; mkdir -m 700 "$1"; umask 077; cp -r "$2/." "$1/"; git show "$3:scripts/excel-check-open.ps1" > "$1/excel-check-open.ps1"' _ "$STAGE" "$SET" "$TOP"
  check "the stage was written" same "$RC" 0
  run "$RUN/stage-files" bash -c 'cd "$1" && find . -type f | sed "s#^\./##" | LC_ALL=C sort' _ "$STAGE"
  check "the stage holds exactly the $N_STAGED listed files (point 7)" same "$(names "$RUN/stage-files")" "$STAGED"
  check "every staged file is mode 600 and every staged directory 700" eval '[ "$(find "$STAGE" -type f ! -perm 600 | wc -l)" = 0 ] && [ "$(find "$STAGE" -type d ! -perm 700 | wc -l)" = 0 ]'
  SHOW="(cd <stage> && find . -type f ! -name excel-check-open.ps1 | sort | xargs sha256sum)"
  run "$RUN/stage.sha" bash -c 'cd "$1" && find . -type f ! -name excel-check-open.ps1 | LC_ALL=C sort | xargs sha256sum' _ "$STAGE"
  check "every staged file of the set is generation 1's, byte for byte" cmp -s "$RUN/stage.sha" "$RUN/gen-1.sha"
  check "the staged opener is the repository's at HEAD" same "$(sha256sum <"$STAGE/excel-check-open.ps1" | cut -d' ' -f1)" "$(git show "$TOP:scripts/excel-check-open.ps1" | sha256sum | cut -d' ' -f1)"
  SHOW="find <corpus> -maxdepth 1 -type f -exec sha256sum {} + | cut -c1-64 | sort > <run>/corpus.sha (sha256 alone)"
  run "$RUN/corpus-sha.rc" bash -c 'find "$1" -maxdepth 1 -type f -exec sha256sum {} + | cut -c1-64 | LC_ALL=C sort > "$2/corpus.sha"; wc -l < "$2/corpus.sha"' _ "$CORPUS" "$RUN"
  check "the corpus's 39 workbooks were hashed" same "$(tr -d ' ' <"$RUN/corpus-sha.rc")" 39
  cut -c1-64 "$RUN/stage.sha" | LC_ALL=C sort >"$RUN/stage-hashes"
  check "no staged file has the sha256 of a corpus workbook (no corpus workbook in the stage)" same "$(comm -12 "$RUN/stage-hashes" "$RUN/corpus.sha" | wc -l | tr -d ' ')" 0
  accept "the same comparison finds a planted shared hash" same "$(comm -12 <(head -n 1 "$RUN/corpus.sha") "$RUN/corpus.sha" | wc -l | tr -d ' ')" 1
  SHOW="python3 zipfile, stored (ZIP_STORED), every staged file under the folder name excel-check-m10-$date/, written to <stage>.zip (umask 077)"
  run "$RUN/zip" bash -c 'umask 077; python3 -I -B - "$1" "$2" <<'"'"'PY'"'"'
import os, sys, zipfile
stage, out = sys.argv[1], sys.argv[2]
top = os.path.basename(stage)
with zipfile.ZipFile(out, "x", zipfile.ZIP_STORED) as z:
    for folder, dirs, files in os.walk(stage):
        dirs.sort()
        for name in sorted(files):
            path = os.path.join(folder, name)
            z.write(path, top + "/" + os.path.relpath(path, stage))
PY' _ "$STAGE" "$ZIP"
  check "the zip was written" same "$RC" 0
  SHOW="python3 -I -B -c '<read the zip back: entries, entries whose bytes are the staged file, stored, testzip>' <stage> <stage>.zip"
  run "$RUN/zipcheck" python3 -I -B -c '
import hashlib, os, sys, zipfile
stage, out = sys.argv[1], sys.argv[2]
top = os.path.basename(stage)
z = zipfile.ZipFile(out)
infos = z.infolist()
same = sum(1 for i in infos if i.filename.startswith(top + "/") and os.path.isfile(os.path.join(stage, i.filename[len(top) + 1:]))
           and hashlib.sha256(z.read(i.filename)).digest() == hashlib.sha256(open(os.path.join(stage, i.filename[len(top) + 1:]), "rb").read()).digest())
stored = sum(1 for i in infos if i.compress_type == zipfile.ZIP_STORED)
print("entries %d; entries whose bytes are the staged file%ss: %d; stored: %d; testzip: %s" % (len(infos), chr(39), same, stored, z.testzip() or "ok"))
' "$STAGE" "$ZIP"
  check "the zip holds every staged file once, byte for byte, every entry stored, and tests clean" same "$(cat "$RUN/zipcheck")" "entries $N_STAGED; entries whose bytes are the staged file's: $N_STAGED; stored: $N_STAGED; testzip: ok"
  check "the zip is mode 600" same "$(stat -c %a "$ZIP")" 600
  note "the zip (never committed): <stage-root>/excel-check-m10-$date.zip, $(stat -c %s "$ZIP") bytes, sha256 $(sha256sum <"$ZIP" | cut -d' ' -f1)"
}

scans() {
  note "## the text scans, the privacy scan over $BASE..HEAD, the tree at the end"
  local f
  for f in scripts/excel-check-open.ps1 scripts/excel-check-compare.py scripts/excel-check-compare-test.py tools/excel-set/src/main.rs tools/excel-set/src/tests.rs tools/excel-set/Cargo.toml; do
    git show "$TOP:$f" >"$RUN/scan-file"
    check "$f: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$RUN/scan-file")" = 0 ] && ! grep -q -F "$EMDASH" "$RUN/scan-file" && ! grep -q -F "/home/" "$RUN/scan-file" && ! grep -q -E "$EMAIL_RE" "$RUN/scan-file"'
  done
  for f in "$STAGE/manifest.tsv" "$STAGE/checklist.txt"; do
    check "the stage's ${f##*/}: no non-ASCII byte, no U+2014, no home path, no address" eval '[ "$(nonascii_bytes "$f")" = 0 ] && ! grep -q -F "$EMDASH" "$f" && ! grep -q -F "/home/" "$f" && ! grep -q -E "$EMAIL_RE" "$f"'
  done
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p5-p2-verify.sh"
  run "$RUN/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "this script's text holds no address (grep exit 1, no line)" same "$RC:$(bytes_of "$RUN/email-self")" "1:0"
  check "this script's text: no non-ASCII byte, no U+2014" eval '[ "$(nonascii_bytes "$SELF")" = 0 ] && ! grep -q -F "$EMDASH" "$SELF"'
  printf 'x control%sexample.invalid y\n' "$AT" >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
  SHOW="scripts/privacy.sh --range $BASE..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE..$TOP"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$RUN/privacy")" "0:PASS privacy"
  check "it scanned 4 commits with 0 findings" grep -q -E '^privacy: 4 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$RUN/privacy"
  SHOW="git grep -c -F <U+2014> HEAD"
  run "$RUN/emdash" git grep -c -F "$EMDASH" "$TOP"
  check "the tree at HEAD holds no U+2014 (exit 1, no output)" same "$RC:$(bytes_of "$RUN/emdash")" "1:0"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status-end")" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$TOP"
  SHOW="grep -r -l -F '<the NUL warning>' <run> --exclude-dir=target --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo-open"
  run "$PHASE/null-scan-$(basename "$RUN")" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=target --exclude-dir=gen-1 --exclude-dir=gen-2 --exclude-dir=lo-open
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$(basename "$RUN")")" "1:0"
}

main() {
  header
  commits || return 1
  gate_run
  tests_run
  gen_run
  entries_run
  lo_run
  stage_run
  scans
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "gate log checks all as expected: yes"; else note "gate log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TARGET#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$STAGE_ROOT#<stage-root>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/gate.log"
exit "${PIPESTATUS[0]}"
