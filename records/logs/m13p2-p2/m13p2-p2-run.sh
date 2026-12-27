#!/usr/bin/env bash
# Milestone 13 part 2 P2 (specs/0073-core-trims.md, "The record (P2)" and
# rulings C and D): the size record's run. It pushes nothing and changes
# nothing in the repository: it reads <repo> and writes under <run>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m13p2-p2-run.sh dry|logged <head>
#
# Five trees are exported: the start 3f9997c, the four trims' commits, the
# last of them as HEAD, whose code is 6eaee2d's (checked).
#   1. side by side: each tree's lane builds the 33 probe builds of
#      probes.txt; the lanes of the start and of HEAD also build four probes
#      with symbols; one lane builds the numfmt, cache and emend-calc
#      consumers (consumers.sh) of both trees in turn at one and the same
#      path (ruling D 2); one writes the new-workbook sample's two
#      files with both trees' emend-copy on both targets (ruling C 3)
#   2. the figures against Phase 1's committed log; the attribution script at
#      HEAD, and what moved in the core probe and the two probes that grew
#   3. the record, by record.py, from this run's figures alone
#   4. the gate's nine steps and the range's privacy scan
#   5. the planted controls and the text scans
# No command is given a corpus file. The corpus is read by sha256sum alone,
# before and after, and the run stops at once on a difference (ruling C 2).
#
# Log form: "$ <command>" is followed by that command's own output; the
# script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m13p2-p2-run.sh dry|logged <head>"
[ "$#" -eq 2 ] && { [ "$1" = dry ] || [ "$1" = logged ]; } || { echo "$USAGE" >&2; exit 2; }
MODE=$1
HEAD_ARG=$2
readonly REPO=$HOME/emend CORPUS=$HOME/emend-testing
readonly PHASE=$HOME/.cache/emend-build/m13p2-p2
RUN=${RUN_DIR:?RUN_DIR names the run directory}
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN S=$PHASE/scripts
SELF=$(readlink -f "$0")
readonly I686=i686-unknown-linux-musl
readonly BASE=a887013 START=3f9997c LAST=6eaee2d
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly CEILING=458752 TARGET=442752
readonly CORE=probe-emend-format-write-xml ZIPXML=probe-zip-xml
readonly SPEC=specs/0073-core-trims.md TOOL=scripts/size-attribution.py
readonly P1LOG=records/logs/m13p2-p1/run.log
readonly TREES="s0 1a 2a 2b end" WITH_SYMBOLS="$CORE $ZIPXML probe-emend-edit probe-emend-edit-xml"
readonly HELPERS="probes.txt elfdiff.py units-diff.py consumers.sh record.py"
# The commits after the start: subjects and files. The logged run's doc
# commit is added to both when planning gives the word.
readonly SUBJECTS=(
  "M13 part 2 P1: one compiled copy of the worksheet rewriter (0073 1a)"
  "M13 part 2 P1: no bulk sort for the kept names (0073 2a)"
  "M13 part 2 P1: no sort for the custom number formats (0073 2b)"
  "M13 part 2 P1: a swap for an xf's two edits (0073 2c)"
  "M13 part 2: the dry run read, the word for the logged run (0073 ruling B)"
  "M13 part 2 P1 record: the core's trims, each proved (0073 ruling B)"
  "M13 part 2: P1 verified, P2 ruled (0073 ruling C)"
  "M13 part 2 P2: the attribution script says what a row below 0 is (0072 D 1)"
  "M13 part 2: P2's dry run read, the word for the logged run (0073 ruling D)"
)
readonly FILES=(
  "crates/emend/src/package.rs "
  "crates/emend/src/package.rs "
  "crates/emend/src/package.rs crates/emend/src/package/tests.rs "
  "crates/emend/src/package/tests.rs crates/emend/src/styles.rs "
  "$SPEC "
  "records/logs/m13p2-p1 (17 files) "
  "ROADMAP.md $SPEC "
  "scripts/size-attribution-test.py scripts/size-attribution.py "
  "$SPEC "
)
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
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
sha() { sha256sum <"$1" | cut -d' ' -f1; }

digits() { [[ $1 =~ ^[0-9]+$ ]]; }

# corpus_intact [<dir>]: both corpora hold the files their manifests list, by
# count and sha256, and no other; it names nothing.
corpus_intact() {
  local c=${1:-$CORPUS} m n want
  for m in "$c:39" "$c/scale:4"; do
    want=${m##*:}; m=${m%:*}
    n=$(awk 'NR > 1' "$m/manifest.tsv" | wc -l)
    [ "$n" = "$want" ] && [ "$(find "$m/corpus/" -type f | wc -l)" = "$want" ] || return 1
    awk -F'\t' -v c="$m/corpus/" 'NR > 1 { print $2 "  " c $1 "." $4 }' "$m/manifest.tsv" | sha256sum -c --quiet >/dev/null 2>&1 || return 1
  done
}
# corpus_or_stop <when> [<dir>]: a difference is a finding and a stop.
corpus_or_stop() {
  if corpus_intact "${2:-$CORPUS}"; then
    ok "the corpus, 39 files and 4 scale files, equals its manifests $1 the run (ruling C 2)"
  else
    finding "the corpus is not what its manifests list, $1 the run: the run stops here"
    exit 3
  fi
}

header() {
  note "M13 part 2 P2, run log ($SPEC, ruling C)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>; <phase> for <home>/.cache/emend-build/m13p2-p2"
  note "root: <repo> stands for <home>/emend; <corpus> for <home>/emend-testing; <home> for the account's home directory"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m13p2-p2-run.sh $MODE $HEAD_ARG"
  note "script sha256: $(sha "$SELF")"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  local f
  for f in $HELPERS; do note "sha256 of <phase>/scripts/$f $(sha "$S/$f")"; done
  note "sha256 of <phase>/consumers-trial.txt $(sha "$PHASE/consumers-trial.txt")"
  cp "$PHASE/consumers-trial.txt" "$RUN/"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version; size --version | head -n 1'
  check "rustc is the pinned channel" grep -q -F "rustc $(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml) (" "$RUN/toolchain"
  check "it is 1.98.1, as the record says" grep -q "^rustc 1\.98\.1 " "$RUN/toolchain"
  check "at least 40 GiB free before building" [ "$(df -B1 --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge $((40 * 1024 * 1024 * 1024)) ]
  sha256sum "$CORPUS/manifest.tsv" "$CORPUS/scale/manifest.tsv" | cut -d' ' -f1 >"$RUN/manifests-start"
  corpus_or_stop before
}

commits() {
  note "## the commits after $START"
  TOP=$(git rev-parse --verify "$HEAD_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  check "HEAD is the argument" same "$(git rev-parse HEAD)" "$TOP"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start" same "$(bytes_of "$RUN/status-start")" 0
  run "$RUN/range" git log --reverse --format='%h %p %s' "$START..$TOP"
  mapfile -t LIST < <(git rev-list --reverse "$START..$TOP")
  check "the range holds ${#SUBJECTS[@]} commits, in a straight line" same "${#LIST[@]}:$(git rev-list --min-parents=2 --count "$START..$TOP")" "${#SUBJECTS[@]}:0"
  local i c s got
  for i in "${!SUBJECTS[@]}"; do
    c=${LIST[$i]:-none}; s=${c:0:7}
    check "commit $((i + 1)) ($s) has the subject: ${SUBJECTS[$i]}" same "$(git log -1 --format=%s "$c" 2>/dev/null)" "${SUBJECTS[$i]}"
    git diff --name-only "$c^" "$c" >"$RUN/files-$i"
    got=$(names "$RUN/files-$i")
    case ${FILES[$i]} in *" files) ") got="$(sed 's#/[^/]*$##' "$RUN/files-$i" | sort -u | tr '\n' ' ')($(wc -l <"$RUN/files-$i") files) " ;; esac
    check "commit $((i + 1)) ($s) names exactly: ${FILES[$i]}" same "$got" "${FILES[$i]}"
    git log -1 --format=%B "$c" >"$RUN/msg-$i"
    check "commit $((i + 1)) ($s) message: no non-ASCII byte, the one trailer last" eval '[ "$(nonascii_bytes "$RUN/msg-$i")" = 0 ] && trailers_ok "$RUN/msg-$i"'
  done
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$RUN/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is $BASE: nothing is pushed" same "$(cat "$RUN/remote")" "$(git rev-parse "$BASE")"
  run "$RUN/code-diff" git diff --stat "$LAST" "$TOP" -- crates tools Cargo.toml Cargo.lock rust-toolchain.toml .cargo scripts/check.sh
  check "no crate, tool, manifest, profile or gate file changed after the last trim $LAST" same "$(bytes_of "$RUN/code-diff")" 0
  run "$RUN/doc-diff" git diff --stat "$START" "$TOP" -- README.md docs CHANGELOG.md
  check "the documents are not changed in this part (ruling C 4)" same "$(bytes_of "$RUN/doc-diff")" 0
  local k=0 t
  for t in $TREES; do
    mkdir "$RUN/x-$t"
    case $t in s0) c=$START ;; end) c=$TOP ;; *) c=${LIST[$k]}; k=$((k + 1)) ;; esac
    git archive "$c" | tar x -C "$RUN/x-$t"
    note "tree $t is commit $(git rev-parse --short "$c")"
  done
}

# lane_tree <tree>: every build of probes.txt, then, for the start and HEAD,
# four of them with symbols.
lane_tree() {
  local t=$1 T=$RUN/t-$1 l p f i=0 rc o
  while IFS= read -r l; do
    i=$((i + 1)); p=${l%%:*}; f=${l#*:}
    (cd "$RUN/x-$t" && CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=3 cargo build --locked -p size-probe --bin "$p" ${f:+--features "$f"} --profile size --target "$I686") >"$RUN/build-$t-$i.log" 2>&1
    rc=$?
    o=$RUN/bin/$t-$i; cp "$T/$I686/size/$p" "$o"
    echo "$i $p ${f:--} $rc $(wc -c <"$o") $(size -A "$o" | awk '$1 == "Total" { s = $2 } $1 == ".text" { x = $2 } END { print s, x }')" >>"$RUN/rows-$t"
    case " $WITH_SYMBOLS " in *" $p "*)
      case $t in s0 | end)
        cp "$o" "$RUN/sym/$t-$p.stripped"
        (cd "$RUN/x-$t" && CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=3 cargo rustc --locked -p size-probe --bin "$p" ${f:+--features "$f"} --profile size --target "$I686" -- -C strip=none -C link-arg=-Wl,--emit-relocs -C link-arg=-Wl,-Map="$RUN/sym/$t-$p.map") >"$RUN/sym-$t-$p.log" 2>&1
        check "[$t] $p is built with symbols" same "$?" 0
        cp "$T/$I686/size/$p" "$RUN/sym/$t-$p.symbols" ;;
      esac ;;
    esac
  done <"$S/probes.txt"
  check "[$t] all 33 builds exit 0 with four figures each" same "$(awk '$4 == 0 && $5 > 0 && $6 > 0 && $7 > 0' "$RUN/rows-$t" | wc -l | tr -d ' ')" 33
  rm -r "${T:?}"
}

lane_consumers() { # ruling D 2: both trees in turn at <run>/one/emend
  local t
  for t in s0 end; do
    mkdir -p "$RUN/one/out"
    cp -r "$RUN/x-$t" "$RUN/one/emend"
    SHOW="[$t at <run>/one/emend] bash <phase>/scripts/consumers.sh <run>/one/emend <run>/one/out <run>/one/target"
    run "$RUN/c-$t.out" bash "$S/consumers.sh" "$RUN/one/emend" "$RUN/one/out" "$RUN/one/target"
    check "[$t] the nine consumers build" same "$RC:$(wc -l <"$RUN/one/out/sizes" | tr -d ' ')" 0:9
    check "[$t] the consumers were built from this tree" diff -r -q "$RUN/x-$t" "$RUN/one/emend"
    mv "$RUN/one/out" "$RUN/c-$t"
    rm -r "${RUN:?}/one"
    check "[$t] with no warning" eval '! grep -q "^warning" "$RUN/c-$t"/build-*'
    sed "s/^/# [$t] /" "$RUN/c-$t/sizes"
  done
}

lane_sample() { # ruling C 3
  local t g b d a
  for t in s0 end; do
    for g in host i686; do
      a=(); d=$RUN/t-copy-$t/release
      [ "$g" = host ] || { a=(--target "$I686"); d=$RUN/t-copy-$t/$I686/release; }
      (cd "$RUN/x-$t" && CARGO_TARGET_DIR=$RUN/t-copy-$t CARGO_BUILD_JOBS=2 cargo build --locked --release -p emend-copy "${a[@]}") >"$RUN/copy-$t-$g.log" 2>&1
      check "[$t] emend-copy is built for $g" same "$?" 0
      mkdir -p "$RUN/sample/$t-$g"
      SHOW="[$t, $g] emend-copy <run>/sample/$t-$g/first.xlsx <run>/sample/$t-$g/second.xlsx --new-sample"
      run "$RUN/sample-$t-$g" "$d/emend-copy" "$RUN/sample/$t-$g/first.xlsx" "$RUN/sample/$t-$g/second.xlsx" --new-sample
      check "[$t] the sample exits 0 on $g" same "$RC" 0
      for b in first second; do note "[$t, $g] the $b file: $(bytes_of "$RUN/sample/$t-$g/$b.xlsx") bytes, sha256 $(sha "$RUN/sample/$t-$g/$b.xlsx")"; done
    done
  done
  for b in first second; do
    check "the $b file is one and the same from the start's binary and HEAD's, on both targets (ruling C 3)" same "$(sha256sum "$RUN"/sample/*/"$b.xlsx" | cut -d' ' -f1 | sort | uniq -c | awk '{ print $1 }' | tr '\n' ' ')" "4 "
  done
}

sect() { awk -v p="$2" -v f="${3:-}" '$2 == p && (f == "" || $3 == f) { print $6; exit }' "$RUN/rows-$1"; }

figures() {
  note "## 2. the figures"
  local t i
  for t in $TREES; do awk -v t="$t" '{ print t, $0 }' "$RUN/rows-$t"; done >"$RUN/rows"
  note "every build: tree, number, probe, features, exit status, file bytes, section bytes, .text bytes"
  cat "$RUN/rows"
  : >"$RUN/verdicts"
  for ((i = 1; i <= 33; i++)); do
    echo "$i $(python3 -I -B "$S/elfdiff.py" "$RUN/bin/s0-$i" "$RUN/bin/end-$i")" >>"$RUN/verdicts"
  done
  note "how HEAD's binary differs from the start's: $(awk '{ print $2 }' "$RUN/verdicts" | sort | uniq -c | awk '{ print $2, $1 }' | tr '\n' ' ')"
  # Phase 1's log holds a line "<probe> <start> <end> <move>" for 32 probes.
  grep -E '^probe-[a-z-]+ +[0-9]+ +[0-9]+ +-?[0-9]+ *$' "$P1LOG" | awk '{ print $1, $2, $3 }' >"$RUN/p1"
  paste -d' ' <(awk 'NR <= 32 { print $2, $6 }' "$RUN/rows-s0") <(awk 'NR <= 32 { print $6 }' "$RUN/rows-end") >"$RUN/p1-now"
  check "the 32 probes' section bytes, start and end, are Phase 1's" eval '[ "$(wc -l <"$RUN/p1")" = 32 ] && cmp -s "$RUN/p1" "$RUN/p1-now"'
  accept "the same comparison refuses one figure one byte off" not cmp -s "$RUN/p1" <(awk 'NR == 15 { $3 += 1 } { print }' "$RUN/p1-now")
  B0=$(($(sect s0 "$CORE") - $(sect s0 "$ZIPXML"))); B1=$(($(sect end "$CORE") - $(sect end "$ZIPXML")))
  note "the budget: $B0 at the start, $B1 at HEAD, $((CEILING - B1)) under the ceiling $CEILING"
  check "the budget at HEAD is $TARGET or less" [ "$B1" -le "$TARGET" ]
}

attribute() { # <tree> <probe> [more]: the script on that build over the tree's zip-xml probe
  local k=$RUN/sym/$1-$2 z=$RUN/sym/$1-$ZIPXML; shift 2
  python3 -I -B "$TOOL" --core "$k.stripped" "$k.symbols" "$k.map" --base "$z.stripped" "$z.symbols" "$z.map" "$@"
}

attribution() {
  note "## 2b. the attribution"
  run "$RUN/tool-test" python3 -I -B scripts/size-attribution-test.py
  check "the script's test exits 0 with 49 lines ok, none FAIL" same "$RC:$(grep -c '^ok ' "$RUN/tool-test"):$(grep -c '^FAIL' "$RUN/tool-test")" 0:49:0
  local p t
  # The ladder of Milestone 13 part 1: eleven core probes, no feature.
  awk '($3 == "emend" || $3 == "emend,xml") { print $2, $6 }' "$RUN/rows-end" >"$RUN/ladder"
  check "the ladder has eleven steps" same "$(wc -l <"$RUN/ladder" | tr -d ' ')" 11
  for p in "$CORE" probe-emend-edit probe-emend-edit-xml; do
    attribute s0 "$p" --units "$RUN/units-s0-$p.txt" >"$RUN/attr-s0-$p.md" 2>"$RUN/attr-s0-$p.err"
    check "[s0] the attribution of $p exits 0, nothing on standard error" same "$?:$(bytes_of "$RUN/attr-s0-$p.err")" 0:0
    if [ "$p" = "$CORE" ]; then
      attribute end "$p" --units "$RUN/units-end-$p.txt" --ladder "$RUN/ladder" --commit "$TOP" --date "$(date -u +%Y-%m-%d)" >"$RUN/attribution.md" 2>"$RUN/attr-end-$p.err"
    else
      attribute end "$p" --units "$RUN/units-end-$p.txt" >"$RUN/attr-end-$p.md" 2>"$RUN/attr-end-$p.err"
    fi
    check "[end] the attribution of $p exits 0, nothing on standard error" same "$?:$(bytes_of "$RUN/attr-end-$p.err")" 0:0
    SHOW="python3 -I -B <phase>/scripts/units-diff.py <start's pieces> <HEAD's pieces> of $p"
    run "$RUN/moved-$p.md" python3 -I -B "$S/units-diff.py" "$RUN/units-s0-$p.txt" "$RUN/units-end-$p.txt" "$(sect s0 "$p")" "$(sect end "$p")"
    check "what moved in $p sums to its move" same "$RC" 0
  done
  echo "\$ the attribution script at HEAD, <run>/attribution.md"
  cat "$RUN/attribution.md"
  check "both builds with symbols have the stripped builds' sections, by size and content" same "$(grep -c "sections equal in size and, the build id's apart, in content$" "$RUN/attribution.md")" 2
  check "every owner is in a group" grep -q -x "Owners in no group: none\." "$RUN/attribution.md"
  check "the attribution's budget is the figures'" grep -q -F "the one less the other: $B1" "$RUN/attribution.md"
  check "the corrected sentence is printed" grep -q -F "row below 0 says that the zip-xml probe holds more bytes" "$RUN/attribution.md"
  check "the start's pieces are the ones Milestone 13 part 1 recorded" cmp -s "$RUN/units-s0-$CORE.txt" records/logs/m13p1-p1/units.txt
  for p in probe-emend-edit probe-emend-edit-xml; do
    check "$p links no function a trim changed, at the start or at HEAD" same "$(cat "$RUN/units-s0-$p.txt" "$RUN/units-end-$p.txt" | grep -c -E 'rewrite_worksheet|shift_worksheet|remove_sheet|rewrite_styles|derived_xf')" 0
  done
  accept "the same search finds them in the core probe" grep -q -E 'rewrite_worksheet|remove_sheet|rewrite_styles' "$RUN/units-end-$CORE.txt"
}

record() {
  note "## 3. the record"
  SHOW="python3 -I -B <phase>/scripts/record.py <run> $TOP <today>"
  echo "\$ $SHOW"
  python3 -I -B "$S/record.py" "$RUN" "$TOP" "$(date -u +%Y-%m-%d)" >"$RUN/size-record.md" 2>"$RUN/record.err"
  RC=$?
  cat "$RUN/size-record.md" "$RUN/record.err"
  check "record.py exits 0 with nothing on standard error" same "$RC:$(bytes_of "$RUN/record.err")" 0:0
  check "the record lists three costs as lower in the documents: richtext, copy, autofit over read (ruling D 2)" same "$(sed -n '/^Of these /,/^They give /p' "$RUN/size-record.md" | sed -n 's/^- \(.*\): [0-9]* in the documents.*/\1/p' | tr '\n' ';')" '`richtext` over the core probe;`copy` over the core probe;`autofit` over a build that has `read`;'
  mkdir "$RUN/ctl-run"
  cp "$RUN"/{rows,verdicts,consumers-trial.txt,moved-"$CORE".md,moved-probe-emend-edit.md,moved-probe-emend-edit-xml.md} "$RUN/ctl-run/"
  mkdir "$RUN/ctl-run/c-s0" "$RUN/ctl-run/c-end"; cp "$RUN/c-s0/sizes" "$RUN/ctl-run/c-s0/"; cp "$RUN/c-end/sizes" "$RUN/ctl-run/c-end/"
  sed -i '/^2b 20 /d' "$RUN/ctl-run/rows"
  python3 -I -B "$S/record.py" "$RUN/ctl-run" "$TOP" x >"$RUN/ctl-record" 2>&1
  RC=$?
  accept "record.py refuses a run with one figure missing, and for that" eval '[ "$RC" != 0 ] && tail -n 1 "$RUN/ctl-record" | grep -q "33 builds of five trees"'
}

gate_steps() {
  local st
  for st in "$@"; do
    SHOW="CARGO_TARGET_DIR=<run>/t-$LANE scripts/check.sh --only $st"
    run "$RUN/gate-$st" env CARGO_TARGET_DIR="$RUN/t-$LANE" CARGO_BUILD_JOBS=5 scripts/check.sh --only "$st"
    check "the gate's step $st exits 0 and prints its PASS line" eval '[ "$RC" = 0 ] && grep -q -E "^PASS $st( \(.*\))?$" "$RUN/gate-$st"'
  done
}
lane_host() { gate_steps host doc; }
lane_i686() { gate_steps i686; }
lane_lint() { gate_steps fmt hygiene native licences clippy; }
lane_privacy() {
  local n
  n=$(git rev-list --count "$BASE..$TOP")
  SHOW="scripts/privacy.sh --range $BASE..HEAD"
  run "$RUN/privacy" scripts/privacy.sh --range "$(git rev-parse "$BASE")..$TOP"
  check "the range's scan exits 0 over $n commits with 0 findings" eval '[ "$RC" = 0 ] && grep -q -E "^privacy: $n commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"'
  gate_steps privacy
}

controls() {
  note "## 5. the planted controls and the text scans"
  local d=$RUN/ctl-corpus m f
  mkdir -p "$d/corpus" "$d/scale/corpus"
  for m in "$d:39" "$d/scale:4"; do
    { echo "id	sha	x	ext"; for ((f = 1; f <= ${m##*:}; f++)); do echo "$f" >"${m%:*}/corpus/$f.xlsx"; echo "$f	$(sha "${m%:*}/corpus/$f.xlsx")	x	xlsx"; done; } >"${m%:*}/manifest.tsv"
  done
  accept "a made-up corpus of 39 and 4 files that equals its manifests passes" corpus_intact "$d"
  echo changed >"$d/corpus/7.xlsx"
  (corpus_or_stop before "$d"; echo "went on") >"$RUN/ctl-stop"; RC=$?
  accept "one file changed in it is a FINDING line and a stop, exit 3" eval '[ "$RC" = 3 ] && [ "$(wc -l <"$RUN/ctl-stop")" = 1 ] && grep -q "^# FINDING: " "$RUN/ctl-stop"'
  echo 7 >"$d/corpus/7.xlsx"; echo 8 >"$d/scale/corpus/more.xlsx"
  accept "a file in no manifest is seen" not corpus_intact "$d"
  cp "$RUN/bin/end-15" "$RUN/ctl-byte"; printf 'X' | dd of="$RUN/ctl-byte" bs=1 seek=70000 conv=notrunc 2>/dev/null
  accept "elfdiff.py calls one byte changed in a probe a difference" eval '[ "$(python3 -I -B "$S/elfdiff.py" "$RUN/bin/end-15" "$RUN/ctl-byte")" != identical ]'
  for f in "$RUN/size-record.md" "$RUN/attribution.md" "$RUN/consumers-trial.txt" "$SELF" $(printf "$S/%s " $HELPERS); do
    check "${f##*/}: no non-ASCII byte, no U+2014, no address, no home path" eval '[ "$(nonascii_bytes "$f")" = 0 ] && ! grep -q -F "$EMDASH" "$f" && ! grep -q -E "$EMAIL_RE" "$f" && ! grep -q -F "$HOME" "$f"'
  done
  printf 'x control%sexample.invalid %s/planted\n' "$AT" "$HOME" >"$RUN/ctl-text"
  accept "the same patterns find a planted address and home path" eval 'grep -q -E "$EMAIL_RE" "$RUN/ctl-text" && grep -q -F "$HOME" "$RUN/ctl-text"'
}

lane_out() {
  local l=$1 a b
  cat "$RUN/lane-$l"
  check "the lane $l ran to its end" grep -q -E "^# lane $l ended " "$RUN/lane-$l"
  a=$(grep -c -E '^# .*: as-expected$' "$RUN/lane-$l"); b=$(grep -c -E '^# .*: no$' "$RUN/lane-$l")
  note "lane $l: as expected $a, not as expected $b"
  FAILS=$((FAILS + b))
}
# lanes <name=command> ...: side by side, then each one's output, whole
lanes() {
  local x l
  local -A pid
  for x in "$@"; do
    l=${x%%=*}
    # shellcheck disable=SC2086
    { LANE=$l; ${x#*=}; note "lane $l ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } >"$RUN/lane-$l" 2>&1 &
    pid[$l]=$!
  done
  for x in "$@"; do l=${x%%=*}; wait "${pid[$l]}"; lane_out "$l"; done
}

main() {
  cd "$REPO" || return 1
  header
  commits || return 1
  readonly TOP
  mkdir "$RUN/bin" "$RUN/sym"
  note "## 1. the builds: five trees, the consumers of two, the sample; side by side"
  note "each probe: CARGO_TARGET_DIR=<run>/t-<tree> cargo build --locked -p size-probe --bin <probe> --features <its set> --profile size --target $I686, then wc -c and size -A"
  note "with symbols: cargo rustc, the same, -- -C strip=none -C link-arg=-Wl,--emit-relocs -C link-arg=-Wl,-Map=<file>"
  lanes "s0=lane_tree s0" "1a=lane_tree 1a" "2a=lane_tree 2a" "2b=lane_tree 2b" "end=lane_tree end" "consumers=lane_consumers" "sample=lane_sample"
  figures
  attribution
  record
  note "## 4. the gate at HEAD"
  lanes host=lane_host i686=lane_i686 lint=lane_lint privacy=lane_privacy
  check "the gate printed PASS for each of its nine steps, once" same "$(cat "$RUN"/gate-* | grep '^PASS ' | awk '{ print $2 }' | sort | tr '\n' ' ')" "clippy doc fmt host hygiene i686 licences native privacy "
  controls
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end, HEAD has not moved" same "$(bytes_of "$RUN/status-end"):$(git rev-parse HEAD)" "0:$TOP"
  sha256sum "$CORPUS/manifest.tsv" "$CORPUS/scale/manifest.tsv" | cut -d' ' -f1 >"$RUN/manifests-end"
  check "the manifests themselves have not changed" cmp -s "$RUN/manifests-start" "$RUN/manifests-end"
  corpus_or_stop after
  rm -rf "${RUN:?}"/t-* "${RUN:?}"/x-* "${RUN:?}"/bin
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$HOME#<home>#g"; }
{ (main); rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
