# wasmRUST 2.613 — fertiger Compiler

> **Status: Early Preview.** Definierte Rust-Teilmenge, kein vollständiges
> Rust. Native Binaries sind unsigniert; Prüfsummen siehe SHA256SUMS.
> Öffentliche Snapshots: möglichst jeden Freitag (Best Effort, Pre-Release).

Dieses Verzeichnis enthält den gebauten Compiler und den JS-Treiber.
Quelltext, Tests und die ausführliche Doku liegen im Repository.

## Inhalt

- compiler.wasm — der Compiler (Rust-Teilmenge → WebAssembly)
- wasmrust.js — ESM-Treiber (createRunner/loadRunner/compile/run)
- wasmrust.d.ts — Typen für die JS-API
- example.mjs — Node-Minimalbeispiel
- package.json — macht wasmrust.js in Node zu einem ES-Modul
- SHA256SUMS, BUILD-INFO.txt, VERSION, LICENSE

Wasm: compiler.wasm (19127633 Bytes, SHA256 4aa5c4800e8e8b61acfc5aa9f94f8fe16cac3232ca2cb78a9b095fe4897513cd)

## Node

```sh
node example.mjs
# run(5) = 6
```

Eigener Code:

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

const runner = await loadRunner();          // lädt ./compiler.wasm
const wasm = runner.compile(quelle);        // Uint8Array
const wert = await runner.run(quelle, 'run', [5]);
```

Für einen lokalen Test den Ordner über HTTP ausliefern (Module/Wasm gehen
nicht über file://):

```sh
python3 -m http.server 8000
# http://localhost:8000/
```

## Prüfsumme

```sh
shasum -a 256 -c SHA256SUMS      # macOS
sha256sum -c SHA256SUMS          # Linux
```

Die vollständige Doku: docs/README.md im Repository.
