# Usage

## CLI

```
wasmrustwasm — rust project (zip) -> wasm + js glue (zip)

wasmrustwasm build <in.zip> [-o out.zip] [--json]
               [--glue minimal|bindgen]
               [--target <triple>] [--dev] [--features a,b]
               [--name <crate>] [--allow-unsupported]
wasmrustwasm run <zip|folder|file.rs> [--main <export>] [--arg <value>]...
               [--json] [--timeout-ms <n>] [--features a,b] [--dev]
               [--name <crate>] [--allow-unsupported]
wasmrustwasm test [folder|zip|file.rs] [--test <file>] [--filter <substr>]
               [--json] [--timeout-ms <n>]
wasmrustwasm doctor [--json] [--require]
wasmrustwasm init <folder> [--force] [--with-tests] [--json]
wasmrustwasm probe <in.zip|Cargo.toml>
wasmrustwasm check <in.zip|file.rs> [--json] [--allow-unsupported]
wasmrustwasm ir-check <in.zip|file.rs>
wasmrustwasm emit-c <in.zip> [-o out.c]
wasmrustwasm ir-emit <in.zip|file.rs> [-o out.wasm]
wasmrustwasm build-native <in.zip> [-o out-dir] [--binary <export>]
               [--run <n>] [--app] [--cc clang] [--target <triple>] [--link] [--shared]
wasmrustwasm serve [--host <addr>] [--port <n>]
wasmrustwasm daemon
```

Status v2.626: `run` and `test` are **done** as a subset (tooling
**11/11**, CLI E2E **56/56**); `build-native` remains `partial`.

### build

```sh
wasmrustwasm build app.zip -o out.zip
wasmrustwasm build app.zip -o out.zip --dev --json
```

The output ZIP is always **store-only** and contains by default:

- `<name>.wasm` — the module,
- `<name>.js` — minimal glue (load/instantiate, `EXPORTS`),
- `<name>.d.ts` — TypeScript declarations,
- `index.html` — small demo.

Only use `--glue bindgen` when wasm-bindgen is involved; the
wasmrustwasm default path uses `minimal`.

### run

```sh
wasmrustwasm run demo --arg 5
wasmrustwasm run demo.zip --main run --arg 5 --json
wasmrustwasm run src/lib.rs --arg 5
```

Builds the project through the same backend path as `build` (ZIP, folder, or
individual `.rs` file), instantiates the Wasm in Node, and calls the export
(default `run`). Outputs:

- human: `run(5) = 6`
- `--json`: `ok`, `code`, `message`, `data.export`, `data.args`,
  `data.result`, `data.wasm_bytes`, `data.warnings`

`--arg` is repeatable. Integers default to `i32`; the suffixes `i32`,
`i64`, `f32`, `f64` select the type (`5i64`, `2.5f32`); floats without a
suffix are `f64`. The argument count is checked against the Wasm export
signature; `i32` is widened to `i64` for an `i64` parameter. `i64` results
are emitted in JSON as a string. `--timeout-ms` terminates Node after the
deadline (default 10000). T4/registry rejection and `--allow-unsupported`
behave as with `build`.

### test

```sh
wasmrustwasm test demo
wasmrustwasm test demo --filter smoke --json
wasmrustwasm test demo.zip --test tests/smoke.rs
```

Searches `tests/*.rs` (folder/ZIP) or uses `--test`. Each file is
compiled; exported functions
`#[no_mangle] pub extern "C" fn test_*() -> i32` are called without arguments.
`0` is PASS, any other value is FAIL.
`--filter <substr>` filters test names, `--json` returns `passed`, `failed`,
and `tests` (file, name, status, value, message). Exit code 1 on errors.
`#[test]` is **not** part of the subset; the message points to the
`test_*` harness. Test files are compiled as standalone sources
(no Cargo test crate/import of the library).

### doctor

```sh
wasmrustwasm doctor
wasmrustwasm doctor --json --require
```

Checks `rustc`/`cargo` (toolchain 1.100.0), the target
`wasm32-unknown-unknown`, `node`, `clang`, `ar`, `llvm-ar`, `zig`,
write permissions, and `dist/`. Table or JSON (`data.checks` with
`name`/`required`/`ok`/`detail`). Without `--require` the exit code is 0;
with `--require` and missing required parts, 1. No network access.

### init

```sh
wasmrustwasm init demo
wasmrustwasm init demo --with-tests
wasmrustwasm init demo --force --json
```

`--with-tests` additionally creates `tests/smoke.rs`; without this file,
`test demo` deliberately reports `keine tests/*.rs gefunden`.

Creates `Cargo.toml`, `wasmrustwasm.toml`, `src/lib.rs` (`run(n) = n + 1`),
`README.md`, and optionally `tests/smoke.rs`. Non-empty directories are
only overwritten with `--force`. Afterwards:

```sh
wasmrustwasm run demo --arg 5   # 6
wasmrustwasm test demo
```

### check

```sh
wasmrustwasm check app.zip --json
wasmrustwasm check src/lib.rs
```

`check` returns structured diagnostics (phase, message, line/column) and a
non-zero exit code on errors. `--json` is intended for tools/CI.

### probe

```sh
wasmrustwasm probe app.zip
wasmrustwasm probe Cargo.toml
```

Classifies the project into T0–T4, detects `build.rs`, proc macros,
dev/build dependencies, workspace members, and path-dependency recursion.

### ir-check / ir-emit / emit-c

```sh
wasmrustwasm ir-check app.zip
wasmrustwasm ir-emit src/lib.rs -o out.wasm
wasmrustwasm emit-c app.zip -o out.c
clang out.c -o app
```

`ir-check` lowers all functions into the IR arenas and verifies the IDs.
`ir-emit` writes a Wasm module directly. `emit-c` produces C99 for the native
subset.

### build-native

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
wasmrustwasm build-native app.zip -o out --app
```

Produces, via the C emitter and clang, `.c`, object, shared library, static
library, optionally a binary/`.app`, and a package manifest
(`out/<name>.native.json`). `--link`/`--shared`/`--target` use `zig cc`
when available (cross targets); without `zig`, the object/archive/manifest
remain and the step is reported as a skip. Reproducibility:
`node scripts/native_repro.mjs`.

Managed toolchains:

```sh
wasmrustwasm toolchain list --json
wasmrustwasm toolchain doctor --json
wasmrustwasm toolchain install zig@0.13.0
wasmrustwasm toolchain install zig@0.13.0 --offline
wasmrustwasm build-native app.zip -o out --target x86_64-unknown-linux-musl \
  --shared --link --toolchain zig
```

Cache, offline mode, checksums, and plugin providers:
[`native.md`](native.md#toolchains-addon).
Status v2.626: managed Zig 0.13.0, matrix **7/9** shared+link
(MSVC without Windows SDK skip); `mingw`/`musl-gcc` are PATH-only
system providers (`toolchains/system-providers.json`).

### serve / daemon

```sh
wasmrustwasm serve --host 127.0.0.1 --port 8080
wasmrustwasm daemon
```

`serve` is an embedded HTTP build server (`/health`, `POST /build`,
optional `/build-native`, `/build-source`). `daemon` speaks line-based
JSON-RPC (`ping`, `check`, `build`, `native`). The zero-dependency Node
SDK in [`../sdk/`](../sdk/) wraps both (`BuildServerClient`,
`DaemonClient`), ships the protocol schema (`sdk/protocol.schema.json`)
and is exercised end-to-end by `scripts/sdk_test.mjs`
(`compat/b5-sdk.json`).

### JSON schema (run/test/doctor/init)

The new commands use a stable envelope format:

```json
{ "ok": true, "code": "OK", "message": "", "data": { } }
```

Errors: `ok=false`, `code` e.g. `E_RUN_ARGS`, `E_RUN_EXPORT`,
`E_RUN_TRAP`, `E_RUN_TIMEOUT`, `E_TEST_FAILED`, `E_TEST_EMPTY`,
`E_DOCTOR_REQUIRED`, `E_INIT_EXISTS`; `message` is in German. `data` contains
the command-specific fields (`export`/`args`/`result`, `passed`/`failed`/
`tests`, `checks`, `path`/`files`). Diagnostics from the compiler remain
`P001`/`T001`/`G001`/`E001`.

## ZIP rules

| Rule | Value |
|---|---|
| Input | tolerant of Store **and** Deflate |
| Output | always store-only (method 0) |
| max. files | 4096 |
| max. file size | 128 MiB |
| max. total size | 512 MiB |
| paths | no `..`, no absolute paths |
| Cargo root | root or exactly one top-level folder; deeper manifests as fallback |

Multiple top-level candidates are an error. A project ZIP contains
`Cargo.toml` and `src/*.rs`; for bin-only projects (`src/main.rs`),
`main()` is compiled and `__main_entry` is exported.

## Manifest `wasmrustwasm.toml`

```toml
[glue]
mode = "minimal"      # minimal | bindgen
name = "demo"         # optional; otherwise Cargo/target name

[build]
target = "wasm32-unknown-unknown"
release = true
backend = "wasmrustwasm"

[profile.dev]
debug-assertions = true

[profile.release]
debug-assertions = false
```

Further settings come from `Cargo.toml` (features, `[lib] name`,
`[[bin]] name`, workspace members, path dependencies).

`[glue] name` is restricted to `[A-Za-z0-9_-]{1,128}`; path components,
whitespace, quoting/newlines, and injection characters are rejected with a
German manifest error (F12). `--name` overrides the crate name; the derived
default glue name is normalized to the same character class. `build-native`
uses the same validated name for `.c`/`.o`/libraries/manifest and writes
exclusively under `out`.

## Tiers

| Tier | Meaning | Behavior |
|---|---|---|
| T0 | no external dependencies, no build scripts | fully supported |
| T1 | path dependencies/workspace members only | fully supported |
| T2 | standard library/system APIs | subset (std matrix) |
| T3 | registry/vendor dependencies | only with `vendor/<name>` sources |
| T4 | `build.rs`, proc macros, native deps | **clear rejection**; `--allow-unsupported` forces |

`probe` returns the classification; `build`/`check` reject T4 and registry deps
without vendor sources.

### Cargo parity (T1/T3)

- Path dependencies may contain `..`; `probe` and `build` normalize them.
- Vendor sources: `vendor/<name>` or `<crate>/vendor/<name>`; additionally,
  `[source.vendored-sources] directory = "…"` is read from `.cargo/config.toml`.
- `package = "real_pkg"` aliases and hyphen keys (`foo-bar` → `foo_bar::…`)
  are resolved; key/package mismatch is rejected.
- `[lib] path`, `[[bin]] path`, `[lib] name`, `[[bin]] name`, and
  `[profile.*] debug-assertions` are honored.
- Target-specific dependencies are filtered by target platform; inactive
  deps do not count as T4.
- Cross-crate functions must be called **qualified**
  (`dep::value()`); unqualified calls are an error
  (Cargo module semantics).
- Features are isolated per crate; `pkg?/feat` on a non-optional
  dependency is rejected as with Cargo.
- T4 additionally includes `links` and `crate-type = ["staticlib"]`.

## JS API (`dist/wasmrust.js`)

The driver is an ES module (also Node ESM via `dist/package.json`).

```js
import { createRunner, loadRunner, RunnerError } from './wasmrust.js';
```

### `createRunner(source, options?)`

`source` is a `Uint8Array`, `ArrayBuffer`, or `WebAssembly.Module`.
Options:

| Option | Meaning |
|---|---|
| `imports` | Wasm imports (default: `{}`) |
| `maxSourceBytes` | limit for source text |
| `maxWasmBytes` | limit for generated Wasm |
| `maxMemoryBytes` | limit for guest memory |

Return (Promise):

| Field | Meaning |
|---|---|
| `compile(src)` | source text → `Uint8Array` (Wasm) |
| `instantiate(bytes, imports?)` | instantiate Wasm |
| `run(src, exportName?, args?, imports?)` | compile, instantiate, call function |
| `evalNumber(body, n?)` | `run(n)` helper for `i32` |
| `instance` | last instance |
| `exports` | compiler exports |

### `loadRunner(url?, options?)`

Loads `compiler.wasm` via `fetch` (browser) and calls `createRunner`.
The default URL is `./compiler.wasm` relative to the module.

### Node

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './dist/wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./dist/compiler.wasm', import.meta.url))
);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5])); // 6
```

### Browser

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // ./compiler.wasm
const wasm = runner.compile(source);
const value = await runner.run(source, 'run', [5]);
```

The browser builder uses the same driver in a web worker; see
[`browser.md`](browser.md).

## Host ABI (D4, prototype)

`hostabi/` (internal, not part of this public snapshot) contains the host-side
prototype for `fs`, `path`, `time`, `env`, and `io`, VFS/OPFS/Node adapters,
capabilities, and ABI v1. It is not yet wired into `build`/`run`; the D6 APIs
`std::path`/`std::time`/`std::env` remain open in the core.

```sh
node hostabi/run_hostabi.mjs    # 141/141 OK
node hostabi/demo_hostabi.mjs   # FS/Clock/Env/IO/ABI/File handle
```

ABI v1 uses `wasmrust.*` imports or the HostEnv block in memory
(pointer 1016); capabilities are default deny. `fs_roundtrip` runs as an
E2E test across the memory, Node, fake OPFS, and import-ABI paths. The
file/handle ABI **v1** is finished on the host side
(`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
handles/128 MiB, mode deny); the core still lacks the handle type and
`std::fs::File`/`OpenOptions`. Memory-mode handles are ABI-2. The
integration checklist (std paths, Path/Duration/`io::Error`,
Result signatures, Result match, `HostRuntime`/capabilities,
core handle type, native libc) is in `hostabi/INTEGRATION.md`; details:
`hostabi/REPORT.md`, `hostabi/ABI.md`.

## Error codes

| Code | Phase |
|---|---|
| `P001` | parser |
| `C001` | compile/project |
| `T001` | typecheck |
| `G001` | codegen/emit |
| `E001` | project/IO |
| `B001` | build/backend |

The messages are in German; `--json` returns `phase`, `message`, `line`, `col`,
and `code`.

## Security suite

```sh
cargo +1.100.0 build -p wasmrustwasm
node security/run_security.mjs
node security/run_security.mjs --strict
```

As of v2.626: **480 cases / 474 PASS / 0 FINDING / 6 INFO**, `--strict` green.
The internal `security/` suite (not part of this public snapshot) covers
ZIP/path, limits, manifests/vendor, parser, build server, CLI
(`run`/`test`/`init`/`daemon`/`build-native`), fuzzing, and the app corpus
(50 apps).
F12 (`[glue] name`) is fixed. Details: [`testing.md`](testing.md#security-suite).

## Limits

The supported language and std API are documented in [`subset.md`](subset.md)
and [`std-api.md`](std-api.md). In short: no arbitrary crates, no
`build.rs`/proc macros, no full Rust/LLVM, no threads/net/time,
no real trait-object vtables, no refcount drop. Panics produce a
Wasm trap without a message. Also open are `std::path`/`std::time`/
`std::env` (D6; 34 oracle cases), async edge cases (D7), chained
Option/Result adapters, String field methods, tuple returns with `String`,
`Vec<char>` via `collect`; `push_str`/`push(char)`
are amortized for String locals and by-value `mut String` parameters
(40k/100k → 42–46 ms, 64 MiB), the fallback for fields/Vec/`&mut`/returns
remains O(n²).
For the Vec index, **23/23 oracle cases are green** (scalar/named/byte/
VecVec store, `LoadAt`, double index, `StrSlice`); additionally,
`v[i].len()`/`is_empty()` and `Vec::with_capacity` overflows are guarded.
The `entry()` binding form (`let mut c = entry(); *c += 1`) writes back;
open remain inline `*m.entry(..) += 1` and String entry bindings.
The host ABI (`hostabi/`, internal) is a prototype (141/141 tests), not in the
compiler path; the file/handle ABI v1 (`file_*`) is finished on the host side,
the core handle type is missing.

## Further reading

- [`tutorial-t0.md`](tutorial-t0.md) — getting started with a T0 project
- [`std-api.md`](std-api.md) — supported std APIs
- [`deployment.md`](deployment.md) — shipping browser/Node/native
- [`native.md`](native.md) — C backend, cross targets, packaging
- [`releases.md`](releases.md) — changes and migration
