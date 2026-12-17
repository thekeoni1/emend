#!/usr/bin/env bash
# specs/0066 close-out push (Milestone 11 part 6, release 0.3.0; planning's
# ruling S of 2026-12-16), built from specs/0065's close script
# (records/logs/m11p5-close/close.sh): its helpers, remote, range, message,
# identity, privacy, home-path, gate and visibility checks kept, with the
# base changed to 38bc04a; and from specs/0058's (records/logs/m10p5-close/
# close.sh) for the release: the manifests and the CHANGELOG heading, the
# packaging in an archive, the whole-history scan, the tag in post mode.
# Changed after dry run 1, alone: the expected other names of emend's
# package list gain examples/autofit_columns.rs and examples/repair_rows.rs,
# in its include since 9dac41c (specs/0059 P2), before this range.
#
# Changed for the logged pre run (ruling T 2), alone: the range gains the
# doc commit of ruling T (abe0c19), on the S 1 commit, so the range's list
# and count gain it; its GN check (the spec alone, with its hash); the
# checks of HEAD and its parents move one down: HEAD is that doc commit,
# HEAD^ the S 1 commit, HEAD^^ the doc commit of ruling S; the post mode's
# pushed head is that doc commit.
#
# It corrects the phase note of specs/0065 ruling AB 2: the header names
# this run's own phase directory, from PHASE. Pre and post modes. It pushes
# nothing, tags nothing and changes nothing in the repository: it reads
# <repo> and the remote, and writes only under <phase> and the build
# directory. The tag and the push are not in this script.
#
# Usage: bash <phase>/scripts/close.sh pre [<run dir name>]
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# Where it runs: from any current directory. It changes to <repo>
# (<home>/emend) itself and writes its log, named for the mode, into <run>,
# the run directory under <phase> whose name is given: for pre, "pre" or
# "dry" and a number; for post, "post" or "post" and a number. <run> must
# not exist (each directory is written once). The pre mode builds into P4's
# phase target (ruling S, "Use the P4 phase target"), <target-root>; it
# prints the free space and stops under 40 GiB before building, and
# removes nothing.
#
# Before it creates <run> it checks with command -v that every external
# tool the mode calls exists (specs/0051 ruling L 2). JSON is read by
# python3 -I -B from the saved files. No command's stderr is thrown away. A
# summary is always printed.
#
# The pre mode covers ruling S 4: ANTHROPIC_API_KEY unset and no registry
# token; the tree clean; HEAD the S 1 commit, holding README.md alone, its
# parent the doc commit of ruling S by rule GN with its two files; origin's
# main 38bc04a and an ancestor of HEAD; the remote's and the local tags the
# four of 0.2.0; the range 38bc04a..HEAD as an exact list; each message and
# tree; no home path in the range's messages; each commit's identity equal
# to 38bc04a's; the privacy scan over the range; the manifests and the lock
# at 0.3.0; the CHANGELOG's heading "## 0.3.0 (2026-12-17)", that date the
# UTC date of the run, the entries from 0.2.0 down unchanged since 38bc04a;
# nothing but records, planning documents and the S 1 lines of the README
# changed since P4's release commit 0c8cc0d; P4's text check at the tip
# with ruling R 2's figures, every cited record present; the gate at HEAD;
# packaging commands 1 to 3 of P4, offline, in an archive of HEAD; the
# whole-history private content scan at HEAD beside the last one's counts;
# the repository's visibility; the tree clean at the end.
#
# The post mode (ruling S 7): the pushed head is HEAD and the S 1 commit;
# the remote's main is it; the remote's tags are the four and v0.3.0, which
# names the pushed head; the local tag is lightweight; the range, its
# messages, the release checks again but the run date; the range's privacy
# scan and the whole-history scan at the tag; the ci and msrv runs of the
# pushed head read by gh run view --json, after the clock offset.
#
# Every check whose shell text is run with eval runs it in a subshell (sub,
# specs/0063 ruling P 2).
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
TOOLS_COMMON="git sha256sum readlink mkdir cat cut sed sort tr wc grep tail head xargs date cmp basename awk gh python3 comm"
TOOLS_PRE="$TOOLS_COMMON cp env bash cargo rustc df du tar"
TOOLS_POST="$TOOLS_COMMON"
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
readonly PHASE=$HOME/.cache/emend-build/m11p6-close
readonly RUN=$PHASE/$DIR
# P4's phase target, shared by P4's runs (ruling P 10) and this pre mode.
readonly TR=$HOME/.cache/emend-build/m11p6-p4/target
[ ! -e "$RUN" ] || { echo "the run directory $DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
readonly TEXTS=$PHASE/scripts/texts-close.py
cd "$REPO" || exit 2

readonly BASE_FULL=38bc04a13631635ea24cd36240a75a2384f4cc88
readonly AT='@'
readonly SL=/
readonly HOMEPAT="${SL}home${SL}|${SL}root${SL}|${SL}Users${SL}"
readonly HOMEPAT2="${SL}(home|root|Users)${SL}[A-Za-z0-9._-]"
readonly HOME_LINE="- No file holds a non-ASCII byte. The logs, draft and awk script hold no \`${SL}home${SL}\` path."
readonly COAUTH="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly TAGS_NOW="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 "
readonly TAG=v0.3.0
readonly TAGS_AFTER="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.3.0 "
readonly DOC_FULL=107fcf190bb5f4d968f5b26f208f0cd838a65084
readonly SUBJ_DOC="M11 part 6 P4: commit planning docs (0066 ruling S; ROADMAP)"
readonly SUBJ_TOP="M11 part 6 close-out: commit planning docs (0066 ruling T)"
readonly GN_T_FILE=specs/0066-excel-check-and-release-0-3-0.md
readonly GN_T_HASH=2b35ec118fed568b28aad8ee8a4d097aa70e3913955286a587fe23eae6d9c057
readonly SUBJ_HEAD="M11 part 6 P4: the README cites its source 5 again and states the rounds' cases exactly (0066 S 1)"
# The range 38bc04a..HEAD, exactly, in order (ruling S 4).
readonly WANT_LIST="da7796a 17163a1 52d303d 9e035ae d362aaa c177528 5fe8e8a 1822230 27f2939 3afd4fa e2aaa36 ab76df2 01d0893 1e85fa0 02f701f 61f707d ed5f721 2de74d6 c3f54df bf995f5 f53c09a 6d5618a eddd84b dd9cb97 7dd00e1 290264e 0959c41 1ccd475 a632d1e 7f807e2 778800b fa963ec 2590050 b3f3bc8 3458eec a13366e ab86310 b0a48f4 a3e037f 873e176 0b94c94 40c7fa9 30f2861 d41d579 e16abaa 6221dac d079ebe b5205d0 fe3abad 99393a0 e1f77d5 27fb052 f9a0860 cee8f63 b9096c6 778547d 4298adc b32eab2 c699aad 9ea833d 0c8cc0d 9f1970e 107fcf1 d4af471 abe0c19 "
readonly WANT_COUNT=65
readonly GN_FILES="ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "
readonly GN_HASHES="d07a7ed061c0e81043a23eecb8b0231875adf26776d6e91475568163e70c3109 30da0cb3bffd668e6973ce307ab77e2f4a0472a827127e916877719d25d167da "
# P4's release commit (the logged run, ruling R 3) and the commit before its
# fill (the texts with their markers).
readonly REL_FULL=0c8cc0d
readonly PREFILL=9ea833d
readonly HEADING_DATE=2026-12-17
# Ruling R 2's figures, the logged run's (records/logs/m11p6-p4/README.md).
readonly FIGURES="budget 456344|under 2408|numfmt 52544|autofit 103976|autofit_read 53872|cache 11420|calc_eval 249828|calc_recalc 403416|excel_read 1640|excel_agree 1633|excel_differ 3|excel_kept 2|excel_refused 2|all_read 263528|all_agree 263043|all_differ 175"
# The last whole-history scan: records/logs/m10p5-close/post.log line 1474,
# at v0.2.0.
readonly LAST_WHOLE_COMMITS=1077
readonly LAST_WHOLE_BLOBS=5103
# The packaging lists at P4 (records/logs/m11p6-p4/run.log, commands 1 and 2).
readonly WANT_PKG_EMEND=92
readonly WANT_PKG_CALC=39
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
  note "## the range 38bc04a..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  check "the commit count was read (digits)" digits "$RCOUNT"
  note "the range's commit count: $RCOUNT"
  check "the range holds exactly $WANT_COUNT commits" same "$RCOUNT" "$WANT_COUNT"
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is exactly, in order: $WANT_LIST" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1" | tr '\n' ' ')" "$WANT_LIST"
  accept "the same list check refuses the list with its last commit left out" not same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1^" | tr '\n' ' ')" "$WANT_LIST"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is 38bc04a" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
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
# 38bc04a's, the last commit on origin's main, the repository's public one;
# compared by hash, never printed (the privacy scan checks the identities themselves).
identity_check() {
  note "## each commit's author and committer identity, against 38bc04a's (the repository's public one, on origin's main) (compared by sha256 of git's bytes, not printed; specs/0054 ruling F 1)"
  local fmt='%an%x00%ae%x00%cn%x00%ce' base_id c n=0 differ=0
  base_id=$(ident_of log -1 --format="$fmt" "$BASE_FULL")
  check "38bc04a's identity was read (a sha256)" sub '[[ "$base_id" =~ ^[0-9a-f]{64}$ ]]'
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    n=$((n + 1))
    if same "$(ident_of log -1 --format="$fmt" "$c")" "$base_id"; then :; else
      differ=$((differ + 1))
      note "identity differs from 38bc04a's at $(git rev-parse --short=7 "$c")"
    fi
  done
  note "identity: $n commits compared, $differ differ"
  check "every commit of the range ($RCOUNT) was compared, and exactly 0 differ" same "$n:$differ" "$RCOUNT:0"
  check "git wrote nothing to stderr for the real reads (<run>/ident.err is 0 bytes)" same "$(bytes_of "$RUN/ident.err")" 0
  accept "the planted control commit's identity hashes exactly the bytes control NUL <CTL_EMAIL> NUL control NUL <CTL_EMAIL> and git's closing newline (the NULs kept)" \
    same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control\0%s\0control\0%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and that hash differs from the hash of the same fields run together (the NULs dropped)" \
    not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control%scontrol%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and from 38bc04a's" not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$base_id"
  accept "an unknown commit reads as exactly 'error', never as a hash" same "$(ident_of log -1 --format="$fmt" 0000000000000000000000000000000000000001)" error
  accept "and git's stderr for it went to <run>/ident.err (not empty)" sub '[ -s "$RUN/ident.err" ]'
  note "<run>/ident.err, as written:"
  sed 's/^/#   /' "$RUN/ident.err"
}
privacy_check() {
  note "## the privacy scan over the range (identities, messages, paths and blobs)"
  SHOW="scripts/privacy.sh --range 38bc04a..$(git rev-parse --short=7 "$1")"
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
  SHOW="git log --format=%B 38bc04a..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT: the home, root and Users directories>'"
  run "$RUN/home-msgs" bash -c 'git log --format=%B "$1..$2" | grep -c -E "$3"' _ "$BASE_FULL" "$1" "$HOMEPAT"
  check "the first pattern finds 0 lines of the range's messages (grep -c 0, exit 1)" same "$RC:$(cat "$RUN/home-msgs")" "1:0"
  SHOW="git log --format=%B 38bc04a..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT2: the home, root and Users directories followed by a name character>'"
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
# ancestor_check <tip>: origin's main (as fetched) is 38bc04a and an ancestor.
ancestor_check() {
  note "## origin's main is 38bc04a and an ancestor of HEAD"
  run "$RUN/anc" git merge-base --is-ancestor "$BASE_FULL" "$1"
  check "38bc04a is an ancestor of HEAD (exit 0)" same "$RC" 0
  run "$RUN/anc-ctl" git merge-base --is-ancestor "$1" "$BASE_FULL"
  accept "the same test refuses HEAD as an ancestor of 38bc04a (exit 1)" same "$RC" 1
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
  SHOW="CARGO_TARGET_DIR=<target-root> scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TR" scripts/check.sh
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


header() {
  note "specs/0066 close-out, $MODE log (specs/0066-excel-check-and-release-0-3-0.md, planning's ruling S; built from specs/0065's close-out driver with specs/0058's release checks)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <home>/.cache/emend-build/m11p6-p4/target, P4's phase target (ruling S)"
  note "root: <run> stands for <phase>/$DIR, this run's directory"
  # specs/0065 ruling AB 2: the phase named from PHASE, never typed.
  note "root: <phase> stands for <home>/${PHASE#"$HOME"/}, the phase's directory"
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
  if [ "$MODE" = pre ]; then
    note "the helper <phase>/scripts/texts-close.py, sha256 $(sha256sum <"$TEXTS" | cut -d' ' -f1), as run:"
    sed 's/^/#     /' "$TEXTS"
  fi
}

# The CHANGELOG heading, the entries below it, the manifests and the lock.
heading_of() { grep -m 1 -E '^## ' "$1"; }
heading_ok() { [[ "$1" =~ ^##\ 0\.3\.0\ \(([0-9]{4}-[0-9]{2}-[0-9]{2})\)$ ]] && same "${BASH_REMATCH[1]}" "$2"; }
lock_version() { awk -v n="name = \"$2\"" '$0 == n { getline; print; exit }' "$1"; }
from_020() { sed -n '/^## 0\.2\.0 (/,$p' "$1"; }
release_check() {
  local tip=$1 h today
  note "## the CHANGELOG heading, the entries from 0.2.0 down, the manifests and the lock at $(git rev-parse --short=7 "$tip")"
  git show "$tip:CHANGELOG.md" >"$RUN/changelog"
  git show "$BASE_FULL:CHANGELOG.md" >"$RUN/changelog-base"
  h=$(heading_of "$RUN/changelog")
  note "the CHANGELOG's first heading: $h"
  check "it is '## 0.3.0 ($HEADING_DATE)' (ruling R 1)" heading_ok "$h" "$HEADING_DATE"
  if [ "$MODE" = pre ]; then
    today=$(date -u +%Y-%m-%d)
    note "the UTC date of this run: $today"
    check "the heading's date is the UTC date of the run (ruling S 4)" heading_ok "$h" "$today"
  fi
  accept "the heading check refuses '## Unreleased'" not heading_ok "## Unreleased" "$HEADING_DATE"
  accept "the heading check refuses the day before, 2026-12-16" not heading_ok "## 0.3.0 (2026-12-16)" "$HEADING_DATE"
  accept "the heading check refuses another version's heading" not heading_ok "## 0.2.0 ($HEADING_DATE)" "$HEADING_DATE"
  accept "the heading check refuses an empty heading" not heading_ok "" "$HEADING_DATE"
  accept "the heading check passes a planted right heading" heading_ok "## 0.3.0 ($HEADING_DATE)" "$HEADING_DATE"
  from_020 "$RUN/changelog" >"$RUN/changelog-020"
  from_020 "$RUN/changelog-base" >"$RUN/changelog-base-020"
  check "the entries from '## 0.2.0 (' down are 38bc04a's, byte for byte, and not empty" eval '[ -s "$RUN/changelog-020" ] && cmp -s "$RUN/changelog-020" "$RUN/changelog-base-020"'
  fixture "$RUN/ctl-cl" '## 0.3.0 (x)\na\n## 0.2.0 (y)\nb\n'
  accept "the same reading of a planted file gives exactly its 0.2.0 entry" same "$(from_020 "$RUN/ctl-cl" | tr '\n' '|')" "## 0.2.0 (y)|b|"
  local c
  for c in emend emend-calc; do
    check "crates/$c/Cargo.toml reads version 0.3.0" grep -q -x 'version = "0.3.0"' <(git show "$tip:crates/$c/Cargo.toml")
  done
  git show "$tip:Cargo.lock" >"$RUN/lock"
  check "the lock reads emend 0.3.0 and emend-calc 0.3.0" same "$(lock_version "$RUN/lock" emend)|$(lock_version "$RUN/lock" emend-calc)" 'version = "0.3.0"|version = "0.3.0"'
  fixture "$RUN/ctl-lock" '[[package]]\nname = "emend"\nversion = "0.2.0"\n'
  accept "the lock reading of a planted 0.2.0 entry is refused" not same "$(lock_version "$RUN/ctl-lock" emend)" 'version = "0.3.0"'
}

# since_release <tip>: nothing but records, planning documents and the S 1
# lines of the README changed since P4's release commit.
s1_want() {
  cat <<'EOF'
-ceiling of 458752 [11]. Each row's commit is in
-[Measurements][measurements].
+ceiling of 458752 [11]. At 0.2.0 it measured 456360 [5]. Each row's
+commit is in [Measurements][measurements].
-  calculated 1045 generated cases in two rounds. Each difference
-  from `emend-calc` was fixed or is a stated limit, and the fixed
-  code leaves none against Excel's values of the second round [10].
+  calculated generated cases in two rounds, 1045 in the second. Each
+  difference from `emend-calc` was fixed or is a stated limit, and
+  the fixed code leaves none against Excel's values of the second
+  round [10].
EOF
}
changed_lines() { grep -E '^[-+]' "$1" | grep -v -E '^(\+\+\+|---) '; }
since_release() {
  local tip=$1
  note "## what changed since P4's release commit $REL_FULL (ruling S 3)"
  run "$RUN/since-rel" git diff --name-only "$REL_FULL" "$tip"
  check "the paths changed since $REL_FULL are README.md, ROADMAP.md, the spec and P4's record alone" eval '[ -s "$RUN/since-rel" ] && same "$(grep -v -E "^records/logs/m11p6-p4/" "$RUN/since-rel" | sort | tr "\n" " ")" "README.md ROADMAP.md specs/0066-excel-check-and-release-0-3-0.md "'
  SHOW="git diff -U0 $REL_FULL <tip> -- README.md"
  run "$RUN/s1-diff" git diff -U0 "$REL_FULL" "$tip" -- README.md
  changed_lines "$RUN/s1-diff" >"$RUN/s1-changed"
  s1_want >"$RUN/s1-want"
  check "the README's changed lines since $REL_FULL are ruling S 1's, exactly" eval '[ -s "$RUN/s1-changed" ] && cmp -s "$RUN/s1-changed" "$RUN/s1-want"'
  fixture "$RUN/ctl-s1" '+++ b/README.md\n-a\n+b\n'
  accept "the line reading of a planted diff gives exactly its two changed lines" same "$(changed_lines "$RUN/ctl-s1" | tr '\n' '|')" "-a|+b|"
}

# texts_run <tip>: P4's text check at the tip with ruling R 2's figures
# (ruling S 4): the texts before P4's fill, with ruling S 1's two edits,
# filled with the figures, are the texts at the tip, whitespace aside.
texts_run() {
  local tip=$1 B=$RUN/before f
  note "## P4's text check at $(git rev-parse --short=7 "$tip") with ruling R 2's figures"
  mkdir -p "$B/docs" "$B/crates/emend-calc"
  for f in README.md docs/calculation.md docs/measurements.md docs/autofit.md CHANGELOG.md crates/emend-calc/README.md; do
    git show "$PREFILL:$f" >"$B/$f"
  done
  SHOW="python3: ruling S 1's two edits into <run>/before/README.md (each text found once)"
  run "$RUN/s1-apply" python3 -I -B -c '
import sys
f = sys.argv[1]
s = open(f).read()
for old, new in [
    ("ceiling of 458752 [11]. Each row", "ceiling of 458752 [11]. At 0.2.0 it measured 456360 [5]. Each row"),
    ("calculated 1045 generated cases in two rounds.", "calculated generated cases in two rounds, 1045 in the second."),
]:
    if s.count(old) != 1:
        sys.exit("not found once: " + old)
    s = s.replace(old, new)
open(f, "w").write(s)
print("applied 2")
' "$B/README.md"
  check "both edits were applied (exit 0)" same "$RC:$(cat "$RUN/s1-apply")" "0:applied 2"
  tr '|' '\n' <<<"$FIGURES" | tr ' ' '\t' >"$RUN/values"
  SHOW="python3 -I -B <phase>/scripts/texts-close.py <repo> <run>/values <run>/before"
  run "$RUN/texts" python3 -I -B "$TEXTS" "$REPO" "$RUN/values" "$RUN/before"
  check "the text check exits 0 with no figure finding" same "$RC:$(grep -c '^finding ' "$RUN/texts")" "0:0"
  check "every cited record is present, no exception" grep -q -x 'ok every cited record is in the tree' "$RUN/texts"
  sed -E 's/^budget\t.*/budget\t456360/' "$RUN/values" >"$RUN/ctl-values"
  python3 -I -B "$TEXTS" "$REPO" "$RUN/ctl-values" "$RUN/before" >"$RUN/ctl-texts" 2>&1
  accept "the same check over a planted budget of 456360 names the texts that carry the budget as findings (README, measurements, CHANGELOG: 3)" same "$(grep -c -E '^finding [^:]+: a figure' "$RUN/ctl-texts")" 3
}

# packaging <tip>: P4's commands 1 to 3, offline, in an archive of <tip>.
packaging() {
  local tip=$1 n
  note "## packaging commands 1 to 3 of P4, offline, in an archive of $(git rev-parse --short=7 "$tip") (ruling S 4)"
  mkdir -p "$RUN/arch"
  SHOW="git archive --format=tar <tip> | tar -x -C <run>/arch"
  run "$RUN/arch-x" bash -c 'git archive --format=tar "$1" | tar -x -C "$2"' _ "$tip" "$RUN/arch"
  check "the archive is extracted (exit 0, both manifests there)" eval '[ "$RC" = 0 ] && [ -s "$RUN/arch/crates/emend/Cargo.toml" ] && [ -s "$RUN/arch/crates/emend-calc/Cargo.toml" ]'
  SHOW="git -C <run>/arch rev-parse --show-toplevel"
  run "$RUN/arch-git" git -C "$RUN/arch" rev-parse --show-toplevel
  check "no repository holds the archive (rev-parse fails)" not same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root> cargo package -p emend --list --offline)"
  run "$RUN/pkg-1" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$RUN/arch" "$TR"
  check "command 1 exits 0" same "$RC" 0
  n=$(wc -l <"$RUN/pkg-1" | tr -d ' ')
  check "its list holds $WANT_PKG_EMEND names, as at P4" same "$n" "$WANT_PKG_EMEND"
  grep -E '^(src|template)/' "$RUN/pkg-1" | sort >"$RUN/list-src"
  git ls-tree -r --name-only "$tip" crates/emend/src crates/emend/template | sed 's#^crates/emend/##' | sort >"$RUN/tree-src"
  check "its src/ and template/ names are the tree's files there, exactly" eval '[ -s "$RUN/list-src" ] && cmp -s "$RUN/list-src" "$RUN/tree-src"'
  check "its other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT, README.md and the examples autofit_columns.rs and repair_rows.rs alone" same "$(grep -v -E '^(src|template)/' "$RUN/pkg-1" | sort | tr '\n' ' ')" "Cargo.lock Cargo.toml Cargo.toml.orig LICENSE-APACHE LICENSE-MIT README.md examples/autofit_columns.rs examples/repair_rows.rs "
  check "the README packaged with emend is the tip's README.md" cmp -s "$RUN/arch/README.md" <(git show "$tip:README.md")
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root> cargo package -p emend-calc --list --offline)"
  run "$RUN/pkg-2" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend-calc --list --offline' _ "$RUN/arch" "$TR"
  check "command 2 exits 0" same "$RC" 0
  n=$(wc -l <"$RUN/pkg-2" | tr -d ' ')
  check "its list holds $WANT_PKG_CALC names, as at P4" same "$n" "$WANT_PKG_CALC"
  grep -E '^src/' "$RUN/pkg-2" | sort >"$RUN/list-calc-src"
  git ls-tree -r --name-only "$tip" crates/emend-calc/src | sed 's#^crates/emend-calc/##' | sort >"$RUN/tree-calc-src"
  check "its src/ names are the tree's files there, exactly" eval '[ -s "$RUN/list-calc-src" ] && cmp -s "$RUN/list-calc-src" "$RUN/tree-calc-src"'
  check "its other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT, README.md and examples/recalculate.rs alone" same "$(grep -v -E '^src/' "$RUN/pkg-2" | sort | tr '\n' ' ')" "Cargo.lock Cargo.toml Cargo.toml.orig LICENSE-APACHE LICENSE-MIT README.md examples/recalculate.rs "
  check "the README packaged with emend-calc is the tip's crates/emend-calc/README.md" cmp -s "$RUN/arch/crates/emend-calc/README.md" <(git show "$tip:crates/emend-calc/README.md")
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root> cargo package -p emend -p emend-calc --offline)"
  run "$RUN/pkg-3" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend -p emend-calc --offline' _ "$RUN/arch" "$TR"
  check "command 3 exits 0" same "$RC" 0
  check "it packaged $WANT_PKG_EMEND files of emend and $WANT_PKG_CALC of emend-calc, and verified both" eval 'grep -q -E "^ *Packaged $WANT_PKG_EMEND files" "$RUN/pkg-3" && grep -q -E "^ *Packaged $WANT_PKG_CALC files" "$RUN/pkg-3" && same "$(grep -c -E "^ *Verifying emend(-calc)? v0\.3\.0 " "$RUN/pkg-3")" 2'
  check "no command shows a request (no Updating, Downloading, Downloaded or Uploading line)" same "$(cat "$RUN/pkg-1" "$RUN/pkg-2" "$RUN/pkg-3" | grep -c -E '^ *(Updating|Downloading|Downloaded|Uploading) ')" 0
  note "command 3's warning lines:"
  grep -E '^warning' "$RUN/pkg-3" | sed 's/^/#   /'
  fixture "$RUN/ctl-pkg" '    Updating crates.io index\n'
  accept "the request reading finds a planted Updating line" same "$(grep -c -E '^ *(Updating|Downloading|Downloaded|Uploading) ' "$RUN/ctl-pkg")" 1
}

# whole_check <label> <rev>: the whole-history scan, its counts beside the
# last whole-history run's.
whole_check() {
  note "## the whole-history private content scan at $1 (its counts beside the last whole-history run's)"
  SHOW="scripts/privacy.sh --range $1"
  run "$RUN/whole" scripts/privacy.sh --range "$2"
  local wrc=$RC wc wb wf
  check "the whole-history scan exits 0 and prints PASS privacy" same "$wrc:$(tail -n 1 "$RUN/whole")" "0:PASS privacy"
  read -r wc wb wf < <(sed -n -E 's/^privacy: ([0-9]+) commit\(s\), ([0-9]+) blob\(s\) scanned, ([0-9]+) finding\(s\)$/\1 \2 \3/p' "$RUN/whole")
  note "at $1: commits ${wc:-none}, blobs ${wb:-none}, findings ${wf:-none}; the last whole-history run (records/logs/m10p5-close/post.log line 1474, at v0.2.0): commits $LAST_WHOLE_COMMITS, blobs $LAST_WHOLE_BLOBS, findings 0"
  check "0 findings over the whole history, its commits and blobs no fewer than the last run's" \
    sub '[ "${wf:-x}" = 0 ] && [ "${wc:-0}" -ge "$LAST_WHOLE_COMMITS" ] && [ "${wb:-0}" -ge "$LAST_WHOLE_BLOBS" ]'
  check "its commits are no fewer than the last run's $LAST_WHOLE_COMMITS and this range's $WANT_COUNT ($((LAST_WHOLE_COMMITS + WANT_COUNT)))" sub '[ "${wc:-0}" -ge "$((LAST_WHOLE_COMMITS + WANT_COUNT))" ]'
  fixture "$RUN/ctl-whole" 'privacy: 12 commit(s), 34 blob(s) scanned, 5 finding(s)\n'
  accept "the count reading of a planted line gives exactly 12 34 5" same "$(sed -n -E 's/^privacy: ([0-9]+) commit\(s\), ([0-9]+) blob\(s\) scanned, ([0-9]+) finding\(s\)$/\1 \2 \3/p' "$RUN/ctl-whole")" "12 34 5"
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  note "## HEAD and the tree at the start"
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is the doc commit of ruling T" same "$(git log -1 --format=%s HEAD)" "$SUBJ_TOP"
  check "HEAD^ is the S 1 commit" same "$(git log -1 --format=%s HEAD^)" "$SUBJ_HEAD"
  check "HEAD^^ is the doc commit of ruling S ${DOC_FULL:0:7}" sub 'same "$(git rev-parse HEAD^^)" "$DOC_FULL" && same "$(git log -1 --format=%s "$DOC_FULL")" "$SUBJ_DOC"'
  run "$RUN/head-files" git diff --name-only "HEAD^^" "HEAD^"
  check "the S 1 commit holds README.md alone" same "$(names "$RUN/head-files")" "README.md "
  note "## the doc commit of ruling T by rule GN (ruling T 2)"
  run "$RUN/gn-t-files" git diff --name-only "HEAD^" HEAD
  check "the doc commit of ruling T holds exactly: $GN_T_FILE" same "$(names "$RUN/gn-t-files")" "$GN_T_FILE "
  check "$GN_T_FILE at HEAD has the brief's sha256" same "$(git show "HEAD:$GN_T_FILE" | sha256sum | cut -d' ' -f1)" "$GN_T_HASH"
  check "the message names $GN_T_FILE with that sha256 (rule GN)" gn_ok HEAD "$GN_T_FILE"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  remote_check "$BASE_FULL" "$TAGS_NOW"
  ancestor_check "$head"
  ltags_check
  range_check "$head"
  gn_check "$DOC_FULL"
  messages_check "$head"
  home_check "$head"
  identity_check "$head"
  privacy_check "$head"
  release_check "$head"
  since_release "$head"
  texts_run "$head"
  if free_check; then
    gate_run
    packaging "$head"
  else
    note "stopped before building: the gate and the packaging did not run"
  fi
  whole_check HEAD "$head"
  visibility_check
  email_self
  note "## the tree at the end"
  run "$RUN/status" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status")" 0
  check "HEAD did not move during the run" same "$(git rev-parse HEAD)" "$head"
  run "$RUN/ltags-end" git tag -l
  check "no tag was made: the local tags are still the four" same "$(sed 's#^#refs/tags/#' "$RUN/ltags-end" | sort | tr '\n' ' ')" "$TAGS_NOW"
  note "info: <target-root> holds $(du -sb "$TR" | cut -f1) bytes at the end; nothing is removed"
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
  check "the pushed head is the doc commit of ruling T" same "$(git log -1 --format=%s "$head")" "$SUBJ_TOP"
  remote_check "$head" "$TAGS_AFTER"
  run "$RUN/rtag" git ls-remote origin "refs/tags/$TAG"
  check "origin's refs/tags/$TAG is the pushed head, the commit main names" same "$(cut -f1 "$RUN/rtag")" "$head"
  run "$RUN/ltag" git rev-parse --verify "refs/tags/$TAG"
  check "the local tag $TAG is the pushed head" same "$(cat "$RUN/ltag")" "$head"
  run "$RUN/ltag-type" git cat-file -t "refs/tags/$TAG"
  check "the tag's object is a commit (a lightweight tag)" same "$(cat "$RUN/ltag-type")" commit
  run "$RUN/ltags" git tag -l
  check "the local tags are exactly the four and $TAG" same "$(sed 's#^#refs/tags/#' "$RUN/ltags" | sort | tr '\n' ' ')" "$TAGS_AFTER"
  range_check "$head"
  messages_check "$head"
  home_check "$head"
  privacy_check "$head"
  release_check "$head"
  whole_check "$TAG" "$TAG"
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
  python3 -I -B -c "$JSONPY" id "$RUN/ctl-list-empty.json" >"$RUN/ctl-id-out" 2>"$RUN/ctl-id-err"
  local idrc=$?
  accept "the id reader exits non-zero on a planted empty run list, prints nothing, and says why on stderr" \
    sub 'not same "$idrc" 0 && same "$(wc -c <"$RUN/ctl-id-out" | tr -d " ")" 0 && same "$(cat "$RUN/ctl-id-err")" "expected one run, found 0"'
  guard_controls
  null_scan
  log_home_check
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
  [ "$FAILS" -eq 0 ] && [ "$FINDINGS" -eq 0 ]
}

scrub() { sed -u -e "s#$TR#<target-root>#g" -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g"; }
{ main "$@"; rc=$?; note "script exit status: $rc"; exit "$rc"; } 2>&1 | scrub >"$RUN/$MODE.log"
rc=${PIPESTATUS[0]}
homes=$(grep -c -F "$HOME/" "$RUN/$MODE.log")
homes1=$(grep -c -E "$HOMEPAT" "$RUN/$MODE.log")
homes2=$(grep -c -E "$HOMEPAT2" "$RUN/$MODE.log")
echo "# home paths in the whole log above (the home directory followed by /; the first pattern; the second): $homes; $homes1; $homes2" >>"$RUN/$MODE.log"
[ "$homes:$homes1:$homes2" = "0:0:0" ] || rc=1
exit "$rc"
