# Web-Runner (Browser-Demo)

Zeigt, wie `compiler.wasm` im Browser Rust-Code der Teilmenge kompiliert und direkt
ausführt (`scripts/rust_runner.mjs`).

## Starten

```sh
cp target/wasmrustwasm/compiler.wasm examples/web_runner/
python3 -m http.server 8000
# http://localhost:8000/examples/web_runner/
```

Hinweise:

- Der Browser muss dynamisches WebAssembly-Instantiieren erlauben
  (CSP: `script-src 'self' 'wasm-unsafe-eval'`).
- Für Produktion: `scripts/rust_runner.worker.mjs` in einem Web-Worker nutzen,
  Speicher-/Zeitlimits setzen, Ausgaben erfassen.
- `compiler.wasm` nicht einchecken (Build-Artefakt).
