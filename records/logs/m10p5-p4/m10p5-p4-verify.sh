#!/usr/bin/env bash
# Milestone 10 part 5 P4 (specs/0058-excel-check-and-release-0-2-0.md, "The
# release texts and the manifest (P4)" and "P4: the brief's points"), on the
# lines of specs/0053 P1's driver (records/logs/m9p3-p1) with ruling E 3 of
# specs/0058: the free space before building, the run's target under its own
# run directory and removed last.
#
# Usage: RUN_DIR=<dir> bash m10p5-p4-verify.sh gate <release commit>
#
# Writes RUN_DIR/gate.log (RUN_DIR must not exist). <release commit> is the
# texts commit; its parent is the code commit (the version lines), whose
# parent is the doc commit, whose parent is 7dc860c. It builds into
# RUN_DIR/target and removes it after the summary.
#
# It covers: the commits and their files; the gate (scripts/check.sh) and
# scripts/msrv.sh at the release commit; the docs built with every feature
# and with none; the six size probes, the budget and the refs and autofit
# costs at the 0.2.0 manifest; the texts against those figures, the changed
# source lines doc comments alone, and every record the texts cite present;
# the packaging dry run (specs/0053 P1, specs/0049 ruling L, specs/0053
# ruling B) with the listed files against the tree; no token variable set;
# no U+2014; the privacy scan.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>,
# <run>, <phase>, <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash m10p5-p4-verify.sh gate <release commit>"
MODE=${1:-}
REL_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != gate ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 size find xargs tar comm cp df du rm"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p5-p4
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly W=$RUN/gate
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE=7dc860c8a4dc71f7c4e0c688b68ddc6a17470df6
readonly I686=i686-unknown-linux-musl
readonly CEILING=458752
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
# The figures the texts cite, measured at a89ad81 before the texts were
# written (the report to planning); the run measures them again here.
readonly WANT_PROBE=989576
readonly WANT_BUDGET=456360
readonly WANT_UNDER=2392
readonly WANT_REFS=58332
readonly WANT_AUTOFIT=104040
readonly WANT_READAUTOFIT=54000
readonly GATE_LOG_CITE='`records/logs/m10p5-p4/gate.log`'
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
digits() { [[ "$1" =~ ^[0-9]+$ ]]; }
# run <file> <command...>: print "$ <command>" (or SHOW), run it with stdout
# and stderr into <file>, print the file; sets RC.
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
NULWARN="ignored null"
NULWARN="$NULWARN byte"
readonly NULWARN
fixture() {
  local f=$1; shift
  # shellcheck disable=SC2059
  printf "$@" >"$f"
  # shellcheck disable=SC2059
  check "the fixture $(basename "$f") was written as meant" cmp -s "$f" <(printf "$@")
}
# names <file>: the file's lines sorted, each followed by one space; a
# missing file prints "missing".
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
msrv_summary() {
  grep -E '^msrv: cargo \+' "$1" | sed -E 's/.*: exit ([0-9]+)(, tests run ([0-9]+))?$/\1 \3/' | tr '\n' '|'
}
# codelines <diff>: the changed lines, file headers set aside, that are not
# doc comments (/// or //! after the +/- and any indentation).
codelines() { grep -E '^[-+]' "$1" | grep -v -E '^(\+\+\+|---) ' | grep -c -v -E '^[-+][[:space:]]*//[/!]'; }
# cited <file>: every `records/...` path the file names between backticks,
# sorted, once each.
cited() { grep -o -E '`records/[^`]+`' "$1" | tr -d '`' | sort -u; }

header() {
  note "M10 part 5 P4 gate log (specs/0058-excel-check-and-release-0-2-0.md, P4)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory (ruling E 3)"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p5-p4, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m10p5-p4-verify.sh $MODE $REL_ARG"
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
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building (ruling E 3)"; return 1; fi
  ok "at least 40 GiB free before building (ruling E 3)"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  local v
  for v in CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_CRATES_IO_TOKEN; do
    if [ -n "${!v+set}" ]; then note "$v: present"; bad "$v is absent"; else note "$v: absent"; ok "$v is absent"; fi
  done
  run "$W/rustup" rustup --version
  run "$W/pinv" rustc +1.98.1 --version
  run "$W/msrvv" rustc +1.89 --version
}

# commits: sets REL, CODE, DOC1.
commits() {
  note "## the commits"
  REL=$(git rev-parse --verify "$REL_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  CODE=$(git rev-parse --verify "$REL^1")
  DOC1=$(git rev-parse --verify "$CODE^1")
  run "$W/log" git log -4 --format='%H %P %s' "$REL"
  check "the release commit's subject" same "$(git log -1 --format=%s "$REL")" "M10 part 5 P4: the README, the CHANGELOG and the crate's documents carry 0.2.0's texts"
  check "its parent is the code commit" same "$(git log -1 --format=%s "$CODE")" "M10 part 5 P4: the crate's version is 0.2.0"
  check "then the doc commit" same "$(git log -1 --format=%s "$DOC1")" "M10 part 5 P4: commit planning docs (0058 P3 verification, P4 brief; ROADMAP)"
  check "whose parent is 7dc860c" same "$(git rev-parse "$DOC1^1")" "$BASE"
  check "each of the three has one parent" same "$(for c in "$REL" "$CODE" "$DOC1"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 "
  check "the release commit is HEAD" same "$REL" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  SHOW="git log -3 --format='%h %s%n%n%b' $REL (the messages)"
  run "$W/messages" git log -3 --format='%h %s%n%n%b' "$REL"
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$REL" "$CODE" "$DOC1"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'

  note "## the commits' files"
  run "$W/doc-names" git diff --name-only "$BASE" "$DOC1"
  check "the doc commit names ROADMAP.md and specs/0058 alone" same "$(names "$W/doc-names")" "ROADMAP.md specs/0058-excel-check-and-release-0-2-0.md "
  run "$W/code-names" git diff --name-only "$DOC1" "$CODE"
  check "the code commit names Cargo.lock and crates/emend/Cargo.toml alone" same "$(names "$W/code-names")" "Cargo.lock crates/emend/Cargo.toml "
  run "$W/code-diff" git diff -U0 "$DOC1" "$CODE"
  check "its two changed lines in each file are the version lines, 0.1.2 to 0.2.0" same "$(grep -E '^[-+][^-+]' "$W/code-diff" | tr '\n' '|')" '-version = "0.1.2"|+version = "0.2.0"|-version = "0.1.2"|+version = "0.2.0"|'
  run "$W/rel-names" git diff --name-only "$CODE" "$REL"
  check "the release commit names CHANGELOG.md, README.md and three crate sources alone" same "$(names "$W/rel-names")" "CHANGELOG.md README.md crates/emend/src/autofit.rs crates/emend/src/lib.rs crates/emend/src/package.rs "
  SHOW="git diff -U0 $CODE $REL -- crates/emend/src"
  run "$W/src-diff" git diff -U0 "$CODE" "$REL" -- crates/emend/src
  check "the source diff was read (not empty)" eval '[ -s "$W/src-diff" ]'
  note "changed source lines in all: $(grep -E '^[-+]' "$W/src-diff" | grep -c -v -E '^(\+\+\+|---) ')"
  check "every changed source line is a doc comment (count of others 0)" same "$(codelines "$W/src-diff")" 0
  fixture "$RUN/ctl-src" '+++ b/x.rs\n+    /// a doc line\n+//! a module doc line\n+    let x = 1;\n'
  accept "the same count over a planted diff with one code line reads exactly 1" same "$(codelines "$RUN/ctl-src")" 1
  fixture "$RUN/ctl-names" 'README.md\nCHANGELOG.md\nsrc/lib.rs\n'
  accept "the names reading of a planted list gives exactly the three sorted" same "$(names "$RUN/ctl-names")" "CHANGELOG.md README.md src/lib.rs "
  accept "the names reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing
}

gate_steps() {
  note "## the gate at the release commit, both targets"
  SHOW="CARGO_TARGET_DIR=<target-root>/main scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR/main" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps, host and i686 among them" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  fixture "$RUN/ctl-gate" 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n'
  accept "the same count over a planted output that stopped at clippy is exactly 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3

  note "## scripts/msrv.sh, once"
  SHOW="CARGO_TARGET_DIR=<target-root>/msrv scripts/msrv.sh"
  run "$W/msrv" env CARGO_TARGET_DIR="$TR/msrv" scripts/msrv.sh
  check "scripts/msrv.sh exits 0" same "$RC" 0
  check "its last line is PASS msrv 1.89 (the MSRV did not move)" same "$(tail -n 1 "$W/msrv")" "PASS msrv 1.89"
  note "its commands' exits and test counts: $(msrv_summary "$W/msrv")"
  check "eight commands, each exit 0" eval '[ "$(grep -c -E "^msrv: cargo \+" "$W/msrv")" = 8 ] && [ "$(grep -E "^msrv: cargo \+" "$W/msrv" | grep -c -v -E ": exit 0(,|$)")" = 0 ]'
  fixture "$RUN/ctl-msrv" 'msrv: cargo +1.89 test --locked -p emend: exit 0, tests run 545\nmsrv: cargo +1.89 build --locked -p emend: exit 101\n'
  accept "the summary of a planted output reads exactly '0 545|101 |'" same "$(msrv_summary "$RUN/ctl-msrv")" '0 545|101 |'

  note "## the docs, with every feature and with none (P4 point 5)"
  SHOW="CARGO_TARGET_DIR=<target-root>/main RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps --all-features"
  run "$W/doc-all" env CARGO_TARGET_DIR="$TR/main" RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps --all-features
  check "the docs build with every feature (exit 0)" same "$RC" 0
  SHOW="CARGO_TARGET_DIR=<target-root>/main RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps"
  run "$W/doc-none" env CARGO_TARGET_DIR="$TR/main" RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps
  check "the docs build with no feature (exit 0)" same "$RC" 0
}

sizes() {
  note "## the size probes at the 0.2.0 manifest (P4 point 2)"
  run "$W/ver" git show "$REL:crates/emend/Cargo.toml"
  check "the release commit's manifest names version 0.2.0" same "$(grep -c -x 'version = "0.2.0"' "$W/ver")" 1
  build_size() {
    SHOW="CARGO_TARGET_DIR=<target-root>/main cargo build --locked -p size-probe --bin $2 --features $3 --profile size --target $I686"
    run "$W/build-size-$1" env CARGO_TARGET_DIR="$TR/main" cargo build --locked -p size-probe --bin "$2" --features "$3" --profile size --target "$I686"
    check "the $1 probe builds" same "$RC" 0
    SHOW="size -A <target-root>/main/$I686/size/$2"
    run "$W/size-$1" size -A "$TR/main/$I686/size/$2"
    check "size -A of the $1 build exits 0" same "$RC" 0
  }
  build_size format probe-emend-format-write-xml emend,xml
  build_size rowcol probe-emend-rowcol-write-xml rowcol
  build_size rowcolrefs probe-emend-rowcol-write-xml rowcol,refs
  build_size read probe-emend-read-write-xml read
  build_size autofit probe-emend-autofit-write-xml autofit
  build_size readautofit probe-emend-readautofit-write-xml autofit
  total() { awk '$1 == "Total" { print $2 }' "$W/size-$1"; }
  text() { awk '$1 == ".text" { print $2 }' "$W/size-$1"; }
  local fs rc rr rs as ras zx k
  fs=$(total format); rc=$(total rowcol); rr=$(total rowcolrefs); rs=$(total read); as=$(total autofit); ras=$(total readautofit)
  run "$W/zxline" bash -c 'git show "$1:records/size-m8p2-2026-11-10-8065795.md" | grep -F "| \`probe-zip-xml\` | "' _ "$REL"
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$W/zxline")
  fixture "$RUN/ctl-size" 'x  :\nsection   size   addr\n.text   10   0\nTotal   12345\n'
  accept "the reader takes exactly 12345 from a planted size output" same "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size")" 12345
  check "every total was read (digits)" eval 'digits "$fs" && digits "$rc" && digits "$rr" && digits "$rs" && digits "$as" && digits "$ras" && digits "$zx"'
  digits "$fs" && digits "$rc" && digits "$rr" && digits "$rs" && digits "$as" && digits "$ras" && digits "$zx" || return 0
  for k in format rowcol rowcolrefs read autofit readautofit; do
    note "probe $k: $(total "$k") section bytes, .text $(text "$k")"
  done
  note "the format probe's sections: $fs"
  note "the budget: $fs - $zx = $((fs - zx)), $((CEILING - (fs - zx))) under the ceiling $CEILING"
  note "refs cost: rowcol,refs $rr - rowcol $rc = $((rr - rc))"
  note "autofit cost over the core: $as - $fs = $((as - fs))"
  note "autofit cost over read: $ras - $rs = $((ras - rs))"
  check "the format probe is $WANT_PROBE" same "$fs" "$WANT_PROBE"
  check "the budget is $WANT_BUDGET, $WANT_UNDER under the ceiling" same "$((fs - zx)) $((CEILING - (fs - zx)))" "$WANT_BUDGET $WANT_UNDER"
  check "the refs cost is $WANT_REFS" same "$((rr - rc))" "$WANT_REFS"
  check "the autofit costs are $WANT_AUTOFIT over the core and $WANT_READAUTOFIT over read" same "$((as - fs)) $((ras - rs))" "$WANT_AUTOFIT $WANT_READAUTOFIT"
}

texts() {
  note "## the texts: CHANGELOG.md (P4 point 4)"
  local day
  day=$(TZ=UTC git log -1 --format=%cd --date=format-local:%Y-%m-%d "$REL")
  note "the release commit's committer date in UTC: $day"
  git show "$REL:CHANGELOG.md" >"$W/changelog"
  run "$W/cl-head" head -n 3 "$W/changelog"
  check "the first entry is '## 0.2.0 ($day)'" same "$(sed -n 3p "$W/changelog")" "## 0.2.0 ($day)"
  sed -n '/^## 0\.1\.2 /,$p' "$W/changelog" >"$W/cl-rest-rel"
  git show "$BASE:CHANGELOG.md" | sed -n '/^## 0\.1\.2 /,$p' >"$W/cl-rest-base"
  SHOW="cmp <run>/gate/cl-rest-rel <run>/gate/cl-rest-base"
  run "$W/cl-cmp" cmp "$W/cl-rest-rel" "$W/cl-rest-base"
  check "the 0.1.2 entry and all below it are 7dc860c's, byte for byte, and not empty" eval '[ "$RC" = 0 ] && [ -s "$W/cl-rest-rel" ]'
  sed -n '/^## 0\.2\.0 /,/^## 0\.1\.2 /p' "$W/changelog" >"$W/cl-entry"
  run "$W/cl-entry-cat" cat "$W/cl-entry"
  check "the 0.2.0 entry holds Added, Changed and Measured" same "$(grep -E '^### ' "$W/cl-entry" | tr '\n' '|')" "### Added|### Changed|### Measured|"
  local flat
  flat=$(tr '\n' ' ' <"$W/cl-entry" | sed 's/  */ /g')
  check "the Measured figures are this run's, cited to this phase's gate log" eval 'printf "%s" "$flat" | grep -q -F "is $WANT_BUDGET section bytes, $WANT_UNDER under the ceiling of $CEILING, 96 more than at the 0.1.2 manifest. The feature \`refs\` costs $WANT_REFS over a build that has \`rowcol\`, and \`autofit\` $WANT_AUTOFIT over the core probe and $WANT_READAUTOFIT over a build that has \`read\` ($GATE_LOG_CITE)."'
  check "the entry names the four specs of the features and the Excel record" eval 'for w in specs/0054-reference-lexer.md specs/0055-reference-repair-rows-columns.md specs/0056-reference-repair-sheets.md specs/0057-autofit.md records/excel-check-m10-2026-12-11.md records/logs/m10p5-p1/README.md; do grep -q -F "$w" "$W/cl-entry" || exit 1; done'

  note "## the texts: README.md (P4 point 3)"
  git show "$REL:README.md" >"$W/readme"
  run "$W/rd-figures" grep -n -E '456[0-9]{3}|2392|2488|58332|104040|54000|103276|53220' "$W/readme"
  check "README names $WANT_BUDGET twice, each beside this phase's gate log" same "$(tr '\n' ' ' <"$W/readme" | grep -o -E '456[0-9]{3} section bytes[^(]*\(`records/logs/m10p5-p4/gate\.log`\)' | grep -c "^$WANT_BUDGET ")" 2
  check "README's size sentence: $WANT_BUDGET, $WANT_UNDER under the ceiling at the 0.2.0 manifest, and 0.1.2's 456264 beside m9p3-p1's gate log" \
    grep -q -F "is $WANT_BUDGET section bytes, $WANT_UNDER under the ceiling of $CEILING, at the 0.2.0 manifest ($GATE_LOG_CITE); the 0.1.2 manifest measured 456264 (\`records/logs/m9p3-p1/gate.log\`)." "$W/readme"
  check "README's refs line: $WANT_REFS over a build that has rowcol, cited to this phase's gate log" grep -q -F ": $WANT_REFS over a build that has \`rowcol\` ($GATE_LOG_CITE)." "$W/readme"
  check "README's autofit line: $WANT_AUTOFIT and $WANT_READAUTOFIT, cited to this phase's gate log" grep -q -F ": $WANT_AUTOFIT over the core probe, and $WANT_READAUTOFIT over a build that has \`read\` ($GATE_LOG_CITE)." "$W/readme"
  local w
  for w in 'Out of scope by design' "Milestone 10's part 5" "part 5's Excel check" '#REF!A1' 'Excel has not' 'not yet checked' 2488 103276 53220 'keeps the cell after'; do
    check "README no longer holds '$w'" same "$(grep -c -F -- "$w" "$W/readme")" 0
  done
  for w in '## What the core leaves out' '## What the features add' '### Limits of 0.2.0' '`records/excel-check-m10-2026-12-11.md`' '`records/logs/m10p5-p3a/README.md`' 'decision 3'; do
    check "README holds '$w'" grep -q -F -- "$w" "$W/readme"
  done
  fixture "$RUN/ctl-readme" 'is 456360 section bytes x (`records/logs/m10p5-p4/gate.log`) y 456264 section bytes (`records/logs/m10p5-p4/gate.log`)\n'
  accept "the count over a planted text with one 456360 and one 456264 is exactly 1" same "$(tr '\n' ' ' <"$RUN/ctl-readme" | grep -o -E '456[0-9]{3} section bytes[^(]*\(`records/logs/m10p5-p4/gate\.log`\)' | grep -c "^$WANT_BUDGET ")" 1

  note "## the texts: the crate's documents (P4 point 5)"
  for w in crates/emend/src/autofit.rs crates/emend/src/package.rs crates/emend/src/lib.rs; do
    git show "$REL:$w" >"$W/doc-$(basename "$w")"
  done
  check "autofit.rs cites $WANT_AUTOFIT and $WANT_READAUTOFIT to this phase's gate log and the Excel record" eval 'f="$W/doc-autofit.rs"; grep -q -F "costs $WANT_AUTOFIT section bytes" "$f" && grep -q -F "and $WANT_READAUTOFIT over a build that has \`read\`" "$f" && grep -q -F "//! ($GATE_LOG_CITE)." "$f" && grep -q -F "records/excel-check-m10-2026-12-11.md" "$f"'
  for w in "part 5" 'Excel has not' 'not yet checked' 103276 53220; do
    check "the three changed sources no longer hold '$w' in a doc comment" same "$(cat "$W/doc-autofit.rs" "$W/doc-package.rs" "$W/doc-lib.rs" | grep -E '^[[:space:]]*//[/!]' | grep -c -F -- "$w")" 0
  done

  note "## the records the texts cite (Acceptance: the documents cite only records that exist)"
  { cited "$W/readme"; cited "$W/changelog"; for w in autofit.rs package.rs lib.rs; do cited "$W/doc-$w"; done; } | sort -u >"$W/cited"
  run "$W/cited-cat" cat "$W/cited"
  check "at least one record is cited" eval '[ -s "$W/cited" ]'
  : >"$W/cited-missing"
  local r
  while read -r r; do
    [ "$r" = records/logs/m10p5-p4/gate.log ] && continue
    git cat-file -e "$REL:$r" 2>/dev/null || echo "$r" >>"$W/cited-missing"
  done <"$W/cited"
  run "$W/cited-missing-cat" cat "$W/cited-missing"
  note "records/logs/m10p5-p4/gate.log is this run's own log, the path its record will have (specs/0053 ruling A)"
  check "every other cited record exists at the release commit" same "$(wc -c <"$W/cited-missing" | tr -d ' ')" 0
  fixture "$RUN/ctl-cited" 'a `records/logs/m9p3-p1/gate.log` b `records/no-such-record.md` c `records/logs/m9p3-p1/gate.log`\n'
  accept "the reading of a planted text names exactly the two records once each, and the lookup finds exactly the planted one missing" \
    eval 'same "$(cited "$RUN/ctl-cited" | tr "\n" " ")" "records/logs/m9p3-p1/gate.log records/no-such-record.md " && same "$(cited "$RUN/ctl-cited" | while read -r r; do git cat-file -e "$REL:$r" 2>/dev/null || echo "$r"; done)" records/no-such-record.md'
}

packaging() {
  note "## the packaging dry run (specs/0053 P1, specs/0049 ruling L, specs/0053 ruling B)"
  mkdir -p "$W/arch"
  SHOW="git archive --format=tar $REL | tar -x -C <run>/gate/arch"
  run "$W/arch-x" bash -c 'git archive --format=tar "$1" | tar -x -C "$2"' _ "$REL" "$W/arch"
  check "the archive is extracted (exit 0, a manifest there)" eval '[ "$RC" = 0 ] && [ -s "$W/arch/crates/emend/Cargo.toml" ]'
  SHOW="git -C <run>/gate/arch rev-parse --show-toplevel"
  run "$W/arch-git" git -C "$W/arch" rev-parse --show-toplevel
  check "no repository holds the archive (rev-parse fails)" not same "$RC" 0
  SHOW="(cd <run>/gate/arch && CARGO_TARGET_DIR=<target-root>/arch cargo package -p emend --list --offline)"
  run "$W/list-rel" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$W/arch" "$TR/arch"
  check "cargo package --list in the archive exits 0" same "$RC" 0
  local n
  n=$(wc -l <"$W/list-rel" | tr -d ' ')
  note "the archive's list: $n names"
  # The listed files against the tree (P4 point 6): src/** and template/**
  # against crates/emend's files at the release commit; the other names
  # exactly cargo's own three and the readme and the two licences.
  grep -E '^(src|template)/' "$W/list-rel" | sort >"$W/list-src"
  git ls-tree -r --name-only "$REL" crates/emend/src crates/emend/template | sed 's#^crates/emend/##' | sort >"$W/tree-src"
  SHOW="comm -3 <the list's src/ and template/ names, sorted> <crates/emend/src and template at the release commit, sorted>"
  run "$W/src-comm" comm -3 "$W/list-src" "$W/tree-src"
  check "both hold names" eval '[ -s "$W/list-src" ] && [ -s "$W/tree-src" ]'
  check "the list's src/ and template/ names are the tree's files there, exactly" eval '[ -s "$W/list-src" ] && [ ! -s "$W/src-comm" ]'
  grep -v -E '^(src|template)/' "$W/list-rel" >"$W/list-other"
  check "the other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT and README.md alone" same "$(names "$W/list-other")" "Cargo.lock Cargo.toml Cargo.toml.orig LICENSE-APACHE LICENSE-MIT README.md "
  check "the packaged README.md is the repository's README.md at the release commit" cmp -s "$W/arch/README.md" "$W/readme"
  check "no example and no CONTRIBUTING.md in the archive's list" same "$(grep -c -E '(^|/)examples/|CONTRIBUTING\.md' "$W/list-rel")" 0
  fixture "$RUN/ctl-list" 'Cargo.toml\nexamples/edit_cell.rs\nCONTRIBUTING.md\n'
  accept "the same count over a planted list reads exactly 2" same "$(grep -c -E '(^|/)examples/|CONTRIBUTING\.md' "$RUN/ctl-list")" 2
  printf 'a\nb\n' >"$RUN/ctl-l1"; printf 'a\nc\n' >"$RUN/ctl-l2"
  accept "comm -3 over two planted lists names exactly b and c" same "$(comm -3 "$RUN/ctl-l1" "$RUN/ctl-l2" | tr -d '\t' | tr '\n' ' ')" "b c "
  # Against 0.1.2's packaged list: nothing of it gone but .cargo_vcs_info.json,
  # and each name added a source file 0.1.2's tree does not hold.
  run "$W/tag-clone" git clone -q --no-hardlinks "$REPO" "$W/tag"
  run "$W/tag-co" git -C "$W/tag" checkout -q --detach v0.1.2
  SHOW="(cd <run>/gate/tag && CARGO_TARGET_DIR=<target-root>/tag cargo package -p emend --list --offline)"
  run "$W/list-tag" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$W/tag" "$TR/tag"
  check "cargo package --list in the v0.1.2 clone exits 0" same "$RC" 0
  note "the v0.1.2 clone's list: $(wc -l <"$W/list-tag" | tr -d ' ') names; .cargo_vcs_info.json is written only from a repository (specs/0031 P2 ruling 1), so it is set aside"
  grep -v -x -F .cargo_vcs_info.json "$W/list-tag" | sort >"$W/list-tag-cmp"
  sort "$W/list-rel" >"$W/list-rel-cmp"
  SHOW="comm -23 <v0.1.2's list less .cargo_vcs_info.json> <the archive's list> (names gone)"
  run "$W/list-gone" comm -23 "$W/list-tag-cmp" "$W/list-rel-cmp"
  check "no name of v0.1.2's packaged list is gone" eval '[ -s "$W/list-tag-cmp" ] && [ ! -s "$W/list-gone" ]'
  SHOW="comm -13 <v0.1.2's list less .cargo_vcs_info.json> <the archive's list> (names added)"
  run "$W/list-added" comm -13 "$W/list-tag-cmp" "$W/list-rel-cmp"
  note "names added since 0.1.2: $(wc -l <"$W/list-added" | tr -d ' ')"
  git diff --name-status v0.1.2 "$REL" -- crates/emend/src crates/emend/template | awk '$1 == "A" { print $2 }' | sed 's#^crates/emend/##' | sort >"$W/tree-added"
  check "the names added are exactly the source files added to the tree since v0.1.2" eval '[ -s "$W/list-added" ] && cmp -s "$W/list-added" "$W/tree-added"'
  SHOW="(cd <run>/gate/arch && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=<target-root>/arch cargo publish -p emend --dry-run)"
  run "$W/publish" bash -c 'cd "$1" && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR="$2" cargo publish -p emend --dry-run' _ "$W/arch" "$TR/arch"
  check "the publish dry run exits 0" same "$RC" 0
  check "one 'Packaging emend v0.2.0'" same "$(grep -c -F 'Packaging emend v0.2.0 ' "$W/publish")" 1
  local pk
  pk=$(grep -o -E 'Packaged [0-9]+ files' "$W/publish" | grep -o -E '[0-9]+')
  check "'Packaged N files' names the archive's list count ($n)" same "${pk:-none}" "$n"
  note "the packaged file count: ${pk:-none}"
  pub_warnings() { if [ -s "$1" ]; then grep -E '^(warning|error)' "$1" | tr '\n' '|'; else echo "empty or missing"; fi; }
  local want_warn='warning: ignoring example `edit_cell` as `examples/edit_cell.rs` is not included in the published package|warning: ignoring example `new_workbook` as `examples/new_workbook.rs` is not included in the published package|warning: aborting upload due to dry run|'
  check "exactly three warning lines and no error (ruling B): the two examples ignored and the dry run's abort" \
    same "$(pub_warnings "$W/publish")" "$want_warn"
  fixture "$RUN/ctl-pub4" 'warning: ignoring example `edit_cell` as `examples/edit_cell.rs` is not included in the published package\nwarning: ignoring example `new_workbook` as `examples/new_workbook.rs` is not included in the published package\nwarning: something else\nwarning: aborting upload due to dry run\n'
  : >"$RUN/ctl-pub0"
  accept "the same test refuses a planted output with a fourth warning line and an empty file" \
    eval 'same "$(grep -c "^warning" "$RUN/ctl-pub4")" 4 && not same "$(pub_warnings "$RUN/ctl-pub4")" "$want_warn" && same "$(pub_warnings "$RUN/ctl-pub0")" "empty or missing" && not same "$(pub_warnings "$RUN/ctl-pub0")" "$want_warn"'
}

scans() {
  note "## the scans"
  SHOW="git grep -c -F \$'\\xe2\\x80\\x94' $REL"
  run "$W/dash" git grep -c -F "$EMDASH" "$REL"
  check "git grep finds no U+2014 (exit 1, no output)" same "$RC:$(wc -c <"$W/dash" | tr -d ' ')" "1:0"
  fixture "$RUN/ctl-dash.txt" 'x%sy\n' "$EMDASH"
  accept "the same fixed-byte grep counts exactly 1 in a planted file" same "$(grep -c -F "$EMDASH" "$RUN/ctl-dash.txt")" 1
  SHOW="scripts/privacy.sh --range 7dc860c..$(git rev-parse --short=7 "$REL")"
  run "$W/privacy" scripts/privacy.sh --range "$BASE..$REL"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$W/privacy")" "0:PASS privacy"
  check "it scanned 3 commits with 0 findings" grep -q -E '^privacy: 3 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$REL"
  SHOW="grep -r -l -F '<the NUL warning>' <run>/gate --exclude-dir=arch --exclude-dir=tag"
  run "$RUN/null-scan" grep -r -l -F "$NULWARN" "$W" --exclude-dir=arch --exclude-dir=tag
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(wc -c <"$RUN/null-scan" | tr -d ' ')" "1:0"
}

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p5)" emend-no-such-tool-m10p5 && not tools_missing emend-no-such-tool-m10p5 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
  # shellcheck disable=SC2086
  accept "the tool list is not empty and the guard passes it" eval '[ "$(echo $TOOLS | wc -w)" -gt 0 ] && tools_missing $TOOLS'
}

remove_target() {
  note "## the run's target removed, the summary's figures read (ruling E 3)"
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
  env_check || { note "## summary"; note "stopped before building"; note "gate log checks all as expected: no"; return 1; }
  commits || { note "## summary"; note "stopped at the commits"; note "gate log checks all as expected: no"; return 1; }
  gate_steps
  sizes
  texts
  packaging
  scans
  guard_controls
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "gate log checks all as expected: yes"; else note "gate log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ] || rc=1
  remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/gate.log"
exit "${PIPESTATUS[0]}"
