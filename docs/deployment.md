# Deployment

This document describes how wasmRUST artifacts are delivered:
browser builder, Node/JS, static hosts, and native packages.

## Browser (serverless)

The builder only needs static files:

```
dist/compiler.wasm
dist/wasmrust.js
examples/builder_web/index.html
examples/builder_web/app.mjs
examples/builder_web/build_worker.mjs
examples/builder_web/zip.mjs
examples/builder_web/opfs.mjs
examples/builder_web/telemetry.mjs   # opt-in diagnostics (local)
examples/builder_web/versions.mjs    # local project versions
examples/builder_web/sw.js
```

Locally:

```sh
./scripts/dist.sh
python3 -m http.server 8000
# http://localhost:8000/examples/builder_web/
```

The builder looks for `compiler.wasm`/`wasmrust.js` relative to `app.mjs` in
`../../dist/`, `../dist/`, `./dist/`, and local fallbacks; can be overridden
via URL:

```
/builder/?compiler=/path/compiler.wasm&runner=/path/wasmrust.js
```

## Static host (nginx, GitHub Pages, Netlify …)

1. Provide `dist/compiler.wasm` + `dist/wasmrust.js`.
2. Provide the builder files.
3. Serve `.wasm` as `application/wasm`, `.js`/`.mjs` as `text/javascript`.
4. Enable HTTPS (OPFS/service worker need a secure context;
   `localhost` is exempt).
5. Same-origin for compiler/driver (CSP `self`).

The complete, copy-&-paste-ready nginx example (redirect, TLS, MIME
via `location`, CSP/security headers, cache, verification `curl`) is in
[`browser.md`](browser.md#nginx-mime-csp-https-cache). Short form:

```nginx
server {
    listen 443 ssl;
    root /var/www/wasmrust/site;
    location ~* \.wasm$ {
        types { application/wasm wasm; }
        default_type application/wasm;
    }
    location ~* \.(?:js|mjs)$ {
        types { text/javascript js mjs; }
        default_type text/javascript;
    }
    add_header Content-Security-Policy "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'; style-src 'unsafe-inline'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'self'" always;
    add_header Cache-Control "no-cache" always;
}
```

GitHub Pages:

- Layout `builder/` + `dist/` (see [`browser.md`](browser.md#github-pages));
  branch `gh-pages` or `/docs`, optional `.nojekyll`.
- Pages serves HTTPS and `.wasm` as `application/wasm`; custom
  response headers (CSP, `nosniff`) are **not** possible there — the
  meta CSP from `index.html` applies.
- For a subpath, place `builder/` and `dist/` side by side (the builder
  finds `/repo/dist/…` via the `../dist/` candidate) or set the
  `?compiler=`/`?runner=` URLs explicitly.

## Service worker / offline

- `sw.js` sits next to the builder; scope = builder directory.
- It caches the builder page and same-origin responses (including `dist/…`).
- First visit online + one build → usable offline afterward.
- `?nosw=1` disables the service worker (debug/cross tests).
- Increase the cache version when builder files change.

## Node / JS

```sh
node dist/example.mjs
```

Your own code:

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './dist/wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./dist/compiler.wasm', import.meta.url))
);
const wasm = runner.compile(source);
const inst = await runner.instantiate(wasm);
console.log(inst.exports.run(5));
```

- `dist/package.json` sets `"type": "module"` for Node ESM.
- `loadRunner()` uses `fetch` and is intended for browsers/workers; in Node
  read the bytes yourself.
- Verify `SHA256SUMS` with `shasum -a 256 -c` (macOS) or `sha256sum -c` (Linux).

## Native packages

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
```

Produces, depending on the host:

- `<name>.c`
- `lib<name>.dylib`/`.so`/`.dll`
- `lib<name>.a`/`.lib`
- `<name>` binary
- `<name>.app` (macOS, `--app`)

Cross targets/static archives:

```sh
wasmrustwasm build-native app.zip -o out --target aarch64-unknown-linux-musl
# out/<name>_<target>.o + .a
```

Signing/notarization (scaffold):

```sh
node scripts/native_sign.mjs --path out/<name>.app --dry-run
node scripts/native_sign.mjs --path out/<name>.app \
  --identity "Developer ID Application: …" \
  --notary-profile "wasmrust-notary"
```

Details: [`native.md`](native.md).

## Cache and versioning

- `VERSION` is the source; `dist/BUILD-INFO.txt` contains version, snapshot,
  Wasm hash, and `source_newest`.
- Static hosts should serve `compiler.wasm`/`wasmrust.js` with
  `Cache-Control: no-cache` or versioned URLs.
- On updates: replace `compiler.wasm` + `wasmrust.js` atomically; increase the service-worker
  cache version.
- Ship `SHA256SUMS`.

## Security

- No external scripts/CDNs; same-origin only.
- Strict CSP as in the builder.
- The compiler runs in a web worker; the preview can be isolated in a sandbox iframe.
- No host file system/network in the compiler; VFS/OPFS explicit.
- No secrets in `compiler.wasm`/`wasmrust.js`; both are public.

## Troubleshooting

| Problem | Solution |
|---|---|
| `compiler.wasm` 404 | Check the path or set `?compiler=` |
| `Unexpected token 'export'` in Node | Also copy `dist/package.json` (`type: module`) |
| `WebAssembly.instantiate` MIME error | Serve `.wasm` as `application/wasm` |
| OPFS/SW unavailable | HTTPS/localhost, check secure context |
| Cross-origin error | Host compiler/driver same-origin |
| `zig` missing | Cross-link optional; objects/archives work without zig |

## Further reading

- [`browser.md`](browser.md) — builder/OPFS/service worker in detail
- [`native.md`](native.md) — cross targets, packaging, signing
- [`dist.md`](dist.md) — contents/hashes of `dist/`
- [`usage.md`](usage.md) — CLI and JS API
