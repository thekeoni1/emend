#!/usr/bin/env bash
# specs/0067-ironcalc-comparison.md P2: planning's three texts and the gate
# (planning's rulings G and H).
#
# Usage: bash 0067-p2-run.sh dry <dN>
#        bash 0067-p2-run.sh logged
# The run directory is <phase>/<dN> or <phase>/logged and must not exist; the
# log is <run>/run.log. dry and logged run the same steps; logged is made
# once, after planning's word.
#
# Steps, each a check that prints "as-expected" or "no"; a "no" prints STOP
# and no later step runs but the summary and the target removal:
#  1. the environment: ANTHROPIC_API_KEY unset; the working tree clean.
#  2. the commit: HEAD descends from the ruling H 9 doc commit BASE; the files
#     BASE..HEAD changes are among the three texts, one at least (after H 9
#     only docs/measurements.md changed again); the files 3b0a8a9..HEAD
#     changes are the three texts, specs/0067, ROADMAP.md and run 1's five
#     record files under records/logs/0067-p2, named one by one (ruling L 2;
#     run 2 stopped here when run 1's record commit had added them); before
#     that, the files 3b0a8a9..HEAD
#     changes are the three texts and the doc commits' two (specs/0067 and
#     ROADMAP.md) alone (ruling G 2: no file but the three). Control: the same
#     comparison refuses a planted list with a fourth file.
#  3. the texts: each at the sha256 planning's message gives; no byte
#     outside ASCII and no U+2014 in any.
#  4. the record paths: every `records/...` path the three texts cite exists
#     at HEAD (ruling G 2). Control: a planted missing path is found.
#  5. the numbers: every number in the lines each text's diff from 3b0a8a9
#     adds appears in one of the two records or in a line of that text at
#     3b0a8a9 (ruling G 2). Record paths are taken out of a line first; the
#     path check covers them. A number is a run of digits with dot-joined
#     runs after it. Control: a planted added line with 987654321 is found.
#  6. the removed lines: each line a text's diff from 3b0a8a9 removes is, with
#     its whitespace closed up, inside the text the same diff adds, closed up
#     the same way: a line the additions rewrap (ruling G 2). Control: a
#     planted removed line found nowhere in the additions is refused.
#  7. the gate: scripts/check.sh, all nine steps, host and i686 among them,
#     with CARGO_TARGET_DIR <run>/target (ruling G 3).
#  8. last, after the summary's figures: <run>/target removed by
#     rm -r "${TARGET:?}", its size printed first.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 RUSTUP_AUTO_INSTALL=0 CARGO_TERM_COLOR=never

MODE=${1:-}
case "$MODE" in
  dry) [ "$#" -eq 2 ] || { echo "usage: dry <dN>" >&2; exit 2; }; NAME=$2 ;;
  logged) [ "$#" -eq 1 ] || { echo "usage: logged" >&2; exit 2; }; NAME=logged ;;
  *) echo "usage: 0067-p2-run.sh dry <dN> | logged" >&2; exit 2 ;;
esac
for t in git python3 sha256sum awk sed grep sort wc du date cut tr bash cargo; do
  command -v "$t" >/dev/null 2>&1 || { echo "missing tool $t" >&2; exit 2; }
done
readonly P=$HOME/.cache/emend-build/0067-p2
readonly REPO=$HOME/emend
readonly RUN=$P/$NAME
readonly TARGET=$RUN/target
readonly BASE=6601cabfab80e5b56e70ea6021211ed15d7acab0
readonly FROM=3b0a8a9376d326b9b4c51aaecc7bf1d1bd46d5e8
readonly R12=records/compare-ironcalc-2026-12-17-f7d5939.md
readonly R13=records/compare-office-oxide-2026-12-17-df82441.md
readonly TEXTS="README.md docs/measurements.md CHANGELOG.md"
readonly WANT_README=419469322ce051c6a24b557127a082e15ae4f3ee490e56c4ca17acfaa3a50ca4
readonly WANT_MEASUREMENTS=f192747ea10bca89ddf8b4faa3f7add7afba2d02bb4fa9ba361b43e3a575e51e
readonly WANT_CHANGELOG=b591de768ab2c4cbf1c01f23d279a1685ab96ed8be44d56d433d2e99ee2fd00a
SELF=$(readlink -f "$0")
[[ "$NAME" =~ ^(d[0-9]+|logged)$ ]] || { echo "the run name is dN or logged" >&2; exit 2; }
[ ! -e "$RUN" ] || { echo "the run directory exists; each run takes a new one" >&2; exit 2; }
mkdir -p "$RUN/w" "$RUN/tmp" || exit 2
export TMPDIR=$RUN/tmp
readonly W=$RUN/w
cd "$REPO" || exit 2

FAILS=0 FINDINGS=0 STOPS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
must() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; return 1; fi; }
control() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; return 1; fi; }
same() { [ "$1" = "$2" ]; }
sha_of() { sha256sum <"$1" | cut -d' ' -f1; }
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
SHOW=""

s_env() {
  note "## 1. the environment"
  note "ANTHROPIC_API_KEY: $([ -n "${ANTHROPIC_API_KEY+x}" ] && echo set || echo unset)"
  must "ANTHROPIC_API_KEY is not set" [ -z "${ANTHROPIC_API_KEY+x}" ] || return 1
  run "$W/status" git status --porcelain
  must "the working tree is clean" same "$RC:$(wc -c <"$W/status")" "0:0" || return 1
}

s_commit() {
  note "## 2. the commit and the files changed"
  run "$W/head" git rev-parse HEAD
  HEAD_SHA=$(cat "$W/head")
  run "$W/log" git log --format='%h %s' "$FROM..HEAD"
  run "$W/anc" git merge-base --is-ancestor "$BASE" HEAD
  must "HEAD descends from the ruling H 9 doc commit $BASE" same "$RC" 0 || return 1
  run "$W/files-base" git diff --name-only "$BASE" HEAD
  must "$BASE..HEAD changes the three texts alone, one at least" among_texts "$W/files-base" || return 1
  run "$W/files-from" git diff --name-only "$FROM" HEAD
  must "${FROM:0:7}..HEAD changes the three texts, specs/0067, ROADMAP.md and run 1's five record files alone (ruling L 2)" from_ok "$W/files-from" || return 1
  { cat "$W/files-from"; echo records/logs/0067-p2/planted-sixth.log; } >"$W/files-from-ctl"
  control "the same comparison refuses a planted sixth path under records/logs/0067-p2" not from_ok "$W/files-from-ctl" || return 1
  printf 'CHANGELOG.md\nREADME.md\ndocs/measurements.md\nCargo.toml\n' >"$W/files-ctl"
  control "the same comparisons refuse a planted list with a fourth file" not among_texts "$W/files-ctl" || return 1
}
# from_ok <file>: the files 3b0a8a9..HEAD changes are exactly the three texts,
# specs/0067, ROADMAP.md and run 1's record files, named one by one (ruling L 2).
readonly FROM_FILES="CHANGELOG.md README.md ROADMAP.md docs/measurements.md records/logs/0067-p2/0067-p2-run.sh records/logs/0067-p2/README.md records/logs/0067-p2/dry-d1-run.log records/logs/0067-p2/independent-check-1.md records/logs/0067-p2/run.log specs/0067-ironcalc-comparison.md "
from_ok() { same "$(sort "$1" | tr '\n' ' ')" "$FROM_FILES"; }
among_texts() { [ -s "$1" ] && [ "$(grep -c -v -x -E 'README\.md|docs/measurements\.md|CHANGELOG\.md' "$1")" = 0 ]; }
not() { ! "$@"; }
not_same() { [ "$1" != "$2" ]; }

s_texts() {
  note "## 3. the texts"
  local f want got
  for f in $TEXTS; do
    case "$f" in
      README.md) want=$WANT_README ;;
      docs/measurements.md) want=$WANT_MEASUREMENTS ;;
      CHANGELOG.md) want=$WANT_CHANGELOG ;;
    esac
    got=$(sha_of "$f")
    note "$f: $got"
    must "$f is at planning's sha256" same "$got" "$want" || return 1
    must "$f holds no byte outside ASCII" same "$(grep -c -P '[^\x00-\x7f]' "$f")" 0 || return 1
  done
}

cat >"$W/texts.py" <<'PYEOF'
import os, re, subprocess, sys

PATH = re.compile(r"records/[A-Za-z0-9._/-]+\.md")
NUM = re.compile(r"\d+(?:\.\d+)*")


def git(*args):
    return subprocess.run(["git"] + list(args), check=True, capture_output=True, text=True).stdout


def diff_lines(base, path):
    added, removed = [], []
    for line in git("diff", "-U0", base, "HEAD", "--", path).splitlines():
        if line.startswith("+++") or line.startswith("---"):
            continue
        if line.startswith("+"):
            added.append(line[1:])
        elif line.startswith("-"):
            removed.append(line[1:])
    return added, removed


def numbers(text):
    return set(NUM.findall(PATH.sub(" ", text)))


def closed(text):
    return re.sub(r"\s+", "", text)


mode, base = sys.argv[1], sys.argv[2]
texts = sys.argv[3].split()
records = sys.argv[4:6]
plant = sys.argv[6] if len(sys.argv) > 6 else ""
bad = 0
if mode == "paths":
    for t in texts:
        body = open(t, encoding="utf-8").read() + ("\n" + plant if plant and t == texts[0] else "")
        cited = sorted(set(PATH.findall(body)))
        missing = [p for p in cited if not os.path.isfile(p) or subprocess.run(["git", "cat-file", "-e", "HEAD:" + p], capture_output=True).returncode != 0]
        print("%s: record paths cited %d, missing %d" % (t, len(cited), len(missing)))
        for p in missing:
            print("MISSING\t%s" % p)
        bad += len(missing)
elif mode == "numbers":
    known = set()
    for r in records:
        known |= numbers(open(r, encoding="utf-8").read())
    for t in texts:
        added, _ = diff_lines(base, t)
        if plant and t == texts[0]:
            added.append(plant)
        before = numbers(git("show", "%s:%s" % (base, t)))
        found = set()
        for line in added:
            found |= numbers(line)
        missing = sorted(n for n in found if n not in known and n not in before)
        print("%s: added lines %d, numbers %d, in neither record nor the text before %d" % (t, len(added), len(found), len(missing)))
        for n in missing:
            print("MISSING\t%s" % n)
        bad += len(missing)
elif mode == "removed":
    for t in texts:
        added, removed = diff_lines(base, t)
        if plant and t == texts[0]:
            removed.append(plant)
        whole = closed("".join(added))
        outside = [r for r in removed if closed(r) and closed(r) not in whole]
        print("%s: removed lines %d, not inside the additions %d" % (t, len(removed), len(outside)))
        bad += len(outside)
print("total not as expected %d" % bad)
PYEOF

s_paths() {
  note "## 4. the record paths the texts cite"
  SHOW="python3 -I -B w/texts.py paths <texts>"
  run "$W/paths" python3 -I -B "$W/texts.py" paths "$FROM" "$TEXTS" "$R12" "$R13"
  must "every record path the three texts cite exists at HEAD" same "$RC:$(tail -n 1 "$W/paths")" "0:total not as expected 0" || return 1
  SHOW="python3 -I -B w/texts.py paths <texts> <planted records/compare-planted-0000-00-00-0000000.md>"
  run "$W/paths-ctl" python3 -I -B "$W/texts.py" paths "$FROM" "$TEXTS" "$R12" "$R13" "records/compare-planted-0000-00-00-0000000.md"
  control "the same check finds a planted missing path" same "$(tail -n 1 "$W/paths-ctl")" "total not as expected 1" || return 1
}

s_numbers() {
  note "## 5. the numbers in the added lines"
  SHOW="python3 -I -B w/texts.py numbers ${FROM:0:7} <texts> $R12 $R13"
  run "$W/numbers" python3 -I -B "$W/texts.py" numbers "$FROM" "$TEXTS" "$R12" "$R13"
  must "every number in the added lines is in a record or in the text before" same "$RC:$(tail -n 1 "$W/numbers")" "0:total not as expected 0" || return 1
  SHOW="python3 -I -B w/texts.py numbers ... <a planted added line holding 987654321>"
  run "$W/numbers-ctl" python3 -I -B "$W/texts.py" numbers "$FROM" "$TEXTS" "$R12" "$R13" "a planted line, 987654321 cells"
  control "the same check finds the planted number" same "$(tail -n 1 "$W/numbers-ctl")" "total not as expected 1" || return 1
}

s_removed() {
  note "## 6. the lines the texts' diffs remove"
  SHOW="python3 -I -B w/texts.py removed ${FROM:0:7} <texts>"
  run "$W/removed" python3 -I -B "$W/texts.py" removed "$FROM" "$TEXTS" "$R12" "$R13"
  must "every removed line is inside the additions (a rewrap)" same "$RC:$(tail -n 1 "$W/removed")" "0:total not as expected 0" || return 1
  SHOW="python3 -I -B w/texts.py removed ... <a planted removed line>"
  run "$W/removed-ctl" python3 -I -B "$W/texts.py" removed "$FROM" "$TEXTS" "$R12" "$R13" "a planted line the additions do not hold"
  control "the same check refuses a planted removed line" same "$(tail -n 1 "$W/removed-ctl")" "total not as expected 1" || return 1
}

s_gate() {
  note "## 7. the gate, all nine steps, both targets (ruling G 3)"
  SHOW="CARGO_TARGET_DIR=<run>/target bash scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TARGET" bash scripts/check.sh
  note "PASS lines: $(grep -c '^PASS ' "$W/gate"); FAIL lines: $(grep -c '^FAIL ' "$W/gate")"
  must "the gate exits 0" same "$RC" 0 || return 1
  must "the gate's nine steps pass, host and i686 among them" same "$(grep -c -E '^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)\b' "$W/gate"):$(grep -c '^FAIL ' "$W/gate")" "9:0" || return 1
  run "$W/status-gate" git status --porcelain
  must "the tree is clean after the gate" same "$RC:$(wc -c <"$W/status-gate")" "0:0" || return 1
}

main() {
  note "## 0067 P2 run.log: the texts and the gate"
  note "mode $MODE; run $NAME; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "roots: <phase> <home>/.cache/emend-build/0067-p2; <run> <phase>/$NAME; <repo> the repository"
  run "$W/self" sha256sum "$SELF"
  local s
  for s in s_env s_commit s_texts s_paths s_numbers s_removed s_gate; do
    if ! "$s"; then note "STOP: $s found a check not as expected; no later step runs but the summary and the target removal"; STOPS=$((STOPS + 1)); break; fi
  done
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "STOP lines: $STOPS"
  note "## 8. the target"
  if [ -d "$TARGET" ]; then
    run "$W/target-size" du -sh "$TARGET"
    rm -r "${TARGET:?}"
    note "removed: $([ -e "$TARGET" ] && echo no || echo yes)"
  else
    note "no target was built"
  fi
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if same "$FAILS:$FINDINGS:$STOPS" "0:0:0"; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  same "$FAILS:$FINDINGS:$STOPS" "0:0:0"
}
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 |
  sed -u -e "s#$RUN#<run>#g" -e "s#$P#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
