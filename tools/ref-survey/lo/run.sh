#!/usr/bin/env bash
# The LibreOffice side of specs/0055's and specs/0056's P3 comparisons. For
# each line of <out>/plan.tsv written by `ref-survey --lo-prepare` or
# `--lo-sheets-prepare` (id, input file name, sheet position, edit, emend's
# status) it runs the pinned image once, with no network, a fresh copy of
# the image's profile and the Repair Basic module of this directory added to
# it, and has LibreOffice perform the same edit on the input (insert one row
# at row 2, delete row 2, rename the sheet, or remove it) and save it as
# <out>/lo/<id>-<edit>.xlsx. A rename or removal emend refused is not run
# (specs/0056 P3 point 2) and prints the outcome skipped.
#
# usage: run.sh <corpus dir> <generated dir> <out> <timeout seconds>
# Prints one line per plan line: <id> TAB <edit> TAB lo TAB <outcome>, where
# the outcome is written, failed (no output, or the macro wrote an error),
# timeout, podman, or skipped; and a stderr line count other than the image's javaldx
# warning, as `stderr_other <n>`. It prints ids and edits only, never a file's
# original name or content. Exit 0 when every line ran (whatever its
# outcome), 2 on a usage or setup error.
set -uo pipefail
IMAGE=localhost/emend-lo:25.2.3-2-deb13u6
ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
[ $# -eq 4 ] || { echo "usage: run.sh <corpus> <generated> <out> <timeout>" >&2; exit 2; }
corpus=$(realpath -- "$1") && generated=$(realpath -- "$2") && out=$(realpath -- "$3") || exit 2
limit=$4
[[ $limit =~ ^[0-9]+$ ]] || { echo "bad timeout" >&2; exit 2; }
macro=$(dirname -- "$(realpath -- "$0")")
[ -f "$macro/Repair.xba" ] && [ -f "$out/plan.tsv" ] || { echo "missing macro or plan" >&2; exit 2; }
mkdir -p "$out/lo" "$out/lo-log" || exit 2
n=0
while IFS=$'\t' read -r id name position edit status; do
  [[ $id =~ ^[A-Za-z0-9-]+$ && $name =~ ^[A-Za-z0-9._-]+$ && $position =~ ^[0-9]+$ &&
    ( $edit == insert || $edit == delete || $edit == rename || $edit == remove ) ]] || { echo "bad plan line" >&2; exit 2; }
  n=$((n + 1))
  if [[ ( $edit == rename || $edit == remove ) && $status == refused ]]; then
    printf '%s\t%s\tlo\tskipped\n' "$id" "$edit"
    continue
  fi
  case $id in gen-*) indir=$generated ;; *) indir=$corpus ;; esac
  target="/out/$id-$edit.xlsx"
  # A rename or removal works on a copy in the container's /tmp: LibreOffice
  # opens a file on the read-only mount read-only, and a read-only document
  # leaves a sheet's name unchanged without an error. Part 2's edits keep
  # their route.
  source="/in/$name" copy=""
  if [[ $edit == rename || $edit == remove ]]; then
    source="/tmp/work/$name" copy="mkdir -p /tmp/work; cp /in/$name /tmp/work/$name; "
  fi
  log=$out/lo-log/$id-$edit
  cname=emend-lo-p3-$$-$n
  script="set -eu; ${copy}cp -r /opt/lo-profile /tmp/lo-profile
U=/tmp/lo-profile/user/basic/Standard; cp /macro/Repair.xba \$U/Repair.xba
sed -i 's#<library:element library:name=\"Corpus\"/>#&<library:element library:name=\"Repair\"/>#' \$U/script.xlb
grep -q 'library:name=\"Repair\"' \$U/script.xlb
exec soffice -env:UserInstallation=file:///tmp/lo-profile --headless --norestore --nolockcheck --nologo 'macro:///Standard.Repair.Shift(\"$source\",\"$target\",\"$position\",\"$edit\")'"
  timeout --signal=KILL "$limit" podman run --rm --name "$cname" --network=none --userns=keep-id \
    -v "$indir":/in:ro -v "$out/lo":/out -v "$macro":/macro:ro --entrypoint sh "$IMAGE" -c "$script" \
    </dev/null >"$log.stdout" 2>"$log.stderr"
  rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then
    # The removal's output goes to the pair's log (ruling H 6).
    podman rm -f --time 0 "$cname" >"$log.rm" 2>&1
    echo "exit $?" >>"$log.rm"
    outcome=timeout
  elif [ "$rc" -ge 125 ] && [ "$rc" -le 127 ]; then
    outcome=podman
  elif [ "$rc" -eq 0 ] && [ -s "$out/lo/$id-$edit.xlsx" ] && [ ! -e "$out/lo/$id-$edit.xlsx.err" ]; then
    outcome=written
  else
    outcome=failed
  fi
  other=$(grep -c -v -x -F -e "$ALLOWED" "$log.stderr")
  printf '%s\t%s\tlo\t%s\n%s\t%s\tlo\tstderr_other %s\n' "$id" "$edit" "$outcome" "$id" "$edit" "${other:-0}"
done <"$out/plan.tsv"
exit 0
