#!/usr/bin/env bash
# specs/0065 close-out push (Milestone 11 part 5; planning's rulings Y and
# Z of 2026-12-13), built from specs/0064's close script
# (records/logs/m11p4-close/close.sh) with its constants and range texts
# changed, specs/0064 ruling R 1's corrected line, a title naming its
# rulings (ruling Y 6), and ruling Y 7: both passes of the recalculation
# harness, with LibreOffice by the pinned image, their outputs compared
# with P4b's record (records/logs/m11p5-p4b) byte for byte, a line that
# differs a finding. The comparison is against that record's compare.txt
# byte for byte. No tag and no version change; no README, CHANGELOG or
# docs text change (specs/0065 ruling Z 3). Pre and post modes. It pushes
# nothing, tags nothing and changes nothing in the repository: it reads
# <repo>, <corpus> and the remote, and writes only under <phase>. The push
# is not in this script.
#
# Usage: bash <phase>/scripts/close.sh pre [<run dir name>]
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# Where it runs: from any current directory. It changes to <repo>
# (<home>/emend) itself and writes its log, named for the mode, into <run>,
# the run directory under <phase> whose name is given: for pre, "pre" (the
# logged run) or "dry" and a number (a dry run); for post, "post" or "post"
# and a number. <run> must not exist (each directory is written once). The
# pre mode builds into <run>/target (specs/0060 ruling E 3): it prints the
# free space and stops under 40 GiB before building, and removes
# <run>/target last, printing its size first.
#
# Before it creates <run> it checks with command -v that every external
# tool the mode calls exists, and refuses to start if one is missing or the
# list is empty (specs/0051 ruling L 2). JSON is read by python3 -I -B from
# the saved files; a reader that exits non-zero is a check not as expected.
# No command's stderr is thrown away. A summary is always printed.
#
# The pre mode covers ruling Z and the brief: ANTHROPIC_API_KEY unset; the
# tree clean; HEAD the close-out code commit of ruling Z 2, holding its
# three calc-survey files alone, its parent the close-out doc commit, by
# rule GN with its two files; origin's main 8bd8b75 and an ancestor of HEAD;
# the range 8bd8b75..HEAD as an exact list of 46 commits in order; each
# message (non-ASCII; its last paragraph holds one trailer, the
# Co-Authored-By line; no Claude-Session line anywhere; U+2014) and tree
# (U+2014); no home path in any message of the range nor in this log
# (specs/0063 ruling W 6); each commit's author and committer identity equal
# to 8bd8b75's, the repository's public one, by hash; the privacy scan over
# the range; the gate at HEAD; the tests of the lexer, the repair (once),
# emend-calc, calc-survey and ref-survey on both targets; calc-survey
# --compare over the corpus, byte for byte against
# records/logs/m11p5-p4b/compare.txt; the core's budget 456360; ruling Y 7's
# two harness passes with LibreOffice's copies, the controls and the open
# check, harness.txt, lo.txt and control 3's values byte for byte against
# that record; the remote's tags unchanged; the local tags unchanged; the
# repository's visibility; the tree clean at the end.
#
# The post mode: the pushed head is HEAD; the remote's main is it, and the
# remote's tags are unchanged; the range and its messages again; the
# range's privacy scan; the ci and msrv runs of the pushed head read by gh
# run view --json, after the clock offset; no home path in this log.
#
# Every check whose shell text is run with eval runs it in a subshell
# (sub, ruling P 2): an exit in it ends the subshell alone, the check
# counts one "no" and the run goes on to its summary.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>, <run>,
# <phase>, <repo>, <corpus> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GH_PAGER= GIT_PAGER=cat
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0

USAGE="usage: close.sh pre [<run dir name>] | close.sh post <pushed head> [<run dir name>]"
MODE=${1:-}
ARG=${2:-}
case "$MODE" in
  pre)
    { [ "$#" -eq 1 ] || [ "$#" -eq 2 ]; } || { echo "$USAGE" >&2; exit 2; }
    DIR=${2:-pre}
    [[ "$DIR" =~ ^(pre|dry[0-9]+)$ ]] || { echo "the pre run dir name must be pre or dry<n>" >&2; exit 2; } ;;
  post)
    { [ "$#" -eq 2 ] || [ "$#" -eq 3 ]; } || { echo "$USAGE" >&2; exit 2; }
    DIR=${3:-post}
    [[ "$DIR" =~ ^post[0-9]*$ ]] || { echo "the run dir name must be post or post<n>" >&2; exit 2; } ;;
  *) echo "$USAGE" >&2; exit 2 ;;
esac
# The external tools each mode calls (bash builtins aside).
TOOLS_COMMON="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head xargs date cmp basename awk gh python3"
TOOLS_PRE="$TOOLS_COMMON cp env bash cargo rustc df du rm find size podman timeout uniq diff"
TOOLS_POST="$TOOLS_COMMON"
# tools_missing <tool...>: prints each name command -v does not find; exit 0
# only when none is missing.
tools_missing() {
  local t miss=0
  [ "$#" -gt 0 ] || { echo "(no tool named)"; return 1; }
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || { echo "$t"; miss=1; }; done
  return "$miss"
}
if [ "$MODE" = pre ]; then TOOLS=$TOOLS_PRE; else TOOLS=$TOOLS_POST; fi
# shellcheck disable=SC2086
MISSING=$(tools_missing $TOOLS) || { echo "missing tool(s), not starting: $(echo $MISSING)" >&2; exit 2; }
readonly REPO=$HOME/emend
readonly PHASE=$HOME/.cache/emend-build/m11p5-close
readonly CORPUS=$HOME/emend-testing/corpus
readonly RUN=$PHASE/$DIR
readonly TR=$RUN/target
# Ruling Y 7's work and scratch directories (pre mode): the manifest, the
# outputs and LibreOffice's copies hold corpus content and stay here.
readonly W=$RUN/work
readonly SCR=$RUN/scratch
readonly HARNOUT=$RUN/harness.txt
readonly LOOUT=$RUN/lo.txt
[ ! -e "$RUN" ] || { echo "the run directory $DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE_FULL=8bd8b759ccdc218d19653b318d3edd05684d3fcc
readonly AT='@'
# The home-path pattern, assembled so that this script's own text holds none
# of the paths it looks for.
readonly SL=/
readonly HOMEPAT="${SL}home${SL}|${SL}root${SL}|${SL}Users${SL}"
# A real path: the root followed by a name character (specs/0063 ruling U 1).
readonly HOMEPAT2="${SL}(home|root|Users)${SL}[A-Za-z0-9._-]"
# A quoted pattern with no name after it, as specs/0063 ruling U 1 met in
# 20a1a94 (before this range): a control's fixture alone now, assembled so
# that this script's own text does not hold it.
readonly HOME_LINE="- No file holds a non-ASCII byte. The logs, draft and awk script hold no \`${SL}home${SL}\` path."
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
# The remote's tags before and after: no tag is made by this close-out.
readonly TAGS_NOW="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 "
readonly DOC_FULL=a0ce3c847608ba99192d474c4204c87ce4d6abfb
readonly SUBJ_DOC="M11 part 5 close-out: commit planning docs (0065 rulings X to Z, P4b verification; ROADMAP)"
readonly SUBJ_CODE="M11 part 5 close-out: calc-survey, ruling Y 1 to Y 3 (0065)"
# The range, from git rev-list (ruling Z 4: every commit after 8bd8b75,
# forty-six).
readonly WANT_LIST="4776b9b 119eca9 1096ec7 7a83b11 ac58676 8d58030 344bed7 ffbbc23 a7c4745 0bdf696 be59293 a4e1f93 ce9c47b ab4faff 572d1c8 0bc6195 82fd143 faef022 3e122e0 d135333 59d6a8c c49cdf1 0be32f5 f6e8245 667b117 806313b a514de8 42594ea 56117a2 7f22523 eac782b c002f35 79baa76 0f9fffa 0e0187f fb93c5d 963a3da 2c18272 d9752d9 5e1bd4e f845497 2992b70 a4f466d d1a9a3f a0ce3c8 38bc04a "
readonly WANT_COUNT=46
# The doc commit's two files and their sha256 (ruling Z 1).
readonly GN_FILES="ROADMAP.md specs/0065-calc-recalculation.md "
readonly GN_HASHES="9034e99222df32f836a9bd020fd84d3a960df306075e77cc7e9128f648825e66 57bea83a48a3b5a48c77eaa2a00815661e35bedd9d52b2d4e73c394da98c9b74 "
# The code commit's files (ruling Z 2: calc-survey alone).
readonly CODE_FILES="tools/calc-survey/src/harness.rs tools/calc-survey/src/harness/tests.rs tools/calc-survey/tests/fixtures/README.md "
# The records the run's outputs are compared with, byte for byte: P4b's
# (rulings Y 7 and Z 4), with their sha256.
readonly REC=records/logs/m11p5-p4b
readonly REC_COMPARE=$REC/compare.txt
readonly REC_COMPARE_SHA=3ea401306fb30cfbef8357e3c9953d002e5a035eb00df01ce75c312d29b2bac0
readonly REC_HARNESS=$REC/harness.txt
readonly REC_HARNESS_SHA=04dfa80b61b0325ffda6c34c4ba35eed775b34b607ecae58ce0c5b2e0fd9531e
readonly REC_LO=$REC/lo.txt
readonly REC_LO_SHA=3a9a2b03cf24b1761ba9c348363e6ea5ad0b21db42dfa59b9bb2748c2096eecd
readonly REC_C3=$REC/control-3-values.txt
readonly REC_C3_SHA=e7ce147ee7ac2c62d53b7dba7ca28ffe76caa3d5944e892f044ed8523a57cc22
# The one finding line of the second pass that P4b's record holds, closed
# by ruling V 7 (ruling X 2). Since lo.txt is compared with the record
# whole, the line is printed and checked, not counted as a FINDING again.
readonly KNOWN_LO_FINDING="finding	91d2bdffa46a	a	differ_new	1"
readonly CONTROLS="tools/calc-survey/tests/fixtures/recalc-control-1.xlsx tools/calc-survey/tests/fixtures/recalc-control-2.xlsx tools/calc-survey/tests/fixtures/recalc-control-3.xlsx"
# The pinned LibreOffice image (records/libreoffice-2026-09-15.md), by its
# id; its digest as podman lists it (specs/0065 ruling R 9).
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1
readonly LO_DIGEST=sha256:6ce8008ad50505701eaddf421e22b469d31a5701af1344739a25fde8a4fab484
readonly LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
readonly WANT_BOOKS=39
readonly BUDGET_WANT=456360
readonly LEXER_TESTS=27
readonly REPAIR_TESTS=31
readonly CALC_TESTS=226
readonly TOOL_TESTS=111
readonly SURVEY_TESTS=31
readonly I686=i686-unknown-linux-musl
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
# The email pattern of scripts/privacy.sh.
readonly EMAIL_RE='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z]{2,}'
# The identity control's planted address.
readonly CTL_EMAIL="control${AT}example.invalid"
EMDASH=$(printf '\342\200\224')
readonly EMDASH_SHOWN="\$'\\xe2\\x80\\x94'"
# bash's warning when a command substitution drops a NUL byte, assembled
# from two parts so that this script's own text, which the log prints, does
# not hold it whole.
NULWARN="ignored null"
NULWARN="$NULWARN byte"
readonly NULWARN
readonly PASS_RE='^PASS (host|i686|fmt|clippy|doc|native|licences|hygiene|privacy)( \(.*\))?$'

FAILS=0
OKS=0
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; OKS=$((OKS + 1)); }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
# A check's shell text, run in a subshell: an exit in it ends the
# subshell alone (specs/0063 ruling P 2).
sub() { ( eval "$1" ); }
finding() { note "FINDING: $1"; FINDINGS=$((FINDINGS + 1)); }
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

# The JSON reader: python3 -I -B over a saved file, never jq.
# jread <selector> <file>: sets JV to what it prints and checks it exited 0;
# its stderr is not thrown away (it goes to the log).
JSONPY='import json, sys
sel, path = sys.argv[1], sys.argv[2]
with open(path, encoding="utf-8") as f:
    d = json.load(f)
def bad(j):
    return j["status"] != "completed" or j["conclusion"] != "success"
if sel == "len":
    print(len(d))
elif sel == "id":
    if len(d) != 1:
        sys.exit("expected one run, found %d" % len(d))
    print(d[0]["databaseId"])
elif sel == "fields":
    print(" ".join(str(d[k]) for k in ("name", "event", "headSha", "status")))
elif sel == "conclusion":
    print(d["conclusion"])
elif sel == "njobs":
    print(len(d["jobs"]))
elif sel == "jobs":
    print("; ".join("%s: %s %s" % (j["name"], j["status"], j["conclusion"]) for j in d["jobs"]))
elif sel == "visibility":
    print(d["visibility"])
elif sel == "badjobs":
    print(sum(1 for j in d["jobs"] if bad(j)))
else:
    sys.exit("unknown selector " + sel)'
jread() {
  local sel=$1 f=$2 rc
  JV=$(python3 -I -B -c "$JSONPY" "$sel" "$f")
  rc=$?
  check "the reader $sel over $(basename "$f") exits 0" same "$rc" 0
}

# total <file> <key> / summary <file> <key>: the count of a total or summary
# line of a harness output, or "none".
total() { awk -F'\t' -v k="$2" '$1 == "total" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }
summary() { awk -F'\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }

# tag_names <file>: the ref names of a git ls-remote --tags output, peeled
# suffix removed, sorted, each followed by one space.
tag_names() { cut -f2 "$1" | sed 's/\^{}$//' | sort -u | tr '\n' ' '; }
# names <file>: the file's lines sorted, each followed by one space; a
# missing file prints "missing".
names() { if [ -f "$1" ]; then sort "$1" | tr '\n' ' '; else echo missing; fi; }

# The message tests, each over a file holding one commit message.
# nonascii_bytes <file>: the count of bytes outside printable ASCII, tab and
# newline (tr, not grep -P). An empty or missing file prints "empty or
# missing", never a count.
nonascii_bytes() {
  [ -s "$1" ] || { echo "empty or missing"; return; }
  tr -d '\t\n -~' <"$1" | wc -c | tr -d ' '
}
# message_ok <message>: ASCII alone; its last paragraph (after the last
# blank line) holds one line of the form "Name: value", and it is the
# Co-Authored-By line, the message's last; no line anywhere is a
# Claude-Session line (specs/0063 ruling P 1).
message_ok() {
  local m=$1 last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  [ "$(printf "%s\n" "$last" | grep -c -x -F "$COAUTH")" = 1 ] || return 1
  [ "$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)" = "$COAUTH" ] || return 1
  ! printf "%s\n" "$m" | grep -q -i -E "^Claude-Session:"
}
# trailers_ok <file>: message_ok over the file's text (an empty or missing
# file fails).
trailers_ok() { [ -s "$1" ] && message_ok "$(cat "$1")"; }
# dash_in_file <file>: the file holds U+2014 (fixed bytes).
dash_in_file() { grep -q -F "$EMDASH" "$1"; }
# no_dash <file>: the file is not empty and grep finds no U+2014 in it (exit
# 1 exactly; a missing file is grep's exit 2 and fails).
no_dash() {
  [ -s "$1" ] || return 1
  local rc=0
  grep -q -F "$EMDASH" "$1" || rc=$?
  [ "$rc" -eq 1 ]
}
# bytes_of <file>: the file's byte count, or "missing".
bytes_of() { if [ -f "$1" ]; then wc -c <"$1" | tr -d ' '; else echo missing; fi; }
# fixture <file> <printf format> [args]: write a control's fixture and check
# it was written as meant: the file is not empty and its bytes equal the
# format's. printf takes "--" first, so a format that begins with "-" is
# not read as an option.
fixture() {
  local f=$1; shift
  local -a fx_args=("$@")
  # shellcheck disable=SC2059
  printf -- "$@" >"$f"
  # shellcheck disable=SC2059
  check "the fixture $(basename "$f") was written as meant (not empty, bytes equal the format's)" sub '[ -s "$f" ] && cmp -s "$f" <(printf -- "${fx_args[@]}")'
}
# ident_of <git arguments>: the sha256 of the bytes git prints (a commit's
# author name, author email, committer name and committer email,
# NUL-separated), git's stdout piped straight into sha256sum so that no
# command substitution holds the NULs (specs/0054 ruling F 1); only the hash
# passes through a substitution. Nothing of the identity is printed. If git
# fails it prints "error"; git's stderr is appended to <run>/ident.err,
# which the log prints.
ident_of() {
  local h
  h=$(
    git "$@" 2>>"$RUN/ident.err" | sha256sum | cut -d' ' -f1
    exit "${PIPESTATUS[0]}"
  ) || { echo error; return; }
  printf '%s' "$h"
}
# numstat_of <numstat file> <path>: "<added> <removed>" of the path's line.
numstat_of() { awk -F '\t' -v p="$2" '$3 == p { print $1 " " $2 }' "$1"; }
# comment_lines_not <diff -U0 output>: the count of changed lines (a "+" or
# "-" line that is not a file header) whose text is not a // comment.
comment_lines_not() { grep -E '^[-+]' "$1" | grep -v -E '^(\+\+\+|---) ' | grep -c -v -E '^[-+][[:space:]]*//'; }
# gn_ok <commit> <path>: the commit's message, its line breaks folded,
# holds "<path> sha256 <the sha256 of the path's blob at the commit>".
gn_ok() {
  local h
  h=$(git show "$1:$2" | sha256sum | cut -d' ' -f1)
  git log -1 --format=%B "$1" | tr '\n' ' ' | grep -q -F "$2 sha256 $h"
}

# remote_check <expected main> <expected tag names, each followed by a space>
remote_check() {
  local want=$1 want_tags=$2
  note "## the remote"
  run "$RUN/rmain" git ls-remote origin refs/heads/main
  check "git ls-remote for main exits 0" same "$RC" 0
  local m
  m=$(cut -f1 "$RUN/rmain")
  check "origin's main is $1" same "$m" "$1"
  fixture "$RUN/ctl-rmain" '0000000000000000000000000000000000000000\trefs/heads/main\n'
  accept "the same reading of a planted all-zero main gives exactly the zero id, and the check refuses it" \
    sub 'same "$(cut -f1 "$RUN/ctl-rmain")" 0000000000000000000000000000000000000000 && not same "$(cut -f1 "$RUN/ctl-rmain")" "$want"'
  run "$RUN/rtags" git ls-remote --tags origin
  check "git ls-remote --tags exits 0" same "$RC" 0
  local tn
  tn=$(tag_names "$RUN/rtags")
  check "the remote's tags are exactly: $want_tags" same "$tn" "$want_tags"
  fixture "$RUN/ctl-rtags" 'a\trefs/tags/v0.1.0\nb\trefs/tags/v0.1.1\nc\trefs/tags/v0.1.2\nd\trefs/tags/v0.2.0\nd\trefs/tags/v0.2.0^{}\ne\trefs/tags/v0.2.1\n'
  accept "a planted list with a fifth tag, v0.2.1, reads exactly the five names (the peeled line once), and the check refuses it" \
    sub 'same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.2.1 " && not same "$(tag_names "$RUN/ctl-rtags")" "$want_tags"'
  accept "the same reading of an empty list gives nothing, and the check refuses it" \
    sub 'same "$(tag_names /dev/null)" "" && not same "$(tag_names /dev/null)" "$want_tags"'
}

# range_check <tip>: the list, the count (printed and checked against
# WANT_COUNT, specs/0054 ruling F 3), the exact list, the straight line.
range_check() {
  note "## the range 8bd8b75..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  check "the commit count was read (digits)" digits "$RCOUNT"
  note "the range's commit count: $RCOUNT"
  check "the range holds exactly $WANT_COUNT commits" same "$RCOUNT" "$WANT_COUNT"
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is exactly, in order: $WANT_LIST" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1" | tr '\n' ' ')" "$WANT_LIST"
  accept "the same list check refuses the list with its last commit left out" not same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1^" | tr '\n' ' ')" "$WANT_LIST"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is 8bd8b75" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
}

# messages_check <tip>: per commit, its message printed, then non-ASCII,
# trailers and U+2014 over the message, and U+2014 over its tree.
messages_check() {
  note "## each commit of the range: message (non-ASCII, trailers, U+2014) and tree (U+2014)"
  local c s
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    s=$(git rev-parse --short=7 "$c")
    run "$RUN/msg-$s" git log -1 --format=%B "$c"
    check "$s message: no non-ASCII byte" same "$(nonascii_bytes "$RUN/msg-$s")" 0
    check "$s message: its last paragraph holds one trailer, the Co-Authored-By line, and no line is a Claude-Session line (specs/0063 ruling P 1)" trailers_ok "$RUN/msg-$s"
    check "$s message: no U+2014" no_dash "$RUN/msg-$s"
    SHOW="git grep -c -F $EMDASH_SHOWN $c"
    run "$RUN/tree-$s" git grep -c -F "$EMDASH" "$c"
    check "$s tree: git grep finds no U+2014 (exit 1, no output)" same "$RC:$(wc -c <"$RUN/tree-$s" | tr -d ' ')" "1:0"
  done

  note "## controls for the message and tree tests, over planted fixtures"
  fixture "$RUN/ctl-nonascii" 'x\n\nna\303\257ve\n\n%s\n' "$COAUTH"
  accept "the non-ASCII test counts 2 bytes in a planted message" same "$(nonascii_bytes "$RUN/ctl-nonascii")" 2
  fixture "$RUN/ctl-session" 'x\n\n%s\nClaude-Session: x\n' "$COAUTH"
  accept "the trailer test refuses a planted message with exactly one Co-Authored-By and one Claude-Session line" \
    sub '[ -s "$RUN/ctl-session" ] && same "$(grep -c "^Co-Authored-By:" "$RUN/ctl-session"):$(grep -c "^Claude-Session:" "$RUN/ctl-session")" 1:1 && not trailers_ok "$RUN/ctl-session"'
  fixture "$RUN/ctl-twoco" 'x\n\n%s\n%s\n' "$COAUTH" "$COAUTH"
  accept "the trailer test refuses a planted message with exactly two Co-Authored-By lines" \
    sub '[ -s "$RUN/ctl-twoco" ] && same "$(grep -c "^Co-Authored-By:" "$RUN/ctl-twoco")" 2 && not trailers_ok "$RUN/ctl-twoco"'
  fixture "$RUN/ctl-clean" 'x\n\nno dash here\n\n%s\n' "$COAUTH"
  : >"$RUN/ctl-emptymsg"
  accept "the message tests pass a planted clean message and refuse an empty and a missing file" \
    sub 'same "$(nonascii_bytes "$RUN/ctl-clean")" 0 && no_dash "$RUN/ctl-clean" && same "$(nonascii_bytes "$RUN/ctl-emptymsg")" "empty or missing" && not no_dash "$RUN/ctl-emptymsg" && same "$(nonascii_bytes "$RUN/ctl-nosuch")" "empty or missing" && not no_dash "$RUN/ctl-nosuch"'
  fixture "$RUN/ctl-good" 'x\n\n%s\n' "$COAUTH"
  accept "a message ending with the one Co-Authored-By line passes the trailer test" trailers_ok "$RUN/ctl-good"
  accept "a planted message with a body line that begins \"word: \" passes (specs/0063 ruling P 1)" message_ok "$(printf "Subject\n\nA body that wraps so a line\noutcome: begins with a word.\n\n%s\n" "$COAUTH")"
  accept "a planted message with two trailers in its last paragraph fails (specs/0063 ruling P 1)" not message_ok "$(printf "Subject\n\nBody.\n\nReviewed-by: someone\n%s\n" "$COAUTH")"
  accept "a planted message with a Claude-Session line in its body fails (specs/0063 ruling P 1)" not message_ok "$(printf "Subject\n\nBody.\nClaude-Session: x\n\n%s\n" "$COAUTH")"
  accept "a failing check in a subshell counts one no and leaves the script running (specs/0063 ruling P 2)" not sub 'exit 1'
  fixture "$RUN/ctl-dashmsg" 'x %s y\n\n%s\n' "$EMDASH" "$COAUTH"
  accept "the message test finds U+2014 in a planted message" dash_in_file "$RUN/ctl-dashmsg"
  accept "the no-U+2014 check refuses the same planted message (not empty)" sub '[ -s "$RUN/ctl-dashmsg" ] && not no_dash "$RUN/ctl-dashmsg"'
  # A scratch repository with one commit whose tree holds U+2014.
  local ctl=$RUN/ctl-repo
  run "$RUN/ctl-init" git init -q "$ctl"
  fixture "$RUN/ctl-dashfile" 'a %s b\n' "$EMDASH"
  cp "$RUN/ctl-dashfile" "$ctl/f.txt"
  run "$RUN/ctl-add" git -C "$ctl" add f.txt
  SHOW="git -C <run>/ctl-repo -c user.name=control -c user.email=<CTL_EMAIL> commit -q -m control"
  run "$RUN/ctl-commit" git -C "$ctl" -c user.name=control -c user.email="$CTL_EMAIL" commit -q -m control
  run "$RUN/ctl-show" git -C "$ctl" rev-parse HEAD
  check "the planted commit's file is the fixture" cmp -s "$RUN/ctl-dashfile" <(git -C "$ctl" show HEAD:f.txt)
  SHOW="git -C <run>/ctl-repo grep -c -F $EMDASH_SHOWN HEAD"
  run "$RUN/ctl-grep" git -C "$ctl" grep -c -F "$EMDASH" HEAD
  accept "the same tree test finds U+2014 in the planted commit (exit 0, one file)" same "$RC:$(cat "$RUN/ctl-grep")" "0:HEAD:f.txt:1"
}

# identity_check <tip>: each commit's author and committer identity equals
# 8bd8b75's, the last commit on origin's main, the repository's public one;
# compared by hash, never printed (the privacy scan checks the identities themselves).
identity_check() {
  note "## each commit's author and committer identity, against 8bd8b75's (the repository's public one, on origin's main) (compared by sha256 of git's bytes, not printed; specs/0054 ruling F 1)"
  local fmt='%an%x00%ae%x00%cn%x00%ce' base_id c n=0 differ=0
  base_id=$(ident_of log -1 --format="$fmt" "$BASE_FULL")
  check "8bd8b75's identity was read (a sha256)" sub '[[ "$base_id" =~ ^[0-9a-f]{64}$ ]]'
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    n=$((n + 1))
    if same "$(ident_of log -1 --format="$fmt" "$c")" "$base_id"; then :; else
      differ=$((differ + 1))
      note "identity differs from 8bd8b75's at $(git rev-parse --short=7 "$c")"
    fi
  done
  note "identity: $n commits compared, $differ differ"
  check "every commit of the range ($RCOUNT) was compared, and exactly 0 differ" same "$n:$differ" "$RCOUNT:0"
  check "git wrote nothing to stderr for the real reads (<run>/ident.err is 0 bytes)" same "$(bytes_of "$RUN/ident.err")" 0
  accept "the planted control commit's identity hashes exactly the bytes control NUL <CTL_EMAIL> NUL control NUL <CTL_EMAIL> and git's closing newline (the NULs kept)" \
    same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control\0%s\0control\0%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and that hash differs from the hash of the same fields run together (the NULs dropped)" \
    not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control%scontrol%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and from 8bd8b75's" not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$base_id"
  accept "an unknown commit reads as exactly 'error', never as a hash" same "$(ident_of log -1 --format="$fmt" 0000000000000000000000000000000000000001)" error
  accept "and git's stderr for it went to <run>/ident.err (not empty)" sub '[ -s "$RUN/ident.err" ]'
  note "<run>/ident.err, as written:"
  sed 's/^/#   /' "$RUN/ident.err"
}
privacy_check() {
  note "## the privacy scan over the range (identities, messages, paths and blobs)"
  SHOW="scripts/privacy.sh --range 8bd8b75..$(git rev-parse --short=7 "$1")"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE_FULL..$1"
  check "the privacy scan exits 0" same "$RC" 0
  check "it prints PASS privacy" same "$(tail -n 1 "$RUN/privacy")" "PASS privacy"
  check "it scanned the range's $WANT_COUNT commits with 0 findings" grep -q -E "^privacy: $WANT_COUNT commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"
}
# email_self: the email pattern of scripts/privacy.sh finds nothing in this
# script's own text, with a control that it finds a planted address.
email_self() {
  note "## the email pattern of scripts/privacy.sh over this script's own text"
  SHOW="grep -n -E '<EMAIL_RE>' <phase>/scripts/close.sh"
  run "$RUN/email-self" grep -n -E "$EMAIL_RE" "$SELF"
  check "this script's text holds no string the pattern matches (grep exit 1, no line)" same "$RC:$(bytes_of "$RUN/email-self")" "1:0"
  fixture "$RUN/ctl-email" 'identity %s\n' "$CTL_EMAIL"
  accept "the same pattern finds the identity control's assembled address in a planted file" grep -q -E "$EMAIL_RE" "$RUN/ctl-email"
}

# null_scan: no output file of the run, this log so far included, holds
# bash's warning that a command substitution dropped a NUL byte (specs/0054
# ruling F 1). The control's fixture is written after the scan, outside the
# scanned files' reach.
null_scan() {
  note "## the run's outputs hold no warning that a command substitution dropped a NUL byte (specs/0054 ruling F 1)"
  SHOW="grep -r -l -F '<the warning: \"ignored null\" and \" byte\", joined>' <run> --exclude-dir=arch (the extracted archive holds the repository's records, which quote it)"
  run "$PHASE/null-scan-$DIR" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=arch
  check "no output file of the run holds the warning, this log so far included (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$DIR")" "1:0"
  mkdir -p "$RUN/ctl-null"
  fixture "$RUN/ctl-null/warn.txt" 'bash: warning: command substitution: %s in input\n' "$NULWARN"
  accept "the same grep over a planted directory finds the planted warning" grep -r -q -F "$NULWARN" "$RUN/ctl-null"
}

# The tool guard's controls, in both modes.
guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    sub 'same "$(tools_missing git emend-no-such-tool-m11c)" emend-no-such-tool-m11c && not tools_missing emend-no-such-tool-m11c >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    sub 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
  # shellcheck disable=SC2086
  accept "this mode's tool list is not empty ($(echo $TOOLS | wc -w | tr -d ' ') tools) and the guard passes it" \
    sub '[ "$(echo $TOOLS | wc -w)" -gt 0 ] && tools_missing $TOOLS'
}
# gh_run_check <workflow name> <head>
gh_run_check() {
  local name=$1 head=$2 id
  SHOW="gh run list --commit $head --workflow $name --json databaseId,name,event,headSha,status,conclusion"
  run "$RUN/list-$name" gh run list --commit "$head" --workflow "$name" --json databaseId,name,event,headSha,status,conclusion
  check "gh run list for $name exits 0" same "$RC" 0
  jread len "$RUN/list-$name"
  check "it lists one run" same "$JV" 1
  jread id "$RUN/list-$name"
  id=$JV
  [ -n "$id" ] || { bad "a $name run id was read"; return; }
  run "$RUN/view-$name" gh run view "$id" --json name,event,headSha,status,conclusion,jobs
  check "gh run view $id exits 0" same "$RC" 0
  jread fields "$RUN/view-$name"
  check "$name run $id: name $name, event push, headSha the pushed head, status completed" same "$JV" "$name push $head completed"
  jread conclusion "$RUN/view-$name"
  if [ "$JV" = success ]; then ok "$name run $id: conclusion success"; else finding "$name run $id: conclusion '$JV', not success; STOP, no rerun"; fi
  jread jobs "$RUN/view-$name"
  note "$name run $id jobs (name: status conclusion): $JV"
  jread njobs "$RUN/view-$name"
  check "$name run $id: it has at least one job" sub '[[ "$JV" =~ ^[1-9][0-9]*$ ]]'
  jread badjobs "$RUN/view-$name"
  check "$name run $id: every job completed with success (count of others exactly 0)" same "$JV" 0
}

header() {
  note "specs/0065 close-out, $MODE log (specs/0065-calc-recalculation.md; planning's rulings Y and Z, with Y 7's harness passes; built from specs/0064's close-out driver)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory (specs/0060 ruling E 3)"
  note "root: <run> stands for <phase>/$DIR, this run's directory"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p4-close, the phase's directory"
  note "root: <corpus> stands for <home>/emend-testing/corpus, the private corpus"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  if [ "$MODE" = pre ]; then
    note "invocation: bash <phase>/scripts/close.sh pre${2:+ $2}"
  else
    note "invocation: bash <phase>/scripts/close.sh post $ARG${3:+ $3}"
  fi
  note "run directory: <phase>/$DIR"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this mode calls ($(echo $TOOLS | wc -w | tr -d ' ')): $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

env_check() {
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
  local v
  for v in CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_CRATES_IO_TOKEN; do
    if [ -n "${!v+set}" ]; then note "$v: present"; bad "$v is absent"; else note "$v: absent"; ok "$v is absent"; fi
  done
}

# free_check: specs/0060 ruling E 3's stop before building; returns 1 under 40 GiB.
free_check() {
  note "## the free space before building (specs/0060 ruling E 3)"
  SHOW="df -B1 --output=avail <phase>"
  run "$RUN/free" df -B1 --output=avail "$PHASE"
  local free
  free=$(tail -n 1 "$RUN/free" | tr -d ' ')
  digits "$free" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building"; return 1; fi
  ok "at least 40 GiB free before building"
}

# gn_check <tip>: the doc commit holds exactly GN_FILES, each blob with its
# brief sha256, and each "<path> sha256 <hash>" line in the message.
gn_check() {
  local tip=$1 f h i=0
  note "## the close-out doc commit by rule GN"
  run "$RUN/gn-files" git diff --name-only "$tip^" "$tip"
  check "the doc commit holds exactly: $GN_FILES" same "$(names "$RUN/gn-files")" "$GN_FILES"
  for f in $GN_FILES; do
    i=$((i + 1))
    h=$(git show "$tip:$f" | sha256sum | cut -d' ' -f1)
    note "$f at the doc commit: sha256 $h"
    check "$f has the brief's sha256" same "$h" "$(echo $GN_HASHES | cut -d' ' -f$i)"
    check "the message names $f with that sha256 (rule GN)" gn_ok "$tip" "$f"
  done
  accept "the GN test refuses a path the commit's message does not name" not gn_ok "$tip" README.md
}
# home_check <tip>: neither pattern finds a line of the range's messages
# (specs/0063 rulings U 1 and W 6; the one quoted line of 20a1a94 is before
# the base).
home_check() {
  note "## no home path in any message of the range (specs/0063 ruling U 1)"
  SHOW="git log --format=%B 8bd8b75..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT: the home, root and Users directories>'"
  run "$RUN/home-msgs" bash -c 'git log --format=%B "$1..$2" | grep -c -E "$3"' _ "$BASE_FULL" "$1" "$HOMEPAT"
  check "the first pattern finds 0 lines of the range's messages (grep -c 0, exit 1)" same "$RC:$(cat "$RUN/home-msgs")" "1:0"
  SHOW="git log --format=%B 8bd8b75..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT2: the home, root and Users directories followed by a name character>'"
  run "$RUN/home-msgs2" bash -c 'git log --format=%B "$1..$2" | grep -c -E "$3"' _ "$BASE_FULL" "$1" "$HOMEPAT2"
  check "the second pattern (a real path) finds 0 lines of the range's messages (grep -c 0, exit 1)" same "$RC:$(cat "$RUN/home-msgs2")" "1:0"
  fixture "$RUN/ctl-home" 'x\n\nsee %shome%ssomeone%sx\n' "$SL" "$SL" "$SL"
  accept "a planted real path counts exactly 1 line under each pattern" same "$(grep -c -E "$HOMEPAT" "$RUN/ctl-home"):$(grep -c -E "$HOMEPAT2" "$RUN/ctl-home")" "1:1"
  fixture "$RUN/ctl-home-quoted" 'x\n\n%s\n' "$HOME_LINE"
  accept "the planted quoted line counts 1 under the first pattern and 0 under the second" same "$(grep -c -E "$HOMEPAT" "$RUN/ctl-home-quoted"):$(grep -c -E "$HOMEPAT2" "$RUN/ctl-home-quoted")" "1:0"
}
# log_home_check: this log so far, under the same two patterns (specs/0063
# ruling U 2): neither finds a line. The whole log, its last lines included,
# is read again after the summary (specs/0063 ruling W 6), below main.
log_home_check() {
  note "## this log so far, under the two home-path patterns (specs/0063 rulings U 2 and W 6)"
  local f=$RUN/$MODE.log
  grep -E "$HOMEPAT" "$f" >"$RUN/log-home" 2>&1
  note "the first pattern finds $(wc -l <"$RUN/log-home" | tr -d ' ') line(s) of this log so far"
  check "the first pattern finds 0 lines of this log so far" same "$(bytes_of "$RUN/log-home")" 0
  grep -E "$HOMEPAT2" "$f" >"$RUN/log-home2" 2>&1
  check "the second pattern (a real path) finds 0 lines of this log so far" same "$(bytes_of "$RUN/log-home2")" 0
}
# ancestor_check <tip>: origin's main (as fetched) is 8bd8b75 and an ancestor.
ancestor_check() {
  note "## origin's main is 8bd8b75 and an ancestor of HEAD"
  run "$RUN/anc" git merge-base --is-ancestor "$BASE_FULL" "$1"
  check "8bd8b75 is an ancestor of HEAD (exit 0)" same "$RC" 0
  run "$RUN/anc-ctl" git merge-base --is-ancestor "$1" "$BASE_FULL"
  accept "the same test refuses HEAD as an ancestor of 8bd8b75 (exit 1)" same "$RC" 1
}
# ltags_check: the local tags are exactly the four.
ltags_check() {
  note "## the local tags unchanged (this close-out makes none)"
  run "$RUN/ltags" git tag -l
  check "the local tags are exactly: $TAGS_NOW" same "$(sed 's#^#refs/tags/#' "$RUN/ltags" | sort | tr '\n' ' ')" "$TAGS_NOW"
  fixture "$RUN/ctl-ltags" 'v0.1.0\nv0.1.1\nv0.1.2\nv0.2.0\nv0.2.1\n'
  accept "the same reading of a planted list with a fifth tag is refused" not same "$(sed 's#^#refs/tags/#' "$RUN/ctl-ltags" | sort | tr '\n' ' ')" "$TAGS_NOW"
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root>/main scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TR/main" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
  fixture "$RUN/ctl-gate" 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n'
  accept "the same count over a planted output that stopped at clippy is exactly 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
}

visibility_check() {
  note "## the repository's visibility"
  run "$RUN/repo.json" gh repo view --json visibility
  check "gh repo view exits 0" same "$RC" 0
  jread visibility "$RUN/repo.json"
  check "the repository is PUBLIC" same "$JV" PUBLIC
  fixture "$RUN/ctl-repo.json" '{"visibility":"PRIVATE"}\n'
  jread visibility "$RUN/ctl-repo.json"
  accept "the reader reads a planted PRIVATE exactly, and the check refuses it" sub 'same "$JV" PRIVATE && not same "$JV" PUBLIC'
}

remove_target() {
  note "## the run's target removed (specs/0060 ruling E 3)"
  if [ -d "$TR" ]; then
    SHOW="du -s -B1 <target-root>"
    run "$RUN/target-size" du -s -B1 "$TR"
    SHOW='rm -r "${TR:?}"'
    run "$RUN/target-rm" rm -r "${TR:?}"
  fi
  if [ -e "$TR" ]; then note "the run's target is removed: no"; else note "the run's target is removed: yes"; fi
}

# tests_run: each set on the host and on i686; "<label>|<want>|<cargo args>".
tests_run() {
  note "## the tests on both targets"
  local spec label want args tgt f
  for spec in \
    "lexer|$LEXER_TESTS|-p emend --features refs,rowcol --lib refs:: -- --skip refs::repair::" \
    "repair|$REPAIR_TESTS|-p emend --features refs,rowcol --lib refs::repair::" \
    "emend-calc|$CALC_TESTS|-p emend-calc --lib" \
    "calc-survey|$TOOL_TESTS|-p calc-survey" \
    "ref-survey|$SURVEY_TESTS|-p ref-survey"; do
    label=${spec%%|*}; want=${spec#*|}; want=${want%%|*}; args=${spec##*|}
    for tgt in host "$I686"; do
      f="$RUN/test-$label-$tgt"
      if [ "$tgt" = host ]; then
        SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked $args"
        # shellcheck disable=SC2086
        run "$f" env CARGO_TARGET_DIR="$TR/main" cargo test --locked $args
      else
        SHOW="CARGO_TARGET_DIR=<target-root>/main cargo test --locked --target $I686 $args"
        # shellcheck disable=SC2086
        run "$f" env CARGO_TARGET_DIR="$TR/main" cargo test --locked --target "$I686" $args
      fi
      check "$label tests on $tgt: exit 0, 'test result: ok. $want passed; 0 failed'" sub 'same "$RC" 0 && grep -q -E "^test result: ok\. $want passed; 0 failed" "$f"'
    done
  done
  check "the lexer's set ran no repair test on either target (the repair tests run once, specs/0063 ruling W 6)" same "$(grep -c -E '^test refs::repair::' "$RUN/test-lexer-host"):$(grep -c -E '^test refs::repair::' "$RUN/test-lexer-$I686")" "0:0"
  check "the repair set ran $REPAIR_TESTS repair tests on each target" sub 'same "$(grep -c -E "^test refs::repair::.* ok$" "$RUN/test-repair-host"):$(grep -c -E "^test refs::repair::.* ok$" "$RUN/test-repair-$I686")" "$REPAIR_TESTS:$REPAIR_TESTS"'
  fixture "$RUN/ctl-tests" 'test result: FAILED. 159 passed; 1 failed; 0 ignored\n'
  accept "the same test-result reading refuses a planted output with one failed" not grep -q -E "^test result: ok\. $CALC_TESTS passed; 0 failed" "$RUN/ctl-tests"
}

# comparison_run: calc-survey --compare over the corpus, byte for byte
# against specs/0064 P3's record.
comparison_run() {
  note "## the comparison against $REC_COMPARE, byte for byte"
  SHOW="find <corpus> -maxdepth 1 -type f | wc -l"
  run "$RUN/corpus-files" bash -c 'find "$1" -maxdepth 1 -type f | wc -l' _ "$CORPUS"
  SHOW="find <corpus> -maxdepth 1 -type f -regextype posix-extended -regex '.*/[0-9a-f]{12}\\.(xlsx|xlsm|xltx)' | wc -l"
  run "$RUN/corpus-books" bash -c 'find "$1" -maxdepth 1 -type f -regextype posix-extended -regex ".*/[0-9a-f]{12}\\.(xlsx|xlsm|xltx)" | wc -l' _ "$CORPUS"
  check "the corpus directory directly holds $WANT_BOOKS files, each named as a corpus workbook" same "$(tr -d ' ' <"$RUN/corpus-files"):$(tr -d ' ' <"$RUN/corpus-books")" "$WANT_BOOKS:$WANT_BOOKS"
  check "the record $REC_COMPARE at HEAD has the sha256 $REC_COMPARE_SHA" same "$(git show "HEAD:$REC_COMPARE" | sha256sum | cut -d' ' -f1)" "$REC_COMPARE_SHA"
  SHOW="CARGO_TARGET_DIR=<target-root>/main cargo build --locked --release -p calc-survey"
  run "$RUN/build-compare" env CARGO_TARGET_DIR="$TR/main" cargo build --locked --release -p calc-survey
  check "the calc-survey release build exits 0" same "$RC" 0
  echo "\$ <target-root>/main/release/calc-survey --compare <corpus> (stdout to <run>/compare.txt, not printed here; stderr below)"
  "$TR/main/release/calc-survey" --compare "$CORPUS" >"$RUN/compare.txt" 2>"$RUN/compare.err"
  local rc=$?
  cat "$RUN/compare.err"
  note "comparison exit status: $rc; compare.txt: $(wc -l <"$RUN/compare.txt" | tr -d ' ') lines; sha256 $(sha256sum <"$RUN/compare.txt" | cut -d' ' -f1)"
  check "the comparison exits 0 with nothing on stderr" same "$rc:$(bytes_of "$RUN/compare.err")" "0:0"
  check "compare.txt is byte for byte the record's (cmp exit 0)" cmp -s "$RUN/compare.txt" "$REC_COMPARE"
  sed '1s/[0-9]$/X/' "$RUN/compare.txt" >"$RUN/ctl-compare.txt"
  accept "the same cmp refuses a planted copy with its first line changed (and the copy is not empty)" sub '[ -s "$RUN/ctl-compare.txt" ] && not cmp -s "$RUN/ctl-compare.txt" "$REC_COMPARE"'
}

# The harness's lines: a workbook id, total or summary, a key and a count
# (yes or no for a summary); a finding line "finding", an id, a run kind
# (a or b), a check and a count; a control line "control", its number, a
# fixed key, yes or no. Nothing else (ruling S 8).
harness_bad() {
  awk -F'\t' '
    $1 == "finding" { if (NF != 5 || $2 !~ /^[0-9a-f]{12}$/ || $3 !~ /^(a|b)$/ || $4 !~ /^[a-z_]+$/ || $5 !~ /^[0-9]+$/) print "finding"; next }
    $1 == "control" { if (NF != 4 || $2 !~ /^(1|2|3)$/ || $3 !~ /^[a-z0-9_]+$/ || $4 !~ /^(yes|no)$/) print "control"; next }
    {
      if (NF != 3) { print "fields"; next }
      if ($1 !~ /^([0-9a-f]{12}|total|summary)$/) { print "first"; next }
      if ($2 !~ /^[a-z0-9_]+([.][a-z0-9_]+)*$/) { print "key"; next }
      if ($1 == "summary") { if ($3 !~ /^([0-9]+|yes|no)$/) print "summary"; next }
      if ($3 !~ /^[0-9]+$/) print "count"
    }' "$1" | wc -l | tr -d ' '
}

# lo_copy <label> <in dir> <file> <copy>: LibreOffice by the pinned image's
# macro (ruling S 5): the file opened from <in dir>, mounted read only,
# recalculated and stored as <copy> in the copies directory; no network.
# Prints one line: the label, the exit status, whether the copy was
# written, and how many stderr lines are not the allowed javaldx line.
# Sets LO_OK to 1 when the status is 0, the copy is written and stderr
# holds no other line; a run that times out is killed and its container
# removed by name, as lo-check.sh does.
LO_N=0
lo_copy() {
  local label=$1 indir=$2 base=$3 copy=$4 rc name other written
  LO_N=$((LO_N + 1))
  name=emend-lo-m11c-$$-$LO_N
  timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id \
    -v "$indir":/in:ro -v "$SCR/copies":/out "$LO_IMAGE_ID" \
    "macro:///Standard.Corpus.Convert(\"/in/$base\",\"/out/$copy\",\"Calc MS Excel 2007 XML\",\"\")" \
    </dev/null >"$W/lo-$LO_N.out" 2>"$W/lo-$LO_N.err" 3>&-
  rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -ge 128 ]; then
    podman rm -f --time 0 "$name" </dev/null >"$W/lo-$LO_N.rm" 2>&1 3>&-
  fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$W/lo-$LO_N.err" | grep -c .)
  if [ -s "$SCR/copies/$copy" ]; then written=yes; else written=no; fi
  note "lo: $label: exit $rc; copy written: $written; stderr lines other than the javaldx line: $other; stdout lines: $(wc -l <"$W/lo-$LO_N.out" | tr -d ' ')"
  LO_OK=0
  if [ "$rc" = 0 ] && [ "$written" = yes ] && [ "$other" = 0 ]; then LO_OK=1; fi
}

# harness: ruling Y 7, both passes of the recalculation harness with
# LibreOffice, as P4b's driver ran them (records/logs/m11p5-p4b), and the
# outputs compared with that record byte for byte: a line that differs is
# a finding. The release build of calc-survey is comparison_run's.
harness() {
  mkdir -p "$W" "$SCR/copies" "$SCR/controls" "$SCR/open" || { bad "the work and scratch directories were made"; return; }
  note "## the harness, first pass (specs/0065 rulings R 4, R 5, S 1 to S 4, S 8 and Y 3)"
  echo "\$ <target-root>/main/release/calc-survey --recalc-harness <corpus> <run>/scratch (stdout to <run>/harness.txt, not printed here; stderr below)"
  "$TR/main/release/calc-survey" --recalc-harness "$CORPUS" "$SCR" >"$HARNOUT" 2>"$W/harness.err"
  local rc=$?
  cat "$W/harness.err"
  note "harness exit status: $rc; harness.txt: $(wc -l <"$HARNOUT" | tr -d ' ') lines; sha256 $(sha256sum <"$HARNOUT" | cut -d' ' -f1)"
  check "the first pass exits 0 with nothing on stderr" same "$rc:$(wc -c <"$W/harness.err" | tr -d ' ')" "0:0"
  check "every line of harness.txt is an allowed line: ids, run kinds, keys, counts, booleans (count of others 0; ruling S 8)" same "$(harness_bad "$HARNOUT")" 0
  printf '0123456789ab\tharness.a.runs\t1\nfinding\t0123456789ab\ta\tsheet\t1\nfinding\tSheet1\ta\tsheet\t1\n0123456789ab\tB7\t1\n' >"$RUN/ctl-harness.txt"
  accept "of four planted lines, the finding naming a sheet and the line with a cell for a key are refused (2)" same "$(harness_bad "$RUN/ctl-harness.txt")" 2
  note "the first pass's summary lines:"
  grep '^summary	' "$HARNOUT" | sed 's/^/#   /'
  check "the first pass read $WANT_BOOKS workbooks, wrote its manifest and is whole" same "$(summary "$HARNOUT" workbooks):$(summary "$HARNOUT" manifest_written):$(summary "$HARNOUT" whole)" "$WANT_BOOKS:yes:yes"
  note "the first pass's totals that are not 0 (ruling R 5: by run kind and by producer):"
  awk -F'\t' '$1 == "total" && $3 != 0' "$HARNOUT" | sed 's/^/#   /'
  local runs_a runs_b runs outs lines
  runs_a=$(total "$HARNOUT" harness.a.runs); runs_b=$(total "$HARNOUT" harness.b.runs)
  runs=$((runs_a + runs_b))
  outs=$(find "$SCR/out" -maxdepth 1 -type f -name '*.xlsx' 2>/dev/null | wc -l | tr -d ' ')
  lines=$(grep -c '^run	' "$SCR/manifest.tsv")
  note "runs: a $runs_a, b $runs_b; outputs written $outs; manifest run lines $lines"
  check "each run but one whose write failed wrote one output and one manifest run line" same "$outs:$lines" "$(( runs - $(total "$HARNOUT" harness.a.write_fails) - $(total "$HARNOUT" harness.b.write_fails) )):$(( runs - $(total "$HARNOUT" harness.a.write_fails) - $(total "$HARNOUT" harness.b.write_fails) ))"
  check "the workbooks with no cell to edit, with a run a, with no graph and unreadable make all $WANT_BOOKS" same "$(( $(total "$HARNOUT" harness.no_cell) + runs_a + $(total "$HARNOUT" harness.graph.too_many_edges) + $(total "$HARNOUT" harness.unreadable) ))" "$WANT_BOOKS"
  local f
  while IFS=$'\t' read -r _ id kind chk n; do
    finding "the first pass: workbook $id, run $kind, check $chk failed ($n)"
  done < <(grep '^finding	' "$HARNOUT")
  note "the first pass's findings: $(grep -c '^finding	' "$HARNOUT")"
  record_cmp "$HARNOUT" "$REC_HARNESS" "$REC_HARNESS_SHA" "the first pass's output harness.txt (ruling Y 3: its counts unchanged)"

  note "## the controls (ruling R 7)"
  local i=0 c
  for c in $CONTROLS; do
    i=$((i + 1))
    cp "$REPO/$c" "$SCR/controls/control-$i.xlsx"
  done
  mkdir -p "$W/gen"
  SHOW="<target-root>/main/release/calc-survey --recalc-controls <run>/work/gen"
  run "$W/gen.txt" "$TR/main/release/calc-survey" --recalc-controls "$W/gen"
  check "the generator writes the three controls the same bytes as the committed ones (rulings S 9 and U 4)" sub 'same "$RC" 0 && cmp -s "$W/gen/control-1.xlsx" "$SCR/controls/control-1.xlsx" && cmp -s "$W/gen/control-2.xlsx" "$SCR/controls/control-2.xlsx" && cmp -s "$W/gen/control-3.xlsx" "$SCR/controls/control-3.xlsx"'
  cp "$W/gen/control-3-out.xlsx" "$W/gen/control-3.tsv" "$SCR/controls/"
  note "control 3's run (ruling U 5): its output and manifest copied from the generator into <run>/scratch/controls; written cells by sheet position: $(cut -f2 "$SCR/controls/control-3.tsv" | sort | uniq -c | tr -s ' ' | tr '\n' ';')"

  note "## LibreOffice: the plan (ruling R 9), printed before the first container command"
  note "plan: rootless podman, no elevation; the image by its id $LO_IMAGE_ID, digest $LO_DIGEST (records/libreoffice-2026-09-15.md)"
  note "plan: each container runs with --network=none and --userns=keep-id, its input directory mounted read only at /in (the corpus for an unedited input, <run>/scratch/out for an output, <run>/scratch/controls for a control) and <run>/scratch/copies at /out"
  note "plan: the image's macro Standard.Corpus.Convert loads the file (the profile recalculates an xlsx on load, OOXMLRecalcMode 0), calls calculateAll, stores the copy with the filter Calc MS Excel 2007 XML, and quits; each run under timeout $LO_TIMEOUT_S s, a run that times out killed and its container removed by name; none run again (ruling S 7)"
  note "plan: then the open check of scripts/lo-check.sh on each output (ruling R 8), with the same image"
  SHOW="podman --version"
  run "$W/podman-version" podman --version
  SHOW="podman image inspect --format '{{.Id}}|{{.Digest}}' $LO_IMAGE_ID"
  run "$W/image" podman image inspect --format '{{.Id}}|{{.Digest}}' "$LO_IMAGE_ID"
  check "the image is the pinned one, by id and digest" same "$(cat "$W/image")" "$LO_IMAGE_ID|$LO_DIGEST"

  note "## LibreOffice on the controls, the outputs and the unedited inputs (rulings R 6, R 7, S 5 and S 7)"
  local fails=0 conv=0 base id stem
  local -a found
  for i in 1 2; do
    lo_copy "control-$i" "$SCR/controls" "control-$i.xlsx" "control-$i.xlsx"
    conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); finding "LibreOffice on control-$i did not write a clean copy"; }
  done
  for f in $(find "$SCR/out" -maxdepth 1 -type f -name '*.xlsx' | sort); do
    base=$(basename "$f"); stem=${base%.xlsx}
    lo_copy "$stem" "$SCR/out" "$base" "$base"
    conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); finding "LibreOffice on the output $stem did not write a clean copy (ruling S 7)"; }
  done
  for id in $(grep -E '^[0-9a-f]{12}	harness\.a\.runs	' "$HARNOUT" | cut -f1 | sort -u); do
    mapfile -t found < <(find "$CORPUS" -maxdepth 1 -type f -name "$id.*")
    if [ "${#found[@]}" != 1 ]; then
      bad "the input of $id is one corpus file"; continue
    fi
    lo_copy "$id-input" "$CORPUS" "$(basename "${found[0]}")" "$id-input.xlsx"
    conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); finding "LibreOffice on the unedited input of $id did not write a clean copy (ruling S 7)"; }
  done
  note "LibreOffice runs: $conv; not clean: $fails"
  lo_copy "control-3-out" "$SCR/controls" "control-3-out.xlsx" "control-3-out.xlsx"
  conv=$((conv + 1)); [ "$LO_OK" = 1 ] || { fails=$((fails + 1)); note "LibreOffice on control 3's output did not write a clean copy (ruling U 6: it gates nothing)"; }
  note "LibreOffice runs with control 3's: $conv"
  check "LibreOffice ran 3 controls, each output and each input with a run ($((3 + outs + runs_a)))" same "$conv" "$((3 + outs + runs_a))"

  note "## the harness, second pass (rulings R 6, R 7, S 5 to S 7)"
  echo "\$ <target-root>/main/release/calc-survey --recalc-compare <run>/scratch (stdout to <run>/lo.txt, not printed here; stderr below)"
  "$TR/main/release/calc-survey" --recalc-compare "$SCR" >"$LOOUT" 2>"$W/lo.err"
  rc=$?
  cat "$W/lo.err"
  note "second pass exit status: $rc; lo.txt: $(wc -l <"$LOOUT" | tr -d ' ') lines; sha256 $(sha256sum <"$LOOUT" | cut -d' ' -f1)"
  check "the second pass printed nothing on stderr" same "$(wc -c <"$W/lo.err" | tr -d ' ')" 0
  check "every line of lo.txt is an allowed line (count of others 0; ruling S 8)" same "$(harness_bad "$LOOUT")" 0
  note "the controls:"
  grep '^control	' "$LOOUT" | sed 's/^/#   /'
  if same "$(grep -c -E '^control	[12]	(input_caches_999|copy_holds_6)	yes$' "$LOOUT")" 4 && same "$rc" 0; then
    ok "both controls: the input caches 999 at B1 and LibreOffice's copy holds 6 (ruling R 7)"
  else
    bad "both controls: the input caches 999 at B1 and LibreOffice's copy holds 6 (ruling R 7)"
    finding "a control failed: the second proof counts for nothing (rulings R 7 and S 5)"
  fi
  note "the second pass's summary lines:"
  grep '^summary	' "$LOOUT" | sed 's/^/#   /'
  note "the second pass's totals that are not 0 (by run kind and by producer):"
  awk -F'\t' '$1 == "total" && $3 != 0' "$LOOUT" | sed 's/^/#   /'
  check "the second pass read every run of the manifest" same "$(summary "$LOOUT" runs)" "$lines"
  note "## the split of each new difference (rulings T 3 to T 7)"
  local k split_sum
  for k in a b; do
    split_sum=$(( $(total "$LOOUT" lo.$k.split.reads) + $(total "$LOOUT" lo.$k.split.own) + $(total "$LOOUT" lo.$k.split.unevaluated) + $(total "$LOOUT" lo.$k.split.copy_unloaded) ))
    note "run $k: differ.new $(total "$LOOUT" lo.$k.differ.new): reads $(total "$LOOUT" lo.$k.split.reads), own $(total "$LOOUT" lo.$k.split.own), unevaluated $(total "$LOOUT" lo.$k.split.unevaluated), copy not loaded $(total "$LOOUT" lo.$k.split.copy_unloaded); of own, no function $(total "$LOOUT" lo.$k.split.own.no_function)"
    check "run $k: every new difference is split once (reads + own + unevaluated + copy not loaded = differ.new; ruling T 6)" same "$split_sum" "$(total "$LOOUT" lo.$k.differ.new)"
  done
  note "ruling U 2: own is not reliable for a formula that subtracts (the copy's operands are rounded to 15 digits); no STOP on it"
  note "## under each new difference (ruling U 7; a cell counts under each key that holds)"
  for k in a b; do
    note "run $k: under.none $(total "$LOOUT" lo.$k.under.none), under.not_written_differ $(total "$LOOUT" lo.$k.under.not_written_differ), under.no_graph $(total "$LOOUT" lo.$k.under.no_graph); under a function: $(awk -F'\t' -v k="lo.$k.under.fn." '$1 == "total" && index($2, k) == 1 { printf "%s %s; ", substr($2, length(k) + 1), $3 }' "$LOOUT")"
  done
  note "## control 3 (rulings U 4 to U 6; a measurement that gates nothing; fictional, so its values are printed, ruling U 9)"
  note "$(grep -E '^control	3	' "$LOOUT")"
  awk -F'\t' '$1 == "total" && $2 ~ /^control3[.]/' "$LOOUT" | sed 's/^/#   /'
  local form
  for form in pmt number; do
    if [ "$(total "$LOOUT" control3.$form.differ)" = 0 ]; then
      ok "control 3's $form form: 0 cells differ (rulings V 6 and W 5)"
    else
      finding "control 3's $form form: $(total "$LOOUT" control3.$form.differ) cells differ (rulings V 6 and W 5)"
    fi
  done
  if [ -s "$SCR/control-3-values.tsv" ]; then
    note "control 3's values, each written cell and each cell near 0 (<run>/scratch/control-3-values.tsv, $(wc -l <"$SCR/control-3-values.tsv" | tr -d ' ') lines):"
    sed 's/^/#   /' "$SCR/control-3-values.tsv"
  else
    note "control 3's values: not written"
  fi
  note "the second pass's finding lines (P4b's record holds one, closed by ruling V 7; ruling X 2):"
  grep '^finding	' "$LOOUT" | sed 's/^/#   /'
  check "the second pass's finding lines are exactly the record's one: $KNOWN_LO_FINDING" same "$(grep '^finding	' "$LOOUT")" "$KNOWN_LO_FINDING"
  record_cmp "$LOOUT" "$REC_LO" "$REC_LO_SHA" "the second pass's output lo.txt"
  if [ -s "$SCR/control-3-values.tsv" ]; then
    record_cmp "$SCR/control-3-values.tsv" "$REC_C3" "$REC_C3_SHA" "control 3's values (<run>/scratch/control-3-values.tsv; the record's control-3-values.txt)"
  else
    finding "control 3's values were not written"
  fi

  note "## the open check on each output (ruling R 8)"
  # shellcheck disable=SC1091
  . "$REPO/scripts/lo-check.sh"
  LO_IMAGE=$LO_IMAGE_ID
  LO_TIMEOUT=$LO_TIMEOUT_S
  local okc=0 failc=0 errc=0 orc
  for f in $(find "$SCR/out" -maxdepth 1 -type f -name '*.xlsx' | sort); do
    base=$(basename "$f"); stem=${base%.xlsx}
    lo_check "$f" "$SCR/open/$stem" "$SCR/open/$stem.reason" "$f"
    orc=$?
    case "$orc" in
      0) okc=$((okc + 1)); note "open: $stem: ok" ;;
      1) failc=$((failc + 1)); note "open: $stem: fail: $(cat "$SCR/open/$stem.reason")"; finding "the output $stem failed the open check" ;;
      *) errc=$((errc + 1)); note "open: $stem: error: $(cat "$SCR/open/$stem.reason")"; finding "the open check of the output $stem did not run" ;;
    esac
  done
  note "the open check: ok $okc, fail $failc, error $errc"
  check "the open check ran on each output ($outs)" same "$((okc + failc + errc))" "$outs"
}

# record_cmp <file> <record> <record sha256> <what>: the record at HEAD has
# its sha256 and the file is its bytes (cmp); each line that differs is
# printed (< the record's, > this run's) and the difference is a finding
# (specs/0065 ruling Z 4).
record_cmp() {
  local f=$1 rec=$2 sha=$3 what=$4
  note "$what: sha256 $(sha256sum <"$f" | cut -d' ' -f1); $(wc -l <"$f" | tr -d ' ') lines"
  check "the record $rec at HEAD has the sha256 $sha" same "$(git show "HEAD:$rec" | sha256sum | cut -d' ' -f1)" "$sha"
  if cmp -s "$f" "$rec"; then
    ok "$what is byte for byte $rec (cmp exit 0)"
  else
    diff "$rec" "$f" | grep -E '^[<>]' | sed 's/^/#   /'
    finding "$what differs from $rec in $(diff "$rec" "$f" | grep -c -E '^[<>]') lines (specs/0065 ruling Z 4)"
  fi
  sed '1s/[0-9]$/X/' "$f" >"$f.ctl"
  accept "the same cmp refuses a planted copy of it with its first line's last digit changed (and the copy is not empty)" sub '[ -s "$f.ctl" ] && not cmp -s "$f.ctl" "$rec"'
}

# The readers of a `size -A` output: the Total line's figure and the count
# of symbol or debug sections (0 when stripped).
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
unstripped_of() { grep -c -E '^\.(symtab|strtab|debug_[a-z_]+)[[:space:]]' "$1"; }
# budget_run: the core's budget probe as specs/0060 measured it, for i686.
budget_run() {
  note "## the core's budget probe (as specs/0060 measured it) for $I686"
  local b label bin feat f zip=x fmt=x
  for b in "zipxml probe-zip-xml xml" "format probe-emend-format-write-xml emend,xml"; do
    set -- $b; label=$1; bin=$2; feat=$3
    SHOW="CARGO_TARGET_DIR=<target-root>/size cargo build --locked -p size-probe --bin $bin --features $feat --profile size --target $I686"
    run "$RUN/build-$label" env CARGO_TARGET_DIR="$TR/size" cargo build --locked -p size-probe --bin "$bin" --features "$feat" --profile size --target "$I686"
    check "the $label build exits 0 with no warning" sub 'same "$RC" 0 && same "$(grep -c -E "^warning" "$RUN/build-$label")" 0'
    SHOW="size -A <target-root>/size/$I686/size/$bin"
    run "$RUN/size-$label" size -A "$TR/size/$I686/size/$bin"
    f="$RUN/size-$label"
    check "the $label figure was read (digits) and the binary is stripped" sub 'digits "$(total_of "$f")" && same "$(unstripped_of "$f")" 0'
    if [ "$label" = zipxml ]; then zip=$(total_of "$f"); else fmt=$(total_of "$f"); fi
  done
  fixture "$RUN/ctl-size" 'x  :\nsection   size   addr\n.text   10   0\n.symtab   5   0\nTotal   12345\n'
  accept "the readers take exactly 12345 and one symbol section from a planted size output" same "$(total_of "$RUN/ctl-size") $(unstripped_of "$RUN/ctl-size")" "12345 1"
  if digits "$zip" && digits "$fmt"; then
    note "the budget: probe-emend-format-write-xml $fmt - probe-zip-xml $zip = $((fmt - zip))"
    check "the core's budget is $BUDGET_WANT" same "$((fmt - zip))" "$BUDGET_WANT"
  else
    bad "the core's budget was read"
  fi
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  note "## HEAD and the tree at the start"
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is the close-out code commit (ruling Z 2)" same "$(git log -1 --format=%s HEAD)" "$SUBJ_CODE"
  check "HEAD's parent is the close-out doc commit ${DOC_FULL:0:7} (ruling Z 1)" sub 'same "$(git rev-parse HEAD^)" "$DOC_FULL" && same "$(git log -1 --format=%s "$DOC_FULL")" "$SUBJ_DOC"'
  run "$RUN/code-files" git diff --name-only "HEAD^" HEAD
  check "the code commit holds exactly: $CODE_FILES (calc-survey alone; ruling Z 2)" same "$(names "$RUN/code-files")" "$CODE_FILES"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  remote_check "$BASE_FULL" "$TAGS_NOW"
  ancestor_check "$head"
  range_check "$head"
  gn_check "$DOC_FULL"
  messages_check "$head"
  home_check "$head"
  identity_check "$head"
  privacy_check "$head"
  if free_check; then
    gate_run
    tests_run
    comparison_run
    budget_run
    harness
  else
    note "stopped before building: the gate did not run"
  fi
  visibility_check
  ltags_check
  email_self
  note "## the tree at the end"
  run "$RUN/status" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status")" 0
  fixture "$RUN/ctl-status" ' M ROADMAP.md\n'
  accept "the same reading of a planted status line gives exactly 14 bytes, and of a missing file 'missing'" \
    sub 'same "$(bytes_of "$RUN/ctl-status")" 14 && same "$(bytes_of "$RUN/ctl-nosuch")" missing'
  check "HEAD did not move during the run" same "$(git rev-parse HEAD)" "$head"
  guard_controls
  null_scan
  log_home_check
}

post() {
  env_check
  local head
  head=$(git rev-parse --verify "$ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  run "$RUN/head" git log -1 --format='%H %s' "$head"
  check "the pushed head is the local HEAD" same "$head" "$(git rev-parse HEAD)"
  check "the pushed head is the close-out code commit" same "$(git log -1 --format=%s "$head")" "$SUBJ_CODE"
  remote_check "$head" "$TAGS_NOW"
  ltags_check
  range_check "$head"
  messages_check "$head"
  home_check "$head"
  privacy_check "$head"
  clock_offset
  note "## the two workflow runs of the pushed head"
  gh_run_check ci "$head"
  gh_run_check msrv "$head"
  fixture "$RUN/ctl-view.json" '{"conclusion":"failure","event":"push","headSha":"%s","jobs":[{"conclusion":"failure","name":"x","status":"completed"}],"name":"ci","status":"completed"}\n' "$head"
  jread conclusion "$RUN/ctl-view.json"
  accept "the conclusion reader reads the planted failure as exactly failure" same "$JV" failure
  jread badjobs "$RUN/ctl-view.json"
  accept "the job reader counts exactly 1 job of the planted fixture not completed with success" same "$JV" 1
  printf '[]\n' >"$RUN/ctl-list-empty.json"
  check "the fixture ctl-list-empty.json was written as meant" cmp -s "$RUN/ctl-list-empty.json" <(printf '[]\n')
  python3 -I -B -c "$JSONPY" id "$RUN/ctl-list-empty.json" >"$RUN/ctl-id-out" 2>"$RUN/ctl-id-err"
  local idrc=$?
  accept "the id reader exits non-zero on a planted empty run list, prints nothing, and says why on stderr" \
    sub 'not same "$idrc" 0 && same "$(wc -c <"$RUN/ctl-id-out" | tr -d " ")" 0 && same "$(cat "$RUN/ctl-id-err")" "expected one run, found 0"'
  guard_controls
  null_scan
  log_home_check
}

# clock_offset: the local clock against the Date header of GitHub's API,
# three samples, each between two local readings (specs/0059 ruling E). The
# response itself is saved, not printed.
clock_offset() {
  note "## the local clock against GitHub's (specs/0059 ruling E), before the workflow runs are read"
  local i lb la d gs
  for i in 1 2 3; do
    lb=$(date -u +%s.%N)
    gh api -i /rate_limit >"$RUN/rate-limit-$i" 2>&1
    RC=$?
    la=$(date -u +%s.%N)
    check "gh api -i /rate_limit, sample $i, exits 0" same "$RC" 0
    d=$(grep -i -m 1 '^date:' "$RUN/rate-limit-$i" | cut -d' ' -f2- | tr -d '\r')
    gs=$(date -u -d "$d" +%s 2>/dev/null)
    check "sample $i's Date header was read (digits)" digits "${gs:-x}"
    note "sample $i: local_before=$lb local_after=$la github=${gs:-none} ($d) github_minus_local_after=$(awk -v g="${gs:-0}" -v l="$la" 'BEGIN { printf "%.1f", g - l }')"
  done
}

main() {
  header "$@"
  "$MODE"
  note "## summary"
  note "checks and controls as expected: $OKS"
  note "checks and controls not as expected: $FAILS"
  note "FINDING lines: $FINDINGS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ] || rc=1
  [ "$MODE" = pre ] && remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$CORPUS#<corpus>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main "$@"; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
rc=${PIPESTATUS[0]}
# The whole log, its last lines included (specs/0063 ruling W 6): the home
# directory followed by /, and each of the two patterns.
homes=$(grep -c -F "$HOME/" "$RUN/$MODE.log")
homes1=$(grep -c -E "$HOMEPAT" "$RUN/$MODE.log")
homes2=$(grep -c -E "$HOMEPAT2" "$RUN/$MODE.log")
echo "# home paths in the whole log above (the home directory followed by /; the first pattern; the second): $homes; $homes1; $homes2" >>"$RUN/$MODE.log"
[ "$homes:$homes1:$homes2" = "0:0:0" ] || rc=1
exit "$rc"
