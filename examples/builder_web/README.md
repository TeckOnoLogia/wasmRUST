# wasmRUST browser builder (serverless)

Static builder: loads `dist/compiler.wasm` in the browser, compiles a
Rust project (T0/T1 subset) **without a build server**, and runs the result
directly. No Node, no cargo, no external resources (CSP `self`).

## Preparing

```sh
# in the repository root: create the ready-to-use package (Wasm + JS driver)
./scripts/dist.sh

# start the static server
python3 -m http.server 8000
# Browser: http://localhost:8000/examples/builder_web/
```

The builder looks for `../../dist/…`, `../dist/…`, `./dist/…` and local/repo
fallbacks (`./compiler.wasm`, `./wasmrust.js`, `../../target/wasmrustwasm/compiler.wasm`,
`../../scripts/rust_runner.mjs`). Both can be overridden via URL:

```
/examples/builder_web/?compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js
```

Alternatively, `compiler.wasm` can be loaded via “Datei wählen”.

## Deploying statically

The builder only needs static files. It looks for `compiler.wasm` and
`wasmrust.js` relative to `app.mjs` in `../../dist/`, `../dist/`, `./dist/`,
and local fallbacks. Recommended layout:

```
website/
  builder/            index.html, app.mjs, build_worker.mjs, zip.mjs,
                      opfs.mjs, telemetry.mjs, versions.mjs, sw.js
  dist/               compiler.wasm, wasmrust.js
```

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

python3 -m http.server 8000 --directory site
# http://localhost:8000/builder/
```

- All URLs **same-origin** (CSP `default-src 'self'`); no CDNs.
- Serve `.wasm` as `application/wasm` (MIME), `.mjs` as
  `text/javascript`.
- HTTPS for OPFS/service worker (`localhost` is exempt).
- If `builder/` and `dist/` are not side by side:
  set `?compiler=<URL>&runner=<URL>`.

Complete copy-and-paste examples (nginx with CSP/cache/HTTPS, GitHub Pages,
Actions workflow, verification `curl`) are in
[`docs/browser.md`](../../docs/browser.md#static-deployment).
The default smoke test checks this layout without query parameters
(`builderDefaults` in `compat/browser-smoke.json`) as well as the
GitHub Pages project site `/repo/builder/` + `/repo/dist/`
(`builderSubpath`).

## Features

- Multi-file project (`src/lib.rs` is concatenated first, `mod x;` lines are dropped).
- Build/cancel with progress bar and error panel.
- Result: compile duration, source/WASM size, compiler memory (initial → peak;
  WebAssembly memory only grows, so the value after the build is the high-water mark).
- Preview: run `run(n)` directly in the browser.
- Download: `<name>.wasm`, generated `loader.js`, and **everything as a ZIP**
  (wasm + loader + README.txt).
- Project import (including drag & drop)/export as a store ZIP (method 0).
- Persistence: **OPFS** (Origin Private File System) with a `localStorage` fallback;
  OPFS needs a secure context (https or localhost). Display “Speicher: …”
  including usage; **“Projekt zurücksetzen”** clears the current project state
  (OPFS + localStorage); the version list can be deleted separately.
- **Local versions:** up to 8 snapshots in `localStorage` (name, files,
  active file, time); save/restore/delete/export/import as JSON with path
  sanitizing. No cloud, no external services.
- **Opt-in diagnostics:** off by default; local ring buffer (max. 50
  events) with build duration/sizes/memory/phase/error length, without
  source, URLs, project names, or error texts. Export/delete only on click.
- **Offline:** `sw.js` caches the page/modules and (after the first build)
  `compiler.wasm`/`wasmrust.js`; network-first with cache fallback. When a
  new SW version appears, an update notice with “Neu laden” appears. `?nosw=1`
  disables the service worker.

## Offline behavior

- First visit (online): load the page, build once → compiler/driver are in the cache.
- After that: reloading the page **without network** keeps working (build from the cache).
- Requirement: same origin; external/cross-origin URLs are not cached.
- Increase the cache version in `sw.js` (`VERSION`) when the builder files change.

## Limits

- Only the documented Rust subset (T0/T1); details in `docs/subset.md`.
- One thread; large projects need corresponding compiler memory (peak is displayed).
  Measurements (Chrome, headless): app probe 2.3 KB → 64 MiB (initial heap);
  stress 20,000 functions / 1.1 MB → ~230 MiB peak, ~1.3 s compile.
  **Mobile budget:** ≤ 512 MiB peak; standard/big 64 MiB, stress ~230 MiB
  (`guest.mobileOk` in the smoke). The compiler source peak (~776–805 MiB) is
  not a mobile scenario.
- Versions are stored locally in `localStorage` (max 8, ~4 MB total limit);
  export is the transfer path. No cloud.
- Diagnostic telemetry is opt-in and local; no PII, no network calls. Error reports are exported on click and contain only sanitized fields; "Alles löschen" removes events and the opt-in flag (`clearTelemetryData`).
- Tested with Chrome (headless smoke in `scripts/browser_smoke.mjs`, in `check_all`),
  Firefox (Playwright), and WebKit (Playwright 27.2). WebKit starts the builder,
  but traps with the current compiler on function calls (Wasm stack/
  `FnCx::infer_call`); for this, P0 runs a documented skip
  (`--allow-known-stack-limit`). Strict test: `--browser webkit --require`.
  Details in `docs/browser.md`.

## Autotest (for CI)

```
/builder_web/?autotest=1&compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js
```

After the build + `run(5)`, sets `window.__BUILDER__ = { status: "done", run5, compileMs,
initialBytes, peakBytes, wasmBytes, exports, compiler, runner, extras }` (or
`status: "error"`); `compiler`/`runner` report the URLs actually loaded.
`extras` contains, among others, `zipOk`, `zipAllOk`, `loaderOk`, `persistOk`, `resetOk`,
`errorOk`, `errorTextOk`, `recoverOk`, `telemetryOk`, `versionsOk`, `swOk`.

## P0 check

`scripts/p0_check.sh` first tests the storage modules without a browser
(`scripts/builder_storage_test.mjs`: versions, PII filter, no network APIs),
then standard, offline, and stress, plus Firefox (required) and WebKit (optional,
with skip report), and writes `compat/p0-report.json`. The report contains a
`summary` with `mobileOk` (512 MiB budget), `webkitStatus`, `builderDefaultsOk`,
`builderSubpathOk`, and `storageOk`. Detailed documentation: `docs/browser.md`.
