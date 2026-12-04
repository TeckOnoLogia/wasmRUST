#!/bin/sh
set -e
cd "$(dirname "$0")/.."

CARGO="${CARGO:-cargo +1.100.0}"

$CARGO build --release -p compiler --example compile_concat

for stage in parse check all; do
    echo "== $stage =="
    if [ "$stage" = "all" ]; then
        target/release/examples/compile_concat
    else
        target/release/examples/compile_concat --stage "$stage"
    fi
done

echo "== top frames =="
target/release/examples/compile_concat --frames | head -15

if [ "$1" = "profile" ]; then
    echo "== alloc-profile =="
    target/release/examples/compile_concat --profile-allocs 2>&1 |
        sed -n '/top alloc-stacks/,$p' | head -20
fi
