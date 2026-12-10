#!/usr/bin/env bash
# Milestone 10 part 4 P1 (specs/0057-autofit.md, "The width table",
# "Phases" P1, ruling A, decision 5 and ruling B, decision 6 and ruling C;
# specs/0001 "Rules for every phase"; specs/0054 ruling F; specs/0055 ruling
# M). Modelled on part 3 P3's driver (the commits, the gate, the tests, the
# scans), without LibreOffice and without the size figures (P2's).
#
# Usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p4-p1-verify.sh gate <head commit> <corpus>
#
# Writes RUN_DIR/gate.log and RUN_DIR/survey.tsv (RUN_DIR must not exist):
# the environment line; the commits (the code commit, HEAD; its parent the
# doc commit of ruling C; its parent the doc commit ffa815a; its parent
# part 3's record commit 65fe9fd) and what each holds; the dependency trees
# (ttf-parser under tools/width-table alone, nothing under it, emend's tree
# without it, the lock's checksum equal to the fetched crate's sha256); the
# font packages and faces, each by sha256, the licence text each package
# carries for its fonts and each face's own name-table licence; the
# characters each face has no glyph for; the width table regenerated from the
# recorded faces and compared byte for byte with the committed one, with a
# control that fails on a changed table; the gate; the autofit tests on both
# targets and the two tools' tests; clippy and doc in three feature sets;
# scripts/msrv.sh; the survey over a fictional workbook against expected
# counts and over the corpus, with the key grammar check and controls that
# fail when a survey rule is broken; the text scans, the email scan of this
# script's own text, the privacy range scan and the null-byte scan.
#
# Before it creates its directory the script checks with command -v every
# external tool it calls and refuses to start if one is missing or the list
# is empty. No control passes on an empty or missing input: each compares an
# exact value. No reader's stderr is discarded: each command's stderr goes
# into its output file and the log.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>,
# <run>, <phase>, <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: RUN_DIR=<dir> TARGET_ROOT=<dir> bash m10p4-p1-verify.sh gate <head commit> <corpus>"
MODE=${1:-}
CODE_ARG=${2:-}
CORPUS_ARG=${3:-}
RUN=${RUN_DIR:-}
TR=${TARGET_ROOT:-}
if [ "$#" -ne 3 ] || [ -z "$RUN" ] || [ -z "$TR" ] || [ -z "$CORPUS_ARG" ]; then echo "$USAGE" >&2; exit 2; fi
[ "$MODE" = gate ] || { echo "$USAGE" >&2; exit 2; }
TOOLS="git sha256sum readlink mkdir cat cp cut sed sort tr wc grep tail head awk date cmp basename env bash cargo rustc rustup python3 printf ls uniq dpkg-deb"
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m10p4-p1
readonly FONTS=$PHASE/fonts
readonly GEN=$PHASE/scripts/gen-table.sh
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
case "$TR" in "$PHASE"/*) ;; *) echo "TARGET_ROOT is not under the phase directory" >&2; exit 2 ;; esac
[ -d "$CORPUS_ARG" ] || { echo "the corpus is not a directory" >&2; exit 2; }
[ -f "$GEN" ] || { echo "the table's generator is missing" >&2; exit 2; }
CORPUS=$(readlink -f "$CORPUS_ARG")
readonly CORPUS
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; the gate mode takes a new directory" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
W=$RUN/gate
mkdir -p "$W" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2
export CARGO_TARGET_DIR=$TR

readonly I686=i686-unknown-linux-musl
readonly BASE_SHORT=65fe9fd
readonly DOC1_SHORT=ffa815a
readonly SPEC_SHA=23f1ac4b22b4f4f8f23a0ba2077b453bc085e8bb7d81cbb765e357148c23db6f
readonly WANT_CODE_FILES='Cargo.lock Cargo.toml crates/emend/Cargo.toml crates/emend/src/autofit.rs crates/emend/src/autofit/table.rs crates/emend/src/lib.rs tools/autofit-survey/Cargo.toml tools/autofit-survey/src/main.rs tools/width-table/Cargo.toml tools/width-table/src/main.rs '
readonly WANT_MSRV='0 |0 |0 545|0 1345|0 |0 |0 545|0 1345|'
readonly WANT_AUTOFIT_TESTS='autofit::tests::every_face_has_units_and_no_zero_advance autofit::tests::the_digits_of_every_face_share_one_advance autofit::tests::the_monospace_faces_give_every_character_one_advance '
readonly WANT_TABLE_TOOL_TESTS=6
readonly WANT_SURVEY_TESTS=7
readonly WANT_WORKBOOKS=39
readonly TTF_CRATE_SHA=d2df906b07856748fa3f6e0ad0cbaa047052d4a7dd609e231c4f72cee8c36f31
# The packages, by file name and sha256.
readonly PACKAGES='fonts-crosextra-carlito_20230309-2_all.deb c238087a909a4f1d1c5c1a5e1ed42ab9cb522f09ea2715e8deab6ee2751b9a01|fonts-dejavu-core_2.37-8build1_all.deb f4606b12eb41ddf7932d3a1ebc2019f9bbf90d0824943a2dc0c77a00f43019f2|fonts-liberation_1%3a2.1.5-3build1_all.deb 47f156bc945cfc69cf2f2a0c19b8c82b67a685738d3846673462de6a73266e1b|'
# The faces, by path under <phase>/fonts/unpacked and sha256, in the table's order.
readonly FACES='carlito/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf f6418f708baede9789daef5d458c0f53d2a888af9820e8062934e504fedc6595|carlito/usr/share/fonts/truetype/crosextra/Carlito-Bold.ttf bb5d20f79b82599ec72983597437373a80f2d2085fa91fc144fd74e876a594db|liberation/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf 075e71be4c58beda172ecb574a799308f04c3d054c6a5b7434954d3b0f1b28d8|liberation/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf b72c65e551d653b54217ffad0d1454ce0657e4e8d4a28bcc79e0acd2598f4bf3|liberation/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf 350f4ffd773cae53560c63dca3d89a5070595614fde12f772bf43feb63d81064|liberation/usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf bb033fae52dcbf67a55494a08829aaa788324624d72a195af7f93da3061c928f|liberation/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf d18235f1e874771f4eaec3ddd6ddb4db849d334bdc6930c5c2185d9344834e62|liberation/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf 50464e64aaadea741fb9516748aee296d570439406be11d63df22294e77ba867|dejavu/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf b4c632e3cdf9acc7f28758fb5a323c8524d7fc6660d46904d9b6cbe2809c419c|dejavu/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf e1d733afbbfce842a1b43dced0c9885a76a4e67290dc7e690c4e9b76ebfc7d23|'
# The characters each face has no glyph for, in the table's order (ruling C).
readonly WANT_UNMAPPED='U+00AD|U+00AD|-|-|-|-|-|-|-|-|'
# The font names the survey prints (its FONT_NAMES, ruling A 5), and the
# classes it prints beside them.
readonly FONT_LIST='Calibri|Carlito|Arial|Helvetica|Liberation Sans|Times New Roman|Liberation Serif|Courier New|Liberation Mono|Verdana|Tahoma|Aptos|Aptos Narrow|Calibri Light|Cambria|Segoe UI|Arial Narrow|Georgia|Trebuchet MS|Century Gothic|MS Sans Serif|DejaVu Sans|Noto Sans|Open Sans|Roboto|Helvetica Neue|other|none|no_style'
# The email pattern of scripts/privacy.sh.
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
# bash's warning when a command substitution drops a NUL byte, assembled
# from two parts so that this script's own text, which the log prints, does
# not hold it whole (specs/0054 ruling F 1).
NULWARN="ignored null"
NULWARN="$NULWARN byte"
readonly NULWARN
FAILS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
same() { [ "$1" = "$2" ]; }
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
# names <file>: the file's lines sorted, each followed by one space; a
# missing file prints "missing".
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'
msrv_summary() {
  grep -E '^msrv: cargo \+' "$1" | sed -E 's/.*: exit ([0-9]+)(, tests run ([0-9]+))?$/\1 \3/' | tr '\n' '|'
}
executed_tests() {
  { grep -E '^test result: ' "$1" || true; } |
    awk '{ for (i = 1; i < NF; i++) if ($(i + 1) ~ /^(passed|failed);$/) n += $i } END { print n + 0 }'
}
autofit_ok() { { grep -E '^test autofit::tests::[a-z_]+ \.\.\. ok$' "$1" || true; } | sed -E 's/^test ([a-z_:]+) .*/\1/' | sort | tr '\n' ' '; }

header() {
  note "M10 part 4 P1 $MODE log (specs/0057-autofit.md)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for TARGET_ROOT, under <phase>; every cargo command here builds into it (CARGO_TARGET_DIR)"
  note "root: <run> stands for RUN_DIR, under <phase>"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p4-p1, the phase's directory; the font packages are under <phase>/fonts/pkg, unpacked under <phase>/fonts/unpacked"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <corpus> stands for the private corpus directory given as the third argument; of it the log prints workbook ids and counts alone"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: RUN_DIR=<run> TARGET_ROOT=<target-root> bash <phase>/scripts/m10p4-p1-verify.sh $MODE $CODE_ARG <corpus>"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this script calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
  note "the table's generator <phase>/scripts/gen-table.sh, sha256 $(sha256sum <"$GEN" | cut -d' ' -f1), as run:"
  sed 's/^/#     /' "$GEN"
}

env_check() {
  note "## the environment line (specs/0001 \"Rules for every phase\")"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  run "$W/rustup" rustup --version
  run "$W/pinv" rustc +1.98.1 --version
  run "$W/msrvv" rustc +1.89 --version
}

# gn_ok <commit> <path>: the commit's message, its line breaks folded,
# holds "<path> sha256 <the sha256 of the path's blob at the commit>".
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}

# commits: sets CODE (HEAD, the code commit), DOC2 (ruling C's doc commit),
# DOC1 (ffa815a), BASE (65fe9fd).
commits() {
  note "## the commits"
  CODE=$(git rev-parse --verify "$CODE_ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  DOC2=$(git rev-parse --verify "$CODE^1")
  DOC1=$(git rev-parse --verify "$DOC2^1")
  BASE=$(git rev-parse --verify "$DOC1^1")
  run "$W/log" git log -4 --format='%H %P %s' "$CODE"
  check "the code commit's subject" same "$(git log -1 --format=%s "$CODE")" "M10 part 4 P1: the width table, its tool and the corpus survey"
  check "its parent is ruling C's doc commit" same "$(git log -1 --format=%s "$DOC2")" "M10 part 4 P1: commit planning docs (0057 ruling A, decision 5 and ruling B, decision 6 and ruling C)"
  check "whose parent is P1's first doc commit ffa815a" same "$(git rev-parse --short=7 "$DOC1")" "$DOC1_SHORT"
  check "whose parent is part 3's record commit 65fe9fd" same "$(git rev-parse --short=7 "$BASE")" "$BASE_SHORT"
  check "each of the three has one parent" same "$(for c in "$CODE" "$DOC2" "$DOC1"; do git log -1 --format=%P "$c" | wc -w; done | tr '\n' ' ')" "1 1 1 "
  check "the code commit is HEAD" same "$CODE" "$(git rev-parse HEAD)"
  run "$W/status" git status --porcelain
  check "the work tree is clean at the start (no status line)" same "$(wc -c <"$W/status" | tr -d ' ')" 0

  note "## ruling C's doc commit: specs/0057 alone, named in the message with its sha256 (rule GN)"
  run "$W/doc-names" git diff --name-only "$DOC1" "$DOC2"
  check "the doc commit names specs/0057-autofit.md alone" same "$(names "$W/doc-names")" "specs/0057-autofit.md "
  run "$W/doc-msg" git log -1 --format=%B "$DOC2"
  check "the message names specs/0057-autofit.md with its blob's sha256" gn_ok "$DOC2" specs/0057-autofit.md
  check "the blob's sha256 is the brief's" same "$(git show "$DOC2:specs/0057-autofit.md" | sha256sum | cut -d' ' -f1)" "$SPEC_SHA"
  accept "the same check refuses a path the message does not name" not gn_ok "$DOC2" README.md

  note "## the code commit: its ten files"
  run "$W/code-stat" git diff --stat "$DOC2" "$CODE"
  run "$W/code-names" git diff --name-only "$DOC2" "$CODE"
  check "the code commit names the ten files alone" same "$(names "$W/code-names")" "$WANT_CODE_FILES"
  run "$W/code-msg" git log -1 --format=%B "$CODE"
  printf 'a\nb\n' >"$RUN/ctl-names"
  accept "the same reading of a planted two-line list gives exactly 'a b '" same "$(names "$RUN/ctl-names")" "a b "
  accept "the same reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing
}

deps() {
  note "## the dependency trees and the lock (ruling A 2)"
  SHOW="git diff $BASE_SHORT <code commit> -- Cargo.lock"
  run "$W/lock-diff" git diff "$BASE" "$CODE" -- Cargo.lock
  grep -E '^\+name = ' "$W/lock-diff" | sed -E 's/^\+name = "(.*)"$/\1/' >"$W/lock-added"
  check "the lock adds exactly autofit-survey, ttf-parser and width-table" same "$(names "$W/lock-added")" "autofit-survey ttf-parser width-table "
  check "the lock removes no line" same "$(grep -c -E '^-[^-]' "$W/lock-diff")" 0
  check "the lock's ttf-parser checksum is the fetched crate's sha256" grep -q -F -x "+checksum = \"$TTF_CRATE_SHA\"" "$W/lock-diff"
  SHOW="sha256sum <home>/.cargo/registry/cache/<index>/ttf-parser-0.25.1.crate"
  run "$W/crate-sha" bash -c 'sha256sum "$HOME"/.cargo/registry/cache/*/ttf-parser-0.25.1.crate | cut -d" " -f1'
  check "the cached crate's sha256 is the recorded one" same "$(cat "$W/crate-sha")" "$TTF_CRATE_SHA"
  run "$W/tree-wt" cargo tree --offline -p width-table -e normal,build --target all --prefix depth
  check "width-table's tree is itself, emend and ttf-parser, with nothing under ttf-parser" same "$(grep -v '^[2-9]' "$W/tree-wt" | sed -E 's/ \(.*\)$//' | tr '\n' '|')" "0width-table v0.1.0|1emend v0.1.2|1ttf-parser v0.25.1|"
  run "$W/tree-inv" cargo tree --offline -i ttf-parser --workspace --target all -e normal,build --prefix none
  check "ttf-parser is under width-table alone" same "$(sed -E 's/ \(.*\)$//' "$W/tree-inv" | sort -u | tr '\n' '|')" "ttf-parser v0.25.1|width-table v0.1.0|"
  run "$W/tree-emend" cargo tree --offline -p emend --all-features -e normal,build --target all --prefix none
  check "emend's tree with every feature holds no ttf-parser" not grep -q -F ttf-parser "$W/tree-emend"
  accept "the same grep finds ttf-parser in width-table's tree" grep -q -F ttf-parser "$W/tree-wt"
  SHOW="cargo metadata --offline --format-version 1 > <run>/gate/meta.json"
  run "$W/meta-err" bash -c 'cargo metadata --offline --format-version 1 >"$1"' _ "$W/meta.json"
  local py='import json, sys
m = json.load(open(sys.argv[1], encoding="utf-8"))
for p in m["packages"]:
    if p["name"] == "ttf-parser":
        print(p["license"], p["version"], len([d for d in p["dependencies"] if d["kind"] is None and not d["optional"]]))'
  SHOW="python3 -I -B -c '<the licence of ttf-parser, its version and its required normal dependencies>' <run>/gate/meta.json"
  run "$W/ttf-meta" python3 -I -B -c "$py" "$W/meta.json"
  check "ttf-parser: MIT OR Apache-2.0, 0.25.1, no required dependency" same "$(cat "$W/ttf-meta")" "MIT OR Apache-2.0 0.25.1 0"
  SHOW="git show <code commit>:crates/emend/Cargo.toml | grep -n -E '^autofit = '"
  run "$W/feature" bash -c 'git show "$1:crates/emend/Cargo.toml" | grep -n -E "^autofit = "' _ "$CODE"
  check "the feature autofit turns on dates and nothing else" same "$(sed -E 's/^[0-9]+://' "$W/feature")" 'autofit = ["dates"]'
}

fonts() {
  note "## the font packages and faces (ruling C; the deliberate, recorded step of CLAUDE.md)"
  local entry name sha got
  local IFS_OLD=$IFS
  run "$W/pkg-ls" ls -l "$FONTS/pkg"
  IFS='|'
  for entry in $PACKAGES; do
    IFS=$IFS_OLD
    name=${entry%% *}; sha=${entry#* }
    got=$(sha256sum <"$FONTS/pkg/$name" | cut -d' ' -f1)
    note "package $name sha256 $got"
    check "package $name has the recorded sha256" same "$got" "$sha"
    run "$W/pkg-info" dpkg-deb -f "$FONTS/pkg/$name" Package Version Architecture
    IFS='|'
  done
  IFS=$IFS_OLD
  run "$RUN/ctl-sha" bash -c 'printf x | sha256sum | cut -d" " -f1'
  accept "the same sha256 reading of a planted byte gives its known hash" same "$(cat "$RUN/ctl-sha")" 2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881
  local i=0 unmapped="" mono
  IFS='|'
  for entry in $FACES; do
    IFS=$IFS_OLD
    name=${entry%% *}; sha=${entry#* }
    i=$((i + 1))
    got=$(sha256sum <"$FONTS/unpacked/$name" | cut -d' ' -f1)
    note "face $i: <phase>/fonts/unpacked/$name sha256 $got"
    check "face $i has the recorded sha256" same "$got" "$sha"
    SHOW="<target-root>/release/width-table info <phase>/fonts/unpacked/$name"
    run "$W/info-$i" "$TR/release/width-table" info "$FONTS/unpacked/$name"
    unmapped+="$(grep -E '^table_characters_unmapped' "$W/info-$i" | cut -f2)|"
    IFS='|'
  done
  IFS=$IFS_OLD
  note "characters with no glyph, face by face: $unmapped"
  check "only Carlito's two faces lack a table character, and that character is U+00AD (ruling C)" same "$unmapped" "$WANT_UNMAPPED"
  note "## the licence text each package carries for its font files (the Files: * stanza of its copyright file)"
  for name in carlito/usr/share/doc/fonts-crosextra-carlito/copyright liberation/usr/share/doc/fonts-liberation/copyright dejavu/usr/share/doc/fonts-dejavu-core/copyright; do
    SHOW="awk '/^Files: \\*/{f=1;print;next} /^Files:/{f=0} f' <phase>/fonts/unpacked/$name"
    run "$W/licence" awk '/^Files: \*/{f=1;print;next} /^Files:/{f=0} f' "$FONTS/unpacked/$name"
    check "the stanza of $name is not empty" test -s "$W/licence"
  done
  mono=$(awk '/LIBERATION_MONO_(REGULAR|BOLD): Face/{f=1} /^};/{f=0} f && /\/\/ U\+/{print $1}' "$REPO/crates/emend/src/autofit/table.rs" | sort | uniq -c | sed -E 's/^ +//' | tr '\n' '|')
  note "Liberation Mono's advances, counted: $mono"
  check "the two monospace faces give every table character one advance (2 x 191)" same "$mono" "382 1229,|"
}

table() {
  note "## the width table regenerated from the recorded faces and compared with the committed one"
  run "$W/build-tools" cargo build --offline --locked --release -p width-table -p autofit-survey
  check "the two tools build" same "$RC" 0
  SHOW="bash <phase>/scripts/gen-table.sh <target-root>/release/width-table <phase>/fonts/unpacked > <run>/table.rs"
  run "$W/gen-err" bash -c 'bash "$1" "$2" "$3" >"$4"' _ "$GEN" "$TR/release/width-table" "$FONTS/unpacked" "$RUN/table.rs"
  check "the generator exits 0 with no output on stderr" same "$RC:$(wc -c <"$W/gen-err" | tr -d ' ')" "0:0"
  SHOW="git show <code commit>:crates/emend/src/autofit/table.rs > <run>/table-committed.rs"
  run "$W/show-table" bash -c 'git show "$1:crates/emend/src/autofit/table.rs" >"$2"' _ "$CODE" "$RUN/table-committed.rs"
  note "regenerated: $(wc -c <"$RUN/table.rs" | tr -d ' ') bytes, sha256 $(sha256sum <"$RUN/table.rs" | cut -d' ' -f1)"
  note "committed: $(wc -c <"$RUN/table-committed.rs" | tr -d ' ') bytes, sha256 $(sha256sum <"$RUN/table-committed.rs" | cut -d' ' -f1)"
  check "the regenerated table is the committed one, byte for byte" eval '[ -s "$RUN/table.rs" ] && cmp "$RUN/table.rs" "$RUN/table-committed.rs"'
  check "the table holds ten faces" same "$(grep -c -E '^pub\(super\) const [A-Z_]+: Face = Face \{$' "$RUN/table.rs")" 10
  check "it holds 1910 advances (10 x 191)" same "$(grep -c -E '^        [0-9]+, +// U\+' "$RUN/table.rs")" 1910
  check "each of Carlito's faces carries the U+00AD comment, and no other face" same "$(grep -A1 -F '// U+00AD: no glyph in this face' "$RUN/table.rs" | grep -o -E 'const [A-Z_]+' | tr '\n' '|')" "const CARLITO_REGULAR|const CARLITO_BOLD|"
  sed '0,/^        1038, \/\/ U+0030 0$/s//        1039, \/\/ U+0030 0/' "$RUN/table.rs" >"$RUN/ctl-table-changed.rs"
  accept "the planted table with one advance changed differs from the regenerated one by one line" same "$(cmp -l "$RUN/table.rs" "$RUN/ctl-table-changed.rs" | wc -l | tr -d ' ')" 1
  accept "the same comparison refuses that planted table" not cmp -s "$RUN/ctl-table-changed.rs" "$RUN/table-committed.rs"
  SHOW="<target-root>/release/width-table table --face X=<Carlito-Regular.ttf>"
  run "$RUN/ctl-nosub" "$TR/release/width-table" table --face X="$FONTS/unpacked/carlito/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf"
  accept "without --same-as the tool refuses Carlito, naming U+00AD, exit 1" same "$RC:$(cat "$RUN/ctl-nosub")" "1:error: X: no glyph for U+00AD"
}

gate_run() {
  note "## the gate"
  run "$W/check" scripts/check.sh
  check "scripts/check.sh exits 0" same "$RC" 0
  check "nine PASS lines, one for each step" same "$(grep -c -E "$PASS_RE" "$W/check")" 9
  check "no FAIL or SKIP line" not grep -q -E '^(FAIL|SKIP) ' "$W/check"
}

tests_run() {
  note "## the autofit tests on both targets and the tools' tests"
  local t got
  for t in host "$I686"; do
    if [ "$t" = host ]; then
      run "$W/af-$t" cargo test --offline --locked -p emend --features autofit autofit:: -- --test-threads=1
    else
      run "$W/af-$t" cargo test --offline --locked -p emend --features autofit --target "$I686" autofit:: -- --test-threads=1
    fi
    check "autofit tests on $t exit 0" same "$RC" 0
    got=$(autofit_ok "$W/af-$t")
    check "the three autofit tests pass by name on $t" same "$got" "$WANT_AUTOFIT_TESTS"
  done
  run "$W/wt-tests" cargo test --offline --locked -p width-table
  check "width-table's tests: exit 0, $WANT_TABLE_TOOL_TESTS run" same "$RC $(executed_tests "$W/wt-tests")" "0 $WANT_TABLE_TOOL_TESTS"
  run "$W/sv-tests" cargo test --offline --locked -p autofit-survey
  check "autofit-survey's tests: exit 0, $WANT_SURVEY_TESTS run" same "$RC $(executed_tests "$W/sv-tests")" "0 $WANT_SURVEY_TESTS"
  printf 'test result: ok. 2 passed; 1 failed; 0 ignored\n' >"$RUN/ctl-tests"
  accept "executed_tests counts a planted result line's passed and failed (3)" same "$(executed_tests "$RUN/ctl-tests")" 3

  note "## clippy and doc in three feature sets"
  local set args
  for set in none autofit all; do
    case $set in none) args=(--no-default-features) ;; autofit) args=(--no-default-features --features autofit) ;; all) args=(--all-features) ;; esac
    run "$W/clippy-$set" cargo clippy --offline --locked -p emend "${args[@]}" --all-targets -- -D warnings
    check "clippy -p emend ($set) exits 0" same "$RC" 0
    run "$W/doc-$set" env RUSTDOCFLAGS='-D warnings' cargo doc --offline --locked -p emend --no-deps "${args[@]}"
    check "doc -p emend ($set) exits 0" same "$RC" 0
  done

  note "## scripts/msrv.sh"
  run "$W/msrv" scripts/msrv.sh
  check "msrv exits 0" same "$RC" 0
  note "read: $(msrv_summary "$W/msrv")"
  check "the eight commands: exit 0, tests 545 with no feature and 1345 with every feature, on both targets" same "$(msrv_summary "$W/msrv")" "$WANT_MSRV"
}

# key_ok <key>: a survey key is lower-case ASCII words, digits, '_', '.' and
# '+', or the one fixed key with an upper-case letter (cells.type.inlineStr,
# the cell type's own spelling), or one of the font keys followed by a name
# of FONT_LIST.
key_ok() {
  [[ "$1" =~ ^[a-z0-9_.+]+$ ]] && return 0
  [ "$1" = cells.type.inlineStr ] && return 0
  local prefix
  for prefix in font.defined. font.default. cells.font. cols.bestfit_width.cells.font.; do
    case "$1" in "$prefix"*)
      local rest=${1#"$prefix"} n
      local IFS='|'
      for n in $FONT_LIST; do [ "$rest" = "$n" ] && return 0; done
      ;;
    esac
  done
  return 1
}
# keys_ok <survey output>: every line has three tab-separated fields whose
# second passes key_ok; prints the number of lines that do not.
keys_bad() {
  local id key n bad=0
  while IFS=$'\t' read -r id key n; do
    key_ok "$key" || bad=$((bad + 1))
    [ -n "$id" ] && [ -n "$n" ] || bad=$((bad + 1))
  done <"$1"
  echo "$bad"
}

survey() {
  note "## the survey over a fictional workbook against expected counts (ruling A 8)"
  mkdir -p "$RUN/fixture-corpus" "$RUN/fixture-parts"
  local py='import sys, zipfile
d = sys.argv[1]
ct = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"""
styles = """<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="2"><numFmt numFmtId="164" formatCode="0.0%"/><numFmt numFmtId="165" formatCode="&quot;Planted&quot;0"/></numFmts><fonts count="3"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Gill Sans"/></font><font><sz val="10"/></font></fonts><cellStyleXfs count="1"><xf numFmtId="0" fontId="0"/></cellStyleXfs><cellXfs count="4"><xf numFmtId="0" fontId="0"/><xf numFmtId="164" fontId="1"><alignment wrapText="1"/></xf><xf numFmtId="14" fontId="2"><alignment textRotation="90" indent="2"/></xf><xf numFmtId="165" fontId="0"/></cellXfs></styleSheet>"""
sst = """<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><t>plain</t></si><si><r><t>ri</t></r><r><t>ch</t></r></si></sst>"""
sheet = """<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="1" max="2" width="12" bestFit="1" customWidth="1"/></cols><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s" s="1"><v>1</v></c><c r="C1" s="2"><v>45000</v></c></row><row r="2"><c r="A2" s="1"><v>0.5</v></c><c r="B2"><f>A2*2</f></c><c r="D2" s="3"><v>1</v></c></row></sheetData><mergeCells count="1"><mergeCell ref="A2:B2"/></mergeCells></worksheet>"""
with zipfile.ZipFile(d + "/000000000001.xlsx", "w") as z:
    z.writestr("[Content_Types].xml", ct)
    z.writestr("xl/styles.xml", styles)
    z.writestr("xl/sharedStrings.xml", sst)
    z.writestr("xl/worksheets/sheet1.xml", sheet)
'
  SHOW="python3 -I -B -c '<writes the fictional workbook 000000000001.xlsx>' <run>/fixture-corpus"
  run "$W/fixture-err" python3 -I -B -c "$py" "$RUN/fixture-corpus"
  check "the fictional workbook was written" eval '[ "$RC" = 0 ] && [ -s "$RUN/fixture-corpus/000000000001.xlsx" ]'
  SHOW="<target-root>/release/autofit-survey <run>/fixture-corpus > <run>/fixture-survey.tsv"
  run "$W/fixture-survey-err" bash -c '"$1" "$2" >"$3"' _ "$TR/release/autofit-survey" "$RUN/fixture-corpus" "$RUN/fixture-survey.tsv"
  check "the survey exits 0 over it with no output on stderr" same "$RC:$(wc -c <"$W/fixture-survey-err" | tr -d ' ')" "0:0"
  run "$W/fixture-totals" bash -c 'grep -v -E "^000000000001	" "$1" | grep -v -E "	0$"' _ "$RUN/fixture-survey.tsv"
  # The expected totals of the fictional workbook, each its own line.
  printf '%s\n' \
    'total	cells.font.Calibri	2' 'total	cells.font.bold	2' 'total	cells.font.none	1' 'total	cells.font.other	2' \
    'total	cells.formula	1' 'total	cells.formula.no_cache	1' 'total	cells.indented	1' 'total	cells.merged_across	1' \
    'total	cells.number.fmt.builtin.14	1' 'total	cells.number.fmt.custom.fixed	1' 'total	cells.number.fmt.custom.fixed.flags.literal	1' \
    'total	cells.number.fmt.custom.percent	1' 'total	cells.number.fmt.custom.percent.flags.none	1' 'total	cells.rotated	1' \
    'total	cells.string.rich	1' 'total	cells.type.n	3' 'total	cells.type.s	2' 'total	cells.value	5' 'total	cells.wrapped	2' \
    'total	chars.in_table	9' 'total	cols.bestfit_width	1' 'total	cols.bestfit_width.cells.font.Calibri	1' \
    'total	cols.bestfit_width.cells.font.other	2' 'total	cols.bestfit_width.columns	2' 'total	cols.bestfit_width.columns_with_cells	2' \
    'total	cols.bestfit_width.custom_width	1' 'total	cols.elements	1' 'total	cols.with_width	1' 'total	font.default.Calibri	1' \
    'total	font.default.size.11	1' 'total	font.defined.Calibri	1' 'total	font.defined.none	1' 'total	font.defined.other	1' \
    'total	font.defined.other_distinct	1' 'total	merges	1' 'total	merges.across_columns	1' 'total	numfmt.custom.class.fixed	1' \
    'total	numfmt.custom.class.fixed.flags.literal	1' 'total	numfmt.custom.class.percent	1' 'total	numfmt.custom.class.percent.flags.none	1' \
    'total	numfmt.custom.defined	2' 'total	numfmt.custom.flag.literal	1' 'total	sheets	1' 'total	sst.items	2' 'total	sst.rich	1' \
    'total	workbook.no_shared_strings	0' 'total	workbook.read	1' 'summary	workbooks	1' 'summary	other_files	0' 'summary	all_read	yes' \
    | grep -v -E '	0$' >"$RUN/fixture-expected.txt"
  note "expected: the $(wc -l <"$RUN/fixture-expected.txt" | tr -d ' ') non-zero total and summary lines of the fictional workbook, written in this script"
  check "the survey's non-zero totals and summary are exactly the expected lines" same "$(names "$W/fixture-totals")" "$(names "$RUN/fixture-expected.txt")"
  check "no key fails the key grammar in its output" same "$(keys_bad "$RUN/fixture-survey.tsv")" 0
  check "its output holds neither the font name outside the list nor the format code's literal" not grep -q -E 'Gill|Planted' "$RUN/fixture-survey.tsv"
  # Controls: each plants a survey output with one rule broken.
  sed -e 's/^total	font.defined.other	1$/total	font.defined.Gill Sans	1/' "$W/fixture-totals" >"$RUN/ctl-rule-name"
  accept "a planted output printing a name outside the list fails the key grammar (1 line)" same "$(keys_bad "$RUN/ctl-rule-name")" 1
  accept "the same planted output fails the expected-lines comparison" not same "$(names "$RUN/ctl-rule-name")" "$(names "$RUN/fixture-expected.txt")"
  accept "the same planted output fails the literal-and-name grep" grep -q -E 'Gill|Planted' "$RUN/ctl-rule-name"
  sed -e 's/^total	cols.bestfit_width.cells.font.Calibri	1$/total	cols.bestfit_width.cells.font.Calibri	2/' "$W/fixture-totals" >"$RUN/ctl-rule-count"
  accept "a planted output counting a cell outside the bestFit columns fails the expected-lines comparison" not same "$(names "$RUN/ctl-rule-count")" "$(names "$RUN/fixture-expected.txt")"
  printf 'total\tnumfmt.custom.code."Planted"0\t1\n' >"$RUN/ctl-rule-code"
  accept "a planted output printing a format code fails the key grammar" same "$(keys_bad "$RUN/ctl-rule-code")" 1
  printf 'total\tcells.font.Arial\t1\ntotal\tfont.default.size.10.0\t1\ntotal\tcells.type.inlineStr\t1\n' >"$RUN/ctl-rule-good"
  accept "the key grammar passes a listed name, a size and cells.type.inlineStr (0 lines)" same "$(keys_bad "$RUN/ctl-rule-good")" 0
  printf 'total\tcells.type.inlineSecret\t1\ntotal\tcells.Planted\t1\n' >"$RUN/ctl-rule-case"
  accept "the key grammar refuses any other key holding an upper-case letter (2 lines)" same "$(keys_bad "$RUN/ctl-rule-case")" 2

  note "## the survey over the corpus (ids, counts and the listed names alone)"
  SHOW="<target-root>/release/autofit-survey <corpus> > <run>/survey.tsv"
  run "$W/survey-err" bash -c '"$1" "$2" >"$3"' _ "$TR/release/autofit-survey" "$CORPUS" "$RUN/survey.tsv"
  check "the survey exits 0 with no output on stderr" same "$RC:$(wc -c <"$W/survey-err" | tr -d ' ')" "0:0"
  note "survey.tsv: $(wc -l <"$RUN/survey.tsv" | tr -d ' ') lines, sha256 $(sha256sum <"$RUN/survey.tsv" | cut -d' ' -f1)"
  run "$W/survey-summary" grep -E '^summary	' "$RUN/survey.tsv"
  check "it read $WANT_WORKBOOKS workbooks, every one" same "$(tr '\t\n' ' |' <"$W/survey-summary")" "summary workbooks $WANT_WORKBOOKS|summary other_files 0|summary all_read yes|"
  check "no key fails the key grammar" same "$(keys_bad "$RUN/survey.tsv")" 0
  check "every line's first field is a workbook id, total or summary" same "$(cut -f1 "$RUN/survey.tsv" | grep -c -v -E '^([0-9a-f]{12}|total|summary)$')" 0
  check "no non-ASCII byte in the output" not grep -q -P '[^\x00-\x7F]' "$RUN/survey.tsv"
  note "the corpus totals that are not 0:"
  run "$W/survey-totals" bash -c 'grep -E "^total	" "$1" | grep -v -E "	0$"' _ "$RUN/survey.tsv"
}

scans() {
  note "## the text scans: the three commits' messages and the files of the range (CLAUDE.md; specs/0001 Scans)"
  local c f
  for c in "$DOC1" "$DOC2" "$CODE"; do
    git log -1 --format=%B "$c" >"$W/msg-$(git rev-parse --short=7 "$c")"
  done
  local list=("$W"/msg-*)
  git diff --name-only "$BASE" "$CODE" >"$W/changed"
  while IFS= read -r f; do list+=("$REPO/$f"); done <"$W/changed"
  note "the scanned files: the three messages and the $(wc -l <"$W/changed" | tr -d ' ') files of the range"
  local na=0 em=0 rc
  for f in "${list[@]}"; do
    grep -q -P '[^\x00-\x7F]' "$f"; rc=$?
    [ "$rc" -le 1 ] || { bad "the non-ASCII grep over $(basename "$f") ran"; continue; }
    [ "$rc" -eq 1 ] || { na=$((na + 1)); note "non-ASCII in $(basename "$f")"; }
    grep -q -F "$EMDASH" "$f"; rc=$?
    [ "$rc" -le 1 ] || { bad "the U+2014 grep over $(basename "$f") ran"; continue; }
    [ "$rc" -eq 1 ] || { em=$((em + 1)); note "U+2014 in $(basename "$f")"; }
  done
  check "no non-ASCII byte in any scanned file" same "$na" 0
  check "no U+2014 in any scanned file" same "$em" 0
  printf 'a\342\200\224b\n' >"$RUN/ctl-dash"
  accept "the U+2014 grep finds the planted one" grep -q -F "$EMDASH" "$RUN/ctl-dash"
  accept "the non-ASCII grep finds the same planted byte" grep -q -P '[^\x00-\x7F]' "$RUN/ctl-dash"
  printf 'plain\n' >"$RUN/ctl-plain"
  accept "the non-ASCII grep finds nothing in a planted ASCII file" not grep -q -P '[^\x00-\x7F]' "$RUN/ctl-plain"

  note "## the email pattern of scripts/privacy.sh over this script's and the generator's text"
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/m10p4-p1-verify.sh <phase>/scripts/gen-table.sh"
  run "$W/email-self" grep -n -E "$EMAIL_RE" "$SELF" "$GEN"
  check "the two texts hold no address (grep exit 1, no line)" same "$RC:$(wc -c <"$W/email-self" | tr -d ' ')" "1:0"
  printf 'write to someone%sexample.org\n' '@' >"$RUN/ctl-email"
  accept "the same pattern finds a planted address" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"

  note "## the privacy range scan"
  SHOW="scripts/privacy.sh --range $BASE_SHORT..HEAD"
  run "$W/privacy" scripts/privacy.sh --range "$BASE..HEAD"
  check "privacy exits 0" same "$RC" 0
  check "privacy: 3 commits, 0 findings" grep -q -E '^privacy: 3 commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$' "$W/privacy"

  note "## the work tree at the end"
  run "$W/status-end" git status --porcelain
  check "the work tree is clean at the end (no status line)" same "$(wc -c <"$W/status-end" | tr -d ' ')" 0
  check "HEAD is still the code commit" same "$(git rev-parse HEAD)" "$CODE"
}

guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p4p1)" emend-no-such-tool-m10p4p1 && not tools_missing emend-no-such-tool-m10p4p1 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
}

null_scan() {
  note "## the null-byte warning (specs/0054 ruling F 1)"
  local n
  n=$(grep -c -F "$NULWARN" "$RUN"/gate/* 2>/dev/null | awk -F: '{ s += $NF } END { print s + 0 }')
  check "no output file of this run holds bash's null-byte warning" same "$n" 0
}

main() {
  header
  env_check
  commits || return 1
  deps
  table
  fonts
  gate_run
  tests_run
  survey
  scans
  guard_controls
  null_scan
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
