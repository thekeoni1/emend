#!/usr/bin/env bash
# Milestone 10 part 5 close-out, the release of 0.2.0
# (specs/0058-excel-check-and-release-0-2-0.md, "Close-out push" and planning's
# ruling N 7 to 10; specs/0053 "Close-out"), built from Milestone 10 part 4's
# close script (records/logs/m10p4-close/close.sh) and part 5 P4's driver
# (records/logs/m10p5-p4/m10p5-p4-verify.sh), with ruling E 3 of specs/0058.
# Pre and post modes. It pushes nothing, tags nothing and changes nothing in
# the repository: it reads <repo> and the remote, and writes only under
# <phase>. The tag and the push are not in this script.
#
# Usage: bash <phase>/scripts/close.sh pre [<run dir name>]
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# Where it runs: from any current directory. It changes to <repo>
# (<home>/emend) itself and writes its log, named for the mode, into <run>,
# the run directory under <phase> whose name is given: for pre, "pre" (the
# logged run) or "dry" and a number (a dry run); for post, "post" or "post"
# and a number. <run> must not exist (each directory is written once). The
# pre mode builds into <run>/target (ruling E 3): it prints the free space
# and stops under 40 GiB before building, and removes <run>/target last,
# printing its size first.
#
# Before it creates <run> it checks with command -v that every external
# tool the mode calls exists, and refuses to start if one is missing or the
# list is empty (specs/0051 ruling L 2). JSON is read by python3 -I -B from
# the saved files; a reader that exits non-zero is a check not as expected.
# No command's stderr is thrown away. A summary is always printed.
#
# The pre mode covers ruling N 8: HEAD is the close-out doc commit; the
# range e4b213b..HEAD as an exact list of 28 commits; each message
# (non-ASCII, trailers, U+2014) and tree (U+2014); each commit's identity
# against e4b213b's, by hash (specs/0054 ruling F 1); the doc commit by rule
# GN, its four files, and its diff of README.md and CHANGELOG.md against
# 8cfdf2d exactly ruling N's points 1 to 4 and 6; no source, manifest or lock
# change since 8cfdf2d; the manifest and the lock at 0.2.0; the CHANGELOG
# heading "## 0.2.0 (<date>)" equal to the doc commit's UTC date, with
# controls, above a 0.1.2 entry unchanged since e4b213b; P4's text checks at
# HEAD with ruling N's sentences, every cited record present with no
# exception; the gate at HEAD; the packaging list and the publish dry run as
# P4's; no token; the range's privacy scan and the whole-history scan, its
# counts beside the last whole-history run's; the repository's visibility;
# the remote (main at e4b213b, the three tags); no local tag v0.2.0 (the pre
# mode creates none); the tree clean at the start and the end.
#
# The post mode covers ruling N 10: the pushed head is HEAD; the remote's
# main and the tag v0.2.0 are it, and the remote's tags are exactly v0.1.0,
# v0.1.1, v0.1.2 and v0.2.0; the local tag is lightweight; the range and its
# messages again; the manifest and heading; the range's privacy scan and the
# whole-history scan; the ci and msrv runs of the pushed head read by gh run
# view --json.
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
TOOLS_PRE="$TOOLS_COMMON cp env bash cargo rustc df du rm tar comm find"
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
readonly PHASE=$HOME/.cache/emend-build/m10p5-close
readonly RUN=$PHASE/$DIR
readonly TR=$RUN/target
[ ! -e "$RUN" ] || { echo "the run directory $DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE_FULL=e4b213b9b1ee3157df625940a906d212c3a3f20d
readonly REL_FULL=8cfdf2d04aec619e9ecea17c038b106ed5a131e4
readonly REC_SHORT=f19d76c
# The at sign kept apart, so that this script's own text holds no string the
# email pattern matches: the trailer and the identity control's planted
# address are assembled with it.
readonly AT='@'
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly TAGS_NOW="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 "
readonly TAGS_AFTER="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 "
readonly TAG=v0.2.0
readonly SUBJ_DOC="M10 part 5 close-out: commit planning docs (0058 ruling M, P4 verification, ruling N; ROADMAP; ruling N texts)"
readonly WANT_LIST="4b0a364 f4e5c74 1fbcbd9 fdc38f7 b6bbf20 ee37a68 41f61e4 30108d0 08cabe4 bf9a956 9ff0c89 59808e7 a8b8ddb d3604d5 bca3e19 95aded1 a023d65 81df77a 78faaee 955c26b 4665078 91645ae 7dc860c c8bcda3 a89ad81 8cfdf2d f19d76c fcc7310 "
readonly WANT_COUNT=28
# The doc commit's four files and their sha256 (planning's message of
# 2026-12-12 for the spec and ROADMAP; the two texts after ruling N's edits).
readonly GN_FILES="CHANGELOG.md README.md ROADMAP.md specs/0058-excel-check-and-release-0-2-0.md "
readonly GN_HASHES="5b7a21ecef13c19f13a716120be1cbd36c7dfdd2cb3ca9d04282f3b456f3a4c7 a25596f5fc73fc68208ff47b951e83d5811b05d2a8956784844dc63428f4218d c878bacf76b98f4c21e59279e0eba61df627bfa75020e1a575fb05ce74c06c38 bbcbeabd26422e7bbc58a3d497cbfa542fcf6e1affb4e428b1ded5d4a0251dfb "
# Every path changed since 8cfdf2d: the P4 record commit's five and the doc
# commit's four. None is a source, manifest or lock file.
readonly SINCE_REL="CHANGELOG.md README.md ROADMAP.md records/logs/m10p5-p4/README.md records/logs/m10p5-p4/gate.log records/logs/m10p5-p4/independent-check-1.md records/logs/m10p5-p4/m10p5-p4-verify.sh records/size-m10p5-2026-12-11-8cfdf2d.md specs/0058-excel-check-and-release-0-2-0.md "
# The last whole-history scan: records/logs/m9p3-close/post.log line 545,
# "privacy: 966 commit(s), 4731 blob(s) scanned, 0 finding(s)", at v0.1.2.
readonly LAST_WHOLE_COMMITS=966
readonly LAST_WHOLE_BLOBS=4731
readonly MIN_FREE=$((40 * 1024 * 1024 * 1024))
# The figures the texts cite (records/logs/m10p5-p4/gate.log).
readonly WANT_BUDGET=456360
readonly WANT_UNDER=2392
readonly WANT_REFS=58332
readonly WANT_AUTOFIT=104040
readonly WANT_READAUTOFIT=54000
readonly CEILING=458752
readonly GATE_LOG_CITE='`records/logs/m10p5-p4/gate.log`'
readonly WANT_PACKAGED=87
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
  accept "a planted list with v0.2.0 and a fifth tag reads exactly the five names (the peeled line once), and the check refuses it" \
    eval 'same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.2.1 " && not same "$(tag_names "$RUN/ctl-rtags")" "$want_tags"'
  accept "the same reading of an empty list gives nothing, and the check refuses it" \
    eval 'same "$(tag_names /dev/null)" "" && not same "$(tag_names /dev/null)" "$want_tags"'
}

# range_check <tip>: the list, the count (printed and checked against
# WANT_COUNT, specs/0054 ruling F 3), the exact list, the straight line.
range_check() {
  note "## the range e4b213b..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  check "the commit count was read (digits)" digits "$RCOUNT"
  note "the range's commit count: $RCOUNT"
  check "the range holds exactly $WANT_COUNT commits" same "$RCOUNT" "$WANT_COUNT"
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is exactly, in order: $WANT_LIST" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1" | tr '\n' ' ')" "$WANT_LIST"
  accept "the same list check refuses the list with its last commit left out" not same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1^" | tr '\n' ' ')" "$WANT_LIST"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is e4b213b" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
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
# e4b213b's, the last commit on origin's main; compared by hash, never
# printed (the privacy scan checks the identities themselves).
identity_check() {
  note "## each commit's author and committer identity, against e4b213b's (compared by sha256 of git's bytes, not printed; specs/0054 ruling F 1)"
  local fmt='%an%x00%ae%x00%cn%x00%ce' base_id c n=0 differ=0
  base_id=$(ident_of log -1 --format="$fmt" "$BASE_FULL")
  check "e4b213b's identity was read (a sha256)" eval '[[ "$base_id" =~ ^[0-9a-f]{64}$ ]]'
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    n=$((n + 1))
    if same "$(ident_of log -1 --format="$fmt" "$c")" "$base_id"; then :; else
      differ=$((differ + 1))
      note "identity differs from e4b213b's at $(git rev-parse --short=7 "$c")"
    fi
  done
  note "identity: $n commits compared, $differ differ"
  check "every commit of the range ($RCOUNT) was compared, and exactly 0 differ" same "$n:$differ" "$RCOUNT:0"
  check "git wrote nothing to stderr for the real reads (<run>/ident.err is 0 bytes)" same "$(bytes_of "$RUN/ident.err")" 0
  accept "the planted control commit's identity hashes exactly the bytes control NUL <CTL_EMAIL> NUL control NUL <CTL_EMAIL> and git's closing newline (the NULs kept)" \
    same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control\0%s\0control\0%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and that hash differs from the hash of the same fields run together (the NULs dropped)" \
    not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control%scontrol%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and from e4b213b's" not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$base_id"
  accept "an unknown commit reads as exactly 'error', never as a hash" same "$(ident_of log -1 --format="$fmt" 0000000000000000000000000000000000000001)" error
  accept "and git's stderr for it went to <run>/ident.err (not empty)" eval '[ -s "$RUN/ident.err" ]'
  note "<run>/ident.err, as written:"
  sed 's/^/#   /' "$RUN/ident.err"
}
privacy_check() {
  note "## the privacy scan over the range (identities, messages, paths and blobs)"
  SHOW="scripts/privacy.sh --range e4b213b..$(git rev-parse --short=7 "$1")"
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
    eval 'same "$(tools_missing git emend-no-such-tool-m10p5c)" emend-no-such-tool-m10p5c && not tools_missing emend-no-such-tool-m10p5c >/dev/null'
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
  note "M10 part 5 close-out, $MODE log (specs/0058-excel-check-and-release-0-2-0.md, Close-out push; planning's ruling N)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <run>/target, this run's build directory (ruling E 3)"
  note "root: <run> stands for <phase>/$DIR, this run's directory"
  note "root: <phase> stands for <home>/.cache/emend-build/m10p5-close, the phase's directory"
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

# free_check: ruling E 3's stop before building; returns 1 under 40 GiB.
free_check() {
  note "## the free space before building (ruling E 3)"
  SHOW="df -B1 --output=avail <phase>"
  run "$RUN/free" df -B1 --output=avail "$PHASE"
  local free
  free=$(tail -n 1 "$RUN/free" | tr -d ' ')
  digits "$free" || { bad "the free space is a number"; return 1; }
  note "free space of the file system holding <phase>: $free bytes ($((free / 1024 / 1024 / 1024)) GiB); the stop is under $MIN_FREE bytes (40 GiB)"
  if [ "$free" -lt "$MIN_FREE" ]; then bad "at least 40 GiB free before building"; return 1; fi
  ok "at least 40 GiB free before building"
}

# The CHANGELOG heading and the manifest and lock at <tip>.
heading_ok() { [[ "$1" =~ ^##\ 0\.2\.0\ \(([0-9]{4}-[0-9]{2}-[0-9]{2})\)$ ]] && same "${BASH_REMATCH[1]}" "$2"; }
lock_version() { awk '$0 == "name = \"emend\"" { getline; print; exit }' "$1"; }
release_check() {
  local tip=$1
  note "## the CHANGELOG heading, the 0.1.2 entry, the manifest and the lock at $(git rev-parse --short=7 "$tip")"
  run "$RUN/cl-head" bash -c 'git show "$1:CHANGELOG.md" | sed -n 3p' _ "$tip"
  SHOW="TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%cd <the close-out doc commit>"
  run "$RUN/cl-date" env TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%cd "$DOC"
  local h cdate
  h=$(cat "$RUN/cl-head"); cdate=$(cat "$RUN/cl-date")
  check "the date was read (YYYY-MM-DD)" eval '[[ "$cdate" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]'
  check "the CHANGELOG's first entry is '## 0.2.0 (<the doc commit's UTC date>)'" heading_ok "$h" "$cdate"
  accept "the heading check refuses '## 0.2.0 (unreleased)'" not heading_ok "## 0.2.0 (unreleased)" "$cdate"
  accept "the heading check refuses P4's date, 2026-12-11" not heading_ok "## 0.2.0 (2026-12-11)" "$cdate"
  accept "the heading check refuses another version's heading" not heading_ok "## 0.1.2 ($cdate)" "$cdate"
  accept "the heading check refuses an empty heading" not heading_ok "" "$cdate"
  accept "the heading check passes a planted right heading" heading_ok "## 0.2.0 ($cdate)" "$cdate"
  note "cl-rest-tip and cl-rest-base: git show <commit>:CHANGELOG.md from the line '## 0.1.2 ' to the end, at the tip and at e4b213b"
  git show "$tip:CHANGELOG.md" | sed -n '/^## 0\.1\.2 /,$p' >"$RUN/cl-rest-tip"
  git show "$BASE_FULL:CHANGELOG.md" | sed -n '/^## 0\.1\.2 /,$p' >"$RUN/cl-rest-base"
  SHOW="cmp <run>/cl-rest-tip <run>/cl-rest-base"
  run "$RUN/cl-cmp" cmp "$RUN/cl-rest-tip" "$RUN/cl-rest-base"
  check "the 0.1.2 entry and all below it are e4b213b's, byte for byte, and not empty" eval '[ "$RC" = 0 ] && [ -s "$RUN/cl-rest-tip" ]'
  run "$RUN/manifest" bash -c 'git show "$1:crates/emend/Cargo.toml" | grep -n "^version"' _ "$tip"
  check "the manifest's version is 0.2.0" same "$(cut -d: -f2- "$RUN/manifest")" 'version = "0.2.0"'
  git show "$tip:Cargo.lock" >"$RUN/lock"
  SHOW="awk '\$0 == \"name = \\\"emend\\\"\" { getline; print; exit }' <run>/lock"
  run "$RUN/lock-emend" awk '$0 == "name = \"emend\"" { getline; print; exit }' "$RUN/lock"
  check "the lock file's emend entry is 0.2.0" same "$(cat "$RUN/lock-emend")" 'version = "0.2.0"'
  fixture "$RUN/ctl-lock" '[[package]]\nname = "emend"\nversion = "0.1.2"\n'
  accept "the lock reader reads exactly version 0.1.2 from a planted entry, and the check refuses it" \
    eval 'same "$(lock_version "$RUN/ctl-lock")" "version = \"0.1.2\"" && not same "$(lock_version "$RUN/ctl-lock")" "version = \"0.2.0\""'
  accept "the lock reader reads nothing from an empty file" same "$(lock_version /dev/null)" ""
}

# The expected diff of the two texts, 8cfdf2d to the doc commit: ruling N's
# points 1 to 4 and 6, the changed lines alone (git diff -U0, headers set
# aside), in git's order. @DATE@ is the doc commit's UTC date.
want_texts_diff() {
  cat <<'EOF' | sed "s/@DATE@/$1/"
-## 0.2.0 (2026-12-11)
+## 0.2.0 (@DATE@)
-  under the ceiling of 458752, 96 more than at the 0.1.2 manifest. The
+  under the ceiling of 458752, 96 more than the 0.1.2 manifest's 456264
+  (`records/logs/m9p3-p1/gate.log`). The
-`SUM(First!B2)` when `Data` follows `First`. A sheet range with the
+`SUM(First!B2)` when `Data` is the worksheet next after `First`.
+A sheet range with the
-values are left (`specs/0058-excel-check-and-release-0-2-0.md`, ruling
-H 3; `records/logs/m10p5-p3a/README.md`). A move repairs nothing. The
+values are left (`specs/0058-excel-check-and-release-0-2-0.md`, rulings
+H 3 and I; `records/logs/m10p5-p3a/README.md`). A move repairs nothing. The
-emend now writes `#REF!` whole, as Excel does; this comparison was not
-made again.
+emend now writes `#REF!` whole, as Excel's own saved removal did in the
+cells read (`records/excel-check-m10-2026-12-11.md`); this comparison
+was not made again.
EOF
}
changed_lines() { grep -E '^[-+]' "$1" | grep -v -E '^(\+\+\+|---) '; }

# closeout_commit <tip>: the doc commit (rule GN), its files, its texts diff,
# and nothing but records and planning documents changed since 8cfdf2d.
closeout_commit() {
  local tip=$1
  DOC=$tip
  note "## the close-out doc commit: four files, each named with its sha256 (rule GN, ruling N 7)"
  check "its parent is the P4 record commit $REC_SHORT" same "$(git rev-parse --short=7 "$DOC^1")" "$REC_SHORT"
  run "$RUN/doc-names" git diff --name-only "$DOC^1" "$DOC"
  check "the doc commit names exactly: $GN_FILES" same "$(names "$RUN/doc-names")" "$GN_FILES"
  local f hs=""
  for f in $GN_FILES; do hs="$hs$(git show "$DOC:$f" | sha256sum | cut -d' ' -f1) "; done
  note "the four blobs' sha256, in the order of the names: $hs"
  check "the four blobs' sha256 are planning's two and the two texts' after ruling N's edits" same "$hs" "$GN_HASHES"
  for f in $GN_FILES; do
    check "its message names $f with its blob's sha256" gn_ok "$DOC" "$f"
  done
  accept "the same check refuses a path the message does not name" not gn_ok "$DOC" Cargo.toml
  SHOW="git diff -U0 8cfdf2d <the doc commit> -- CHANGELOG.md README.md"
  run "$RUN/texts-diff" git diff -U0 "$REL_FULL" "$DOC" -- CHANGELOG.md README.md
  local cdate
  cdate=$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%cd "$DOC")
  changed_lines "$RUN/texts-diff" >"$RUN/texts-changed"
  want_texts_diff "$cdate" >"$RUN/texts-want"
  SHOW="cmp <run>/texts-changed <run>/texts-want"
  run "$RUN/texts-cmp" cmp "$RUN/texts-changed" "$RUN/texts-want"
  check "the two texts' changed lines since 8cfdf2d are ruling N's points 1 to 4 and 6 exactly, and no other" eval '[ "$RC" = 0 ] && [ -s "$RUN/texts-changed" ]'
  fixture "$RUN/ctl-texts" '+++ b/README.md\n-a\n+b\n+c\n'
  accept "the line reading of a planted diff gives exactly its three changed lines" same "$(changed_lines "$RUN/ctl-texts" | tr '\n' '|')" "-a|+b|+c|"
  note "## nothing but records and planning documents changed since 8cfdf2d (ruling N: the gated code is the tagged code)"
  run "$RUN/since-rel" git diff --name-only "$REL_FULL" "$DOC"
  check "the paths changed since 8cfdf2d are exactly the record commit's five and the doc commit's four" same "$(names "$RUN/since-rel")" "$SINCE_REL"
  check "no source, manifest, lock, script, tool or workflow path among them" same "$(grep -c -E '^(crates/|tools/|scripts/|\.github/|Cargo\.(toml|lock)$)' "$RUN/since-rel")" 0
  fixture "$RUN/ctl-since" 'README.md\nCargo.lock\ncrates/emend/src/lib.rs\n'
  accept "the same count over a planted list is exactly 2" same "$(grep -c -E '^(crates/|tools/|scripts/|\.github/|Cargo\.(toml|lock)$)' "$RUN/ctl-since")" 2
  SHOW="git diff --stat 8cfdf2d <the doc commit> -- crates Cargo.toml Cargo.lock"
  run "$RUN/since-src" git diff --stat "$REL_FULL" "$DOC" -- crates Cargo.toml Cargo.lock
  check "git diff of crates, Cargo.toml and Cargo.lock since 8cfdf2d prints nothing" same "$(bytes_of "$RUN/since-src")" 0
}

# cited <file>: every `records/...` path the file names between backticks.
cited() { grep -o -E '`records/[^`]+`' "$1" | tr -d '`' | sort -u; }

# texts_check <tip>: P4's text checks, with ruling N's sentences; every
# record cited present, no exception.
texts_check() {
  local tip=$1 w
  note "## the texts at $(git rev-parse --short=7 "$tip"): P4's checks with ruling N's sentences"
  git show "$tip:CHANGELOG.md" >"$RUN/changelog"
  git show "$tip:README.md" >"$RUN/readme"
  sed -n '/^## 0\.2\.0 /,/^## 0\.1\.2 /p' "$RUN/changelog" >"$RUN/cl-entry"
  run "$RUN/cl-entry-cat" cat "$RUN/cl-entry"
  check "the 0.2.0 entry holds Added, Changed and Measured" same "$(grep -E '^### ' "$RUN/cl-entry" | tr '\n' '|')" "### Added|### Changed|### Measured|"
  local flat
  flat=$(tr '\n' ' ' <"$RUN/cl-entry" | sed 's/  */ /g')
  check "the Measured figures, the 96 beside 0.1.2's 456264 and m9p3-p1's log (ruling N 4)" eval 'printf "%s" "$flat" | grep -q -F "is $WANT_BUDGET section bytes, $WANT_UNDER under the ceiling of $CEILING, 96 more than the 0.1.2 manifest'"'"'s 456264 (\`records/logs/m9p3-p1/gate.log\`). The feature \`refs\` costs $WANT_REFS over a build that has \`rowcol\`, and \`autofit\` $WANT_AUTOFIT over the core probe and $WANT_READAUTOFIT over a build that has \`read\` ($GATE_LOG_CITE)."'
  check "README names $WANT_BUDGET twice, each beside P4's gate log" same "$(tr '\n' ' ' <"$RUN/readme" | grep -o -E '456[0-9]{3} section bytes[^(]*\(`records/logs/m10p5-p4/gate\.log`\)' | grep -c "^$WANT_BUDGET ")" 2
  check "README's size sentence" grep -q -F "is $WANT_BUDGET section bytes, $WANT_UNDER under the ceiling of $CEILING, at the 0.2.0 manifest ($GATE_LOG_CITE); the 0.1.2 manifest measured 456264 (\`records/logs/m9p3-p1/gate.log\`)." "$RUN/readme"
  check "README's refs line" grep -q -F ": $WANT_REFS over a build that has \`rowcol\` ($GATE_LOG_CITE)." "$RUN/readme"
  check "README's autofit line" grep -q -F ": $WANT_AUTOFIT over the core probe, and $WANT_READAUTOFIT over a build that has \`read\` ($GATE_LOG_CITE)." "$RUN/readme"
  tr '\n' ' ' <"$RUN/readme" >"$RUN/readme-flat"
  for w in 'rulings H 3 and I; `records/logs/m10p5-p3a/README.md`)' '`SUM(First!B2)` when `Data` is the worksheet next after `First`.' "emend now writes \`#REF!\` whole, as Excel's own saved removal did in the cells read (\`records/excel-check-m10-2026-12-11.md\`); this comparison was not made again."; do
    check "README holds (lines joined) '$w'" grep -q -F -- "$w" "$RUN/readme-flat"
  done
  for w in 'Out of scope by design' "Milestone 10's part 5" "part 5's Excel check" '#REF!A1' 'Excel has not' 'not yet checked' 2488 103276 53220 'keeps the cell after' 'when `Data` follows `First`' 'as Excel does;'; do
    check "README no longer holds '$w'" same "$(grep -c -F -- "$w" "$RUN/readme-flat")" 0
  done
  for w in '## What the core leaves out' '## What the features add' '### Limits of 0.2.0' 'decision 3'; do
    check "README holds '$w'" grep -q -F -- "$w" "$RUN/readme"
  done
  fixture "$RUN/ctl-flat" 'as Excel\ndoes; x\n'
  accept "the joined reading finds a phrase split over two lines of a planted file" eval 'same "$(tr "\n" " " <"$RUN/ctl-flat" | grep -c -F "as Excel does;")" 1'
  for w in autofit.rs package.rs lib.rs; do git show "$tip:crates/emend/src/$w" >"$RUN/doc-$w"; done
  check "autofit.rs cites $WANT_AUTOFIT and $WANT_READAUTOFIT to P4's gate log and the Excel record" eval 'f="$RUN/doc-autofit.rs"; grep -q -F "costs $WANT_AUTOFIT section bytes" "$f" && grep -q -F "and $WANT_READAUTOFIT over a build that has \`read\`" "$f" && grep -q -F "//! ($GATE_LOG_CITE)." "$f" && grep -q -F "records/excel-check-m10-2026-12-11.md" "$f"'
  note "## the records the texts cite: every one present at $(git rev-parse --short=7 "$tip"), no exception (ruling N 8)"
  { cited "$RUN/readme"; cited "$RUN/changelog"; for w in autofit.rs package.rs lib.rs; do cited "$RUN/doc-$w"; done; } | sort -u >"$RUN/cited"
  run "$RUN/cited-cat" cat "$RUN/cited"
  check "at least one record is cited, P4's gate log among them" eval '[ -s "$RUN/cited" ] && grep -q -x -F records/logs/m10p5-p4/gate.log "$RUN/cited"'
  : >"$RUN/cited-missing"
  local r
  while read -r r; do git cat-file -e "$tip:$r" 2>/dev/null || echo "$r" >>"$RUN/cited-missing"; done <"$RUN/cited"
  run "$RUN/cited-missing-cat" cat "$RUN/cited-missing"
  check "every cited record exists (missing list 0 bytes)" same "$(bytes_of "$RUN/cited-missing")" 0
  fixture "$RUN/ctl-cited" 'a `records/logs/m9p3-p1/gate.log` b `records/no-such-record.md`\n'
  accept "the lookup over a planted text finds exactly the planted missing record" \
    same "$(cited "$RUN/ctl-cited" | while read -r r; do git cat-file -e "$tip:$r" 2>/dev/null || echo "$r"; done)" records/no-such-record.md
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

# packaging <tip>: P4's list and publish dry run, in an archive of <tip>.
pub_warnings() { if [ -s "$1" ]; then grep -E '^(warning|error)' "$1" | tr '\n' '|'; else echo "empty or missing"; fi; }
packaging() {
  local tip=$1 n pk
  note "## the packaging dry run at $(git rev-parse --short=7 "$tip") (as P4's; specs/0053 P1, specs/0049 ruling L, specs/0053 ruling B)"
  mkdir -p "$RUN/arch"
  SHOW="git archive --format=tar <HEAD> | tar -x -C <run>/arch"
  run "$RUN/arch-x" bash -c 'git archive --format=tar "$1" | tar -x -C "$2"' _ "$tip" "$RUN/arch"
  check "the archive is extracted (exit 0, a manifest there)" eval '[ "$RC" = 0 ] && [ -s "$RUN/arch/crates/emend/Cargo.toml" ]'
  SHOW="git -C <run>/arch rev-parse --show-toplevel"
  run "$RUN/arch-git" git -C "$RUN/arch" rev-parse --show-toplevel
  check "no repository holds the archive (rev-parse fails)" not same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root>/arch cargo package -p emend --list --offline)"
  run "$RUN/list" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$RUN/arch" "$TR/arch"
  check "cargo package --list exits 0" same "$RC" 0
  n=$(wc -l <"$RUN/list" | tr -d ' ')
  note "the archive's list: $n names"
  check "the list holds $WANT_PACKAGED names, as at P4" same "$n" "$WANT_PACKAGED"
  grep -E '^(src|template)/' "$RUN/list" | sort >"$RUN/list-src"
  git ls-tree -r --name-only "$tip" crates/emend/src crates/emend/template | sed 's#^crates/emend/##' | sort >"$RUN/tree-src"
  SHOW="comm -3 <the list's src/ and template/ names> <crates/emend/src and template at HEAD>"
  run "$RUN/src-comm" comm -3 "$RUN/list-src" "$RUN/tree-src"
  check "the list's src/ and template/ names are the tree's files there, exactly" eval '[ -s "$RUN/list-src" ] && [ -s "$RUN/tree-src" ] && [ ! -s "$RUN/src-comm" ]'
  grep -v -E '^(src|template)/' "$RUN/list" >"$RUN/list-other"
  check "the other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT and README.md alone" same "$(names "$RUN/list-other")" "Cargo.lock Cargo.toml Cargo.toml.orig LICENSE-APACHE LICENSE-MIT README.md "
  check "the packaged README.md is the repository's README.md at HEAD" cmp -s "$RUN/arch/README.md" "$RUN/readme"
  check "no example and no CONTRIBUTING.md in the list" same "$(grep -c -E '(^|/)examples/|CONTRIBUTING\.md' "$RUN/list")" 0
  printf 'a\nb\n' >"$RUN/ctl-l1"; printf 'a\nc\n' >"$RUN/ctl-l2"
  accept "comm -3 over two planted lists names exactly b and c" same "$(comm -3 "$RUN/ctl-l1" "$RUN/ctl-l2" | tr -d '\t' | tr '\n' ' ')" "b c "
  SHOW="(cd <run>/arch && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=<target-root>/arch cargo publish -p emend --dry-run)"
  run "$RUN/publish" bash -c 'cd "$1" && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR="$2" cargo publish -p emend --dry-run' _ "$RUN/arch" "$TR/arch"
  check "the publish dry run exits 0" same "$RC" 0
  check "one 'Packaging emend v0.2.0'" same "$(grep -c -F 'Packaging emend v0.2.0 ' "$RUN/publish")" 1
  pk=$(grep -o -E 'Packaged [0-9]+ files' "$RUN/publish" | grep -o -E '[0-9]+')
  note "the packaged file count: ${pk:-none}"
  check "'Packaged N files' names the list's count ($n)" same "${pk:-none}" "$n"
  local want_warn='warning: ignoring example `edit_cell` as `examples/edit_cell.rs` is not included in the published package|warning: ignoring example `new_workbook` as `examples/new_workbook.rs` is not included in the published package|warning: aborting upload due to dry run|'
  check "exactly three warning lines and no error (ruling B): the two examples ignored and the dry run's abort" same "$(pub_warnings "$RUN/publish")" "$want_warn"
  fixture "$RUN/ctl-pub4" 'warning: ignoring example `edit_cell` as `examples/edit_cell.rs` is not included in the published package\nwarning: ignoring example `new_workbook` as `examples/new_workbook.rs` is not included in the published package\nwarning: something else\nwarning: aborting upload due to dry run\n'
  : >"$RUN/ctl-pub0"
  accept "the same test refuses a planted output with a fourth warning line and an empty file" \
    eval 'same "$(grep -c "^warning" "$RUN/ctl-pub4")" 4 && not same "$(pub_warnings "$RUN/ctl-pub4")" "$want_warn" && same "$(pub_warnings "$RUN/ctl-pub0")" "empty or missing" && not same "$(pub_warnings "$RUN/ctl-pub0")" "$want_warn"'
}

# whole_check <rev>: the whole-history scan, its counts beside the last run's.
whole_check() {
  note "## the whole-history scan at $1 (its counts beside the last whole-history run's)"
  SHOW="scripts/privacy.sh --range $1"
  run "$RUN/whole" scripts/privacy.sh --range "$2"
  local wrc=$RC wc wb wf
  check "the whole-history scan exits 0 and prints PASS privacy" same "$wrc:$(tail -n 1 "$RUN/whole")" "0:PASS privacy"
  read -r wc wb wf < <(sed -n -E 's/^privacy: ([0-9]+) commit\(s\), ([0-9]+) blob\(s\) scanned, ([0-9]+) finding\(s\)$/\1 \2 \3/p' "$RUN/whole")
  check "its summary was read (three counts)" eval '[[ "${wc:-}" =~ ^[0-9]+$ && "${wb:-}" =~ ^[0-9]+$ && "${wf:-}" =~ ^[0-9]+$ ]]'
  note "at $1: commits ${wc:-none}, blobs ${wb:-none}, findings ${wf:-none}; the last whole-history run (records/logs/m9p3-close/post.log line 545, at v0.1.2): commits $LAST_WHOLE_COMMITS, blobs $LAST_WHOLE_BLOBS, findings 0"
  check "0 findings over the whole history, its commits and blobs no fewer than the last run's" \
    eval '[ "${wf:-x}" = 0 ] && [ "${wc:-0}" -ge "$LAST_WHOLE_COMMITS" ] && [ "${wb:-0}" -ge "$LAST_WHOLE_BLOBS" ]'
  check "its commits are the last run's $LAST_WHOLE_COMMITS and this release's range ($WANT_COUNT) and the commits pushed between, no fewer than $((LAST_WHOLE_COMMITS + WANT_COUNT))" eval '[ "${wc:-0}" -ge "$((LAST_WHOLE_COMMITS + WANT_COUNT))" ]'
  fixture "$RUN/ctl-whole" 'privacy: 12 commit(s), 34 blob(s) scanned, 5 finding(s)\n'
  accept "the summary reader takes exactly 12 34 5 from a planted line, and reads nothing from an empty file" \
    eval 'same "$(sed -n -E "s/^privacy: ([0-9]+) commit\\(s\\), ([0-9]+) blob\\(s\\) scanned, ([0-9]+) finding\\(s\\)$/\\1 \\2 \\3/p" "$RUN/ctl-whole")" "12 34 5" && same "$(sed -n -E "s/^privacy: ([0-9]+) commit.*/x/p" /dev/null)" ""'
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
  note "## the run's target removed (ruling E 3)"
  if [ -d "$TR" ]; then
    SHOW="du -s -B1 <target-root>"
    run "$RUN/target-size" du -s -B1 "$TR"
    SHOW='rm -r "${TR:?}"'
    run "$RUN/target-rm" rm -r "${TR:?}"
  fi
  if [ -e "$TR" ]; then note "the run's target is removed: no"; else note "the run's target is removed: yes"; fi
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  note "## HEAD and the tree at the start"
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is the close-out doc commit" same "$(git log -1 --format=%s HEAD)" "$SUBJ_DOC"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  range_check "$head"
  closeout_commit "$head"
  release_check "$head"
  texts_check "$head"
  messages_check "$head"
  identity_check "$head"
  privacy_check "$head"
  whole_check HEAD "$head"
  if free_check; then
    gate_run
    packaging "$head"
  else
    note "stopped before building: the gate and the packaging did not run"
  fi
  visibility_check
  remote_check "$BASE_FULL" "$TAGS_NOW"
  note "## no local tag $TAG (the pre mode creates none)"
  run "$RUN/ltag" git tag -l "$TAG"
  check "git tag -l $TAG prints nothing (exit 0)" same "$RC:$(bytes_of "$RUN/ltag")" "0:0"
  fixture "$RUN/ctl-ltag" 'v0.2.0\n'
  accept "the same reading of a planted tag line gives exactly 7 bytes, and the check refuses it" \
    eval 'same "$(bytes_of "$RUN/ctl-ltag")" 7 && not same "0:$(bytes_of "$RUN/ctl-ltag")" "0:0"'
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
  check "the pushed head is the close-out doc commit" same "$(git log -1 --format=%s "$head")" "$SUBJ_DOC"
  remote_check "$head" "$TAGS_AFTER"
  run "$RUN/rtag" git ls-remote origin "refs/tags/$TAG"
  check "origin's refs/tags/$TAG is the pushed head, the commit main names" same "$(cut -f1 "$RUN/rtag")" "$head"
  run "$RUN/ltag" git rev-parse --verify "refs/tags/$TAG"
  check "the local tag $TAG is the pushed head (lightweight: the ref names the commit itself)" same "$(cat "$RUN/ltag")" "$head"
  run "$RUN/ltag-type" git cat-file -t "refs/tags/$TAG"
  check "the tag's object is a commit (a lightweight tag)" same "$(cat "$RUN/ltag-type")" commit
  range_check "$head"
  DOC=$head
  release_check "$head"
  messages_check "$head"
  privacy_check "$head"
  whole_check "$TAG" "$TAG"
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
  local rc=0
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ] || rc=1
  [ "$MODE" = pre ] && remove_target
  return "$rc"
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main "$@"; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
