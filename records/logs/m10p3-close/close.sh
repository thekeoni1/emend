#!/usr/bin/env bash
# Milestone 10 part 3 close-out (specs/0056-reference-repair-sheets.md,
# planning's ruling I; planning's close-out brief of 2026-12-09), built from
# Milestone 10 part 2's close script as run (sha256 368e9c62...), following
# specs/0054 ruling F and specs/0055 rulings K 4 and K 5, without the
# LibreOffice comparison (ruling I 4): it runs no container. Pre and post
# modes. It pushes nothing and changes nothing in the repository: it reads
# <repo> and the remote, and writes only under <phase>. The push is not in
# this script.
#
# Usage: bash <phase>/scripts/close.sh pre [<run dir name>]
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# Where it runs: from any current directory. It changes to <repo>
# (<home>/emend) itself and writes its log, named for the mode, into <run>,
# the run directory under <phase> whose name is given: for pre, "pre" (the
# logged run) or "dry" and a number (a dry run); for post, "post" or "post"
# and a number. <run> must not exist (each directory is written once). The
# pre mode builds into <run>/target, so each run has its own cargo target.
#
# Before it creates <run> it checks with command -v that every external
# tool the mode calls exists, and refuses to start if one is missing or the
# list is empty (specs/0051 ruling L 2). JSON is read by python3 -I -B from
# the saved files; a reader that exits non-zero is a check not as expected.
# No command's stderr is thrown away: each goes into its output file and
# the log. A summary is always printed.
#
# The pre mode covers (planning's brief): HEAD's subject; the range
# eb6d4c2..HEAD as an exact list of 26 commits, its count printed and
# checked; each message (non-ASCII, trailers, U+2014) and tree (U+2014);
# each commit's author and committer identity against eb6d4c2's, git's
# output piped straight into sha256sum with no command substitution holding
# the NUL separators (specs/0054 ruling F 1); the close-out doc commit (rule
# GN); ruling I 1's commit names tools/ref-survey/src/lo.rs alone and
# changes comment lines alone; ruling I 2 and I 3's commit names README.md
# and the P3 record's README and check file alone and changes one line of
# the check file; the privacy scan over the whole range, 0 findings; the
# gate at HEAD on both targets; cargo doc in five feature sets (none, refs,
# rowcol, refs and rowcol, all); the format probe 989480 and the budget
# 456264 checked, the refs probe and the repair's cost printed; the email
# pattern of scripts/privacy.sh over this script's own text; the remote
# (main at eb6d4c2, the three tags); the tree clean at the start and the
# end; no output of the run holds bash's warning that a command substitution
# dropped a NUL byte. This script runs no msrv check, so it has no msrv
# description (ruling K 5).
#
# The post mode covers: the pushed head is HEAD; the remote's main is it
# and the tags are the three; the range eb6d4c2..<pushed head>, its count
# checked against 26 (specs/0054 ruling F 3) and its list exact; the privacy
# scan over it; the two workflow runs of the pushed head.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <run>, <phase>,
# <repo> and <home> stand in for the paths.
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
TOOLS_COMMON="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head xargs date cmp basename awk"
TOOLS_PRE="$TOOLS_COMMON cp env bash cargo rustc size ls"
TOOLS_POST="$TOOLS_COMMON gh python3"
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
readonly PHASE=$HOME/.cache/emend-build/m10p3-close
readonly RUN=$PHASE/$DIR
[ ! -e "$RUN" ] || { echo "the run directory $DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE_FULL=eb6d4c298ad5c73c99b57b269a5f507c773f38af
# The at sign kept apart, so that this script's own text holds no string the
# email pattern matches (the close-out brief; the check runs over this
# script): the trailer and the identity control's planted address are
# assembled with it.
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly TAGS_NOW="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 "
readonly SUBJ_DOC="M10 part 3 close-out: commit planning docs (0056 ruling H, P3 verification, ruling I; ROADMAP)"
readonly SUBJ_KA="M10 part 3 close-out: ruling I 1, kind_qualifier_lo_absent's documentation"
readonly SUBJ_KB="M10 part 3 close-out: rulings I 2 and I 3, the README's comparison and <home>"
readonly WANT_LIST="797163c 025f396 2004cec eef5f96 0597d12 a75cfe1 127f321 093b745 be8b540 4c20ba0 86590a1 b90e2f8 7e0a7ea 63a5d3d ab05c0c d1fb239 d776e33 ef1b1c0 5e67d63 3e469d3 034921a 2e1090a 6994fb0 c833a09 3d94bf4 6062613 "
readonly WANT_COUNT=26
readonly CHECK_FILE=records/logs/m10p3-p3/independent-check-1.md
readonly I686=i686-unknown-linux-musl
readonly WANT_PROBE=989480
readonly WANT_BUDGET=456264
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
FINDINGS=0
note() { echo "# $*"; }
ok() { note "$1: as-expected"; }
bad() { note "$1: no"; FAILS=$((FAILS + 1)); }
check() { local d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }
accept() { local d=$1; shift; if "$@"; then ok "control: $d"; else bad "control: $d"; fi; }
not() { ! "$@"; }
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
# trailers_ok <file>: exactly one Co-Authored-By line, it is the last line
# and is the expected one; no Claude-Session line.
trailers_ok() {
  [ "$(grep -c '^Co-Authored-By:' "$1")" = 1 ] &&
    [ "$(grep -c '^Claude-Session:' "$1")" = 0 ] &&
    [ "$(sed -e '/^$/d' "$1" | tail -n 1)" = "$COAUTH" ]
}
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
  check "the fixture $(basename "$f") was written as meant (not empty, bytes equal the format's)" eval '[ -s "$f" ] && cmp -s "$f" <(printf -- "${fx_args[@]}")'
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

header() {
  note "M10 part 3 close-out, $MODE log (specs/0056-reference-repair-sheets.md, ruling I; specs/0055 rulings K 4 and K 5; specs/0054 ruling F)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for <phase>/$DIR, this run's directory"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p3-close, the phase's directory"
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
  [ "$MODE" = pre ] && note "kept on disk under <run>, never committed: target/"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

# keep_count <pattern>: the processes whose whole command line matches the
# anchored pattern, or "error" when pgrep fails (exit 2 or more).
keep_count() {
  local n rc
  n=$(pgrep -fc -- "$1" </dev/null)
  rc=$?
  if [ "$rc" -le 1 ]; then printf '%s' "$n"; else printf error; fi
}
prop_shared() { [ "$1" = shared ]; }
keep_one() { [ "$1" = 1 ]; }

env_check() {
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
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
    eval 'same "$(cut -f1 "$RUN/ctl-rmain")" 0000000000000000000000000000000000000000 && not same "$(cut -f1 "$RUN/ctl-rmain")" "$want"'
  run "$RUN/rtags" git ls-remote --tags origin
  check "git ls-remote --tags exits 0" same "$RC" 0
  local tn
  tn=$(tag_names "$RUN/rtags")
  check "the remote's tags are exactly: $want_tags" same "$tn" "$want_tags"
  fixture "$RUN/ctl-rtags" 'a\trefs/tags/v0.1.0\nb\trefs/tags/v0.1.1\nc\trefs/tags/v0.1.2\nd\trefs/tags/v0.2.0\nd\trefs/tags/v0.2.0^{}\n'
  accept "a planted list with a fourth tag reads exactly the four names, and the check refuses it" \
    eval 'same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 " && not same "$(tag_names "$RUN/ctl-rtags")" "$want_tags"'
  accept "the same reading of an empty list gives nothing, and the check refuses it" \
    eval 'same "$(tag_names /dev/null)" "" && not same "$(tag_names /dev/null)" "$want_tags"'
}

# range_check <tip>: the list, the count (printed and checked against
# WANT_COUNT, specs/0054 ruling F 3), the exact list, the straight line.
range_check() {
  note "## the range eb6d4c2..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  check "the commit count was read (digits)" digits "$RCOUNT"
  note "the range's commit count: $RCOUNT"
  check "the range holds exactly $WANT_COUNT commits" same "$RCOUNT" "$WANT_COUNT"
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is exactly, in order: $WANT_LIST" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1" | tr '\n' ' ')" "$WANT_LIST"
  accept "the same list check refuses the list with its last commit left out" not same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1^" | tr '\n' ' ')" "$WANT_LIST"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is eb6d4c2" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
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
    check "$s message: one Co-Authored-By line, last, and no Claude-Session line" trailers_ok "$RUN/msg-$s"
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
    eval '[ -s "$RUN/ctl-session" ] && same "$(grep -c "^Co-Authored-By:" "$RUN/ctl-session"):$(grep -c "^Claude-Session:" "$RUN/ctl-session")" 1:1 && not trailers_ok "$RUN/ctl-session"'
  fixture "$RUN/ctl-twoco" 'x\n\n%s\n%s\n' "$COAUTH" "$COAUTH"
  accept "the trailer test refuses a planted message with exactly two Co-Authored-By lines" \
    eval '[ -s "$RUN/ctl-twoco" ] && same "$(grep -c "^Co-Authored-By:" "$RUN/ctl-twoco")" 2 && not trailers_ok "$RUN/ctl-twoco"'
  fixture "$RUN/ctl-clean" 'x\n\nno dash here\n\n%s\n' "$COAUTH"
  : >"$RUN/ctl-emptymsg"
  accept "the message tests pass a planted clean message and refuse an empty and a missing file" \
    eval 'same "$(nonascii_bytes "$RUN/ctl-clean")" 0 && no_dash "$RUN/ctl-clean" && same "$(nonascii_bytes "$RUN/ctl-emptymsg")" "empty or missing" && not no_dash "$RUN/ctl-emptymsg" && same "$(nonascii_bytes "$RUN/ctl-nosuch")" "empty or missing" && not no_dash "$RUN/ctl-nosuch"'
  fixture "$RUN/ctl-good" 'x\n\n%s\n' "$COAUTH"
  accept "a message ending with the one Co-Authored-By line passes the trailer test" trailers_ok "$RUN/ctl-good"
  fixture "$RUN/ctl-dashmsg" 'x %s y\n\n%s\n' "$EMDASH" "$COAUTH"
  accept "the message test finds U+2014 in a planted message" dash_in_file "$RUN/ctl-dashmsg"
  accept "the no-U+2014 check refuses the same planted message (not empty)" eval '[ -s "$RUN/ctl-dashmsg" ] && not no_dash "$RUN/ctl-dashmsg"'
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
# eb6d4c2's, the last commit on origin's main; compared by hash, never
# printed (the privacy scan checks the identities themselves).
identity_check() {
  note "## each commit's author and committer identity, against eb6d4c2's (compared by sha256 of git's bytes, not printed; specs/0054 ruling F 1)"
  local fmt='%an%x00%ae%x00%cn%x00%ce' base_id c n=0 differ=0
  base_id=$(ident_of log -1 --format="$fmt" "$BASE_FULL")
  check "eb6d4c2's identity was read (a sha256)" eval '[[ "$base_id" =~ ^[0-9a-f]{64}$ ]]'
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    n=$((n + 1))
    if same "$(ident_of log -1 --format="$fmt" "$c")" "$base_id"; then :; else
      differ=$((differ + 1))
      note "identity differs from eb6d4c2's at $(git rev-parse --short=7 "$c")"
    fi
  done
  note "identity: $n commits compared, $differ differ"
  check "every commit of the range ($RCOUNT) was compared, and exactly 0 differ" same "$n:$differ" "$RCOUNT:0"
  check "git wrote nothing to stderr for the real reads (<run>/ident.err is 0 bytes)" same "$(bytes_of "$RUN/ident.err")" 0
  accept "the planted control commit's identity hashes exactly the bytes control NUL <CTL_EMAIL> NUL control NUL <CTL_EMAIL> and git's closing newline (the NULs kept)" \
    same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control\0%s\0control\0%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and that hash differs from the hash of the same fields run together (the NULs dropped)" \
    not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control%scontrol%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and from eb6d4c2's" not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$base_id"
  accept "an unknown commit reads as exactly 'error', never as a hash" same "$(ident_of log -1 --format="$fmt" 0000000000000000000000000000000000000001)" error
  accept "and git's stderr for it went to <run>/ident.err (not empty)" eval '[ -s "$RUN/ident.err" ]'
  note "<run>/ident.err, as written:"
  sed 's/^/#   /' "$RUN/ident.err"
}

# closeout_commits <tip>: the doc commit (rule GN), ruling I 1's commit and
# ruling I 2 and I 3's commit.
closeout_commits() {
  local kb=$1 ka doc
  ka=$(git rev-parse --verify "$kb^1")
  doc=$(git rev-parse --verify "$ka^1")
  check "HEAD's parent is ruling I 1's commit" same "$(git log -1 --format=%s "$ka")" "$SUBJ_KA"
  check "and its parent the close-out doc commit" same "$(git log -1 --format=%s "$doc")" "$SUBJ_DOC"
  check "whose parent is the P3 record commit 6994fb0" same "$(git rev-parse --short=7 "$doc^1")" 6994fb0

  note "## the close-out doc commit: ROADMAP.md and specs/0056 alone, each named with its sha256 (rule GN)"
  run "$RUN/doc-names" git diff --name-only "$doc^1" "$doc"
  check "the doc commit names ROADMAP.md and specs/0056 alone" same "$(names "$RUN/doc-names")" "ROADMAP.md specs/0056-reference-repair-sheets.md "
  run "$RUN/doc-numstat" git diff --numstat "$doc^1" "$doc"
  check "its numstat is the brief's (ROADMAP 1 1, specs/0056 82 1)" same "$(numstat_of "$RUN/doc-numstat" ROADMAP.md)|$(numstat_of "$RUN/doc-numstat" specs/0056-reference-repair-sheets.md)" "1 1|82 1"
  check "the two blobs' sha256 are the brief's" same "$(git show "$doc:ROADMAP.md" | sha256sum | cut -d' ' -f1) $(git show "$doc:specs/0056-reference-repair-sheets.md" | sha256sum | cut -d' ' -f1)" "ae5c331bdfcc4acb01f5c4b86371415fcdf40723bcbbe3f2eea600db30bf8151 94f025a10a7b0d427e5b9b60bd16b4e058ea6ab3deda9033c26c6d45edc3e3f8"
  local f
  for f in ROADMAP.md specs/0056-reference-repair-sheets.md; do
    check "its message names $f with its blob's sha256" gn_ok "$doc" "$f"
  done
  accept "the same check refuses a path the message does not name" not gn_ok "$doc" README.md
  accept "the same reading of a missing list gives 'missing'" same "$(names "$RUN/ctl-nosuch")" missing

  note "## ruling I 1's commit: tools/ref-survey/src/lo.rs alone (where compare_with and its documentation live), comment lines alone"
  run "$RUN/ka-names" git diff --name-only "$doc" "$ka"
  check "the commit names tools/ref-survey/src/lo.rs alone" same "$(names "$RUN/ka-names")" "tools/ref-survey/src/lo.rs "
  SHOW="git diff -U0 <doc commit> <ruling I 1's commit> -- tools/ref-survey/src/lo.rs"
  run "$RUN/ka-diff" git diff -U0 "$doc" "$ka" -- tools/ref-survey/src/lo.rs
  check "every changed line is a comment line (none other)" same "$(comment_lines_not "$RUN/ka-diff")" 0
  check "and some line changed (a + or - line that is not a file header)" eval '[ "$(grep -E "^[-+]" "$RUN/ka-diff" | grep -c -v -E "^(\+\+\+|---) ")" -gt 0 ]'
  fixture "$RUN/ctl-kadiff" '+++ b/x.rs\n-/// old\n+/// new\n+    let x = 1;\n'
  accept "the same count over a planted diff with one changed code line is exactly 1" same "$(comment_lines_not "$RUN/ctl-kadiff")" 1

  note "## ruling I 2 and I 3's commit: README.md, the P3 record's README and its check file alone; one line of the check file"
  run "$RUN/kb-names" git diff --name-only "$ka" "$kb"
  check "the commit names README.md, records/logs/m10p3-p3/README.md and $CHECK_FILE alone" same "$(names "$RUN/kb-names")" "README.md records/logs/m10p3-p3/README.md $CHECK_FILE "
  run "$RUN/kb-numstat" git diff --numstat "$ka" "$kb"
  check "it changes one line of the check file (numstat 1 added, 1 removed)" same "$(numstat_of "$RUN/kb-numstat" "$CHECK_FILE")" "1 1"
  SHOW="git diff -U0 <ruling I 1's commit> <HEAD> -- $CHECK_FILE"
  run "$RUN/kb-check-diff" git diff -U0 "$ka" "$kb" -- "$CHECK_FILE"
  check "the changed line writes the checker's directory with <home> and the new check file holds no /home/ path" eval 'grep -q -F "+I read only the six files in \`<home>/.cache/emend-build/m10p3-p3/check1/\`" "$RUN/kb-check-diff" && not git grep -q -F /home/ "$kb" -- "$CHECK_FILE"'
  SHOW="git diff <ruling I 1's commit> <HEAD> -- README.md"
  run "$RUN/kb-readme" git diff "$ka" "$kb" -- README.md
  fixture "$RUN/ctl-numstat" '2\t1\t%s\n' "$CHECK_FILE"
  accept "the same reading of a planted numstat with two added lines gives exactly '2 1', which the check refuses" \
    eval 'same "$(numstat_of "$RUN/ctl-numstat" "$CHECK_FILE")" "2 1" && not same "$(numstat_of "$RUN/ctl-numstat" "$CHECK_FILE")" "1 1"'
}

privacy_check() {
  note "## the privacy scan over the range (identities, messages, paths and blobs)"
  SHOW="scripts/privacy.sh --range eb6d4c2..$(git rev-parse --short=7 "$1")"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE_FULL..$1"
  check "the privacy scan exits 0" same "$RC" 0
  check "it prints PASS privacy" same "$(tail -n 1 "$RUN/privacy")" "PASS privacy"
  check "it scanned the range's $WANT_COUNT commits with 0 findings" grep -q -E "^privacy: $WANT_COUNT commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<run>/target scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$RUN/target" scripts/check.sh
  check "the gate exits 0" same "$RC" 0
  check "the gate printed PASS for each of its nine steps" same "$(grep -c -E "$PASS_RE" "$RUN/gate")" 9
  fixture "$RUN/ctl-gate" 'PASS host\nPASS i686\nPASS fmt\nFAIL clippy: x\n'
  accept "the same count over a planted output that stopped at clippy is exactly 3" same "$(grep -c -E "$PASS_RE" "$RUN/ctl-gate")" 3
}

doc_run() {
  note "## cargo doc in five feature sets: none, refs, rowcol, refs and rowcol, all"
  local set
  for set in none refs rowcol refs-rowcol all; do
    local -a f=()
    case $set in refs) f=(--features refs) ;; rowcol) f=(--features rowcol) ;; refs-rowcol) f=(--features refs,rowcol) ;; all) f=(--all-features) ;; esac
    SHOW="CARGO_TARGET_DIR=<run>/target RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps ${f[*]}"
    run "$RUN/doc-$set" env CARGO_TARGET_DIR="$RUN/target" RUSTDOCFLAGS='-D warnings' cargo doc --locked -p emend --no-deps "${f[@]}"
    check "cargo doc with feature set $set exits 0" same "$RC" 0
  done
}

size_run() {
  note "## the size figures: the core without refs (the budget) and the repair's cost"
  local b fs rs zx rc0 rc1
  build_size() {
    SHOW="CARGO_TARGET_DIR=<run>/target cargo build --locked -p size-probe --bin $2 --features $3 --profile size --target $I686"
    run "$RUN/build-$1" env CARGO_TARGET_DIR="$RUN/target" cargo build --locked -p size-probe --bin "$2" --features "$3" --profile size --target "$I686"
    check "the $1 build exits 0" same "$RC" 0
    SHOW="size -A <run>/target/$I686/size/$2"
    run "$RUN/size-$1" size -A "$RUN/target/$I686/size/$2"
    check "size -A of the $1 build exits 0" same "$RC" 0
  }
  build_size format probe-emend-format-write-xml emend,xml
  build_size refs probe-emend-refs-write-xml refs
  build_size rowcol probe-emend-rowcol-write-xml rowcol
  build_size rowcol-refs probe-emend-rowcol-write-xml rowcol,refs
  total() { awk '$1 == "Total" { print $2 }' "$RUN/size-$1"; }
  fs=$(total format); rs=$(total refs); rc0=$(total rowcol); rc1=$(total rowcol-refs)
  for b in "format $fs" "refs $rs" "rowcol $rc0" "rowcol-refs $rc1"; do
    # shellcheck disable=SC2086
    set -- $b
    check "the $1 build's section total was read (digits)" digits "${2:-}"
  done
  local sr=records/size-m8p2-2026-11-10-8065795.md
  run "$RUN/zxline" bash -c 'git show "HEAD:$1" | grep -F "| \`probe-zip-xml\` | "' _ "$sr"
  zx=$(awk -F ' [|] ' 'NF == 7 { print $5; exit }' "$RUN/zxline")
  check "the size record's probe-zip-xml figure was read (digits)" digits "$zx"
  fixture "$RUN/ctl-size" 'x  :\nsection   size   addr\n.text   10   0\nTotal   12345\n'
  accept "the same reader takes exactly 12345 from a planted size output" same "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size")" 12345
  : >"$RUN/ctl-size0"
  check "the fixture ctl-size0 was written empty on purpose (exactly 0 bytes)" same "$(bytes_of "$RUN/ctl-size0")" 0
  accept "the same reader over an empty output reads nothing, which the digits check refuses" not digits "$(awk '$1 == "Total" { print $2 }' "$RUN/ctl-size0")"
  if digits "$fs" && digits "$zx" && digits "$rs" && digits "$rc0" && digits "$rc1"; then
    note "the format probe's sections: $fs"
    note "the budget: $fs - $zx = $((fs - zx)), $((458752 - (fs - zx))) under the ceiling 458752"
    note "the refs probe's sections: $rs (the cost of refs, the lexer alone: $((rs - fs)))"
    note "the rowcol probe's sections: $rc0; built with refs, the switch on: $rc1"
    note "the repair's cost (the rowcol probe with refs and the switch on, less the same probe without refs): $((rc1 - rc0)) (printed, not checked: ruling B 6)"
    check "the format probe's sections are $WANT_PROBE" same "$fs" "$WANT_PROBE"
    check "the budget is $WANT_BUDGET" same "$((fs - zx))" "$WANT_BUDGET"
    check "the rowcol probe with refs is larger than without (the repair is linked)" test "$rc1" -gt "$rc0"
  fi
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
  SHOW="grep -r -l -F '<the warning: \"ignored null\" and \" byte\", joined>' <run>"
  run "$PHASE/null-scan-$DIR" grep -r -l -F "$NULWARN" "$RUN"
  check "no output file of the run holds the warning, this log so far included (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$DIR")" "1:0"
  mkdir -p "$RUN/ctl-null"
  fixture "$RUN/ctl-null/warn.txt" 'bash: warning: command substitution: %s in input\n' "$NULWARN"
  accept "the same grep over a planted directory finds the planted warning" grep -r -q -F "$NULWARN" "$RUN/ctl-null"
}

# The tool guard's controls, in both modes.
guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m10p3c)" emend-no-such-tool-m10p3c && not tools_missing emend-no-such-tool-m10p3c >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
  # shellcheck disable=SC2086
  accept "this mode's tool list is not empty ($(echo $TOOLS | wc -w | tr -d ' ') tools) and the guard passes it" \
    eval '[ "$(echo $TOOLS | wc -w)" -gt 0 ] && tools_missing $TOOLS'
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  note "## HEAD and the tree at the start"
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is ruling I 2 and I 3's commit" same "$(git log -1 --format=%s HEAD)" "$SUBJ_KB"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  range_check "$head"
  closeout_commits "$head"
  messages_check "$head"
  identity_check "$head"
  privacy_check "$head"
  gate_run
  doc_run
  size_run
  email_self
  remote_check "$BASE_FULL" "$TAGS_NOW"
  note "## the tree at the end"
  run "$RUN/status" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status")" 0
  fixture "$RUN/ctl-status" ' M ROADMAP.md\n'
  accept "the same reading of a planted status line gives exactly 14 bytes, and of a missing file 'missing'" \
    eval 'same "$(bytes_of "$RUN/ctl-status")" 14 && same "$(bytes_of "$RUN/ctl-nosuch")" missing'
  check "HEAD did not move during the run" same "$(git rev-parse HEAD)" "$head"
  guard_controls
  null_scan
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
  check "$name run $id: it has at least one job" eval '[[ "$JV" =~ ^[1-9][0-9]*$ ]]'
  jread badjobs "$RUN/view-$name"
  check "$name run $id: every job completed with success (count of others exactly 0)" same "$JV" 0
}

post() {
  env_check
  local head
  head=$(git rev-parse --verify "$ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  run "$RUN/head" git log -1 --format='%H %s' "$head"
  check "the pushed head is the local HEAD" same "$head" "$(git rev-parse HEAD)"
  remote_check "$head" "$TAGS_NOW"
  range_check "$head"
  privacy_check "$head"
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
    eval 'not same "$idrc" 0 && same "$(wc -c <"$RUN/ctl-id-out" | tr -d " ")" 0 && same "$(cat "$RUN/ctl-id-err")" "expected one run, found 0"'
  guard_controls
  null_scan
}

main() {
  header "$@"
  "$MODE"
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main "$@"; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
