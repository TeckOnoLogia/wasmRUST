# Tutorial — T0/T1: Project → Wasm → Run

This tutorial builds a minimal Rust project (T0), compiles it with wasmRUST
to WebAssembly, and runs it in Node and in the browser.

## Prerequisites

- **Use only:** `dist/compiler.wasm` + `dist/wasmrust.js` (no Rust required).
- **Build from source:** Rust/Cargo 1.100, `wasm32-unknown-unknown`, Node 20+.
- ZIP tool (`zip`/`unzip`) for the command line.

## 1. Minimal project

```
demo/
├── Cargo.toml
└── src/lib.rs
```

`Cargo.toml`:

```toml
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
```

`src/lib.rs`:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    double(n) + 1
}
```

`run(5)` yields **11**.

## 2. Create the project ZIP

```sh
cd demo
zip -r ../demo.zip Cargo.toml src
cd ..
unzip -l demo.zip
```

Expected: `Cargo.toml` and `src/lib.rs` (both Store and Deflate are allowed).

## 3. Check and build

```sh
# syntax/typecheck
wasmrustwasm check demo.zip --json

# tier/T4 check
wasmrustwasm probe demo.zip

# build
wasmrustwasm build demo.zip -o demo-out.zip
unzip -l demo-out.zip
```

The output ZIP is **store-only** and contains:

| File | Purpose |
|---|---|
| `demo.wasm` | compiled module |
| `demo.js` | minimal glue (`EXPORTS`, `load`) |
| `demo.d.ts` | TypeScript types |
| `index.html` | small demo |

## 4. Run in Node

```sh
mkdir -p demo-run && cd demo-run
unzip ../demo-out.zip
node --input-type=module -e "
import { readFileSync } from 'node:fs';
import { load } from './demo.js';
const ex = await load(readFileSync(new URL('./demo.wasm', import.meta.url)));
console.log('run(5) =', ex.run(5));
"
```

Expected: `run(5) = 11`.

`load(bytes)` takes the Wasm bytes directly. The parameterless `load()` call
uses `fetch` and is intended for browsers/workers; in Node,
`fetch(file://…)` does not work.

Alternative without ZIP:

```js
import { readFileSync } from 'node:fs';
import { load } from './demo.js';
const ex = await load(readFileSync(new URL('./demo.wasm', import.meta.url)));
console.log(ex.run(5));
```

## 5. Run in the browser

```sh
python3 -m http.server 8000
# http://localhost:8000/demo-run/
```

`index.html` loads `demo.js`, instantiates `demo.wasm`, and calls `run(5)`.
For your own pages, import the loader:

```html
<script type="module">
  import { load } from './demo.js';
  const ex = await load();
  console.log(ex.run(5));
</script>
```

## 6. Without ZIP: browser builder

```sh
./scripts/dist.sh
python3 -m http.server 8000
# http://localhost:8000/examples/builder_web/
```

In the builder:

1. create/import `src/lib.rs` and additional files as needed,
2. **Build**,
3. preview `run(5)` → 11,
4. download as `.wasm`/`loader.js`/ZIP.

## 7. Without Rust: use `dist/` directly

```sh
node dist/example.mjs       # run(5) = 6 (its own mini example)
```

In your own JS:

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // loads dist/compiler.wasm
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5])); // 6
```

## 8. T1: path dependency

T1 allows workspace members and path dependencies:

```
app/
├── Cargo.toml          # helper = { path = "helper" }
├── src/lib.rs
└── helper/
    ├── Cargo.toml
    └── src/lib.rs
```

```sh
wasmrustwasm probe app.zip      # tier: T1
wasmrustwasm build app.zip -o out.zip
```

The compiler resolves the path dep recursively and concatenates the sources
into one namespace. Registry dependencies without `vendor/<name>` are T3/T4
and are rejected.

## 9. Reading errors

```sh
wasmrustwasm check demo.zip --json
```

Example:

```json
{
  "ok": false,
  "diagnostics": [
    { "code": "T001", "phase": "typecheck", "message": "…", "line": 0, "col": 0 }
  ]
}
```

Codes: `P001` parser, `T001` typecheck, `G001` codegen, `E001` project/IO,
`B001` build. The messages are in German and name the function/context.

## 10. Result payloads and `match res`

Since v2.612, Result locals carry scalar, String, and named payloads; a
`match` on the local and `if let Ok/Err` work:

```rust
fn parse(n: i32) -> Result<i32, String> {
    if n < 0 {
        Err(String::from("negativ"))
    } else {
        Ok(n * 2)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let res: Result<i32, String> = parse(n);
    match res {
        Ok(v) => v,
        Err(_) => -1,
    }
}
```

`run(5)` yields **10**, `run(-1)` yields **-1**. `?` chains with
`From` conversion work when the payload slots match.

**Unit-Ok** (`Result<(), E>`) is complete. Still open are chained
adapters (`ok_or`/`ok_or_else`/`map_err`/`and_then`/`filter`/`take`); the
individual forms are partially available. Further limits:
[`subset.md`](subset.md).

## 11. Larger examples: apps

The 50 apps in `examples/apps/` (JSON/INI/CSV, ledger, scheduler,
template, diff, matrix, …) run green in the rustc comparison; the apps runner
counts **50/50** including the regression `app_matrix_nested` from the
internal `apps/red/` directory (the `apps/` harness, `apps/run_apps.mjs`, is
not part of this public snapshot; the example programs themselves live under
`examples/apps/`):

```sh
node apps/run_apps.mjs --filter json
wasmrustwasm run examples/apps/app_ledger.rs --arg 5
wasmrustwasm test examples/apps/app_ledger.rs
```

The apps show the typical patterns (structs/enums, `Vec`, `BTreeMap`,
sorting, error paths, `Display`) and serve as templates for your own
T0/T1 programs.

## 12. Limits

- T0/T1 are fully supported; T2 is a std subset, T3 needs vendor,
  T4 (`build.rs`, proc macros, native deps) is rejected.
- Not full Rust; see [`subset.md`](subset.md).
- Panics produce a Wasm trap without a message.
- `v[i]` reads (scalar/String/bytes) and `v[i] = s` on `Vec<String>`
  are bounds-checked (23/23 oracle cases); historical remaining limits:
  `StoreIndex` scalar/named/byte, `LoadAt` named,
  double-index read/store, and `StrSlice` (upper/lower bound).
- The `entry()` binding form (`let mut c = m.entry(k).or_insert(0);
  *c += 1;`) remains without effect on the map; the statement form and
  `and_modify` work.
- The D4 host ABI is a prototype under `hostabi/` (internal; **141/141**
  tests, `fs_roundtrip` as an E2E case) and not yet in the compiler path;
  `std::path`/`std::time`/`std::env` remain open in the core. The
  file/handle ABI v1 (`file_*`) is finished on the host side; the core handle
  type is missing.
- `String::push_str`/`push(char)` do not grow amortized: 10k×1
  ≈ 500 MiB, 10k×4 characters ≈ 2.0 GiB guest, 100k OOM; build large texts
  in one go or with `format!`.
- `dist/` is finished; for your own compiler builds see [`building.md`](building.md).

## Further reading

- [`usage.md`](usage.md) — CLI, manifest, JS API
- [`std-api.md`](std-api.md) — supported std APIs
- [`deployment.md`](deployment.md) — static deployment
- [`browser.md`](browser.md) — browser builder in detail
