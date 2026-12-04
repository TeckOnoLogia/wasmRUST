# Web runner (browser demo)

Shows how `compiler.wasm` compiles subset Rust code in the browser and runs it
directly (`scripts/rust_runner.mjs`).

## Starting

```sh
cp target/wasmrustwasm/compiler.wasm examples/web_runner/
python3 -m http.server 8000
# http://localhost:8000/examples/web_runner/
```

Notes:

- The browser must allow dynamic WebAssembly instantiation
  (CSP: `script-src 'self' 'wasm-unsafe-eval'`).
- For production: use `scripts/rust_runner.worker.mjs` in a web worker,
  set memory/time limits, capture output.
- Do not check in `compiler.wasm` (build artifact).
