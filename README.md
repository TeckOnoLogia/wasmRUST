# wasmRUST

> **Status: Early Preview (version 2.704).** This is a defined Rust
> subset (T0–T3), not full Rust. T0/T1 are production-usable; T2/T3,
> C9/C10/C3/D4, and native signing are still being expanded.
> Independent project — not affiliated with the Rust project or the Rust
> Foundation.

A standalone compiler for a Rust subset that emits **WebAssembly directly**
(no LLVM, no cargo/wasm-bindgen in the production path) and **compiles
itself**: the compiler running in WASM reproduces its own source byte-for-byte
(fixpoint `c2 == c3`).

It accepts a ZIP/Rust project and returns a store-only ZIP containing
`<name>.wasm`, `<name>.js` (minimal glue), `<name>.d.ts`, and `index.html`.
There is also a **serverless browser builder** (project → Wasm directly in the
page) and a native C backend path.

**Version:** 2.704 · snapshot/Wasm hash: `dist/BUILD-INFO.txt`

## Weekly upload

The plan is to publish an updated project snapshot to the public repository
**on as many Fridays as possible** — best effort, manually by the maintainer.
Every upload is tagged `snapshot-YYYY-MM-DD`; the latest Friday snapshot is
the public reference. Some weeks may be skipped. Until the 1.0 release, uploads
are marked as **pre-release**. The public weekly plan is in
[`NEXT-WEEK.md`](NEXT-WEEK.md).

**Status v2.704 (2026-12-11, including split_whitespace next/last, lines next/last option, split next/last option, rev/enumerate+skip/take count, bytes nth option, next/last is_some/is_none, to_degrees/to_radians, find/rfind option compare, bytes next/last option, chars last option, rev/enumerate count, map/filter-map count, split filter count, replacen char patterns, rsplit collect, find/rfind as values, to_ascii_case string aliases, chars enumerate/char_indices, env result methods, lines/split skip/take collect, Vec iter collect chains, String::from_iter, String::replacen, skip/take chain adapters, trailing rev after adapters, {:e} precision < 1e22, Vec<char> chains, filter/map adapter chains, float display/debug magnitudes < 1e22, Vec<u8> from bytes chains, the Path subset, bytes map collect, bytes views and bytes iteration, chars map collect, chars filter collect, string collect from chars, splitn collect, Vec::capacity/extend_from_slice/fill, Duration foundations, float magnitudes >= 9.2e18, struct statics with Vec fields, methods on struct statics, struct statics, iterator adapters over array statics, for/iter over array statics, const/static arrays `[T; N]`, `{:.16}` float precision, literal receivers for parse, `?` on parse, str::parse as Result locals, documented J2 boundaries for proc-macros/build.rs, flat_map with field/call closures, flat_map with Vec-variable closures, flat_map collect, flat_map-lite sum/count, fold over Vec<String>, min_by/max_by for Vec<String> with rustc tie semantics, min/max for Vec<String>, split_at tuple variables, match-split_at guards, match split_at value form, split-match guards, match split_first/split_last, Vec::split_last, Vec::split_first, Vec::split_at, filter().map().step_by() for sum/count/collect, filter().map().count() and rev().filter().map(), step_by().filter() and filter().step_by() for sum/count/collect, step_by().sum()/collect(), the step_by iterator adapter and chars().rev() loops, Vec::binary_search and String::chars().nth, Option::map_or/map_or_else and String::matches(pat).count, trait-object vtables for heterogeneous layouts via pointer/thunk ABI, Rc/Arc refcount with Drop, rustc-compatible return-before-drop ordering, the rustc-style ptr,len,cap layout for all String struct fields and Vec<String> elements, gate --extended, and prep message harmonization):** **942** compiler tests, rust100+apps **454/454**
(405 + 49), corpus **469/469**
(297/98/59/15), cf **158**, CLI E2E **56/56**, 61 C differential examples,
oracle **276** (212/0/32/32) with differential **327/434**, fuzz
**360/360** (seed 10), and bench **20/20**, security **480 cases / 474 PASS /
0 FINDING / 6 INFO** (strict green),
apps runner **50/50**, Prep **294 expected** (269/5/20), T3 vendor
**114 cases** (114/114). Fixpoint **26,172,995 B** (c2==c3), selfhost `whole`
**26,167,988 B**; guest **972/1301 MiB** (2 GiB budget); dist
**26,173,645 B** (SHA `7bb7234a…`). Toolchain: managed
Zig **0.13.0**, platform matrix **7/9 shared+link** (2 MSVC skips),
release self-test **21/21**; goal **44/35/2/4** (51.8 % done-only / 75.9 % weighted).

## What v2.704 can do

- **String layout:** String **struct fields** (incl. generic/`@vtup`),
  **`Vec<String>` elements** (12 bytes), **String locals**, **String
  parameters and returns**, and **`Option<String>`/`Result<String,_>`
  payloads** use rustc-style `ptr,len,cap` records; callers pass the cap (or
  0) and functions return it. To keep the selfhost browser stack margin, the
  compiler receiver `FnCx` was reduced by 20 slots by bundling parallel
  metadata tables, and the numeric method-dispatch block of
  `infer_methodcall` now lives in a separate helper (browser big stack
  minimum 0.70 MB). The global 512–768 cap table was removed in v2.626:
  every String local grows through its own cap slot (`base+2`); string
  assignments reset the cap to 0, and non-3-slot payload binds fall back to
  an always-reallocating append. Vec<String> element cap slots (bytes 8–11
  of each 12-byte record) are written explicitly (0 on push/store/collect/
  insert/get_mut) and moved as a third word by swap/sort/dedup/retain;
  in-place growth on elements (`v[i].push_str(..)`/`v[i].push(..)`) loads the
  element record, grows via its cap slot (bounds-checked) and writes
  ptr/len/cap back.
- **Restricted viewers:** `examples/fallback/index.html` is a fully static
  app gallery (no WebAssembly, no WebGL, no external scripts); the browser
  demos link to it. The project uses no WebGL; only WebAssembly is required.

- **Result payloads:** Result locals with scalar, String, and named
  payloads; `match res`, `if let Ok/Err`, and `?` chains with
  `From` conversion (slot-compatible). **Unit-Ok (`Result<(), E>`) is
  complete** — annotation, locals, assignment, `Ok(())`/`Err(())`,
  match (statement/value), `if let Ok(())`, return, and `?`.
- **App findings closed:** `name(n).len()`, enum init via `if`,
  enum field assignment from a call, and `Vec<Struct>::sort_by`.
- **`std::time::Duration`:** from_*/as_*/subsec_*/checked_* and arithmetic
  (oracle 8/8); **`std::env`** is WASM-static (`var`=Err, `var_os`=None,
  `args()`=0, `set_var`/`remove_var` trap; oracle 7/7);
  **Option adapters** `ok_or(..)?`, `and_then(fn)`, `filter`, `take`/`replace`;
  `v.push(<call>)`, `Vec<Struct>::swap`, `matches!(EnumLit, ..)`, and
  `field.push_str(..)`, `m.remove(k).is_none()/is_some()`,
  `s.get(a..b)`, `s.chars().collect()`, `v.drain(a..b).collect()`,
  `fold`/`zip` over `Vec<Struct>`, and `SystemTime`/`UNIX_EPOCH`.
- **Hardened names:** `[glue] name` is validated against
  `[A-Za-z0-9_-]{1,128}` (no path/newline/quote); this closes path
  traversal, ZIP slip, and JS/HTML injection through the name (F12).
- **Stability:** oracle R13/R14 (**276** cases: 212/0/32/32), security
  **480/473/0/7**; the String-store fix closes `v[i] = s` on
  `Vec<String>` (OOB traps).
- **Host-ABI prototype (D4, internal):** the mainline repository contains a
  `hostabi/` prototype with VFS/OPFS/Node, path/time/env/IO, capabilities,
  and ABI v1 (**141/141** tests); `fs_roundtrip` runs as an E2E test over
  memory, Node, fake OPFS, and import ABI paths. It is **not part of this
  public snapshot** and not yet in the compiler/glue path. The file/handle
  ABI v1 (`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
  handles/128 MiB) is complete on the host side; the core handle type and
  `std::fs::File`/`OpenOptions` are missing. Checklist: internal
  `hostabi/INTEGRATION.md`.
- **Apps:** 50 apps under `examples/apps/` (JSON, INI, CSV, ledger,
  scheduler, template, diff, matrix, …); the apps runner is **50/50** green,
  including the internal regression `app_matrix_nested` (from `apps/red/`).
- **Language/std:** traits/generics/display, Vec/map subset, VFS,
  formatting, async ready futures; details in `docs/subset.md` and
  `docs/std-api.md`.
- **Native:** C99 emitter, cross targets, static archives, shared
  libraries, package manifest, and signing scaffold.
- **Release status:** native binaries are currently **unsigned** (no
  certificates/Apple ID in the repository); checksums are included. Public
  uploads are **pre-releases** until 1.0.

## Use it now (`dist/`)

`dist/` contains the built compiler and the JS driver:

```
dist/compiler.wasm     the compiler
dist/wasmrust.js       ESM driver (createRunner/loadRunner/compile/run)
dist/example.mjs       minimal Node example
dist/SHA256SUMS        checksums
```

```sh
node dist/example.mjs
# run(5) = 6
```

Or in the browser:

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // loads ./compiler.wasm
const wasm = runner.compile(source);        // Uint8Array
const value = await runner.run(source, 'run', [5]);
```

## Browser builder (serverless)

`examples/builder_web/` compiles a project entirely in the browser
(Web Worker + `compiler.wasm`, no build server): editor, multi-file projects,
progress/cancel, `run(n)` preview, download as `.wasm`/`loader.js`/ZIP,
project import/export, OPFS persistence, and an offline service worker.

```sh
./scripts/dist.sh
python3 -m http.server 8000
# -> http://localhost:8000/examples/builder_web/
```

Details: `docs/browser.md`.

## Release/CI and toolchains

- `.github/workflows/ci.yml` tests macOS ARM64, Linux x86_64, and Windows
  x86_64 with pinned toolchains; `release.yml` builds release artifacts
  (tag `v*` or manual, publish opt-in).
- `node scripts/ci/selftest.mjs` checks workflows, reproducibility, SBOM,
  signing dry-run, and release verification.
- `toolchains/zig.json` + `wasmrustwasm toolchain install zig@0.13.0` make
  Zig a managed cross-toolchain addon (cache/offline/SHA256).
- Details: `docs/ci.md`, `docs/release-handoff.md`, `docs/native.md`.

## Build from source

```sh
# Rust 1.100 + wasm32 target, Node 20+
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler

./target/debug/wasmrustwasm build app.zip -o out.zip
./target/debug/wasmrustwasm check app.zip --json
./target/debug/wasmrustwasm probe app.zip

# ready-to-use package
./scripts/dist.sh
```

Native execution: `wasmrustwasm build-native app.zip -o dir --binary <export>`
(C99 emitter + clang). Other entry points: `serve` (HTTP build server),
`daemon` (JSON-RPC), `ir-check`/`ir-emit`/`emit-c`.

## Supported project shape (T0/T1)

| Tier | Meaning | Status |
|---|---|---|
| T0 | no external dependencies, no build scripts | fully supported |
| T1 | path dependencies/workspace members only | fully supported |
| T2 | standard library/system APIs | subset (std matrix) |
| T3 | registry/vendor dependencies | only with `vendor/<name>` sources |
| T4 | build.rs, proc macros, native deps | **clear rejection** (`--allow-unsupported` forces) |

- The entry point is `src/lib.rs`; for bin-only projects (`src/main.rs`),
  `main()` is compiled and the export `__main_entry` is generated.
- `probe` classifies the tier, including workspace members, path-dependency
  recursion, `[lib] proc-macro = true`, and dev/build dependencies.
- `build`/`check` reject T4 and registry dependencies without
  `vendor/<name>`.

## Documentation

The detailed documentation lives in `docs/`:

- [`docs/README.md`](docs/README.md) — index and reading order
- [`docs/tutorial-t0.md`](docs/tutorial-t0.md) — project → Wasm → run
- [`docs/architecture.md`](docs/architecture.md) — pipeline, crates, IR, selfhost
- [`docs/native.md`](docs/native.md) — C backend, cross targets, packaging, signing
- [`docs/usage.md`](docs/usage.md) — CLI, ZIP/manifest, JS API, error codes
- [`docs/subset.md`](docs/subset.md) — Rust subset and limits
- [`docs/std-api.md`](docs/std-api.md) — supported std APIs
- [`docs/building.md`](docs/building.md) — toolchain, tests, `dist/`
- [`docs/testing.md`](docs/testing.md) — test pyramid, rust100, corpus, fixpoint
- [`docs/development.md`](docs/development.md) — AI onboarding and change paths
- [`docs/browser.md`](docs/browser.md) — browser builder, OPFS, offline
- [`docs/deployment.md`](docs/deployment.md) — static deployment, Node, native packages
- [`docs/dist.md`](docs/dist.md) — the ready-to-use package
- [`docs/releases.md`](docs/releases.md) — release notes and migration
- [`docs/faq.md`](docs/faq.md) — FAQ
- [`docs/security.md`](docs/security.md) — security status and reporting

## Tests

```sh
cargo +1.100.0 test -p compiler
./scripts/gate.sh --quick          # build + targeted gates
./scripts/gate.sh --full           # full matrix (check_all)
./scripts/p0_check.sh              # browser P0: standard/offline/stress
```

The browser smoke test runs in headless Chrome (`scripts/browser_smoke.mjs`)
and is part of `check_all`; optional cross-browser runs use
`scripts/browser_smoke_cross.mjs` (Playwright, Firefox tested).
Rust 1.100 oracle: `tests/rust100_compare.rs`; corpus: `scripts/corpus.sh`.

## Repository

```
crates/        compiler (lexer/parser/typecheck/IR/emitter), CLI, backends, ZIP/glue
examples/      rust100 oracle, apps, browser builder, browser smoke
scripts/       gates, build server, runner, selfhost drivers, P0, dist
compat/        std API matrix, corpus/budget/browser reports
docs/          public documentation (architecture, usage, tests, development)
dist/          ready-to-use package (compiler.wasm + wasmrust.js + hashes)
```

## Known limits

- **Rust subset:** documented in `docs/subset.md`; no claim to cover all of
  Rust/the ecosystem.
- **Adapter chains:** `ok_or`/`ok_or_else`/`map_err`/`and_then`/`filter`/`take`
  are supported only in the documented individual/test forms, not as
  arbitrary chains.
- **Platform (D6):** `std::path` is implemented (`Path`/`PathBuf`,
  `Path::new`, `file_name`/`extension`/`file_stem`/`parent`, `components`,
  `to_string_lossy`); `std::time::Duration`/`UNIX_EPOCH` and a WASM-static
  `std::env` (`var`=Err, `args`=0) are available;
  `SystemTime::now()`, threads, and networking are open.
- **Async (D7):** `async fn`/blocks, `.await`, `block_on`, and `join!` work
  for ready futures; async closures, async struct returns, `await` in sync
  fns, and real executors/`spawn` are open.
- **Vec index bounds:** the R8 OOB finding is closed for `v[i]` reads
  (scalar/String/bytes): `v[i]` checks `0 <= i < len` and traps on OOB
  (rustc parity; `vec_index_oob`, `vec_string_read_oob`,
  `vec_byte_read_oob` green). Since the String-store fix, this also applies
  to `v[i] = s` on `Vec<String>`. Since the kernel P0 fix, **23/23 bounds
  oracle cases are green** (store/named/byte/VecVec/LoadAt/StrSlice).
  The `entry()` binding form writes back; open items are inline
  `*m.entry(..) += 1` (parser) and String entry bindings.
- **String growth:** stage 1 is implemented: local String variables and
  by-value `mut String` parameters grow amortized (40k/100k in
  42–84 ms/64 MiB). String fields, Vec elements, `&mut` parameters, and
  returns are still O(n²); `field.as_str()` on local String fields is open.
- **Tuple String / `Vec<char>`:** tuple returns with `String` and
  `collect::<Vec<char>>()` are open.
- **Locations:** the parser reports line/column (`P001`); typecheck/emit
  errors name the function and context.
- **Std scope:** defined matrix (`docs/std-api.md`); threads, networking,
  real trait-object vtables, refcounted `Rc/Arc`, and GATs are open.
- **Panic messages:** `panic!`/`assert!` produce a Wasm trap without a
  message.
- **Native:** C backend + system C toolchain (clang); cross shared/link
  needs Zig (managed 0.13.0), 2 MSVC targets remain skipped.
- **Performance:** maps/sets are Vec-based; intended for small/medium
  projects. String growth is amortized only for local variables/by-value
  `mut String`; fields/Vec/`&mut`/returns can still be O(n²)
  (5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 chars ≈ 2.0 GiB, 100k OOM).

## Security

- Security suite: **480 cases / 474 PASS / 0 FINDING / 6 INFO**
  (`compat/security-report.json`, strict green).
- Reporting, supported versions, and known INFO cases:
  [`docs/security.md`](docs/security.md) and [`SECURITY.md`](SECURITY.md).
- Native binaries are unsigned; checksums are in `dist/SHA256SUMS`.

## Contributing

Bug reports, T0/T1 examples, and documentation corrections are welcome.
Please **do not** post security vulnerabilities publicly (see
[`SECURITY.md`](SECURITY.md)). New core features must stay within the
self-hostable subset (`docs/subset.md`).

## License

MIT — see `LICENSE`.
