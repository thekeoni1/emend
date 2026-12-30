#!/usr/bin/env bash
# Milestone 14 part 3, the close-out (specs/0076 ruling Z 5): what emend-calc gives for the calls that the changelog
# and docs/calculation.md name, at v0.4.0, at e7eda0b (main as pushed before the part) and at c3dfea9 (main now).
# Usage: bash run.sh <new directory>. "$ <command>" is followed by its output.
set -euo pipefail; export LC_ALL=C RUSTUP_AUTO_INSTALL=0 CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=4 PYTHONDONTWRITEBYTECODE=1
HERE=$(cd "$(dirname "$0")" && pwd); REPO=$HOME/emend; mkdir "$1"; OUT=$(cd "$1" && pwd); cd "$OUT"
say() { echo "\$ $*" | sed -e "s#$OUT#<run>#g" -e "s#$HERE#<here>#g" -e "s#$REPO#<repo>#g"; "$@"; }
rustc --version
python3 -IB "$HERE/make-workbook.py" "$HERE/calls.txt" in.xlsx; sha256sum in.xlsx
for v in v0.4.0 e7eda0b c3dfea9; do
  echo "# $v is $(git -C "$REPO" rev-parse "$v^{commit}")"
  mkdir src; git -C "$REPO" archive "$v" -- . ':!records' | tar -x -C src; touch src/crates/*/src/lib.rs
  python3 -IB "$HERE/keep.py" src/crates/emend-calc/examples/recalculate.rs
  (cd src; export CARGO_TARGET_DIR=$OUT/t; cargo build -q --release --locked -p emend-calc --example recalculate)
  say "$OUT/t/release/examples/recalculate" in.xlsx "$v.xlsx" Data A1 1 | tee "$v.txt"
  rm -rf src
done
rm -rf t; echo "# the table"; python3 -IB "$HERE/table.py" "$HERE/calls.txt" . v0.4.0 e7eda0b c3dfea9 | tee table.txt
