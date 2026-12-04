# Building and testing

## Prerequisites

| Tool | Version | Purpose |
|---|---|---|
| Rust/Cargo | **1.100.0** (toolchain) | Compiler, CLI, tests |
| `wasm32-unknown-unknown` | target for 1.100.0 | Selfhost/browser Wasm |
| Node.js | 20+ (tested with 22) | Selfhost drivers, browser smoke, JS API |
| clang | optional | C backend (`emit-c`, `build-native`) |
| Chrome/Chromium | optional | Browser smoke/P0 |
| Playwright | optional | Firefox/WebKit cross smoke |

```sh
rustup toolchain install 1.100.0
rustup target add wasm32-unknown-unknown --toolchain 1.100.0
```

The Cargo invocation in the project is `cargo +1.100.0`. An older default rustc
is not a problem as long as the 1.100.0 toolchain is installed.

## Quick start

```sh
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler
./target/debug/wasmrustwasm --help
```

## Artifacts

| Path | Meaning |
|---|---|
| `target/debug/wasmrustwasm` | native CLI |
| `target/wasmrustwasm/compiler_project.wasm` | selfhost project test |
| `target/wasmrustwasm/compiler.wasm` | canonical compiler state |
| `dist/` | publishable package (Wasm + JS + hashes) |
| `compat/*.json` | reports (corpus, browser, budgets, std matrix) |

## Tests and gates

```sh
# core suite
cargo +1.100.0 test -p compiler
cargo +1.100.0 test -p wasmrustwasm
cargo +1.100.0 test -p backend
cargo +1.100.0 test -p backend-wasmrustwasm

# C backend (needs clang)
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p backend-c --test native_differential

# quick gate: build + compiler + rust100 + selfhost smoke/whole
./scripts/gate.sh --quick

# full gate: additionally check_all (browser, C, corpus, agents)
./scripts/gate.sh --full

# corpus report (T0–T3 + compile-fail)
./scripts/corpus.sh --report
```

`check_all.sh` builds everything, runs the compiler/CLI/C suites, builds
`compiler_project.wasm`, copies it to `compiler.wasm`, checks browser smoke,
rust100, compat, and the agent/server tests.

## Selfhost / fixpoint

The selfhost test compiles the compiler source (9 files + bootstrap entry)
with the native compiler to `compiler_project.wasm` and checks that this
compiler can build a project. The fixpoint test additionally compiles the
source with the generated Wasm and compares `c2 == c3`:

```sh
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cargo +1.100.0 test -p compiler --test selfhost selfhost_fixpoint -- --ignored --nocapture
```

The fixpoint is the strongest proof for the selfhost subset. It takes
a few seconds to minutes and needs a lot of stack (the test sets the
thread stack size itself).

## Creating `dist/`

```sh
./scripts/dist.sh
# -> dist/compiler.wasm, dist/wasmrust.js, SHA256SUMS, BUILD-INFO.txt, ...
```

`dist.sh` copies **only** an already-built compiler. It checks:

1. `target/wasmrustwasm/compiler.wasm` exists,
2. no file in `crates/compiler/src` is newer than the Wasm.

If the Wasm is stale, the script aborts. Then first:

```sh
./scripts/check_all.sh
# or specifically:
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
```

`dist/README.md` contains the quick guide; `dist/example.mjs` is a
minimal Node example (`run(5) = 6`).

## Public staging

```sh
./scripts/public_sync.sh --check     # builds staging + browser smoke, no push
./scripts/public_sync.sh --push      # Friday/owner only, requires a remote
```

The script copies the complete source (C), `compat/`, `docs/`, and
`dist/`, sanitizes paths, checks for internal MDs/PII, and writes a
public `README.md`. `--no-wasm` produces a staging area without
`dist/compiler.wasm` (for lean snapshots; the builder then does not work).

## Release

`scripts/release.sh` and `scripts/release_verify.mjs` build/verify a
release artifact (attestation, hashes). For normal everyday use, `dist.sh`
is enough; the release script is intended for signed/versioned packages.

## Troubleshooting

| Symptom | Cause / solution |
|---|---|
| `compiler.wasm fehlt` | Run `check_all`/the selfhost build |
| `compiler.wasm ist älter als ...` | Source changed; rebuild (guard) |
| Browser smoke: `SKIP (kein Chrome)` | Install Chrome or set `CHROME_BIN` |
| `wasm-bindgen` error | `GlueMode::Bindgen` only with wasm-bindgen; default is minimal |
| C backend: `clang` missing | Install clang or skip the test |
| Selfhost: stack overflow | Test uses a large thread stack; Node driver may need `--stack-size` |
| `memory.grow`/OOM | Check budgets; large projects need more guest memory |
| OPFS unavailable | Secure context (https/localhost) required |

## Further reading

- [`testing.md`](testing.md) — test pyramid and oracle
- [`usage.md`](usage.md) — CLI and JS API
- [`dist.md`](dist.md) — the ready-to-use package
- [`tutorial-t0.md`](tutorial-t0.md) — first build
- [`deployment.md`](deployment.md) — deployment
- [`native.md`](native.md) — native path
