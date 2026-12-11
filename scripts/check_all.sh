#!/bin/sh
set -e
cd "$(dirname "$0")/.."

CARGO="${CARGO:-cargo +1.100.0}"

echo "== build =="
$CARGO build --workspace

echo "== compiler (native) =="
$CARGO test -p compiler

echo "== backend =="
$CARGO test -p backend
$CARGO test -p backend-wasmrustwasm

echo "== cli + e2e =="
$CARGO test -p wasmrustwasm

echo "== c-backend (clang) =="
$CARGO test -p backend-c --test native_c -- --ignored
$CARGO test -p backend-c --test native_differential

echo "== selfhost (without fixpoint) =="
$CARGO test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm

echo "== arena stage probe (A1 memory) =="
node --stack-size=4000 scripts/arena_stage_probe.mjs

echo "== browser smoke (web path) =="
node scripts/browser_smoke.mjs

echo "== static fallback page =="
node scripts/fallback_page_test.mjs

echo "== conformance (rust100 + corpus report) =="
./scripts/corpus.sh --report

echo "== compat (Phase 0) =="
node scripts/compat_baseline_test.mjs
node scripts/std_api_matrix_test.mjs

echo "== agents/scripts =="
node scripts/build_server_test.mjs target/wasmrustwasm/compiler.wasm 18801
node scripts/build_server_disk_cache_test.mjs target/wasmrustwasm/compiler.wasm 18803 18804
node scripts/build_server_quota_test.mjs target/wasmrustwasm/compiler.wasm 18830
node scripts/rust_build_agent_test.mjs 18802
node scripts/cargo_probe_test.mjs
node scripts/selfhost_pathdeps_test.mjs
node scripts/selfhost_manifest_test.mjs
node scripts/toolchains.mjs > /dev/null

if command -v node >/dev/null 2>&1; then
    WASMRUST_GOAL=goal.md node scripts/j1_checklist.mjs >/tmp/j1.log 2>&1 && tail -1 /tmp/j1.log
    node scripts/j2_std_report.mjs >/tmp/j2.log 2>&1 && tail -1 /tmp/j2.log
    node scripts/budget_check.mjs >/tmp/j5.log 2>&1 && tail -1 /tmp/j5.log
    node scripts/platform_matrix.mjs >/tmp/j4.log 2>&1 && tail -1 /tmp/j4.log
    node scripts/native_repro.mjs >/tmp/n6.log 2>&1 && tail -1 /tmp/n6.log
    node scripts/deps_matrix.mjs >/tmp/f2.log 2>&1 && tail -1 /tmp/f2.log
    node scripts/fuzz_smoke.mjs >/tmp/i3.log 2>&1 && tail -1 /tmp/i3.log
    node scripts/builder_zip.mjs >/tmp/h5.log 2>&1 && tail -1 /tmp/h5.log
    node scripts/sdk_test.mjs >/tmp/b5.log 2>&1 && tail -1 /tmp/b5.log
    if [ -f release/ATTESTATION.json ]; then
        node scripts/release_verify.mjs >/tmp/i4.log 2>&1 && tail -1 /tmp/i4.log
    fi
    node scripts/dashboard.mjs --strict --audit >/tmp/dashboard.log 2>&1 && tail -2 /tmp/dashboard.log
fi
echo "== ALL GREEN =="
