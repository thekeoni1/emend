#!/usr/bin/env bash
# specs/0062 close-out push (Milestone 11 part 2; planning's ruling P of
# 2026-12-13), built from specs/0061's close script
# (records/logs/m11p1-close/close.sh) with its constants and range texts
# changed, the clock-offset step kept (specs/0059 ruling E): the post mode
# prints the local clock's offset against GitHub's before it reads the
# workflow runs.
# No tag and no version change. Pre and post modes. It pushes nothing, tags
# nothing and changes nothing in the repository: it reads <repo> and the
# remote, and writes only under <phase>. The push is not in this script.
#
# Usage: bash <phase>/scripts/close.sh pre [<run dir name>]
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# Where it runs: from any current directory. It changes to <repo>
# (<home>/emend) itself and writes its log, named for the mode, into <run>,
# the run directory under <phase> whose name is given: for pre, "pre" (the
# logged run) or "dry" and a number (a dry run); for post, "post" or "post"
# and a number. <run> must not exist (each directory is written once). The
# pre mode builds into <run>/target (specs/0060 ruling E 3): it prints the free space
# and stops under 40 GiB before building, and removes <run>/target last,
# printing its size first.
#
# Before it creates <run> it checks with command -v that every external
# tool the mode calls exists, and refuses to start if one is missing or the
# list is empty (specs/0051 ruling L 2). JSON is read by python3 -I -B from
# the saved files; a reader that exits non-zero is a check not as expected.
# No command's stderr is thrown away. A summary is always printed.
#
# The pre mode covers the brief's point 2: ANTHROPIC_API_KEY unset; the tree
# clean; HEAD the close-out size-paragraph commit (ruling Q:
# docs/measurements.md alone, the "Size" paragraph's sentence), its parent
# the close-out text commit (ruling P 2: README.md, docs/measurements.md
# and CHANGELOG.md alone, the refs figures), and that commit's parent the
# close-out doc commit, by rule GN with its two files;
# origin's main 0228977 and an ancestor of HEAD; the range 0228977..HEAD as
# an exact list of 17 commits; each message (non-ASCII, the Co-Authored-By
# trailer alone, U+2014) and tree (U+2014); no home path in any message of
# the range; each commit's author and committer identity equal to 0228977's,
# the repository's public one, by hash; the gate at HEAD; the privacy scan
# over the range (its patterns, denylist and email checks cover every
# message and identity; counts only); the remote's tags unchanged; the
# local tags unchanged; the repository's visibility; the tree clean at the
# end.
#
# The post mode covers the brief's point 4: the pushed head is HEAD; the
# remote's main is it, and the remote's tags are unchanged; the range and
# its messages again; the range's privacy scan; the ci and msrv runs of the
# pushed head read by gh run view --json, after the clock offset.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <target-root>, <run>,
# <phase>, <repo> and <home> stand in for the paths.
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
TOOLS_PRE="$TOOLS_COMMON cp env bash cargo rustc df du rm"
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
readonly PHASE=$HOME/.cache/emend-build/m11p2-close
readonly RUN=$PHASE/$DIR
readonly TR=$RUN/target
[ ! -e "$RUN" ] || { echo "the run directory $DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE_FULL=0228977a2b704ec1fe09031a3292fa88185e281d
readonly AT='@'
# The home-path pattern, assembled so that this script's own text holds none
# of the paths it looks for.
readonly SL=/
readonly HOMEPAT="${SL}home${SL}|${SL}root${SL}|${SL}Users${SL}"
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
# The remote's tags before and after: no tag is made by this close-out.
readonly TAGS_NOW="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 "
readonly SUBJ_DOC="M11 part 2 close-out: commit planning docs (0062 rulings L to P, P3 verification; ROADMAP)"
readonly SUBJ_TEXT="M11 part 2 close-out: the refs figures after the lexer fix"
# The text commit's three files (ruling P 2) and the size record it cites.
readonly TEXT_FILES="CHANGELOG.md README.md docs/measurements.md "
readonly SIZE_REC="records/size-m11p2-p1a-2026-12-12-9cda41d.md"
readonly SUBJ_SIZE="M11 part 2 close-out: the size paragraph names the refs row's record"
readonly WANT_LIST="73c9552 6cb7230 de52e66 9c084c6 9cda41d ca350c8 ca8e1a1 599d5e4 5d0161d 64a76ff 657d88a af2a4af 36c091b 4bd81d9 2a4cbf5 a4e0d7f 3c6dc15 "
readonly WANT_COUNT=17
# The doc commit's two files and their sha256 (planning's close-out brief).
readonly GN_FILES="ROADMAP.md specs/0062-calc-values-and-operators.md "
readonly GN_HASHES="1f5db508334496b29ad539a55514808dc6990d8f05dc4e3d0b8bad0932dca93b 78da93b380b9df2eff41c45dda56f7637412987f17283cbe6e87feac4a26168a "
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
  fixture "$RUN/ctl-rtags" 'a\trefs/tags/v0.1.0\nb\trefs/tags/v0.1.1\nc\trefs/tags/v0.1.2\nd\trefs/tags/v0.2.0\nd\trefs/tags/v0.2.0^{}\ne\trefs/tags/v0.2.1\n'
  accept "a planted list with a fifth tag, v0.2.1, reads exactly the five names (the peeled line once), and the check refuses it" \
    eval 'same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.2.1 " && not same "$(tag_names "$RUN/ctl-rtags")" "$want_tags"'
  accept "the same reading of an empty list gives nothing, and the check refuses it" \
    eval 'same "$(tag_names /dev/null)" "" && not same "$(tag_names /dev/null)" "$want_tags"'
}

# range_check <tip>: the list, the count (printed and checked against
# WANT_COUNT, specs/0054 ruling F 3), the exact list, the straight line.
range_check() {
  note "## the range 0228977..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  check "the commit count was read (digits)" digits "$RCOUNT"
  note "the range's commit count: $RCOUNT"
  check "the range holds exactly $WANT_COUNT commits" same "$RCOUNT" "$WANT_COUNT"
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is exactly, in order: $WANT_LIST" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1" | tr '\n' ' ')" "$WANT_LIST"
  accept "the same list check refuses the list with its last commit left out" not same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1^" | tr '\n' ' ')" "$WANT_LIST"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is 0228977" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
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
# 0228977's, the last commit on origin's main, the repository's public one;
# compared by hash, never printed (the privacy scan checks the identities themselves).
identity_check() {
  note "## each commit's author and committer identity, against 0228977's (the repository's public one, on origin's main) (compared by sha256 of git's bytes, not printed; specs/0054 ruling F 1)"
  local fmt='%an%x00%ae%x00%cn%x00%ce' base_id c n=0 differ=0
  base_id=$(ident_of log -1 --format="$fmt" "$BASE_FULL")
  check "0228977's identity was read (a sha256)" eval '[[ "$base_id" =~ ^[0-9a-f]{64}$ ]]'
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    n=$((n + 1))
    if same "$(ident_of log -1 --format="$fmt" "$c")" "$base_id"; then :; else
      differ=$((differ + 1))
      note "identity differs from 0228977's at $(git rev-parse --short=7 "$c")"
    fi
  done
  note "identity: $n commits compared, $differ differ"
  check "every commit of the range ($RCOUNT) was compared, and exactly 0 differ" same "$n:$differ" "$RCOUNT:0"
  check "git wrote nothing to stderr for the real reads (<run>/ident.err is 0 bytes)" same "$(bytes_of "$RUN/ident.err")" 0
  accept "the planted control commit's identity hashes exactly the bytes control NUL <CTL_EMAIL> NUL control NUL <CTL_EMAIL> and git's closing newline (the NULs kept)" \
    same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control\0%s\0control\0%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and that hash differs from the hash of the same fields run together (the NULs dropped)" \
    not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control%scontrol%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and from 0228977's" not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$base_id"
  accept "an unknown commit reads as exactly 'error', never as a hash" same "$(ident_of log -1 --format="$fmt" 0000000000000000000000000000000000000001)" error
  accept "and git's stderr for it went to <run>/ident.err (not empty)" eval '[ -s "$RUN/ident.err" ]'
  note "<run>/ident.err, as written:"
  sed 's/^/#   /' "$RUN/ident.err"
}
privacy_check() {
  note "## the privacy scan over the range (identities, messages, paths and blobs)"
  SHOW="scripts/privacy.sh --range 0228977..$(git rev-parse --short=7 "$1")"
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
    eval 'same "$(tools_missing git emend-no-such-tool-m11c)" emend-no-such-tool-m11c && not tools_missing emend-no-such-tool-m11c >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
  # shellcheck disable=SC2086
  accept "this mode's tool list is not empty ($(echo $TOOLS | wc -w | tr -d ' ') tools) and the guard passes it" \
    eval '[ "$(echo $TOOLS | wc -w)" -gt 0 ] && tools_missing $TOOLS'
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

header() {
  note "specs/0062 close-out, $MODE log (specs/0062-calc-values-and-operators.md, Close, ruling P; built from specs/0061's close-out driver)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory (specs/0060 ruling E 3)"
  note "root: <run> stands for <phase>/$DIR, this run's directory"
  note "root: <phase> stands for <home>/.cache/emend-build/m11p2-close, the phase's directory"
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
# home_check <tip>: no message of the range holds a home path.
home_check() {
  note "## no home path in any message of the range"
  SHOW="git log --format=%B 0228977..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT: the home, root and Users directories>'"
  run "$RUN/home-msgs" bash -c 'git log --format=%B "$1..$2" | grep -c -E "$3"' _ "$BASE_FULL" "$1" "$HOMEPAT"
  check "0 lines of the range's messages hold a home path (grep -c 0, exit 1)" same "$RC:$(cat "$RUN/home-msgs")" "1:0"
  fixture "$RUN/ctl-home" 'x\n\nsee %shome%ssomeone%sx\n' "$SL" "$SL" "$SL"
  accept "the same pattern counts exactly 1 line in a planted message" same "$(grep -c -E "$HOMEPAT" "$RUN/ctl-home")" 1
}
# ancestor_check <tip>: origin's main (as fetched) is 0228977 and an ancestor.
ancestor_check() {
  note "## origin's main is 0228977 and an ancestor of HEAD"
  run "$RUN/anc" git merge-base --is-ancestor "$BASE_FULL" "$1"
  check "0228977 is an ancestor of HEAD (exit 0)" same "$RC" 0
  run "$RUN/anc-ctl" git merge-base --is-ancestor "$1" "$BASE_FULL"
  accept "the same test refuses HEAD as an ancestor of 0228977 (exit 1)" same "$RC" 1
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
  accept "the reader reads a planted PRIVATE exactly, and the check refuses it" eval 'same "$JV" PRIVATE && not same "$JV" PUBLIC'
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

# text_check <tip>: the close-out text commit (ruling P 2): its three files
# alone, its parent the doc commit, the old refs figures gone from the two
# rows and the new ones present with the record, the docs subtraction, and
# the CHANGELOG's two changes.
text_check() {
  local tip=$1 f
  note "## the close-out text commit (ruling P 2)"
  run "$RUN/text-files" git diff --name-only "$tip^" "$tip"
  check "the text commit holds exactly: $TEXT_FILES" same "$(names "$RUN/text-files")" "$TEXT_FILES"
  check "its subject is the text commit's" same "$(git log -1 --format=%s "$tip")" "$SUBJ_TEXT"
  check "its parent is the close-out doc commit" same "$(git log -1 --format=%s "$tip^")" "$SUBJ_DOC"
  run "$RUN/text-stat" git diff --numstat "$tip^" "$tip"
  check "the diff adds 8 lines and removes 4 (numstat totals)" same "$(awk '{a += $1; d += $2} END {print a ":" d}' "$RUN/text-stat")" "8:4"
  run "$RUN/text-diff" git diff "$tip^" "$tip"
  SHOW="git show <text commit>:README.md | grep -E '^[|] \`refs\` [|]'"
  run "$RUN/readme-row" bash -c 'git show "$1:README.md" | grep -E "^[|] \`refs\` [|]"' _ "$tip"
  SHOW="git show <text commit>:docs/measurements.md | grep -E '^[|] \`refs\` [|]'"
  run "$RUN/docs-row" bash -c 'git show "$1:docs/measurements.md" | grep -E "^[|] \`refs\` [|]"' _ "$tip"
  for f in readme-row docs-row; do
    check "$f: exactly one row" same "$(wc -l <"$RUN/$f" | tr -d ' ')" 1
    check "$f: 6740 and 58332 are gone" not grep -q -E '6740|58332' "$RUN/$f"
    check "$f: 7236 alone" grep -q -F '7236 alone' "$RUN/$f"
    check "$f: 58780 over a build that has rowcol" grep -q -F '58780 over a build that has `rowcol`' "$RUN/$f"
  done
  check "docs-row: the subtraction is (996812 - 989576)" grep -q -F '(996812 - 989576)' "$RUN/docs-row"
  check "and 996812 - 989576 is 7236" same "$((996812 - 989576))" 7236
  check "docs-row cites note [22]" grep -q -F '| [22] |' "$RUN/docs-row"
  check "readme-row cites note [9]" grep -q -F ' [9] |' "$RUN/readme-row"
  SHOW="git show <text commit>:docs/measurements.md | grep -x -F '22. \`<SIZE_REC>\`'"
  run "$RUN/docs-note" bash -c 'git show "$1:docs/measurements.md" | grep -x -F "22. \`$2\`"' _ "$tip" "$SIZE_REC"
  check "docs/measurements.md's note 22 is the record (one line)" same "$RC:$(wc -l <"$RUN/docs-note" | tr -d ' ')" "0:1"
  SHOW="git show <text commit>:README.md | grep -x -F '9. \`<SIZE_REC>\`'"
  run "$RUN/readme-note" bash -c 'git show "$1:README.md" | grep -x -F "9. \`$2\`"' _ "$tip" "$SIZE_REC"
  check "the README's note 9 is the record (one line)" same "$RC:$(wc -l <"$RUN/readme-note" | tr -d ' ')" "0:1"
  run "$RUN/rec-exists" git cat-file -e "$tip:$SIZE_REC"
  check "the record exists at the text commit" same "$RC" 0
  SHOW="git show <text commit>:CHANGELOG.md | sed -n '/^## Unreleased/,/^## 0[.]2[.]0/p'"
  run "$RUN/unreleased" bash -c 'git show "$1:CHANGELOG.md" | sed -n "/^## Unreleased/,/^## 0[.]2[.]0/p"' _ "$tip"
  check "the CHANGELOG's Unreleased section no longer gives 6740" not grep -q 6740 "$RUN/unreleased"
  check "the CHANGELOG's Unreleased section gives 7236, 58780 and the record in one sentence" eval 'tr "\n" " " <"$RUN/unreleased" | tr -s " " | grep -q -F "costs 7236 alone and 58780 over a build that has \`rowcol\` (\`$SIZE_REC\`)."'
  fixture "$RUN/ctl-row" '| `refs` | x | 6740 alone; 58332 over a build that has `rowcol` |\n'
  accept "the gone test refuses a planted row with the old figures" grep -q -E '6740|58332' "$RUN/ctl-row"
  accept "the present test refuses the same planted row" not grep -q -F '7236 alone' "$RUN/ctl-row"
}

# size_check <tip>: the close-out size-paragraph commit (ruling Q): its one
# file, its parent the text commit, and the "Size" paragraph's amended
# sentence, with the two old sentences gone.
size_check() {
  local tip=$1
  note "## the close-out size-paragraph commit (ruling Q)"
  run "$RUN/size-files" git diff --name-only "$tip^" "$tip"
  check "the commit holds exactly: docs/measurements.md" same "$(names "$RUN/size-files")" "docs/measurements.md "
  check "its subject is the size-paragraph commit's" same "$(git log -1 --format=%s "$tip")" "$SUBJ_SIZE"
  check "its parent is the close-out text commit" same "$(git log -1 --format=%s "$tip^")" "$SUBJ_TEXT"
  run "$RUN/size-stat" git diff --numstat "$tip^" "$tip"
  check "the diff adds 4 lines and removes 3 (numstat)" same "$(awk '{a += $1; d += $2} END {print a ":" d}' "$RUN/size-stat")" "4:3"
  run "$RUN/size-diff" git diff "$tip^" "$tip"
  SHOW="git show <size commit>:docs/measurements.md | sed -n '/^Each feature.s cost/,/^\$/p'"
  run "$RUN/size-para" bash -c 'git show "$1:docs/measurements.md" | sed -n "/^Each feature.s cost/,/^\$/p"' _ "$tip"
  check "the paragraph excepts the refs row with note [22]" eval 'tr "\n" " " <"$RUN/size-para" | tr -s " " | grep -q -F "every cost below is that run'"'"'s [21], except the \`refs\` row, measured again after the lexer'"'"'s fix [22]."'
  check "the 128-byte sentence is limited to that run's costs" eval 'tr "\n" " " <"$RUN/size-para" | tr -s " " | grep -q -F "No cost of that run differs from its newest earlier reading by more than 128 section bytes."'
  check "the old unlimited sentence is gone" eval '! tr "\n" " " <"$RUN/size-para" | tr -s " " | grep -q -F "No cost differs from"'
  check "the budget and earlier-records sentences are kept" eval 'tr "\n" " " <"$RUN/size-para" | tr -s " " | grep -q -F "It measured the same budget figure, 456360. Two earlier size records read the costs at earlier commits [18] [19]."'
  fixture "$RUN/ctl-para" 'One run measured every size probe at one\ncommit, and every cost below is that run'"'"'s [21]. No cost differs from its\n'
  accept "the exception test refuses the planted old paragraph" not eval 'tr "\n" " " <"$RUN/ctl-para" | tr -s " " | grep -q -F "except the"'
  accept "the gone test finds the old sentence in it" eval 'tr "\n" " " <"$RUN/ctl-para" | tr -s " " | grep -q -F "No cost differs from"'
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  note "## HEAD and the tree at the start"
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is the close-out size-paragraph commit" same "$(git log -1 --format=%s HEAD)" "$SUBJ_SIZE"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  remote_check "$BASE_FULL" "$TAGS_NOW"
  ancestor_check "$head"
  range_check "$head"
  gn_check "$(git rev-parse "$head^^")"
  text_check "$(git rev-parse "$head^")"
  size_check "$head"
  messages_check "$head"
  home_check "$head"
  identity_check "$head"
  privacy_check "$head"
  if free_check; then
    gate_run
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
    eval 'same "$(bytes_of "$RUN/ctl-status")" 14 && same "$(bytes_of "$RUN/ctl-nosuch")" missing'
  check "HEAD did not move during the run" same "$(git rev-parse HEAD)" "$head"
  guard_controls
  null_scan
}

post() {
  env_check
  local head
  head=$(git rev-parse --verify "$ARG^{commit}") || { bad "the argument is a commit"; return 1; }
  run "$RUN/head" git log -1 --format='%H %s' "$head"
  check "the pushed head is the local HEAD" same "$head" "$(git rev-parse HEAD)"
  check "the pushed head is the close-out size-paragraph commit" same "$(git log -1 --format=%s "$head")" "$SUBJ_SIZE"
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
    eval 'not same "$idrc" 0 && same "$(wc -c <"$RUN/ctl-id-out" | tr -d " ")" 0 && same "$(cat "$RUN/ctl-id-err")" "expected one run, found 0"'
  guard_controls
  null_scan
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
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ] || rc=1
  [ "$MODE" = pre ] && remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main "$@"; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
