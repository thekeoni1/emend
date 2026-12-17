#!/usr/bin/env bash
# M11 part 6 P5: one dry run of the verify script, d<n>, for both crates, with
# a negative for each; every input and root under <phase>/dry/d<n>. Carried
# from specs/0058 P5's dry.sh (<home>/.cache/emend-build/m10p5-p5/dry.sh,
# sha256 44bb22dd...) with 0.3.0 for 0.2.0, two crates for one, and this
# part's names (specs/0066 ruling V 10).
# No network: the proxy variables name a closed local port; the tag v0.3.0 is
# cloned from the local repository into the dry directory; both crate files
# are built by `cargo package -p emend -p emend-calc --offline --no-verify`
# in that clone. emend 0.2.0's crate file is the published one specs/0058
# P5's logged run downloaded (kept under
# <home>/.cache/emend-build/m10p5-p5/logged/work/in), copied and checked here
# against the cksum records/logs/m10p5-p5/verify.log recorded. The index
# entries and the registry pages are written here: emend's with 0.1.0's to
# 0.2.0's cksums read from that log and 0.3.0's the built file's sha256;
# emend-calc's with 0.3.0 alone and its dependencies as cargo writes them
# from the tag's manifest (a bare version requirement with a caret).
# Four runs: emend-pos, emend-neg, calc-pos, calc-neg. A neg run has one byte
# of the package's src/lib.rs changed, the crate file repacked, and the index
# and the page naming the repacked file's sha256; it must print one FINDING
# and one STOP and end with exit 1.
# Usage: dry.sh d<n>
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1
for t in git cargo python3 tar gzip sha256sum sed cp mkdir date tail cut; do command -v "$t" >/dev/null || { echo "missing tool $t" >&2; exit 2; }; done
P=$HOME/.cache/emend-build/m11p6-p5
PREV_SRC=$HOME/.cache/emend-build/m10p5-p5/logged/work/in/emend-0.2.0.crate
V=$P/scripts/m11p6-p5-verify.sh
N=${1:?d<n>}
D=$P/dry/$N
if [ -e "$D" ]; then echo "$D exists; dry runs are kept, each from the start" >&2; exit 2; fi
mkdir -p "$D"/{tmp,emend-src,emend-neg-src,emend-neg-build,calc-src,calc-neg-src,calc-neg-build} || exit 2
export TMPDIR=$D/tmp
export CARGO_TARGET_DIR=$D/target
export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9
export RUSTUP_AUTO_INSTALL=0 CARGO_TERM_COLOR=never
cd "$HOME/emend" || exit 2
# neg <crate> <src dir> <neg src dir> <neg build dir> <index name> <api name>:
# one byte of src/lib.rs changed in the package, repacked, the index and the
# page given the repacked file's sha256.
neg() {
  local cn=$1 s=$2 d=$3 b=$4 ix=$5 api=$6
  tar -xzf "$s/$cn-0.3.0.crate" -C "$b" || return 2
  python3 -I -B - "$b/$cn-0.3.0/src/lib.rs" <<'PYEOF' || return 2
import sys
p = sys.argv[1]
b = bytearray(open(p, "rb").read())
i = len(b) // 2
b[i] = ord("x") if b[i] != ord("x") else ord("y")
open(p, "wb").write(b)
print("one byte changed at offset", i)
PYEOF
  tar -czf "$d/$cn-0.3.0.crate" -C "$b" "$cn-0.3.0" || return 2
  python3 -I -B - "$s" "$d" "$cn" "$ix" "$api" <<'PYEOF' || return 2
import hashlib, json, sys
s, d, cn, ix, api = sys.argv[1:6]
ck = hashlib.sha256(open(d + "/" + cn + "-0.3.0.crate", "rb").read()).hexdigest()
rows = [json.loads(l) for l in open(s + "/" + ix) if l.strip()]
for r in rows:
    if r["vers"] == "0.3.0":
        r["cksum"] = ck
open(d + "/" + ix, "w").write("".join(json.dumps(r) + "\n" for r in rows))
p = json.loads(open(s + "/" + api).read())
for v in p["versions"]:
    if v["num"] == "0.3.0":
        v["checksum"] = ck
open(d + "/" + api, "w").write(json.dumps(p) + "\n")
print(cn, "neg written, cksum", ck)
PYEOF
}
{
  echo "dry $N at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  git clone -q --no-hardlinks --branch v0.3.0 "$HOME/emend" "$D/clone" && echo "clone at $(git -C "$D/clone" rev-parse HEAD)"
  (cd "$D/clone" && cargo package -p emend -p emend-calc --offline --no-verify) >"$D/package.out" 2>&1
  echo "cargo package exit: $?"
  cp "$CARGO_TARGET_DIR/package/emend-0.3.0.crate" "$D/emend-src/emend-0.3.0.crate" || exit 2
  cp "$CARGO_TARGET_DIR/package/emend-calc-0.3.0.crate" "$D/calc-src/emend-calc-0.3.0.crate" || exit 2
  L=records/logs/m10p5-p5/verify.log
  CKS=$(sed -n -E 's/^# recorded cksums: 0[.]1[.]0 ([0-9a-f]{64}); 0[.]1[.]1 ([0-9a-f]{64}); 0[.]1[.]2 ([0-9a-f]{64})$/\1 \2 \3/p' "$L")
  read -r CK10 CK11 CK12 <<<"$CKS"
  CK20=$(sed -n -E "s/^# the crate file's sha256: ([0-9a-f]{64}); the index's line for 0[.]2[.]0: ROW emend 0[.]2[.]0 1 [0-9a-f]{64} false\$/\1/p" "$L")
  echo "from $L: 0.1.0 ${CK10:-none}; 0.1.1 ${CK11:-none}; 0.1.2 ${CK12:-none}; 0.2.0 ${CK20:-none}"
  [ -n "$CK10" ] && [ -n "$CK11" ] && [ -n "$CK12" ] && [ -n "$CK20" ] || exit 2
  cp "$PREV_SRC" "$D/emend-src/emend-0.2.0.crate" || exit 2
  GOT20=$(sha256sum <"$D/emend-src/emend-0.2.0.crate" | cut -d' ' -f1)
  echo "0.2.0 crate file copied, sha256 $GOT20"
  [ "$GOT20" = "$CK20" ] || { echo "the copied 0.2.0 crate file is not the recorded one"; exit 2; }
  cp "$D/emend-src/emend-0.2.0.crate" "$D/emend-neg-src/emend-0.2.0.crate" || exit 2
  python3 -I -B - "$D/clone/crates/emend/Cargo.toml" "$D/clone/crates/emend-calc/Cargo.toml" "$D/emend-src" "$D/calc-src" "$CK10" "$CK11" "$CK12" "$CK20" <<'PYEOF' || exit 2
import hashlib, json, sys, tomllib
me = tomllib.load(open(sys.argv[1], "rb"))["package"]
mcf = tomllib.load(open(sys.argv[2], "rb"))
mc = mcf["package"]
de, dc, c10, c11, c12, c20 = sys.argv[3:9]
ck = hashlib.sha256(open(de + "/emend-0.3.0.crate", "rb").read()).hexdigest()
rows = [{"name": "emend", "vers": "0.1.0", "deps": [], "cksum": c10, "features": {}, "yanked": False, "rust_version": "1.98.1", "v": 2},
        {"name": "emend", "vers": "0.1.1", "deps": [], "cksum": c11, "features": {}, "yanked": False, "rust_version": "1.98.1", "v": 2},
        {"name": "emend", "vers": "0.1.2", "deps": [], "cksum": c12, "features": {}, "yanked": False, "rust_version": "1.89", "v": 2},
        {"name": "emend", "vers": "0.2.0", "deps": [], "cksum": c20, "features": {}, "yanked": False, "rust_version": "1.89", "v": 2},
        {"name": "emend", "vers": "0.3.0", "deps": [], "cksum": ck, "features": {}, "yanked": False, "rust_version": "1.89", "v": 2}]
open(de + "/index-emend", "w").write("".join(json.dumps(r) + "\n" for r in rows))
page = {"crate": {"id": "emend", "name": "emend", "max_version": "0.3.0", "keywords": me["keywords"], "categories": me["categories"]},
        "versions": [{"num": "0.3.0", "yanked": False, "checksum": ck}, {"num": "0.2.0", "yanked": False, "checksum": c20},
                     {"num": "0.1.2", "yanked": False, "checksum": c12}, {"num": "0.1.1", "yanked": False, "checksum": c11},
                     {"num": "0.1.0", "yanked": False, "checksum": c10}]}
open(de + "/api-emend.json", "w").write(json.dumps(page) + "\n")
print("emend src written, cksum", ck)
ckc = hashlib.sha256(open(dc + "/emend-calc-0.3.0.crate", "rb").read()).hexdigest()
deps = []
for name, d in mcf.get("dependencies", {}).items():
    req = d["version"]
    if req[:1].isdigit():
        req = "^" + req
    deps.append({"name": name, "req": req, "features": d.get("features", []), "optional": d.get("optional", False),
                 "default_features": d.get("default-features", True), "target": None, "kind": "normal"})
row = {"name": "emend-calc", "vers": "0.3.0", "deps": deps, "cksum": ckc, "features": {}, "yanked": False, "rust_version": "1.89", "v": 2}
open(dc + "/index-emend-calc", "w").write(json.dumps(row) + "\n")
page = {"crate": {"id": "emend-calc", "name": "emend-calc", "max_version": "0.3.0", "keywords": mc["keywords"], "categories": mc["categories"]},
        "versions": [{"num": "0.3.0", "yanked": False, "checksum": ckc}]}
open(dc + "/api-emend-calc.json", "w").write(json.dumps(page) + "\n")
print("emend-calc src written, cksum", ckc)
PYEOF
  neg emend "$D/emend-src" "$D/emend-neg-src" "$D/emend-neg-build" index-emend api-emend.json || exit 2
  neg emend-calc "$D/calc-src" "$D/calc-neg-src" "$D/calc-neg-build" index-emend-calc api-emend-calc.json || exit 2
  C=$(git rev-parse HEAD)
  for r in emend:emend-pos:emend-src emend:emend-neg:emend-neg-src emend-calc:calc-pos:calc-src emend-calc:calc-neg:calc-neg-src; do
    IFS=: read -r cn name src <<<"$r"
    RUN_DIR=$D/$name SOURCE_DIR=$D/$src bash "$V" "$cn" dry "$C" >"$D/$name.outer" 2>&1
    echo "$name exit: $?; outer output: $(wc -c <"$D/$name.outer") bytes; last lines:"; tail -n 9 "$D/$name/verify.log"
  done
  echo "dry $N ended at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} >"$D/driver.out" 2>&1
cat "$D/driver.out"
