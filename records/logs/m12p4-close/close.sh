#!/usr/bin/env bash
# specs/0071 close-out push (Milestone 12 part 4, release 0.4.0; planning's
# ruling AA of 2026-12-25), built from the close-out driver of 0.3.0
# (records/logs/m11p6-close/close.sh). Pre and post modes. It pushes nothing,
# tags nothing and changes nothing in the repository: it reads <repo> and the
# remote, and writes only under <phase>. The tag and the push are not in this
# script, and no command of it names either crate to the registry (AA 7).
#
# Usage: bash <phase>/scripts/close.sh pre [<run dir name>]
#        bash <phase>/scripts/close.sh post <pushed head> [<run dir name>]
#
# It changes to <repo> (<home>/emend) itself and writes its log, named for the
# mode, into <run>, the run directory under <phase> whose name is given: for
# pre, "pre" or "dry" and a number; for post, "post" or "post" and a number.
# <run> must not exist (each directory is written once). Before it creates
# <run> it checks that every external tool the mode calls exists. JSON is read
# by python3 -I -B from the saved files. No command's stderr is thrown away. A
# summary is always printed.
#
# Changed from the driver of 0.3.0:
# - the base is 6f23cdd, the tags are the five to v0.3.0, the tag is v0.4.0;
#   the range's messages may end with either of two Co-Authored-By lines, as
#   the range holds commits of two models;
# - the doc commit of ruling AA is checked by rule GN with its two files;
# - since the logged run of P4 at 2847df8 only ROADMAP.md, the spec and P4's
#   record changed;
# - P4's text check is the committed one (records/logs/m12p4-p4/texts.py),
#   with that run's figures;
# - each packaging command's exit status is checked. They are commands 1 to 3
#   of P4, offline. Command 4, the publish dry run, names emend to the
#   registry and is left out (AA 7), as at 0.3.0's close-out;
# - in the pre mode the gate, the packaging and the whole-history scan run side
#   by side, the two that build in their own directories under <run>/target
#   with 8 jobs each. Each lane's output stands in the log whole, in its place.
#   <run>/target is removed at the end.
#
# Changed after the trial (ruling AB 3), alone: the range gains the doc commit
# of ruling AB on that of ruling AA, so the list and its count gain it; HEAD is
# that commit, checked by rule GN with the spec alone; HEAD^ is the doc commit
# of ruling AA, whose GN check moves one down with it.
#
# The pre mode covers ruling AA 2: the gate, the text check of P4 with its
# figures, the packaging commands, the private content scan over the whole
# history, and a check that the changelog's date is the UTC date of the run;
# and what the driver of 0.3.0 read: no key and no registry token in the
# environment, the tree clean, origin's main and tags, the local tags, the
# range as an exact list, each message and tree, one identity, the range's
# privacy scan, the manifests and the lock at 0.4.0, the changelog from 0.3.0
# down unchanged, the repository public. A trial of the pre mode before
# 2026-12-26 UTC reads "no" at the date check alone (AA 3).
#
# The post mode (AA 6): the pushed head is HEAD; the remote's main is it; the
# remote's tags are the five and v0.4.0, which names it; the local tag is
# lightweight; the range, its messages, the release checks but the run date;
# the two privacy scans; the ci and msrv runs of the pushed head.
#
# Log form (specs/0050 ruling H): a line "$ <command>" is followed by that
# command's own output and nothing else; every line the script itself prints
# begins "# ". A check prints "# <what>: as-expected" or "# <what>: no"; a
# control "# control: <what>: ..."; a result that is not a failure of the run
# prints "# FINDING: ...". The roots <target-root>, <run>, <phase>, <repo> and
# <home> stand in for the paths.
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
TOOLS_PRE="$TOOLS_COMMON cp env bash cargo rustc df du tar rm"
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
readonly PHASE=$HOME/.cache/emend-build/m12p4-close
readonly RUN=$PHASE/$DIR
# The build directories of the lanes, removed at the end of the pre mode.
readonly TR=$RUN/target
export CARGO_BUILD_JOBS=8
[ ! -e "$RUN" ] || { echo "the run directory $DIR exists; each run directory is written once" >&2; exit 2; }
mkdir -p "$RUN" || exit 2
SELF=$(readlink -f "$0")
readonly P4=records/logs/m12p4-p4
cd "$REPO" || exit 2

readonly BASE_FULL=6f23cdd5033b986a6c17baca896d732e1b6a1f19
readonly AT='@'
readonly SL=/
readonly HOMEPAT="${SL}home${SL}|${SL}root${SL}|${SL}Users${SL}"
readonly HOMEPAT2="${SL}(home|root|Users)${SL}[A-Za-z0-9._-]"
readonly HOME_LINE="- No file holds a non-ASCII byte. The logs, draft and awk script hold no \`${SL}home${SL}\` path."
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply${AT}anthropic.com>"
readonly COAUTH2="Co-Authored-By: Claude Opus 5.5 <noreply${AT}anthropic.com>"
readonly TAGS_NOW="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.3.0 "
readonly TAG=v0.4.0
readonly TAGS_AFTER="refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.3.0 refs/tags/v0.4.0 "
readonly SUBJ_AA="M12 part 4: P4 verified, the close-out ruled (0071 ruling AA)"
readonly SUBJ_TOP="M12 part 4: the close-out's trial verified (0071 ruling AB)"
readonly GN_AB_FILE=specs/0071-excel-check-and-release-0-4-0.md
readonly GN_AB_HASH=c161ef17959e6c0caa29215f16cdaab6c726eda3b8ec823f5efde17db1dea06c
# The range 6f23cdd..HEAD, exactly, in order (ruling AA 1).
readonly WANT_LIST="7c9b5fd 39e8464 6a11143 41b23f4 58b7fcf 1bcc254 72d8797 7f0ab24 a4ae8e5 698839a 8d2a1fc 11b343b 8816ac6 68b9fe2 d251855 72377c3 11cbf7f bca04c4 d98b965 c14569d efebb7f de65abb 6c477ab adaa354 9c6832f 9cb4688 ea7f9b4 0fcdbeb 59ae5a8 dc88939 2071fe1 5e38e98 8a25442 53e8008 686f956 04dadef a00eb7e 0aea17a fe394d7 21c223d fb308fc 9b050e5 e94b7a2 a9c0158 71aab34 2bc2757 3eacd82 ad99fe4 9e75cf0 a670e73 6d43e2c 8634cda c436468 9d61e1d 393d992 f37eedb db93d17 a85f985 293dbfe 998594b a68d5d1 2922c4e c0dbfd4 6eff067 94bedcd 4449707 2069750 59d5e63 fda2130 e5e4476 02adf0d ac5725f c769804 b26a718 c21f911 0cb89dd d9a9cb5 3016f98 e074e05 299ff15 022f2b8 35125dd 2847df8 fc5bfef 89020b5 c819ec8 "
readonly WANT_COUNT=86
readonly GN_FILES="ROADMAP.md specs/0071-excel-check-and-release-0-4-0.md "
readonly GN_HASHES="91a05c36d3b5d666f2f9294609ab5191796920074d01ecc5013366f5f37209a5 f89592b1977cedf853082c4e82f41a64894f48f240678d8cfa259a175b6ed4d7 "
# The commit of P4's logged run, and the commit before P4's texts.
readonly REL_FULL=2847df8
readonly PRE_P4=59d5e63
readonly HEADING_DATE=2026-12-26
readonly NOTE_SHA=610f4755c4cd7425050ee45cffad6d245daa69633e9e65d7023bf98da6d0ba6c
readonly IC_RECORD=records/compare-ironcalc-2026-12-25-299ff15.md
# The logged run's figures (records/logs/m12p4-p4/README.md and run.log).
readonly FIGURES="budget 456360|under 2392|numfmt 52528|autofit 103960|autofit_read 53856|cache 11420|calc_eval 332940|calc_recalc 481428|excel_read 1640|excel_agree 1633|excel_differ 3|excel_kept 2|excel_refused 2|all_read 263528|all_agree 263043|all_differ 175"
# The last whole-history scan: records/logs/m11p6-close/post.log line 2409,
# at v0.3.0.
readonly LAST_WHOLE_COMMITS=1277
readonly LAST_WHOLE_BLOBS=5988
# The packaging lists at P4 (records/logs/m12p4-p4/run.log, commands 1 and 2).
readonly WANT_PKG_EMEND=92
readonly WANT_PKG_CALC=49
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
# blank line) holds one line of the form "Name: value", and it is one of
# the two Co-Authored-By lines, the message's last; no line anywhere is a
# Claude-Session line (specs/0063 ruling P 1).
message_ok() {
  local m=$1 last
  [ -z "$(printf "%s" "$m" | LC_ALL=C tr -d "\n -~")" ] || return 1
  last=$(printf "%s\n" "$m" | awk 'BEGIN { RS = ""} { p = $0 } END { print p }')
  [ "$(printf "%s\n" "$last" | grep -c -E "^[A-Za-z-]+: ")" = 1 ] || return 1
  last=$(printf "%s\n" "$m" | sed "/^$/d" | tail -n 1)
  [ "$last" = "$COAUTH" ] || [ "$last" = "$COAUTH2" ] || return 1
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
  fixture "$RUN/ctl-rtags" 'a\trefs/tags/v0.1.0\nb\trefs/tags/v0.1.1\nc\trefs/tags/v0.1.2\nd\trefs/tags/v0.2.0\nd\trefs/tags/v0.2.0^{}\ne\trefs/tags/v0.3.0\nf\trefs/tags/v0.3.1\n'
  accept "a planted list with another tag, v0.3.1, reads exactly the six names (the peeled line once), and the check refuses it" \
    sub 'same "$(tag_names "$RUN/ctl-rtags")" "refs/tags/v0.1.0 refs/tags/v0.1.1 refs/tags/v0.1.2 refs/tags/v0.2.0 refs/tags/v0.3.0 refs/tags/v0.3.1 " && not same "$(tag_names "$RUN/ctl-rtags")" "$want_tags"'
  accept "the same reading of an empty list gives nothing, and the check refuses it" \
    sub 'same "$(tag_names /dev/null)" "" && not same "$(tag_names /dev/null)" "$want_tags"'
}

# range_check <tip>: the list, the count (printed and checked against
# WANT_COUNT, specs/0054 ruling F 3), the exact list, the straight line.
range_check() {
  note "## the range 6f23cdd..$(git rev-parse --short=7 "$1")"
  run "$RUN/rcount" git rev-list --count "$BASE_FULL..$1"
  RCOUNT=$(cat "$RUN/rcount")
  check "the commit count was read (digits)" digits "$RCOUNT"
  note "the range's commit count: $RCOUNT"
  check "the range holds exactly $WANT_COUNT commits" same "$RCOUNT" "$WANT_COUNT"
  run "$RUN/rlist" git log --reverse --format='%h %p %s' "$BASE_FULL..$1"
  check "the range is exactly, in order: $WANT_LIST" same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1" | tr '\n' ' ')" "$WANT_LIST"
  accept "the same list check refuses the list with its last commit left out" not same "$(git rev-list --reverse --abbrev-commit --abbrev=7 "$BASE_FULL..$1^" | tr '\n' ' ')" "$WANT_LIST"
  check "the range is a straight line (no commit with two parents)" same "$(git rev-list --min-parents=2 "$BASE_FULL..$1" | wc -l | tr -d ' ')" 0
  check "its first commit's parent is 6f23cdd" same "$(git rev-list --reverse "$BASE_FULL..$1" | head -n 1 | xargs -I{} git rev-parse {}^1)" "$BASE_FULL"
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
  accept "a message ending with the other of the two lines passes, and with a third name is refused" sub 'message_ok "$(printf "x\n\n%s\n" "$COAUTH2")" && not message_ok "$(printf "x\n\n%s\n" "${COAUTH/5.6/9.9}")"'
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
# 6f23cdd's, the last commit on origin's main, the repository's public one;
# compared by hash, never printed (the privacy scan checks the identities themselves).
identity_check() {
  note "## each commit's author and committer identity, against 6f23cdd's (the repository's public one, on origin's main) (compared by sha256 of git's bytes, not printed; specs/0054 ruling F 1)"
  local fmt='%an%x00%ae%x00%cn%x00%ce' base_id c n=0 differ=0
  base_id=$(ident_of log -1 --format="$fmt" "$BASE_FULL")
  check "6f23cdd's identity was read (a sha256)" sub '[[ "$base_id" =~ ^[0-9a-f]{64}$ ]]'
  for c in $(git rev-list --reverse "$BASE_FULL..$1"); do
    n=$((n + 1))
    if same "$(ident_of log -1 --format="$fmt" "$c")" "$base_id"; then :; else
      differ=$((differ + 1))
      note "identity differs from 6f23cdd's at $(git rev-parse --short=7 "$c")"
    fi
  done
  note "identity: $n commits compared, $differ differ"
  check "every commit of the range ($RCOUNT) was compared, and exactly 0 differ" same "$n:$differ" "$RCOUNT:0"
  check "git wrote nothing to stderr for the real reads (<run>/ident.err is 0 bytes)" same "$(bytes_of "$RUN/ident.err")" 0
  accept "the planted control commit's identity hashes exactly the bytes control NUL <CTL_EMAIL> NUL control NUL <CTL_EMAIL> and git's closing newline (the NULs kept)" \
    same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control\0%s\0control\0%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and that hash differs from the hash of the same fields run together (the NULs dropped)" \
    not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$(printf 'control%scontrol%s\n' "$CTL_EMAIL" "$CTL_EMAIL" | sha256sum | cut -d' ' -f1)"
  accept "and from 6f23cdd's" not same "$(ident_of -C "$RUN/ctl-repo" log -1 --format="$fmt" HEAD)" "$base_id"
  accept "an unknown commit reads as exactly 'error', never as a hash" same "$(ident_of log -1 --format="$fmt" 0000000000000000000000000000000000000001)" error
  accept "and git's stderr for it went to <run>/ident.err (not empty)" sub '[ -s "$RUN/ident.err" ]'
  note "<run>/ident.err, as written:"
  sed 's/^/#   /' "$RUN/ident.err"
}
privacy_check() {
  note "## the privacy scan over the range (identities, messages, paths and blobs)"
  SHOW="scripts/privacy.sh --range 6f23cdd..$(git rev-parse --short=7 "$1")"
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
  SHOW="grep -r -l -F '<the warning: \"ignored null\" and \" byte\", joined>' <run> --exclude-dir=arch --exclude-dir=target (the extracted archive holds the repository's records, which quote it)"
  run "$PHASE/null-scan-$DIR" grep -r -l -F "$NULWARN" "$RUN" --exclude-dir=arch --exclude-dir=target
  check "no output file of the run holds the warning, this log so far included (grep exit 1, no line)" same "$RC:$(bytes_of "$PHASE/null-scan-$DIR")" "1:0"
  mkdir -p "$RUN/ctl-null"
  fixture "$RUN/ctl-null/warn.txt" 'bash: warning: command substitution: %s in input\n' "$NULWARN"
  accept "the same grep over a planted directory finds the planted warning" grep -r -q -F "$NULWARN" "$RUN/ctl-null"
}

# The tool guard's controls, in both modes.
guard_controls() {
  note "## the tool guard"
  accept "the tool guard refuses a tool name that does not exist, and names it" \
    sub 'same "$(tools_missing git emend-no-such-tool-m12d)" emend-no-such-tool-m12d && not tools_missing emend-no-such-tool-m12d >/dev/null'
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
  SHOW="git log --format=%B 6f23cdd..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT: the home, root and Users directories>'"
  run "$RUN/home-msgs" bash -c 'git log --format=%B "$1..$2" | grep -c -E "$3"' _ "$BASE_FULL" "$1" "$HOMEPAT"
  check "the first pattern finds 0 lines of the range's messages (grep -c 0, exit 1)" same "$RC:$(cat "$RUN/home-msgs")" "1:0"
  SHOW="git log --format=%B 6f23cdd..$(git rev-parse --short=7 "$1") | grep -c -E '<HOMEPAT2: the home, root and Users directories followed by a name character>'"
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
# ancestor_check <tip>: origin's main (as fetched) is 6f23cdd and an ancestor.
ancestor_check() {
  note "## origin's main is 6f23cdd and an ancestor of HEAD"
  run "$RUN/anc" git merge-base --is-ancestor "$BASE_FULL" "$1"
  check "6f23cdd is an ancestor of HEAD (exit 0)" same "$RC" 0
  run "$RUN/anc-ctl" git merge-base --is-ancestor "$1" "$BASE_FULL"
  accept "the same test refuses HEAD as an ancestor of 6f23cdd (exit 1)" same "$RC" 1
}
# ltags_check: the local tags are exactly the five.
ltags_check() {
  note "## the local tags unchanged (this close-out makes none)"
  run "$RUN/ltags" git tag -l
  check "the local tags are exactly: $TAGS_NOW" same "$(sed 's#^#refs/tags/#' "$RUN/ltags" | sort | tr '\n' ' ')" "$TAGS_NOW"
  fixture "$RUN/ctl-ltags" 'v0.1.0\nv0.1.1\nv0.1.2\nv0.2.0\nv0.3.0\nv0.3.1\n'
  accept "the same reading of a planted list with a sixth tag is refused" not same "$(sed 's#^#refs/tags/#' "$RUN/ctl-ltags" | sort | tr '\n' ' ')" "$TAGS_NOW"
}

gate_run() {
  note "## the gate at HEAD, both targets (scripts/check.sh)"
  SHOW="CARGO_TARGET_DIR=<target-root>/gate scripts/check.sh"
  run "$RUN/gate" env CARGO_TARGET_DIR="$TR/gate" scripts/check.sh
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
  note "specs/0071 close-out, $MODE log (specs/0071-excel-check-and-release-0-4-0.md, planning's ruling AA; built from the close-out driver of 0.3.0)"
  note "run started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "root: <target-root> stands for <phase>/$DIR/target, the build directories of this run, removed at its end"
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
    local h
    for h in texts.py apply-docs.py; do
      note "the helper $P4/$h, committed; sha256 $(sha256sum <"$P4/$h" | cut -d' ' -f1); its text is in $P4/run.log"
    done
  fi
}

# The CHANGELOG heading, the entries below it, the manifests and the lock.
heading_of() { grep -m 1 -E '^## ' "$1"; }
heading_ok() { [[ "$1" =~ ^##\ 0\.4\.0\ \(([0-9]{4}-[0-9]{2}-[0-9]{2})\)$ ]] && same "${BASH_REMATCH[1]}" "$2"; }
lock_version() { awk -v n="name = \"$2\"" '$0 == n { getline; print; exit }' "$1"; }
from_030() { sed -n '/^## 0\.3\.0 (/,$p' "$1"; }
release_check() {
  local tip=$1 h today
  note "## the CHANGELOG heading, the entries from 0.3.0 down, the manifests and the lock at $(git rev-parse --short=7 "$tip")"
  git show "$tip:CHANGELOG.md" >"$RUN/changelog"
  git show "$BASE_FULL:CHANGELOG.md" >"$RUN/changelog-base"
  h=$(heading_of "$RUN/changelog")
  note "the CHANGELOG's first heading: $h"
  check "it is '## 0.4.0 ($HEADING_DATE)'" heading_ok "$h" "$HEADING_DATE"
  if [ "$MODE" = pre ]; then
    today=$(date -u +%Y-%m-%d)
    note "the UTC date of this run: $today"
    check "the heading's date is the UTC date of the run (ruling AA 2)" heading_ok "$h" "$today"
  fi
  accept "the heading check refuses '## Unreleased'" not heading_ok "## Unreleased" "$HEADING_DATE"
  accept "the heading check refuses the day before, 2026-12-25" not heading_ok "## 0.4.0 (2026-12-25)" "$HEADING_DATE"
  accept "the heading check refuses another version's heading" not heading_ok "## 0.3.0 ($HEADING_DATE)" "$HEADING_DATE"
  accept "the heading check refuses an empty heading" not heading_ok "" "$HEADING_DATE"
  accept "the heading check passes a planted right heading" heading_ok "## 0.4.0 ($HEADING_DATE)" "$HEADING_DATE"
  from_030 "$RUN/changelog" >"$RUN/changelog-030"
  from_030 "$RUN/changelog-base" >"$RUN/changelog-base-030"
  check "the entries from '## 0.3.0 (' down are 6f23cdd's, byte for byte, and not empty" eval '[ -s "$RUN/changelog-030" ] && cmp -s "$RUN/changelog-030" "$RUN/changelog-base-030"'
  fixture "$RUN/ctl-cl" '## 0.4.0 (x)\na\n## 0.3.0 (y)\nb\n'
  accept "the same reading of a planted file gives exactly its 0.3.0 entry" same "$(from_030 "$RUN/ctl-cl" | tr '\n' '|')" "## 0.3.0 (y)|b|"
  local c
  for c in emend emend-calc; do
    check "crates/$c/Cargo.toml reads version 0.4.0" grep -q -x 'version = "0.4.0"' <(git show "$tip:crates/$c/Cargo.toml")
  done
  git show "$tip:Cargo.lock" >"$RUN/lock"
  check "the lock reads emend 0.4.0 and emend-calc 0.4.0" same "$(lock_version "$RUN/lock" emend)|$(lock_version "$RUN/lock" emend-calc)" 'version = "0.4.0"|version = "0.4.0"'
  fixture "$RUN/ctl-lock" '[[package]]\nname = "emend"\nversion = "0.3.0"\n'
  accept "the lock reading of a planted 0.3.0 entry is refused" not same "$(lock_version "$RUN/ctl-lock" emend)" 'version = "0.4.0"'
}

# since_release <tip>: nothing but ROADMAP.md, the spec and P4's record
# changed since P4's logged run.
since_release() {
  local tip=$1
  note "## what changed since the commit of P4's logged run, $REL_FULL"
  run "$RUN/since-rel" git diff --name-only "$REL_FULL" "$tip"
  check "the paths changed since $REL_FULL are ROADMAP.md, the spec and P4's record alone" sub '[ -s "$RUN/since-rel" ] && same "$(grep -v -E "^$P4/" "$RUN/since-rel" | sort | tr "\n" " ")" "$GN_FILES"'
  check "P4's record and the ironcalc record in the tree are the tip's (no status line)" same "$(git status --porcelain -- "$P4" "$IC_RECORD" | wc -l | tr -d ' ')" 0
}

# texts_run <tip>: P4's committed text check at the tip, with the logged
# run's figures (ruling AA 2).
texts_run() {
  local tip=$1 d f
  note "## P4's text check at $(git rev-parse --short=7 "$tip"), with the logged run's figures"
  for d in before applied; do
    mkdir -p "$RUN/$d/docs" "$RUN/$d/crates/emend-calc"
    for f in README.md docs/calculation.md docs/measurements.md docs/autofit.md CHANGELOG.md crates/emend-calc/README.md; do
      git show "$PRE_P4:$f" >"$RUN/$d/$f"
    done
  done
  git show v0.3.0:crates/emend-calc/src/eval.rs >"$RUN/before/eval-0.3.0.rs"
  check "the note is the accepted one" same "$(sha256sum <"$P4/design-note.md" | cut -d' ' -f1)" "$NOTE_SHA"
  SHOW="python3 -I -B $P4/apply-docs.py $P4/design-note.md <run>/applied"
  run "$RUN/apply" python3 -I -B "$P4/apply-docs.py" "$P4/design-note.md" "$RUN/applied"
  check "the note was applied to the texts of $PRE_P4" same "$RC" 0
  tr '|' '\n' <<<"$FIGURES" | tr ' ' '\t' >"$RUN/values"
  check "the size figures given are the ones P4's log prints as cited" same "$(for f in budget autofit autofit_read numfmt cache calc_eval calc_recalc; do grep -c -x "# $f is the figure the pages cite, $(awk -F'\t' -v k="$f" '$1 == k { print $2 }' "$RUN/values"): as-expected" "$P4/run.log"; done | tr '\n' ' ')" "1 1 1 1 1 1 1 "
  SHOW="python3 -I -B $P4/texts.py <repo> <run>/before $P4/design-note.md <run>/applied <run>/values $IC_RECORD"
  run "$RUN/texts" python3 -I -B "$P4/texts.py" "$REPO" "$RUN/before" "$P4/design-note.md" "$RUN/applied" "$RUN/values" "$IC_RECORD"
  check "the text check exits 0, with no line \"no\" and no figure finding" same "$RC:$(grep -c -E '^(no|finding) ' "$RUN/texts")" "0:0"
  check "every cited record is present, no exception" grep -q -x 'ok every path cited is in the tree' "$RUN/texts"
  sed -E 's/^budget\t.*/budget\t456344/' "$RUN/values" >"$RUN/ctl-values"
  python3 -I -B "$P4/texts.py" "$REPO" "$RUN/before" "$P4/design-note.md" "$RUN/applied" "$RUN/ctl-values" "$IC_RECORD" >"$RUN/ctl-texts" 2>&1
  accept "the same check over a planted budget of 456344 gives exactly two figure findings, the README's and the measurements', and exits 1" same "$?:$(grep -c '^finding ' "$RUN/ctl-texts")" "1:2"
}

# packaging <tip>: P4's commands 1 to 3, offline, in an archive of <tip>.
packaging() {
  local tip=$1 n
  note "## packaging commands 1 to 3 of P4, offline, in an archive of $(git rev-parse --short=7 "$tip") (ruling AA 2)"
  mkdir -p "$RUN/arch"
  SHOW="git archive --format=tar <tip> | tar -x -C <run>/arch"
  run "$RUN/arch-x" bash -c 'git archive --format=tar "$1" | tar -x -C "$2"' _ "$tip" "$RUN/arch"
  check "the archive is extracted (exit 0, both manifests there)" eval '[ "$RC" = 0 ] && [ -s "$RUN/arch/crates/emend/Cargo.toml" ] && [ -s "$RUN/arch/crates/emend-calc/Cargo.toml" ]'
  SHOW="git -C <run>/arch rev-parse --show-toplevel"
  run "$RUN/arch-git" git -C "$RUN/arch" rev-parse --show-toplevel
  check "no repository holds the archive (rev-parse fails)" not same "$RC" 0
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root>/pkg cargo package -p emend --list --offline)"
  run "$RUN/pkg-1" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend --list --offline' _ "$RUN/arch" "$TR/pkg"
  check "command 1 exits 0" same "$RC" 0
  n=$(wc -l <"$RUN/pkg-1" | tr -d ' ')
  check "its list holds $WANT_PKG_EMEND names, as at P4" same "$n" "$WANT_PKG_EMEND"
  grep -E '^(src|template)/' "$RUN/pkg-1" | sort >"$RUN/list-src"
  git ls-tree -r --name-only "$tip" crates/emend/src crates/emend/template | sed 's#^crates/emend/##' | sort >"$RUN/tree-src"
  check "its src/ and template/ names are the tree's files there, exactly" eval '[ -s "$RUN/list-src" ] && cmp -s "$RUN/list-src" "$RUN/tree-src"'
  check "its other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT, README.md and the examples autofit_columns.rs and repair_rows.rs alone" same "$(grep -v -E '^(src|template)/' "$RUN/pkg-1" | sort | tr '\n' ' ')" "Cargo.lock Cargo.toml Cargo.toml.orig LICENSE-APACHE LICENSE-MIT README.md examples/autofit_columns.rs examples/repair_rows.rs "
  check "the README packaged with emend is the tip's README.md" cmp -s "$RUN/arch/README.md" <(git show "$tip:README.md")
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root>/pkg cargo package -p emend-calc --list --offline)"
  run "$RUN/pkg-2" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend-calc --list --offline' _ "$RUN/arch" "$TR/pkg"
  check "command 2 exits 0" same "$RC" 0
  n=$(wc -l <"$RUN/pkg-2" | tr -d ' ')
  check "its list holds $WANT_PKG_CALC names, as at P4" same "$n" "$WANT_PKG_CALC"
  grep -E '^src/' "$RUN/pkg-2" | sort >"$RUN/list-calc-src"
  git ls-tree -r --name-only "$tip" crates/emend-calc/src | sed 's#^crates/emend-calc/##' | sort >"$RUN/tree-calc-src"
  check "its src/ names are the tree's files there, exactly" eval '[ -s "$RUN/list-calc-src" ] && cmp -s "$RUN/list-calc-src" "$RUN/tree-calc-src"'
  check "its other names are Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT, README.md and examples/recalculate.rs alone" same "$(grep -v -E '^src/' "$RUN/pkg-2" | sort | tr '\n' ' ')" "Cargo.lock Cargo.toml Cargo.toml.orig LICENSE-APACHE LICENSE-MIT README.md examples/recalculate.rs "
  check "the README packaged with emend-calc is the tip's crates/emend-calc/README.md" cmp -s "$RUN/arch/crates/emend-calc/README.md" <(git show "$tip:crates/emend-calc/README.md")
  SHOW="(cd <run>/arch && CARGO_TARGET_DIR=<target-root>/pkg cargo package -p emend -p emend-calc --offline)"
  run "$RUN/pkg-3" bash -c 'cd "$1" && CARGO_TARGET_DIR="$2" cargo package -p emend -p emend-calc --offline' _ "$RUN/arch" "$TR/pkg"
  check "command 3 exits 0" same "$RC" 0
  check "it packaged $WANT_PKG_EMEND files of emend and $WANT_PKG_CALC of emend-calc, and verified both" eval 'grep -q -E "^ *Packaged $WANT_PKG_EMEND files" "$RUN/pkg-3" && grep -q -E "^ *Packaged $WANT_PKG_CALC files" "$RUN/pkg-3" && same "$(grep -c -E "^ *Verifying emend(-calc)? v0\.4\.0 " "$RUN/pkg-3")" 2'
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
  note "at $1: commits ${wc:-none}, blobs ${wb:-none}, findings ${wf:-none}; the last whole-history run (records/logs/m11p6-close/post.log line 2409, at v0.3.0): commits $LAST_WHOLE_COMMITS, blobs $LAST_WHOLE_BLOBS, findings 0"
  check "0 findings over the whole history, its commits and blobs no fewer than the last run's" \
    sub '[ "${wf:-x}" = 0 ] && [ "${wc:-0}" -ge "$LAST_WHOLE_COMMITS" ] && [ "${wb:-0}" -ge "$LAST_WHOLE_BLOBS" ]'
  check "its commits are no fewer than the last run's $LAST_WHOLE_COMMITS and this range's $WANT_COUNT ($((LAST_WHOLE_COMMITS + WANT_COUNT)))" sub '[ "${wc:-0}" -ge "$((LAST_WHOLE_COMMITS + WANT_COUNT))" ]'
  fixture "$RUN/ctl-whole" 'privacy: 12 commit(s), 34 blob(s) scanned, 5 finding(s)\n'
  accept "the count reading of a planted line gives exactly 12 34 5" same "$(sed -n -E 's/^privacy: ([0-9]+) commit\(s\), ([0-9]+) blob\(s\) scanned, ([0-9]+) finding\(s\)$/\1 \2 \3/p' "$RUN/ctl-whole")" "12 34 5"
}

# lane_start <name> <function and arguments>: run it in the background into
# <run>/lane-<name>. lane_join <name>: wait, put its output into the log, and
# add its checks to the counts.
declare -A LANES=()
lane_start() {
  local l=$1; shift
  { "$@"; note "lane $l ended"; } >"$RUN/lane-$l" 2>&1 &
  LANES[$l]=$!
}
lane_join() {
  local l=$1 f=$RUN/lane-$1
  wait "${LANES[$l]}"
  cat "$f"
  OKS=$((OKS + $(grep -c -E '^# .*: as-expected$' "$f")))
  FAILS=$((FAILS + $(grep -c -E '^# .*: no$' "$f")))
  FINDINGS=$((FINDINGS + $(grep -c -E '^# FINDING: ' "$f")))
  check "the lane $l ran to its end" same "$(tail -n 1 "$f")" "# lane $l ended"
}

pre() {
  env_check
  local head
  head=$(git rev-parse HEAD)
  note "## HEAD and the tree at the start"
  run "$RUN/head" git log -1 --format='%H %s' HEAD
  check "HEAD is the doc commit of ruling AB" same "$(git log -1 --format=%s HEAD)" "$SUBJ_TOP"
  check "HEAD^ is the doc commit of ruling AA" same "$(git log -1 --format=%s HEAD^)" "$SUBJ_AA"
  run "$RUN/gn-ab-files" git diff --name-only "HEAD^" HEAD
  check "the doc commit of ruling AB holds exactly: $GN_AB_FILE" same "$(names "$RUN/gn-ab-files")" "$GN_AB_FILE "
  check "$GN_AB_FILE at HEAD has the brief's sha256" same "$(git show "HEAD:$GN_AB_FILE" | sha256sum | cut -d' ' -f1)" "$GN_AB_HASH"
  check "the message names $GN_AB_FILE with that sha256 (rule GN)" gn_ok HEAD "$GN_AB_FILE"
  run "$RUN/status-start" git status --porcelain
  check "the tree is clean at the start (no status line)" same "$(bytes_of "$RUN/status-start")" 0
  local built=no
  if free_check; then
    built=yes
    lane_start gate gate_run
    lane_start packaging packaging "$head"
  fi
  lane_start whole whole_check HEAD "$head"
  remote_check "$BASE_FULL" "$TAGS_NOW"
  ancestor_check "$head"
  ltags_check
  range_check "$head"
  gn_check "$(git rev-parse HEAD^)"
  messages_check "$head"
  home_check "$head"
  identity_check "$head"
  privacy_check "$head"
  release_check "$head"
  since_release "$head"
  texts_run "$head"
  if [ "$built" = yes ]; then
    lane_join gate
    lane_join packaging
  else
    note "stopped before building: the gate and the packaging did not run"
  fi
  lane_join whole
  visibility_check
  email_self
  note "## the tree at the end"
  run "$RUN/status" git status --porcelain
  check "the tree is clean at the end (no status line)" same "$(bytes_of "$RUN/status")" 0
  check "HEAD did not move during the run" same "$(git rev-parse HEAD)" "$head"
  run "$RUN/ltags-end" git tag -l
  check "no tag was made: the local tags are still the five" same "$(sed 's#^#refs/tags/#' "$RUN/ltags-end" | sort | tr '\n' ' ')" "$TAGS_NOW"
  if [ -d "$TR" ]; then
    note "info: <target-root> holds $(du -sb "$TR" | cut -f1) bytes at the end"
    rm -r "${TR:?}"
  fi
  check "<target-root> is removed" [ ! -e "$TR" ]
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
  check "the pushed head is the doc commit of ruling AB" same "$(git log -1 --format=%s "$head")" "$SUBJ_TOP"
  remote_check "$head" "$TAGS_AFTER"
  run "$RUN/rtag" git ls-remote origin "refs/tags/$TAG"
  check "origin's refs/tags/$TAG is the pushed head, the commit main names" same "$(cut -f1 "$RUN/rtag")" "$head"
  run "$RUN/ltag" git rev-parse --verify "refs/tags/$TAG"
  check "the local tag $TAG is the pushed head" same "$(cat "$RUN/ltag")" "$head"
  run "$RUN/ltag-type" git cat-file -t "refs/tags/$TAG"
  check "the tag's object is a commit (a lightweight tag)" same "$(cat "$RUN/ltag-type")" commit
  run "$RUN/ltags" git tag -l
  check "the local tags are exactly the five and $TAG" same "$(sed 's#^#refs/tags/#' "$RUN/ltags" | sort | tr '\n' ' ')" "$TAGS_AFTER"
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
