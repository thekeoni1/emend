#!/usr/bin/env bash
# specs/0060-size-figures-at-one-commit.md P1, "The measurement (P1)": every
# size probe of the workspace measured once at one commit, built stripped for
# i686-unknown-linux-musl as the earlier size records built them (the
# twenty-nine of Milestone 8 part 2's record, records/logs/m8p2-p3/size.log,
# and the Milestone 10 builds of the 0.2.0 gate, records/logs/m10p5-p4:
# rowcol with refs, autofit, autofit's read build), with the refs probe
# Milestone 10 part 1 added. The build command is the 0.2.0 gate's form.
#
# Usage: RUN_DIR=<dir> bash 0060-p1-run.sh run <commit>
#
# Writes RUN_DIR/run.log and RUN_DIR/record.md (RUN_DIR must not exist and
# must be under the phase directory). <commit> must be HEAD and the tree
# clean. It builds into RUN_DIR/target and removes it last. It changes no
# file of the repository; the record is copied into records/ by hand after
# the run, with its name printed by the run.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>,
# <run>, <phase>, <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> bash 0060-p1-run.sh run <commit>"
MODE=${1:-}
AT_ARG=${2:-}
RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || [ "$MODE" != run ]; then echo "$USAGE" >&2; exit 2; fi
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup size stat cp df du rm"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/0060-p1
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
readonly TR=$RUN/target
readonly W=$RUN/work
readonly BINS=$RUN/bins
readonly REC=$RUN/record.md
mkdir -p "$W" "$BINS" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

# The 0.2.0 gate's release commit, whose gate log measured the budget.
readonly GATE_AT=8cfdf2d04aec619e9ecea17c038b106ed5a131e4
readonly GATE_LOG=records/logs/m10p5-p4/gate.log
readonly M8_REC=records/size-m8p2-2026-11-10-8065795.md
readonly I686=i686-unknown-linux-musl
readonly CEILING=458752
readonly WANT_BUDGET=456360
readonly LIMIT=2000
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
# The earlier readings as the stop report quoted them from the two primaries;
# the run reads each one from its primary again and checks it equals these.
declare -A WANT_EARLIER=(
  [dates]=4840 [metadata]=52032 [rules]=48856 [tables]=48592 [comments]=66388
  [images]=58008 [richtext]=13624 [sheetprops]=27188 [copy]=13492 [charts]=168128
  [rowcol]=76792 [read]=113224 [refs]=58332 [autofit]=104040 [autofit-read]=54000
)

FAILS=0
FINDINGS=0
STOP=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); FINDING_TEXT+=("$1"); }
FINDING_TEXT=()
same() { [ "$1" = "$2" ]; }
digits() { [[ "$1" =~ ^[0-9]+$ ]]; }
# run <file> <command...>: print "$ <command>" (or SHOW), run it with stdout
# and stderr into <file>, print the file; sets RC.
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
NULWARN="ignored null"
NULWARN="$NULWARN byte"
readonly NULWARN
fixture() {
  local f=$1; shift
  # shellcheck disable=SC2059
  printf -- "$@" >"$f"
  local okf=no
  # shellcheck disable=SC2059
  [ -s "$f" ] && cmp -s "$f" <(printf -- "$@") && okf=yes
  check "the fixture $(basename "$f") was written as meant and is not empty" same "$okf" yes
}
# The readers of a `size -A` output: the Total line's figure, the .text
# line's figure, and the count of symbol or debug sections (0 when stripped).
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
text_of() { awk '$1 == ".text" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }
# abs <n>
abs() { if [ "$1" -lt 0 ]; then echo $((-$1)); else echo "$1"; fi; }

# The builds: label, binary, features (empty for none). The first
# twenty-nine are Milestone 8 part 2's, in its order and with its feature
# sets (records/logs/m8p2-p3/size.log, features_of); the last four are
# Milestone 10's: the refs probe (records/size-m10p3-2026-12-10-63a5d3d.md)
# and the 0.2.0 gate's rowcol,refs, autofit and readautofit builds.
BUILDS=(
  "zip probe-zip -"
  "zipxml probe-zip-xml xml"
  "zipxmlwrite probe-zip-xml-write xml"
  "emendcopy probe-emend-copy emend"
  "edit probe-emend-edit emend"
  "editxml probe-emend-edit-xml emend,xml"
  "package probe-emend-package-xml emend,xml"
  "cells probe-emend-cells-xml emend,xml"
  "cellswrite probe-emend-cells-write-xml emend,xml"
  "styles probe-emend-styles-write-xml emend,xml"
  "dates probe-emend-dates-write-xml dates"
  "formulas probe-emend-formulas-write-xml emend,xml"
  "sheets probe-emend-sheets-write-xml emend,xml"
  "fullstyles probe-emend-fullstyles-write-xml emend,xml"
  "format probe-emend-format-write-xml emend,xml"
  "rowcol probe-emend-rowcol-write-xml rowcol"
  "metadata probe-emend-metadata-write-xml metadata"
  "rules probe-emend-rules-write-xml rules"
  "tables probe-emend-tables-write-xml tables"
  "comments probe-emend-comments-write-xml comments"
  "images probe-emend-images-write-xml images"
  "richtext probe-emend-richtext-write-xml richtext"
  "richcomment probe-emend-richcomment-write-xml comments,richtext"
  "sheetprops probe-emend-sheetprops-write-xml sheetprops"
  "printnames probe-emend-printnames-write-xml metadata,sheetprops"
  "read probe-emend-read-write-xml read"
  "copy probe-emend-copy-write-xml copy"
  "copycomments probe-emend-copycomments-write-xml copy,comments"
  "charts probe-emend-charts-write-xml charts"
  "refs probe-emend-refs-write-xml refs"
  "rowcolrefs probe-emend-rowcol-write-xml rowcol,refs"
  "autofit probe-emend-autofit-write-xml autofit"
  "readautofit probe-emend-readautofit-write-xml autofit"
)
declare -A FILEB SECT TEXT BIN FEAT

header() {
  note "specs/0060 P1 run log (specs/0060-size-figures-at-one-commit.md, \"The measurement (P1)\")"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/0060-p1, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/0060-p1-run.sh $MODE $AT_ARG"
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
  run "$W/cargo" cargo --version
}

# commit: sets AT.
commit_check() {
  note "## the commit"
  AT=$(git rev-parse --verify "$AT_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  run "$W/head" git log -1 --format='%H %s' "$AT"
  check "the commit is HEAD" same "$AT" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0
  [ "$AT" = "$(git rev-parse HEAD)" ] && [ ! -s "$W/status" ] || return 1
  note "## nothing the probes link changed since the 0.2.0 gate's commit"
  SHOW="git diff --name-only $GATE_AT $AT -- crates/emend/src crates/emend/template Cargo.lock tools/size-probe rust-toolchain.toml"
  run "$W/lib-names" git diff --name-only "$GATE_AT" "$AT" -- crates/emend/src crates/emend/template Cargo.lock tools/size-probe rust-toolchain.toml
  check "the library's sources, the lock file, the probes and the toolchain pin are the gate commit's (no name)" same "$RC:$(wc -c <"$W/lib-names" | tr -d ' ')" "0:0"
  SHOW="git diff --name-only $GATE_AT $AT -- Cargo.toml crates/emend/Cargo.toml"
  run "$W/man-names" git diff --name-only "$GATE_AT" "$AT" -- Cargo.toml crates/emend/Cargo.toml
  SHOW="git diff $GATE_AT $AT -- Cargo.toml crates/emend/Cargo.toml"
  run "$W/man-diff" git diff "$GATE_AT" "$AT" -- Cargo.toml crates/emend/Cargo.toml
  # The manifests' changes since then are specs/0059's alone: the root's
  # exclude of tools/umya-roundtrip and the crate's two examples. Every added
  # or removed line, file headers aside, is one of these.
  grep -E '^[-+]' "$W/man-diff" | grep -v -E '^(\+\+\+|---) ' >"$W/man-lines"
  printf '%s\n' \
    '+# The umya-spreadsheet comparison program is a package of its own, with its' \
    '+# own workspace and lock file, outside this workspace' \
    '+# (specs/0059-umya-comparison-and-docs.md, "Decisions" 1).' \
    '+exclude = ["tools/umya-roundtrip"]' \
    '+    "examples/repair_rows.rs",' \
    '+    "examples/autofit_columns.rs",' \
    "+# The README's two feature examples (specs/0059, \"P2: the brief's points\"," \
    "+# point 2), packaged with their sections; edit_cell and new_workbook stay" \
    '+# out of the package (specs/0053 ruling B).' \
    '+[[example]]' \
    '+name = "repair_rows"' \
    '+required-features = ["rowcol", "refs"]' \
    '+' \
    '+[[example]]' \
    '+name = "autofit_columns"' \
    '+required-features = ["autofit"]' \
    '+' >"$W/man-want"
  check "the manifests' changed lines since then are specs/0059's exclude and two examples, exactly" eval '[ -s "$W/man-lines" ] && cmp -s "$W/man-lines" "$W/man-want"'
  # The size profile and the crate's features, read at both commits.
  sect() { git show "$1:$2" | awk -v h="$3" '$0 == h { on = 1; print; next } /^\[/ { on = 0 } on'; }
  check "the root's [profile.size] is the gate commit's, and strips" eval '[ -n "$(sect "$AT" Cargo.toml "[profile.size]")" ] && same "$(sect "$AT" Cargo.toml "[profile.size]")" "$(sect "$GATE_AT" Cargo.toml "[profile.size]")" && sect "$AT" Cargo.toml "[profile.size]" | grep -q -x "strip = true"'
  check "the crate's [features] is the gate commit's" eval '[ -n "$(sect "$AT" crates/emend/Cargo.toml "[features]")" ] && same "$(sect "$AT" crates/emend/Cargo.toml "[features]")" "$(sect "$GATE_AT" crates/emend/Cargo.toml "[features]")"'
  printf 'a\n[x]\nb\nc\n[y]\nd\n' >"$RUN/ctl-sect"
  accept "the section reader over a planted file gives exactly [x] b c" same "$(awk -v h='[x]' '$0 == h { on = 1; print; next } /^\[/ { on = 0 } on' "$RUN/ctl-sect" | tr '\n' ' ')" "[x] b c "
  printf '+x\n' >"$RUN/ctl-man"
  accept "the manifest lines test refuses a planted other line" not cmp -s "$RUN/ctl-man" "$W/man-want"
}

probes_listed() {
  note "## every probe binary of tools/size-probe is built"
  grep -E '^name = "probe-' tools/size-probe/Cargo.toml | sed -E 's/^name = "(.*)"$/\1/' | sort >"$W/bins-manifest"
  local b
  for b in "${BUILDS[@]}"; do set -- $b; echo "$2"; done | sort -u >"$W/bins-built"
  SHOW="comm -3 <the manifest's probe binaries> <the binaries built>"
  run "$W/bins-comm" comm -3 "$W/bins-manifest" "$W/bins-built"
  note "probe binaries in the manifest: $(wc -l <"$W/bins-manifest" | tr -d ' '); builds: ${#BUILDS[@]}"
  check "the manifest names 32 probe binaries and every one is built" eval '[ "$(wc -l <"$W/bins-manifest" | tr -d " ")" = 32 ] && [ ! -s "$W/bins-comm" ]'
  check "33 builds: the twenty-nine, the refs probe and the three Milestone 10 builds" same "${#BUILDS[@]}" 33
}

builds() {
  note "## the builds for $I686, one target directory, each binary copied out after its build"
  local b label bin feat f
  for b in "${BUILDS[@]}"; do
    set -- $b; label=$1; bin=$2; feat=$3
    BIN[$label]=$bin; FEAT[$label]=$feat
    if [ "$feat" = - ]; then
      SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked -p size-probe --bin $bin --profile size --target $I686"
      run "$W/build-$label" env CARGO_TARGET_DIR="$TR" cargo build --locked -p size-probe --bin "$bin" --profile size --target "$I686"
    else
      SHOW="CARGO_TARGET_DIR=<target-root> cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
      run "$W/build-$label" env CARGO_TARGET_DIR="$TR" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    fi
    check "the $label build exits 0" same "$RC" 0
    check "the $label build prints no warning" same "$(grep -c -E '^warning' "$W/build-$label")" 0
    SHOW="cp <target-root>/$I686/size/$bin <run>/bins/$label"
    run "$W/cp-$label" cp "$TR/$I686/size/$bin" "$BINS/$label"
    SHOW="stat -c %s <run>/bins/$label"
    run "$W/stat-$label" stat -c %s "$BINS/$label"
    SHOW="size -A <run>/bins/$label"
    run "$W/size-$label" size -A "$BINS/$label"
    f="$W/size-$label"
    FILEB[$label]=$(tail -n 1 "$W/stat-$label"); SECT[$label]=$(total_of "$f"); TEXT[$label]=$(text_of "$f")
    check "the $label figures were read (digits)" eval 'digits "${FILEB[$label]}" && digits "${SECT[$label]}" && digits "${TEXT[$label]}"'
    check "the $label binary is stripped (no symbol or debug section)" same "$(unstripped_of "$f")" 0
    note "probe $label ($bin, features ${feat}): file $(printf %s "${FILEB[$label]}"), sections ${SECT[$label]}, .text ${TEXT[$label]}"
  done
  fixture "$RUN/ctl-size" 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n'
  accept "the readers take exactly 12345, 10 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(text_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 10 1"
  check "the two rowcol builds are two binaries (rowcol,refs larger)" eval '[ "${SECT[rowcolrefs]}" -gt "${SECT[rowcol]}" ]'
}

# The earlier readings, read from the primaries at the commit.
earlier() {
  note "## the earlier readings, read from their primaries"
  SHOW="git show $AT:$M8_REC | grep -F \"feature's cost, \""
  run "$W/m8-costs" bash -c 'git show "$1:$2" | grep -F "feature'"'"'s cost, "' _ "$AT" "$M8_REC"
  SHOW="git show $AT:$GATE_LOG | grep -E '^# (probe [a-z]+: |refs cost: |autofit cost over )'"
  run "$W/gate-figs" bash -c 'git show "$1:$2" | grep -E "^# (probe [a-z]+: |refs cost: |autofit cost over )"' _ "$AT" "$GATE_LOG"
  declare -g -A EARLIER SOURCE
  local k v
  for k in dates metadata rules tables comments images richtext sheetprops copy charts; do
    v=$(grep -F "| the \`$k\` feature's cost, " "$W/m8-costs" | awk -F'|' '{ gsub(/ /, "", $3); print $3 }')
    EARLIER[$k]=$v; SOURCE[$k]="\`$M8_REC\`"
  done
  gp() { awk -v k="$1" '$2 == "probe" && $3 == k":" { print $4 }' "$W/gate-figs"; }
  GP_FORMAT=$(gp format); GP_ROWCOL=$(gp rowcol); GP_ROWCOLREFS=$(gp rowcolrefs); GP_READ=$(gp read); GP_AUTOFIT=$(gp autofit); GP_READAUTOFIT=$(gp readautofit)
  check "the gate log's six probe figures were read (digits)" eval 'for x in "$GP_FORMAT" "$GP_ROWCOL" "$GP_ROWCOLREFS" "$GP_READ" "$GP_AUTOFIT" "$GP_READAUTOFIT"; do digits "$x" || exit 1; done'
  EARLIER[rowcol]=$((GP_ROWCOL - GP_FORMAT)); EARLIER[read]=$((GP_READ - GP_FORMAT))
  EARLIER[refs]=$(awk '$2 == "refs" && $3 == "cost:" { print $NF }' "$W/gate-figs")
  EARLIER[autofit]=$(awk '$2 == "autofit" && $6 == "core:" { print $NF }' "$W/gate-figs")
  EARLIER[autofit-read]=$(awk '$2 == "autofit" && $5 == "read:" { print $NF }' "$W/gate-figs")
  for k in rowcol read refs autofit autofit-read; do SOURCE[$k]="\`$GATE_LOG\`"; done
  note "the gate log's rowcol cost: $GP_ROWCOL - $GP_FORMAT = ${EARLIER[rowcol]}; its read cost: $GP_READ - $GP_FORMAT = ${EARLIER[read]}"
  for k in dates rowcol metadata rules tables comments images richtext sheetprops read copy charts refs autofit autofit-read; do
    check "the earlier reading of $k is ${WANT_EARLIER[$k]} (read ${EARLIER[$k]:-none})" same "${EARLIER[$k]:-none}" "${WANT_EARLIER[$k]}"
  done
  printf '| the `dates` feature'"'"'s cost, `a` over `b`, outside the budget | 4840 | 4096 | 4400 |\n' >"$RUN/ctl-m8"
  accept "the record reader takes exactly 4840 from a planted row" same "$(grep -F "| the \`dates\` feature's cost, " "$RUN/ctl-m8" | awk -F'|' '{ gsub(/ /, "", $3); print $3 }')" 4840
}

COSTS=()
costs() {
  note "## the budget"
  BUDGET=$((${SECT[format]} - ${SECT[zipxml]}))
  note "the budget: probe-emend-format-write-xml ${SECT[format]} - probe-zip-xml ${SECT[zipxml]} = $BUDGET, $((CEILING - BUDGET)) under the ceiling $CEILING"
  if [ "$BUDGET" = "$WANT_BUDGET" ]; then
    ok "the budget is $WANT_BUDGET, the 0.2.0 gate's"
  else
    finding "the budget is $BUDGET, not the 0.2.0 gate's $WANT_BUDGET; no library code changed since that gate: a STOP"
    STOP=1
  fi
  note "## the costs"
  # name, minuend label, subtrahend label, what it is over
  COSTS=(
    "dates dates styles the styles probe"
    "rowcol rowcol format the core probe"
    "metadata metadata format the core probe"
    "rules rules format the core probe"
    "tables tables format the core probe"
    "comments comments format the core probe"
    "images images format the core probe"
    "richtext richtext format the core probe"
    "sheetprops sheetprops format the core probe"
    "read read format the core probe"
    "copy copy format the core probe"
    "charts charts format the core probe"
    "refs rowcolrefs rowcol a build that has rowcol"
    "autofit autofit format the core probe"
    "autofit-read readautofit read a build that has read"
  )
  declare -g -A COST DIFF
  local c k a s over d
  for c in "${COSTS[@]}"; do
    set -- $c; k=$1; a=$2; s=$3; shift 3; over=$*
    COST[$k]=$((${SECT[$a]} - ${SECT[$s]}))
    d=$((${COST[$k]} - ${EARLIER[$k]})); DIFF[$k]=$d
    note "cost $k: ${BIN[$a]} (${FEAT[$a]}) ${SECT[$a]} - ${BIN[$s]} (${FEAT[$s]}) ${SECT[$s]} = ${COST[$k]}; earlier ${EARLIER[$k]}, difference $d"
    if [ "$(abs "$d")" -gt "$LIMIT" ]; then
      finding "the $k cost is ${COST[$k]}, $d against its earlier reading ${EARLIER[$k]}, more than $LIMIT"
    fi
  done
  accept "abs reads 2001 from -2001 and 7 from 7" same "$(abs -2001) $(abs 7)" "2001 7"
  note "## the 0.2.0 gate's six probes against this run's (not judged)"
  note "format: gate $GP_FORMAT, now ${SECT[format]}; rowcol: gate $GP_ROWCOL, now ${SECT[rowcol]}; rowcolrefs: gate $GP_ROWCOLREFS, now ${SECT[rowcolrefs]}"
  note "read: gate $GP_READ, now ${SECT[read]}; autofit: gate $GP_AUTOFIT, now ${SECT[autofit]}; readautofit: gate $GP_READAUTOFIT, now ${SECT[readautofit]}"
}

record() {
  note "## the record"
  local date short name
  date=$(date -u +%Y-%m-%d); short=$(git rev-parse --short=7 "$AT")
  name="size-0060-$date-$short.md"
  RECNAME=$name
  {
    printf '# Size, specs/0060 P1: %s-%s\n\n' "$date" "$short"
    printf 'The stripped `%s` sizes of every size probe of the workspace,\n' "$I686"
    printf 'measured once at %s by `records/logs/0060-p1/run.log`\n' "$AT"
    printf '(`specs/0060-size-figures-at-one-commit.md`, "The measurement (P1)").\n'
    printf 'Each build is `cargo build --locked -p size-probe --bin <probe> --features\n'
    printf '<set> --profile size --target %s` into one fresh target\n' "$I686"
    printf 'directory, the 0.2.0 gate'"'"'s form (`%s`); the binary is\n' "$GATE_LOG"
    printf 'copied out after its build and measured with `stat -c %%s` and `size -A`.\n'
    printf 'The first twenty-nine builds are Milestone 8 part 2'"'"'s, with its feature\n'
    printf 'sets (`records/logs/m8p2-p3/size.log`); the refs probe is Milestone 10\n'
    printf 'part 1'"'"'s; the last three are the 0.2.0 gate'"'"'s Milestone 10 builds. What\n'
    printf 'each probe does is described in `%s` and the\n' "$M8_REC"
    printf 'Milestone 10 size records. No library source, lock file, probe source or\n'
    printf 'toolchain pin changed since the 0.2.0 gate'"'"'s commit %s.\n\n' "$GATE_AT"
    printf '## The probes\n\n'
    printf '| Binary | Features | File bytes | Section bytes | .text bytes |\n'
    printf '| --- | --- | --- | --- | --- |\n'
    local b label
    for b in "${BUILDS[@]}"; do
      set -- $b; label=$1
      printf '| `%s` | %s | %s | %s | %s |\n' "${BIN[$label]}" "$( [ "${FEAT[$label]}" = - ] && echo none || echo "\`${FEAT[$label]}\`")" "${FILEB[$label]}" "${SECT[$label]}" "${TEXT[$label]}"
    done
    printf '\n## The budget\n\n'
    printf 'The core probe over `probe-zip-xml`: %s - %s = %s section bytes,\n' "${SECT[format]}" "${SECT[zipxml]}" "$BUDGET"
    printf '%s under the ceiling of %s. ' "$((CEILING - BUDGET))" "$CEILING"
    if [ "$BUDGET" = "$WANT_BUDGET" ]; then
      printf 'The 0.2.0 gate measured %s; equal.\n' "$WANT_BUDGET"
    else
      printf 'The 0.2.0 gate measured %s; a FINDING and a stop.\n' "$WANT_BUDGET"
    fi
    printf '\n## The costs\n\n'
    printf 'Each cost in section bytes, its subtraction written out, against its\n'
    printf 'newest earlier reading: the 0.2.0 gate (`%s`) for\n' "$GATE_LOG"
    printf '`rowcol`, `read`, `refs` and `autofit`, Milestone 8 part 2'"'"'s record\n'
    printf '(`%s`) for the rest. A difference above\n' "$M8_REC"
    printf '%s section bytes either way is a FINDING, recorded and not fixed.\n\n' "$LIMIT"
    printf '| Feature | Over | Subtraction | Cost | Earlier | Difference | Judgment |\n'
    printf '| --- | --- | --- | --- | --- | --- | --- |\n'
    local c k a s over j fname
    for c in "${COSTS[@]}"; do
      set -- $c; k=$1; a=$2; s=$3; shift 3; over=$*
      fname=${k%-read}
      if [ "$(abs "${DIFF[$k]}")" -gt "$LIMIT" ]; then j="above $LIMIT, a FINDING"; else j="within $LIMIT"; fi
      printf '| `%s` | %s | `%s` %s - `%s` %s | %s | %s (%s) | %s | %s |\n' \
        "$fname" "$over" "${BIN[$a]}" "${SECT[$a]}" "${BIN[$s]}" "${SECT[$s]}" "${COST[$k]}" "${EARLIER[$k]}" "${SOURCE[$k]}" "${DIFF[$k]}" "$j"
    done
    printf '\nThe `refs` row'"'"'s two binaries are `probe-emend-rowcol-write-xml` built\n'
    printf 'with `rowcol,refs` and with `rowcol`; the `autofit` rows'"'"' are\n'
    printf '`probe-emend-autofit-write-xml` and `probe-emend-readautofit-write-xml`,\n'
    printf 'each built with `autofit`, which turns on `dates` and `read`, over the\n'
    printf 'core probe and over `probe-emend-read-write-xml` built with `read`.\n'
    printf '\n## Findings\n\n'
    if [ "${#FINDING_TEXT[@]}" -eq 0 ]; then
      printf 'None.\n'
    else
      local t
      for t in "${FINDING_TEXT[@]}"; do printf -- '- FINDING: %s\n' "$t"; done
    fi
  } >"$REC"
  note "the record's name: records/$name"
  note "the record's sha256: $(sha256sum <"$REC" | cut -d' ' -f1)"
  check "the record is not empty and is ASCII alone" eval '[ -s "$REC" ] && [ -z "$(LC_ALL=C tr -d "\n -~" <"$REC")" ]'
  check "the record holds no U+2014" same "$(grep -c -F "$EMDASH" "$REC")" 0
  check "the record's probe table has 33 rows" same "$(grep -c -E '^\| `probe-' "$REC")" 33
  check "the record's cost table has 15 rows" same "$(grep -c -E '^\| `[a-z]+` \| (the|a build)' "$REC")" 15
  note "the record, as written:"
  sed 's/^/#     /' "$REC"
}

end_checks() {
  note "## the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD did not move" same "$(git rev-parse HEAD)" "$AT"
  SHOW="grep -r -l -F '<the NUL warning>' <run>/work"
  run "$RUN/null-scan" grep -r -l -F "$NULWARN" "$W"
  check "no output file of the run holds bash's NUL warning (grep exit 1, no line)" same "$RC:$(wc -c <"$RUN/null-scan" | tr -d ' ')" "1:0"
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
  commit_check || { note "## summary"; note "stopped at the commit"; note "run log checks all as expected: no"; return 1; }
  probes_listed
  builds
  earlier
  costs
  record
  end_checks
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "STOP: $STOP"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$STOP" -eq 0 ] || rc=1
  remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
