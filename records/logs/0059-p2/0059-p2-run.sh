#!/usr/bin/env bash
# specs/0059-umya-comparison-and-docs.md P2: the README restructure, the three
# docs pages, CONTRIBUTING.md, the CHANGELOG entry and the examples.
#
# Usage: bash 0059-p2-run.sh dry <dN>
#        bash 0059-p2-run.sh logged
# The run directory is <phase>/<dN> or <phase>/logged and must not exist; the
# log is <run>/run.log. dry and logged run the same steps; logged is made once,
# after planning's word.
#
# Steps, each a check that prints "as-expected" or "no"; a "no" prints STOP
# and no later step runs but the summary and the target removal. Each control
# compares exact values over a planted input.
#  1. the environment: ANTHROPIC_API_KEY unset; the working tree clean; at
#     least 40 GiB free on the file system of <phase> (specs/0058 ruling E 3).
#  2. the commits: HEAD is the code commit, its parent the ruling B doc
#     commit, whose parent is the brief's doc commit, whose parent is the P1
#     record; the code commit's files are the ten of the brief; no file under
#     crates/emend/src and not the root Cargo.lock changed since the P1
#     record (control: the same check sees the last commit that changed
#     crates/emend/src); the manifest's change is the two include lines and
#     the two example entries alone.
#  3. the texts: README.md and the three pages have the brief's sha256s; the
#     planning drafts have theirs; CONTRIBUTING.md is the P1 record's with the
#     "Building and testing" section replaced by the draft and nothing else;
#     CHANGELOG.md is the P1 record's with the draft between "# Changelog" and
#     "## 0.2.0", one blank line each side (control: a planted one-byte change
#     is refused).
#  4. spec point 4, carried over: every records/ and specs/ path the README
#     at the P1 record (equal to ca5bb10's) cites is in the new README, the
#     three pages or CONTRIBUTING.md; every figure of three digits or more in
#     it is there too, as a whole number (control: a planted old text with
#     one path and one figure not carried over).
#  5. every path the changed texts cite is in the tree of HEAD (a spec cited
#     by number alone is one file specs/<number>-*) (control: a planted
#     missing path); the README's three page links name the three pages,
#     added by the code commit, and every link label it uses is defined
#     (control: a planted link to a page not in the tree).
#  6. no byte outside ASCII in the ten files of the code commit (control: a
#     planted two-byte character counts 2).
#  7. the README's three Rust blocks, each found whole in its example:
#     edit_cell, repair_rows, autofit_columns (controls: the blocks against
#     the examples in another order, and a copy of an example with one byte
#     changed); the manifest's example entries' required-features, read by
#     cargo metadata.
#  8. the examples build into <run>/target (--locked --offline, features
#     rowcol, refs and autofit) and run: new_workbook writes a generated
#     workbook; edit_cell, repair_rows and autofit_columns each read it, exit
#     0, write an output, and repair_rows and autofit_columns print their
#     report line (control: edit_cell with no argument exits 2 with its
#     usage).
#  9. the gate, scripts/check.sh, into <run>/target: exit 0 and the nine
#     PASS lines (control: a planted output that stopped at clippy counts 3).
# 10. the package list: cargo package -p emend --list over an archive of HEAD
#     is the list over an archive of the P1 record plus the two examples
#     exactly, and holds no file under docs/ or tools/ (control: a planted
#     list with a docs/ file).
# 11. the privacy scan over the P1 record..HEAD: 3 commits, 0 findings; the
#     tree clean and HEAD unmoved at the end.
# 12. last, after the summary's figures: <run>/target removed by
#     rm -r "${TARGET:?}", its size printed first.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 RUSTUP_AUTO_INSTALL=0 CARGO_TERM_COLOR=never

MODE=${1:-}
case "$MODE" in
  dry) [ "$#" -eq 2 ] || { echo "usage: dry <dN>" >&2; exit 2; }; NAME=$2 ;;
  logged) [ "$#" -eq 1 ] || { echo "usage: logged" >&2; exit 2; }; NAME=logged ;;
  *) echo "usage: 0059-p2-run.sh dry <dN> | logged" >&2; exit 2 ;;
esac
for t in git cargo python3 sha256sum awk sed grep sort wc df du date tee cut tr bash tar comm cmp; do
  command -v "$t" >/dev/null 2>&1 || { echo "missing tool $t" >&2; exit 2; }
done
readonly P=$HOME/.cache/emend-build/0059-p2
readonly REPO=$HOME/emend
readonly DRAFT=$HOME/.cache/emend-planning/docs-draft
readonly RUN=$P/$NAME
readonly TARGET=$RUN/target
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
readonly P1REC=a7c8ab847e7fd5a3e9a8431a9bf6b43d52953f0b
readonly DOC1=683834ee5050a8818fac2b520c9daa7d3ceb7993
readonly DOC2=da7562be5677371a58bfc24e047047436f744b17
readonly CODE=9dac41c7b787ed2887fe39b8adaae0b30720ba6a
readonly CA5=ca5bb10
readonly SHA_README=457e1519dd1ca4c8ddb2d945550b0f0c78c45e099ab13c61aa454f3d6b368348
readonly SHA_REPAIR=1d7513acda4055489361f54a037dc20c20e568f649ce19e9787aa37526e598d2
readonly SHA_AUTOFIT=bd5e02d7b0e78a53a795bf3b291a3750edc7a1f010cf9d15e1f4a47d1415e47a
readonly SHA_MEAS=3856b7e2f164bec700e669775042a70a60ae663672dec0f5af50d07287b45a7c
readonly SHA_CONTRIB=4528c51d9e0bb73ce387c0f1d5a10bf40702e5d04fd80717b318dc60ca4c7b93
readonly SHA_CHANGELOG=56cc84ff51b9c54d3b6045a6d6da7c313ac7a30e8fa00c614767bbb2b779a99a
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
SELF=$(readlink -f "$0")
[[ "$NAME" =~ ^(d[0-9]+|logged)$ ]] || { echo "the run name is dN or logged" >&2; exit 2; }
[ ! -e "$RUN" ] || { echo "the run directory exists; each run takes a new one" >&2; exit 2; }
mkdir -p "$RUN/w" "$RUN/tmp" || exit 2
export TMPDIR=$RUN/tmp
readonly W=$RUN/w
cd "$REPO" || exit 2

grep() { /usr/bin/grep "$@"; }
FAILS=0 STOPS=0 OKS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
must() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; return 1; fi; }
control() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; return 1; fi; }
not() { ! "$@"; }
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

cat >"$W/p2check.py" <<'PYEOF'
import os, re, sys

FIG = re.compile(r"\b[0-9]{3,}\b")
PATH = re.compile(r"\b(?:records|specs)/[A-Za-z0-9._/-]*[A-Za-z0-9]")
CITED = re.compile(r"(?<![A-Za-z0-9_.-])(?:records|specs|docs|crates|scripts|tools)/[A-Za-z0-9._/-]*[A-Za-z0-9]")
LINK = re.compile(r"^\[([a-z]+)\]: https://github\.com/thekeoni1/emend/blob/main/(\S+)$", re.M)
USE = re.compile(r"\]\[([a-z]+)\]")

def read(p):
    with open(p, encoding="ascii", errors="replace") as f:
        return f.read()

def carried(old, news):
    o = read(old)
    n = "\n".join(read(p) for p in news)
    paths = sorted(set(PATH.findall(o)))
    miss = [p for p in paths if p not in n]
    print("paths %d missing %d" % (len(paths), len(miss)))
    for p in miss:
        print("missing-path %s" % p)
    figs = sorted(set(FIG.findall(o)), key=lambda x: (len(x), x))
    missf = [f for f in figs if not re.search(r"(?<![0-9])%s(?![0-9])" % f, n)]
    print("figures %d missing %d" % (len(figs), len(missf)))
    for f in missf:
        print("missing-figure %s" % f)

def cited(tree, texts):
    files = set(read(tree).splitlines())
    dirs = set()
    for f in files:
        parts = f.split("/")
        for i in range(1, len(parts)):
            dirs.add("/".join(parts[:i]))
    seen = set()
    for t in texts:
        seen.update(CITED.findall(read(t)))
    absent = []
    for p in sorted(seen):
        if p in files or p in dirs:
            continue
        m = re.fullmatch(r"specs/([0-9]{4})", p)
        if m and len([f for f in files if f.startswith("specs/%s-" % m.group(1))]) == 1:
            continue
        absent.append(p)
    print("cited %d absent %d" % (len(seen), len(absent)))
    for p in absent:
        print("absent %s" % p)

def links(readme, tree):
    files = set(read(tree).splitlines())
    t = read(readme)
    defs = LINK.findall(t)
    print("links %d" % len(defs))
    for name, path in defs:
        print("link %s %s in-tree %s" % (name, path, "yes" if path in files else "no"))
    used = sorted(set(USE.findall(t)))
    undefined = [u for u in used if u not in {d[0] for d in defs}]
    print("labels used %d undefined %d" % (len(used), len(undefined)))

def blocks(readme, examples):
    t = read(readme)
    bl = re.findall(r"^```rust\n(.*?)^```$", t, re.M | re.S)
    print("blocks %d" % len(bl))
    for i, b in enumerate(bl):
        ex = examples[i] if i < len(examples) else None
        found = ex is not None and b in read(ex)
        print("block %d lines %d in %s found %s" % (i + 1, b.count("\n"), os.path.basename(ex) if ex else "-", "yes" if found else "no"))

def nonascii(files):
    total = 0
    for p in files:
        with open(p, "rb") as f:
            n = sum(1 for c in f.read() if c > 0x7F)
        total += n
        print("%s %d" % (p, n))
    print("total %d" % total)

cmd = sys.argv[1]
a = sys.argv[2:]
if cmd == "carried":
    carried(a[0], a[1:])
elif cmd == "cited":
    cited(a[0], a[1:])
elif cmd == "links":
    links(a[0], a[1])
elif cmd == "blocks":
    blocks(a[0], a[1:])
elif cmd == "nonascii":
    nonascii(a)
else:
    sys.exit(2)
PYEOF

cat >"$W/req.py" <<'PYEOF'
import json, sys
m = json.load(sys.stdin)
for p in m["packages"]:
    if p["name"] == "emend":
        for t in sorted(p["targets"], key=lambda t: t["name"]):
            if "example" in t["kind"]:
                print(t["name"], ",".join(t.get("required-features") or []) or "-")
PYEOF

cat >"$W/splice.py" <<'PYEOF'
import sys
# splice.py contributing <old> <section> <new>: exit 0 when <new> is <old>
# with its "Building and testing" section replaced by <section>.
# splice.py changelog <old> <entry> <new>: exit 0 when <new> is <old> with
# <entry> between "# Changelog" and "## 0.2.0", one blank line each side.
kind, old, part, new = sys.argv[1:5]
o = open(old).read(); s = open(part).read(); n = open(new).read()
if kind == "contributing":
    a = o.index("## Building and testing\n"); b = o.index("## Pull requests\n")
    want = o[:a] + s.rstrip("\n") + "\n\n" + o[b:]
else:
    head = "# Changelog\n"
    assert o.startswith(head)
    rest = o[len(head):]
    want = head + "\n" + s.rstrip("\n") + "\n\n" + rest[rest.index("## 0.2.0"):]
print("expected %d bytes, file %d bytes, equal %s" % (len(want), len(n), "yes" if want == n else "no"))
sys.exit(0 if want == n else 1)
PYEOF

s_env() {
  note "## 1. the environment"
  note "ANTHROPIC_API_KEY: $([ -n "${ANTHROPIC_API_KEY+x}" ] && echo set || echo unset)"
  must "ANTHROPIC_API_KEY is not set" [ -z "${ANTHROPIC_API_KEY+x}" ] || return 1
  run "$W/status" git status --porcelain
  must "the working tree is clean" same "$RC:$(wc -c <"$W/status")" "0:0" || return 1
  SHOW="df -B1 --output=avail <phase>"
  run "$W/free" df -B1 --output=avail "$P"
  local free; free=$(tail -n 1 "$W/free" | tr -d ' ')
  note "free: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  must "at least 40 GiB free before building (specs/0058 ruling E 3)" [ "$free" -ge "$MIN_FREE" ] || return 1
}

s_commits() {
  note "## 2. the commits"
  run "$W/chain" git log --format='%H %P %s' -4 HEAD
  must "HEAD is the code commit ${CODE:0:7}" same "$(git rev-parse HEAD)" "$CODE" || return 1
  must "the chain is code ${CODE:0:7}, ruling B doc ${DOC2:0:7}, brief doc ${DOC1:0:7}, P1 record ${P1REC:0:7}" \
    same "$(git rev-parse HEAD^ HEAD^^ HEAD^^^ | tr '\n' ' ')" "$DOC2 $DOC1 $P1REC " || return 1
  SHOW="git diff --name-status ${DOC2:0:7} ${CODE:0:7}"
  run "$W/code-files" git diff --name-status "$DOC2" "$CODE"
  printf 'M\tCHANGELOG.md\nM\tCONTRIBUTING.md\nM\tREADME.md\nM\tcrates/emend/Cargo.toml\nA\tcrates/emend/examples/autofit_columns.rs\nM\tcrates/emend/examples/edit_cell.rs\nA\tcrates/emend/examples/repair_rows.rs\nA\tdocs/autofit.md\nA\tdocs/measurements.md\nA\tdocs/reference-repair.md\n' >"$W/code-files-want"
  must "the code commit's files are the ten of the brief" cmp -s "$W/code-files" "$W/code-files-want" || return 1
  SHOW="git diff --name-only ${DOC1:0:7} ${DOC2:0:7}; git diff --name-only ${P1REC:0:7} ${DOC1:0:7}"
  run "$W/doc-files" bash -c 'git diff --name-only "$1" "$2"; git diff --name-only "$3" "$1"' _ "$DOC1" "$DOC2" "$P1REC"
  must "the doc commits hold specs/0059 alone, then specs/0058, specs/0059 and ROADMAP.md" \
    same "$(tr '\n' ' ' <"$W/doc-files")" "specs/0059-umya-comparison-and-docs.md ROADMAP.md specs/0058-excel-check-and-release-0-2-0.md specs/0059-umya-comparison-and-docs.md " || return 1
  SHOW="git diff --stat ${P1REC:0:7} HEAD -- crates/emend/src Cargo.lock"
  run "$W/diff-src" git diff --stat "$P1REC" HEAD -- crates/emend/src Cargo.lock
  must "no file under crates/emend/src and not the root Cargo.lock changed since the P1 record" same "$RC:$(wc -c <"$W/diff-src")" "0:0" || return 1
  note "the root Cargo.lock: $(sha_of Cargo.lock)"
  local last; last=$(git log -1 --format=%H -- crates/emend/src)
  SHOW="git diff --stat ${last:0:7}^ ${last:0:7} -- crates/emend/src"
  run "$W/diff-ctl" git diff --stat "$last^" "$last" -- crates/emend/src
  control "the same diff check sees the last commit that changed crates/emend/src (${last:0:7})" not same "$RC:$(wc -c <"$W/diff-ctl")" "0:0" || return 1
  SHOW="git diff -U0 ${P1REC:0:7} HEAD -- crates/emend/Cargo.toml | <added and removed lines>"
  run "$W/manifest-diff" bash -c 'git diff -U0 "$1" HEAD -- crates/emend/Cargo.toml | sed -n "/^[-+][^-+]/p; /^[-+]$/p"' _ "$P1REC"
  must "the manifest removes no line" same "$(grep -c '^-' "$W/manifest-diff")" 0 || return 1
  must "the manifest's added lines are 2 include lines, 2 [[example]] entries (name, required-features), 3 comment lines and 2 blank lines" \
    same "$(grep -c -x -E '\+    "examples/(repair_rows|autofit_columns)\.rs",' "$W/manifest-diff"):$(grep -c -x -F '+[[example]]' "$W/manifest-diff"):$(grep -c -x -E '\+name = "(repair_rows|autofit_columns)"' "$W/manifest-diff"):$(grep -c -x -E '\+required-features = \[.*\]' "$W/manifest-diff"):$(grep -c '^+#' "$W/manifest-diff"):$(grep -c -x '+' "$W/manifest-diff"):$(grep -c '^+' "$W/manifest-diff")" \
    "2:2:2:2:3:2:13" || return 1
}

s_texts() {
  note "## 3. the texts"
  local f want
  for f in README.md:$SHA_README docs/reference-repair.md:$SHA_REPAIR docs/autofit.md:$SHA_AUTOFIT docs/measurements.md:$SHA_MEAS; do
    want=${f#*:}; f=${f%%:*}
    note "$f sha256 $(sha_of "$f")"
    must "$f has the brief's sha256" same "$(sha_of "$f")" "$want" || return 1
  done
  for f in README.md:$SHA_README docs/reference-repair.md:$SHA_REPAIR docs/autofit.md:$SHA_AUTOFIT docs/measurements.md:$SHA_MEAS CONTRIBUTING-building-section.md:$SHA_CONTRIB CHANGELOG-unreleased.md:$SHA_CHANGELOG; do
    want=${f#*:}; f=${f%%:*}
    must "the draft $f has the brief's sha256" same "$(sha_of "$DRAFT/$f")" "$want" || return 1
  done
  git show "$P1REC:CONTRIBUTING.md" >"$W/old-CONTRIBUTING.md"
  git show "$P1REC:CHANGELOG.md" >"$W/old-CHANGELOG.md"
  SHOW="python3 -I -B w/splice.py contributing <P1 record's CONTRIBUTING.md> <draft section> CONTRIBUTING.md"
  run "$W/splice-contrib" python3 -I -B "$W/splice.py" contributing "$W/old-CONTRIBUTING.md" "$DRAFT/CONTRIBUTING-building-section.md" CONTRIBUTING.md
  must "CONTRIBUTING.md is the P1 record's with the section replaced and nothing else" same "$RC" 0 || return 1
  SHOW="python3 -I -B w/splice.py changelog <P1 record's CHANGELOG.md> <draft entry> CHANGELOG.md"
  run "$W/splice-log" python3 -I -B "$W/splice.py" changelog "$W/old-CHANGELOG.md" "$DRAFT/CHANGELOG-unreleased.md" CHANGELOG.md
  must "CHANGELOG.md is the P1 record's with the entry inserted, one blank line each side" same "$RC" 0 || return 1
  sed '1,/^## Pull requests$/ s/^## Pull requests$/## Pull  requests/' CONTRIBUTING.md >"$W/ctl-CONTRIBUTING.md"
  SHOW="python3 -I -B w/splice.py contributing <...> <...> <a copy with one byte added>"
  run "$W/splice-ctl" python3 -I -B "$W/splice.py" contributing "$W/old-CONTRIBUTING.md" "$DRAFT/CONTRIBUTING-building-section.md" "$W/ctl-CONTRIBUTING.md"
  control "the same comparison refuses a copy with one byte added" same "$RC" 1 || return 1
}

s_carried() {
  note "## 4. the old README's paths and figures, carried over"
  git show "$P1REC:README.md" >"$W/old-README.md"
  git show "$CA5:README.md" >"$W/ca5-README.md"
  must "the README at the P1 record is the README at ca5bb10" cmp -s "$W/old-README.md" "$W/ca5-README.md" || return 1
  SHOW="python3 -I -B w/p2check.py carried <README at the P1 record> README.md docs/reference-repair.md docs/autofit.md docs/measurements.md CONTRIBUTING.md"
  run "$W/carried" python3 -I -B "$W/p2check.py" carried "$W/old-README.md" README.md docs/reference-repair.md docs/autofit.md docs/measurements.md CONTRIBUTING.md
  must "every path is carried over (64 paths, 0 missing) and every figure (102 figures, 0 missing)" \
    same "$(tr '\n' ' ' <"$W/carried")" "paths 64 missing 0 figures 102 missing 0 " || return 1
  printf 'See records/x-planted.md and records/compare-m6p6-2026-10-24-d88f735.md, 9876543 and 870.\n' >"$W/ctl-old.md"
  SHOW="python3 -I -B w/p2check.py carried <planted old text> <the same new set>"
  run "$W/carried-ctl" python3 -I -B "$W/p2check.py" carried "$W/ctl-old.md" README.md docs/reference-repair.md docs/autofit.md docs/measurements.md CONTRIBUTING.md
  control "the same check over a planted old text finds the one missing path and the one missing figure" \
    same "$(tr '\n' ' ' <"$W/carried-ctl")" "paths 2 missing 1 missing-path records/x-planted.md figures 3 missing 1 missing-figure 9876543 " || return 1
}

s_cited() {
  note "## 5. the cited paths and the page links"
  git ls-tree -r --name-only HEAD >"$W/tree"
  note "files in the tree of HEAD: $(wc -l <"$W/tree")"
  SHOW="python3 -I -B w/p2check.py cited <tree of HEAD> README.md docs/reference-repair.md docs/autofit.md docs/measurements.md CONTRIBUTING.md CHANGELOG.md"
  run "$W/cited" python3 -I -B "$W/p2check.py" cited "$W/tree" README.md docs/reference-repair.md docs/autofit.md docs/measurements.md CONTRIBUTING.md CHANGELOG.md
  local n; n=$(sed -n 's/^cited \([0-9]*\) absent .*/\1/p' "$W/cited")
  must "every cited path is in the tree of HEAD (more than 0 cited, 0 absent)" same "$(head -n 1 "$W/cited")" "cited ${n:-0} absent 0" || return 1
  must "the check read cited paths" [ "${n:-0}" -gt 0 ] || return 1
  printf 'records/missing-planted.md, specs/0056 and docs/autofit.md\n' >"$W/ctl-cited.md"
  SHOW="python3 -I -B w/p2check.py cited <tree of HEAD> <planted text>"
  run "$W/cited-ctl" python3 -I -B "$W/p2check.py" cited "$W/tree" "$W/ctl-cited.md"
  control "the same check over a planted text finds the one missing path and passes a spec cited by number" \
    same "$(tr '\n' ' ' <"$W/cited-ctl")" "cited 3 absent 1 absent records/missing-planted.md " || return 1
  SHOW="python3 -I -B w/p2check.py links README.md <tree of HEAD>"
  run "$W/links" python3 -I -B "$W/p2check.py" links README.md "$W/tree"
  must "the README's three page links name the three pages, in the tree, and every label used is defined" \
    same "$(tr '\n' ' ' <"$W/links")" "links 3 link repair docs/reference-repair.md in-tree yes link autofit docs/autofit.md in-tree yes link measurements docs/measurements.md in-tree yes labels used 3 undefined 0 " || return 1
  must "the three pages are added by the code commit" \
    same "$(grep -c -x -E 'A	docs/(reference-repair|autofit|measurements)\.md' "$W/code-files")" 3 || return 1
  sed 's#blob/main/docs/autofit.md#blob/main/docs/autofit-missing.md#' README.md >"$W/ctl-README.md"
  SHOW="python3 -I -B w/p2check.py links <README with the autofit link moved to a page not in the tree> <tree of HEAD>"
  run "$W/links-ctl" python3 -I -B "$W/p2check.py" links "$W/ctl-README.md" "$W/tree"
  control "the same check reads the moved link as not in the tree" same "$(grep -c 'in-tree no$' "$W/links-ctl")" 1 || return 1
}

s_ascii() {
  note "## 6. no byte outside ASCII in the code commit's files"
  SHOW="python3 -I -B w/p2check.py nonascii <the ten files>"
  run "$W/nonascii" python3 -I -B "$W/p2check.py" nonascii $(cut -f2 "$W/code-files")
  must "the ten files hold 0 bytes outside ASCII" same "$(grep -c . "$W/nonascii"):$(tail -n 1 "$W/nonascii")" "11:total 0" || return 1
  printf 'caf\303\251\n' >"$W/ctl-nonascii.txt"
  run "$W/nonascii-ctl" python3 -I -B "$W/p2check.py" nonascii "$W/ctl-nonascii.txt"
  control "the same count reads a planted two-byte character as 2" same "$(tail -n 1 "$W/nonascii-ctl")" "total 2" || return 1
}

s_blocks() {
  note "## 7. the README's Rust blocks in their examples"
  local E=crates/emend/examples
  SHOW="python3 -I -B w/p2check.py blocks README.md $E/edit_cell.rs $E/repair_rows.rs $E/autofit_columns.rs"
  run "$W/blocks" python3 -I -B "$W/p2check.py" blocks README.md "$E/edit_cell.rs" "$E/repair_rows.rs" "$E/autofit_columns.rs"
  must "three blocks, each found whole in its example" \
    same "$(head -n 1 "$W/blocks"):$(grep -c 'found yes$' "$W/blocks"):$(sed -n 's/^block \([0-9]\) lines [0-9]* in \([a-z_.]*\) found yes$/\1 \2/p' "$W/blocks" | tr '\n' ' ')" \
    "blocks 3:3:1 edit_cell.rs 2 repair_rows.rs 3 autofit_columns.rs " || return 1
  SHOW="python3 -I -B w/p2check.py blocks README.md $E/repair_rows.rs $E/edit_cell.rs $E/autofit_columns.rs"
  run "$W/blocks-ctl" python3 -I -B "$W/p2check.py" blocks README.md "$E/repair_rows.rs" "$E/edit_cell.rs" "$E/autofit_columns.rs"
  control "the same check with the first two examples swapped finds the third block alone" same "$(grep -c 'found yes$' "$W/blocks-ctl")" 1 || return 1
  sed 's/columns set/column set/' "$E/autofit_columns.rs" >"$W/ctl-autofit_columns.rs"
  run "$W/blocks-ctl2" python3 -I -B "$W/p2check.py" blocks README.md "$E/edit_cell.rs" "$E/repair_rows.rs" "$W/ctl-autofit_columns.rs"
  control "the same check over a copy of autofit_columns.rs with one byte removed finds two blocks" same "$(grep -c 'found yes$' "$W/blocks-ctl2")" 2 || return 1
  SHOW="cargo metadata --format-version 1 --locked --offline --no-deps | <emend's example targets and their required-features>"
  run "$W/req" bash -c 'cargo metadata --format-version 1 --locked --offline --no-deps | python3 -I -B "$1"' _ "$W/req.py"
  must "the example entries: autofit_columns needs autofit, repair_rows needs rowcol and refs, edit_cell and new_workbook none" \
    same "$(tr '\n' ' ' <"$W/req")" "autofit_columns autofit edit_cell - new_workbook - repair_rows rowcol,refs " || return 1
}

s_examples() {
  note "## 8. the examples build and run"
  SHOW="CARGO_TARGET_DIR=<run>/target/main cargo build --locked --offline -p emend --features rowcol,refs,autofit --examples"
  run "$W/ex-build" env CARGO_TARGET_DIR="$TARGET/main" cargo build --locked --offline -p emend --features rowcol,refs,autofit --examples
  must "the examples build" same "$RC" 0 || return 1
  local X=$TARGET/main/debug/examples
  SHOW="<target>/debug/examples/new_workbook <run>/w/gen.xlsx"
  run "$W/ex-new" "$X/new_workbook" "$W/gen.xlsx"
  must "new_workbook writes a generated workbook" same "$RC:$([ -s "$W/gen.xlsx" ] && echo s)" "0:s" || return 1
  note "generated workbook: $(wc -c <"$W/gen.xlsx") bytes, sha256 $(sha_of "$W/gen.xlsx")"
  local e
  for e in edit_cell repair_rows autofit_columns; do
    SHOW="<target>/debug/examples/$e <run>/w/gen.xlsx <run>/w/$e.xlsx"
    run "$W/ex-$e" "$X/$e" "$W/gen.xlsx" "$W/$e.xlsx"
    must "$e exits 0 and writes an output" same "$RC:$([ -s "$W/$e.xlsx" ] && echo s)" "0:s" || return 1
    note "$e output: $(wc -c <"$W/$e.xlsx") bytes, sha256 $(sha_of "$W/$e.xlsx")"
  done
  must "edit_cell prints nothing, repair_rows its formulas line, autofit_columns its columns line" \
    same "$(wc -c <"$W/ex-edit_cell"):$(grep -c -x -E '[0-9]+ formulas changed' "$W/ex-repair_rows"):$(grep -c -x -E '[0-9]+ columns set' "$W/ex-autofit_columns")" "0:1:1" || return 1
  differ3() { ! cmp -s "$W/gen.xlsx" "$W/edit_cell.xlsx" && ! cmp -s "$W/gen.xlsx" "$W/repair_rows.xlsx" && ! cmp -s "$W/gen.xlsx" "$W/autofit_columns.xlsx"; }
  must "each output differs from the generated workbook" differ3 || return 1
  SHOW="<target>/debug/examples/edit_cell"
  run "$W/ex-usage" "$X/edit_cell"
  control "edit_cell with no argument exits 2 with its usage" same "$RC:$(cat "$W/ex-usage")" "2:usage: edit_cell <input> <output>" || return 1
}

s_gate() {
  note "## 9. the gate"
  SHOW="CARGO_TARGET_DIR=<run>/target/main scripts/check.sh"
  run "$W/gate" env CARGO_TARGET_DIR="$TARGET/main" scripts/check.sh
  must "the gate exits 0" same "$RC" 0 || return 1
  must "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$W/gate")" 9 || return 1
  printf 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n' >"$W/ctl-gate"
  control "the same count over a planted output that stopped at clippy is 3" same "$(grep -c -E "$PASS_RE" "$W/ctl-gate")" 3 || return 1
}

s_package() {
  note "## 10. the package list"
  mkdir -p "$W/arch-base" "$W/arch-head"
  git archive "$P1REC" | tar -x -C "$W/arch-base" || return 1
  git archive HEAD | tar -x -C "$W/arch-head" || return 1
  SHOW="(cd <run>/w/arch-base && CARGO_TARGET_DIR=<run>/target/arch cargo package -p emend --list --offline)"
  run "$W/list-base" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$W/arch-base" "$TARGET/arch"
  must "the list over an archive of the P1 record reads" same "$RC" 0 || return 1
  SHOW="(cd <run>/w/arch-head && CARGO_TARGET_DIR=<run>/target/arch cargo package -p emend --list --offline)"
  run "$W/list-head" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$W/arch-head" "$TARGET/arch"
  must "the list over an archive of HEAD reads" same "$RC" 0 || return 1
  grep -v '^warning' "$W/list-base" | sort >"$W/lb"; grep -v '^warning' "$W/list-head" | sort >"$W/lh"
  note "files listed: P1 record $(wc -l <"$W/lb"), HEAD $(wc -l <"$W/lh")"
  comm -13 "$W/lb" "$W/lh" >"$W/added"; comm -23 "$W/lb" "$W/lh" >"$W/removed"
  note "added: $(tr '\n' ' ' <"$W/added")"; note "removed: $(wc -l <"$W/removed")"
  must "HEAD's list is the P1 record's plus the two examples exactly" \
    same "$(tr '\n' ' ' <"$W/added"):$(wc -l <"$W/removed")" "examples/autofit_columns.rs examples/repair_rows.rs :0" || return 1
  must "the list holds no file under docs/ or tools/" same "$(grep -c -E '^(docs|tools)/' "$W/lh")" 0 || return 1
  { cat "$W/lh"; echo docs/autofit.md; } >"$W/ctl-list"
  control "the same count over a planted list with docs/autofit.md is 1" same "$(grep -c -E '^(docs|tools)/' "$W/ctl-list")" 1 || return 1
}

s_privacy() {
  note "## 11. the privacy scan and the end state"
  SHOW="scripts/privacy.sh --range ${P1REC:0:7}..${CODE:0:7}"
  run "$W/privacy" scripts/privacy.sh --range "$P1REC..$CODE"
  must "the privacy scan exits 0 and prints PASS privacy" same "$RC:$(tail -n 1 "$W/privacy")" "0:PASS privacy" || return 1
  must "it scanned 3 commits with 0 findings" grep -q -E '^privacy: 3 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy" || return 1
  run "$W/status-end" git status --porcelain
  must "the working tree is clean at the end" same "$(wc -c <"$W/status-end")" 0 || return 1
  must "HEAD did not move" same "$(git rev-parse HEAD)" "$CODE" || return 1
}

main() {
  note "## 0059 P2 run.log: the README restructure, the pages and the examples"
  note "mode $MODE; run $NAME; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "roots: <phase> <home>/.cache/emend-build/0059-p2; <run> <phase>/$NAME; <drafts> <home>/.cache/emend-planning/docs-draft; <repo> the repository"
  run "$W/self" sha256sum "$SELF"
  run "$W/rustc" rustc --version
  local s
  for s in s_env s_commits s_texts s_carried s_cited s_ascii s_blocks s_examples s_gate s_package s_privacy; do
    if ! "$s"; then note "STOP: $s found a check not as expected; no later step runs but the summary and the target removal"; STOPS=$((STOPS + 1)); break; fi
  done
  note "## summary"
  note "checks and controls not as expected: $FAILS"
  note "STOP lines: $STOPS"
  note "checks and controls as expected: $OKS"
  note "## 12. the target"
  if [ -d "$TARGET" ]; then
    run "$W/target-size" du -sh "$TARGET"
    rm -r "${TARGET:?}"
    note "removed: $([ -e "$TARGET" ] && echo no || echo yes)"
  else
    note "no target was built"
  fi
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if same "$FAILS:$STOPS" "0:0"; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  same "$FAILS:$STOPS" "0:0"
}
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 |
  sed -u -e "s#$DRAFT#<drafts>#g" -e "s#$RUN#<run>#g" -e "s#$P#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
