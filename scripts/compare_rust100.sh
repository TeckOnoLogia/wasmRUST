#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test -p compiler --test rust100_compare -- --ignored --nocapture
