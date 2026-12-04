# `dist/` — the ready-to-use package

`dist/` contains the built compiler and the JS driver. It is the
delivery artifact; source and tests live in the repository.

## Contents

| File | Purpose |
|---|---|
| `compiler.wasm` | the compiler (Rust subset → WebAssembly) |
| `wasmrust.js` | ESM driver (`createRunner`, `loadRunner`, `compile`, `run`) |
| `wasmrust.d.ts` | TypeScript types for the JS API |
| `example.mjs` | minimal Node example (`run(5) = 6`) |
| `package.json` | `"type": "module"` for Node ESM |
| `README.md` | quick guide |
| `LICENSE` | MIT license |
| `VERSION` | package version |
| `SHA256SUMS` | checksums of all files |
| `BUILD-INFO.txt` | version, snapshot, Wasm hash/size, `source_newest` |

## Creating it

```sh
./scripts/dist.sh
```

The prerequisite is a fresh `target/wasmrustwasm/compiler.wasm`. The script
aborts if a file in `crates/compiler/src` is newer than the Wasm:

```sh
./scripts/check_all.sh          # builds compiler_project.wasm + copies to compiler.wasm
# or specifically:
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
./scripts/dist.sh
```

`--no-wasm` produces a package without `compiler.wasm` (only driver/docs); the
builder then does not work. `--out <dir>` changes the target directory.

## Node

```sh
node dist/example.mjs
# run(5) = 6
```

Your own code:

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './dist/wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./dist/compiler.wasm', import.meta.url))
);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5])); // 6
```

## Browser

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // loads ./compiler.wasm
const wasm = runner.compile(source);        // Uint8Array
const value = await runner.run(source, 'run', [5]);
```

`loadRunner` uses `fetch` and works in browsers/workers. In Node without
`fetch(file://)`, read the bytes yourself and use `createRunner(bytes)`
(see example above).

## Checksums

```sh
cd dist
shasum -a 256 -c SHA256SUMS
```

`BUILD-INFO.txt` additionally contains:

```
version=...
snapshot=...
compiler_wasm_sha256=...
compiler_wasm_bytes=...
source_newest=...
generated=...
```

This lets a package be mapped unambiguously to a source state.

## Versioning and updates

- `VERSION` in the repository is the source; `dist/VERSION` is copied.
- `dist/BUILD-INFO.txt` documents the snapshot.
- After compiler changes: rebuild → `dist.sh` → `public_sync.sh --check`.
- The freshness guard prevents new source from being published with an old Wasm.
- `--no-wasm` is intended for lean snapshots; the Wasm can then be
  distributed separately as a release asset.

## Deployment

- **Browser:** serve `compiler.wasm` + `wasmrust.js` same-origin; the
  builder loads both (see [`browser.md`](browser.md)).
- **Node:** import `dist/wasmrust.js`, read bytes from `compiler.wasm`.
- **Package:** copy `dist/` as a whole; ship `README.md`/`SHA256SUMS`.
- **MIME:** serve `.wasm` as `application/wasm`; `.js` as
  `text/javascript`; HTTPS for OPFS/service worker.

## API

The complete JS API (options, limits, errors) is in
[`usage.md`](usage.md). In short:

- `createRunner(source, options?)` → `{ compile, instantiate, run, evalNumber,
  instance, exports }`
- `loadRunner(url?, options?)` → loads `compiler.wasm` via `fetch`
- `RunnerError` for load errors/missing exports/limits

## Why not use `target/` directly?

`target/` is build output and can be overwritten at any time. `dist/` is
curated, with hashes, version, and docs; only this directory is
published.

## Public staging (owner)

```sh
# in the repository root
./scripts/public_sync.sh --check   # builds staging + browser smoke
./scripts/public_sync.sh --push    # Friday/owner only, remote required
```

Checklist before the push:

1. `VERSION`/`compiler.wasm` consistent (`dist.sh` guard).
2. `./scripts/gate.sh --full` green.
3. `compat/p0-report.json` green (browser).
4. Docs link check 0 broken; no PII/internal MDs.
5. `dist/SHA256SUMS` verified.
6. No push outside the owner/Friday run.
