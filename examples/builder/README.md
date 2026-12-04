# Builder-Demo (Browser → Build-Server)

> **Serverloser Weg (empfohlen):** `examples/builder_web/` kompiliert direkt im Browser
> (Worker + `compiler.wasm`), ganz ohne Build-Server. Dieses Demo hier zeigt den
> Build-Server-Pfad (`POST /build-source`).

Minimaler Web-Editor: schickt Rust-Quelltext an den lokalen Build-Server und lädt das
fertige ZIP (`wasm` + `js` + `d.ts` + `index.html`).

## Starten

```sh
# Terminal 1: Compiler bauen (einmalig) und Server starten
cargo build -p wasmrustwasm
node scripts/build_server.mjs target/wasmrustwasm/compiler.wasm 8787

# Terminal 2: Seite ausliefern
python3 -m http.server 8000
# http://localhost:8000/examples/builder/
```

Hinweise:

- `POST /build-source?name=<n>` nimmt reinen Rust-Quelltext (max 1 MiB) und baut daraus
  ein ZIP; `POST /build` nimmt weiterhin komplette Projekt-ZIPs.
- Die Seite nutzt `connect-src http://127.0.0.1:8787` (CSP); für andere Hosts anpassen.
- Der Server bindet standardmäßig nur `127.0.0.1`.
