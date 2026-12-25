# Tests and verification

## Test pyramid

| Level | Location | Purpose |
|---|---|---|
| Unit tests | `crates/*/src` + `tests/*.rs` | lexer/parser/typecheck/IR/encoder, small semantic cases |
| Compiler E2E | `crates/compiler/tests/codegen_run.rs`, `regressions.rs`, `patterns.rs`, `collections.rs`, `format.rs`, `iterators.rs`, `traits.rs`, `generics.rs`, `cow.rs`, `rc_cell.rs` | source → Wasm → Node execution with exact values |
| Compile-fail | `tests/compile_fail.rs` | unsupported cases must produce clear errors |
| CLI E2E | `crates/cli/tests/e2e.rs` | ZIP → ZIP, manifest, error codes, daemon, C emitter |
| Native C | `crates/backend-c/tests/native_c.rs`, `native_differential.rs` | C99 emitter vs. Wasm (differential, ignored) |
| Rust 1.100 oracle | `tests/rust100_compare.rs` | rustc reference vs. Wasm, exact stdout values |
| Corpus | `scripts/corpus.sh` | T0/T1/T2/T3 + compile-fail |
| Selfhost | `tests/selfhost.rs` | compiler compiles itself; fixpoint |
| Browser | `scripts/browser_smoke.mjs`, `p0_check.sh` | Chrome/Firefox, builder, OPFS, offline, stress |
| Host ABI (D4) | `hostabi/run_hostabi.mjs` (internal) | VFS/OPFS/Node, path/time/env/IO, capabilities, ABI v1 |
| Size/memory | `tests/size_report.rs`, `budget_check.mjs`, `arena_stage_probe.mjs` | slot sizes, guest peak, budgets |

As of v2.626: **849 tests** (0 failed, 11 ignored); the largest suite is
`regressions` with **490** cases, plus **157** compile-fail and **56**
CLI E2E.

## Quick commands

```sh
# full compiler
cargo +1.100.0 test -p compiler

# single suite
cargo +1.100.0 test -p compiler --test codegen_run

# single test (exact name)
cargo +1.100.0 test -p compiler --test regressions string_replace_all -- --nocapture

# CLI
cargo +1.100.0 test -p wasmrustwasm

# C backend (clang)
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p backend-c --test native_differential

# gates
./scripts/gate.sh --quick
./scripts/gate.sh --full
./scripts/gate.sh --extended
```

## rust100 oracle

`tests/rust100_compare.rs` compiles the programs in `examples/rust100/` with
**rustc 1.100.0 → wasm32** and with wasmRUST, runs both in Node, and
compares stdout exactly. This is the strongest conformance proof for T0/T1.

```sh
cargo +1.100.0 test -p compiler --test rust100_compare -- --ignored --nocapture
```

As of v2.626: **454/454 PASS** (405 rust100 programs + 49 apps). The
apps runner counts separately at **50/50** (49 corpus apps + the regression
`app_matrix_nested` from `apps/red/`). The numbers are also in
`compat/corpus-report.json`, `compat/apps-report.json`, and the test log.

> Note: the oracle needs `rustc +1.100.0` and `wasm32-unknown-unknown`;
> without the toolchain, the test is skipped/fails.

## Corpus

```sh
./scripts/corpus.sh --list
./scripts/corpus.sh --report
```

Categories:

- `t0_sprache` — language features (patterns, traits, generics, format, control),
- `t1_std` — standard library (collections, string, Vec, options, queues),
- `t2_apps` — combined programs (`examples/apps/`),
- `t3_plattform` — platform/native cases (`examples/t3/`, VFS),
- `cf` — compile-fail corpus (`tests/compile_fail.rs`), must be 100% green.

The report lands in `compat/corpus-report.json`. As of v2.626: **469/469**
(t0 297, t1 98, t2 59, t3 15), cf 157. In addition: oracle **276**
(212 green / 0 red / 32 rejected / 32 extension), apps **50/50**, security
**480 cases / 474 PASS / 0 FINDING / 6 INFO** (strict green), Prep
**294 expected** (269/5/20), T3 vendor **114 cases** (114 green, 0 open),
J2 std **159/159** (4 open), release self-test **21/21**.

Oracle measurement: differential **327/434**, fuzz **360/360** (seed 10),
bench **20/20**.

## Bounds and host ABI

- **Vec index bounds:** Before the fix, the R8 finding read OOB at `v[i]`
  outside the bounds and returned 0; `d1-core/vec_index_oob` is green after
  the core fix. `TExpr::Load` checks `0 <= i < len` for scalars, String pairs,
  and bytes, and traps on OOB (rustc parity; `vec_string_read_oob`
  and `vec_byte_read_oob` are also green, the fix includes `LoadByte`).
  Since the String-store fix, `v[i] = s` on `Vec<String>` is checked as well.
  With the kernel P0 fix, **23/23 bounds oracle cases are green**
  (store/named/byte/VecVec/LoadAt/StrSlice). The `entry()` binding form
  now writes back; open items remain inline `*m.entry(..) += 1` and
  String entry bindings.
  Reproduction (internal, not part of this public snapshot):
  `node oracle/run_oracle.mjs --summary` or
  `oracle/cases/d1-core/vec_index_oob.rs`.
- **Host ABI (D4):** `hostabi/` is a host prototype (VFS/OPFS/Node,
  path/time/env/IO, capabilities, ABI v1), not yet in the compiler path.
  `node hostabi/run_hostabi.mjs` → **141/141 OK**;
  `node hostabi/demo_hostabi.mjs` is the end-to-end example.
  `fs_roundtrip` runs as an E2E test via the memory, Node, fake-OPFS, and
  import-ABI paths. The file/handle ABI v1 (`file_*`, `FileTable`,
  max. 64 handles/128 MiB) is complete on the host side; the core still lacks
  the handle type and `std::fs::File`/`OpenOptions`. Memory-mode handles are
  ABI-2. Checklist: `hostabi/INTEGRATION.md`. The `hostabi/` prototype is
  **not part of this public snapshot**.
- **`push_str`/`push(char)` memory:** The oracle bench `char_iter_loop`
  (10k×4 characters) reaches **2,000,814,080 B ≈ 2.0 GiB guest**; 40k → 763 MiB/13 s; 5k×2
  ≈ 250 MiB, 10k×1 (`push(char)`) ≈ 500 MiB, 100k → 441 s/4 GiB OOM. The cause is
  O(n²) allocation without amortized growth (P0, recommendation:
  build the buffer/`format!` once).

## Security suite

`security/run_security.mjs` (internal, not part of this public snapshot)
checks ZIP/path, limits, manifests/vendor, parser, build server, CLI
(`run`/`test`/`init`/`daemon`/`build-native`), 200 deterministic fuzz cases,
and the app corpus:

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build -p wasmrustwasm
node security/run_security.mjs              # report: compat/security-report.json
node security/run_security.mjs --strict     # exit 1 on findings/harness errors
node security/run_security.mjs --area cli --filter <id> --keep
```

As of v2.626: **480 cases · 474 PASS · 0 FINDING · 6 INFO**, `--strict` green.
The 6 INFO entries are hardening observations, not findings. F12 (`[glue] name`) is fixed: central
validation in `crates/backend/src/config.rs` and in the selfhost driver
(`scripts/selfhost_build.mjs`) check `[A-Za-z0-9_-]{1,128}` without path parts.

## Differential (native C)

`tests/differential.rs` (active, rustc-native oracle) and `backend-c/native_differential.rs`
compare the Wasm execution with the C backend/native rustc. They are an
additional oracle, not a replacement for rust100.

```sh
cargo +1.100.0 test -p compiler --test differential -- --nocapture
cargo +1.100.0 test -p backend-c --test native_differential
```

## Native/platform

```sh
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p wasmrustwasm --test e2e
cargo +1.100.0 test -p wasmrustwasm --test t3_native
node scripts/platform_matrix.mjs
node scripts/native_repro.mjs
node scripts/native_c_agent.mjs
node scripts/native_sign.mjs --path <app> --dry-run
```

As of v2.626: backend-c **7/7**, CLI E2E **56/56**, T3 native **1/1**,
platform matrix **9/9** objects/archives/manifests (ELF/COFF/Mach-O +
static archives), reproducibility **5/5 targets / 21 artifacts**.
Oracle differential **327/434**, fuzz **360/360** (seed 10), bench **20/20**,
C-vs-WASM differential **61 examples**. Cross shared/link runs
with managed Zig 0.13.0 **7/9** (2 MSVC skips without Windows SDK); without Zig,
the steps remain `skip (zig missing)`.

## Selfhost and fixpoint

The selfhost test builds the compiler from its 9 source files + bootstrap entry:

```sh
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
```

The fixpoint test compiles the source with the generated Wasm again and
checks `c2 == c3`:

```sh
cargo +1.100.0 test -p compiler --test selfhost selfhost_fixpoint -- --ignored --nocapture
```

As of v3.014: fixpoint **27,829,960 B / 81.9 s** in the release profile
(c2==c3; c1 27,830,644); selfhost `whole` **27,824,987 B**; guest
**228/1098/1444 MiB** (reserve ~604 MiB). The dist artifact is
**27,830,644 B** (SHA `1d5d8482…`). The fixpoint is the strongest
proof that the compiler masters its own subset.

## Browser smoke

```sh
node scripts/browser_smoke.mjs --require
node scripts/browser_smoke.mjs --require --offline
node scripts/browser_smoke.mjs --require --stress
./scripts/p0_check.sh
```

The smoke test starts a local HTTP server, opens headless Chrome via CDP, and
checks:

- module gzip ≤ 16 MiB, compile time < 5 s, guest peak ≤ 1 GiB,
- `run(0)`/`run(5)` exact,
- worker cancel, VFS/OPFS, upload, preview, builder, sandbox, project ZIP,
- builder web (`zipOk`, `loaderOk`, `persistOk`, `resetOk`, `errorOk`,
  `recoverOk`, `telemetryOk`, `versionsOk`, `swOk`),
- mobile budget (`guest.mobileOk`, ≤ 512 MiB),
- optional offline reload and 20k-function stress.

`p0_check.sh` combines standard/offline/stress and writes
`compat/p0-report.json`; Firefox is mandatory cross, WebKit runs with a
documented stack skip (`--allow-known-stack-limit`). The strict
WebKit run remains red until the core frame reduction takes effect.

## Gates

| Command | Scope |
|---|---|
| `./scripts/gate.sh --quick` | build, compiler suite, rust100, selfhost smoke/whole |
| `./scripts/gate.sh --full` | additionally `check_all.sh` (C, CLI, browser, corpus, agents) |
| `./scripts/gate.sh --extended` | additionally `regressions_oracle_audit.mjs` (rustc counter-check of regression expectations) |
| `./scripts/check_all.sh` | full matrix incl. `compiler_project.wasm` |

`check_all.sh` copies `compiler_project.wasm` to `compiler.wasm` at the end.
Afterwards `./scripts/dist.sh` for the public package.

## Budgets

| Budget | Value |
|---|---|
| Compiler module gzip | ≤ 16 MiB |
| Browser compile | < 5 s (standard probe) |
| Browser guest peak | ≤ 1 GiB |
| Stress 20k functions | ~230 MiB peak, ~1.4 s |
| Guest total budget | 2 GiB; reserve = 2048 MiB − guest peak |
| Native allocations | monitored with `scripts/memory_report.sh`/profiles |

## Adding tests

- Compiler E2E: add source and calls in `tests/common/mod.rs`, exports
  and asserts in `tests/codegen_run.rs` (or the matching suite).
- New language features: at least one positive case + one compile-fail case.
- rust100: new file in `examples/rust100/` + run the oracle.
- Selfhost: after core changes, `selfhost_whole_wall` and fixpoint.
- Browser: the standard smoke is enough for most changes; for SW/OPFS
  additionally `--offline`.

## Troubleshooting

| Symptom | Solution |
|---|---|
| Test cannot find Node | Install Node 20+, check `PATH` |
| rustc 1.100 missing | `rustup toolchain install 1.100.0` |
| Wasm invalid | `node -e "WebAssembly.validate(...)"`; check emitter/stack checker |
| Browser smoke SKIP | Install Chrome or set `CHROME_BIN` |
| Cross-browser SKIP | `npm i playwright && npx playwright install firefox` |
| Fixpoint fails | Read the selfhost wall; change is outside the subset |
| Memory too large | `arena_stage_probe.mjs`, `memory_report.sh`, check budgets |
