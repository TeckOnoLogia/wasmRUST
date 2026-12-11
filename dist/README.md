# wasmRUST 2.704 — ready-to-use compiler

> **Status: Early Preview.** Defined Rust subset, not full Rust. Native
> binaries are unsigned; see SHA256SUMS for checksums. Public snapshots:
> as many Fridays as possible (best effort, pre-release).

This directory contains the built compiler and the JS driver.
Source code, tests, and detailed documentation live in the repository.

## Contents

- compiler.wasm — the compiler (Rust subset → WebAssembly)
- wasmrust.js — ESM driver (createRunner/loadRunner/compile/run)
- wasmrust.d.ts — types for the JS API
- example.mjs — minimal Node example
- package.json — makes wasmrust.js an ES module in Node
- SHA256SUMS, BUILD-INFO.txt, VERSION, LICENSE

Wasm: compiler.wasm (26173645 bytes, SHA256 7bb7234acbd5f8a927224de2e97ba0c97fbca4c5b9853cf9d5c2027c8f8f9eca)

## Node

```sh
node example.mjs
# run(5) = 6
```

Your own code:

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./compiler.wasm', import.meta.url))
);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5]));
```

## Browser

```js
import { loadRunner } from './wasmrust.js';

const runner = await loadRunner();          // loads ./compiler.wasm
const wasm = runner.compile(source);        // Uint8Array
const value = await runner.run(source, 'run', [5]);
```

For a local test, serve the folder over HTTP (modules/Wasm do not work over
file://):

```sh
python3 -m http.server 8000
# http://localhost:8000/
```

## Checksum

```sh
shasum -a 256 -c SHA256SUMS      # macOS
sha256sum -c SHA256SUMS          # Linux
```

Full documentation: docs/README.md in the repository.
