#!/usr/bin/env bash
# Ruling F 4 (form of ruling E 3): remove the set-aside run's cargo target.
# Confirmed by the maintainer in the implementing session, 2026-12-11.
set -u
TARGET=$HOME/.cache/emend-build/m10p5-p2/logged-wrong-corpus/target
[ -d "$TARGET" ] && [ -f "$TARGET/CACHEDIR.TAG" ] || { echo "not a cargo target: refused"; exit 2; }
echo "size before: $(du -sb "${TARGET:?}" | cut -f1) bytes"
rm -r "${TARGET:?}"; echo "rm exit $?"
[ ! -e "$TARGET" ] && echo "target gone"
