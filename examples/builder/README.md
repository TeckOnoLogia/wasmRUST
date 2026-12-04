# Builder demo (browser → build server)

> **Serverless path (recommended):** `examples/builder_web/` compiles directly in the browser
> (worker + `compiler.wasm`), with no build server at all. This demo here shows the
> build-server path (`POST /build-source`).

Minimal web editor: sends Rust source to the local build server and loads the
finished ZIP (`wasm` + `js` + `d.ts` + `index.html`).

## Starting

```sh
# Terminal 1: build the compiler (once) and start the server
cargo build -p wasmrustwasm
node scripts/build_server.mjs target/wasmrustwasm/compiler.wasm 8787

# Terminal 2: serve the page
python3 -m http.server 8000
# http://localhost:8000/examples/builder/
```

Notes:

- `POST /build-source?name=<n>` takes plain Rust source (max 1 MiB) and builds a ZIP
  from it; `POST /build` still takes complete project ZIPs.
- The page uses `connect-src http://127.0.0.1:8787` (CSP); adjust for other hosts.
- By default the server binds only `127.0.0.1`.
