#!/usr/bin/env bash
# Milestone 9 part 3 close-out (specs/0053-release-0-1-2.md, "Close-out push"
# and "Close-out"), from Milestone 9 part 2's close script; that one was
# built from Milestone 9 part 1's final close script (specs/0051, "Close-out";
# planning's
# close-out brief), pre and post modes. It pushes nothing and changes
# nothing in the repository: it reads <repo> and the remote, and writes
# only under <phase>.
#
# Usage: bash <phase>/scripts/close.sh pre
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# Where it runs: from any current directory. It changes to <repo>
# (<home>/emend) itself and writes its log to <phase>/<dir>/<mode>.log,
# where <dir> is the mode's name or, for post, the run directory name
# given (post, post2, ...; planning's ruling L names post2 for the second
# post run). <phase>/<dir> must not exist (each directory is written once).
#
# Before it creates <phase>/<dir> it checks with command -v that every
# external tool the mode calls exists, and refuses to start if one is
# missing (ruling L 2). JSON is read by python3 -I -B from the saved files;
# a reader that exits non-zero is a check not as expected (ruling L 1, 3).
#
# This script carries the four fixes specs/0050 ruling H names:
#   a. each control checks its fixture was written before testing it;
#   b. the non-ASCII test of the messages has a control;
#   c. this header states where the script runs from (above);
#   d. the U+2014 test covers each commit of the range, its tree and its
#      message, as fixed bytes, with a control; no grep -P.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output (stdout and stderr) and nothing else; every line the
# script itself prints begins "# ". A check prints "# <what>: as-expected" or
# "# <what>: no"; a control "# control: <what>: ..."; a result that is not a
# failure of the run prints "# FINDING: ...". The roots <run>, <phase>,
# <repo> and <home> stand in for the paths.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GH_PAGER= GIT_PAGER=cat

USAGE="usage: close.sh pre | close.sh post <pushed head> [<run dir name>]"
MODE=${1:-}
ARG=${2:-}
ARG3=${3:-}
DIR=$MODE
case "$MODE" in
  pre) [ "$#" -eq 1 ] || { echo "$USAGE" >&2; exit 2; } ;;
  post)
    { [ "$#" -eq 2 ] || [ "$#" -eq 3 ]; } || { echo "$USAGE" >&2; exit 2; }
    DIR=${3:-post}
    [[ "$DIR" =~ ^post[0-9]*$ ]] || { echo "the run dir name must be post or post<n>" >&2; exit 2; } ;;
  *) echo "$USAGE" >&2; exit 2 ;;
esac
# The external tools each mode calls (bash builtins aside).
TOOLS_COMMON="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head xargs date cmp basename"
TOOLS_PRE="$TOOLS_COMMON cp"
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
readonly PHASE=$HOME/.cache/emend-build/m9p3-close
readonly RUN=$PHASE/$DIR
[ ! -e "$RUN" ] || { echo "<phase>/$DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
cd "$REPO" || exit 2

readonly BASE_FULL=7cf1b10bce628297cc1ae8a51827e06a22df5bc8
# The last whole-history scan: records/logs/m8p3-close/push.log line 2335,
# "privacy: 934 commit(s), 4645 blob(s) scanned, 0 finding(s)", at v0.1.1.
readonly LAST_WHOLE_COMMITS=934
readonly LAST_WHOLE_BLOBS=4645
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
EMDASH=$(printf '\342\200\224')
readonly EMDASH_SHOWN="\$'\\xe2\\x80\\x94'"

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

# The JSON reader (ruling L 1): python3 -I -B over a saved file, never jq.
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

# The message tests, each over a file holding one commit message.
# nonascii_bytes <file>: the count of bytes outside printable ASCII, tab and
# newline (tr, not grep -P).
# An empty or missing file prints "empty or missing", never a count.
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
# it was written as meant (fix a): the file's bytes equal the format's.
fixture() {
  local f=$1; shift
  # shellcheck disable=SC2059
  printf "$@" >"$f"
  # shellcheck disable=SC2059
  check "the fixture $(basename "$f") was written as meant" cmp -s "$f" <(printf "$@")
}

header() {
  note "M9 part 3 close-out, $MODE log (specs/0053-release-0-1-2.md, Close-out)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <run> stands for <phase>/$DIR, this run's directory"
  note "root: <phase> stands for <home>/.cache/emend-build/m9p3-close, the phase's directory"
  note "root: <repo> stands for <home>/emend, the repository; the script changes to it itself"
  note "root: <home> stands for the home directory of the account the run ran under"
  note "invocation: bash <phase>/scripts/close.sh $MODE${ARG:+ $ARG}${ARG3:+ $ARG3}"
  note "run directory: <phase>/$DIR"
  # shellcheck disable=SC2086
  note "tool guard: command -v found every tool this mode calls: $TOOLS"
  note "script sha256: $(sha256sum <"$SELF" | cut -d' ' -f1)"
  note "this script, as run:"
  sed 's/^/#     /' "$SELF"
}

env_check() {
  note "## the environment"
  if [ -n "${ANTHROPIC_API_KEY+set}" ]; then bad "ANTHROPIC_API_KEY is unset"; else ok "ANTHROPIC_API_KEY is unset"; fi
}

# remote_check <expected main> <expected tag names, each followed by a space>
remote_check() {
  local want=$1 want_tags=$2
  note "## the remote"
  run "$RUN/rmain" git ls-remote origin refs/heads/main
  local m
  m=$(cut -f1 "$RUN/rmain")
  check "origin's main is $1" same "$m" "$1"
  fixture "$RUN/ctl-rmain" '0000000000000000000000000000000000000000\trefs/heads/main\n'
  accept "the same reading of a planted all-zero main gives exactly the zero id, and the check refuses it" \
    eval 'same "$(cut -f1 "$RUN/ctl-rmain")" 0000000000000000000000000000000000000000 && not same "$(cut -f1 "$RUN/ctl-rmain")" "$want"'
  run "$RUN/rtags" git ls-remote --tags origin
  local names
  names=$(tag_names "$RUN/rtags")
  check "the remote's tags are exactly: $want_tags" same "$names" "$want_tags"
  fixture "$RUN/ctl-rtags" 'a\trefs/tags/v0.1.0\nb\trefs/tags/v0.1.1\nc\trefs/tags/v0.1.2\nc\trefs/tags/v0.1.2^{}\n'
  accept "the same reading of a planted list with a third tag gives exactly the three names, and the check refuses it" \
    eval 'same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 " && not same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 "'
  fixture "$RUN/ctl-rtags4" 'a\trefs/tags/v0.1.0\nb\trefs/tags/v0.1.1\nc\trefs/tags/v0.1.2\nd\trefs/tags/v0.1.3\n'
  accept "a planted list with a fourth tag reads exactly the four names, and the post-mode check refuses it" \
    eval 'same "$(tag_names "$RUN/ctl-rtags4")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.1.3 " && not same "$(tag_names "$RUN/ctl-rtags4")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 "'
}

# range_check <tip>: the list, the count, the straight line.
range_check() {
  note "## the range 7cf1b10..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is 7cf1b10" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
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
  run "$RUN/ctl-commit" git -C "$ctl" -c user.name=control -c user.email=control@example.invalid commit -q -m control
  run "$RUN/ctl-show" git -C "$ctl" rev-parse HEAD
  check "the planted commit's file is the fixture" cmp -s "$RUN/ctl-dashfile" <(git -C "$ctl" show HEAD:f.txt)
  SHOW="git -C <run>/ctl-repo grep -c -F $EMDASH_SHOWN HEAD"
  run "$RUN/ctl-grep" git -C "$ctl" grep -c -F "$EMDASH" HEAD
  accept "the same tree test finds U+2014 in the planted commit (exit 0, one file)" same "$RC:$(cat "$RUN/ctl-grep")" "0:HEAD:f.txt:1"
}

privacy_check() {
  note "## the privacy scan over the range"
  SHOW="scripts/privacy.sh --range 7cf1b10..$(git rev-parse --short=7 "$1")"
  run "$RUN/privacy" scripts/privacy.sh --range "$BASE_FULL..$1"
  check "the privacy scan exits 0" same "$RC" 0
  check "it prints PASS privacy" same "$(tail -n 1 "$RUN/privacy")" "PASS privacy"
  check "it scanned the range's $RCOUNT commits with 0 findings" grep -q -E "^privacy: $RCOUNT commit\(s\), [0-9]+ blob\(s\) scanned, 0 finding\(s\)$" "$RUN/privacy"
}

# The tool guard's controls, in both modes.
guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    eval 'same "$(tools_missing git emend-no-such-tool-m9p3)" emend-no-such-tool-m9p3 && not tools_missing emend-no-such-tool-m9p3 >/dev/null'
  accept "the tool guard refuses an empty tool list, and says so" \
    eval 'same "$(tools_missing)" "(no tool named)" && not tools_missing >/dev/null'
  # shellcheck disable=SC2086
  accept "this mode's tool list is not empty ($(echo $TOOLS | wc -w | tr -d ' ') tools) and the guard passes it" \
    eval '[ "$(echo $TOOLS | wc -w)" -gt 0 ] && tools_missing $TOOLS'
}

# release_check <tip>: the CHANGELOG heading, the 0.1.1 entry, the manifest
# and the lock at <tip>.
heading_ok() { [[ "$1" =~ ^##\ 0\.1\.2\ \(([0-9]{4}-[0-9]{2}-[0-9]{2})\)$ ]] && same "${BASH_REMATCH[1]}" "$2"; }
lock_version() { awk '$0 == "name = \"emend\"" { getline; print; exit }' "$1"; }
release_check() {
  local tip=$1
  note "## the release texts and the manifest at $(git rev-parse --short=7 "$tip")"
  run "$RUN/cl-head" bash -c 'git show "$1:CHANGELOG.md" | sed -n 3p' _ "$tip"
  SHOW="TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%cd $tip"
  run "$RUN/cl-date" env TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%cd "$tip"
  local h cdate
  h=$(cat "$RUN/cl-head"); cdate=$(cat "$RUN/cl-date")
  check "the date was read (YYYY-MM-DD)" eval '[[ "$cdate" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]'
  check "the CHANGELOG's first entry is '## 0.1.2 (<the commit's UTC date>)'" heading_ok "$h" "$cdate"
  accept "the heading check refuses '## 0.1.2 (unreleased)'" not heading_ok "## 0.1.2 (unreleased)" "$cdate"
  accept "the heading check refuses another version's heading" not heading_ok "## 0.1.3 ($cdate)" "$cdate"
  accept "the heading check refuses an empty heading" not heading_ok "" "$cdate"
  accept "the heading check passes a planted right heading" heading_ok "## 0.1.2 ($cdate)" "$cdate"
  run "$RUN/cl-num" git diff --numstat "$(git rev-parse "$tip^1")" "$tip" -- CHANGELOG.md
  check "the doc commit changes one CHANGELOG line (1 in, 1 out)" same "$(cut -f1,2 "$RUN/cl-num")" "$(printf '1\t1')"
  note "cl-rest-tip and cl-rest-base: git show <commit>:CHANGELOG.md from the line '## 0.1.1 ' to the end, at the tip and at 7cf1b10"
  git show "$tip:CHANGELOG.md" | sed -n '/^## 0\.1\.1 /,$p' >"$RUN/cl-rest-tip"
  git show "$BASE_FULL:CHANGELOG.md" | sed -n '/^## 0\.1\.1 /,$p' >"$RUN/cl-rest-base"
  SHOW="cmp <run>/cl-rest-tip <run>/cl-rest-base"
  run "$RUN/cl-cmp" cmp "$RUN/cl-rest-tip" "$RUN/cl-rest-base"
  check "the 0.1.1 entry and all below it are 7cf1b10's, byte for byte, and not empty" eval '[ "$RC" = 0 ] && [ -s "$RUN/cl-rest-tip" ]'
  run "$RUN/manifest" bash -c 'git show "$1:crates/emend/Cargo.toml" | grep -n "^version"' _ "$tip"
  check "the manifest's version is 0.1.2" same "$(cut -d: -f2- "$RUN/manifest")" 'version = "0.1.2"'
  git show "$tip:Cargo.lock" >"$RUN/lock"
  SHOW="awk '\$0 == \"name = \\\"emend\\\"\" { getline; print; exit }' <run>/lock"
  run "$RUN/lock-emend" awk '$0 == "name = \"emend\"" { getline; print; exit }' "$RUN/lock"
  check "the lock file's emend entry is 0.1.2" same "$(cat "$RUN/lock-emend")" 'version = "0.1.2"'
  fixture "$RUN/ctl-lock" '[[package]]\nname = "emend"\nversion = "0.1.1"\n'
  accept "the lock reader reads exactly version 0.1.1 from a planted entry, and the check refuses it" \
    eval 'same "$(lock_version "$RUN/ctl-lock")" "version = \"0.1.1\"" && not same "$(lock_version "$RUN/ctl-lock")" "version = \"0.1.2\""'
  accept "the lock reader reads nothing from an empty file" same "$(lock_version /dev/null)" ""
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is the close-out doc commit" same "$(git log -1 --format=%s HEAD)" "M9 part 3 close-out: commit planning docs and date the 0.1.2 entry"
  range_check "$head"
  check "the range holds 7 commits: ce847c5 bcc4d25 7622089 7bade30 ba39a74 3c3de77 and HEAD" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$head" | head -n 6 | tr '\n' ' ')$RCOUNT" "ce847c5 bcc4d25 7622089 7bade30 ba39a74 3c3de77 7"
  release_check "$head"
  messages_check "$head"
  privacy_check "$head"
  note "## the gate's hygiene step at HEAD"
  run "$RUN/hygiene" scripts/check.sh --only hygiene
  check "hygiene exits 0 and prints PASS hygiene" same "$RC:$(tail -n 1 "$RUN/hygiene")" "0:PASS hygiene"
  remote_check "$BASE_FULL" "refs/tags/v0.1.0 refs/tags/v0.1.1 "
  note "## no local tag v0.1.2 yet (the pre mode creates none)"
  run "$RUN/ltag" git tag -l v0.1.2
  check "git tag -l v0.1.2 prints nothing (exit 0)" same "$RC:$(bytes_of "$RUN/ltag")" "0:0"
  fixture "$RUN/ctl-ltag" 'v0.1.2\n'
  accept "the same reading of a planted tag line gives exactly 7 bytes, and the check refuses it" \
    eval 'same "$(bytes_of "$RUN/ctl-ltag")" 7 && not same "0:$(bytes_of "$RUN/ctl-ltag")" "0:0"'
  note "## the tree"
  run "$RUN/status" git status --porcelain
  check "the tree is clean (no status line)" same "$(bytes_of "$RUN/status")" 0
  fixture "$RUN/ctl-status" ' M ROADMAP.md\n'
  accept "the same reading of a planted status line gives exactly 14 bytes, and of a missing file 'missing'" \
    eval 'same "$(bytes_of "$RUN/ctl-status")" 14 && same "$(bytes_of "$RUN/ctl-nosuch")" missing'
  guard_controls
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
  remote_check "$head" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 "
  run "$RUN/rtag" git ls-remote origin refs/tags/v0.1.2
  check "origin's refs/tags/v0.1.2 is the pushed head, the commit main names" same "$(cut -f1 "$RUN/rtag")" "$head"
  run "$RUN/ltag" git rev-parse --verify refs/tags/v0.1.2
  check "the local tag v0.1.2 is the pushed head (lightweight: the ref names the commit itself)" same "$(cat "$RUN/ltag")" "$head"
  run "$RUN/ltag-type" git cat-file -t refs/tags/v0.1.2
  check "the tag's object is a commit (a lightweight tag)" same "$(cat "$RUN/ltag-type")" commit
  range_check "$head"
  release_check "$head"
  privacy_check "$head"
  note "## the whole-history scan at the tag (its counts beside the last whole-history run's)"
  run "$RUN/whole" scripts/privacy.sh --range v0.1.2
  local wrc=$RC wc wb wf
  check "the whole-history scan exits 0 and prints PASS privacy" same "$wrc:$(tail -n 1 "$RUN/whole")" "0:PASS privacy"
  read -r wc wb wf < <(sed -n -E 's/^privacy: ([0-9]+) commit\(s\), ([0-9]+) blob\(s\) scanned, ([0-9]+) finding\(s\)$/\1 \2 \3/p' "$RUN/whole")
  check "its summary was read (three counts)" eval '[[ "${wc:-}" =~ ^[0-9]+$ && "${wb:-}" =~ ^[0-9]+$ && "${wf:-}" =~ ^[0-9]+$ ]]'
  note "at v0.1.2: commits ${wc:-none}, blobs ${wb:-none}, findings ${wf:-none}; the last whole-history run (records/logs/m8p3-close/push.log line 2335, at v0.1.1): commits $LAST_WHOLE_COMMITS, blobs $LAST_WHOLE_BLOBS, findings 0"
  check "0 findings over the whole history at the tag, its commits and blobs no fewer than the last run's" \
    eval '[ "${wf:-x}" = 0 ] && [ "${wc:-0}" -ge "$LAST_WHOLE_COMMITS" ] && [ "${wb:-0}" -ge "$LAST_WHOLE_BLOBS" ]'
  fixture "$RUN/ctl-whole" 'privacy: 12 commit(s), 34 blob(s) scanned, 5 finding(s)\n'
  accept "the summary reader takes exactly 12 34 5 from a planted line, and reads nothing from an empty file" \
    eval 'same "$(sed -n -E "s/^privacy: ([0-9]+) commit\\(s\\), ([0-9]+) blob\\(s\\) scanned, ([0-9]+) finding\\(s\\)$/\\1 \\2 \\3/p" "$RUN/ctl-whole")" "12 34 5" && same "$(sed -n -E "s/^privacy: ([0-9]+) commit.*/x/p" /dev/null)" ""'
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
}

main() {
  header
  "$MODE"
  note "## summary"
  note "FINDING lines: $FINDINGS"
  note "checks and controls not as expected: $FAILS"
  note "run ended $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]; then note "$MODE log checks all as expected: yes"; else note "$MODE log checks all as expected: no"; fi
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
exit "${PIPESTATUS[0]}"
