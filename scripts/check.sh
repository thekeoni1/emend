#!/usr/bin/env bash
# emend gate. Prints one "PASS <step>" or "FAIL <step>: <reason>" line per
# step and exits non-zero at the first failure. Runs from any directory.
# --quick skips the i686 and clippy steps, for local iteration only; logs
# handed to planning come from a full run.
# --ci runs steps 1 to 8 and skips step 9, the privacy gate, because the
# private denylist never leaves the maintainer's machine. It is for the CI
# workflow; every local push procedure still runs the full gate
# (specs/0003-ci.md). --quick and --ci cannot be combined.
set -euo pipefail

readonly USAGE="usage: scripts/check.sh [--quick | --ci | --only <step>]"
# The nine step names, in the order the gate runs them. --only names one.
readonly STEPS="host i686 fmt clippy doc native licences hygiene privacy"
QUICK=0
CI=0
ONLY=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --quick) QUICK=1 ;;
    --ci) CI=1 ;;
    --only)
      # --only takes a value, so it is parsed with a shift rather than in the
      # value-less loop this replaced (specs/0007-gate-self-test.md).
      [ "$#" -ge 2 ] || { echo "$USAGE" >&2; exit 2; }
      ONLY=$2
      shift
      ;;
    *)
      echo "$USAGE" >&2
      exit 2
      ;;
  esac
  shift
done
if [ "$QUICK" -eq 1 ] && [ "$CI" -eq 1 ]; then
  echo "$USAGE" >&2
  exit 2
fi
if [ -n "$ONLY" ]; then
  # --only runs one step, so it cannot be combined with a mode that selects a
  # different set of steps.
  if [ "$QUICK" -eq 1 ] || [ "$CI" -eq 1 ]; then
    echo "$USAGE" >&2
    exit 2
  fi
  # A step name that is not one of the eight is a usage error, not a silent
  # no-op that would report success without running anything.
  case " $STEPS " in
    *" $ONLY "*) ;;
    *) echo "$USAGE" >&2; exit 2 ;;
  esac
fi

# wanted <step>: whether this run should perform that step. Without --only
# every step is wanted; with it, exactly one is. The ANTHROPIC_API_KEY check
# below is not a step and always runs.
wanted() {
  [ -z "$ONLY" ] || [ "$ONLY" = "$1" ]
}

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# A missing toolchain or target must fail, never download (specs/0001).
export RUSTUP_AUTO_INSTALL=0
# Logs carry no colour or other control bytes (specs/0001).
export CARGO_TERM_COLOR=never

# ANTHROPIC_API_KEY is checked before any step, so a key never reaches a
# build script or test. The value is never printed.
if [ -n "${ANTHROPIC_API_KEY+set}" ]; then
  echo "FAIL hygiene: ANTHROPIC_API_KEY is set in the environment"
  exit 1
fi

readonly I686=i686-unknown-linux-musl
readonly SYS_ALLOWLIST=scripts/sys-allowlist.txt
OUT=$(mktemp -d)
trap 'rm -rf "$OUT"' EXIT

# fail <step> <reason> [output file]: print the FAIL line, show the tail of
# the command output on stderr, and stop.
fail() {
  echo "FAIL $1: $2"
  if [ -n "${3:-}" ] && [ -s "$3" ]; then
    tail -n 60 "$3" | sed 's/^/    /' >&2
  fi
  exit 1
}

# quiet <step> <output file> <command...>: run the command with its output
# captured, and fail the step if it exits non-zero.
quiet() {
  local step=$1 out=$2
  shift 2
  "$@" >"$out" 2>&1 || fail "$step" "'$*' exited non-zero" "$out"
}

# executed_tests <cargo test output>: print how many tests ran (passed plus
# failed, summed over every "test result:" line). Exits 2 on a grep error.
executed_tests() {
  local lines rc=0
  lines=$(LC_ALL=C /usr/bin/grep -E '^test result: ' "$1") || rc=$?
  if [ "$rc" -ge 2 ]; then
    return 2
  fi
  printf '%s\n' "$lines" |
    awk '{ for (i = 1; i < NF; i++) if ($(i + 1) ~ /^(passed|failed);$/) n += $i } END { print n + 0 }'
}

if wanted host; then
quiet host "$OUT/host-build" cargo build --workspace --all-targets
quiet host "$OUT/host-test" cargo test --workspace
echo "PASS host"
fi

if wanted i686; then
if [ "$QUICK" -eq 1 ]; then
  echo "SKIP i686: --quick"
else
  quiet i686 "$OUT/i686-build" cargo build --workspace --all-targets --target "$I686"
  quiet i686 "$OUT/i686-test" cargo test --workspace --target "$I686"
  if ! ran=$(executed_tests "$OUT/i686-test"); then
    fail i686 "could not read the test output" "$OUT/i686-test"
  fi
  if [ "$ran" -eq 0 ]; then
    fail i686 "zero tests executed on $I686" "$OUT/i686-test"
  fi
  echo "PASS i686"
fi
fi

if wanted fmt; then
quiet fmt "$OUT/fmt" cargo fmt --all --check -- --color never
echo "PASS fmt"
fi

if wanted clippy; then
if [ "$QUICK" -eq 1 ]; then
  echo "SKIP clippy: --quick"
else
  quiet clippy "$OUT/clippy" cargo clippy --workspace --all-targets -- -D warnings
  echo "PASS clippy"
fi
fi

if wanted doc; then
# Step 5: the doc comments build with no rustdoc warning, so a broken
# intra-doc link or a public item linking a private one fails the gate rather
# than waiting for a reader (specs/0009-package-layer.md, P3 ruling 4: no
# step of the gate read a doc comment, and the tree carried one such warning
# from P1 until that ruling). --quick keeps the step: it is cheap once the
# build is warm.
# The flag goes through `env` rather than as a prefix on the `quiet` call: an
# assignment before a shell FUNCTION persists in the shell afterwards, and
# this way the FAIL line names the flag it ran with.
quiet doc "$OUT/doc" env RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps
echo "PASS doc"
fi

if wanted native; then
# Step 6: no C build tooling in the dependency tree, and no -sys or _sys
# crate outside the allowlist. Adding to the allowlist needs a planning
# ruling. --all-features shows crates behind features nothing enables.
[ -f "$SYS_ALLOWLIST" ] || fail native "$SYS_ALLOWLIST is missing"
cargo tree --workspace --target all -e normal,build --all-features --prefix none \
  >"$OUT/tree" 2>"$OUT/tree-err" ||
  fail native "'cargo tree' exited non-zero" "$OUT/tree-err"
names=$(awk 'NF { print $1 }' "$OUT/tree" | sort -u)
banned=$(printf '%s\n' "$names" |
  awk '$0 == "cc" || $0 == "cmake" || $0 == "pkg-config" || $0 == "pkg_config"' | tr '\n' ' ')
if [ -n "$banned" ]; then
  fail native "C build tooling in the dependency tree: ${banned% }" "$OUT/tree"
fi
allowlisted=""
unlisted=""
for crate in $(printf '%s\n' "$names" | awk '/[-_]sys$/'); do
  if awk -v c="$crate" '$0 !~ /^[[:space:]]*(#|$)/ && $1 == c { found = 1 } END { exit !found }' "$SYS_ALLOWLIST"; then
    allowlisted="$allowlisted $crate"
  else
    unlisted="$unlisted $crate"
  fi
done
if [ -n "$unlisted" ]; then
  fail native "-sys or _sys crate not in $SYS_ALLOWLIST:$unlisted" "$OUT/tree"
fi
allowlisted=${allowlisted# }
echo "PASS native (allowlisted -sys: ${allowlisted:-none})"
fi

if wanted licences; then
# Step 7: every package's licence expression, workspace members included,
# passes against the allowed identifiers. Do not widen the list without a
# planning ruling.
cargo metadata --format-version 1 --all-features >"$OUT/metadata.json" 2>"$OUT/metadata-err" ||
  fail licences "'cargo metadata' exited non-zero" "$OUT/metadata-err"
if ! python3 -I -B - "$OUT/metadata.json" >"$OUT/licences" 2>&1 <<'PY'; then
import json
import re
import sys

ALLOWED = {
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "Zlib",
    "Unicode-3.0",
    "Unicode-DFS-2016",
}
OPERATORS = {"(", ")", "AND", "OR", "WITH"}


def passes(expr):
    """Evaluate an SPDX expression; raise ValueError on bad syntax."""
    toks = re.findall(r"\(|\)|[^\s()]+", expr)
    pos = 0

    def peek():
        return toks[pos] if pos < len(toks) else None

    def take():
        nonlocal pos
        if pos >= len(toks):
            raise ValueError("unexpected end")
        pos += 1
        return toks[pos - 1]

    def any_of():
        ok = all_of()
        while peek() == "OR":
            take()
            right = all_of()
            ok = ok or right
        return ok

    def all_of():
        ok = term()
        while peek() == "AND":
            take()
            right = term()
            ok = ok and right
        return ok

    def term():
        tok = take()
        if tok == "(":
            ok = any_of()
            if take() != ")":
                raise ValueError("missing )")
            return ok
        if tok in OPERATORS:
            raise ValueError("unexpected " + tok)
        if peek() == "WITH":
            take()
            exception = take()
            if exception in OPERATORS:
                raise ValueError("bad exception")
            return tok + " WITH " + exception in ALLOWED
        return tok in ALLOWED

    result = any_of()
    if pos != len(toks):
        raise ValueError("unexpected " + toks[pos])
    return result


packages = json.load(open(sys.argv[1]))["packages"]
failures = []
for pkg in sorted(packages, key=lambda p: (p["name"], p["version"])):
    label = pkg["name"] + " " + pkg["version"]
    expr = pkg.get("license")
    if not expr:
        verdict, reason = "NOT allowed", label + " (no licence)"
    else:
        try:
            ok = passes(expr)
            verdict, reason = ("allowed", None) if ok else ("NOT allowed", label + " (" + expr + ")")
        except ValueError as err:
            verdict, reason = "NOT allowed", label + " (" + expr + ": " + str(err) + ")"
    print(label + ": " + (expr or "<none>") + ": " + verdict)
    if reason:
        failures.append(reason)
if failures:
    print("; ".join(failures))
    sys.exit(1)
PY
  fail licences "$(tail -n 1 "$OUT/licences")" "$OUT/licences"
fi
echo "PASS licences"
fi

if wanted hygiene; then
# Step 8: repository hygiene. It reads what would be committed (the index),
# never follows a symlink, and runs a positive control for every grep form
# before using it. Exit 2 or more from any grep is an error, never zero hits.
# ANTHROPIC_API_KEY is checked before step 1.
EMDASH=$(printf '\342\200\224')
# Office and spreadsheet extensions, alone or followed by #, ~, : or a further
# extension (lock files, backups and download metadata). Keep in step with
# scripts/privacy.sh and .gitignore.
readonly OFFICE_RE='\.(xlsx|xlsm|xltx|xltm|xlsb|xls|ods|csv|tsv|fods|ots|xlt|xla|xlam|numbers)($|[#~.:])'
# Download metadata beside a file copied from Windows, matched with -i. It
# fails wherever it is, tests/fixtures/ included.
readonly ZONE_RE=':zone[.]identifier$'
readonly FIXTURES_RE='(^|/)tests/fixtures/'
: >"$OUT/hygiene-err"
rc=0
# The control repository runs with the caller's git environment unset; git
# sets some of these variables when it runs hooks. index_dash uses GITC.
readonly GIT_CLEAN=(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE
  -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES -u GIT_COMMON_DIR git)
GITC=(git)

# hgrep <output file> <grep args...>: /usr/bin/grep under LC_ALL=C; sets rc.
hgrep() {
  local out=$1
  shift
  rc=0
  LC_ALL=C /usr/bin/grep "$@" >"$out" 2>>"$OUT/hygiene-err" || rc=$?
}

# index_dash <repo dir> <output file>: NUL-separated paths in the index whose
# content holds the U+2014 bytes. Text files come from git grep --cached -I,
# so binary files are skipped. git grep skips symlinks, so each symlink's
# blob (its target string) is checked here; the link is never followed.
# Sets rc to 0 (found), 1 (none) or 2 (error).
index_dash() {
  local repo=$1 out=$2 entry meta path sha lrc
  rc=0
  (cd "$repo" && LC_ALL=C "${GITC[@]}" grep --cached --no-color -I -l -z -F -e "$EMDASH") \
    >"$out" 2>>"$OUT/hygiene-err" || rc=$?
  if [ "$rc" -ge 2 ]; then
    return 0
  fi
  if ! "${GITC[@]}" -C "$repo" ls-files -s -z >"$OUT/stage.z" 2>>"$OUT/hygiene-err"; then
    rc=2
    return 0
  fi
  while IFS= read -r -d '' entry; do
    meta=${entry%%$'\t'*}
    path=${entry#*$'\t'}
    if [ "${meta%% *}" != 120000 ]; then
      continue
    fi
    sha=$(printf '%s\n' "$meta" | awk '{ print $2 }')
    if ! "${GITC[@]}" -C "$repo" cat-file blob "$sha" >"$OUT/link-target" 2>>"$OUT/hygiene-err"; then
      rc=2
      return 0
    fi
    lrc=0
    LC_ALL=C /usr/bin/grep -q -F -e "$EMDASH" "$OUT/link-target" 2>>"$OUT/hygiene-err" || lrc=$?
    if [ "$lrc" -ge 2 ]; then
      rc=2
      return 0
    fi
    if [ "$lrc" -eq 0 ]; then
      printf '%s\0' "$path" >>"$out"
    fi
  done <"$OUT/stage.z"
  if [ -s "$out" ]; then rc=0; else rc=1; fi
}

# quoted <NUL-separated path file>: the paths as git ls-files prints them
# without -z, so non-ASCII bytes appear quoted; space-separated.
quoted() {
  local p list=""
  while IFS= read -r -d '' p; do
    list="$list $(git -c core.quotepath=true ls-files -- ":(literal)$p")"
  done <"$1"
  printf '%s' "${list# }"
}

# Positive controls, one per grep form, before any real check.
CTL=$OUT/controls
mkdir -p "$CTL"
printf 'plain\000bad\001path\000' >"$CTL/ctrl.z"
hgrep "$CTL/o-ctrl" -z -c -P '[\x01-\x1f\x7f]' "$CTL/ctrl.z"
[ "$rc" -eq 0 ] || fail hygiene "positive control failed: control byte in a path (grep exit $rc)" "$OUT/hygiene-err"
printf 'x/b.XLSX\000c.txt\000.~lock.d.ods#\000e.Csv.bak\000f.xlsxy\000g.xlsx:Zone.Identifier\000' >"$CTL/office.z"
hgrep "$CTL/o-office" -z -i -E "$OFFICE_RE" "$CTL/office.z"
if [ "$rc" -ne 0 ] || [ "$(tr '\000' ' ' <"$CTL/o-office")" != "x/b.XLSX .~lock.d.ods# e.Csv.bak g.xlsx:Zone.Identifier " ]; then
  fail hygiene "positive control failed: office extension (grep exit $rc)" "$OUT/hygiene-err"
fi
printf 'a.xlsx:Zone.Identifier\000b.txt\000tests/fixtures/c.ods:ZONE.IDENTIFIER\000d:Zone.Identifier.txt\000' >"$CTL/zone.z"
hgrep "$CTL/o-zone" -z -c -i -E "$ZONE_RE" "$CTL/zone.z"
if [ "$rc" -ne 0 ] || [ "$(tr -d '\000\n' <"$CTL/o-zone")" != 2 ]; then
  fail hygiene "positive control failed: Zone.Identifier paths (grep exit $rc)" "$OUT/hygiene-err"
fi
printf 'tools/tests/fixtures/a.xlsx\000b.xlsx\000' >"$CTL/fixtures.z"
hgrep "$CTL/o-fixtures" -z -v -E "$FIXTURES_RE" "$CTL/fixtures.z"
if [ "$rc" -ne 0 ] || [ "$(tr '\000' '\n' <"$CTL/o-fixtures")" != b.xlsx ]; then
  fail hygiene "positive control failed: tests/fixtures/ exception (grep exit $rc)" "$OUT/hygiene-err"
fi
printf 'docs/Emend-Testing/x.txt\000' >"$CTL/corpus.z"
hgrep "$CTL/o-corpus" -z -c -i -F -e emend-testing "$CTL/corpus.z"
[ "$rc" -eq 0 ] || fail hygiene "positive control failed: emend-testing in any case (grep exit $rc)" "$OUT/hygiene-err"
"${GIT_CLEAN[@]}" init -q "$CTL/repo" 2>>"$OUT/hygiene-err" ||
  fail hygiene "could not create the control repository" "$OUT/hygiene-err"
printf 'dash %s here\n' "$EMDASH" >"$CTL/repo/text.txt"
ln -s "target-$EMDASH" "$CTL/repo/link"
"${GIT_CLEAN[@]}" -C "$CTL/repo" add text.txt link 2>>"$OUT/hygiene-err" ||
  fail hygiene "could not stage the control repository" "$OUT/hygiene-err"
rm "$CTL/repo/text.txt"
GITC=("${GIT_CLEAN[@]}")
index_dash "$CTL/repo" "$CTL/o-index"
GITC=(git)
if [ "$rc" -ne 0 ] || [ "$(tr '\000' ' ' <"$CTL/o-index")" != "text.txt link " ]; then
  fail hygiene "positive control failed: U+2014 in the index and in a symlink target (exit $rc)" "$OUT/hygiene-err"
fi

git ls-files -z >"$OUT/tracked.z" 2>>"$OUT/hygiene-err" ||
  fail hygiene "'git ls-files' exited non-zero" "$OUT/hygiene-err"

# Tracked paths holding a control byte, newline included, fail before any
# other path check. Only their number is reported.
hgrep "$OUT/ctrl-count" -z -c -P '[\x01-\x1f\x7f]' "$OUT/tracked.z"
[ "$rc" -lt 2 ] || fail hygiene "grep error while checking tracked paths for control bytes (exit $rc)" "$OUT/hygiene-err"
if [ "$rc" -eq 0 ]; then
  fail hygiene "$(tr -d '\000\n' <"$OUT/ctrl-count") tracked path(s) contain control bytes (paths not printed)"
fi

hgrep "$OUT/office-all.z" -z -i -E "$OFFICE_RE" "$OUT/tracked.z"
[ "$rc" -lt 2 ] || fail hygiene "grep error while matching office extensions (exit $rc)" "$OUT/hygiene-err"
hgrep "$OUT/office.z" -z -v -E "$FIXTURES_RE" "$OUT/office-all.z"
[ "$rc" -lt 2 ] || fail hygiene "grep error while applying the tests/fixtures/ exception (exit $rc)" "$OUT/hygiene-err"
# A workbook's file name could be private, so only the count is printed.
if [ -s "$OUT/office.z" ]; then
  fail hygiene "$(tr -cd '\000' <"$OUT/office.z" | wc -c) office file(s) tracked outside tests/fixtures/ (paths not printed)"
fi

# Download metadata can carry a private file name and download URL, so it
# fails wherever it is, and only the count is printed.
hgrep "$OUT/zone-count" -z -c -i -E "$ZONE_RE" "$OUT/tracked.z"
[ "$rc" -lt 2 ] || fail hygiene "grep error while matching Zone.Identifier paths (exit $rc)" "$OUT/hygiene-err"
if [ "$rc" -eq 0 ]; then
  fail hygiene "$(tr -d '\000\n' <"$OUT/zone-count") tracked Zone.Identifier file(s) (paths not printed)"
fi

# A corpus path could carry a private name, so only the count is printed.
hgrep "$OUT/corpus-count" -z -c -i -F -e emend-testing "$OUT/tracked.z"
[ "$rc" -lt 2 ] || fail hygiene "grep error while matching tracked paths (exit $rc)" "$OUT/hygiene-err"
if [ "$rc" -eq 0 ]; then
  fail hygiene "$(tr -d '\000\n' <"$OUT/corpus-count") tracked path(s) containing emend-testing (paths not printed)"
fi

index_dash . "$OUT/dash.z"
[ "$rc" -lt 2 ] || fail hygiene "error while scanning the index for U+2014" "$OUT/hygiene-err"
if [ "$rc" -eq 0 ]; then
  fail hygiene "U+2014 in tracked file(s): $(quoted "$OUT/dash.z")"
fi

# The toolchain pin, read three times (specs/0029-engineering-close.md,
# "MSRV (decision 1)", and specs/0001 "Rules for every phase"): the channel
# of rust-toolchain.toml, every version the CI workflow installs or names
# with --toolchain, and the workspace's rust-version. Each is read from the
# index, as the checks above read it, and the three must be one value; a
# move is a recorded decision, never a side effect of a toolchain install.
# pins <toolchain file> <workflow file> <manifest file>: prints the three
# readings, tab-separated (a reading that is missing or not single prints
# "-"); returns 0 when they are one value, 1 when not.
pins() {
  local channel ci manifest
  channel=$(awk '/^channel = "[^"]*"$/ { n++; v = $3 } END { gsub(/"/, "", v); print (n == 1 ? v : "-") }' "$1")
  ci=$(awk '{ for (i = 1; i < NF; i++) if (($i == "install" && $(i - 1) == "toolchain") || $i == "--toolchain") seen[$(i + 1)] = 1 }
    END { n = 0; for (v in seen) { n++; w = v } print (n == 1 ? w : "-") }' "$2")
  manifest=$(awk '/^\[/ { inpkg = ($0 == "[workspace.package]") }
    inpkg && /^rust-version = "[^"]*"$/ { n++; v = $3 }
    END { gsub(/"/, "", v); print (n == 1 ? v : "-") }' "$3")
  printf '%s\t%s\t%s\n' "$channel" "$ci" "$manifest"
  [ "$channel" != - ] && [ "$channel" = "$ci" ] && [ "$channel" = "$manifest" ]
}
# Positive controls: three files that agree, then the same with the CI pin
# moved, which must be refused.
printf '[toolchain]\nchannel = "9.9.9"\n' >"$CTL/pin-toolchain"
printf '      run: |\n          rustup toolchain install 9.9.9 --profile minimal\n          rustup target list --installed --toolchain 9.9.9\n' >"$CTL/pin-ci"
printf '[workspace]\nmembers = []\n\n[workspace.package]\nedition = "2024"\nrust-version = "9.9.9"\n\n[profile.size]\n' >"$CTL/pin-manifest"
pins "$CTL/pin-toolchain" "$CTL/pin-ci" "$CTL/pin-manifest" >"$CTL/o-pins" ||
  fail hygiene "positive control failed: three agreeing toolchain pins read as disagreeing ($(cat "$CTL/o-pins"))"
sed 's/install 9\.9\.9/install 9.9.8/' "$CTL/pin-ci" >"$CTL/pin-ci-moved"
if pins "$CTL/pin-toolchain" "$CTL/pin-ci-moved" "$CTL/pin-manifest" >"$CTL/o-pins-moved"; then
  fail hygiene "positive control failed: a CI pin moved from the toolchain file read as agreeing"
fi
for f in rust-toolchain.toml .github/workflows/ci.yml Cargo.toml; do
  git show ":$f" >"$OUT/pin-$(basename "$f")" 2>>"$OUT/hygiene-err" ||
    fail hygiene "cannot read $f from the index" "$OUT/hygiene-err"
done
if ! pins "$OUT/pin-rust-toolchain.toml" "$OUT/pin-ci.yml" "$OUT/pin-Cargo.toml" >"$OUT/pins"; then
  fail hygiene "the toolchain pins disagree (rust-toolchain.toml channel, CI workflow, workspace rust-version): $(tr '\t' ' ' <"$OUT/pins")"
fi

# The crates' minimum Rust, read four times (specs/0051-msrv.md, "The
# change (P2)", item 4; specs/0066 ruling A 11): the rust-version of the
# [package] tables of crates/emend and crates/emend-calc, the one version the
# msrv workflow installs, and the version after "with Rust " in the README.
# Each is read from the index and the four must be one value.
# msrv_versions <crate manifest> <crate manifest> <workflow file> <readme>:
# prints the four readings, tab-separated (a reading that is missing or not
# single prints "-"); returns 0 when they are one value, 1 when not.
msrv_versions() {
  local manifest manifest2 wf readme
  manifest=$(awk '/^\[/ { inpkg = ($0 == "[package]") }
    inpkg && /^rust-version = "[^"]*"$/ { n++; v = $3 }
    END { gsub(/"/, "", v); print (n == 1 ? v : "-") }' "$1")
  manifest2=$(awk '/^\[/ { inpkg = ($0 == "[package]") }
    inpkg && /^rust-version = "[^"]*"$/ { n++; v = $3 }
    END { gsub(/"/, "", v); print (n == 1 ? v : "-") }' "$2")
  wf=$(awk '{ for (i = 1; i < NF; i++) if ($i == "install" && $(i - 1) == "toolchain") seen[$(i + 1)] = 1 }
    END { n = 0; for (v in seen) { n++; w = v } print (n == 1 ? w : "-") }' "$3")
  readme=$(LC_ALL=C /usr/bin/grep -o -E 'with Rust [0-9][0-9.]*[0-9]' "$4" |
    awk '{ n++; v = $3 } END { print (n == 1 ? v : "-") }')
  printf '%s\t%s\t%s\t%s\n' "$manifest" "$manifest2" "$wf" "$readme"
  [ "$manifest" != - ] && [ "$manifest" = "$manifest2" ] && [ "$manifest" = "$wf" ] && [ "$manifest" = "$readme" ]
}
# Positive controls: four files that agree, then the same with the README's
# version moved, and with the second manifest's moved, each of which must be
# refused.
printf '[package]\nname = "x"\nrust-version = "9.9"\n\n[dependencies]\n' >"$CTL/msrv-manifest"
printf '[package]\nname = "y"\nrust-version = "9.9"\n\n[dependencies]\n' >"$CTL/msrv-manifest2"
printf '      run: |\n          rustup toolchain install 9.9 --profile minimal --no-self-update\n          rustc +9.9 --version\n' >"$CTL/msrv-wf"
printf 'The crate builds and passes its tests with Rust 9.9 and later\n(`x`).\n' >"$CTL/msrv-readme"
msrv_versions "$CTL/msrv-manifest" "$CTL/msrv-manifest2" "$CTL/msrv-wf" "$CTL/msrv-readme" >"$CTL/o-msrv" ||
  fail hygiene "positive control failed: four agreeing minimum Rust versions read as disagreeing ($(tr '\t' ' ' <"$CTL/o-msrv"))"
sed 's/with Rust 9\.9/with Rust 9.8/' "$CTL/msrv-readme" >"$CTL/msrv-readme-moved"
if msrv_versions "$CTL/msrv-manifest" "$CTL/msrv-manifest2" "$CTL/msrv-wf" "$CTL/msrv-readme-moved" >"$CTL/o-msrv-moved"; then
  fail hygiene "positive control failed: a README minimum Rust moved from the manifest's read as agreeing"
fi
sed 's/rust-version = "9\.9"/rust-version = "9.8"/' "$CTL/msrv-manifest2" >"$CTL/msrv-manifest2-moved"
if msrv_versions "$CTL/msrv-manifest" "$CTL/msrv-manifest2-moved" "$CTL/msrv-wf" "$CTL/msrv-readme" >"$CTL/o-msrv-moved2"; then
  fail hygiene "positive control failed: a second manifest's minimum Rust moved from the first's read as agreeing"
fi
for f in crates/emend/Cargo.toml crates/emend-calc/Cargo.toml .github/workflows/msrv.yml README.md; do
  git show ":$f" >"$OUT/msrv-$(echo "$f" | tr '/' '-')" 2>>"$OUT/hygiene-err" ||
    fail hygiene "cannot read $f from the index" "$OUT/hygiene-err"
done
if ! msrv_versions "$OUT/msrv-crates-emend-Cargo.toml" "$OUT/msrv-crates-emend-calc-Cargo.toml" "$OUT/msrv-.github-workflows-msrv.yml" "$OUT/msrv-README.md" >"$OUT/msrv"; then
  fail hygiene "the minimum Rust versions disagree (emend's rust-version, emend-calc's, msrv workflow, README): $(tr '\t' ' ' <"$OUT/msrv")"
fi
echo "PASS hygiene"
fi

if wanted privacy; then
# Step 9: the privacy gate over every commit reachable from HEAD. The denylist
# override is for negative tests only, so the gate refuses to run with it.
# In CI mode the step is skipped: the private denylist never leaves the
# maintainer's machine, and the local pre-push hook is the privacy guard.
if [ "$CI" -eq 1 ]; then
  echo "SKIP privacy: --ci (the private denylist never leaves the maintainer's machine)"
  exit 0
fi
if [ -n "${EMEND_PRIVATE_DENYLIST+set}" ]; then
  fail privacy "EMEND_PRIVATE_DENYLIST is set"
fi
rc=0
scripts/privacy.sh >"$OUT/privacy" 2>&1 </dev/null || rc=$?
if [ "$rc" -eq 1 ]; then
  fail privacy "scripts/privacy.sh reported findings" "$OUT/privacy"
fi
if [ "$rc" -ne 0 ]; then
  fail privacy "scripts/privacy.sh exited $rc" "$OUT/privacy"
fi
echo "PASS privacy"
fi
