#!/usr/bin/env bash
# specs/0071-excel-check-and-release-0-4-0.md P4 (ruling X 2): the ironcalc
# comparison again, alone, at the code of 0.4.0. This is the driver of the logged run
# of specs/0067 P1 (records/logs/0067-p1/0067-p1-run.sh), changed in these
# places alone:
# - a mode, rerun, which does what logged did, under the directory IC_DIR;
#   the record's facts name it;
# - BASE is 0cb89dd, the last commit of P4 that touches crates/, so step 2
#   proves that crates/ and the root lock file are the release's;
# - the round-trip runs' directories are named 0071p4;
# - the wording of step 2, of the usage line and of the facts follows these.
# What follows is that driver's own head.
#
# specs/0067-ironcalc-comparison.md P1: the ironcalc comparison (planning's
# ruling A). Ported from records/logs/0059-p1/0059-p1-run.sh; changed: the
# program (tools/ironcalc-compare, ironcalc =0.9.1), two round-trip runs
# instead of four (no edit op), the values steps 9 to 12, the record script
# scripts/compare-ironcalc-record.py, the licence list without paths.
#
# Usage: bash 0067-p1-run.sh dry <dN> <ids file>
#        bash 0067-p1-run.sh dryvalues <dN>
#        bash 0067-p1-run.sh logged
# dryvalues (planning's ruling B 5, dry run d2): steps 1 to 7 and 9 to 13,
# no round trip; the record is drafted with d1's two round-trip run
# directories (D1_STAMP), which this run does not make.
# Changed after d1 (ruling B): step 9 prints each refused workbook's call
# and error variant (B 3), never the message; steps 11 and 12 print the
# splits of differ and check that they add up (B 2); the record takes
# control 1's output as --emend-values and must hold no percent sign (B 6).
# The run directory is <phase>/<dN> or <phase>/logged and must not exist; the
# log is <run>/run.log. The round-trip runs go to
# <corpus>/runs/<date>-<short>-0067-<name>-roundtrip-<tool>, where every
# workbook's output stays (corpus rules). dry runs the round trips over the
# ids of the ids file plus the negative controls; the values steps run over
# all 39 workbooks in both modes (ruling A 3's check needs the whole
# corpus). logged runs everything over the 39, once, after planning's word.
# The values files stay in <run>/values and <run>/emend-values (scratch,
# outside the tree); nothing of them is printed but control 3's fictional
# file.
#
# Steps, each a check that prints "as-expected" or "no"; a "no" prints STOP
# and no later step runs but the summary and the target removal:
#  1. the environment: ANTHROPIC_API_KEY unset; the working tree clean.
#  2. the commit: HEAD descends from the ruling A doc commit; crates/ and the
#     root Cargo.lock unchanged since it, with a control.
#  3. the root workspace: no package ironcalc, ironcalc_base or
#     ironcalc-compare in its metadata; the root manifest excludes
#     tools/ironcalc-compare; the program's own metadata names ironcalc
#     (control).
#  4. the version: crates.io's newest stable ironcalc is IC_WANT; the pin
#     and the lock file name it; the lock file's sha256.
#  5. the licences of the program's whole tree (name, version, licence,
#     host; no path); each allows a licence of CLAUDE.md's list; no cc, cmake
#     or bindgen in the host build tree. Controls.
#  6. free space: at least 40 GB.
#  7. the builds into <run>/target: the program (release, --locked,
#     --offline; no Compiling cc line), emend-copy, xlsx-diff and calc-survey
#     at HEAD; the root Cargo.lock and the tree unchanged after them; the
#     program's --arguments: locale yes, tz yes (design note B).
#  8. the round-trip runs: scripts/passthrough-run.sh, timeout 600 s, memory
#     4096 MiB, LibreOffice image LO_IMAGE, lo-timeout 600 s: emend roundtrip
#     (emend-copy, label host) and ironcalc roundtrip (label ironcalc,
#     --tool-arg roundtrip). dry only: two stub tools under label ironcalc
#     over one id, exit 101 and 2, counted panic 1 and error 1 by the record
#     script.
#  9. the ironcalc values: ironcalc-compare <in> <run>/values/<id>.tsv values
#     for each of the 39, under ulimit -v 4096 MiB and timeout --signal=KILL
#     600 s; exit 0 a values file; 2 refused, 101 panic, 137 timeout, any
#     other status crash, written to <id>.unread. Exit status and wall time
#     per id in the log.
# 10. the fresh emend-calc run: calc-survey --whole over the 39 with
#     CALC_SURVEY_VALUES=<run>/emend-values and CALC_SURVEY_CELLS (for
#     control 2); exit 0, nothing on stderr; ruling A 3: the counts of
#     records/logs/m11p6-p4/README.md (Excel-written 1640, 1633, 3, 2, 2, 0;
#     all 263528, 263043, 175).
# 11. the controls: 1, calc-survey --values over emend-values gives agree =
#     whole's agree and differ = whole's differ, read = whole's read, per
#     workbook and in total; 2, one agreeing number of a copy of one
#     emend-values file planted (x + max(1, |x|)) moves exactly one cell
#     from agree to differ; 3, the fictional recalc-control-1 gives 1 read,
#     0 agree, 1 differ, 0 absent, its values file (printed) holding 6.
# 12. the comparison: calc-survey --values over <run>/values; exit 0; read
#     per workbook equal to whole's read; no values-file line in the log.
# 13. the record: scripts/compare-ironcalc-record.py; ASCII, no home path,
#     none of the manifest's original names, no values-file line.
# 14. last: <run>/target removed, its size printed first.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 RUSTUP_AUTO_INSTALL=0 CARGO_TERM_COLOR=never

MODE=${1:-}
case "$MODE" in
  dry) [ "$#" -eq 3 ] || { echo "usage: dry <dN> <ids file>" >&2; exit 2; }; NAME=$2; IDS_IN=$3 ;;
  dryvalues) [ "$#" -eq 2 ] || { echo "usage: dryvalues <dN>" >&2; exit 2; }; NAME=$2; IDS_IN="" ;;
  rerun) [ "$#" -eq 1 ] || { echo "usage: IC_DIR=<dir> rerun" >&2; exit 2; }; NAME=rerun; IDS_IN="" ;;
  *) echo "usage: IC_DIR=<dir> m12p4-p4-ironcalc-run.sh rerun" >&2; exit 2 ;;
esac
for t in git cargo python3 curl sha256sum awk sed grep sort wc df du date tee cut tr bash podman timeout; do
  command -v "$t" >/dev/null 2>&1 || { echo "missing tool $t" >&2; exit 2; }
done
readonly P=${IC_DIR:?IC_DIR names the directory of this run}
readonly REPO=$HOME/emend
readonly CORPUS=$HOME/emend-testing
readonly RUN=$P/$NAME
readonly TARGET=$RUN/target
readonly BASE=0cb89ddadac4dc01f487ca8ce6375076131092d5
readonly IC_WANT=0.9.1
readonly LO_IMAGE=localhost/emend-lo:25.2.3-2-deb13u6
readonly M6P6_RUN=$CORPUS/runs/2026-10-24-d88f735-roundtrip
readonly D1_STAMP=2026-12-17-f2435df-0067-d1
readonly UA=emend-verify
readonly TIMEOUT=600 MEMORY=4096
SELF=$(readlink -f "$0")
[[ "$NAME" =~ ^(d[0-9]+|rerun)$ ]] || { echo "the run name is dN or rerun" >&2; exit 2; }
[ ! -e "$RUN" ] || { echo "the run directory exists; each run takes a new one" >&2; exit 2; }
if [ "$MODE" = dry ]; then [ -f "$IDS_IN" ] || { echo "the ids file does not exist" >&2; exit 2; }; fi
[ -f "$CORPUS/manifest.tsv" ] && [ -d "$CORPUS/corpus" ] || { echo "the corpus is not at <home>/emend-testing" >&2; exit 2; }
mkdir -p "$RUN/w" "$RUN/tmp" "$RUN/values" "$RUN/emend-values" || exit 2
export TMPDIR=$RUN/tmp
readonly W=$RUN/w
cd "$REPO" || exit 2

FAILS=0 FINDINGS=0 STOPS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
must() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; return 1; fi; }
control() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; return 1; fi; }
not() { ! "$@"; }
same() { [ "$1" = "$2" ]; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
sha_of() { sha256sum <"$1" | cut -d' ' -f1; }
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
# quiet: as run, but the output is kept in the file and not printed.
quiet() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*} (output to a file, not printed: $(basename "$f"))"
  "$@" >"$f" 2>"$f.err"
  RC=$?
  SHOW=""
}
SHOW=""
# tot <calc-survey output> <key>: the total of the key, 0 when absent.
tot() { awk -F '\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print 0 }' "$1"; }
# totsum <output> <prefix>: the sum of the totals whose key starts with it.
totsum() { awk -F '\t' -v p="$2" '$1 == "total" && index($2, p) == 1 { s += $3 } END { print s + 0 }' "$1"; }
# per <output> <key>: "<id> <count>" for each workbook with the key, sorted.
per() { awk -F '\t' -v k="$2" '$1 ~ /^[0-9a-f]{12}$/ && $2 == k { print $1 " " $3 }' "$1" | sort; }
# persum <output> <prefix>: "<id> <sum>" over the keys with the prefix.
persum() { awk -F '\t' -v p="$2" '$1 ~ /^[0-9a-f]{12}$/ && index($2, p) == 1 { s[$1] += $3 } END { for (i in s) print i " " s[i] }' "$1" | sort; }
# value_lines <file>: the count of lines in the form of a values file's cell
# line or sheet line.
value_lines() { grep -c -E $'^([0-9]+\t[0-9]+\t[0-9]+\t(number|text|boolean|error|empty|none|other)\t|sheet\t[0-9]+\t[0-9a-f]{16}$)' "$1"; }

s_env() {
  note "## 1. the environment"
  note "ANTHROPIC_API_KEY: $([ -n "${ANTHROPIC_API_KEY+x}" ] && echo set || echo unset)"
  must "ANTHROPIC_API_KEY is not set" [ -z "${ANTHROPIC_API_KEY+x}" ] || return 1
  run "$W/status" git status --porcelain
  must "the working tree is clean" same "$RC:$(wc -c <"$W/status")" "0:0" || return 1
}

s_commit() {
  note "## 2. the commit, crates/ and the root lock file"
  run "$W/head" git rev-parse HEAD
  HEAD_SHA=$(cat "$W/head"); SHORT=${HEAD_SHA:0:7}
  run "$W/anc" git merge-base --is-ancestor "$BASE" HEAD
  must "HEAD descends from $BASE, the last commit of P4 that touches crates/" same "$RC" 0 || return 1
  SHOW="git diff --stat $BASE HEAD -- crates Cargo.lock"
  run "$W/diff-core" git diff --stat "$BASE" HEAD -- crates Cargo.lock
  must "crates/ and the root Cargo.lock are unchanged since that commit" same "$RC:$(wc -c <"$W/diff-core")" "0:0" || return 1
  local before now
  before=$(git show "$BASE:Cargo.lock" | sha256sum | cut -d' ' -f1); now=$(sha_of Cargo.lock)
  ROOT_LOCK=$now
  note "the root Cargo.lock: at that commit $before; in the tree $now"
  must "the root Cargo.lock's sha256 is that commit's" same "$before" "$now" || return 1
  local changed
  changed=$(git log -1 --format=%H "$BASE" -- Cargo.lock)
  SHOW="git diff --stat $changed^ $changed -- Cargo.lock"
  run "$W/diff-ctl" git diff --stat "$changed^" "$changed" -- Cargo.lock
  control "the same diff check sees the last commit that changed Cargo.lock ($changed)" not same "$RC:$(wc -c <"$W/diff-ctl")" "0:0" || return 1
  SHOW="git log --format='%h %s' $BASE..HEAD"
  run "$W/commits" git log --format='%h %s' "$BASE..HEAD"
}

meta_names() { python3 -I -B -c 'import json,sys; m=json.load(sys.stdin); print("\n".join(sorted({p["name"] for p in m["packages"]})))'; }
root_meta() { cargo metadata --format-version 1 --locked --offline 2>/dev/null | meta_names; }
prog_meta() { (cd tools/ironcalc-compare && cargo metadata --format-version 1 --locked --offline 2>/dev/null) | meta_names; }
s_workspace() {
  note "## 3. the root workspace holds no ironcalc package"
  SHOW="cargo metadata --format-version 1 --locked --offline | <package names>"
  run "$W/root-names" root_meta
  note "root workspace packages, members and dependencies: $(wc -l <"$W/root-names")"
  must "the root metadata reads" same "$RC" 0 || return 1
  must "no package ironcalc, ironcalc_base or ironcalc-compare in the root workspace's metadata" same "$(grep -c -x -E 'ironcalc|ironcalc_base|ironcalc-compare' "$W/root-names")" 0 || return 1
  run "$W/exclude" grep -n -F 'exclude = ' Cargo.toml
  must "the root manifest's exclude names tools/ironcalc-compare" same "$(grep -c -F '"tools/ironcalc-compare"' "$W/exclude")" 1 || return 1
  SHOW="(cd tools/ironcalc-compare && cargo metadata --format-version 1 --locked --offline) | <package names>"
  run "$W/prog-names" prog_meta
  control "the same reader finds ironcalc, ironcalc_base and ironcalc-compare in the program's own metadata" same "$RC:$(grep -c -x -E 'ironcalc|ironcalc_base|ironcalc-compare' "$W/prog-names")" "0:3" || return 1
}

api_versions() {
  curl -q -sS --fail --proto =https --tlsv1.2 --max-time 60 -A "$UA" https://crates.io/api/v1/crates/ironcalc |
    python3 -I -B -c 'import json,sys; c=json.load(sys.stdin)["crate"]; print("max_stable_version %s" % c.get("max_stable_version")); print("max_version %s" % c.get("max_version"))'
}
s_version() {
  note "## 4. the ironcalc version"
  SHOW="curl -q -sS --fail -A $UA https://crates.io/api/v1/crates/ironcalc | <max_stable_version, max_version>"
  run "$W/api" api_versions
  must "crates.io answers" same "$RC:$(wc -l <"$W/api")" "0:2" || return 1
  IC_STABLE=$(awk '$1 == "max_stable_version" { print $2 }' "$W/api"); IC_NEWEST=$(awk '$1 == "max_version" { print $2 }' "$W/api")
  must "the newest stable version is $IC_WANT" same "$IC_STABLE" "$IC_WANT" || return 1
  note "the newest version of any kind: $IC_NEWEST"
  run "$W/pin" grep -n -F 'ironcalc = ' tools/ironcalc-compare/Cargo.toml
  must "the program's manifest pins ironcalc = \"=$IC_WANT\"" same "$(sed 's/^[0-9]*://' "$W/pin")" "ironcalc = \"=$IC_WANT\"" || return 1
  lock_ver() { awk -v n="name = \"$2\"" '$0 == n { getline; print; exit }' "$1"; }
  must "the program's lock file names ironcalc $IC_WANT" same "$(lock_ver tools/ironcalc-compare/Cargo.lock ironcalc)" "version = \"$IC_WANT\"" || return 1
  must "the program's lock file names ironcalc_base $IC_WANT" same "$(lock_ver tools/ironcalc-compare/Cargo.lock ironcalc_base)" "version = \"$IC_WANT\"" || return 1
  printf 'name = "ironcalc"\nversion = "0.9.0"\n' >"$W/lock-ctl"
  control "the same reading refuses a planted lock naming 0.9.0" not same "$(lock_ver "$W/lock-ctl" ironcalc)" "version = \"$IC_WANT\"" || return 1
  PROG_LOCK=$(sha_of tools/ironcalc-compare/Cargo.lock); PROG_MAIN=$(sha_of tools/ironcalc-compare/src/main.rs); PROG_TOML=$(sha_of tools/ironcalc-compare/Cargo.toml)
  note "tools/ironcalc-compare: Cargo.lock $PROG_LOCK; Cargo.toml $PROG_TOML; src/main.rs $PROG_MAIN"
}

cat >"$W/licence.py" <<'PYEOF'
import json, re, sys
OK = {"MIT", "Apache-2.0", "Zlib"}
def leaf_ok(name):
    name = name.strip()
    return name in OK or name.startswith("BSD-") or name.startswith("Unicode-")
def tokens(text):
    text = text.replace("/", " OR ")
    return re.findall(r"\(|\)|[A-Za-z0-9.+-]+", text)
def parse(ts):
    pos = [0]
    def peek():
        return ts[pos[0]] if pos[0] < len(ts) else None
    def take():
        pos[0] += 1
        return ts[pos[0] - 1]
    def factor():
        if peek() == "(":
            take(); v = expr()
            if take() != ")": raise ValueError("paren")
            return v
        name = take()
        if peek() == "WITH":
            take(); exc = take()
            return name == "Apache-2.0" and exc == "LLVM-exception"
        return leaf_ok(name)
    def term():
        v = factor()
        while peek() == "AND":
            take(); v = factor() and v
        return v
    def expr():
        v = term()
        while peek() == "OR":
            take(); v = term() or v
        return v
    v = expr()
    if pos[0] != len(ts): raise ValueError("trailing")
    return v
def allowed(text):
    try:
        return bool(text) and parse(tokens(text))
    except Exception:
        return False
if sys.argv[1] == "expr":
    for e in sys.argv[2:]:
        print("%s\t%s" % ("allowed" if allowed(e) else "refused", e))
    sys.exit(0)
meta = json.load(open(sys.argv[2]))
host = set()
for line in open(sys.argv[3]):
    parts = line.split()
    if len(parts) >= 2 and parts[1].startswith("v"):
        host.add((parts[0], parts[1][1:]))
ids = {n["id"] for n in meta["resolve"]["nodes"]}
rows = []
for p in meta["packages"]:
    if p["id"] not in ids or p["name"] == "ironcalc-compare":
        continue
    lic = p.get("license") or ("file:" + p["license_file"] if p.get("license_file") else "none")
    rows.append((p["name"], p["version"], lic, "yes" if (p["name"], p["version"]) in host else "no"))
rows.sort()
with open(sys.argv[4], "w") as out:
    for r in rows:
        out.write("\t".join(r) + "\n")
print("packages %d; on this host %d; refused %d" % (len(rows), sum(1 for r in rows if r[3] == "yes"), sum(1 for r in rows if not allowed(r[2]))))
for r in rows:
    if not allowed(r[2]):
        print("REFUSED\t%s\t%s\t%s" % (r[0], r[1], r[2]))
PYEOF
prog_meta_full() { (cd tools/ironcalc-compare && cargo metadata --format-version 1 --locked --offline 2>/dev/null) >"$W/meta.json"; }
prog_host_tree() { (cd tools/ironcalc-compare && cargo tree --locked --offline -e normal,build --prefix none 2>/dev/null) | sed 's/ (proc-macro)//; s/ (\*)//' | sort -u; }
s_licences() {
  note "## 5. the licences of the program's whole dependency tree, and C in the build"
  SHOW="(cd tools/ironcalc-compare && cargo metadata --format-version 1 --locked --offline) >w/meta.json"
  run "$W/meta.out" prog_meta_full
  must "the program's metadata is read" same "$RC" 0 || return 1
  SHOW="(cd tools/ironcalc-compare && cargo tree --locked --offline -e normal,build --prefix none) | sort -u"
  run "$W/host-tree" prog_host_tree
  must "the program's host build tree is read" same "$RC" 0 || return 1
  SHOW="python3 -I -B w/licence.py tree w/meta.json w/host-tree w/licences.tsv"
  run "$W/licence.out" python3 -I -B "$W/licence.py" tree "$W/meta.json" "$W/host-tree" "$W/licences.tsv"
  SHOW="cat w/licences.tsv  (package, version, licence, in this host's build tree)"
  run "$W/licences.show" cat "$W/licences.tsv"
  must "the licence list holds no path (no /home, .cargo or registry)" same "$(grep -c -E '/home|\.cargo|registry' "$W/licences.tsv")" 0 || return 1
  if ! grep -q -E '^packages [0-9]+; on this host [0-9]+; refused 0$' "$W/licence.out"; then
    bad "every package allows a licence of CLAUDE.md's permissive list"
    finding "a package of the program's tree has a licence outside the permissive list: $(grep '^REFUSED' "$W/licence.out" | tr '\t\n' '  ')"
    return 1
  fi
  ok "every package allows a licence of CLAUDE.md's permissive list"
  SHOW="python3 -I -B w/licence.py expr <planted expressions>"
  run "$W/licence-ctl" python3 -I -B "$W/licence.py" expr "GPL-3.0" "MIT OR GPL-3.0" "(Apache-2.0 OR MIT) AND LGPL-2.1" "Unlicense OR MIT" "CC0-1.0 OR MIT-0" "MIT/Apache-2.0"
  control "the same check refuses GPL-3.0, an AND with LGPL and CC0-1.0 OR MIT-0, and allows MIT OR GPL-3.0, Unlicense OR MIT and MIT/Apache-2.0" same "$(cut -f1 "$W/licence-ctl" | tr '\n' ' ')" "refused allowed refused allowed refused allowed " || return 1
  local c_host
  c_host=$(awk '$1 == "cc" || $1 == "cmake" || $1 == "bindgen" { print $1 " " $2 }' "$W/host-tree" | tr '\n' ' ')
  note "cc, cmake or bindgen in this host's build tree: ${c_host:-none}"
  if ! same "$c_host" ""; then
    bad "this host's build tree holds no cc, cmake or bindgen"
    finding "a build script on this host may compile C: $c_host"
    return 1
  fi
  ok "this host's build tree holds no cc, cmake or bindgen"
  note "in the whole tree for every target: $(awk -F'\t' '$1 == "cc" || $1 == "cmake" || $1 == "bindgen" { print $1 " " $2 " (host " $4 ")" }' "$W/licences.tsv" | tr '\n' ' ')"
  printf 'cc v1.14.0\nquick-xml v0.42.0\n' >"$W/tree-ctl"
  control "the same reading finds cc in a planted tree" same "$(awk '$1 == "cc" || $1 == "cmake" || $1 == "bindgen" { print $1 }' "$W/tree-ctl")" cc || return 1
}

s_space() {
  note "## 6. free space"
  SHOW="df -BG --output=avail <phase>"
  run "$W/df" df -BG --output=avail "$P"
  local gb
  gb=$(tail -n 1 "$W/df" | tr -dc '0-9')
  note "free: $gb GB"
  must "at least 40 GB free" [ "${gb:-0}" -ge 40 ] || return 1
}

build_prog() { (cd tools/ironcalc-compare && CARGO_TARGET_DIR=$TARGET/ironcalc cargo build --release --locked --offline); }
build_emend() { CARGO_TARGET_DIR=$TARGET/emend cargo build --release --locked --offline -p emend-copy -p xlsx-diff -p calc-survey; }
bins_ok() { [ -x "$IC_BIN" ] && [ -x "$EMEND_BIN" ] && [ -x "$XD_BIN" ] && [ -x "$CS_BIN" ]; }
s_build() {
  note "## 7. the builds, into <run>/target"
  run "$W/build-prog" build_prog
  must "the program builds" same "$RC" 0 || return 1
  note "crates compiled: $(grep -c '^   Compiling ' "$W/build-prog")"
  must "no Compiling line names cc, cmake or bindgen" same "$(grep -c -E '^   Compiling (cc|cmake|bindgen) ' "$W/build-prog")" 0 || return 1
  printf '   Compiling cc v1.14.0\n' >"$W/build-ctl"
  control "the same count finds a planted Compiling cc line" same "$(grep -c -E '^   Compiling (cc|cmake|bindgen) ' "$W/build-ctl")" 1 || return 1
  IC_BIN=$TARGET/ironcalc/release/ironcalc-compare
  run "$W/build-emend" build_emend
  must "emend-copy, xlsx-diff and calc-survey build at HEAD" same "$RC" 0 || return 1
  EMEND_BIN=$TARGET/emend/release/emend-copy; XD_BIN=$TARGET/emend/release/xlsx-diff; CS_BIN=$TARGET/emend/release/calc-survey
  must "the four binaries are there" bins_ok || return 1
  note "sha256: ironcalc-compare $(sha_of "$IC_BIN"); emend-copy $(sha_of "$EMEND_BIN"); xlsx-diff $(sha_of "$XD_BIN"); calc-survey $(sha_of "$CS_BIN")"
  must "the root Cargo.lock is unchanged after the builds" same "$(sha_of Cargo.lock)" "$ROOT_LOCK" || return 1
  must "the program's Cargo.lock is unchanged after the builds" same "$(sha_of tools/ironcalc-compare/Cargo.lock)" "$PROG_LOCK" || return 1
  run "$W/status-build" git status --porcelain
  must "the tree is clean after the builds" same "$RC:$(wc -c <"$W/status-build")" "0:0" || return 1
  run "$W/rustc" rustc --version
  RUSTC=$(cat "$W/rustc")
  SHOW="<target>/ironcalc/release/ironcalc-compare --arguments"
  run "$W/arguments" "$IC_BIN" --arguments
  must "the import's locale \"en\" and time zone \"UTC\" are ironcalc's (locale yes, tz yes)" same "$RC:$(tr '\t\n' ' ;' <"$W/arguments")" "0:locale yes;tz yes;" || return 1
}

RUNS=()
NEG_RUNS=()
runner() {
  local label=$1 bin=$2 out=$3; shift 3
  local ids=()
  [ -n "$IDS_IN" ] && ids=(--ids "$IDS_IN")
  bash scripts/passthrough-run.sh --label "$label" --passthrough "$bin" --xlsx-diff "$XD_BIN" --corpus "$CORPUS" \
    --out "$out" --timeout "$TIMEOUT" --memory "$MEMORY" --libreoffice "$LO_IMAGE" --lo-timeout 600 ${ids[@]+"${ids[@]}"} "$@"
}
s_runs() {
  note "## 8. the round-trip runs"
  local want
  if [ -n "$IDS_IN" ]; then want=$(grep -c -E '^[0-9a-f]{12}$' "$IDS_IN"); else want=39; fi
  note "workbooks per run: $want"
  STAMP=$(date -u +%Y-%m-%d)-$SHORT-0071p4-$NAME
  local spec tool label bin args out
  for spec in "emend host EMEND -" "ironcalc ironcalc IC roundtrip"; do
    read -r tool label bin args <<<"$spec"
    if same "$bin" EMEND; then bin=$EMEND_BIN; else bin=$IC_BIN; fi
    out=$CORPUS/runs/$STAMP-roundtrip-$tool
    [ ! -e "$out" ] || { bad "the run directory for $tool is new"; return 1; }
    if same "$args" -; then
      SHOW="scripts/passthrough-run.sh --label $label --passthrough <tool> --xlsx-diff <xlsx-diff> --corpus <corpus> --out $out --timeout $TIMEOUT --memory $MEMORY --libreoffice $LO_IMAGE --lo-timeout 600 [--ids <ids>]"
      run "$W/run-$tool" runner "$label" "$bin" "$out"
    else
      SHOW="scripts/passthrough-run.sh --label $label --passthrough <tool> --xlsx-diff <xlsx-diff> --corpus <corpus> --out $out --timeout $TIMEOUT --memory $MEMORY --libreoffice $LO_IMAGE --lo-timeout 600 [--ids <ids>] --tool-arg $args"
      run "$W/run-$tool" runner "$label" "$bin" "$out" --tool-arg "$args"
    fi
    must "the runner exits 0 for $tool and counts $want files" same "$RC:$(tail -n 1 "$W/run-$tool" | awk '{ print $2 }')" "0:$want" || return 1
    RUNS+=(--run "roundtrip:$tool:$label:$out")
  done
  if same "$MODE" dry; then
    note "## 8b. the negative controls (dry only): two stub tools, exit 101 and exit 2"
    printf '#!/bin/sh\nexit 101\n' >"$W/stub-panic"; printf '#!/bin/sh\nexit 2\n' >"$W/stub-error"; chmod +x "$W/stub-panic" "$W/stub-error"
    head -n 1 "$IDS_IN" >"$W/one-id"
    local kind
    for kind in panic error; do
      out=$CORPUS/runs/$STAMP-stub-$kind
      SHOW="scripts/passthrough-run.sh --label ironcalc --passthrough <stub exiting $kind> ... --out $out --ids <one id>"
      run "$W/run-stub-$kind" bash scripts/passthrough-run.sh --label ironcalc --passthrough "$W/stub-$kind" --xlsx-diff "$XD_BIN" --corpus "$CORPUS" --out "$out" --timeout "$TIMEOUT" --memory "$MEMORY" --ids "$W/one-id"
      must "the runner exits 0 over the stub" same "$RC" 0 || return 1
      NEG_RUNS+=(--run "stub-$kind:stub:ironcalc:$out")
    done
  fi
}

# One workbook's values: the exit status and reason, the wall seconds.
values_one() {
  local id=$1 input=$2 out=$RUN/values/$1.tsv start end rc
  start=$(date +%s.%N)
  (
    ulimit -v $((MEMORY * 1024)) || exit 125
    exec timeout --signal=KILL "$TIMEOUT" "$IC_BIN" "$input" "$out" values
  ) </dev/null >"$RUN/values/$id.stdout" 2>"$RUN/values/$id.stderr"
  rc=$?
  end=$(date +%s.%N)
  local why=-
  case "$rc" in
    0) why=- ;;
    2) why=refused ;;
    101) why=panic ;;
    137) why=timeout ;;
    *) why=crash ;;
  esac
  if ! same "$why" -; then printf '%s\n' "$why" >"$RUN/values/$id.unread"; fi
  printf '%s\t%s\t%s\t%s\t%s\n' "$id" "$rc" "$why" "$(awk -v a="$start" -v b="$end" 'BEGIN { printf "%.2f", b - a }')" "$([ -f "$out" ] && echo yes || echo no)"
}
s_values() {
  note "## 9. the ironcalc values, each of the 39 (ulimit -v $MEMORY MiB, timeout --signal=KILL $TIMEOUT s)"
  note "columns: id, exit status, unread reason (- for none), wall s, values file written"
  local id ext n=0
  : >"$W/values-runs"
  while IFS=$'\t' read -r id _ _ ext _; do
    [ "$id" = id ] && continue
    values_one "$id" "$CORPUS/corpus/$id.$ext" | tee -a "$W/values-runs"
    n=$((n + 1))
  done <"$CORPUS/manifest.tsv"
  must "the 39 workbooks were run" same "$n" 39 || return 1
  local written unread stray
  written=$(awk -F'\t' '$2 == 0 && $5 == "yes"' "$W/values-runs" | wc -l)
  unread=$(awk -F'\t' '$2 != 0 && $5 == "no"' "$W/values-runs" | wc -l)
  note "values files written: $written; unread: $unread (refused $(awk -F'\t' '$3 == "refused"' "$W/values-runs" | wc -l), panic $(awk -F'\t' '$3 == "panic"' "$W/values-runs" | wc -l), timeout $(awk -F'\t' '$3 == "timeout"' "$W/values-runs" | wc -l), crash $(awk -F'\t' '$3 == "crash"' "$W/values-runs" | wc -l))"
  must "each workbook has a values file when its exit is 0 and none otherwise" same "$((written + unread))" 39 || return 1
  note "each refused workbook: id, the call that failed and the error's variant (ruling B 3; the message is not printed)"
  : >"$W/refused-variants"
  local rid
  for rid in $(awk -F'\t' '$3 == "refused" { print $1 }' "$W/values-runs"); do
    printf '%s %s\n' "$rid" "$(sed -n 's/^error: \([a-z]*\): \([A-Za-z]*\)[(].*/\1 \2/p' "$RUN/values/$rid.stderr" | head -n 1)" | tee -a "$W/refused-variants"
  done
  must "each refused workbook has a call and a variant" same "$(awk 'NF == 3' "$W/refused-variants" | wc -l)" "$(awk -F'\t' '$3 == "refused"' "$W/values-runs" | wc -l)" || return 1
  printf 'error: import: Zip("planted message")\n' >"$W/variant-ctl"
  control "the same reading gives \"import Zip\" for a planted line, and nothing of its message" same "$(sed -n 's/^error: \([a-z]*\): \([A-Za-z]*\)[(].*/\1 \2/p' "$W/variant-ctl")" "import Zip" || return 1
  stray=$(find "$RUN/values" -name '*.part' | wc -l)
  note "partial files left by a stopped run (<id>.tsv.part): $stray"
  note "stderr bytes per unread workbook are kept in <run>/values, not printed"
}

s_whole() {
  note "## 10. the fresh emend-calc run, calc-survey --whole with the values sink on"
  WH=$RUN/whole.txt
  : >"$RUN/cells.tsv"
  SHOW="CALC_SURVEY_VALUES=<run>/emend-values CALC_SURVEY_CELLS=<run>/cells.tsv <target>/emend/release/calc-survey --whole <corpus>/corpus"
  quiet "$WH" env CALC_SURVEY_VALUES="$RUN/emend-values" CALC_SURVEY_CELLS="$RUN/cells.tsv" "$CS_BIN" --whole "$CORPUS/corpus"
  note "exit $RC; $(wc -l <"$WH") lines; stderr bytes $(wc -c <"$WH.err")"
  must "--whole exits 0 with nothing on stderr" same "$RC:$(wc -c <"$WH.err")" "0:0" || return 1
  grep -E $'^summary\t' "$WH"
  local ex al
  ex="$(tot "$WH" by.whole.excel.read) $(totsum "$WH" by.whole.excel.agree.) $(tot "$WH" by.whole.excel.differ) $(tot "$WH" by.whole.excel.kept) $(totsum "$WH" by.whole.excel.refused.) $(tot "$WH" by.whole.excel.stale)"
  al="$(tot "$WH" whole.read) $(totsum "$WH" whole.agree.) $(tot "$WH" whole.differ)"
  note "written by Excel (read agree differ kept refused stale): $ex"
  note "all (read agree differ): $al"
  must "ruling A 3: the Excel-written counts are records/logs/m11p6-p4/README.md's (1640 1633 3 2 2 0)" same "$ex" "1640 1633 3 2 2 0" || return 1
  must "ruling A 3: the counts over all are records/logs/m11p6-p4/README.md's (263528 263043 175)" same "$al" "263528 263043 175" || return 1
  local files
  files=$(find "$RUN/emend-values" -name '*.tsv' | wc -l)
  note "emend-values files written by the sink: $files"
  must "the sink wrote one file per workbook read ($(tot "$WH" workbook.read))" same "$files" "$(tot "$WH" workbook.read)" || return 1
}

s_controls() {
  note "## 11. the controls"
  note "### control 1: --values over emend-calc's own values gives --whole's agree, differ and read"
  local C1=$RUN/control-1.txt
  SHOW="<target>/emend/release/calc-survey --values <corpus>/corpus <run>/emend-values"
  quiet "$C1" "$CS_BIN" --values "$CORPUS/corpus" "$RUN/emend-values"
  note "exit $RC; stderr bytes $(wc -c <"$C1.err")"
  grep -E $'^summary\t' "$C1"
  must "--values exits 0 over emend-values" same "$RC:$(wc -c <"$C1.err")" "0:0" || return 1
  note "totals: read $(tot "$C1" values.read) agree $(totsum "$C1" values.agree.) differ $(tot "$C1" values.differ) absent $(tot "$C1" values.absent) unread $(totsum "$C1" values.unread.)"
  must "control 1 total: agree = whole's agree ($(totsum "$WH" whole.agree.))" same "$(totsum "$C1" values.agree.)" "$(totsum "$WH" whole.agree.)" || return 1
  must "control 1 total: differ = whole's differ ($(tot "$WH" whole.differ))" same "$(tot "$C1" values.differ)" "$(tot "$WH" whole.differ)" || return 1
  must "control 1 total: read = whole's read ($(tot "$WH" whole.read))" same "$(tot "$C1" values.read)" "$(tot "$WH" whole.read)" || return 1
  local k
  for k in agree differ read; do
    case "$k" in
      agree) persum "$C1" values.agree. >"$W/c1-$k"; persum "$WH" whole.agree. >"$W/wh-$k" ;;
      *) per "$C1" "values.$k" >"$W/c1-$k"; per "$WH" "whole.$k" >"$W/wh-$k" ;;
    esac
    note "control 1 per workbook $k: $(wc -l <"$W/c1-$k") workbooks with a count; equal lines $(comm -12 "$W/c1-$k" "$W/wh-$k" | wc -l) of $(wc -l <"$W/wh-$k")"
    must "control 1 per workbook: $k equals whole's for every workbook" cmp -s "$W/c1-$k" "$W/wh-$k" || return 1
  done
  note "control 1's input: the splits of differ for emend-calc's own values (ruling B 2)"
  grep -E $'^total\tvalues\\.differ\\.' "$C1" | awk -F'\t' '$3 != 0'
  must "the splits add up for emend-calc's values (summary differ_splits_add_up yes)" same "$(grep -c -x -F $'summary\tdiffer_splits_add_up\tyes' "$C1")" 1 || return 1
  printf '000000000001 5\n' >"$W/c1-ctl"
  control "the same comparison sees a planted per-workbook line" not cmp -s "$W/c1-ctl" "$W/wh-read" || return 1

  note "### control 2: a planted wrong value moves exactly one cell from agree to differ"
  local pick
  pick=$(python3 -I -B - "$CORPUS/manifest.tsv" "$RUN/cells.tsv" "$RUN/emend-values" "$RUN/ctl2" <<'PYEOF'
import os, sys
manifest, cells, values, out = sys.argv[1:5]
ids = [l.split("\t")[0] for l in open(manifest).read().splitlines()[1:]]
agree = {}
for l in open(cells).read().splitlines():
    f = l.split("\t")
    if f[0] == "whole" and f[6] == "agree.same_double":
        agree.setdefault(f[1], set()).add((f[3], int(f[4]), int(f[5])))
for i in ids:
    path = os.path.join(values, i + ".tsv")
    if i not in agree or not os.path.exists(path):
        continue
    lines = open(path).read().splitlines()
    hashes = {}
    for l in lines:
        f = l.split("\t")
        if f[0] == "sheet":
            hashes[f[1]] = f[2]
    for n, l in enumerate(lines):
        f = l.split("\t")
        if f[0] == "sheet" or f[3] != "number":
            continue
        if (hashes[f[0]], int(f[1]), int(f[2])) in agree[i]:
            x = float(f[4])
            f[4] = repr(x + max(1.0, abs(x)))
            lines[n] = "\t".join(f)
            os.makedirs(os.path.join(out, "v"), exist_ok=True)
            os.makedirs(os.path.join(out, "c"), exist_ok=True)
            open(os.path.join(out, "v", i + ".tsv"), "w").write("\n".join(lines) + "\n")
            print(i)
            sys.exit(0)
sys.exit(1)
PYEOF
)
  must "a workbook with an agreeing number cell was found and one copy planted" [ -n "$pick" ] || return 1
  note "planted: the first agreeing number line (by the cell sink) of the first such workbook in the manifest's order, id $pick"
  local ext; ext=$(awk -F'\t' -v i="$pick" '$1 == i { print $4 }' "$CORPUS/manifest.tsv")
  ln -s "$CORPUS/corpus/$pick.$ext" "$RUN/ctl2/c/$pick.$ext"
  mkdir -p "$RUN/ctl2/u"; cp "$RUN/emend-values/$pick.tsv" "$RUN/ctl2/u/$pick.tsv"
  local A=$RUN/ctl2/unplanted.txt B=$RUN/ctl2/planted.txt
  SHOW="calc-survey --values <run>/ctl2/c <run>/ctl2/u  (the unplanted copy)"
  quiet "$A" "$CS_BIN" --values "$RUN/ctl2/c" "$RUN/ctl2/u"
  must "--values exits 0 over the unplanted copy" same "$RC" 0 || return 1
  SHOW="calc-survey --values <run>/ctl2/c <run>/ctl2/v  (the planted copy)"
  quiet "$B" "$CS_BIN" --values "$RUN/ctl2/c" "$RUN/ctl2/v"
  must "--values exits 0 over the planted copy" same "$RC" 0 || return 1
  local ua pa ud pd
  ua=$(totsum "$A" values.agree.); pa=$(totsum "$B" values.agree.); ud=$(tot "$A" values.differ); pd=$(tot "$B" values.differ)
  note "unplanted: agree $ua differ $ud; planted: agree $pa differ $pd"
  must "control 2: agree falls by 1 and differ rises by 1" same "$((ua - pa)):$((pd - ud))" "1:1" || return 1
  grep -E $'^total\t' "$A" | grep -v -E $'\tvalues\\.(agree|differ)|\tby\\.values\\.[a-z]+\\.(agree|differ)' >"$W/c2-a"
  grep -E $'^total\t' "$B" | grep -v -E $'\tvalues\\.(agree|differ)|\tby\\.values\\.[a-z]+\\.(agree|differ)' >"$W/c2-b"
  must "control 2: every other total is unchanged" cmp -s "$W/c2-a" "$W/c2-b" || return 1

  note "### control 3: the fictional recalc-control-1"
  mkdir -p "$RUN/ctl3/c" "$RUN/ctl3/v"
  cp tools/calc-survey/tests/fixtures/recalc-control-1.xlsx "$RUN/ctl3/c/000000000001.xlsx"
  note "fixture sha256 $(sha_of tools/calc-survey/tests/fixtures/recalc-control-1.xlsx), copied as 000000000001.xlsx"
  SHOW="<target>/ironcalc/release/ironcalc-compare <run>/ctl3/c/000000000001.xlsx <run>/ctl3/v/000000000001.tsv values"
  run "$W/ctl3-ic" "$IC_BIN" "$RUN/ctl3/c/000000000001.xlsx" "$RUN/ctl3/v/000000000001.tsv" values
  must "ironcalc-compare exits 0 on the control" same "$RC" 0 || return 1
  SHOW="cat <run>/ctl3/v/000000000001.tsv  (fictional, ruling A 1)"
  run "$W/ctl3-file" cat "$RUN/ctl3/v/000000000001.tsv"
  must "control 3: the values file holds the number 6 for the formula cell (B1: row 1, column 2)" same "$(grep -c -x -F $'0\t1\t2\tnumber\t6' "$W/ctl3-file")" 1 || return 1
  local C3=$RUN/ctl3/values.txt
  SHOW="calc-survey --values <run>/ctl3/c <run>/ctl3/v"
  quiet "$C3" "$CS_BIN" --values "$RUN/ctl3/c" "$RUN/ctl3/v"
  local got="$(tot "$C3" values.read) $(totsum "$C3" values.agree.) $(tot "$C3" values.differ) $(tot "$C3" values.absent)"
  note "read agree differ absent: $got"
  must "control 3: 1 read, 0 agree, 1 differ, 0 absent" same "$RC:$got" "0:1 0 1 0" || return 1
}

s_compare() {
  note "## 12. the comparison: calc-survey --values over ironcalc's values"
  IC=$RUN/ironcalc-values.txt
  SHOW="<target>/emend/release/calc-survey --values <corpus>/corpus <run>/values"
  quiet "$IC" "$CS_BIN" --values "$CORPUS/corpus" "$RUN/values"
  note "exit $RC; stderr bytes $(wc -c <"$IC.err")"
  grep -E $'^summary\t' "$IC"
  must "--values exits 0 over ironcalc's values" same "$RC:$(wc -c <"$IC.err")" "0:0" || return 1
  per "$IC" values.read >"$W/ic-read"
  must "the cell set is --whole's: read equal for every workbook" cmp -s "$W/ic-read" "$W/wh-read" || return 1
  local p
  for p in excel all; do
    if same "$p" excel; then
      note "written by Excel: read $(tot "$IC" by.values.excel.read) agree $(totsum "$IC" by.values.excel.agree.) differ $(tot "$IC" by.values.excel.differ) absent $(tot "$IC" by.values.excel.absent) unread $(totsum "$IC" by.values.excel.unread.)"
    else
      note "all: read $(tot "$IC" values.read) agree $(totsum "$IC" values.agree.) differ $(tot "$IC" values.differ) absent $(tot "$IC" values.absent) unread $(totsum "$IC" values.unread.)"
    fi
  done
  grep -E $'^total\tvalues\\.(differ\\.|extra|unread\\.)' "$IC" | awk -F'\t' '$3 != 0 || $2 !~ /^values\.differ\.(types|root\.fn)\./'
  note "the splits over the workbooks Excel wrote (nonzero):"
  grep -E $'^total\tby\\.values\\.excel\\.differ\\.' "$IC" | awk -F'\t' '$3 != 0'
  must "the splits add up for ironcalc's values (summary differ_splits_add_up yes)" same "$(grep -c -x -F $'summary\tdiffer_splits_add_up\tyes' "$IC")" 1 || return 1
  must "the classes add up: read = agree + differ + absent + unread" same "$(tot "$IC" values.read)" "$(( $(totsum "$IC" values.agree.) + $(tot "$IC" values.differ) + $(tot "$IC" values.absent) + $(totsum "$IC" values.unread.) ))" || return 1
  must "the unread reasons match step 9's exits" same "$(tot "$IC" values.unread.missing)" 0 || return 1
}

name_hits() {
  python3 -I -B - "$CORPUS/manifest.tsv" "$1" "$REPO/scripts/compare-ironcalc-record.py" "$SELF" <<'PYEOF'
import sys
names = set()
for line in open(sys.argv[1], encoding="utf-8").read().splitlines()[1:]:
    cells = line.split("\t")
    for stem in (cells[10], cells[10].rsplit(".", 1)[0]):
        if len(stem) >= 4:
            names.add(stem)
text = open(sys.argv[2], encoding="utf-8").read()
own = open(sys.argv[3], encoding="utf-8").read() + open(sys.argv[4], encoding="utf-8").read()
found = [n for n in names if n in text]
left = [n for n in found if n in own]
print("%d %d" % (len(found) - len(left), len(left)))
PYEOF
}
s_record() {
  note "## 13. the record"
  python3 -I -B -c 'import sys; print("\n".join(l.split("\t")[0] for l in open(sys.argv[1]).read().splitlines()[1:]))' "$M6P6_RUN/summary.host.tsv" >"$W/m6p6-ids"
  note "ids in the m6p6 emend roundtrip run: $(wc -l <"$W/m6p6-ids")"
  must "that run holds the 27 workbooks" same "$(wc -l <"$W/m6p6-ids")" 27 || return 1
  local sub_ids=$IDS_IN
  if same "$MODE" dryvalues; then sub_ids=$P/dry-ids.txt; fi
  if [ -n "$sub_ids" ]; then grep -x -F -f "$sub_ids" "$W/m6p6-ids" >"$W/subset" || true; else cp "$W/m6p6-ids" "$W/subset"; fi
  note "subset ids among this run's workbooks: $(wc -l <"$W/subset")"
  {
    printf 'mode\t%s, every step over all 39 workbooks, for the documents of 0.4.0 (specs/0071 ruling X 2)\n' "$MODE"
    printf 'commit (the phase HEAD)\t%s\n' "$HEAD_SHA"
    printf 'ironcalc\t%s, pinned exactly (=%s); crates.io at the run: newest stable %s, newest of any kind %s\n' "$IC_WANT" "$IC_WANT" "$IC_STABLE" "$IC_NEWEST"
    printf 'tools/ironcalc-compare/Cargo.lock sha256\t%s\n' "$PROG_LOCK"
    printf 'tools/ironcalc-compare/Cargo.toml sha256\t%s\n' "$PROG_TOML"
    printf 'tools/ironcalc-compare/src/main.rs sha256\t%s\n' "$PROG_MAIN"
    printf 'root Cargo.lock sha256\t%s, equal to commit %s, the last of specs/0071 P4 that touches crates/\n' "$ROOT_LOCK" "${BASE:0:7}"
    printf 'import arguments\tlocale "en", time zone "UTC", language "en" (ironcalc::import::load_from_xlsx); both in ironcalc'"'"'s lists at the run\n'
    printf 'round trip\tload_from_xlsx then save_to_xlsx; no evaluation call\n'
    printf 'values\tload_from_xlsx, Model::evaluate once, each cell get_cell_formula gives\n'
    printf 'run day (UTC), the day ironcalc read for TODAY and NOW\t%s\n' "$(date -u +%Y-%m-%d)"
    printf 'settings\ttimeout %s s and memory %s MiB for the round trips and the values runs; host, LibreOffice image %s, lo-timeout 600 s\n' "$TIMEOUT" "$MEMORY" "$LO_IMAGE"
    printf 'emend-calc\tcalc-survey --whole at the phase HEAD, fresh\n'
    printf 'refused workbooks (id, the call, the error variant ironcalc returned; ruling B 3)\t%s\n' "$(tr '\n' ';' <"$W/refused-variants" | sed 's/;$//; s/;/; /g')"
    printf 'rustc\t%s\n' "$RUSTC"
    printf 'C in the build\tcc is in the tree only as a build dependency of iana-time-zone-haiku, for the Haiku target; not in this host build tree, and no Compiling line of the build names cc\n'
    printf 'workbooks\t%s per round-trip run, 39 for the values; the second round-trip totals over %s of the 27 ids of records/compare-m6p6-2026-10-24-d88f735.md\n' "$(if [ -f "$W/run-emend" ]; then tail -n 1 "$W/run-emend" | awk '{ print $2 }'; else echo "d1's 4 (dryvalues)"; fi)" "$(wc -l <"$W/subset")"
  } >"$W/facts"
  local RECORD=$RUN/compare-ironcalc-$(date -u +%Y-%m-%d)-$SHORT.md
  SHOW="python3 -I -B scripts/compare-ironcalc-record.py --facts w/facts --licences w/licences.tsv --subset w/subset --values <run>/ironcalc-values.txt --whole <run>/whole.txt <the two runs> > <run>/$(basename "$RECORD")"
  run "$W/gen" python3 -I -B scripts/compare-ironcalc-record.py --facts "$W/facts" --licences "$W/licences.tsv" --subset "$W/subset" --values "$IC" --whole "$WH" --emend-values "$RUN/control-1.txt" "${RUNS[@]}"
  must "the record generator exits 0" same "$RC" 0 || return 1
  cp "$W/gen" "$RECORD"
  note "record $(basename "$RECORD"): $(wc -l <"$RECORD") lines, sha256 $(sha_of "$RECORD")"
  must "the record holds no byte outside ASCII" same "$(LC_ALL=C grep -c -P '[^\x00-\x7f]' "$RECORD")" 0 || return 1
  must "the record holds no home path" same "$(grep -c -F -e "$HOME" -e /home/ "$RECORD")" 0 || return 1
  must "the record holds no values-file line" same "$(value_lines "$RECORD")" 0 || return 1
  must "the record holds no percent sign (ruling B 6)" same "$(grep -c -F '%' "$RECORD")" 0 || return 1
  control "the same count finds control 3's values file's two lines" same "$(value_lines "$RUN/ctl3/v/000000000001.tsv")" 2 || return 1
  local hits; hits=$(name_hits "$RECORD")
  note "manifest original names in the record (found outside the scripts' own text, left out as in it): $hits"
  must "the record holds none of the manifest's original names outside the scripts' own text" same "${hits%% *}" 0 || return 1
  python3 -I -B -c 'import sys; print("x%sy" % max((l.split("\t")[10] for l in open(sys.argv[1]).read().splitlines()[1:]), key=len))' "$CORPUS/manifest.tsv" >"$W/name-ctl"
  local ctl; ctl=$(name_hits "$W/name-ctl")
  note "a planted file holding the longest original name reads: $ctl"
  name_ctl_ok() { [ "${ctl%% *}" -ge 1 ]; }
  control "the same count finds the planted name (counts printed, never the name)" name_ctl_ok || return 1
  if same "$MODE" dry; then
    printf 'kind\tnegative control\n' >"$W/neg-facts"
    head -n 1 "$IDS_IN" >"$W/neg-subset"
    SHOW="python3 -I -B scripts/compare-ironcalc-record.py <the two stub runs> > w/neg-record.md"
    run "$W/neg-gen" python3 -I -B scripts/compare-ironcalc-record.py --facts "$W/neg-facts" --licences "$W/licences.tsv" --subset "$W/neg-subset" --values "$IC" --whole "$WH" --emend-values "$RUN/control-1.txt" "${NEG_RUNS[@]}"
    cp "$W/neg-gen" "$W/neg-record.md"
    local p e
    p=$(grep -m 1 -E '^\| stub-panic \| stub \| ironcalc \| 1 \|' "$W/neg-record.md" | awk -F' \\| ' '{ print $5 " " $6 " " $8 }')
    e=$(grep -m 1 -E '^\| stub-error \| stub \| ironcalc \| 1 \|' "$W/neg-record.md" | awk -F' \\| ' '{ print $5 " " $6 " " $8 }')
    note "the stub rows read (ok error panic): panic stub $p; error stub $e"
    control "the record counts the exit-101 stub as panic 1 and the exit-2 stub as error 1" same "$p|$e" "0 0 1|0 1 0" || return 1
  fi
}

main() {
  note "## M12 part 4 P4, the ironcalc comparison again (specs/0071 ruling X 2)"
  note "mode $MODE; run $NAME; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "roots: <phase> the directory IC_DIR; <run> <phase>/$NAME; <corpus> <home>/emend-testing; <repo> the repository"
  run "$W/self" sha256sum "$SELF"
  local s
  local steps="s_env s_commit s_workspace s_version s_licences s_space s_build s_runs s_values s_whole s_controls s_compare s_record"
  if same "$MODE" dryvalues; then
    steps=${steps/ s_runs/}
    RUNS=(--run "roundtrip:emend:host:$CORPUS/runs/$D1_STAMP-roundtrip-emend" --run "roundtrip:ironcalc:ironcalc:$CORPUS/runs/$D1_STAMP-roundtrip-ironcalc")
    note "dryvalues: no round trip; the record draft takes d1's two run directories, $D1_STAMP-roundtrip-emend and -ironcalc"
  fi
  for s in $steps; do
    if ! "$s"; then note "STOP: $s found a check not as expected; no later step runs but the summary and the target removal"; STOPS=$((STOPS + 1)); break; fi
  done
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "STOP lines: $STOPS"
  note "values-file lines in this log so far, control 3's two fictional lines among them: $(value_lines "$RUN/run.log")"
  note "## 14. the target"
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
  sed -u -e "s#$CORPUS#<corpus>#g" -e "s#$RUN#<run>#g" -e "s#$P#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
