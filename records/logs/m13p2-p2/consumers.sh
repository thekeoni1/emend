#!/usr/bin/env bash
# consumers.sh <tree> <out dir> <target dir>: the nine consumers of the
# numfmt, cache and emend-calc sizes, their sources taken from the committed
# driver records/logs/m12p4-p4/m12p4-p4-run.sh (its function consumers, down to
# where it prints the manifest) and built on <tree>. Writes <out>/sizes, one
# "<key> <section bytes>" a line. Exit 0 when all nine build.
set -uo pipefail
export LC_ALL=C CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=3
REPO=$1 RUN=$2 T=$3
# The consumers are outside the workspace, so a panic's location holds the
# tree's absolute path and its length moves the sizes. The cited figures were
# built from <home>/emend: every tree is built under that name.
export RUSTFLAGS="--remap-path-prefix=$REPO=$HOME/emend"
from=$REPO/records/logs/m12p4-p4/m12p4-p4-run.sh
code=$(sed -n '/^consumers() {$/,/^  note "the consumers. manifest/p' "$from" | sed '$d')
[ -n "$code" ] || exit 2
eval "$code
}"
consumers
[ "$(sed -n '/^\[profile.size\]/,/^$/p' "$REPO/Cargo.toml")" = "$(sed -n '/^\[profile.size\]/,/^$/p' "$RUN/consumers/Cargo.toml")" ] || exit 2
: >"$RUN/sizes"
for b in "nf-dates dates dates" "nf-numfmt numfmt numfmt" "k-core core -" "k-core-on core cache" "k-cache cache cache" "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do
  read -r key bin feat <<<"$b"
  f=(); [ "$feat" = - ] || f=(--features "$feat")
  (cd "$RUN/consumers" && CARGO_TARGET_DIR=$T/$key cargo build --offline --bin "$bin" "${f[@]}" --profile size --target i686-unknown-linux-musl) >"$RUN/build-$key" 2>&1 || exit 1
  echo "$key $(size -A "$T/$key/i686-unknown-linux-musl/size/$bin" | awk '$1 == "Total" { print $2 }')" >>"$RUN/sizes"
done
rm -r "${T:?}"
