# scripts/ — inventory

Short overview of all scripts. **Integration** says whether the script runs in
`check_all.sh`/`gate.sh` or is only manual/documentation. This file
must be kept up to date when scripts are added.

| Script | Purpose | Integration |
|---|---|---|
| `arena_stage_probe.mjs` | Stage measurement `stage_parse`/`stage_check`/`stage_emit` (guest MiB) | `check_all.sh` |
| `browser_smoke.mjs` | Browser gate: headless Chrome, budgets, builder, default/subpath layout, optional `--offline`/`--stress` | `check_all.sh` |
| `browser_smoke_cross.mjs` | Optional Firefox/WebKit smoke via Playwright | `p0_check.sh` |
| `budget_check.mjs` | J5 budgets: corpus time, module size, determinism → `compat/j5-budgets.json` | `check_all.sh` |
| `build_server.mjs` | HTTP build server (`/health`, `POST /build`, `/build-source`, `/build-native`, cache/quota) | tests + manual |
| `build_server_disk_cache_test.mjs` | Test of the persistent disk cache | `check_all.sh` |
| `build_server_quota_test.mjs` | Test of the token/IP daily quota (429) | `check_all.sh` |
| `build_server_test.mjs` | Basic build-server test (miss/hit, health, capabilities) | `check_all.sh` |
| `build_worker.mjs` | Worker thread for `build_server.mjs` | internal (worker constructor) |
| `builder_zip.mjs` | Export/import the H5 builder project as a store ZIP + roundtrip self-test | `check_all.sh` |
| `cargo_probe.mjs` | Cargo probe (lockfile/features/toolchain) for `/probe` | internal + manual |
| `cargo_probe_test.mjs` | Test `cargo_probe.mjs` | `check_all.sh` |
| `check_all.sh` | Full test matrix (build, crates, E2E, C backend, selfhost, server, agent) | `gate.sh --full` |
| `compare_rust100.sh` | Compare rust100 examples against rustc 1.100 | manual / `corpus.sh` |
| `compat_baseline.mjs` | Check the phase-0 baseline and write `compat/report.json` | manual |
| `compat_baseline_test.mjs` | Test `compat_baseline.mjs` | `check_all.sh` |
| `corpus.sh` | Bundle corpus/oracle runs | manual |
| `deps_matrix.mjs` | F2/F7: `dep:` features, target-specific dependencies, vendor fallback | `check_all.sh` |
| `dist.sh` | Create `dist/` (Wasm + JS driver + hashes/BUILD-INFO) | release/manual |
| `fuzz_smoke.mjs` | I3: deterministic fuzz mutations through the CLI compiler | `check_all.sh` |
| `gate.sh` | Gate levels `--quick`/`--full`/`--extended` (`--full` + rustc regression audit) | entry point |
| `regressions_oracle_audit.mjs` | Re-verify hardcoded regression-test expectations against native rustc → `compat/regressions-audit.json` (guards against expectations locked to compiler output) | `gate.sh --extended` |
| `j1_checklist.mjs` | J1: map the C1–C12 checklist onto test suites → `compat/j1-checklist.json` | `check_all.sh` |
| `j2_std_report.mjs` | J2: std API report (covered/missing) → `compat/j2-std-report.json` | `check_all.sh` |
| `memory_report.sh` | Memory/module size report | manual |
| `native_c_agent.mjs` | E1/E5/B4: `emit-c` + clang → shared library, static lib, binary, cross object/archive, macOS `.app`; self-test without arguments; timeout/ZIP limit | `check_all.sh` + manual |
| `native_repro.mjs` | N6: two runs (host + cross) → SHA-256 comparison, `compat/n6-native-repro.json` | `check_all.sh` + manual |
| `native_sign.mjs` | E6: codesign/notary scaffold (dry run, `compat/e6-signing.json`) | manual |
| `p0_check.sh` | Browser P0: storage test + standard/offline/stress + cross + `summary` | weekly |
| `builder_storage_test.mjs` | H5/H6: versions/telemetry without a browser (limits, path/PII filter, no network APIs) → `compat/builder-storage.json` | `p0_check.sh` |
| `ci/workflow_check.mjs` | REL-1: workflow YAML, pins, matrix, no secrets → `compat/ci-workflows.json` | CI + manual |
| `ci/repro.mjs` | REL-2: two release trees, SHA256 comparison → `compat/rel-repro.json` | CI + manual |
| `ci/sbom.mjs` | REL-3: CycloneDX SBOM, provenance, licenses → `release/` (internal) | CI + manual |
| `ci/sign.mjs` | REL-4: codesign/notary/Windows signing as a dry run → `compat/rel-signing.json` | CI + manual |
| `ci/compiler_wasm.mjs` | REL-5: `compiler.wasm` from `selfhost_project_zip` | CI + manual |
| `ci/native_assets.mjs` | REL-5: native demo assets (host + cross) → `release/native/` (internal) | internal |
| `ci/release.mjs` | REL-5: release orchestration | CI + manual |
| `ci/verify.mjs` | REL-6: release/matrix/repro verification → `compat/rel-verify.json` | CI + manual |
| `ci/zip_asset.mjs` | REL-5: deterministic release ZIPs | publish job |
| `ci/selftest.mjs` | REL-1/2/3/4/6: overall run → `compat/rel-selftest.json` | CI + manual |
| `ci/ci_local.mjs` | REL-9: actually run host/Linux CI, workflow parity → `compat/rel-ci.json` | CI + manual |
| `ci/Dockerfile.ci` | REL-9: Linux CI image (rust 1.100.0, Node 22, clang, python3, ruby, musl multiarch) | local/CI |
| `ci/setup_linux.sh` | REL-9: Linux runner musl headers + clang wrapper | CI (Linux) |
| `ci/repro_platform.mjs` | REL-10: cross-platform portable hash → `compat/rel-repro-platform.json` | CI + manual |
| `ci/sign_preflight.mjs` | REL-11: owner env names/format without secrets → `compat/rel-signing-env.json` | CI + manual |
| `ci/release_assets.mjs` | REL-12: toolchain addon + cross assets → `release/ASSETS.json` (internal) | `release.mjs` |
| `ci/release_reports.mjs` | REL-14: `j6-release.json` + i4 consistency → `compat/rel-consistency.json` | `release.mjs` |
| `platform_matrix.mjs` | J4/E3/E5: ELF/COFF/Mach-O objects, static archives, shared+link (7/9, MSVC skip), and manifests for 9 targets incl. toolchain provider/version | `check_all.sh` |
| `public_sync.sh` | Public staging (C + docs + dist, sanitizer/PII/freshness guard) | owner/Friday |
| `release.sh` | J6: release artifacts, SBOM, hashes, attestation, manifest | release |
| `release_verify.mjs` | Verify the release manifest/artifacts (incl. `n6-native-repro.json` if present) → `compat/i4-release.json` | `check_all.sh` |
| `rust_build_agent.mjs` | Canonical Rust agent (cargo → wasm32, cdylib patch, HTTP/CLI) | `check_all.sh` (test) |
| `rust_build_agent_test.mjs` | Test `rust_build_agent.mjs` | `check_all.sh` |
| `rust_runner.mjs` | Browser-compatible runner API (`createRunner`/`compile`/`run`) | tests/worker |
| `rust_runner.worker.mjs` | Web worker protocol (`init`/`compile`/`run`/`eval`) | dynamically from `examples/web_runner/` |
| `rust_runner_cli.mjs` | Runner CLI (file → run) | manual |
| `rust_runner_node.mjs` | Node backend of the runner | internal |
| `rust_runner_test.mjs` | Runner tests | manual/`check_all.sh` |
| `selfhost_bootstrap.mjs` | Bootstrap run: `compiler.wasm` + source → output Wasm | manual |
| `selfhost_build.mjs` | Project (directory/ZIP) → ZIP via `compiler.wasm` (incl. manifest/glue) | selfhost tests |
| `selfhost_compile.mjs` | Single file → `compiler.wasm` → output Wasm | selfhost tests |
| `selfhost_compile_worker.mjs` | Worker wrapper around `selfhost_compile.mjs` (stack limit, memory report) | internal |
| `selfhost_fixpoint.mjs` | Fixpoint `c2 == c3` (worker, measurement) | `selfhost_fixpoint` test |
| `selfhost_lint.sh` | Lint of the selfhost style rules (`docs/development.md`) | manual |
| `selfhost_pathdeps_test.mjs` | Path deps/workspace parity Rust backend ↔ JS driver | `check_all.sh` |
| `selfhost_worker.mjs` | Worker for `selfhost_build.mjs` | internal |
| `selfhost_zip.mjs` | Store ZIP writer/reader (incl. ZIP64 extra) | internal |
| `snapshot.sh` | Snapshot of the hot compiler files before a batch | manual |
| `std_api_matrix.mjs` | Phase-0 std API matrix → `compat/std-api-matrix.json` | manual |
| `std_api_matrix_test.mjs` | Test `std_api_matrix.mjs` | `check_all.sh` |
| `tauri_scaffold.mjs` | G1: generate a Tauri 2 project scaffold | `check_all.sh` |
| `fetch_toolchain.mjs` | Download/install the pinned toolchain (cache, SHA256, offline, `--from-file`) | manual/CI |
| `toolchains.mjs` | Toolchain/target inventory (capabilities) | `check_all.sh` |
| `wasm_frames.mjs` | Analyze Wasm locals/frames per function | manual |
| `wasm_vfs.mjs` | In-memory VFS for D4 `fs` tests | manual |
