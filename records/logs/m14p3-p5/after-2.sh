#!/usr/bin/env bash
# Milestone 14 part 3 P5 (specs/0076 rulings X 6 and Y 3): the check outside a run
# of the last of the two commits of comments that follow the second logged run. It shows that with
# comments taken out crates is the run's, runs the gate's nine steps and the
# tests on both targets, and looks for the words of each cause. No corpus.
#
# Usage: RUN_DIR=<dir> bash after.sh <the commit>
#
# Log form (specs/0050 ruling H): "$ <command>" is followed by its output;
# the script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail; umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0 CARGO_BUILD_JOBS=4
AT=${1:-} RUN=${RUN_DIR:-}
readonly REPO=$HOME/emend PHASE=$HOME/.cache/emend-build/m14p3-p5 BEFORE=e744c9d C=crates/emend-calc/src
readonly SPEC=specs/0076-calc-financial-database-and-limits.md SPEC_SHA=315250d69b4a01264a8f0831629e67ef56382e55ff950427be389d8db78c9b9d
if [ -z "$AT" ] || [ -z "$RUN" ] || [ -e "$RUN" ]; then echo "usage: RUN_DIR=<new dir> bash after.sh <commit>" >&2; exit 2; fi
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" "$RUN/temporary"; RUN=$(readlink -f "$RUN"); W=$RUN/work; export TMPDIR=$RUN/temporary; cd "$REPO" || exit 2
note() { echo "# $*"; }
check() { local d=$1; shift; if "$@"; then note "$d: as-expected"; else note "$d: no"; fi; }
control() { local d=$1; shift; check "control: $d" "$@"; }
not() { ! "$@"; }
same() { [ "$1" = "$2" ]; }
finding() { note "FINDING: $1"; }
run() { local f=$1; shift; echo "\$ ${SHOW:-$*}"; "$@" >"$f" 2>&1; RC=$?; cat "$f"; SHOW=""; }
SHOW=""
sha() { sha256sum "$1" | cut -d' ' -f1; }
passed() { awk '/^test result: ok\./ { s += $4 } END { print s + 0 }' "$1"; }
clean_tests() { not grep -q -E '^test result: FAILED|^error' "$1"; }
bare() { # <commit> <file>: without the lines that are comments alone
  git show "$1:$2" | grep -v -E '^ *//'; }
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local f t e p want extra HOST
  note "specs/0076 rulings X 6 and Y 3 at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "script sha256 $(sha "$SELF")"; note "this script, as run:"; sed 's/^/#     /' "$SELF"
  check "ANTHROPIC_API_KEY is unset" [ -z "${ANTHROPIC_API_KEY+set}" ]
  HOST=$(df -m --output=avail /mnt/p | tail -n 1 | tr -d ' '); note "the host's drive: ${HOST:-unread} MiB free"
  check "42000 MiB free on it" [ "${HOST:-0}" -ge 42000 ]; [ "${HOST:-0}" -ge 42000 ] || { note "stopped: no space"; return; }
  check "the work tree is clean and the argument is HEAD" same "$(git status --porcelain | wc -c):$(git rev-parse HEAD)" "0:$(git rev-parse "$AT^{commit}")"
  run "$W/log" git log --format='%h %s' "$BEFORE..$AT"
  check "it follows the run's commit $BEFORE by two of the spec and two of the module, in turn" same "$(for c in $(git rev-list --reverse "$BEFORE..$AT"); do git show --name-only --format= "$c"; done | paste -sd' ')" "$SPEC $C/eval/financial.rs $SPEC $C/eval/financial.rs"
  check "the spec has planning's sha256" same "$(git show "$AT:$SPEC" | sha256sum | cut -d' ' -f1)" "$SPEC_SHA"
  note "## with comments taken out crates is $BEFORE's"
  run "$W/stat" git diff --stat "$BEFORE" "$AT" -- crates tools Cargo.toml Cargo.lock scripts tests
  check "the same files stand under crates" cmp -s <(git ls-tree -r --name-only "$BEFORE" crates) <(git ls-tree -r --name-only "$AT" crates)
  check "one file differs, of what builds" same "$(git diff --name-only "$BEFORE" "$AT" -- crates tools Cargo.toml Cargo.lock scripts tests)" "$C/eval/financial.rs"
  echo "\$ git diff $BEFORE $AT -- crates, the lines that change"; git diff "$BEFORE" "$AT" -- crates | grep -E '^[+-]' | tee "$W/lines"
  check "each line that changes is a comment of the module" same "$(grep -v -E '^(\+\+\+|---) ' "$W/lines" | grep -v -c -E '^[+-]//!')" 0
  check "without its lines that are comments alone financial.rs is $BEFORE's" cmp -s <(bare "$BEFORE" "$C/eval/financial.rs") <(bare "$AT" "$C/eval/financial.rs")
  control "with them it is not" not git diff --quiet "$BEFORE" "$AT" -- "$C/eval/financial.rs"
  control "one number of the code changed is seen" not cmp -s <(bare "$BEFORE" "$C/eval/financial.rs") <(bare "$AT" "$C/eval/financial.rs" | sed 's/const NEAR: f64 = -0.5;/const NEAR: f64 = -0.6;/')
  note "## the words of each cause of the second reference still stand in the module"
  while IFS=$'\t' read -r f _ _ p want; do git show "$AT:$p" >"$W/module"; grep -q -F -e "$want" "$W/module" || echo "$f"; done <"$PHASE/scripts/exact-causes.txt" >"$W/words"
  check "none of the $(wc -l <"$PHASE/scripts/exact-causes.txt") is missing" same "$(wc -l <"$W/words")" 0
  note "## the gate"
  SHOW="CARGO_TARGET_DIR=<run>/t scripts/check.sh --ci"; run "$W/gate" env CARGO_TARGET_DIR="$RUN/t" scripts/check.sh --ci
  check "steps 1 to 8 exit 0, each with its PASS line" same "$RC:$(grep -E '^PASS ' "$W/gate" | awk '{ print $2 }' | paste -sd' ')" "0:host i686 fmt clippy doc native licences hygiene"
  run "$W/privacy" scripts/check.sh --only privacy; check "step 9 exits 0 with its PASS line" same "$RC:$(grep -c -E '^PASS privacy' "$W/privacy")" 0:1
  note "## the tests on both targets"
  for t in x86_64-unknown-linux-gnu i686-unknown-linux-musl; do for e in emend-calc:615:--lib calc-survey:154: ref-survey:31:; do
    IFS=: read -r p want extra <<<"$e"; f=$W/test-$p-$t; SHOW="CARGO_TARGET_DIR=<run>/t cargo test --locked --target $t -p $p $extra"
    # shellcheck disable=SC2086
    run "$f" env CARGO_TARGET_DIR="$RUN/t" cargo test --locked --target "$t" -p "$p" $extra
    check "$p on $t: exit 0, $want passed, no failure line" same "$RC:$(passed "$f"):$(clean_tests "$f" && echo clean)" "0:$want:clean"
  done; done
  rm -rf "$RUN/t" "$RUN/temporary"
  HOST=$(df -m --output=avail /mnt/p | tail -n 1 | tr -d ' '); note "the host's drive after: ${HOST:-unread} MiB free"
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#/mnt/p#<drive>#g" -e "s#$HOME#<home>#g" >"$RUN/after.log"
read -r a b c <<<"$(tally "$RUN/after.log")"; rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/after.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/after.log"
exit "$rc"
