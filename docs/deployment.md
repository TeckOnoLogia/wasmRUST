# Deployment

Dieses Dokument beschreibt, wie wasmRUST-Artefakte ausgeliefert werden:
Browser-Builder, Node/JS, statische Hosts und native Pakete.

## Browser (serverlos)

Der Builder braucht nur statische Dateien:

```
dist/compiler.wasm
dist/wasmrust.js
examples/builder_web/index.html
examples/builder_web/app.mjs
examples/builder_web/build_worker.mjs
examples/builder_web/zip.mjs
examples/builder_web/opfs.mjs
examples/builder_web/telemetry.mjs   # opt-in Diagnose (lokal)
examples/builder_web/versions.mjs    # lokale Projektversionen
examples/builder_web/sw.js
```

Lokal:

```sh
./scripts/dist.sh
python3 -m http.server 8000
# http://localhost:8000/examples/builder_web/
```

Der Builder sucht `compiler.wasm`/`wasmrust.js` relativ zu `app.mjs` in
`../../dist/`, `../dist/`, `./dist/` und lokalen Fallbacks; per URL
überschreibbar:

```
/builder/?compiler=/pfad/compiler.wasm&runner=/pfad/wasmrust.js
```

## Statischer Host (nginx, GitHub Pages, Netlify …)

1. `dist/compiler.wasm` + `dist/wasmrust.js` bereitstellen.
2. Builder-Dateien bereitstellen.
3. `.wasm` als `application/wasm`, `.js`/`.mjs` als `text/javascript`
   ausliefern.
4. HTTPS aktivieren (OPFS/Service Worker brauchen einen sicheren Kontext;
   `localhost` ist ausgenommen).
5. Same-Origin für Compiler/Treiber (CSP `self`).

Das vollständige, Copy-&-Paste-fähige nginx-Beispiel (Redirect, TLS, MIME
über `location`, CSP/Sicherheits-Header, Cache, Prüf-`curl`) steht in
[`browser.md`](browser.md#nginx-mime-csp-https-cache). Kurzform:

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

- Layout `builder/` + `dist/` (siehe [`browser.md`](browser.md#github-pages));
  Branch `gh-pages` oder `/docs`, optional `.nojekyll`.
- Pages liefert HTTPS und `.wasm` als `application/wasm`; eigene
  Response-Header (CSP, `nosniff`) sind dort **nicht** möglich — es gilt die
  Meta-CSP aus `index.html`.
- Bei einem Unterpfad `builder/` und `dist/` nebeneinander legen (der Builder
  findet `/repo/dist/…` über den `../dist/`-Kandidaten) oder die
  `?compiler=`/`?runner=`-URLs explizit setzen.

## Service Worker / Offline

- `sw.js` liegt neben dem Builder; Scope = Builder-Verzeichnis.
- Er cached die Builder-Seite und same-origin-Antworten (auch `dist/…`).
- Erster Besuch online + ein Build → danach offline nutzbar.
- `?nosw=1` deaktiviert den Service Worker (Debug/Cross-Tests).
- Cache-Version bei Änderungen an Builder-Dateien erhöhen.

## Node / JS

```sh
node dist/example.mjs
```

Eigener Code:

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './dist/wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./dist/compiler.wasm', import.meta.url))
);
const wasm = runner.compile(quelle);
const inst = await runner.instantiate(wasm);
console.log(inst.exports.run(5));
```

- `dist/package.json` setzt `"type": "module"` für Node-ESM.
- `loadRunner()` nutzt `fetch` und ist für Browser/Worker gedacht; in Node
  Bytes selbst lesen.
- `SHA256SUMS` mit `shasum -a 256 -c` (macOS) bzw. `sha256sum -c` (Linux)
  prüfen.

## Native Pakete

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
```

Erzeugt hostabhängig:

- `<name>.c`
- `lib<name>.dylib`/`.so`/`.dll`
- `lib<name>.a`/`.lib`
- `<name>`-Binary
- `<name>.app` (macOS, `--app`)

Cross-Targets/statische Archive:

```sh
wasmrustwasm build-native app.zip -o out --target aarch64-unknown-linux-musl
# out/<name>_<target>.o + .a
```

Signierung/Notarisierung (Scaffold):

```sh
node scripts/native_sign.mjs --path out/<name>.app --dry-run
node scripts/native_sign.mjs --path out/<name>.app \
  --identity "Developer ID Application: …" \
  --notary-profile "wasmrust-notary"
```

Details: [`native.md`](native.md).

## Cache und Versionierung

- `VERSION` ist die Quelle; `dist/BUILD-INFO.txt` enthält Version, Snapshot,
  Wasm-Hash und `source_newest`.
- Statische Hosts sollten `compiler.wasm`/`wasmrust.js` mit
  `Cache-Control: no-cache` oder versionierten URLs ausliefern.
- Bei Updates: `compiler.wasm` + `wasmrust.js` atomar ersetzen; Service-Worker-
  Cache-Version erhöhen.
- `SHA256SUMS` mitliefern.

## Sicherheit

- Keine externen Skripte/CDNs; nur same-origin.
- Strikte CSP wie im Builder.
- Der Compiler läuft im Web-Worker; die Vorschau kann in einem Sandbox-iframe
  isoliert werden.
- Kein Host-Dateisystem/Netz im Compiler; VFS/OPFS explizit.
- Keine Secrets in `compiler.wasm`/`wasmrust.js`; beides ist öffentlich.

## Troubleshooting

| Problem | Lösung |
|---|---|
| `compiler.wasm` 404 | Pfad prüfen oder `?compiler=` setzen |
| `Unexpected token 'export'` in Node | `dist/package.json` (`type: module`) mitkopieren |
| `WebAssembly.instantiate` MIME-Fehler | `.wasm` als `application/wasm` ausliefern |
| OPFS/SW unavailable | HTTPS/localhost, sicheren Kontext prüfen |
| Cross-Origin-Fehler | Compiler/Treiber same-origin hosten |
| `zig` fehlt | Cross-Link optional; Objekte/Archive gehen ohne zig |

## Weiterlesen

- [`browser.md`](browser.md) — Builder/OPFS/Service Worker im Detail
- [`native.md`](native.md) — Cross-Targets, Packaging, Signierung
- [`dist.md`](dist.md) — Inhalt/Hashes von `dist/`
- [`usage.md`](usage.md) — CLI und JS-API
