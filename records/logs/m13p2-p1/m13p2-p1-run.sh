#!/usr/bin/env bash
# Milestone 13 part 2 P1 (specs/0073-core-trims.md, ruling A): the run that
# proves each trim. It pushes nothing and changes nothing in the repository:
# it reads <repo> and writes under <run>.
#
# Usage: RUN_DIR=<run> bash <phase>/scripts/m13p2-p1-run.sh dry|logged <head>
#
# Trees, each an export of one commit: s0 the starting commit 3f9997c; 1a, 2a,
# 2b, 2c the four trims. 1b is measured on 1a's tree and not committed.
# Stages: 1 each tree's budget, tests on both targets, kept outputs and copy
# tools, three trees at a time; 2 every size probe and the documentation's
# pages at the start and the end; 3 the corpus, every operation, each tree,
# both targets, on copies; 4 the gate; 5 the controls and scans; 6 the timing,
# with nothing else running. The privacy scans run beside stages 1 to 4.
#
# Log form: a line "$ <command>" is followed by that command's own output;
# every line the script prints begins "# ". A check prints "# <what>:
# as-expected" or "# <what>: no"; a control "# control: <what>: ...";
# "# FINDING: ..." is a result to report. <run>, <phase>, <repo>, <corpus> and
# <home> stand in for the paths. The corpus is named by id alone.
set -uo pipefail
umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<run> m13p2-p1-run.sh dry|logged <head>"
[ "$#" -eq 2 ] && { [ "$1" = dry ] || [ "$1" = logged ]; } || { echo "$USAGE" >&2; exit 2; }
MODE=$1
HEAD_ARG=$2
readonly REPO=$HOME/emend
readonly CORPUS=$HOME/emend-testing
readonly PHASE=$HOME/.cache/emend-build/m13p2-p1
RUN=${RUN_DIR:?RUN_DIR names the run directory}
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "the run directory exists; each is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
RUN=$(readlink -f "$RUN")
readonly RUN
SELF=$(readlink -f "$0")
readonly S=$PHASE/scripts
readonly NOTE=$PHASE/design-note.md
readonly NOTE_SHA=53af73a58b78db5eb03c1bee317b15be69a37a7b26bb2b904b1b73186cedfb11
readonly I686=i686-unknown-linux-musl
readonly BASE=a887013 START=3f9997c
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply${AT}anthropic.com>"
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
readonly CEILING=458752 TARGET=442752 ZIPXML_WAS=533216 LEAST=200 GROWTH=2000
readonly CORE=probe-emend-format-write-xml
readonly SPEC=specs/0073-core-trims.md
readonly TREES="s0 1a 2a 2b 2c"
declare -rA BUDGETS=([s0]=456360 [1a]=437680 [2a]=429996 [2b]=424864 [2c]=420120)
declare -rA ESTIMATE=([1a]=19982 [1b]=318 [2a]=5421 [2b]=4611 [2c]=4537)
declare -rA BEFORE=([1a]=s0 [1b]=1a [2a]=1a [2b]=2a [2c]=2b)
# The commits after the start: subject, files. A logged run's doc commit is
# added here when planning gives the word.
readonly SUBJECTS=(
  "M13 part 2 P1: one compiled copy of the worksheet rewriter (0073 1a)"
  "M13 part 2 P1: no bulk sort for the kept names (0073 2a)"
  "M13 part 2 P1: no sort for the custom number formats (0073 2b)"
  "M13 part 2 P1: a swap for an xf's two edits (0073 2c)"
  "M13 part 2: the dry run read, the word for the logged run (0073 ruling B)"
)
readonly FILES=(
  "crates/emend/src/package.rs "
  "crates/emend/src/package.rs "
  "crates/emend/src/package.rs crates/emend/src/package/tests.rs "
  "crates/emend/src/package/tests.rs crates/emend/src/styles.rs "
  "$SPEC "
)
readonly NEW_TESTS="package.tests.a_base_with_the_protection_first_has_each_child_replaced_where_it_stands package.tests.several_new_codes_are_written_in_id_order"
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

corpus_intact() { # both corpora against their manifests, by sha256; names nothing
  local m
  for m in "$CORPUS" "$CORPUS/scale"; do
    awk -F'\t' -v c="$m/corpus/" 'NR > 1 { print $2 "  " c $1 "." $4 }' "$m/manifest.tsv" | sha256sum -c --quiet >/dev/null 2>&1 || return 1
  done
}

header() {
  note "M13 part 2 P1, run log ($SPEC, ruling A 11)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for this run's directory under <phase>; <phase> for <home>/.cache/emend-build/m13p2-p1"
  note "root: <repo> stands for <home>/emend; <corpus> for <home>/emend-testing; <home> for the account's home directory"
  note "invocation: RUN_DIR=<run> bash <phase>/scripts/m13p2-p1-run.sh $MODE $HEAD_ARG"
  note "script sha256: $(sha "$SELF")"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  local f
  for f in hash-corpus.sh flags.txt keep-hash.py compare-lists.py doc-api.py timing.py step.py probes.txt; do note "sha256 of <phase>/scripts/$f $(sha "$S/$f")"; done
  check "the design note is the one ruling A reads (sha256 ${NOTE_SHA:0:8}...)" same "$(sha "$NOTE")" "$NOTE_SHA"
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$RUN/toolchain" bash -c 'rustc --version; cargo --version; python3 --version; nproc'
  check "rustc is the pinned channel" grep -q -F "rustc $(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml) (" "$RUN/toolchain"
  check "at least 40 GiB free before building" [ "$(df -B1 --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge $((40 * 1024 * 1024 * 1024)) ]
  sha256sum "$CORPUS/manifest.tsv" "$CORPUS/scale/manifest.tsv" | cut -d' ' -f1 >"$RUN/manifests-start"
  check "the corpus, 39 files and 4 scale files, equals its manifests before the run (ruling A 1)" corpus_intact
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
  local i c s
  for i in "${!SUBJECTS[@]}"; do
    c=${LIST[$i]:-none}; s=${c:0:7}
    check "commit $((i + 1)) ($s) has the subject: ${SUBJECTS[$i]}" same "$(git log -1 --format=%s "$c" 2>/dev/null)" "${SUBJECTS[$i]}"
    git diff --name-only "$c^" "$c" >"$RUN/files-$i"
    check "commit $((i + 1)) ($s) names exactly: ${FILES[$i]}" same "$(names "$RUN/files-$i")" "${FILES[$i]}"
    git log -1 --format=%B "$c" >"$RUN/msg-$i"
    check "commit $((i + 1)) ($s) message: no non-ASCII byte, the one trailer last" eval '[ "$(nonascii_bytes "$RUN/msg-$i")" = 0 ] && trailers_ok "$RUN/msg-$i"'
  done
  SHOW="git ls-remote origin refs/heads/main | cut -f1"
  run "$RUN/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
  check "origin's main is $BASE: nothing is pushed" same "$(cat "$RUN/remote")" "$(git rev-parse "$BASE")"
  run "$RUN/diff" git diff "$START" "$TOP" -- crates tools scripts Cargo.toml Cargo.lock
  check "neither read_part's nor Archive::read's body or signature is touched (ruling A 7)" eval '! grep -E "^[-+]" "$RUN/diff" | grep -q -E "fn read_part|pub fn read\(|self\.core\.read\("'
  check "no line of a public item is added or taken away" eval '! grep -E "^[-+] *pub " "$RUN/diff" | grep -q .'
  local k=0 t
  for t in $TREES; do
    mkdir "$RUN/x-$t"
    c=$START; [ "$t" = s0 ] || { c=${LIST[$k]}; k=$((k + 1)); }
    git archive "$c" | tar x -C "$RUN/x-$t"
    note "tree $t is commit $(git rev-parse --short "$c")"
  done
  cp -r "$RUN/x-1a" "$RUN/x-1b"
  python3 -I -B "$S/step.py" 1b "$RUN/x-1b"
  check "1b's tree is 1a's with the one site boxed" same "$(diff -r "$RUN/x-1a" "$RUN/x-1b" | grep -c '^[<>]')" 5
}

build_probe() { # <tree> <target dir> <probe> <features>: prints "<rc> <section bytes>"
  local f=(); [ -z "$4" ] || f=(--features "$4")
  (cd "$RUN/x-$1" && CARGO_TARGET_DIR=$2 CARGO_BUILD_JOBS=3 cargo build --locked -p size-probe --bin "$3" "${f[@]}" --profile size --target "$I686" >"$RUN/probe-$1-$3.log" 2>&1)
  echo "$? $(size -A "$2/$I686/size/$3" 2>/dev/null | awk '$1 == "Total" { print $2 }')"
}

tests_of() { # <tree> <target>
  local t=$1 g=$2 a=() d=$RUN/t-$1 keep=$RUN/keep-$1-$2
  [ "$g" = host ] || a=(--target "$I686")
  SHOW="[$t] cargo test --locked --workspace ${a[*]}"
  echo "\$ $SHOW"
  (cd "$RUN/x-$t" && CARGO_TARGET_DIR=$d CARGO_BUILD_JOBS=4 cargo test --locked --workspace "${a[@]}") >"$RUN/ws-$t-$g" 2>&1
  local rc=$?
  awk '/^test result/ { p += $4; f += $6; i += $8 } END { printf "workspace: passed %d, failed %d, ignored %d\n", p, f, i }' "$RUN/ws-$t-$g" | tee "$RUN/ws-$t-$g.sum"
  check "[$t] the workspace's tests pass on $g" eval '[ "$rc" = 0 ] && grep -q -E "passed [1-9][0-9]*, failed 0," "$RUN/ws-$t-$g.sum"'
  mkdir "$keep"
  echo "\$ [$t] EMEND_KEEP_DIR=<run>/keep-$t-$g cargo test --locked -p emend --all-features --lib ${a[*]}"
  (cd "$RUN/x-$t" && EMEND_KEEP_DIR=$keep CARGO_TARGET_DIR=$d CARGO_BUILD_JOBS=4 cargo test --locked -p emend --all-features --lib "${a[@]}") >"$RUN/af-$t-$g" 2>&1
  rc=$?
  grep '^test result' "$RUN/af-$t-$g"
  check "[$t] emend's tests with every feature pass on $g" same "$rc:$(grep -c '^test result: ok' "$RUN/af-$t-$g")" 0:1
  python3 -I -B "$S/keep-hash.py" "$keep" >"$RUN/kept-$t-$g"
  note "[$t] files kept on $g: $(wc -l <"$RUN/kept-$t-$g"), the list's sha256 $(sha "$RUN/kept-$t-$g")"
  rm -r "${keep:?}"
}

lane_tree() {
  local t=$1 p rc
  read -r rc p <<<"$(build_probe "$t" "$RUN/t-$t" "$CORE" emend,xml)"
  echo "$p" >"$RUN/core-$t"
  check "[$t] the core probe is built" same "$rc" 0
  if [ "$t" != 1b ]; then
    tests_of "$t" host
    tests_of "$t" i686
    (cd "$RUN/x-$t" && CARGO_TARGET_DIR=$RUN/t-$t CARGO_BUILD_JOBS=4 cargo build --locked --release -p emend-copy && CARGO_TARGET_DIR=$RUN/t-$t CARGO_BUILD_JOBS=4 cargo build --locked --release -p emend-copy --target "$I686") >"$RUN/copy-$t.log" 2>&1
    check "[$t] emend-copy is built for both targets" same "$?" 0
    cp "$RUN/t-$t/release/emend-copy" "$RUN/bin-$t-host"; cp "$RUN/t-$t/$I686/release/emend-copy" "$RUN/bin-$t-i686"
    note "[$t] sha256 of emend-copy: host $(sha "$RUN/bin-$t-host"), i686 $(sha "$RUN/bin-$t-i686")"
  fi
  rm -r "${RUN:?}/t-$t"
}

lane_probes() { # <n>: every fifth probe, both trees
  local i=0 l p f t rc b
  while IFS= read -r l; do
    i=$((i + 1)); [ $((i % 5)) = "$1" ] || continue
    p=${l%%:*}; f=${l#*:}
    for t in s0 2c; do
      read -r rc b <<<"$(build_probe "$t" "$RUN/t-p$1-$t" "$p" "$f")"
      echo "$i $p $t $rc ${b:-0}" >>"$RUN/probe-rows-$1"
    done
  done <"$S/probes.txt"
  rm -r "${RUN:?}/t-p$1-s0" "${RUN:?}/t-p$1-2c"
}

lane_docs() {
  local t rc
  cp -r "$RUN/x-2c" "$RUN/x-ctl"
  sed -i 's/^const BLANK_WORKSHEET: /pub fn planted_public() {}\n&/' "$RUN/x-ctl/crates/emend/src/package.rs"
  for t in s0 2c ctl; do
    echo "\$ [$t] cargo doc --locked -p emend --all-features --no-deps"
    (cd "$RUN/x-$t" && CARGO_TARGET_DIR=$RUN/t-doc-$t CARGO_BUILD_JOBS=4 cargo doc --locked -p emend --all-features --no-deps) >"$RUN/doc-$t.log" 2>&1
    rc=$?
    python3 -I -B "$S/doc-api.py" "$RUN/t-doc-$t/doc/emend" | awk '{ print $2, $1 }' >"$RUN/api-$t"
    check "[$t] the documentation is built" same "$rc" 0
    rm -r "${RUN:?}/t-doc-$t"
  done
  run "$RUN/api-cmp" python3 -I -B "$S/compare-lists.py" 1 "$RUN/api-s0" "$RUN/api-2c" --exact
  check "every page of the public documentation is equal, none new" same "$RC" 0
  run "$RUN/ctl-api" python3 -I -B "$S/compare-lists.py" 1 "$RUN/api-s0" "$RUN/api-ctl" --exact
  accept "a planted public function is seen" eval '[ "$RC" = 1 ] && grep -q "new: package/fn.planted_public.html" "$RUN/ctl-api"'
}

corpus_pass() { # <tree> <target>
  bash "$S/hash-corpus.sh" "$RUN/bin-$1-$2" "$CORPUS" "$S/flags.txt" "$RUN/corpus-$1-$2.tsv" 7 2>"$RUN/corpus-$1-$2.err"
  echo $? >"$RUN/corpus-$1-$2.rc"
}

stage_corpus() {
  note "## 3. the corpus: 39 workbooks, each through 68 operations of emend-copy, on copies"
  local t g l h
  for t in $TREES; do
    corpus_pass "$t" host & h=$!
    corpus_pass "$t" i686 & wait "$h" $!
    for g in host i686; do
      l=$RUN/corpus-$t-$g.tsv
      note "[$t] $g: runs $(wc -l <"$l"), exit 0 $(awk -F'\t' '$3 == 0' "$l" | wc -l), exit 2 $(awk -F'\t' '$3 == 2' "$l" | wc -l), input copy written by: $(awk -F'\t' '$7 != "kept" { print $2 }' "$l" | sort -u | tr '\n' ' '), the list's sha256 $(sha "$l")"
      check "[$t] $g: 2652 runs, exits 0 and 2 alone, the corpus equal to its manifest before and after" same "$(cat "$RUN/corpus-$t-$g.rc"):$(wc -l <"$l" | tr -d ' '):$(awk -F'\t' '$3 != 0 && $3 != 2' "$l" | wc -l | tr -d ' ')" 0:2652:0
      [ "$t" = s0 ] && continue
      SHOW="compare-lists.py 2 <run>/corpus-s0-$g.tsv <run>/corpus-$t-$g.tsv --exact"
      run "$RUN/cmp-corpus" python3 -I -B "$S/compare-lists.py" 2 "$RUN/corpus-s0-$g.tsv" "$l" --exact
      if [ "$RC" = 0 ]; then ok "[$t] $g: every corpus output equals the starting one"; else bad "[$t] $g: every corpus output equals the starting one"; finding "a corpus output differs at $t on $g"; fi
    done
  done
  check "the two targets' starting lists are equal" cmp -s "$RUN/corpus-s0-host.tsv" "$RUN/corpus-s0-i686.tsv"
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
  check "the range's scan exits 0 with 0 findings" eval '[ "$RC" = 0 ] && grep -q -E "^privacy: $(git rev-list --count "$BASE..$TOP") commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"'
  gate_steps privacy
}

lane_out() {
  local a b
  cat "$RUN/lane-$1"
  check "the lane $1 ran to its end" grep -q -E "^# lane $1 ended " "$RUN/lane-$1"
  b=$(grep -c -E '^# .*: no$' "$RUN/lane-$1")
  FAILS=$((FAILS + b))
}
start_lane() { # <lane> <function> [argument]
  { LANE=$1; "$2" "${@:3}"; note "lane $1 ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } >"$RUN/lane-$1" 2>&1 &
}

figures() {
  note "## 1b. the budget after each trim (a budget: the core probe less the zip-xml probe, $ZIPXML_WAS)"
  local t g b w
  for t in s0 1a 1b 2a 2b 2c; do
    b=$(($(cat "$RUN/core-$t") - ZIPXML_WAS))
    if [ "$t" = s0 ]; then note "[s0] the core probe $(cat "$RUN/core-s0"), the budget $b"; else
      w=$(($(cat "$RUN/core-${BEFORE[$t]}") - ZIPXML_WAS))
      note "[$t] the core probe $(cat "$RUN/core-$t"), the budget $b, on ${BEFORE[$t]}: $((w - b)) less (the estimate ${ESTIMATE[$t]})"
    fi
    case $t in
      1b) check "[1b] saves less than $LEAST, so it is not committed (ruling A 3)" [ $((w - b)) -lt "$LEAST" ] ;;
      *) check "[$t] the budget is ${BUDGETS[$t]}, as its commit says" same "$b" "${BUDGETS[$t]}"
        [ "$t" = s0 ] || check "[$t] saves $LEAST or more" [ $((w - b)) -ge "$LEAST" ] ;;
    esac
  done
  b=$(($(cat "$RUN/core-2c") - ZIPXML_WAS))
  note "the budget at the end: $b, $((CEILING - b)) under the ceiling $CEILING, $((TARGET - b)) under the target $TARGET"
  check "the budget is $TARGET or less (Acceptance)" [ "$b" -le "$TARGET" ]
  note "## 1c. the files the tests keep, against the start's"
  for g in host i686; do
    for t in 1a 2a 2b 2c; do
      SHOW="compare-lists.py 1 <run>/kept-s0-$g <run>/kept-$t-$g"
      run "$RUN/cmp-kept" python3 -I -B "$S/compare-lists.py" 1 "$RUN/kept-s0-$g" "$RUN/kept-$t-$g"
      if [ "$RC" = 0 ]; then ok "[$t] $g: every starting name is there with its starting hash"; else bad "[$t] $g: every starting name is there with its starting hash"; finding "a kept output differs at $t on $g"; fi
    done
    check "[2c] $g: the new names are the two new tests' alone" same "$(sed -n 's/^  new: \(.*\)\.[0-9]*\.[a-z]*\.xlsx$/\1/p' "$RUN/cmp-kept" | sort -u | tr '\n' ' ')" "$NEW_TESTS "
  done
}

probes() {
  note "## 2b. every size probe, section bytes, start and end"
  sort -n "$RUN"/probe-rows-* | awk '{ k = $1 " " $2; if ($4 != 0) bad = 1; v[k, $3] = $5; if (!(k in s)) { s[k]; o[++n] = k } }
    END { for (i = 1; i <= n; i++) { a = v[o[i], "s0"]; b = v[o[i], "2c"]; split(o[i], q, " "); printf "%-42s %8d %8d %8d\n", q[2], a, b, b - a } if (bad) print "A BUILD FAILED" }' >"$RUN/probes"
  cat "$RUN/probes"
  check "all $(wc -l <"$S/probes.txt") probes are built in both trees" same "$(wc -l <"$RUN/probes"):$(awk '$2 == 0 || $3 == 0' "$RUN/probes" | wc -l)" "$(wc -l <"$S/probes.txt"):0"
  check "the zip-xml probe is $ZIPXML_WAS in both, the core probe as in stage 1" same "$(awk '$1 == "probe-zip-xml" { print $2, $3 }' "$RUN/probes"):$(awk -v p="$CORE" '$1 == p { print $2, $3 }' "$RUN/probes")" "$ZIPXML_WAS $ZIPXML_WAS:$(cat "$RUN/core-s0") $(cat "$RUN/core-2c")"
  check "no probe grows by more than $GROWTH (ruling A 8)" same "$(awk -v g="$GROWTH" '$4 > g' "$RUN/probes" | wc -l)" 0
  note "probes that grew at all: $(awk '$4 > 0 { print $1 " " $4 }' "$RUN/probes" | tr '\n' ' ')"
}

controls() {
  note "## 5. the planted controls and the text scans"
  local f l=$RUN/corpus-2c-host.tsv
  sed '5s/\t0\t\([0-9]*\)\t./\t0\t\1\tz/' "$l" >"$RUN/ctl-byte"
  python3 -I -B "$S/compare-lists.py" 2 "$l" "$RUN/ctl-byte" --exact >"$RUN/ctl-1"; RC=$?
  accept "one changed hash in a corpus list is seen" eval '[ "$RC" = 1 ] && grep -q "differ 1, missing 0" "$RUN/ctl-1"'
  sed 5d "$RUN/kept-2c-host" >"$RUN/ctl-gone"
  python3 -I -B "$S/compare-lists.py" 1 "$RUN/kept-s0-host" "$RUN/ctl-gone" >"$RUN/ctl-2"; RC=$?
  accept "one missing kept file is seen" eval '[ "$RC" = 1 ] && grep -q "differ 0, missing 1" "$RUN/ctl-2"'
  mkdir -p "$RUN/ctl-corpus"; cp "$CORPUS/manifest.tsv" "$RUN/ctl-corpus/"; cp -r "$CORPUS/corpus" "$RUN/ctl-corpus/corpus"
  f=$(find "$RUN/ctl-corpus/corpus" -type f | sort | sed -n 1p); printf x >>"$f"
  bash "$S/hash-corpus.sh" "$RUN/bin-2c-host" "$RUN/ctl-corpus" "$S/flags.txt" "$RUN/ctl-3" 2>/dev/null; RC=$?
  accept "a corpus copy with one byte more is refused before any run" same "$RC:$([ -e "$RUN/ctl-3" ] && echo ran || echo none)" 3:none
  rm -r "${RUN:?}/ctl-corpus"
  accept "a budget one byte over the target fails the acceptance" not [ $((TARGET + 1)) -le "$TARGET" ]
  for f in "$SELF" "$S"/*.py "$S"/*.sh "$REPO/crates/emend/src/package.rs"; do
    check "${f##*/}: no home path, no address" eval '! grep -q -F "$HOME" "$f" && ! grep -q -E "$EMAIL_RE" "$f"'
  done
  check "the diff adds no non-ASCII byte and no U+2014" eval '! grep "^+" "$RUN/diff" | grep -q -F "$EMDASH" && [ "$(grep "^+" "$RUN/diff" | tr -d "\t\n -~" | wc -c)" = 0 ]'
  printf 'x control%sexample.invalid y\n' "$AT" >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
}

timing() {
  note "## 6. the timing, start and end in turn, nothing else of this run running (ruling A 6)"
  mkdir "$RUN/scale" "$RUN/work"
  cp "$CORPUS"/scale/corpus/{1b014c92bd83,35ad8624513a,456ab96bc553}.xlsx "$RUN/scale/"
  note "load average before: $(cut -d' ' -f1-3 /proc/loadavg)"
  SHOW="timing.py <copies> <work> <s0 host> <2c host> <s0 i686> <2c i686>"
  run "$RUN/timing" python3 -I -B "$S/timing.py" "$RUN/scale" "$RUN/work" "$RUN/bin-s0-host" "$RUN/bin-2c-host" "$RUN/bin-s0-i686" "$RUN/bin-2c-i686"
  note "load average after: $(cut -d' ' -f1-3 /proc/loadavg)"
  check "eight comparisons, every output equal" same "$(grep -c 'medians .*outputs equal' "$RUN/timing")" 8
  if [ "$RC" = 0 ]; then ok "no median is worse by more than a tenth"; else bad "no median is worse by more than a tenth"; finding "a time is worse by more than a tenth, or an output differs"; fi
  rm -r "${RUN:?}/scale" "${RUN:?}/work"
}

main() {
  cd "$REPO" || return 1
  local t n
  header
  commits || return 1
  readonly TOP
  start_lane privacy lane_privacy; PRIV=$!
  note "## 1. each tree: the core probe, the tests on both targets, the copy tools; three trees at a time"
  local p1 p2 p3
  start_lane tree-s0 lane_tree s0; p1=$!
  start_lane tree-1a lane_tree 1a; p2=$!
  start_lane tree-2a lane_tree 2a; p3=$!
  wait $p1 $p2 $p3
  start_lane tree-2b lane_tree 2b; p1=$!
  start_lane tree-2c lane_tree 2c; p2=$!
  start_lane tree-1b lane_tree 1b; p3=$!
  wait $p1 $p2 $p3
  for t in s0 1a 1b 2a 2b 2c; do lane_out "tree-$t"; done
  figures
  note "## 2. the size probes, five at a time, and the documentation's pages"
  local ps=()
  for n in 0 1 2 3; do start_lane "probes-$n" lane_probes "$n"; ps+=($!); done
  start_lane probes-4 lane_probes 4; ps+=($!)
  wait "${ps[@]}"
  start_lane docs lane_docs; wait $!
  for n in 0 1 2 3 4; do lane_out "probes-$n"; done
  lane_out docs
  probes
  stage_corpus
  note "## 4. the gate at HEAD"
  start_lane host lane_host; p1=$!
  start_lane i686 lane_i686; p2=$!
  start_lane lint lane_lint; p3=$!
  wait $p1 $p2 $p3 "$PRIV"
  for t in host i686 lint privacy; do lane_out "$t"; done
  check "the gate printed PASS for each of its nine steps, once" same "$(cat "$RUN"/gate-* | grep '^PASS ' | awk '{ print $2 }' | sort | tr '\n' ' ')" "clippy doc fmt host hygiene i686 licences native privacy "
  controls
  for t in "$RUN"/t-* "$RUN"/x-*; do rm -r "${t:?}"; done
  timing
  check "the corpus, 39 files and 4 scale files, equals its manifests after the run (ruling A 1)" corpus_intact
  check "the manifests are the ones before the run" same "$(sha256sum "$CORPUS/manifest.tsv" "$CORPUS/scale/manifest.tsv" | cut -d' ' -f1)" "$(cat "$RUN/manifests-start")"
  run "$RUN/status-end" git status --porcelain
  check "the tree is clean at the end, HEAD has not moved" same "$(bytes_of "$RUN/status-end"):$(git rev-parse HEAD)" "0:$TOP"
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "run log checks all as expected: yes"; else note "run log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/run.log"
exit "${PIPESTATUS[0]}"
