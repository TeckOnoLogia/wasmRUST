# wasmRUST in the browser (serverless)

wasmRUST is a standalone compiler for a Rust subset that emits WebAssembly
directly. The **browser builder** compiles a project (T0/T1) entirely in the
browser — without a build server, without cargo, without external services.
The result is a `.wasm` that can be instantiated and executed in the page
immediately.

- Builder: `examples/builder_web/`
- Ready-to-use package: `dist/` (`compiler.wasm` + `wasmrust.js`)
- Technical smoke: `scripts/browser_smoke.mjs` (headless Chrome)
- Target platform: `wasm32-unknown-unknown` (browser/worker); native targets are
  a separate goal (`build-native`, C backend).

## Quick start (local)

```sh
# in the repository root: generate Wasm + JS driver
./scripts/dist.sh

# start a static server
python3 -m http.server 8000
# Browser: http://localhost:8000/examples/builder_web/
```

The builder looks for `compiler.wasm`/`wasmrust.js` relative to `app.mjs` in
`../../dist/`, `../dist/`, `./dist/`, and local/repo fallbacks
(`./compiler.wasm`, `./wasmrust.js`, `../../target/wasmrustwasm/compiler.wasm`,
`../../scripts/rust_runner.mjs`). Details and deployment layouts:
[`Static deployment`](#static-deployment). Both can be overridden via URL:

```
/examples/builder_web/?compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js
```

Alternatively, `compiler.wasm` can be loaded in the UI via a file picker.

## Environments without WebAssembly (static fallback)

The builder and runner require **WebAssembly**; they do **not** use WebGL.
In restricted viewers (sandboxed iframes, embedded previews, disabled
WebAssembly) the interactive demos may stay empty. The user-facing demo pages therefore
shows a visible banner linking to **`examples/fallback/index.html`** — a fully
static app gallery (no WebAssembly, no WebGL, no external scripts) that lists
all 50 apps and the demo entry points. The page is checked by
`node scripts/fallback_page_test.mjs` (part of `check_all`).

## Structure

```
index.html
  └─ app.mjs
       ├─ zip.mjs        project ZIP (store)
       ├─ opfs.mjs       persistence (OPFS/localStorage)
       └─ build_worker.mjs
            └─ import(dist/wasmrust.js)
                 └─ createRunner(dist/compiler.wasm)
```

The compiler runs as an import-free WebAssembly module in a web worker. The
page stays usable; compile progress, cancellation, and memory values are
transmitted via `postMessage`.

## Features

- Multi-file projects (`src/lib.rs` first; `mod x;` lines are removed during
  in-browser concatenation).
- Build/cancel, progress bar, and error panel.
- Result: compile duration, source/WASM size, compiler memory (initial → peak;
  WebAssembly memory only grows, so the value after the build is the high-water
  mark).
- Preview: `run(n)` directly in the browser.
- Download: `<name>.wasm`, generated `loader.js`, and **everything as a ZIP**
  (wasm + loader + README).
- Project import (also via drag & drop)/export as a store ZIP (method 0).
- Persistence via **OPFS** with `localStorage` fallback and storage-usage
  display ("Projekt zurücksetzen" deletes the current state; the version list
  remains separately deletable).
- **Local versions:** up to 8 snapshots in `localStorage` (name, files,
  active file, time); save/restore/delete/export/import as JSON with path
  sanitizing. No cloud, no external services (`versions.mjs`).
- **Opt-in diagnostics:** off by default; local ring buffer (max. 50
  events) with build duration/sizes/memory/phase/error length, without
  source text, URLs, project names, or error texts. Export (events or a
  sanitized error report) and deletion happen only on click; "Alles löschen"
  removes events and the opt-in flag (`telemetry.mjs`, `clearTelemetryData`).
- **Offline** via service worker `sw.js` (network-first, cache fallback);
  update notice with reload button; `?nosw=1` disables it.

## Static deployment

The builder is purely static: no server logic, no database, no external
services. It looks for `compiler.wasm`/`wasmrust.js` relative to `app.mjs`
in this order:

1. `../../dist/…` (repo layout, host root),
2. `../dist/…` (GitHub Pages project site `/repo/builder/` + `/repo/dist/`),
3. `./dist/…` (builder at the site root, e.g. `/repo/` + `/repo/dist/`),
4. local fallbacks (`./compiler.wasm`, `./wasmrust.js`, repo `target/`/`scripts/`).

This makes the recommended `builder/` + `dist/` layout work without query
parameters.

### Layout `builder/` + `dist/` (recommended)

```
website/
  builder/            index.html, app.mjs, build_worker.mjs, zip.mjs,
                      opfs.mjs, telemetry.mjs, versions.mjs, sw.js
  dist/               compiler.wasm, wasmrust.js
```

If the files are located elsewhere, set both URLs explicitly:

```
/builder/?compiler=/path/compiler.wasm&runner=/path/wasmrust.js
```

All URLs must be **same-origin** (CSP `default-src 'self'`).

### Assembling the package (copy & paste)

```sh
./scripts/dist.sh
rm -rf site
mkdir -p site/builder site/dist
cp examples/builder_web/index.html examples/builder_web/app.mjs \
   examples/builder_web/build_worker.mjs examples/builder_web/zip.mjs \
   examples/builder_web/opfs.mjs examples/builder_web/telemetry.mjs \
   examples/builder_web/versions.mjs examples/builder_web/sw.js \
   site/builder/
cp dist/compiler.wasm dist/wasmrust.js site/dist/
```

Verify locally:

```sh
python3 -m http.server 8000 --directory site
curl -sI http://localhost:8000/dist/compiler.wasm | grep -i content-type
# content-type: application/wasm
# Browser: http://localhost:8000/builder/
```

Depending on the version, Python serves `.wasm` as `application/octet-stream`.
The builder loads bytes and works with that too; however,
`instantiateStreaming` and other tools expect `application/wasm` — when in
doubt, use nginx. HTTPS is mandatory for OPFS and service workers; `localhost`
is exempt.

### nginx (MIME, CSP, HTTPS, cache)

`/etc/nginx/sites-available/wasmrust`:

```nginx
server {
    listen 80;
    server_name wasm.example.org;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl;
    server_name wasm.example.org;

    root /var/www/wasmrust/site;
    index index.html;

    ssl_certificate     /etc/letsencrypt/live/wasm.example.org/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/wasm.example.org/privkey.pem;

    # serve wasm + ES modules correctly (mime.types stays active)
    location ~* \.wasm$ {
        types { application/wasm wasm; }
        default_type application/wasm;
    }
    location ~* \.(?:js|mjs)$ {
        types { text/javascript js mjs; }
        default_type text/javascript;
    }

    # Same policy as the meta CSP in the builder. add_header is inherited/
    # overridden per location — so keep it central at server level.
    add_header Content-Security-Policy "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'; style-src 'unsafe-inline'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'self'" always;
    add_header X-Content-Type-Options nosniff always;
    add_header Referrer-Policy no-referrer always;
    add_header Permissions-Policy "camera=(), microphone=(), geolocation=()" always;
    add_header Cache-Control "no-cache" always;

    gzip on;
    gzip_min_length 1024;
    gzip_types text/html text/css text/javascript application/javascript application/json;

    location / {
        try_files $uri $uri/ =404;
    }
}
```

Enable (the `ssl_certificate` paths must exist before `nginx -t`):

```sh
# Only the first time, without a running nginx on port 80:
sudo certbot certonly --standalone -d wasm.example.org
sudo ln -sf /etc/nginx/sites-available/wasmrust /etc/nginx/sites-enabled/wasmrust
sudo nginx -t && sudo systemctl reload nginx
```

Alternative: omit the TLS block initially, enable only port 80, and let
`sudo certbot --nginx -d wasm.example.org` add the TLS lines. Then adopt the
header/MIME locations from the example.

Verify:

```sh
curl -sI https://wasm.example.org/builder/ | grep -i '^content-security-policy'
curl -sI https://wasm.example.org/dist/compiler.wasm | grep -iE '^(content-type|cache-control)'
# content-type: application/wasm
# cache-control: no-cache
```

The meta CSP in `index.html` remains active as a second layer.
`frame-ancestors`, `X-Content-Type-Options`, and `Permissions-Policy` can only
be set via HTTP headers. Replace `compiler.wasm`/`wasmrust.js` atomically after
an update and increase the cache version in `sw.js`.

### GitHub Pages

Pages provides HTTPS and `.wasm` as `application/wasm`, but allows **no custom
response headers**. The meta CSP from `index.html` applies;
`frame-ancestors`/`nosniff` are missing there by design.

1. Put the contents of `site/` (see above) into the Pages branch or `/docs`:
   `builder/`, `dist/`, optionally `.nojekyll`.
2. Set Pages to branch/folder; URL:
   `https://<user>.github.io/<repo>/builder/`.
3. Verify:

   ```sh
   curl -sI https://<user>.github.io/<repo>/dist/compiler.wasm | grep -i content-type
   # content-type: application/wasm
   ```

4. Subpath layouts work with the default paths as long as `builder/`
   and `dist/` are side by side (checked in the standard smoke as
   `builderSubpath`); otherwise set `?compiler=…&runner=…`.

Minimal Actions workflow (optional):

```yaml
name: pages
on:
  push:
    branches: [main]
permissions:
  contents: read
  pages: write
  id-token: write
jobs:
  deploy:
    runs-on: ubuntu-latest
    environment:
      name: github-pages
      url: ${{ steps.deploy.outputs.page_url }}
    steps:
      - uses: actions/checkout@v4
      - name: dist/ bereitstellen
        run: |
          # Variant A: unpack the release artifact into dist/.
          # Variant B: build it yourself (toolchain see docs/building.md):
          #   cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
          #   cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
          #   ./scripts/dist.sh
          test -f dist/compiler.wasm
      - name: site/ zusammenstellen
        run: |
          mkdir -p site/builder site/dist
          cp examples/builder_web/{index.html,app.mjs,build_worker.mjs,zip.mjs,opfs.mjs,telemetry.mjs,versions.mjs,sw.js} site/builder/
          cp dist/compiler.wasm dist/wasmrust.js site/dist/
          touch site/.nojekyll
      - uses: actions/upload-pages-artifact@v3
        with:
          path: site
      - id: deploy
        uses: actions/deploy-pages@v4
```

`dist.sh` needs a fresh `target/wasmrustwasm/compiler.wasm`; in CI, run the
selfhost/gate build first or use the release package
(toolchain and gates: [`building.md`](building.md)).

### Deployment check

The standard smoke additionally checks two layouts without
`?compiler=`/`?runner=`:

- `builderDefaults` — root layout `/builder/` + `/dist/`,
- `builderSubpath` — GitHub Pages project site `/repo/builder/` + `/repo/dist/`
  (without `/dist` at the domain root).

Both end up in `compat/browser-smoke.json`; the builder must load
`dist/compiler.wasm` and `dist/wasmrust.js` in each case.

```sh
node scripts/browser_smoke.mjs --require
# ... builder-web ok, defaults ok, subpath ok ...
```

## Service worker / offline

- The SW is registered by `examples/builder_web/sw.js`; its scope is the
  builder directory. It controls the builder page and caches **same-origin**
  responses, also outside the scope path (e.g. `/dist/compiler.wasm`).
- First visit (online): load the page, build once → compiler/driver are in the
  cache. After that, a reload works without a network.
- External/cross-origin URLs are not cached.
- Increase the cache version in `sw.js` (`VERSION`, currently `v5`) when
  builder files change; `telemetry.mjs`/`versions.mjs` are in the precache.
  Old caches are deleted on activation.
- `?nosw=1` disables registration (useful for debugging/cross tests).

## Budgets and measurements

| Metric | Value (Chrome headless) | Budget |
|---|---|---|
| `compiler.wasm` | ~18.6 MB (~2.4 MB gzip) | ≤ 16 MB gzip |
| Compile T0 example | ~0.5 s | < 5 s |
| App probe (`app_inventory.rs`) | ~0.7 s, 64 MiB peak | – |
| Stress (20,000 functions, 1.1 MB) | ~1.3–1.4 s, **~230 MiB peak** | < 30 s, < 1 GiB |
| Mobile budget | standard/big 64 MiB, stress ~230 MiB | **≤ 512 MiB** |

The peak for very large sources (compiler source) is measured outside the
browser via `scripts/arena_stage_probe.mjs`. The total guest budget is 2 GiB;
the reserve is 2048 MiB − guest peak. The smoke reports `guest.mobileOk` for the
512 MiB budget.

## Browser support

- **Chrome/Chromium**: tested (headless smoke in `check_all`).
- **Firefox**: tested via Playwright (`firefox 159`, `run(5)=11`, OPFS ok;
  cross smoke with `nosw=1`). Requirement:
  `npm i playwright && npx playwright install firefox`.
- **Safari/WebKit**: tested with Playwright **27.2**. Builder/worker and modules
  load; the autotest fails on the first build on function calls
  (Wasm stack/`FnCx::infer_call`). P0 therefore performs a documented skip
  (`--allow-known-stack-limit`); the strict run
  `node scripts/browser_smoke_cross.mjs --browser webkit --require` remains red
  until the core frame reduction takes effect.
- Requires: WebAssembly, ES modules, web workers; a secure context for OPFS/SW.

## Security

- Strict CSP: `default-src 'self'`, `script-src 'self' 'wasm-unsafe-eval'`,
  `worker-src 'self'`, `connect-src 'self'`.
- No host access except the explicitly loaded same-origin files.
- The compiler runs as import-free Wasm in the worker; the preview can run in a
  sandbox iframe with its own CSP.
- No network/filesystem APIs in the compiler; `fs` calls go through the
  VFS ABI (Node driver/OPFS), not through the host filesystem.
- Diagnostic telemetry is **opt-in**, purely local, and without PII (only
  whitelisted numbers/phase, max. 50 events; error reports filter to
  `build-error` events). "Alles löschen" removes events and the opt-in flag.
  Project versions remain local (`localStorage`, max. 8, approx. 4 MB);
  transfer only via export.
- No capability grants without explicit integration; the builder remains
  serverless and same-origin.

## Limits

- Only the documented Rust subset; details in [`subset.md`](subset.md).
- One thread; no threads/network/time in the browser.
- Panics produce a Wasm trap without a message.
- No real trait object vtables/refcounted `Rc`/`Arc` semantics (value subset).
- Large projects need corresponding compiler memory; the peak is displayed.

## Tests

```sh
node scripts/browser_smoke.mjs --require            # standard gate (Chrome)
node scripts/browser_smoke.mjs --require --offline  # incl. offline reload
node scripts/browser_smoke.mjs --require --stress   # incl. 20k-function stress
node scripts/browser_smoke_cross.mjs --browser firefox --require   # optional
node scripts/builder_storage_test.mjs                # H5/H6 without a browser
```

The standard smoke writes `compat/browser-smoke.json`; `--offline`/`--stress`
add the fields `offline`/`stress`. The builder test uses
`/dist/compiler.wasm` and `/dist/wasmrust.js`. In addition,
`builderDefaults` (root layout `/builder/` + `/dist/`) and `builderSubpath`
(GitHub Pages project site `/repo/builder/` + `/repo/dist/`) check the
documentation defaults without query parameters.

## P0 check (weekly)

`scripts/p0_check.sh` runs the builder storage tests (`builder_storage_test.mjs`,
result `compat/builder-storage.json`: versions max. 8, path filter,
telemetry off by default, PII filter, no network APIs), the standard,
offline, and stress smoke, plus Firefox (mandatory)
and WebKit (optional, with documented stack skip), and writes
`compat/p0-report.json`. The report contains the individual reports plus
`summary` (including `mobileOk`/`mobilePeakBytes` for the 512 MiB budget,
`webkitStatus`, `builderDefaultsOk`, `builderSubpathOk`, `storageOk`, `offlineOk`,
`stressOk`). Not part of `check_all`:

```sh
./scripts/p0_check.sh
```

## Further reading

- [`dist.md`](dist.md) — the ready-to-use package
- [`usage.md`](usage.md) — JS API and CLI
- [`testing.md`](testing.md) — all gates
- `examples/builder_web/README.md` — builder details
