#!/usr/bin/env bash
# Milestone 12 part 4 P5 verify.log: the publication of emend 0.4.0 and
# emend-calc 0.4.0 read back, one crate per run (specs/0071, planning
# rulings AD and AE). The maintainer published both from a checkout of the tag
# v0.4.0. No token: none is set, read or logged; nothing is published, yanked
# or changed on the registry by this script.
#
# Usage: RUN_DIR=<dir> SOURCE_DIR=<dir> bash m12p4-p5-verify.sh <crate> dry <phase commit>
#        RUN_DIR=<dir> bash m12p4-p5-verify.sh <crate> logged <phase commit>
# <crate> is emend or emend-calc. RUN_DIR must not exist and lies under
# <phase>; the log is RUN_DIR/verify.log. dry copies the inputs from
# SOURCE_DIR and makes no network call; logged downloads them with curl -q
# over https, user agent "crate-verify". The inputs, for each crate:
# <crate>-0.4.0.crate, <crate>-0.3.0.crate, index-<crate>, api-<crate>.json.
#
# Built from specs/0066 P5's verify script (records/logs/m11p6-p5,
# m11p6-p5-verify.sh, sha256 32321356...; kept beside this one as
# model-m11p6-p5-verify.sh). Its checks are carried with these changes, a new
# series:
#  TX1. The names: Milestone 12 part 4 P5, <phase> m12p4-p5; the phase commit
#       is the doc commit of ruling AE by its subject; specs/0071 and
#       ROADMAP.md pinned at its blobs. The user agent is the generic
#       "crate-verify".
#  TX2. The version 0.4.0, the tag v0.4.0, pinned at the full sha of c819ec8
#       and read by its subject.
#  TX3. The versions: emend 0.1.0, 0.1.1, 0.1.2, 0.2.0, 0.3.0 and 0.4.0;
#       emend-calc 0.3.0 and 0.4.0; exactly these on the index and on the
#       page, yanked false, the earlier cksums equal to those of
#       records/logs/m11p6-p5/verify-<crate>.log (read at the phase commit).
#  TX4. Both crates now have an earlier version, so 0.3.0's published crate
#       file is an input for both, checked against its recorded cksum, and the
#       mode comparison with it is made for both. 0.3.0's own modes are checked
#       against what specs/0066 P5 read (emend 90 files 755, emend-calc 37,
#       cargo's three 644). A mode difference stays a NOTE.
#  TX5. The count: "Packaged N files" of records/logs/m12p4-close/pre.log, 92
#       and 49, plus .cargo_vcs_info.json: 93 and 50.
#  TX6. Ruling AD 4, new: section 8 compares by sha256 the package's README.md
#       and every file under src with the same files read from the tag's tree
#       by git itself (git ls-tree and git show, not the extracted archive of
#       section 7), in both directions. Sections 7 and 8 both run, so a
#       changed file under src gives two FINDING lines, one from each, and one
#       STOP; the later sections are renumbered.
#  TX7. Ruling AE 2, new: the crate file's sha256 and the index's cksum are
#       printed in full on one line each and compared; in a logged run the
#       cksum must also begin with the eight digits planning read from the
#       index (emend 79f63828, emend-calc d2eebd2e). A dry run's crate file is
#       built locally, so that check is not made there.
#  TX8. Ruling AD 6: a byte difference, a cksum difference, a missing or
#       yanked version is a FINDING and a STOP.
#  TX9. The control of .cargo_vcs_info.json planted another commit by writing
#       0 as the tag's last digit; c819ec8's full sha ends in 0, so the first
#       dry run (d1) refused both positives there. It now writes a digit the
#       tag's sha does not end in.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> [SOURCE_DIR=<dir>] bash m12p4-p5-verify.sh emend|emend-calc dry|logged <phase commit>"
CN=${1:-}
MODE=${2:-}
C=${3:-}
RUN=${RUN_DIR:-}
SRC=${SOURCE_DIR:-}
if [ "$#" -ne 3 ] || [ -z "$RUN" ] || [ -z "$C" ]; then echo "$USAGE" >&2; exit 2; fi
case "$CN" in
  emend | emend-calc) ;;
  *) echo "$USAGE" >&2; exit 2 ;;
esac
case "$MODE" in
  dry) [ -n "$SRC" ] || { echo "dry needs SOURCE_DIR" >&2; exit 2; } ;;
  logged) [ -z "${SOURCE_DIR+x}" ] || { echo "logged takes no SOURCE_DIR" >&2; exit 2; } ;;
  *) echo "$USAGE" >&2; exit 2 ;;
esac
TOOLS="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail awk date cmp bash python3 find tar gzip cp curl"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m12p4-p5
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
if [ "$MODE" = dry ]; then [ -d "$SRC" ] || { echo "SOURCE_DIR is not a directory" >&2; exit 2; }; fi
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2
mkdir -p "$RUN" || exit 2
readonly W=$RUN/work
mkdir -p "$W/in" "$W/crate" "$W/tag" "$W/ctl" "$RUN/tmp" || exit 2
export TMPDIR=$RUN/tmp
if [ "$MODE" = dry ]; then
  # A dry run reaches no network: the proxies name a closed local port.
  export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9
fi

# ==== body begins
readonly VER=0.4.0
readonly PREV=0.3.0
readonly RV_WANT=1.89
readonly SPEC=specs/0071-excel-check-and-release-0-4-0.md
readonly SPEC_WANT=e3bb9289d9e54218ae5678e60084dcd59085ca1a30fd9f44269a3ef1430e5907
readonly ROADMAP_WANT=383a18cc9a39eae7112acd10104e12bb9270dc0e763e4a84a7eb3e05e70d2a2f
readonly PHASE_SUBJECT="M12 part 4: the word for P5's read-back (0071 ruling AE)"
readonly TAG=v0.4.0
readonly TAG_WANT=c819ec848e2b70f8d6b43c8c216c941c6b8b1b50
readonly TAG_SUBJECT="M12 part 4: the close-out's trial verified (0071 ruling AB)"
readonly COUNT_LOG=records/logs/m12p4-close/pre.log
readonly CK_LOG=records/logs/m11p6-p5/verify-$CN.log
readonly CDIR=crates/$CN
readonly CRATE=$CN-$VER.crate
readonly CRATE_URL=https://static.crates.io/crates/$CN/$CRATE
readonly INDEX_NAME=index-$CN
readonly INDEX_URL=https://index.crates.io/em/en/$CN
readonly API_NAME=api-$CN.json
readonly API_URL=https://crates.io/api/v1/crates/$CN
readonly UA=crate-verify
readonly PK=$W/crate/$CN-$VER
readonly CARGO_NAMES_WANT=".cargo_vcs_info.json Cargo.lock Cargo.toml"
readonly CARGO_ADDS_WANT=".cargo_vcs_info.json Cargo.lock"
readonly CARGO_REWRITES_WANT="Cargo.toml"
readonly PREV_CRATE=$CN-$PREV.crate
readonly PREV_URL=https://static.crates.io/crates/$CN/$PREV_CRATE
if [ "$CN" = emend ]; then
  readonly COUNT_WANT=92
  readonly EARLIER="0.1.0 0.1.1 0.1.2 0.2.0 0.3.0"
  readonly UNPACKAGED_WANT="examples/edit_cell.rs examples/new_workbook.rs"
  readonly README_TAG=README.md
  readonly PREV_MODES_WANT="644:3 755:90"
  readonly PLANNING_CK=79f63828
else
  readonly COUNT_WANT=49
  readonly EARLIER="0.3.0"
  readonly UNPACKAGED_WANT="(none)"
  readonly README_TAG=crates/emend-calc/README.md
  readonly PREV_MODES_WANT="644:3 755:37"
  readonly PLANNING_CK=d2eebd2e
fi
readonly VERSIONS_WANT="$EARLIER $VER"
FAILS=0
FINDINGS=0
STOPS=0
NOTES=0
MD_TAG=unread
MD_PREV=unread
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
# must <what> <command...>: a check; on failure it prints "no" and returns 1,
# and the caller returns at once.
must() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; return 1; fi; }
control() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; return 1; fi; }
not() { ! "$@"; }
same() { [ "$1" = "$2" ]; }
hex64() { [[ "$1" =~ ^[0-9a-f]{64}$ ]]; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
mode_note() { note "NOTE: $1"; NOTES=$((NOTES + 1)); }
sha_of() { sha256sum <"$1" | cut -d' ' -f1; }
is_emend() { same "$CN" emend; }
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
# The words the body self-check counts, each built from halves so that the
# check's own text holds none of them.
EXW=ex; EXW=${EXW}it
EVW=ev; EVW=${EVW}al
DNW=/dev; DNW=${DNW}/null
PYW=pyth; PYW=${PYW}on3
# body_lines <file>: the lines between the two body markers, comments out.
body_lines() {
  awk '$0 == "# ==== body begins" { on = 1; next } $0 == "# ==== body ends" { on = 0 } on { l = $0; sub(/^[ \t]+/, "", l); if (substr(l, 1, 1) != "#") print l }' "$1"
}
count_x() { body_lines "$1" | grep -c -E "(^|[;&|({ ])$EXW([ ]+[0-9\"\$]|[ ]*(\$|;|\)|\}))"; }
count_v() { body_lines "$1" | grep -c -E "(^|[;&|({ ])$EVW( |\$)"; }
count_n() { body_lines "$1" | grep -c -F "$DNW"; }
count_p() {
  awk -v w="$PYW" '{ l = $0; sub(/^[ \t]+/, "", l); if (substr(l, 1, 1) == "#") next; s = l
    while ((i = index(s, w)) > 0) { r = substr(s, i + length(w)); if (r ~ /^[ \t]+(-|[^ \t]*[.]py([ \t"]|$))/ && r !~ /^ -I -B( |$)/) { n++; break }; s = r }
  } END { print n + 0 }' "$1"
}

header() {
  note "## M12 part 4 P5 verify.log: the publication of $CN $VER read back"
  note "crate: $CN; mode: $MODE; phase commit given: $C; run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "urls: crate $CRATE_URL; $PREV's crate $PREV_URL; index $INDEX_URL; page $API_URL; user agent \"$UA\""
  if [ "$MODE" = dry ]; then note "dry: the inputs are copied from <source>; no network call is made (the proxies name a closed local port)"; fi
  note "roots: <work> is <run>/work; <run> is RUN_DIR; <source> is SOURCE_DIR (dry); <phase> is <home>/.cache/emend-build/m12p4-p5; <repo> is the repository; <home> the account's home"
  SHOW="command -v <each tool of the list>"
  run "$W/tools" tool_paths
  SHOW="sha256sum <phase>/scripts/m12p4-p5-verify.sh"
  run "$W/self-sha" sha256sum "$SELF"
  note "## the script that wrote this log"
  sed 's/^/#     /' "$SELF"
  note "## the body self-check (SV4) and the python form (specs/0051 ruling L)"
  printf '%s\n' '# ==== body begins' "  $EXW 2" "f() { $EXW; }" "x || $EXW" "echo \"$EXW status\"" "y=\$($EVW 'z')" "a 2>$DNW" "$PYW -c x" "$PYW -I -B -c x" "# $PYW -c x" "command -v $PYW" "$PYW tool.py" '# ==== body ends' >"$W/ctl/body-fixture"
  run "$W/ctl/body-fixture.show" cat "$W/ctl/body-fixture"
  local n
  for k in x v n p; do
    n=$(count_$k "$SELF")
    note "  $k in this script's body: $n; in the fixture: $(count_$k "$W/ctl/body-fixture")"
  done
  must "the body holds no exit builtin" same "$(count_x "$SELF")" 0 || return 1
  control "the same count finds the fixture's three exit calls and not its echoed word" same "$(count_x "$W/ctl/body-fixture")" 3 || return 1
  must "the body holds no e-v-a-l builtin" same "$(count_v "$SELF")" 0 || return 1
  control "the same count finds the fixture's one" same "$(count_v "$W/ctl/body-fixture")" 1 || return 1
  must "the body sends no output or standard error to the null device" same "$(count_n "$SELF")" 0 || return 1
  control "the same count finds the fixture's one" same "$(count_n "$W/ctl/body-fixture")" 1 || return 1
  must "every python call carries -I -B" same "$(count_p "$SELF")" 0 || return 1
  control "the same count finds the fixture's two calls without -I -B and not its other three lines" same "$(count_p "$W/ctl/body-fixture")" 2 || return 1
}
tool_paths() { local t; for t in $TOOLS; do echo "$t $(command -v "$t")"; done; }

sec_env() {
  note "## 1. the environment: the API key and the registry token variables (values never printed)"
  note "ANTHROPIC_API_KEY: $([ -n "${ANTHROPIC_API_KEY+x}" ] && echo set || echo unset)"
  key_unset() { [ -z "${ANTHROPIC_API_KEY+x}" ]; }
  must "ANTHROPIC_API_KEY is not set" key_unset || return 1
  key_ctl() { local ANTHROPIC_API_KEY=planted; key_unset; }
  control "the same check refuses a shell where it is set" not key_ctl || return 1
  tok_state() { if [ -n "${!1+x}" ]; then echo set; else echo absent; fi; }
  note "CARGO_REGISTRY_TOKEN: $(tok_state CARGO_REGISTRY_TOKEN); CARGO_REGISTRIES_CRATES_IO_TOKEN: $(tok_state CARGO_REGISTRIES_CRATES_IO_TOKEN)"
  tokens_absent() { same "$(tok_state CARGO_REGISTRY_TOKEN) $(tok_state CARGO_REGISTRIES_CRATES_IO_TOKEN)" "absent absent"; }
  must "the two registry token variables are absent" tokens_absent || return 1
  tok_ctl() { local CARGO_REGISTRY_TOKEN=planted; tokens_absent; }
  control "the same check refuses a shell where one is set" not tok_ctl || return 1
  note "<home>/.cargo/credentials.toml is named here and opened, listed or read by nothing in this script; no cargo command runs"
}

sec_git() {
  note "## 2. the phase commit, the tag and the working tree (TX1, TX2)"
  run "$W/head" git rev-parse HEAD
  must "the phase commit given is HEAD, a full sha" same "$RC:$(cat "$W/head")" "0:$C" || return 1
  SHOW="git log --format=%H -n 1 -F --grep=\"$PHASE_SUBJECT\""
  run "$W/pc" git log --format=%H -n 1 -F --grep="$PHASE_SUBJECT"
  must "the phase commit is the doc commit of ruling AE by its subject" same "$RC:$(cat "$W/pc")" "0:$C" || return 1
  SHOW="git show $C:$SPEC | sha256sum"
  run "$W/spec-sha" blob_sha "$C:$SPEC"
  must "the phase commit's spec is the pinned blob" same "$RC:$(cat "$W/spec-sha")" "0:$SPEC_WANT" || return 1
  SHOW="git show $C:ROADMAP.md | sha256sum"
  run "$W/roadmap-sha" blob_sha "$C:ROADMAP.md"
  must "the phase commit's ROADMAP.md is the pinned blob" same "$RC:$(cat "$W/roadmap-sha")" "0:$ROADMAP_WANT" || return 1
  run "$W/status-entry" git status --porcelain
  must "the working tree is clean at entry" same "$RC:$(wc -c <"$W/status-entry")" "0:0" || return 1
  printf ' M ROADMAP.md\n' >"$W/ctl/status"
  control "the same check refuses a status of one line" not same "0:$(wc -c <"$W/ctl/status")" "0:0" || return 1
  run "$W/tag-ref" git rev-parse -q --verify "refs/tags/$TAG"
  must "the tag $TAG names $TAG_WANT" same "$RC:$(cat "$W/tag-ref")" "0:$TAG_WANT" || return 1
  run "$W/tag-type" git cat-file -t "refs/tags/$TAG"
  must "the tag is lightweight: its ref names an object of type commit" same "$RC:$(cat "$W/tag-type")" "0:commit" || return 1
  run "$W/tree-type" git cat-file -t "$TAG_WANT^{tree}"
  control "the same type reading gives tree for the commit's tree" same "$RC:$(cat "$W/tree-type")" "0:tree" || return 1
  SHOW="git log -1 --format=%s $TAG_WANT"
  run "$W/tag-subject" git log -1 --format=%s "$TAG_WANT"
  must "the tag's commit is the doc commit of ruling AB by its subject" same "$RC:$(cat "$W/tag-subject")" "0:$TAG_SUBJECT" || return 1
  run "$W/anc" git merge-base --is-ancestor "$TAG_WANT" "$C"
  must "the tag's commit is an ancestor of the phase commit" same "$RC" 0 || return 1
}
blob_sha() { git show "$1" | sha256sum | cut -d' ' -f1; }

# The recorded values: the close-out's "Packaged N files" for this crate (the
# line after its "Packaging <crate> v0.4.0" line, before the next Packaging
# line) and specs/0066 P5's cksums of the earlier versions, read from the
# "index line:" lines of its log's index reading (the first reading, before
# the planted ones) and from its line that compares 0.3.0's crate file.
count_packaged() {
  git show "$C:$COUNT_LOG" | awk -v p="   Packaging $CN v$VER (" 'index($0, p) == 1 { on = 1; next } /^   (Packaging|Verifying) / { on = 0 } on && /^    Packaged [0-9]+ files, / { print }'
}
# recorded_rows: "<version> <cksum>" for each line of the recorded log's first
# index reading, which starts at the first "index line:" line and ends at the
# first line that is not one.
recorded_rows() {
  git show "$C:$CK_LOG" | awk -v cn="$CN" '/^index line: / && st < 2 { st = 1; if ($4 != cn "," || $8 != "false,") { print "BAD " $0; next } v = $6; sub(/,$/, "", v); print v, $NF; next } st == 1 { st = 2 }'
}
ck_prev() { git show "$C:$CK_LOG" | grep -E "^# the crate file's sha256: [0-9a-f]{64}; the index's line for 0[.]3[.]0: ROW $CN 0[.]3[.]0 1 [0-9a-f]{64} false\$"; }
# ck_of <version>: its recorded cksum.
ck_of() { awk -v v="$1" '$1 == v { print $2 }' "$W/recorded"; }
# rows_ok <file>: exactly the earlier versions in order, a 64-hex value each.
rows_ok() { same "$(cut -d' ' -f1 "$1" | tr '\n' ' ' | sed 's/ $//')" "$EARLIER" && same "$(grep -c -E '^[0-9.]+ [0-9a-f]{64}$' "$1")" "$(wc -l <"$1")"; }
sec_recorded() {
  note "## 3. the values recorded before this run, read at the phase commit (TX3, TX5)"
  SHOW="git show $C:$COUNT_LOG | awk (the \"Packaged N files\" line after \"   Packaging $CN v$VER (\")"
  run "$W/count-packaged" count_packaged
  must "the close-out's pre log holds one \"Packaged N files\" line for $CN" same "$RC:$(wc -l <"$W/count-packaged")" "0:1" || return 1
  P1_N=$(sed -E 's/^    Packaged ([0-9]+) files, .*/\1/' "$W/count-packaged")
  note "the close-out's packaged count for $CN: $P1_N"
  must "it reads $COUNT_WANT" same "$P1_N" "$COUNT_WANT" || return 1
  printf '%s\n' "   Packaging emend v$VER (x)" "    Packaged 1 files, x" "   Packaging emend-calc v$VER (x)" "    Packaged 2 files, x" "   Verifying emend v$VER (x)" "    Packaged 3 files, x" >"$W/ctl/count-log"
  ctl_count() { awk -v p="   Packaging $1 v$VER (" 'index($0, p) == 1 { on = 1; next } /^   (Packaging|Verifying) / { on = 0 } on && /^    Packaged [0-9]+ files, / { print }' "$W/ctl/count-log" | tr '\n' ' '; }
  note "the same reading of a planted log: emend \"$(ctl_count emend)\"; emend-calc \"$(ctl_count emend-calc)\""
  control "the same reading takes each crate's own line and no later one" same "$(ctl_count emend)|$(ctl_count emend-calc)" "    Packaged 1 files, x |    Packaged 2 files, x " || return 1
  SHOW="git show $C:$CK_LOG | awk (the version and the cksum of each line of its first index reading)"
  run "$W/recorded" recorded_rows
  must "specs/0066 P5's log gives a 64-hex cksum, yanked false, for exactly $EARLIER" rows_ok "$W/recorded" || return 1
  sed '$d' "$W/recorded" >"$W/ctl/recorded-short"
  control "the same check refuses the reading without its last line" not rows_ok "$W/ctl/recorded-short" || return 1
  sed '$s/.$//' "$W/recorded" >"$W/ctl/recorded-cut"
  control "the same check refuses a value one digit short" not rows_ok "$W/ctl/recorded-cut" || return 1
  SHOW="git show $C:$CK_LOG | grep -E (the line that compares $PREV's crate file with the index)"
  run "$W/ck-prev" ck_prev
  must "specs/0066 P5's log holds one line comparing $PREV's crate file with the index" same "$RC:$(wc -l <"$W/ck-prev")" "0:1" || return 1
  CK_PREV=$(ck_of "$PREV")
  must "both values of that line are the recorded cksum of $PREV" same "$(grep -o -E '[0-9a-f]{64}' "$W/ck-prev" | tr '\n' ' ')" "$CK_PREV $CK_PREV " || return 1
  control "the 64-hex test refuses an empty value" not hex64 "" || return 1
  must "the 64-hex test accepts the recorded cksum of $PREV" hex64 "$CK_PREV" || return 1
}

fetch() {
  local name=$1 url=$2
  if [ "$MODE" = logged ]; then
    SHOW="curl -q -sS --fail --proto =https --tlsv1.2 --max-time 120 -A $UA -o <work>/in/$name -w '%{http_code}\\n' $url"
    run "$W/in/$name.curl" curl -q -sS --fail --proto =https --tlsv1.2 --max-time 120 -A "$UA" -o "$W/in/$name" -w '%{http_code}\n' "$url"
    must "curl exits 0 with HTTP code 200 and nothing else on its output" same "$RC:$(cat "$W/in/$name.curl")" "0:200" || return 1
  else
    run "$W/in/$name.cp" cp "$SRC/$name" "$W/in/$name"
    must "the copy exits 0 with no output" same "$RC:$(wc -c <"$W/in/$name.cp")" "0:0" || return 1
  fi
  run "$W/in/$name.sha" sha256sum "$W/in/$name"
  must "$name is there and not empty" test -s "$W/in/$name" || return 1
  note "$name: $(wc -c <"$W/in/$name") bytes"
}
sec_inputs() {
  note "## 4. the four inputs"
  fetch "$CRATE" "$CRATE_URL" || return 1
  fetch "$PREV_CRATE" "$PREV_URL" || return 1
  fetch "$INDEX_NAME" "$INDEX_URL" || return 1
  fetch "$API_NAME" "$API_URL" || return 1
  CRATE_SHA=$(sha_of "$W/in/$CRATE")
  note "the crate file's sha256: $CRATE_SHA"
  PREV_SHA=$(sha_of "$W/in/$PREV_CRATE")
  note "$PREV's crate file's sha256: $PREV_SHA; recorded: $CK_PREV"
  if ! same "$PREV_SHA" "$CK_PREV"; then
    bad "$PREV's crate file's sha256 is the recorded cksum"
    finding "$PREV's crate file's sha256 $PREV_SHA is not the recorded $CK_PREV"
    return 1
  fi
  ok "$PREV's crate file's sha256 is the recorded cksum"
}

sec_index() {
  note "## 5. the index entry (TX3, TX7) and the dependencies"
  : >"$W/ctl/empty"
  cat >"$W/index.py" <<'PYEOF'
import json, sys
rows = {}
order = []
for line in open(sys.argv[1], encoding="utf-8"):
    line = line.strip()
    if not line:
        continue
    r = json.loads(line)
    print("index line: name %s, vers %s, yanked %s, rust_version %s, cksum %s" % (r.get("name"), r.get("vers"), json.dumps(r.get("yanked")), r.get("rust_version"), r.get("cksum")))
    rows.setdefault(r.get("vers"), []).append(r)
    order.append(r.get("vers"))
print("VERSIONS %s" % " ".join(sorted(order)))
for v in sys.argv[2:]:
    rs = rows.get(v, [])
    if len(rs) == 1:
        r = rs[0]
        rv = r.get("rust_version")
        print("ROW %s %s 1 %s %s" % (r.get("name"), v, r.get("cksum"), json.dumps(r.get("yanked"))))
        print("RV %s %s" % (v, "none" if rv is None else rv))
        for d in sorted(r.get("deps") or [], key=lambda d: (d.get("name") or "", d.get("kind") or "")):
            print("DEP %s %s %s %s %s %s %s %s %s %s" % (v, d.get("name"), d.get("req"), d.get("kind") or "normal",
                  json.dumps(d.get("optional", False)), json.dumps(d.get("default_features", True)),
                  ",".join(sorted(d.get("features") or [])) or "-", d.get("target"), d.get("package"), d.get("registry")))
    else:
        print("ROW none %s %d none none" % (v, len(rs)))
        print("RV %s none" % v)
PYEOF
  run "$W/index.out" python3 -I -B "$W/index.py" "$W/in/$INDEX_NAME" $VERSIONS_WANT
  must "the index reader exits 0" same "$RC" 0 || return 1
  row() { grep -E "^ROW [^ ]+ $1 " "$2"; }
  rv() { grep -E "^RV $1 " "$2"; }
  vers_line() { grep -E '^VERSIONS ' "$1"; }
  note "the crate file's sha256: $CRATE_SHA; the index's line for $VER: $(row "$VER" "$W/index.out")"
  local ick
  ick=$(row "$VER" "$W/index.out" | cut -d' ' -f5)
  note "$CN $VER: the sha256 of the crate file fetched: $CRATE_SHA"
  note "$CN $VER: the index's cksum in full:            $ick"
  if ! same "$(row "$VER" "$W/index.out")" "ROW $CN $VER 1 $CRATE_SHA false"; then
    bad "the index holds one line for $CN $VER, yanked false, its cksum the crate file's sha256"
    finding "the index's line for $VER is not \"ROW $CN $VER 1 $CRATE_SHA false\""
    return 1
  fi
  ok "the index holds one line for $CN $VER, yanked false, its cksum the crate file's sha256"
  if [ "$MODE" = logged ]; then
    if ! same "${ick:0:8}" "$PLANNING_CK"; then
      bad "the index's cksum for $VER begins with $PLANNING_CK, as planning read it (ruling AE 2)"
      finding "the index's cksum for $VER does not begin with $PLANNING_CK"
      return 1
    fi
    ok "the index's cksum for $VER begins with $PLANNING_CK, as planning read it (ruling AE 2)"
    control "the same comparison refuses $PREV's cksum" not same "${CK_PREV:0:8}" "$PLANNING_CK" || return 1
  else
    note "dry: the crate file is built locally, so its cksum is not compared with planning's $PLANNING_CK (TX7)"
  fi
  if ! same "$(rv "$VER" "$W/index.out")" "RV $VER $RV_WANT"; then
    bad "the index's line for $VER has rust_version $RV_WANT"
    finding "the index's rust_version for $VER is not $RV_WANT: $(rv "$VER" "$W/index.out")"
    return 1
  fi
  ok "the index's line for $VER has rust_version $RV_WANT"
  if ! same "$(vers_line "$W/index.out")" "VERSIONS $VERSIONS_WANT"; then
    bad "the index's versions are exactly $VERSIONS_WANT"
    finding "the index's versions are \"$(vers_line "$W/index.out")\", not \"VERSIONS $VERSIONS_WANT\""
    return 1
  fi
  ok "the index's versions are exactly $VERSIONS_WANT"
  local v ck
  for v in $EARLIER; do
    ck=$(ck_of "$v")
    if ! same "$(row "$v" "$W/index.out")" "ROW $CN $v 1 $ck false"; then
      bad "the index still holds one line for $v, yanked false, its cksum the recorded one"
      finding "the index's line for $v is not \"ROW $CN $v 1 $ck false\""
      return 1
    fi
    ok "the index still holds one line for $v, yanked false, its cksum the recorded one"
  done
  if ! is_emend; then sec_deps || return 1; fi
  printf '{"name":"%s","vers":"%s","cksum":"%s","yanked":true,"rust_version":"%s"}\n' "$CN" "$VER" "$CRATE_SHA" "$RV_WANT" >"$W/ctl/index-yanked"
  SHOW="python3 -I -B <work>/index.py <work>/ctl/index-yanked $VER"
  run "$W/ctl/index-yanked.out" python3 -I -B "$W/index.py" "$W/ctl/index-yanked" "$VER"
  control "the same comparison refuses a planted line yanked true" not same "$(row "$VER" "$W/ctl/index-yanked.out")" "ROW $CN $VER 1 $CRATE_SHA false" || return 1
  printf '{"name":"%s","vers":"%s","cksum":"%s","yanked":false,"rust_version":"1.88"}\n' "$CN" "$VER" "$CRATE_SHA" >"$W/ctl/index-rv"
  SHOW="python3 -I -B <work>/index.py <work>/ctl/index-rv $VER"
  run "$W/ctl/index-rv.out" python3 -I -B "$W/index.py" "$W/ctl/index-rv" "$VER"
  control "the same comparisons accept that line's row and refuse its rust_version 1.88" same "$(row "$VER" "$W/ctl/index-rv.out") $(rv "$VER" "$W/ctl/index-rv.out")" "ROW $CN $VER 1 $CRATE_SHA false RV $VER 1.88" || return 1
  { cat "$W/in/$INDEX_NAME"; printf '{"name":"%s","vers":"9.9.9","cksum":"%s","yanked":false,"rust_version":"%s"}\n' "$CN" "$CRATE_SHA" "$RV_WANT"; } >"$W/ctl/index-extra"
  SHOW="python3 -I -B <work>/index.py <work>/ctl/index-extra $VERSIONS_WANT  (the index with one planted version added)"
  run "$W/ctl/index-extra.out" python3 -I -B "$W/index.py" "$W/ctl/index-extra" $VERSIONS_WANT
  control "the versions check refuses the index with one planted version added" not same "$(vers_line "$W/ctl/index-extra.out")" "VERSIONS $VERSIONS_WANT" || return 1
  control "the same comparison refuses an empty reading" not same "$(row "$VER" "$W/ctl/empty")" "ROW $CN $VER 1 $CRATE_SHA false" || return 1
}

# sec_deps (emend-calc): the index's dependencies of 0.4.0 against the
# tag's manifest. cargo writes a requirement given as a bare version with a
# caret; the manifest reader does the same so the two lines compare.
sec_deps() {
  cat >"$W/deps.py" <<'PYEOF'
import json, sys, tomllib
m = tomllib.load(open(sys.argv[1], "rb"))
v = sys.argv[2]
rows = []
for table, kind in (("dependencies", "normal"), ("dev-dependencies", "dev"), ("build-dependencies", "build")):
    for name, d in (m.get(table) or {}).items():
        if isinstance(d, str):
            d = {"version": d}
        req = d.get("version")
        if req is not None and req[:1].isdigit():
            req = "^" + req
        rows.append((name, kind, "DEP %s %s %s %s %s %s %s %s %s %s" % (v, name, req, kind,
                     json.dumps(d.get("optional", False)), json.dumps(d.get("default-features", True)),
                     ",".join(sorted(d.get("features") or [])) or "-", None, d.get("package"), None)))
print("TARGET_TABLES %d" % len(m.get("target") or {}))
for _, _, line in sorted(rows):
    print(line)
PYEOF
  SHOW="git show $TAG_WANT:$CDIR/Cargo.toml >\"<work>/tag-manifest.toml\""
  run "$W/tag-manifest.out" git_show_to "$TAG_WANT:$CDIR/Cargo.toml" "$W/tag-manifest.toml"
  must "the tag's manifest is read with no output" same "$RC:$(wc -c <"$W/tag-manifest.out")" "0:0" || return 1
  SHOW="python3 -I -B <work>/deps.py <work>/tag-manifest.toml $VER"
  run "$W/deps-manifest.out" python3 -I -B "$W/deps.py" "$W/tag-manifest.toml" "$VER"
  must "the manifest's dependency reader exits 0 and the manifest has no target tables" same "$RC:$(grep -E '^TARGET_TABLES ' "$W/deps-manifest.out")" "0:TARGET_TABLES 0" || return 1
  deps_of() { grep -E "^DEP $VER " "$1"; }
  note "the index's dependencies of $VER: $(deps_of "$W/index.out" | wc -l); the manifest's: $(deps_of "$W/deps-manifest.out" | wc -l)"
  must "the manifest gives exactly one dependency, emend, kind normal" same "$(deps_of "$W/deps-manifest.out" | cut -d' ' -f3,5 | tr '\n' ' ')" "emend normal " || return 1
  if ! same "$(deps_of "$W/index.out")" "$(deps_of "$W/deps-manifest.out")"; then
    bad "the index's dependencies of $VER are exactly the tag's manifest's (name, requirement, kind, optional, default features, features)"
    finding "the index's dependencies of $VER differ from the tag's manifest's"
    return 1
  fi
  ok "the index's dependencies of $VER are exactly the tag's manifest's (name, requirement, kind, optional, default features, features)"
  must "the requirement on emend is ^$VER" grep -q -E "^DEP $VER emend \\^$VER normal " "$W/index.out" || return 1
  sed -E "s/^(DEP $VER emend )\\^$VER /\\1^0.3.0 /" "$W/index.out" >"$W/ctl/deps-req"
  control "the same comparison refuses a planted requirement ^0.3.0" not same "$(deps_of "$W/ctl/deps-req")" "$(deps_of "$W/deps-manifest.out")" || return 1
  control "the same comparison refuses an empty reading" not same "$(deps_of "$W/ctl/empty")" "$(deps_of "$W/deps-manifest.out")" || return 1
}
git_show_to() { git show "$1" >"$2"; }

sec_entries() {
  note "## 6. the crate file's entries and its count of files (TX5)"
  run "$W/entries-v" tar -tvzf "$W/in/$CRATE"
  must "tar lists the crate file" same "$RC" 0 || return 1
  run "$W/entries" tar -tzf "$W/in/$CRATE"
  must "tar lists the names" same "$RC" 0 || return 1
  bad_entries() { awk -v p="$CN-$VER/" 'substr($0, 1, length(p)) != p || $0 ~ /(^|\/)[.][.](\/|$)/' "$1" | wc -l; }
  bad_types() { awk 'substr($1, 1, 1) != "-" && substr($1, 1, 1) != "d"' "$1" | wc -l; }
  note "entries: $(wc -l <"$W/entries"); outside $CN-$VER/ or holding \"..\": $(bad_entries "$W/entries"); neither a file nor a directory: $(bad_types "$W/entries-v")"
  if ! same "$(bad_entries "$W/entries") $(bad_types "$W/entries-v")" "0 0"; then
    bad "every entry is a file or a directory under $CN-$VER/, none holding \"..\""
    finding "the crate file holds an entry outside $CN-$VER/, with \"..\", or not a file or directory"
    return 1
  fi
  ok "every entry is a file or a directory under $CN-$VER/, none holding \"..\""
  printf '%s\n' "$CN-$VER/src/lib.rs" '../x' "$CN-$VER/../y" '/etc/z' >"$W/ctl/entries"
  control "the same reading finds the fixture's three bad entries" same "$(bad_entries "$W/ctl/entries")" 3 || return 1
  run "$W/extract" tar -xzf "$W/in/$CRATE" -C "$W/crate" --no-same-owner --no-same-permissions
  must "the crate file extracts with no output" same "$RC:$(wc -c <"$W/extract")" "0:0" || return 1
  SHOW="cd <work>/crate/$CN-$VER && find . -type f | sort"
  run "$W/files" pkg_files "$PK"
  N_FILES=$(wc -l <"$W/files")
  note "files in the package: $N_FILES; the close-out's \"Packaged N files\": $P1_N; plus .cargo_vcs_info.json, which cargo adds in a git checkout: $((P1_N + 1))"
  if ! same "$RC:$N_FILES" "0:$((P1_N + 1))"; then
    bad "the package's count of files is the close-out's plus one"
    finding "the package holds $N_FILES files, not $((P1_N + 1))"
    return 1
  fi
  ok "the package's count of files is the close-out's plus one"
}
pkg_files() { (cd "$1" && find . -type f | sed 's#^[.]/##' | sort); }

# tag_path <packaged file>: the file of the tag's tree it equals, or cargo.
tag_path() {
  case "$1" in
    .cargo_vcs_info.json | Cargo.lock | Cargo.toml) echo cargo ;;
    README.md) echo "$README_TAG" ;;
    Cargo.toml.orig) echo "$CDIR/Cargo.toml" ;;
    *) echo "$CDIR/$1" ;;
  esac
}
# compare_pkg <package dir> <tag dir> <list> <out>: one line per file, "<result>
# <file> <tag's file> <sha256>", result equal, differs, outside (no such file
# in the tag's tree) or cargo; prints the counts "equal differs outside cargo".
compare_pkg() {
  local pk=$1 tg=$2 list=$3 out=$4 f t eq=0 df=0 os=0 cg=0
  : >"$out"
  while IFS= read -r f; do
    t=$(tag_path "$f")
    if same "$t" cargo; then echo "cargo $f - $(sha_of "$pk/$f")" >>"$out"; cg=$((cg + 1))
    elif [ ! -f "$tg/$t" ]; then echo "outside $f $t $(sha_of "$pk/$f")" >>"$out"; os=$((os + 1))
    elif cmp -s "$pk/$f" "$tg/$t"; then echo "equal $f $t $(sha_of "$pk/$f")" >>"$out"; eq=$((eq + 1))
    else echo "differs $f $t $(sha_of "$pk/$f")" >>"$out"; df=$((df + 1)); fi
  done <"$list"
  echo "$eq $df $os $cg"
}
# missing_list <package list> <tag crate list>: the tag's crate files not in
# the package (Cargo.toml as Cargo.toml.orig), one per line.
missing_list() {
  local f p
  while IFS= read -r f; do
    p=$f; same "$f" Cargo.toml && p=Cargo.toml.orig
    same "$(grep -c -x -F "$p" "$1")" 1 || echo "$f"
  done <"$2"
}
oneline() { tr '\n' ' ' <"$1" | sed 's/ $//'; }
or_none() { if [ -n "$1" ]; then echo "$1"; else echo "(none)"; fi; }
tag_extract() { git archive "$TAG_WANT" | tar -x -C "$W/tag"; }
names_of() { awk -v r="$1" '$1 == r { print $2 }' "$2" | sort | tr '\n' ' ' | sed 's/ $//'; }
sec_compare() {
  note "## 7. every packaged file against the tag's tree, byte for byte"
  SHOW="git archive $TAG_WANT | tar -x -C <work>/tag"
  run "$W/tag-extract" tag_extract
  must "the tag's tree extracts with no output" same "$RC:$(wc -c <"$W/tag-extract")" "0:0" || return 1
  SHOW="cd <work>/tag/$CDIR && find . -type f | sort"
  run "$W/tag-files" pkg_files "$W/tag/$CDIR"
  local counts eq df os cg
  counts=$(compare_pkg "$PK" "$W/tag" "$W/files" "$W/compare")
  read -r eq df os cg <<<"$counts"
  SHOW="cat <work>/compare  (result, packaged file, the tag's file, sha256)"
  run "$W/compare.show" cat "$W/compare"
  note "compared: $(wc -l <"$W/compare") of $N_FILES; equal $eq; differing $df; outside the tag's tree $os; written by cargo $cg"
  if ! same "$df" 0; then
    bad "no packaged file differs from the tag's"
    while read -r r f t _; do same "$r" differs && finding "the packaged $f differs from the tag's $t"; done <"$W/compare"
    return 1
  fi
  ok "no packaged file differs from the tag's (count exactly 0)"
  if ! same "$os" 0; then
    bad "no packaged file lies outside the tag's tree"
    while read -r r f t _; do same "$r" outside && finding "the packaged $f has no file $t in the tag's tree"; done <"$W/compare"
    return 1
  fi
  ok "no packaged file lies outside the tag's tree (count exactly 0)"
  SHOW="missing_list <work>/files <work>/tag-files  (the tag's $CDIR files not in the package)"
  run "$W/missing" missing_list "$W/files" "$W/tag-files"
  note "the tag's $CDIR files: $(wc -l <"$W/tag-files"); not in the package: $(wc -l <"$W/missing")"
  if ! same "$RC:$(or_none "$(oneline "$W/missing")")" "0:$UNPACKAGED_WANT"; then
    bad "every file of the tag's $CDIR is packaged but: $UNPACKAGED_WANT"
    finding "the tag's $CDIR files not in the package are \"$(oneline "$W/missing")\", not \"$UNPACKAGED_WANT\""
    return 1
  fi
  ok "every file of the tag's $CDIR is packaged but: $UNPACKAGED_WANT"
  must "the comparison covered every packaged file: equal plus cargo is the count, and its lines are the count" same "$((eq + cg)):$(wc -l <"$W/compare")" "$N_FILES:$N_FILES" || return 1
  note "the files cargo writes, by name: $(names_of cargo "$W/compare")"
  local adds="" rewrites="" f
  for f in $(names_of cargo "$W/compare"); do
    if [ -f "$W/tag/$CDIR/$f" ]; then rewrites="$rewrites $f"; else adds="$adds $f"; fi
  done
  adds=${adds# }; rewrites=${rewrites# }
  note "cargo adds (no such file in the tag's $CDIR): $adds"
  note "cargo rewrites (the tag's file packaged as <name>.orig): $rewrites"
  if ! same "$(names_of cargo "$W/compare")|$adds|$rewrites" "$CARGO_NAMES_WANT|$CARGO_ADDS_WANT|$CARGO_REWRITES_WANT"; then
    bad "cargo writes exactly $CARGO_NAMES_WANT: adds $CARGO_ADDS_WANT, rewrites $CARGO_REWRITES_WANT"
    finding "the files cargo writes are not the expected ones"
    return 1
  fi
  ok "cargo writes exactly $CARGO_NAMES_WANT: adds $CARGO_ADDS_WANT, rewrites $CARGO_REWRITES_WANT"
  must "the packaged Cargo.toml.orig equals the tag's $CDIR/Cargo.toml" grep -q -x -E "equal Cargo[.]toml[.]orig $CDIR/Cargo[.]toml [0-9a-f]{64}" "$W/compare" || return 1
  must "the packaged README.md equals the tag's $README_TAG" grep -q -x -E "equal README[.]md $README_TAG [0-9a-f]{64}" "$W/compare" || return 1
  control "the cargo names read from an empty comparison are not the expected ones" not same "$(names_of cargo "$W/ctl/empty")" "$CARGO_NAMES_WANT" || return 1
  # Controls: a planted differing file counts exactly 1; a planted file
  # outside the tag's tree counts exactly 1; a planted missing file counts 1.
  run "$W/ctl/cp-diff" cp -r "$PK" "$W/ctl/pk-diff"
  must "the copy for the differing control exits 0" same "$RC" 0 || return 1
  printf 'x' >>"$W/ctl/pk-diff/src/lib.rs"
  local cc
  cc=$(compare_pkg "$W/ctl/pk-diff" "$W/tag" "$W/files" "$W/ctl/compare-diff")
  note "the planted differing copy reads (equal differing outside cargo): $cc"
  control "a copy with one byte appended to src/lib.rs counts differing exactly 1 and equal one fewer" same "$cc" "$((eq - 1)) 1 0 $cg" || return 1
  run "$W/ctl/cp-out" cp -r "$PK" "$W/ctl/pk-out"
  must "the copy for the outside control exits 0" same "$RC" 0 || return 1
  printf 'planted\n' >"$W/ctl/pk-out/src/planted.rs"
  { cat "$W/files"; echo src/planted.rs; } | sort >"$W/ctl/files-out"
  cc=$(compare_pkg "$W/ctl/pk-out" "$W/tag" "$W/ctl/files-out" "$W/ctl/compare-out")
  note "the planted outside copy reads (equal differing outside cargo): $cc"
  control "a copy with one planted file counts outside exactly 1, the rest as before" same "$cc" "$eq 0 1 $cg" || return 1
  grep -v -x -F src/lib.rs "$W/files" >"$W/ctl/files-missing"
  missing_list "$W/ctl/files-missing" "$W/tag-files" >"$W/ctl/missing"
  note "the planted list without src/lib.rs reads not packaged: $(wc -l <"$W/ctl/missing"): $(oneline "$W/ctl/missing")"
  local want_missing
  if is_emend; then want_missing="$UNPACKAGED_WANT src/lib.rs"; else want_missing="src/lib.rs"; fi
  control "a package list without src/lib.rs reads exactly one more file not packaged" same "$(oneline "$W/ctl/missing")" "$want_missing" || return 1
  control "the same comparison refuses that reading" not same "$(or_none "$(oneline "$W/ctl/missing")")" "$UNPACKAGED_WANT" || return 1
}

# Ruling AD 4 (TX6). tag_hashes: "<packaged path> <sha256>" for README.md and
# each file under src, read from the tag's tree by git show. pkg_hashes <dir>:
# the same for a package directory.
tag_hashes() {
  local p list
  echo "README.md $(blob_sha "$TAG_WANT:$README_TAG")"
  list=$(git ls-tree -r --name-only "$TAG_WANT" -- "$CDIR/src/") || return 1
  while IFS= read -r p; do echo "${p#"$CDIR/"} $(blob_sha "$TAG_WANT:$p")"; done <<<"$list"
}
pkg_hashes() {
  local f
  echo "README.md $(sha_of "$1/README.md")"
  (cd "$1" && find src -type f | sort) | while IFS= read -r f; do echo "$f $(sha_of "$1/$f")"; done
}
# compare_hashes <package hashes> <tag hashes> <out>: "<result> <path>
# <package sha256> <tag sha256>", result equal, differs, only-package or
# only-tag; prints the four counts in that order.
compare_hashes() {
  awk 'FILENAME == ARGV[1] { a[$1] = $2; next } { b[$1] = $2 }
    END { for (p in a) { if (!(p in b)) print "only-package", p, a[p], "-"; else if (a[p] "" == b[p] "") print "equal", p, a[p], b[p]; else print "differs", p, a[p], b[p] }
          for (p in b) if (!(p in a)) print "only-tag", p, "-", b[p] }' "$1" "$2" | sort -k 2 >"$3"
  awk '{ n[$1]++ } END { print n["equal"] + 0, n["differs"] + 0, n["only-package"] + 0, n["only-tag"] + 0 }' "$3"
}
sec_hashes() {
  note "## 8. README.md and every file under src, by sha256, against the tree of $TAG (ruling AD 4)"
  SHOW="git ls-tree -r --name-only $TAG_WANT -- $CDIR/src/ | (git show $TAG_WANT:<file> | sha256sum); and $README_TAG"
  run "$W/hash-tag" tag_hashes
  must "the tag's hashes are read, 64 hex each, none that of an empty file" same "$RC:$(grep -c -E ' [0-9a-f]{64}$' "$W/hash-tag"):$(grep -c -F "$(sha_of "$W/ctl/empty")" "$W/hash-tag")" "0:$(wc -l <"$W/hash-tag"):0" || return 1
  SHOW="cd <work>/crate/$CN-$VER && sha256sum README.md and each file of find src -type f"
  run "$W/hash-pkg" pkg_hashes "$PK"
  must "the package's hashes are read, 64 hex each" same "$RC:$(grep -c -E ' [0-9a-f]{64}$' "$W/hash-pkg")" "0:$(wc -l <"$W/hash-pkg")" || return 1
  local n c r p x y
  n=$(wc -l <"$W/hash-tag")
  must "the tag's list is README.md and more than one file under src" test "$n" -gt 2 || return 1
  c=$(compare_hashes "$W/hash-pkg" "$W/hash-tag" "$W/hash-compare")
  note "the tag's files: $n (README.md and $((n - 1)) under src); the package's: $(wc -l <"$W/hash-pkg"); equal, differing, only in the package, only in the tag: $c"
  if ! same "$c" "$n 0 0 0"; then
    bad "README.md and every file under src equal the tag's by sha256, in both directions"
    while read -r r p x y; do if not same "$r" equal; then finding "by sha256, $r: $p (package $x, tag $y)"; fi; done <"$W/hash-compare"
    return 1
  fi
  ok "README.md and every file under src equal the tag's by sha256, in both directions"
  note "README.md: package $(awk '$1 == "README.md" { print $2 }' "$W/hash-pkg"); $README_TAG in the tag's tree $(awk '$1 == "README.md" { print $2 }' "$W/hash-tag")"
  run "$W/ctl/cp-readme" cp -r "$PK" "$W/ctl/pk-readme"
  must "the copy for the README control exits 0" same "$RC" 0 || return 1
  printf 'x' >>"$W/ctl/pk-readme/README.md"
  pkg_hashes "$W/ctl/pk-readme" >"$W/ctl/hash-readme"
  c=$(compare_hashes "$W/ctl/hash-readme" "$W/hash-tag" "$W/ctl/hash-readme-compare")
  note "a copy with one byte appended to README.md reads: $c; $(grep '^differs ' "$W/ctl/hash-readme-compare" | cut -d' ' -f1,2)"
  control "the same comparison finds README.md differing, and it alone" same "$c|$(grep '^differs ' "$W/ctl/hash-readme-compare" | cut -d' ' -f2)" "$((n - 1)) 1 0 0|README.md" || return 1
  grep -v '^src/lib[.]rs ' "$W/hash-pkg" >"$W/ctl/hash-short"
  c=$(compare_hashes "$W/ctl/hash-short" "$W/hash-tag" "$W/ctl/hash-short-compare")
  control "a package list without src/lib.rs reads one file only in the tag" same "$c" "$((n - 1)) 0 0 1" || return 1
  { cat "$W/hash-pkg"; echo "src/planted.rs $CRATE_SHA"; } >"$W/ctl/hash-more"
  c=$(compare_hashes "$W/ctl/hash-more" "$W/hash-tag" "$W/ctl/hash-more-compare")
  control "a package list with one planted file reads one file only in the package" same "$c" "$n 0 1 0" || return 1
}
# Sections 7 and 8 both run; either's difference is the one STOP.
sec_files() {
  local rc=0
  sec_compare || rc=1
  sec_hashes || rc=1
  return "$rc"
}

# The modes (TX4). mode_reader <crate file> <prefix>: "<path> <perm>" for
# each regular file under <prefix>, the perm as three octal digits read from
# the tar header; "OTHER <name>" for any other entry.
mode_reader() {
  python3 -I -B - "$1" "$2" <<'PYEOF'
import sys, tarfile
path, pre = sys.argv[1], sys.argv[2]
rows = []
with tarfile.open(path, "r:gz") as t:
    for m in t.getmembers():
        if m.isfile() and m.name.startswith(pre):
            rows.append("%s %03o" % (m.name[len(pre):], m.mode & 0o777))
        else:
            rows.append("OTHER %s" % m.name)
for r in sorted(rows):
    print(r)
PYEOF
}
# tag_modes: "<path> <perm>" for each file of the tag's crate directory and,
# for emend, the README.md it packages; the perm the last three digits of
# git's mode.
tag_modes() {
  local extra=""
  is_emend && extra=README.md
  # shellcheck disable=SC2086
  git ls-tree -r "$TAG_WANT" -- "$CDIR" $extra | awk -F '\t' '{ split($1, a, " "); print $2, substr(a[1], length(a[1]) - 2) }' | sort
}
# compare_modes <package modes> <tag modes> <out>: one line per packaged file,
# "<result> <file> <packaged perm> <tag's perm>", result same, differs, cargo
# or absent; prints "same differs cargo absent".
compare_modes() {
  local pm=$1 tm=$2 out=$3 f m t x sm=0 df=0 cg=0 ab=0
  : >"$out"
  while read -r f m; do
    t=$(tag_path "$f")
    if same "$t" cargo; then echo "cargo $f $m -" >>"$out"; cg=$((cg + 1))
    else
      x=$(awk -v p="$t" '$1 == p { print $2 }' "$tm")
      if [ -z "$x" ]; then echo "absent $f $m -" >>"$out"; ab=$((ab + 1))
      elif same "$m" "$x"; then echo "same $f $m $x" >>"$out"; sm=$((sm + 1))
      else echo "differs $f $m $x" >>"$out"; df=$((df + 1)); fi
    fi
  done <"$pm"
  echo "$sm $df $cg $ab"
}
# compare_prev <package modes> <earlier modes> <out>: the same path in the two
# packages; result same, differs or new; prints "same differs new gone",
# gone the earlier package's files not in this one.
compare_prev() {
  local pm=$1 em=$2 out=$3 f m x sm=0 df=0 nw=0 gn
  : >"$out"
  while read -r f m; do
    x=$(awk -v p="$f" '$1 == p { print $2 }' "$em")
    if [ -z "$x" ]; then echo "new $f $m -" >>"$out"; nw=$((nw + 1))
    elif same "$m" "$x"; then echo "same $f $m $x" >>"$out"; sm=$((sm + 1))
    else echo "differs $f $m $x" >>"$out"; df=$((df + 1)); fi
  done <"$pm"
  gn=$(awk 'NR == FNR { seen[$1] = 1; next } !($1 in seen)' "$pm" "$em" | wc -l)
  echo "$sm $df $nw $gn"
}
perm_counts() { awk '{ n[$2]++ } END { for (k in n) print k ":" n[k] }' "$1" | sort | tr '\n' ' ' | sed 's/ $//'; }
words_of() { awk -v c="$1" -v v="$2" '$c == v { print $1 }' "$3" | tr '\n' ' ' | sed 's/ $//'; }
# one_flipped <same> <differs> <c> <d> <result of src/lib.rs>: the counts
# expected once src/lib.rs's mode is flipped.
one_flipped() { if same "$5" same; then echo "$(($1 - 1)) $(($2 + 1)) $3 $4"; else echo "$(($1 + 1)) $(($2 - 1)) $3 $4"; fi; }
sec_modes() {
  note "## 9. the packaged files' modes, against the tag's tree and $PREV's published crate file (TX4); a difference is a NOTE"
  SHOW="python3 -I -B - <work>/in/$CRATE $CN-$VER/  (mode_reader: each file's mode from its tar header)"
  run "$W/modes-pkg" mode_reader "$W/in/$CRATE" "$CN-$VER/"
  must "the mode reader exits 0 and reads every packaged file, no other entry" same "$RC:$(wc -l <"$W/modes-pkg"):$(grep -c '^OTHER ' "$W/modes-pkg")" "0:$N_FILES:0" || return 1
  must "the mode reader's names are the package's files" same "$(cut -d' ' -f1 "$W/modes-pkg")" "$(cat "$W/files")" || return 1
  note "the package's modes, by count: $(perm_counts "$W/modes-pkg")"
  local extra_n=0
  is_emend && extra_n=1
  SHOW="git ls-tree -r $TAG_WANT -- $CDIR$(is_emend && echo ' README.md') | awk (path, last three digits of the mode) | sort"
  run "$W/modes-tag" tag_modes
  must "the tag's modes are read, one per file of $CDIR$(is_emend && echo ' and README.md')" same "$RC:$(wc -l <"$W/modes-tag")" "0:$(($(wc -l <"$W/tag-files") + extra_n))" || return 1
  note "the tag's modes, by count: $(perm_counts "$W/modes-tag")"
  local mc sm df cg ab
  mc=$(compare_modes "$W/modes-pkg" "$W/modes-tag" "$W/modes-vs-tag")
  read -r sm df cg ab <<<"$mc"
  SHOW="cat <work>/modes-vs-tag  (result, packaged file, packaged mode, the tag's mode)"
  run "$W/modes-vs-tag.show" cat "$W/modes-vs-tag"
  note "modes against the tag's tree (same differs cargo absent): $mc"
  must "every packaged file but cargo's three has a mode in the tag's tree" same "$((sm + df)):$cg:$ab" "$((N_FILES - 3)):3:0" || return 1
  note "cargo's three files' modes: $(awk '$1 == "cargo" { print $2 "=" $3 }' "$W/modes-vs-tag" | tr '\n' ' ' | sed 's/ $//')"
  mode_note "packaged files whose mode differs from the tag's tree: $df"
  MD_TAG=$df
  local r f m x
  while read -r r f m x; do if same "$r" differs; then mode_note "mode of $f: packaged $m, the tag's $x"; fi; done <"$W/modes-vs-tag"
  local psm=0 pdf=0 pnw=0 pgn=0 pc
  SHOW="python3 -I -B - <work>/in/$PREV_CRATE $CN-$PREV/  (mode_reader)"
  run "$W/modes-prev" mode_reader "$W/in/$PREV_CRATE" "$CN-$PREV/"
  must "the mode reader exits 0 on $PREV's crate file and reads no other entry" same "$RC:$(grep -c '^OTHER ' "$W/modes-prev")" "0:0" || return 1
  note "$PREV's modes, by count: $(perm_counts "$W/modes-prev"); its files at 644: $(words_of 2 644 "$W/modes-prev")"
  must "$PREV's crate file reads as specs/0066 P5 found it ($PREV_MODES_WANT), cargo's three at 644" same "$(perm_counts "$W/modes-prev")|$(words_of 2 644 "$W/modes-prev")" "$PREV_MODES_WANT|$CARGO_NAMES_WANT" || return 1
  pc=$(compare_prev "$W/modes-pkg" "$W/modes-prev" "$W/modes-vs-prev")
  read -r psm pdf pnw pgn <<<"$pc"
  SHOW="cat <work>/modes-vs-prev  (result, file, mode in $VER, mode in $PREV)"
  run "$W/modes-vs-prev.show" cat "$W/modes-vs-prev"
  note "modes against $PREV's (same differs new-in-$VER gone-since-$PREV): $pc"
  must "the comparison with $PREV covered every packaged file" same "$((psm + pdf + pnw))" "$N_FILES" || return 1
  mode_note "packaged files whose mode differs from $PREV's published crate file: $pdf"
  MD_PREV=$pdf
  while read -r r f m x; do if same "$r" differs; then mode_note "mode of $f: $VER $m, $PREV $x"; fi; done <"$W/modes-vs-prev"
  note "files new in $VER: $(or_none "$(awk '$1 == "new" { print $2 }' "$W/modes-vs-prev" | tr '\n' ' ' | sed 's/ $//')")"
  note "files of $PREV not in $VER: $(or_none "$(awk 'NR == FNR { seen[$1] = 1; next } !($1 in seen) { print $1 }' "$W/modes-pkg" "$W/modes-prev" | tr '\n' ' ' | sed 's/ $//')")"
  # Controls: the reader reads modes from the headers of a planted tar; a
  # planted mode difference counts exactly 1 against the tag (and PREV).
  cat >"$W/ctl/mktar.py" <<'PYEOF'
import io, sys, tarfile
with tarfile.open(sys.argv[1], "w:gz") as t:
    for name, mode in (("emend-ctl/a.rs", 0o755), ("emend-ctl/b.rs", 0o644), ("emend-ctl/d", None)):
        i = tarfile.TarInfo(name)
        if mode is None:
            i.type = tarfile.DIRTYPE
            i.mode = 0o755
            t.addfile(i)
        else:
            i.mode = mode
            i.size = 2
            t.addfile(i, io.BytesIO(b"x\n"))
PYEOF
  SHOW="python3 -I -B <work>/ctl/mktar.py <work>/ctl/modes.tar.gz"
  run "$W/ctl/mktar.out" python3 -I -B "$W/ctl/mktar.py" "$W/ctl/modes.tar.gz"
  must "the planted tar is written with no output" same "$RC:$(wc -c <"$W/ctl/mktar.out")" "0:0" || return 1
  SHOW="python3 -I -B - <work>/ctl/modes.tar.gz emend-ctl/  (mode_reader)"
  run "$W/ctl/modes-planted" mode_reader "$W/ctl/modes.tar.gz" "emend-ctl/"
  note "the planted tar reads: $(oneline "$W/ctl/modes-planted")"
  control "the mode reader reads a planted tar's headers: a.rs 755, b.rs 644, its directory as OTHER" same "$RC:$(oneline "$W/ctl/modes-planted")" "0:OTHER emend-ctl/d a.rs 755 b.rs 644" || return 1
  local alt cc
  if same "$(awk '$1 == "src/lib.rs" { print $2 }' "$W/modes-pkg")" 755; then alt=644; else alt=755; fi
  awk -v a="$alt" '$1 == "src/lib.rs" { $2 = a } { print }' "$W/modes-pkg" >"$W/ctl/modes-one"
  cc=$(compare_modes "$W/ctl/modes-one" "$W/modes-tag" "$W/ctl/modes-one-vs-tag")
  note "the planted mode list (src/lib.rs at $alt) against the tag reads (same differs cargo absent): $cc"
  control "one planted mode difference moves exactly one file between same and differs against the tag" same "$cc" "$(one_flipped "$sm" "$df" "$cg" "$ab" "$(awk '$2 == "src/lib.rs" { print $1 }' "$W/modes-vs-tag")")" || return 1
  cc=$(compare_prev "$W/ctl/modes-one" "$W/modes-prev" "$W/ctl/modes-one-vs-prev")
  note "the same planted list against $PREV reads (same differs new gone): $cc"
  control "one planted mode difference moves exactly one file between same and differs against $PREV" same "$cc" "$(one_flipped "$psm" "$pdf" "$pnw" "$pgn" "$(awk '$2 == "src/lib.rs" { print $1 }' "$W/modes-vs-prev")")" || return 1
  cc=$(compare_modes "$W/ctl/empty" "$W/modes-tag" "$W/ctl/modes-empty-vs-tag")
  note "an empty mode list against the tag reads (same differs cargo absent): $cc"
  control "the coverage check refuses an empty mode list" not same "$((${cc%% *} + $(echo "$cc" | cut -d' ' -f2)))" "$((N_FILES - 3))" || return 1
}

sec_cargo_files() {
  note "## 10. the files cargo writes, and Cargo.toml.orig, read in full; the packaged manifest"
  local f
  for f in .cargo_vcs_info.json Cargo.toml Cargo.toml.orig Cargo.lock; do
    SHOW="cat <work>/crate/$CN-$VER/$f"
    run "$W/show-$f" cat "$PK/$f"
  done
  cat >"$W/vcs.py" <<'PYEOF'
import json, sys
v = json.load(open(sys.argv[1], encoding="utf-8"))
g = v.get("git", {})
print("VCS %s %s %s" % (g.get("sha1"), v.get("path_in_vcs"), json.dumps(g.get("dirty", False))))
PYEOF
  run "$W/vcs.out" python3 -I -B "$W/vcs.py" "$PK/.cargo_vcs_info.json"
  note "(cargo writes \"dirty\" only when the checkout was dirty; absent reads false)"
  if ! same "$RC:$(cat "$W/vcs.out")" "0:VCS $TAG_WANT $CDIR false"; then
    bad ".cargo_vcs_info.json names the tag's commit, $CDIR, not dirty"
    finding ".cargo_vcs_info.json reads \"$(cat "$W/vcs.out")\""
    return 1
  fi
  ok ".cargo_vcs_info.json names the tag's commit, $CDIR, not dirty"
  local last=0
  if same "${TAG_WANT:39}" 0; then last=1; fi
  printf '{"git":{"sha1":"%s"},"path_in_vcs":"%s"}\n' "${TAG_WANT:0:39}$last" "$CDIR" >"$W/ctl/vcs-other.json"
  SHOW="python3 -I -B <work>/vcs.py <work>/ctl/vcs-other.json"
  run "$W/ctl/vcs-other.out" python3 -I -B "$W/vcs.py" "$W/ctl/vcs-other.json"
  control "the same comparison refuses a planted file naming another commit, and its reader exits 0" same "$RC:$(not same "$(cat "$W/ctl/vcs-other.out")" "VCS $TAG_WANT $CDIR false" && echo refused)" "0:refused" || return 1
  printf '{"git":{"sha1":"%s","dirty":true},"path_in_vcs":"%s"}\n' "$TAG_WANT" "$CDIR" >"$W/ctl/vcs-dirty.json"
  SHOW="python3 -I -B <work>/vcs.py <work>/ctl/vcs-dirty.json"
  run "$W/ctl/vcs-dirty.out" python3 -I -B "$W/vcs.py" "$W/ctl/vcs-dirty.json"
  control "the same reader reads a planted dirty file as dirty true" same "$RC:$(cat "$W/ctl/vcs-dirty.out")" "0:VCS $TAG_WANT $CDIR true" || return 1
  cat >"$W/manifest.py" <<'PYEOF'
import sys, tomllib
m = tomllib.load(open(sys.argv[1], "rb"))
p = m.get("package", {})
print("name %s" % p.get("name"))
print("version %s" % p.get("version"))
print("rust_version %s" % p.get("rust-version"))
print("keywords %s" % " ".join(sorted(p.get("keywords", []))))
print("categories %s" % " ".join(sorted(p.get("categories", []))))
PYEOF
  SHOW="python3 -I -B <work>/manifest.py <work>/crate/$CN-$VER/Cargo.toml"
  run "$W/norm.out" python3 -I -B "$W/manifest.py" "$PK/Cargo.toml"
  must "the reader exits 0 on the packaged manifest" same "$RC" 0 || return 1
  SHOW="python3 -I -B <work>/manifest.py <work>/tag/$CDIR/Cargo.toml"
  run "$W/orig.out" python3 -I -B "$W/manifest.py" "$W/tag/$CDIR/Cargo.toml"
  must "the reader exits 0 on the tag's manifest" same "$RC" 0 || return 1
  kwcat() { grep -E '^(keywords|categories) ' "$1"; }
  kwcat_ok() { grep -q -E '^keywords [a-z]' "$1" && grep -q -E '^categories [a-z]' "$1" && same "$(kwcat "$1")" "$(kwcat "$W/orig.out")"; }
  if ! kwcat_ok "$W/norm.out"; then
    bad "the packaged manifest's keywords and categories equal the tag's, neither empty"
    finding "the packaged manifest's keywords and categories differ from the tag's"
    return 1
  fi
  ok "the packaged manifest's keywords and categories equal the tag's, neither empty"
  sed 's/^keywords .*/keywords xlsx/' "$W/norm.out" >"$W/ctl/norm-kw"
  control "the same check refuses a copy with one keyword" not kwcat_ok "$W/ctl/norm-kw" || return 1
  control "the same check refuses an empty reading" not kwcat_ok "$W/ctl/empty" || return 1
  head_ok() { same "$(grep -E '^(name|version|rust_version) ' "$1")" "$(printf 'name %s\nversion %s\nrust_version %s' "$CN" "$VER" "$RV_WANT")"; }
  if ! head_ok "$W/norm.out"; then
    bad "the packaged manifest reads name $CN, version $VER, rust-version $RV_WANT"
    finding "the packaged manifest reads $(grep -E '^(name|version|rust_version) ' "$W/norm.out" | tr '\n' ' ')"
    return 1
  fi
  ok "the packaged manifest reads name $CN, version $VER, rust-version $RV_WANT"
  must "the tag's manifest reads the same" head_ok "$W/orig.out" || return 1
  sed 's/^rust_version .*/rust_version 1.88/' "$W/norm.out" >"$W/ctl/norm-rv"
  control "the same check refuses a copy with rust-version 1.88" not head_ok "$W/ctl/norm-rv" || return 1
  control "the same check refuses an empty reading" not head_ok "$W/ctl/empty" || return 1
  if cmp -s "$PK/Cargo.lock" "$W/tag/Cargo.lock"; then note "the package's Cargo.lock equals the tag's workspace Cargo.lock (information, not a check)"; else note "the package's Cargo.lock differs from the tag's workspace Cargo.lock; cargo writes the package's own (information, not a check)"; fi
}

sec_page() {
  note "## 11. the registry's page (TX3)"
  cat >"$W/api.py" <<'PYEOF'
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
c = d.get("crate", {})
print("name %s" % c.get("name"))
print("keywords %s" % " ".join(sorted(c.get("keywords") or [])))
print("categories %s" % " ".join(sorted(c.get("categories") or [])))
print("VERSIONS %s" % " ".join(sorted(v.get("num") for v in d.get("versions", []))))
for n in sys.argv[2:]:
    vs = [v for v in d.get("versions", []) if v.get("num") == n]
    if len(vs) == 1:
        print("VER %s 1 %s %s" % (n, json.dumps(vs[0].get("yanked")), vs[0].get("checksum")))
    else:
        print("VER %s %d none none" % (n, len(vs)))
PYEOF
  SHOW="python3 -I -B <work>/api.py <work>/in/$API_NAME $VERSIONS_WANT"
  run "$W/api.out" python3 -I -B "$W/api.py" "$W/in/$API_NAME" $VERSIONS_WANT
  must "the page reader exits 0" same "$RC" 0 || return 1
  page_want() {
    printf 'name %s\n%s\nVERSIONS %s' "$CN" "$(kwcat "$W/orig.out")" "$VERSIONS_WANT"
    local v
    for v in $EARLIER; do printf '\nVER %s 1 false %s' "$v" "$(ck_of "$v")"; done
    printf '\nVER %s 1 false %s' "$VER" "$CRATE_SHA"
  }
  page_ok() { same "$(grep -E '^(name|keywords|categories|VERSIONS|VER) ' "$1")" "$(page_want)"; }
  if ! page_ok "$W/api.out"; then
    bad "the page names $CN, the tag's keywords and categories, and exactly the versions $VERSIONS_WANT, each once, yanked false, with the index's checksums"
    finding "the registry's page does not read back as expected"
    return 1
  fi
  ok "the page names $CN, the tag's keywords and categories, and exactly the versions $VERSIONS_WANT, each once, yanked false, with the index's checksums"
  sed "s/^VER $VER 1 false /VER $VER 1 true /" "$W/api.out" >"$W/ctl/api-yanked"
  control "the same check refuses a page with $VER yanked" not page_ok "$W/ctl/api-yanked" || return 1
  sed "s/^VERSIONS .*/& 9.9.9/" "$W/api.out" >"$W/ctl/api-extra"
  control "the same check refuses a page with one more version" not page_ok "$W/ctl/api-extra" || return 1
  control "the same check refuses an empty reading" not page_ok "$W/ctl/empty" || return 1
}

guard_controls() {
  note "## the tool guard"
  local out
  out=$(tools_missing git emend-no-such-tool-m12p4p5); local rc=$?
  control "the tool guard refuses a tool name that does not exist, and names it" same "$rc:$out" "1:emend-no-such-tool-m12p4p5"
  out=$(tools_missing); rc=$?
  control "the tool guard refuses an empty tool list, and says so" same "$rc:$out" "1:(no tool named)"
  # shellcheck disable=SC2086
  out=$(tools_missing $TOOLS); rc=$?
  control "the tool list is not empty and the guard passes it" same "$rc:$out:$(echo $TOOLS | wc -w)" "0::22"
}

main() {
  local s
  for s in header sec_env sec_git sec_recorded sec_inputs sec_index sec_entries sec_files sec_modes sec_cargo_files sec_page; do
    if ! "$s"; then
      note "STOP: $s found a difference or a check not as expected; no later section runs; the tool guard's controls and the end-of-run tree check still run"
      STOPS=$((STOPS + 1))
      break
    fi
  done
  guard_controls
  note "## the working tree at the end"
  run "$W/status-end" git status --porcelain
  if same "$RC:$(wc -c <"$W/status-end")" "0:0"; then ok "the working tree is clean at the end"; else bad "the working tree is clean at the end"; fi
  note "## summary"
  note "crate: $CN"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "STOP lines: $STOPS"
  note "NOTE lines (information, not findings): $NOTES; count lines and one line per mode difference: against the tag's tree $MD_TAG, against $PREV's $MD_PREV"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if same "$FAILS:$FINDINGS:$STOPS" "0:0:0"; then note "verify log checks all as expected: yes"; else note "verify log checks all as expected: no"; fi
  same "$FAILS:$FINDINGS:$STOPS" "0:0:0"
}
# ==== body ends

scrub() {
  if [ -n "$SRC" ]; then
    sed -u -e "s#$W#<work>#g" -e "s#$SRC#<source>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"
  else
    sed -u -e "s#$W#<work>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"
  fi
}
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/verify.log"
exit "${PIPESTATUS[0]}"
