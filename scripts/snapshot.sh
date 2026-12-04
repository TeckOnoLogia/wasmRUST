#!/usr/bin/env bash
# Snapshot der heißen Compiler-Dateien vor einem Batch (B4).
#   scripts/snapshot.sh <version>   -> /tmp/snap_<version>/
set -euo pipefail
cd "$(dirname "$0")/.."
ver="${1:?version missing}"
dir="/tmp/snap_${ver}"
rm -rf "$dir"
mkdir -p "$dir"
cp crates/compiler/src/typecheck.rs crates/compiler/src/parser.rs \
   crates/compiler/src/irmit.rs \
   crates/compiler/src/lib.rs crates/compiler/src/ast.rs "$dir"/
echo "Snapshot: $dir"
ls -1 "$dir" | sed 's/^/  /'
