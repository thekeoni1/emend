#!/usr/bin/env bash
# Milestone 13 part 1 P1 (specs/0072-core-size-attribution.md, ruling A 8):
# the measurement run. It pushes nothing and changes nothing in the
# repository: it reads <repo> and writes under <run>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m13p1-p1-run.sh dry|logged <head>
#
# It covers: the commits on a887013 and what each holds; the core's sources
# and every manifest unchanged; the gate's nine steps, each by --only; the
# attribution script's test; the two probes stripped and with symbols; the
# ladder's eleven probes; the record; the record's sums added again; the
# planted controls; and the text scans.
#
# Lanes run side by side, each that builds with its own build directory:
# the gate's host and doc steps; its i686 step; its clippy, fmt, native,
# licences and hygiene steps; its privacy step and the range's scan; the two
# probes; the ladder, three builds at a time. Each writes a file, put into
# the log whole. The record and the controls need the probes and the ladder
# and follow them.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output; every line the script prints begins "# ". A check
# prints "# <what>: as-expected" or "# <what>: no"; a control "# control:
# <what>: ..."; "# FINDING: ..." is a result to report. The roots <run>,
# <phase>, <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m13p1-p1-run.sh dry|logged <head>"
[ "$#" -eq 2 ] && { [ "$1" = dry ] || [ "$1" = logged ]; } || { echo "$USAGE" >&2; exit 2; }
MODE=$1
HEAD_ARG=$2
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m13p1-p1
RUN=${RUN_DIR:?RUN_DIR names the run directory}
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
SELF=$(readlink -f "$0")
readonly NOTE=$PHASE/design-note.md
readonly NOTE_SHA=82c9ef37dd65a7500b2dffb54f045f56d940cea0360c0d78b51a377ddfaf5201
readonly I686=i686-unknown-linux-musl
readonly BASE=a887013
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly BUDGET=456360 CORE_WAS=989576 ZIPXML_WAS=533216 CEILING=458752
readonly CORE=probe-emend-format-write-xml ZIPXML=probe-zip-xml
readonly SPEC=specs/0072-core-size-attribution.md
readonly TOOL=scripts/size-attribution.py
# The commits on the base: subject, files. The logged run's doc commit is
# added here when planning gives the word.
readonly SUBJECTS=(
  "M13 part 1: the core's size attribution scoped (0072; ROADMAP)"
  "M13 part 1: P1's design note ruled, the word to code (0072 ruling A)"
  "M13 part 1 P1: the size attribution script and its test (0072 ruling A)"
  "M13 part 1: the dry run read, the word for the logged run (0072 ruling B)"
  "M13 part 1: a finding in the script, the second run (0072 ruling C)"
  "M13 part 1 P1: a compiler's label is no name (0072 ruling C 2)"
)
readonly FILES=(
  "ROADMAP.md $SPEC "
  "$SPEC "
  "scripts/size-attribution-test.py scripts/size-attribution.py "
  "$SPEC "
  "$SPEC "
  "scripts/size-attribution-test.py scripts/size-attribution.py "
)
readonly WANT_COUNT=${#SUBJECTS[@]}
# The ladder (ruling A 4): each probe and its features.
readonly LADDER="probe-emend-copy:emend probe-emend-edit:emend probe-emend-edit-xml:emend,xml
probe-emend-package-xml:emend,xml probe-emend-cells-xml:emend,xml probe-emend-cells-write-xml:emend,xml
probe-emend-styles-write-xml:emend,xml probe-emend-formulas-write-xml:emend,xml
probe-emend-sheets-write-xml:emend,xml probe-emend-fullstyles-write-xml:emend,xml $CORE:emend,xml"
readonly TEST_OKS=48
EMDASH=$(printf '\342\200\224')

FAILS=0
FINDINGS=0
SHOW=""
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
same() { [ "$1" = "$2" ]; }
run() {
  local f=$1; shift
  echo "\$ ${SHOW:-$*}"
  "$@" >"$f" 2>&1
  RC=$?
  cat "$f"
  SHOW=""
}
names() { sort "$1" | tr '\n' ' '; }
bytes_of() { if [ -f "$1" ]; then wc -c <"$1" | tr -d ' '; else echo missing; fi; }
nonascii_bytes() { [ -s "$1" ] || { echo "empty or missing"; return; }; tr -d '\t\n -~' <"$1" | wc -c | tr -d ' '; }
trailers_ok() {
  [ "$(grep -c '^Co-Authored-By:' "$1")" = 1 ] && [ "$(grep -c '^Claude-Session:' "$1")" = 0 ] &&
    [ "$(sed -e '/^$/d' "$1" | tail -n 1)" = "$COAUTH" ]
}
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | grep -q -x -F "$2 sha256 $h"
}
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
sha() { sha256sum <"$1" | cut -d' ' -f1; }

header() {
  note "M13 part 1 P1, run log ($SPEC, ruling A 8)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>; <run>/t-* are the lanes' build directories"
  note "root: <phase> stands for <home>/.cache/emend-build/m13p1-p1"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m13p1-p1-run.sh $MODE $HEAD_ARG"
  note "script sha256: $(sha "$SELF")"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  check "the design note is the one ruling A accepts (sha256 ${NOTE_SHA:0:8}...)" same "$(sha "$NOTE")" "$NOTE_SHA"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version; ld --version | head -n 1; c++filt --version | head -n 1; size --version | head -n 1'
  check "rustc is the pinned channel" grep -q -F "rustc $(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml) (" "$RUN/toolchain"
  local free
  free=$(df -B1 --output=avail "$PHASE" | tail -n 1 | tr -d ' ')
  check "at least 40 GiB free before building" [ "$free" -ge $((40 * 1024 * 1024 * 1024)) ]
}

commits() {
  note "## HEAD and the commits on $BASE"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$BASE..$TOP"
  check "the range $BASE..HEAD holds exactly $WANT_COUNT commits, in a straight line" same "$(git rev-list --count "$BASE..$TOP"):$(git rev-list --min-parents=2 --count "$BASE..$TOP")" "$WANT_COUNT:0"
  mapfile -t LIST < <(git rev-list --reverse "$BASE..$TOP")
  local i c s f
  for i in "${!SUBJECTS[@]}"; do
    c=${LIST[$i]:-none}; s=${c:0:7}
    check "commit $((i + 1)) ($s) has the subject: ${SUBJECTS[$i]}" same "$(git log -1 --format=%s "$c" 2>/dev/null)" "${SUBJECTS[$i]}"
    git diff --name-only "$c^" "$c" >"$RUN/files-$i"
    check "commit $((i + 1)) ($s) names exactly: ${FILES[$i]}" same "$(names "$RUN/files-$i")" "${FILES[$i]}"
    git log -1 --format=%B "$c" >"$RUN/msg-$i"
    check "commit $((i + 1)) ($s) message: no non-ASCII byte, the one trailer last" eval '[ "$(nonascii_bytes "$RUN/msg-$i")" = 0 ] && trailers_ok "$RUN/msg-$i"'
    case ${FILES[$i]} in *"$SPEC "*)
      for f in ${FILES[$i]}; do check "commit $((i + 1)) ($s) names $f with its blob's sha256 (rule GN)" gn_ok "$c" "$f"; done ;;
    esac
  done
  accept "the GN check refuses a path the message does not name" not gn_ok "${LIST[0]}" README.md
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$RUN/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is $BASE: nothing is pushed" same "$(cat "$RUN/remote")" "$(git rev-parse "$BASE")"
  SHOW="git diff --stat $BASE HEAD -- crates tools Cargo.toml Cargo.lock rust-toolchain.toml .cargo scripts/check.sh"
  run "$RUN/code-diff" git diff --stat "$BASE" "$TOP" -- crates tools Cargo.toml Cargo.lock rust-toolchain.toml .cargo scripts/check.sh
  check "no file of the crates, the tools, the manifests, the profile or the gate changed" same "$(bytes_of "$RUN/code-diff")" 0
}

gate_steps() {
  local st
  for st in "$@"; do
    SHOW="CARGO_TARGET_DIR=<run>/t-$LANE scripts/check.sh --only $st"
    run "$RUN/gate-$st" env CARGO_TARGET_DIR="$RUN/t-$LANE" CARGO_BUILD_JOBS=4 scripts/check.sh --only "$st"
    check "the gate's step $st exits 0 and prints its PASS line" eval '[ "$RC" = 0 ] && grep -q -E "^PASS $st( \(.*\))?$" "$RUN/gate-$st"'
  done
}
lane_host() { gate_steps host doc; }
lane_i686() { gate_steps i686; }
lane_lint() { gate_steps fmt hygiene native licences clippy; }
lane_privacy() {
  SHOW="scripts/privacy.sh --range $BASE..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$(git rev-parse "$BASE")..$TOP"
  check "the range's scan exits 0 over $WANT_COUNT commits with 0 findings" eval '[ "$RC" = 0 ] && grep -q -E "^privacy: $WANT_COUNT commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"'
  gate_steps privacy
}

# one_probe <short name> <probe> <features>: stripped as the budget is
# measured, then with symbols (the note's section 1).
one_probe() {
  local k=$1 p=$2 f=$3 t=$RUN/t-probe-$1
  local flags="-C strip=none -C link-arg=-Wl,--emit-relocs -C link-arg=-Wl,-Map="
  SHOW="CARGO_TARGET_DIR=<run>/t-probe-$k cargo build --locked -p size-probe --bin $p --features $f --profile size --target $I686"
  run "$RUN/build-$k" env CARGO_TARGET_DIR="$t" CARGO_BUILD_JOBS=3 cargo build --locked -p size-probe --bin "$p" --features "$f" --profile size --target "$I686"
  check "$p, stripped, is built" same "$RC" 0
  cp "$t/$I686/size/$p" "$RUN/$k.stripped"
  SHOW="CARGO_TARGET_DIR=<run>/t-probe-$k cargo rustc --locked -p size-probe --bin $p --features $f --profile size --target $I686 -- $flags<run>/$k.map"
  # shellcheck disable=SC2086
  run "$RUN/rustc-$k" env CARGO_TARGET_DIR="$t" CARGO_BUILD_JOBS=3 cargo rustc --locked -p size-probe --bin "$p" --features "$f" --profile size --target "$I686" -- ${flags}"$RUN/$k.map"
  check "$p, with symbols, is built" same "$RC" 0
  cp "$t/$I686/size/$p" "$RUN/$k.symbols"
  SHOW="size -A <run>/$k.stripped"
  run "$RUN/size-$k" size -A "$RUN/$k.stripped"
  note "sha256 of <run>/$k.stripped $(sha "$RUN/$k.stripped")"
  note "sha256 of <run>/$k.symbols $(sha "$RUN/$k.symbols")"
  note "sha256 of <run>/$k.map $(sha "$RUN/$k.map")"
}
lane_core() { one_probe core "$CORE" emend,xml; }
lane_zipxml() { one_probe zipxml "$ZIPXML" xml; }

one_step() {
  local p=${1%%:*} f=${1#*:} t rc
  t=$RUN/t-ladder/$p
  CARGO_TARGET_DIR=$t CARGO_BUILD_JOBS=2 cargo build --locked -p size-probe --bin "$p" --features "$f" --profile size --target "$I686" >"$RUN/ladder-$p.log" 2>&1
  rc=$?
  size -A "$t/$I686/size/$p" >"$RUN/ladder-$p.size" 2>&1
  echo "$p $rc $(awk '$1 == "Total" { print $2 }' "$RUN/ladder-$p.size")" >"$RUN/ladder-$p.row"
}
lane_ladder() {
  export -f one_step
  export RUN I686
  note "each probe: CARGO_TARGET_DIR=<run>/t-ladder/<probe> cargo build --locked -p size-probe --bin <probe> --features <its set> --profile size --target $I686, then size -A; three at a time"
  # shellcheck disable=SC2086
  printf '%s\n' $LADDER | xargs -P 3 -I{} bash -c 'one_step "$1"' _ {}
  local x p n=0
  : >"$RUN/ladder"
  for x in $LADDER; do
    p=${x%%:*}; n=$((n + 1))
    note "features ${x#*:}: $(cat "$RUN/ladder-$p.row")"
    check "$p is built" grep -q -E "^$p 0 [0-9]+$" "$RUN/ladder-$p.row"
    awk '{ print $1, $3 }' "$RUN/ladder-$p.row" >>"$RUN/ladder"
  done
  check "the ladder has eleven steps" same "$n:$(wc -l <"$RUN/ladder" | tr -d ' ')" 11:11
}
lane_test() {
  run "$RUN/tool-test" python3 -I -B scripts/size-attribution-test.py
  check "the script's test exits 0 with $TEST_OKS lines ok, none FAIL, and PASS last" same "$RC:$(grep -c '^ok ' "$RUN/tool-test"):$(grep -c '^FAIL' "$RUN/tool-test"):$(tail -n 1 "$RUN/tool-test")" "0:$TEST_OKS:0:size-attribution-test: PASS"
}

attribute() { # <core symbols> <core map> <ladder> [more]: the script on this run's files
  local s=$1 m=$2 l=$3; shift 3
  python3 -I -B "$TOOL" --core "$RUN/core.stripped" "$s" "$m" --base "$RUN/zipxml.stripped" "$RUN/zipxml.symbols" "$RUN/zipxml.map" \
    --ladder "$l" --commit "$TOP" --date "$(date -u +%Y-%m-%d)" "$@"
}

record() {
  note "## the budget and the record"
  local c z b
  c=$(total_of "$RUN/size-core"); z=$(total_of "$RUN/size-zipxml"); b=$((c - z))
  note "the core's budget at HEAD: $CORE $c - $ZIPXML $z = $b, $((CEILING - b)) under the ceiling $CEILING"
  check "the core probe is $CORE_WAS, the zip-xml probe $ZIPXML_WAS, the budget $BUDGET, unchanged" same "$c:$z:$b" "$CORE_WAS:$ZIPXML_WAS:$BUDGET"
  accept "the same check refuses a budget one byte off" not same "$c:$z:$((b + 1))" "$CORE_WAS:$ZIPXML_WAS:$BUDGET"
  check "the ladder's last step is the core probe's figure" same "$(tail -n 1 "$RUN/ladder")" "$CORE $c"
  SHOW="python3 -I -B $TOOL --core <run>/core.stripped <run>/core.symbols <run>/core.map --base <run>/zipxml.stripped <run>/zipxml.symbols <run>/zipxml.map --ladder <run>/ladder --commit $TOP --date <today> --units <run>/units.txt"
  echo "\$ $SHOW"
  attribute "$RUN/core.symbols" "$RUN/core.map" "$RUN/ladder" --units "$RUN/units.txt" >"$RUN/record.md" 2>"$RUN/record.err"
  RC=$?
  cat "$RUN/record.md" "$RUN/record.err"
  local line
  while IFS= read -r line; do finding "${line#FINDING: }"; done < <(grep '^FINDING: ' "$RUN/record.err")
  check "the script exits 0 with nothing on standard error" same "$RC:$(bytes_of "$RUN/record.err")" 0:0
  check "both builds with symbols have the stripped builds' sections, by size and content" same "$(grep -c "sections equal in size and, the build id's apart, in content$" "$RUN/record.md")" 2
  check "every owner is in a group" grep -q -x "Owners in no group: none\." "$RUN/record.md"
  check "the record's budget line is the budget" grep -q -F "the one less the other: $BUDGET" "$RUN/record.md"
  # The sums, added again from the printed rows: the table by kind of byte
  # gives each owner's four kinds, the owners' table the rows with no owner.
  local kinds flat
  kinds=$(awk -F ' *[|] *' '/^By kind of byte/ { f = 1 } /^## / { f = 0 } f && $3 ~ /^-?[0-9]+$/ { c += $3 + $4 + $5 + $6; a += $7 + $8 + $9 + $10 } END { print c, a }' "$RUN/record.md")
  flat=$(awk -F ' *[|] *' '/^## The owners/ { f = 1 } /^Owners in no group/ { f = 0 } f && $2 ~ /^(padding|section|unwind) / { a += $3; c += $4; z += $5 } END { print c, a, z }' "$RUN/record.md")
  note "added again: owners by kind $kinds; no owner $flat (core probe, added)"
  check "the owners and the rows with no owner sum to $CORE_WAS, and what they add to $BUDGET" same "$(echo "$kinds $flat" | awk '{ print $1 + $3, $2 + $4 }')" "$CORE_WAS $BUDGET"
  check "no row with no owner is below 0 in either probe" same "$(awk -F ' *[|] *' '/^## The owners/ { f = 1 } /^Owners in no group/ { f = 0 } f && $2 ~ /^(padding|section|unwind) / && ($4 < 0 || $5 < 0)' "$RUN/record.md" | wc -l | tr -d ' ')" 0
  check "the pieces' list sums with those rows to the core probe" same "$(awk 'NR > 1 { s += $2 + $3 } END { print s }' "$RUN/units.txt")" "$(echo "$kinds" | cut -d' ' -f1)"
}

controls() {
  note "## the planted controls"
  local at
  at=$(readelf -SW "$RUN/core.symbols" | sed -n 's/^ *\[ *[0-9]*\] \.text  *PROGBITS  *[0-9a-f]* \([0-9a-f]*\) .*/\1/p')
  python3 -I -B - "$RUN" "$((16#$at + 4096))" <<'PY'
import sys
run, at = sys.argv[1], int(sys.argv[2])
def put(name, old, new):
    assert old != new, name + ": the planted change changes nothing"
    open(f"{run}/ctl-{name}", "wb").write(new)
s, m = (open(f"{run}/core.{x}", "rb").read() for x in ("symbols", "map"))
put("byte", s, s[:at] + bytes([s[at] ^ 1]) + s[at + 1:])
lines = m.split(b"\n")
i = next(i for i, x in enumerate(lines) if x.startswith(b" .text._R") and b"emend7package5Parts8write_to" in x.replace(b"NtB", b"") or x.startswith(b" .text._R") and x.endswith(b"8write_to"))
j = i + 1 if len(lines[i].split()) > 1 else i + 2
put("map-line", m, b"\n".join(lines[:i] + lines[j:]))
put("crate-symbols", s, s.replace(b"_5emend", b"_5emenx"))
put("crate-map", m, m.replace(b"_5emend", b"_5emenx"))
PY
  accept "the changed copies are written, each differing from its source" same "$?" 0
  attribute "$RUN/ctl-byte" "$RUN/core.map" "$RUN/ladder" >"$RUN/ctl-1" 2>"$RUN/ctl-1e"; RC=$?
  cat "$RUN/ctl-1e"
  accept "one byte changed in .text of the build with symbols is a finding, exit 1" same "$RC:$(cat "$RUN/ctl-1e")" "1:FINDING: the core probe: .text: the same size, another content"
  attribute "$RUN/core.symbols" "$RUN/ctl-map-line" "$RUN/ladder" >"$RUN/ctl-2" 2>"$RUN/ctl-2e"; RC=$?
  cat "$RUN/ctl-2e"
  accept "a map with one function's line removed is refused, exit 2" same "$RC:$(cat "$RUN/ctl-2e")" "2:size-attribution: the core probe: the map leaves out a symbol of .text"
  attribute "$RUN/core.symbols" "$RUN/zipxml.map" "$RUN/ladder" >"$RUN/ctl-3" 2>"$RUN/ctl-3e"; RC=$?
  cat "$RUN/ctl-3e"
  accept "the other probe's map is refused, exit 2" eval '[ "$RC" = 2 ] && grep -q -F "the map is not this file'"'"'s" "$RUN/ctl-3e"'
  attribute "$RUN/ctl-crate-symbols" "$RUN/ctl-crate-map" "$RUN/ladder" >"$RUN/ctl-4" 2>"$RUN/ctl-4e"; RC=$?
  cat "$RUN/ctl-4e"
  accept "functions renamed to an unknown crate are a finding, exit 1" eval '[ "$RC" = 1 ] && grep -q -x "FINDING: an owner in no group: emenx" "$RUN/ctl-4e"'
  awk -v p="$CORE" '$1 == p { $2 += 1 } { print }' "$RUN/ladder" >"$RUN/ctl-ladder"
  attribute "$RUN/core.symbols" "$RUN/core.map" "$RUN/ctl-ladder" >"$RUN/ctl-5" 2>"$RUN/ctl-5e"; RC=$?
  cat "$RUN/ctl-5e"
  accept "a ladder that ends one byte off is refused, exit 2" eval '[ "$RC" = 2 ] && grep -q -F "the ladder ends at" "$RUN/ctl-5e"'
  { cat "$RUN/record.md"; echo "$HOME/planted"; } >"$RUN/ctl-path"
  accept "the scan for the home path finds a planted one" grep -q -F "$HOME" "$RUN/ctl-path"
  check "the map, kept outside the tree, does hold it" grep -q -F "$HOME" "$RUN/core.map"
}

scans() {
  note "## the text scans"
  local f
  for f in "$RUN/record.md" "$RUN/units.txt" "$REPO/$TOOL" "$REPO/scripts/size-attribution-test.py" "$SELF"; do
    check "${f##*/}: no non-ASCII byte, no U+2014, no address, no home path" eval '[ "$(nonascii_bytes "$f")" = 0 ] && ! grep -q -F "$EMDASH" "$f" && ! grep -q -E "$EMAIL_RE" "$f" && ! grep -q -F "$HOME" "$f"'
  done
  printf 'x control%sexample.invalid y\n' "$AT" >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end, HEAD has not moved" same "$(bytes_of "$RUN/status-end"):$(git rev-parse HEAD)" "0:$TOP"
}

lane_out() {
  local l=$1 a b
  cat "$RUN/lane-$l"
  check "the lane $l ran to its end" grep -q -E "^# lane $l ended " "$RUN/lane-$l"
  a=$(grep -c -E '^# .*: as-expected$' "$RUN/lane-$l"); b=$(grep -c -E '^# .*: no$' "$RUN/lane-$l")
  note "lane $l: as expected $a, not as expected $b"
  FAILS=$((FAILS + b))
}

main() {
  cd "$REPO" || return 1
  local l
  local -A pid
  header
  commits || return 1
  readonly TOP
  local LANES="test core zipxml ladder host i686 lint privacy"
  note "## the lanes, side by side: $LANES. The output of each follows, whole."
  for l in $LANES; do
    { LANE=$l; "lane_$l"; note "lane $l ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } >"$RUN/lane-$l" 2>&1 &
    pid[$l]=$!
  done
  for l in test core zipxml ladder; do wait "${pid[$l]}"; lane_out "$l"; done
  record
  controls
  for l in host i686 lint privacy; do wait "${pid[$l]}"; lane_out "$l"; done
  check "the gate printed PASS for each of its nine steps, once" same "$(cat "$RUN"/gate-* | grep '^PASS ' | awk '{ print $2 }' | sort | tr '\n' ' ')" "clippy doc fmt host hygiene i686 licences native privacy "
  scans
  for l in "$RUN"/t-*; do rm -r "${l:?}"; done
  note "the build directories are removed: $(ls -d "$RUN"/t-* >/dev/null 2>&1 && echo no || echo yes)"
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
