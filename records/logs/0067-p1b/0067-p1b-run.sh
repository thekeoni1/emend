#!/usr/bin/env bash
# specs/0067-ironcalc-comparison.md P1b: the office_oxide measurement
# (Amendment 1, planning's ruling D). A copy of
# records/logs/0059-p1/0059-p1-run.sh with the tool, the paths and the
# version changed; step 5 adds a check over the whole tree for every target
# and that office_oxide has no build script; step 8 adds each refused
# workbook's call and error variant (as specs/0067 ruling B 3), nothing of
# its message.
#
# Usage: bash 0067-p1b-run.sh dry <dN> <ids file>
#        bash 0067-p1b-run.sh logged
# The run directory is <phase>/<dN> or <phase>/logged and must not exist; the
# log is <run>/run.log. The corpus runs go to <corpus>/runs/<date>-<short>-0067-<name>-<op>-<tool>,
# where every workbook's output stays (corpus rules). dry runs the ids of the
# ids file and the negative controls; logged runs all 39 workbooks of the
# manifest and is made once, after planning's word.
#
# Steps, each a check that prints "as-expected" or "no"; a "no" in steps 1 to
# 7 prints STOP and no later step runs but the summary and the target removal:
#  1. the environment: ANTHROPIC_API_KEY unset; the working tree clean.
#  2. the commit: HEAD descends from the ruling D doc commit; crates/ and the
#     root Cargo.lock unchanged since it (diff empty, sha256 equal), with a
#     control that the same diff check sees a change of Cargo.lock.
#  3. the root workspace: no package office_oxide or office-oxide-roundtrip in
#     its metadata, and the root exclude names the program; the program's own
#     metadata names both (control).
#  4. the version: crates.io's newest stable and newest versions of
#     office_oxide, read now; the manifest's pin and the program's lock
#     file name OO_WANT; the lock file's sha256.
#  5. the licences: every package of the program's lock file, every target,
#     with its licence; each must allow a licence of CLAUDE.md's permissive
#     list (MIT, Apache-2.0, BSD, Zlib, Unicode); the host build tree holds
#     no cc, cmake or bindgen, nor does the whole tree for any target;
#     office_oxide has no build script. Controls on planted expressions.
#  6. free space: at least 40 GB on the file system of the phase directory
#     (specs/0058 ruling E 3).
#  7. the builds, into <run>/target: the program (release, --locked,
#     --offline), whose Compiling lines name no cc; emend-copy and xlsx-diff
#     at HEAD (release, --locked); the root Cargo.lock and the tree unchanged
#     after them.
#  8. the runs: scripts/passthrough-run.sh, timeout 600 s, memory 4096 MiB,
#     LibreOffice image LO_IMAGE with lo-timeout 600 s, host: emend roundtrip
#     (emend-copy), emend edit (emend-copy --edit-sample), office_oxide
#     roundtrip, office_oxide edit; each exits 0 and counts every id given.
#     A refusal, panic or timeout of a tool is a counted result. Each
#     office_oxide error: its id, call and error variant, with a control.
#  9. dry only: the negative controls, two stub tools run by the runner as
#     label office-oxide over one id, which exit 101 and 2: counted panic 1 and
#     error 1 in the record's totals.
# 10. the record: scripts/compare-office-oxide-record.py over the four runs, the 27
#     ids of records/compare-m6p6-2026-10-24-d88f735.md (read from that
#     comparison's emend roundtrip run directory), the facts and the
#     licences; it holds no byte outside ASCII, no home path and none of the
#     manifest's original names (a count, never a name).
# 11. last, after the summary's figures: <run>/target removed by
#     rm -r "${TARGET:?}", its size printed first.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 RUSTUP_AUTO_INSTALL=0 CARGO_TERM_COLOR=never

MODE=${1:-}
case "$MODE" in
  dry) [ "$#" -eq 3 ] || { echo "usage: dry <dN> <ids file>" >&2; exit 2; }; NAME=$2; IDS_IN=$3 ;;
  logged) [ "$#" -eq 1 ] || { echo "usage: logged" >&2; exit 2; }; NAME=logged; IDS_IN="" ;;
  *) echo "usage: 0067-p1b-run.sh dry <dN> <ids file> | logged" >&2; exit 2 ;;
esac
for t in git cargo python3 curl sha256sum awk sed grep sort wc df du date tee cut tr bash podman timeout; do
  command -v "$t" >/dev/null 2>&1 || { echo "missing tool $t" >&2; exit 2; }
done
readonly P=$HOME/.cache/emend-build/0067-p1b
readonly REPO=$HOME/emend
readonly CORPUS=$HOME/emend-testing
readonly RUN=$P/$NAME
readonly TARGET=$RUN/target
readonly BASE=839c78a492fdd975212f1cebe06cfae31df19c5a
readonly OO_WANT=0.1.17
readonly LO_IMAGE=localhost/emend-lo:25.2.3-2-deb13u6
readonly M6P6_RUN=$CORPUS/runs/2026-10-24-d88f735-roundtrip
readonly UA=emend-verify
SELF=$(readlink -f "$0")
[[ "$NAME" =~ ^(d[0-9]+|logged)$ ]] || { echo "the run name is dN or logged" >&2; exit 2; }
[ ! -e "$RUN" ] || { echo "the run directory exists; each run takes a new one" >&2; exit 2; }
if [ "$MODE" = dry ]; then [ -f "$IDS_IN" ] || { echo "the ids file does not exist" >&2; exit 2; }; fi
[ -f "$CORPUS/manifest.tsv" ] && [ -d "$CORPUS/corpus" ] || { echo "the corpus is not at <home>/emend-testing" >&2; exit 2; }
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
SHOW=""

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
  must "HEAD descends from the ruling D doc commit $BASE" same "$RC" 0 || return 1
  SHOW="git diff --stat $BASE HEAD -- crates Cargo.lock"
  run "$W/diff-core" git diff --stat "$BASE" HEAD -- crates Cargo.lock
  must "crates/ and the root Cargo.lock are unchanged since the doc commit" same "$RC:$(wc -c <"$W/diff-core")" "0:0" || return 1
  local before now
  before=$(git show "$BASE:Cargo.lock" | sha256sum | cut -d' ' -f1); now=$(sha_of Cargo.lock)
  ROOT_LOCK=$now
  note "the root Cargo.lock: at the doc commit $before; in the tree $now"
  must "the root Cargo.lock's sha256 is the doc commit's" same "$before" "$now" || return 1
  local changed
  changed=$(git log -1 --format=%H "$BASE" -- Cargo.lock)
  SHOW="git diff --stat $changed^ $changed -- Cargo.lock"
  run "$W/diff-ctl" git diff --stat "$changed^" "$changed" -- Cargo.lock
  control "the same diff check sees the last commit that changed Cargo.lock ($changed)" not same "$RC:$(wc -c <"$W/diff-ctl")" "0:0" || return 1
}

meta_names() { python3 -I -B -c 'import json,sys; m=json.load(sys.stdin); print("\n".join(sorted({p["name"] for p in m["packages"]})))'; }
root_meta() { cargo metadata --format-version 1 --locked --offline 2>/dev/null | meta_names; }
prog_meta() { (cd tools/office-oxide-roundtrip && cargo metadata --format-version 1 --locked --offline 2>/dev/null) | meta_names; }
s_workspace() {
  note "## 3. the root workspace holds no office_oxide package"
  SHOW="cargo metadata --format-version 1 --locked --offline | <package names>"
  run "$W/root-names" root_meta
  note "root workspace packages, members and dependencies: $(wc -l <"$W/root-names")"
  must "the root metadata reads" same "$RC" 0 || return 1
  must "no package office_oxide or office-oxide-roundtrip in the root workspace's metadata" same "$(grep -c -x -E 'office_oxide|office-oxide-roundtrip' "$W/root-names")" 0 || return 1
  must "the root manifest's exclude names tools/office-oxide-roundtrip" same "$(grep -c -E '^exclude = .*"tools/office-oxide-roundtrip"' Cargo.toml)" 1 || return 1
  SHOW="(cd tools/office-oxide-roundtrip && cargo metadata --format-version 1 --locked --offline) | <package names>"
  run "$W/prog-names" prog_meta
  control "the same reader finds office_oxide and office-oxide-roundtrip in the program's own metadata" same "$RC:$(grep -c -x -E 'office_oxide|office-oxide-roundtrip' "$W/prog-names")" "0:2" || return 1
}

api_versions() {
  curl -q -sS --fail --proto =https --tlsv1.2 --max-time 60 -A "$UA" https://crates.io/api/v1/crates/office_oxide |
    python3 -I -B -c 'import json,sys; c=json.load(sys.stdin)["crate"]; print("max_stable_version %s" % c.get("max_stable_version")); print("max_version %s" % c.get("max_version"))'
}
s_version() {
  note "## 4. the office_oxide version"
  SHOW="curl -q -sS --fail -A $UA https://crates.io/api/v1/crates/office_oxide | <max_stable_version, max_version>"
  run "$W/api" api_versions
  must "crates.io answers" same "$RC:$(wc -l <"$W/api")" "0:2" || return 1
  OO_STABLE=$(awk '$1 == "max_stable_version" { print $2 }' "$W/api"); OO_NEWEST=$(awk '$1 == "max_version" { print $2 }' "$W/api")
  must "the newest stable version is $OO_WANT" same "$OO_STABLE" "$OO_WANT" || return 1
  note "the newest version of any kind: $OO_NEWEST"
  run "$W/pin" grep -n -F 'office_oxide = ' tools/office-oxide-roundtrip/Cargo.toml
  must "the program's manifest pins office_oxide = \"=$OO_WANT\"" same "$(sed 's/^[0-9]*://' "$W/pin")" "office_oxide = \"=$OO_WANT\"" || return 1
  lock_ver() { awk '$0 == "name = \"office_oxide\"" { getline; print; exit }' "$1"; }
  must "the program's lock file names office_oxide $OO_WANT" same "$(lock_ver tools/office-oxide-roundtrip/Cargo.lock)" "version = \"$OO_WANT\"" || return 1
  printf 'name = "office_oxide"\nversion = "0.1.16"\n' >"$W/lock-ctl"
  control "the same reading refuses a planted lock naming 0.1.16" not same "$(lock_ver "$W/lock-ctl")" "version = \"$OO_WANT\"" || return 1
  PROG_LOCK=$(sha_of tools/office-oxide-roundtrip/Cargo.lock); PROG_MAIN=$(sha_of tools/office-oxide-roundtrip/src/main.rs); PROG_TOML=$(sha_of tools/office-oxide-roundtrip/Cargo.toml)
  note "tools/office-oxide-roundtrip: Cargo.lock $PROG_LOCK; Cargo.toml $PROG_TOML; src/main.rs $PROG_MAIN"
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
    if p["id"] not in ids or p["name"] == "office-oxide-roundtrip":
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
prog_meta_full() { (cd tools/office-oxide-roundtrip && cargo metadata --format-version 1 --locked --offline 2>/dev/null) >"$W/meta.json"; }
prog_host_tree() { (cd tools/office-oxide-roundtrip && cargo tree --locked --offline -e normal,build --prefix none 2>/dev/null) | sort -u; }
s_licences() {
  note "## 5. the licences of the program's whole dependency tree, and C in the build"
  SHOW="(cd tools/office-oxide-roundtrip && cargo metadata --format-version 1 --locked --offline) >w/meta.json"
  run "$W/meta.out" prog_meta_full
  must "the program's metadata is read" same "$RC" 0 || return 1
  SHOW="(cd tools/office-oxide-roundtrip && cargo tree --locked --offline -e normal,build --prefix none) | sort -u"
  run "$W/host-tree" prog_host_tree
  must "the program's host build tree is read" same "$RC" 0 || return 1
  SHOW="python3 -I -B w/licence.py tree w/meta.json w/host-tree w/licences.tsv"
  run "$W/licence.out" python3 -I -B "$W/licence.py" tree "$W/meta.json" "$W/host-tree" "$W/licences.tsv"
  SHOW="cat w/licences.tsv  (package, version, licence, in this host's build tree)"
  run "$W/licences.show" cat "$W/licences.tsv"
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
  local c_all
  c_all=$(awk -F'\t' '$1 == "cc" || $1 == "cmake" || $1 == "bindgen" { print $1 " " $2 " (host " $4 ")" }' "$W/licences.tsv" | tr '\n' ' ')
  note "in the whole tree for every target: ${c_all:-none}"
  must "the whole tree for every target holds no cc, cmake or bindgen (ruling D 4)" same "$c_all" "" || return 1
  local oo_build
  oo_build=$(python3 -I -B -c 'import json,sys; m=json.load(open(sys.argv[1])); print(sum(1 for p in m["packages"] if p["name"] == "office_oxide" for t in p["targets"] if "custom-build" in t["kind"]))' "$W/meta.json")
  note "office_oxide build-script targets: $oo_build"
  must "office_oxide has no build script" same "$oo_build" 0 || return 1
  printf 'cc v1.14.0\nquick-xml v0.42.0\n' >"$W/tree-ctl"
  control "the same reading finds cc in a planted tree" same "$(awk '$1 == "cc" || $1 == "cmake" || $1 == "bindgen" { print $1 }' "$W/tree-ctl")" cc || return 1
}

s_space() {
  note "## 6. free space (specs/0058 ruling E 3)"
  SHOW="df -BG --output=avail <phase>"
  run "$W/df" df -BG --output=avail "$P"
  local gb
  gb=$(tail -n 1 "$W/df" | tr -dc '0-9')
  note "free: $gb GB"
  must "at least 40 GB free" [ "${gb:-0}" -ge 40 ] || return 1
}

build_prog() { (cd tools/office-oxide-roundtrip && CARGO_TARGET_DIR=$TARGET/oo cargo build --release --locked --offline); }
build_emend() { CARGO_TARGET_DIR=$TARGET/emend cargo build --release --locked --offline -p emend-copy -p xlsx-diff; }
s_build() {
  note "## 7. the builds, into <run>/target"
  run "$W/build-prog" build_prog
  must "the program builds" same "$RC" 0 || return 1
  note "crates compiled: $(grep -c '^   Compiling ' "$W/build-prog")"
  must "no Compiling line names cc, cmake or bindgen" same "$(grep -c -E '^   Compiling (cc|cmake|bindgen) ' "$W/build-prog")" 0 || return 1
  printf '   Compiling cc v1.14.0\n' >"$W/build-ctl"
  control "the same count finds a planted Compiling cc line" same "$(grep -c -E '^   Compiling (cc|cmake|bindgen) ' "$W/build-ctl")" 1 || return 1
  OO_BIN=$TARGET/oo/release/office-oxide-roundtrip
  run "$W/build-emend" build_emend
  must "emend-copy and xlsx-diff build at HEAD" same "$RC" 0 || return 1
  EMEND_BIN=$TARGET/emend/release/emend-copy; XD_BIN=$TARGET/emend/release/xlsx-diff
  bins_ok() { [ -x "$OO_BIN" ] && [ -x "$EMEND_BIN" ] && [ -x "$XD_BIN" ]; }
  must "the three binaries are there" bins_ok || return 1
  note "sha256: office-oxide-roundtrip $(sha_of "$OO_BIN"); emend-copy $(sha_of "$EMEND_BIN"); xlsx-diff $(sha_of "$XD_BIN")"
  must "the root Cargo.lock is unchanged after the builds" same "$(sha_of Cargo.lock)" "$ROOT_LOCK" || return 1
  run "$W/status-build" git status --porcelain
  must "the tree is clean after the builds" same "$RC:$(wc -c <"$W/status-build")" "0:0" || return 1
  run "$W/rustc" rustc --version
  RUSTC=$(cat "$W/rustc")
}

RUNS=()
runner() {
  local op=$1 tool=$2 label=$3 bin=$4 out=$5; shift 5
  local ids=()
  [ -n "$IDS_IN" ] && ids=(--ids "$IDS_IN")
  bash scripts/passthrough-run.sh --label "$label" --passthrough "$bin" --xlsx-diff "$XD_BIN" --corpus "$CORPUS" \
    --out "$out" --timeout 600 --memory 4096 --libreoffice "$LO_IMAGE" --lo-timeout 600 ${ids[@]+"${ids[@]}"} "$@"
}
s_runs() {
  note "## 8. the runs"
  local want
  if [ -n "$IDS_IN" ]; then want=$(grep -c -E '^[0-9a-f]{12}$' "$IDS_IN"); else want=39; fi
  note "workbooks per run: $want"
  local stamp; stamp=$(date -u +%Y-%m-%d)-$SHORT-0067-$NAME
  local spec op tool label bin args out
  for spec in "roundtrip emend host EMEND -" "edit emend host EMEND --edit-sample" "roundtrip office_oxide office-oxide OO roundtrip" "edit office_oxide office-oxide OO edit"; do
    read -r op tool label bin args <<<"$spec"
    if same "$bin" EMEND; then bin=$EMEND_BIN; else bin=$OO_BIN; fi
    out=$CORPUS/runs/$stamp-$op-$tool
    [ ! -e "$out" ] || { bad "the run directory for $op $tool is new"; return 1; }
    if same "$args" -; then
      SHOW="scripts/passthrough-run.sh --label $label --passthrough <tool> --xlsx-diff <xlsx-diff> --corpus <corpus> --out $out --timeout 600 --memory 4096 --libreoffice $LO_IMAGE --lo-timeout 600 [--ids <ids>]"
      run "$W/run-$op-$tool" runner "$op" "$tool" "$label" "$bin" "$out"
    else
      SHOW="scripts/passthrough-run.sh --label $label --passthrough <tool> --xlsx-diff <xlsx-diff> --corpus <corpus> --out $out --timeout 600 --memory 4096 --libreoffice $LO_IMAGE --lo-timeout 600 [--ids <ids>] --tool-arg $args"
      run "$W/run-$op-$tool" runner "$op" "$tool" "$label" "$bin" "$out" --tool-arg "$args"
    fi
    must "the runner exits 0 for $op $tool and counts $want files" same "$RC:$(tail -n 1 "$W/run-$op-$tool" | awk '{ print $2 }')" "0:$want" || return 1
    RUNS+=(--run "$op:$tool:$label:$out")
    if same "$label" office-oxide; then
      SHOW="<each error row of summary.office-oxide.tsv>: id, the call and the error variant of its stderr's first line"
      run "$W/errors-$op" error_lines "$out"
      must "each office_oxide error of $op has a call and a variant" same "$RC:$(grep -c -v -E '^[0-9a-f]{12} (open|read|set_cell|save) [A-Z][A-Za-z0-9_(]*$|^[0-9a-f]{12} (sheet mapping|read) (the workbook lists [0-9]+ sheets, the reader gives [0-9]+, or their order differs|no worksheet)$' "$W/errors-$op")" "0:0" || return 1
    fi
  done
  printf 'error: open: Xlsx(Core(Io(Os { code: 2, kind: NotFound, message: "planted" })))\n' >"$W/err-ctl"
  control "the same reading gives \"open Xlsx(Core(Io(Os\" for a planted line, and nothing of its message" same "$(error_of "$W/err-ctl")" "open Xlsx(Core(Io(Os" || return 1
}

# error_of <stderr file>: "<call> <variant>" from the first line, the
# variant the leading run of identifiers and opening brackets; for the
# tool's own two messages, their fixed text with counts. Never anything
# else of the message (ruling B 3 of specs/0067).
error_of() {
  python3 -I -B - "$1" <<'PYEOF'
import re, sys
line = (open(sys.argv[1], encoding="utf-8", errors="replace").read().splitlines() or [""])[0]
m = re.match(r"^error: (open|read|set_cell|save): ((?:[A-Z][A-Za-z0-9_]*\()*[A-Z][A-Za-z0-9_]*)", line)
f = re.match(r"^error: (sheet mapping|read): (the workbook lists [0-9]+ sheets, the reader gives [0-9]+, or their order differs|no worksheet)$", line)
print("%s %s" % m.groups() if m else ("%s %s" % f.groups() if f else "unread"))
PYEOF
}
error_lines() {
  local out=$1 id
  for id in $(awk -F'\t' 'NR > 1 && $5 == "error" { print $1 }' "$out/summary.office-oxide.tsv"); do
    echo "$id $(error_of "$out/$id/stderr.office-oxide.txt")"
  done
}

s_negative() {
  note "## 9. the negative controls (dry only): two stub tools, exit 101 and exit 2"
  printf '#!/bin/sh\nexit 101\n' >"$W/stub-panic"; printf '#!/bin/sh\nexit 2\n' >"$W/stub-error"; chmod +x "$W/stub-panic" "$W/stub-error"
  head -n 1 "$IDS_IN" >"$W/one-id"
  local kind out
  for kind in panic error; do
    out=$CORPUS/runs/$(date -u +%Y-%m-%d)-$SHORT-0067-$NAME-stub-$kind
    SHOW="scripts/passthrough-run.sh --label office-oxide --passthrough <stub exiting $kind> ... --out $out --ids <one id>"
    run "$W/run-stub-$kind" bash scripts/passthrough-run.sh --label office-oxide --passthrough "$W/stub-$kind" --xlsx-diff "$XD_BIN" --corpus "$CORPUS" --out "$out" --timeout 600 --memory 4096 --ids "$W/one-id"
    must "the runner exits 0 over the stub" same "$RC" 0 || return 1
    NEG_RUNS+=(--run "stub-$kind:stub:office-oxide:$out")
  done
  echo "$(head -n 1 "$IDS_IN")" >"$W/neg-subset"
  printf 'kind\tnegative control\n' >"$W/neg-facts"
  SHOW="python3 -I -B scripts/compare-office-oxide-record.py <the two stub runs> > w/neg-record.md"
  run "$W/neg-gen" python3 -I -B scripts/compare-office-oxide-record.py --facts "$W/neg-facts" --licences "$W/licences.tsv" --subset "$W/neg-subset" "${NEG_RUNS[@]}"
  cp "$W/neg-gen" "$W/neg-record.md"
  local p e
  p=$(grep -m 1 -E '^\| stub-panic \| stub \| office-oxide \| 1 \|' "$W/neg-record.md" | awk -F' \\| ' '{ print $5 " " $6 " " $8 }')
  e=$(grep -m 1 -E '^\| stub-error \| stub \| office-oxide \| 1 \|' "$W/neg-record.md" | awk -F' \\| ' '{ print $5 " " $6 " " $8 }')
  note "the stub rows read (ok error panic): panic stub $p; error stub $e"
  control "the record counts the exit-101 stub as panic 1 and the exit-2 stub as error 1" same "$p|$e" "0 0 1|0 1 0" || return 1
}
NEG_RUNS=()

# name_hits <file>: "<hits> <left out>": the count of the manifest's original
# names (whole, or without the extension, 4 characters or more) found in the
# file, leaving out those that also occur in the committed generator's or
# this driver's own text, which the record carries whatever the corpus holds
# (dry d1: a 5-letter stem in the generator's fixed paragraph); "left out"
# is that count. Never a name.
name_hits() {
  python3 -I -B - "$CORPUS/manifest.tsv" "$1" "$REPO/scripts/compare-office-oxide-record.py" "$SELF" <<'PYEOF'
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
  note "## 10. the record"
  python3 -I -B -c 'import sys; print("\n".join(l.split("\t")[0] for l in open(sys.argv[1]).read().splitlines()[1:]))' "$M6P6_RUN/summary.host.tsv" >"$W/m6p6-ids"
  note "ids in the m6p6 emend roundtrip run: $(wc -l <"$W/m6p6-ids")"
  must "that run holds the 27 workbooks" same "$(wc -l <"$W/m6p6-ids")" 27 || return 1
  if [ -n "$IDS_IN" ]; then grep -x -F -f "$IDS_IN" "$W/m6p6-ids" >"$W/subset" || true; else cp "$W/m6p6-ids" "$W/subset"; fi
  note "subset ids among this run's workbooks: $(wc -l <"$W/subset")"
  {
    printf 'mode\t%s\n' "$MODE"
    printf 'commit (the phase HEAD)\t%s\n' "$HEAD_SHA"
    printf 'office_oxide\t%s, pinned exactly (=%s), default features (none); crates.io at the run: newest stable %s, newest of any kind %s\n' "$OO_WANT" "$OO_WANT" "$OO_STABLE" "$OO_NEWEST"
    printf 'tools/office-oxide-roundtrip/Cargo.lock sha256\t%s\n' "$PROG_LOCK"
    printf 'tools/office-oxide-roundtrip/Cargo.toml sha256\t%s\n' "$PROG_TOML"
    printf 'tools/office-oxide-roundtrip/src/main.rs sha256\t%s\n' "$PROG_MAIN"
    printf 'root Cargo.lock sha256\t%s, equal to the ruling D doc commit %s\n' "$ROOT_LOCK" "${BASE:0:7}"
    printf 'office_oxide roundtrip\tEditableDocument::open, then save; no call between them\n'
    printf 'office_oxide edit\tXlsxDocument::open to find the first worksheet and M (the sheet mapping checked); EditableDocument::open; set_cell for 42.5 in (M+1, A), "emend compare" in (M+1, B), true in (M+1, C), as the edit op of scripts/openpyxl-ops.py; save\n'
    printf 'emend edit\temend-copy --edit-sample, as records/compare-m6p6-2026-10-24-d88f735.md ran it\n'
    printf 'settings\ttimeout 600 s and memory 4096 MiB, as the openpyxl comparison ran, for all four runs; host, LibreOffice image %s, lo-timeout 600 s\n' "$LO_IMAGE"
    printf 'rustc\t%s\n' "$RUSTC"
    printf 'C in the build\tno cc, cmake or bindgen in the tree for any target; office_oxide has no build script; no Compiling line of the build names cc\n'
    printf 'workbooks\t%s per run; the second totals over %s of the 27 ids of records/compare-m6p6-2026-10-24-d88f735.md\n' "$(tail -n 1 "$W/run-roundtrip-emend" | awk '{ print $2 }')" "$(wc -l <"$W/subset")"
  } >"$W/facts"
  RECORD=$RUN/compare-office-oxide-$(date -u +%Y-%m-%d)-$SHORT.md
  SHOW="python3 -I -B scripts/compare-office-oxide-record.py --facts w/facts --licences w/licences.tsv --subset w/subset <the four runs> > <run>/$(basename "$RECORD")"
  run "$W/gen" python3 -I -B scripts/compare-office-oxide-record.py --facts "$W/facts" --licences "$W/licences.tsv" --subset "$W/subset" "${RUNS[@]}"
  must "the record generator exits 0" same "$RC" 0 || return 1
  cp "$W/gen" "$RECORD"
  note "record $(basename "$RECORD"): $(wc -l <"$RECORD") lines, sha256 $(sha_of "$RECORD")"
  must "the record holds no byte outside ASCII" same "$(LC_ALL=C grep -c -P '[^\x00-\x7f]' "$RECORD")" 0 || return 1
  must "the record holds no home path" same "$(grep -c -F -e "$HOME" -e /home/ "$RECORD")" 0 || return 1
  local hits; hits=$(name_hits "$RECORD")
  note "manifest original names in the record (found outside the scripts' own text, left out as in it): $hits"
  must "the record holds none of the manifest's original names outside the scripts' own text" same "${hits%% *}" 0 || return 1
  python3 -I -B -c 'import sys; print("x%sy" % max((l.split("\t")[10] for l in open(sys.argv[1]).read().splitlines()[1:]), key=len))' "$CORPUS/manifest.tsv" >"$W/name-ctl"
  local ctl; ctl=$(name_hits "$W/name-ctl")
  note "a planted file holding the longest original name reads: $ctl"
  name_ctl_ok() { [ "${ctl%% *}" -ge 1 ]; }
  control "the same count finds the planted name (counts printed, never the name)" name_ctl_ok || return 1
}

main() {
  note "## 0067 P1b run.log: the office_oxide measurement"
  note "mode $MODE; run $NAME; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "roots: <phase> <home>/.cache/emend-build/0067-p1b; <run> <phase>/$NAME; <corpus> <home>/emend-testing; <repo> the repository"
  run "$W/self" sha256sum "$SELF"
  local s
  for s in s_env s_commit s_workspace s_version s_licences s_space s_build s_runs; do
    if ! "$s"; then note "STOP: $s found a check not as expected; no later step runs but the summary and the target removal"; STOPS=$((STOPS + 1)); break; fi
  done
  if same "$STOPS" 0 && same "$MODE" dry; then
    if ! s_negative; then note "STOP: s_negative found a check not as expected"; STOPS=$((STOPS + 1)); fi
  fi
  if same "$STOPS" 0; then
    if ! s_record; then note "STOP: s_record found a check not as expected"; STOPS=$((STOPS + 1)); fi
  fi
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "STOP lines: $STOPS"
  note "## 11. the target"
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
