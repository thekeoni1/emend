#!/usr/bin/env bash
# M12 part 4 P5: one dry run of the verify script, d<n>, for both crates, with
# a negative for each; every input and root under <phase>/dry/d<n>. Carried
# from specs/0066 P5's dry.sh (records/logs/m11p6-p5/dry.sh, sha256
# 3678bc21...) with 0.4.0 for 0.3.0 and an earlier version for both crates
# (specs/0071 ruling AD 5).
# No network: the proxy variables name a closed local port; the tag v0.4.0 is
# cloned from the local repository into the dry directory; both crate files
# are built by `cargo package -p emend -p emend-calc --offline --no-verify`
# in that clone. The two 0.3.0 crate files are the published ones specs/0066
# P5's logged runs downloaded (kept under
# <home>/.cache/emend-build/m11p6-p5/logged/<crate>/work/in), copied and
# checked here against the cksums records/logs/m11p6-p5/verify-<crate>.log
# recorded. The index entries and the registry pages are written here: the
# earlier versions with the cksums read from those logs and 0.4.0's the built
# file's sha256; emend-calc's 0.4.0 with its dependencies as cargo writes them
# from the tag's manifest (a bare version requirement with a caret).
# Four runs, at the same time, each in its own directory: emend-pos,
# emend-neg, calc-pos, calc-neg. A neg run has one byte of the package's
# src/lib.rs changed, the crate file repacked, and the index and the page
# naming the repacked file's sha256; it must print two FINDING lines (section
# 7's byte comparison and section 8's sha256 comparison) and one STOP and end
# with exit 1.
# Usage: dry.sh d<n>
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1
for t in git cargo python3 tar gzip sha256sum sed cp mkdir date tail cut; do command -v "$t" >/dev/null || { echo "missing tool $t" >&2; exit 2; }; done
P=$HOME/.cache/emend-build/m12p4-p5
PREV_ROOT=$HOME/.cache/emend-build/m11p6-p5/logged
V=$P/scripts/m12p4-p5-verify.sh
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
  tar -xzf "$s/$cn-0.4.0.crate" -C "$b" || return 2
  python3 -I -B - "$b/$cn-0.4.0/src/lib.rs" <<'PYEOF' || return 2
import sys
p = sys.argv[1]
b = bytearray(open(p, "rb").read())
i = len(b) // 2
b[i] = ord("x") if b[i] != ord("x") else ord("y")
open(p, "wb").write(b)
print("one byte changed at offset", i)
PYEOF
  tar -czf "$d/$cn-0.4.0.crate" -C "$b" "$cn-0.4.0" || return 2
  python3 -I -B - "$s" "$d" "$cn" "$ix" "$api" <<'PYEOF' || return 2
import hashlib, json, sys
s, d, cn, ix, api = sys.argv[1:6]
ck = hashlib.sha256(open(d + "/" + cn + "-0.4.0.crate", "rb").read()).hexdigest()
rows = [json.loads(l) for l in open(s + "/" + ix) if l.strip()]
for r in rows:
    if r["vers"] == "0.4.0":
        r["cksum"] = ck
open(d + "/" + ix, "w").write("".join(json.dumps(r) + "\n" for r in rows))
p = json.loads(open(s + "/" + api).read())
for v in p["versions"]:
    if v["num"] == "0.4.0":
        v["checksum"] = ck
open(d + "/" + api, "w").write(json.dumps(p) + "\n")
print(cn, "neg written, cksum", ck)
PYEOF
}
{
  echo "dry $N at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  git clone -q --no-hardlinks --branch v0.4.0 "$HOME/emend" "$D/clone" && echo "clone at $(git -C "$D/clone" rev-parse HEAD)"
  (cd "$D/clone" && cargo package -p emend -p emend-calc --offline --no-verify) >"$D/package.out" 2>&1
  echo "cargo package exit: $?"
  cp "$CARGO_TARGET_DIR/package/emend-0.4.0.crate" "$D/emend-src/emend-0.4.0.crate" || exit 2
  cp "$CARGO_TARGET_DIR/package/emend-calc-0.4.0.crate" "$D/calc-src/emend-calc-0.4.0.crate" || exit 2
  for cn in emend emend-calc; do
    case $cn in emend) d=emend ;; *) d=calc ;; esac
    L=records/logs/m11p6-p5/verify-$cn.log
    # the first index reading of the log alone: "<version> <cksum>" per line
    awk '/^index line: / && st < 2 { st = 1; v = $6; sub(/,$/, "", v); print v, $NF; next } st == 1 { st = 2 }' "$L" >"$D/recorded-$cn"
    echo "from $L:"; cat "$D/recorded-$cn"
    CK30=$(awk '$1 == "0.3.0" { print $2 }' "$D/recorded-$cn")
    [ -n "$CK30" ] || exit 2
    cp "$PREV_ROOT/$cn/work/in/$cn-0.3.0.crate" "$D/$d-src/" || exit 2
    GOT30=$(sha256sum <"$D/$d-src/$cn-0.3.0.crate" | cut -d' ' -f1)
    echo "$cn 0.3.0 crate file copied, sha256 $GOT30"
    [ "$GOT30" = "$CK30" ] || { echo "the copied 0.3.0 crate file is not the recorded one"; exit 2; }
    cp "$D/$d-src/$cn-0.3.0.crate" "$D/$d-neg-src/" || exit 2
    python3 -I -B - "$cn" "$D/clone/crates/$cn/Cargo.toml" "$D/$d-src" "$D/recorded-$cn" <<'PYEOF' || exit 2
import hashlib, json, sys, tomllib
cn, manifest, d, recorded = sys.argv[1:5]
m = tomllib.load(open(manifest, "rb"))
p = m["package"]
ck = hashlib.sha256(open(d + "/" + cn + "-0.4.0.crate", "rb").read()).hexdigest()
deps = []
if cn == "emend-calc":
    for name, x in m.get("dependencies", {}).items():
        req = x["version"]
        if req[:1].isdigit():
            req = "^" + req
        deps.append({"name": name, "req": req, "features": x.get("features", []), "optional": x.get("optional", False),
                     "default_features": x.get("default-features", True), "target": None, "kind": "normal"})
rows = [dict(vers=l.split()[0], cksum=l.split()[1], deps=[]) for l in open(recorded)]
rows.append(dict(vers="0.4.0", cksum=ck, deps=deps))
for r in rows:
    r.update(name=cn, features={}, yanked=False, rust_version="1.89", v=2)
open(d + "/index-" + cn, "w").write("".join(json.dumps(r) + "\n" for r in rows))
page = {"crate": {"id": cn, "name": cn, "max_version": "0.4.0", "keywords": p["keywords"], "categories": p["categories"]},
        "versions": [{"num": r["vers"], "yanked": False, "checksum": r["cksum"]} for r in reversed(rows)]}
open(d + "/api-" + cn + ".json", "w").write(json.dumps(page) + "\n")
print(cn, "src written, cksum", ck)
PYEOF
  done
  neg emend "$D/emend-src" "$D/emend-neg-src" "$D/emend-neg-build" index-emend api-emend.json || exit 2
  neg emend-calc "$D/calc-src" "$D/calc-neg-src" "$D/calc-neg-build" index-emend-calc api-emend-calc.json || exit 2
  C=$(git rev-parse HEAD)
  for r in emend:emend-pos:emend-src emend:emend-neg:emend-neg-src emend-calc:calc-pos:calc-src emend-calc:calc-neg:calc-neg-src; do
    IFS=: read -r cn name src <<<"$r"
    { RUN_DIR=$D/$name SOURCE_DIR=$D/$src bash "$V" "$cn" dry "$C" >"$D/$name.outer" 2>&1; echo "$?" >"$D/$name.exit"; } &
  done
  wait
  for name in emend-pos emend-neg calc-pos calc-neg; do
    echo "$name exit: $(cat "$D/$name.exit"); outer output: $(wc -c <"$D/$name.outer") bytes; last lines:"; tail -n 9 "$D/$name/verify.log"
  done
  echo "dry $N ended at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} >"$D/driver.out" 2>&1
cat "$D/driver.out"
