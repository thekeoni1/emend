#!/usr/bin/env bash
# specs/0060-size-figures-at-one-commit.md P2, "The documents (P2)", planning
# ruling B and its brief: the README, docs/measurements.md and the CHANGELOG
# carry the costs of records/size-0060-2026-12-12-e629446.md.
#
# Usage: RUN_DIR=<dir> bash 0060-p2-run.sh run <code commit>
#
# Writes RUN_DIR/run.log (RUN_DIR must not exist and must be under the phase
# directory). <code commit> must be HEAD and the tree clean; its parent is
# the doc commit, whose parent is the P1 record commit. It builds into
# RUN_DIR/target and removes it last. It changes no file of the repository.
#
# Every cost it checks is read from the record, never typed here.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ...". The roots
# <target-root>, <run>, <phase>, <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash 0060-p2-run.sh run <code commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp comm basename env bash cargo rustc rustup tar df du rm"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/0060-p2
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly W=$RUN/work
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The P1 record commit, the commit P1 measured at, and 0059's close-out
# commit, whose package list this phase keeps.
readonly P1REC=e2d6b51b79c0871a1345597ccdccb6e808f02a1f
readonly P1AT=e62944641124a9578f703e48e9c91f4359aee2c7
readonly PKG_BASE=490f545
readonly REC=records/size-0060-2026-12-12-e629446.md
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
# The three drafts' sha256, as planning's brief named them.
readonly SHA_README=f207ef32496cf15d53627cea69a57381d657c817b319118b09009448f49ed102
readonly SHA_MEAS=d2fa48217d64b4c81c5a0c7d4f01a99bd4cf90d336590f9c44cf8c9dab44e828
readonly SHA_CL=b8dcacf3119b433a75a9ce53f1535d608979be13fe71733b5869f9037e2323d9
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'

FAILS=0
OKS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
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

header() {
  note "specs/0060 P2 run log (specs/0060-size-figures-at-one-commit.md, \"The documents (P2)\", ruling B)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/0060-p2, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/0060-p2-run.sh $MODE $AT_ARG"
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
  check "the doc commit's parent is the P1 record commit" same "$(git rev-parse "$DOC^1")" "$P1REC"
  check "each of the two has one parent" same "$(for c in "$CODE" "$DOC"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 "
  check "each message is ASCII alone and ends with the one Co-Authored-By line" eval '
    for c in "$CODE" "$DOC"; do
      m=$(git log -1 --format=%B "$c")
      [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || exit 1
      [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" ] || exit 1
      [ "$(printf "%s\n" "$m" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || exit 1
    done'
  run "$W/doc-names" git diff --name-only "$P1REC" "$DOC"
  check "the doc commit names ROADMAP.md and specs/0060 alone" same "$(names "$W/doc-names")" "ROADMAP.md specs/0060-size-figures-at-one-commit.md "
  run "$W/code-names" git diff --name-only "$DOC" "$CODE"
  check "the code commit names CHANGELOG.md, README.md and docs/measurements.md alone" same "$(names "$W/code-names")" "CHANGELOG.md README.md docs/measurements.md "
  note "the code commit's blobs: README.md $(blob_sha "$CODE" README.md), docs/measurements.md $(blob_sha "$CODE" docs/measurements.md), CHANGELOG.md $(blob_sha "$CODE" CHANGELOG.md)"
  check "the three files are the drafts planning supplied (sha256 as the brief names them)" same "$(blob_sha "$CODE" README.md) $(blob_sha "$CODE" docs/measurements.md) $(blob_sha "$CODE" CHANGELOG.md)" "$SHA_README $SHA_MEAS $SHA_CL"
  run "$W/base-names" git diff --name-only "$PKG_BASE" "$P1REC" -- README.md docs/measurements.md CHANGELOG.md
  check "the three files were unchanged from 0059's close-out to the P1 record (no name)" same "$RC:$(wc -c <"$W/base-names" | tr -d ' ')" "0:0"

  note "## the lock file, the manifests and the library's sources, unchanged since $P1AT"
  git ls-files -- Cargo.lock 'Cargo.toml' '*/Cargo.toml' >"$W/kept-paths"
  note "paths read: $(wc -l <"$W/kept-paths" | tr -d ' ') ($(tr '\n' ' ' <"$W/kept-paths")) and crates/emend/src"
  check "the list holds Cargo.lock, the root Cargo.toml and the crate's" eval 'grep -q -x Cargo.lock "$W/kept-paths" && grep -q -x Cargo.toml "$W/kept-paths" && grep -q -x crates/emend/Cargo.toml "$W/kept-paths"'
  SHOW="git diff --name-only $P1AT $CODE -- <those paths> crates/emend/src"
  # shellcheck disable=SC2046
  run "$W/kept-diff" git diff --name-only "$P1AT" "$CODE" -- $(cat "$W/kept-paths") crates/emend/src
  check "none of them changed (no name)" same "$RC:$(wc -c <"$W/kept-diff" | tr -d ' ')" "0:0"
  SHOW="git diff --name-only $P1AT $CODE -- README.md (control)"
  run "$W/kept-ctl" git diff --name-only "$P1AT" "$CODE" -- README.md
  accept "the same diff over README.md names it" same "$(cat "$W/kept-ctl")" README.md
}

# A document's cost cell for a feature: the cell in column <col> of the row
# that begins "| `<feature>` |".
cell() { awk -F'|' -v f="| \`$2\` |" -v c="$3" 'index($0, f) == 1 { print $c }' "$1"; }
# The whole numbers in a text, sorted, one space after each.
nums() { grep -o -E '[0-9]+' | sort -n | tr '\n' ' '; }

texts() {
  note "## the costs in the two documents are the record's"
  git show "$CODE:$REC" >"$W/record"
  git show "$CODE:README.md" >"$W/readme"
  git show "$CODE:docs/measurements.md" >"$W/meas"
  git show "$CODE:CHANGELOG.md" >"$W/changelog"
  check "the record at the code commit is P1's (sha256 c741c50b...)" same "$(sha256sum <"$W/record" | cut -d' ' -f1)" c741c50be3d6b788c893412b738996212f7de1ae7ac722f691a12d68141700f5
  # The record's cost rows: feature, cost (column 5 of its table).
  grep -E '^\| `[a-z]+` \| (the|a build)' "$W/record" | awk -F'|' '{ f = $2; gsub(/[ `]/, "", f); c = $5; gsub(/ /, "", c); print f, c }' >"$W/rec-costs"
  run "$W/rec-costs-show" cat "$W/rec-costs"
  check "the record has fifteen cost rows, each a feature and a number" eval '[ "$(wc -l <"$W/rec-costs" | tr -d " ")" = 15 ] && [ "$(grep -c -E "^[a-z]+ [0-9]+$" "$W/rec-costs")" = 15 ]'
  # The refs probe and the core probe from the record's probe table.
  probe() { awk -F'|' -v b="| \`$1\` |" 'index($0, b) == 1 { s = $5; gsub(/ /, "", s); print s }' "$W/record"; }
  local refsp corep lex
  refsp=$(probe probe-emend-refs-write-xml); corep=$(probe probe-emend-format-write-xml)
  check "the record's refs and core probes were read (digits)" eval 'digits "$refsp" && digits "$corep"'
  lex=$((refsp - corep))
  note "the lexer alone: probe-emend-refs-write-xml $refsp - probe-emend-format-write-xml $corep = $lex"
  check "the lexer alone is 6740, as the documents print it" same "$lex" 6740
  # Per feature, the numbers its row's cost cell must hold, exactly: the
  # record's costs of that feature, and for refs the lexer's figure (with its
  # subtraction in docs/measurements.md).
  local f want_r want_m got_r got_m
  for f in $(awk '{ print $1 }' "$W/rec-costs" | sort -u); do
    want_r=$(awk -v f="$f" '$1 == f { print $2 }' "$W/rec-costs" | tr '\n' ' ')
    want_m=$want_r
    if [ "$f" = refs ]; then want_r="$want_r $lex"; want_m="$want_m $lex $refsp $corep"; fi
    want_r=$(echo $want_r | tr ' ' '\n' | sort -n | tr '\n' ' ')
    want_m=$(echo $want_m | tr ' ' '\n' | sort -n | tr '\n' ' ')
    got_r=$(cell "$W/readme" "$f" 4 | nums)
    got_m=$(cell "$W/meas" "$f" 3 | nums)
    note "$f: README cost cell numbers '$got_r', measurements cost cell numbers '$got_m'; from the record '$want_r' and '$want_m'"
    check "README's $f row holds exactly the record's figures" same "$got_r" "$want_r"
    check "docs/measurements.md's $f row holds exactly the record's figures" same "$got_m" "$want_m"
  done
  check "fourteen feature rows in each document's table" eval '[ "$(awk "{print \$1}" "$W/rec-costs" | sort -u | wc -l | tr -d " ")" = 14 ]'
  printf '| `dates` | date arithmetic | 4840 |\n' >"$RUN/ctl-readme"
  accept "a planted README row with the old 4840 reads '4840 ', not the record's" eval 'same "$(cell "$RUN/ctl-readme" dates 4 | nums)" "4840 " && not same "$(cell "$RUN/ctl-readme" dates 4 | nums)" "$(awk "\$1 == \"dates\" { print \$2 \" \" }" "$W/rec-costs")"'
  accept "a feature with no row reads empty" same "$(cell "$RUN/ctl-readme" rowcol 4 | nums)" ""
  check "each of docs/measurements.md's fourteen size rows cites [21]" same "$(grep -c -E '^\| `[a-z]+` \| [0-9].* \| \[21\] \|$' "$W/meas")" 14

  note "## the sources"
  check "README's source 4 is the record alone" grep -q -x -F "4. \`$REC\`" "$W/readme"
  check "README's source 4 is one line (the next line begins source 5)" eval 'n=$(grep -n -x -F "4. \`$REC\`" "$W/readme" | cut -d: -f1); [ -n "$n" ] && sed -n "$((n + 1))p" "$W/readme" | grep -q -E "^5\. "'
  check "docs/measurements.md's source 21 is the record" grep -q -x -F "21. \`$REC\`" "$W/meas"
  check "its sources 18 and 19 are still listed" eval 'grep -q -x -F "18. \`records/size-m6p6-2026-10-24-7ac8b74.md\`" "$W/meas" && grep -q -x -F "19. \`records/size-m8p2-2026-11-10-8065795.md\`" "$W/meas"'
  check "the record exists at the code commit" git cat-file -e "$CODE:$REC"
  check "CHANGELOG's Unreleased entry names the record" eval 'awk "/^## Unreleased/ { on = 1; next } /^## / { on = 0 } on" "$W/changelog" | grep -q -F "$REC"'
  check "no U+2014 and no non-ASCII byte in the three files" eval 'for f in readme meas changelog; do [ "$(grep -c -F "$EMDASH" "$W/$f")" = 0 ] || exit 1; [ -z "$(LC_ALL=C tr -d "\n -~" <"$W/$f")" ] || exit 1; done'
}

gate() {
  note "## the gate"
  SHOW="CARGO_TARGET_DIR=<target-root>/main scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TR/main" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$RUN/ctl-gate"
  accept "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
}

package() {
  note "## the package list against 0059's close-out ($PKG_BASE)"
  mkdir -p "$W/arch-base" "$W/arch-head"
  SHOW="git archive $PKG_BASE | tar -x -C <run>/work/arch-base"
  run "$W/arch-base-x" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$PKG_BASE" "$W/arch-base"
  SHOW="git archive $CODE | tar -x -C <run>/work/arch-head"
  run "$W/arch-head-x" bash -c 'git archive "$1" | tar -x -C "$2"' _ "$CODE" "$W/arch-head"
  SHOW="(cd <run>/work/arch-base && CARGO_TARGET_DIR=<target-root>/arch cargo package -p emend --list --offline)"
  run "$W/list-base" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$W/arch-base" "$TR/arch"
  check "the list over an archive of $PKG_BASE exits 0" same "$RC" 0
  SHOW="(cd <run>/work/arch-head && CARGO_TARGET_DIR=<target-root>/arch cargo package -p emend --list --offline)"
  run "$W/list-head" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$W/arch-head" "$TR/arch"
  check "the list over an archive of the code commit exits 0" same "$RC" 0
  grep -v '^warning' "$W/list-base" | sort >"$W/lb"; grep -v '^warning' "$W/list-head" | sort >"$W/lh"
  note "files listed: $PKG_BASE $(wc -l <"$W/lb" | tr -d ' '), the code commit $(wc -l <"$W/lh" | tr -d ' ')"
  check "both lists hold 89 files and are the same" eval '[ "$(wc -l <"$W/lb" | tr -d " ")" = 89 ] && cmp -s "$W/lb" "$W/lh"'
  { cat "$W/lh"; echo docs/x.md; } >"$RUN/ctl-list"
  accept "a planted list with one more file differs" not cmp -s "$W/lb" "$RUN/ctl-list"
  check "the packaged README.md is the code commit's" cmp -s "$W/arch-head/README.md" "$W/readme"
}

end_checks() {
  note "## the privacy scan and the end state"
  SHOW="scripts/privacy.sh --range ${P1REC:0:7}..${CODE:0:7}"
  run "$W/privacy" scripts/privacy.sh --range "$P1REC..$CODE"
  check "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$W/privacy")" "0:PASS privacy"
  check "it scanned 2 commits with 0 findings" grep -q -E '^privacy: 2 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-0060)" emend-no-such-tool-0060 && not tools_missing emend-no-such-tool-0060 >/dev/null'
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
  texts
  gate
  package
  end_checks
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] || rc=1
  remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
rc=${PIPESTATUS[0]}
# After the log is closed: no home path in it (the scrub's work, checked on
# the file itself), appended as the log's last line.
homes=$(grep -c -F "$HOME/" "$RUN/run.log")
echo "# home paths in the log above (lines holding the home directory followed by /): $homes" >>"$RUN/run.log"
[ "$homes" = 0 ] || rc=1
exit "$rc"
