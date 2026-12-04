# wasmRUST im Browser (serverlos)

wasmRUST ist ein eigenständiger Compiler für eine Rust-Teilmenge, der direkt
WebAssembly emittiert. Der **Browser-Builder** kompiliert ein Projekt (T0/T1)
komplett im Browser — ohne Build-Server, ohne cargo, ohne externe Dienste.
Das Ergebnis ist ein `.wasm`, das sofort in der Seite instanziiert und ausgeführt
werden kann.

- Builder: `examples/builder_web/`
- Fertiges Paket: `dist/` (`compiler.wasm` + `wasmrust.js`)
- Technischer Smoke: `scripts/browser_smoke.mjs` (Headless-Chrome)
- Zielplattform: `wasm32-unknown-unknown` (Browser/Worker); native Targets sind
  ein separates Ziel (`build-native`, C-Backend).

## Schnellstart (lokal)

```sh
# im Repository-Root: Wasm + JS-Treiber erzeugen
./scripts/dist.sh

# statischen Server starten
python3 -m http.server 8000
# Browser: http://localhost:8000/examples/builder_web/
```

Der Builder sucht `compiler.wasm`/`wasmrust.js` relativ zu `app.mjs` in
`../../dist/`, `../dist/`, `./dist/` und lokalen/Repo-Fallbacks
(`./compiler.wasm`, `./wasmrust.js`, `../../target/wasmrustwasm/compiler.wasm`,
`../../scripts/rust_runner.mjs`). Details und Deployment-Layouts:
[`Statisches Deployment`](#statisches-deployment). Beides ist per URL
überschreibbar:

```
/examples/builder_web/?compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js
```

Alternativ lässt sich `compiler.wasm` im UI per Datei-Auswahl laden.

## Aufbau

```
index.html
  └─ app.mjs
       ├─ zip.mjs        Projekt-ZIP (Store)
       ├─ opfs.mjs       Persistenz (OPFS/localStorage)
       └─ build_worker.mjs
            └─ import(dist/wasmrust.js)
                 └─ createRunner(dist/compiler.wasm)
```

Der Compiler läuft als importfreies WebAssembly-Modul in einem Web-Worker. Die
Seite bleibt bedienbar; Compile-Fortschritt, Abbruch und Speicherwerte werden
über `postMessage` übertragen.

## Funktionen

- Mehrdatei-Projekte (`src/lib.rs` zuerst; `mod x;`-Zeilen werden beim
  In-Browser-Konkatenieren entfernt).
- Bauen/Abbrechen, Fortschrittsbalken und Fehlerpanel.
- Ergebnis: Compile-Dauer, Quell-/WASM-Größe, Compiler-Memory (initial → Peak;
  WebAssembly-Memory wächst nur, der Wert nach dem Build ist der High-Water-Mark).
- Vorschau: `run(n)` direkt im Browser.
- Download: `<name>.wasm`, generiertes `loader.js` und **alles als ZIP**
  (wasm + loader + README).
- Projekt-Import (auch per Drag-&-Drop)/-Export als Store-ZIP (Methode 0).
- Persistenz über **OPFS** mit `localStorage`-Fallback und Speicherverbrauchs-
  Anzeige („Projekt zurücksetzen“ löscht den aktuellen Stand; die Versionsliste
  bleibt separat löschbar).
- **Lokale Versionen:** bis zu 8 Snapshots in `localStorage` (Name, Dateien,
  aktive Datei, Zeit); Speichern/Wiederherstellen/Löschen/Export als JSON.
  Keine Cloud, keine externen Dienste (`versions.mjs`).
- **Opt-in-Diagnose:** standardmäßig aus; lokaler Ringpuffer (max. 50
  Ereignisse) mit Build-Dauer/-Größen/Speicher/Phase/Fehlerlänge, ohne
  Quelltext, URLs, Projektnamen oder Fehlertexte. Export/Löschen nur auf Klick
  (`telemetry.mjs`).
- **Offline** über Service Worker `sw.js` (network-first, Cache-Fallback);
  Update-Hinweis mit Reload-Button; `?nosw=1` deaktiviert ihn.

## Statisches Deployment

Der Builder ist rein statisch: keine Server-Logik, keine Datenbank, keine
externen Dienste. Er sucht `compiler.wasm`/`wasmrust.js` relativ zu `app.mjs`
in dieser Reihenfolge:

1. `../../dist/…` (Repo-Layout, Host-Root),
2. `../dist/…` (GitHub-Pages-Projekt-Site `/repo/builder/` + `/repo/dist/`),
3. `./dist/…` (Builder am Site-Root, z. B. `/repo/` + `/repo/dist/`),
4. lokale Fallbacks (`./compiler.wasm`, `./wasmrust.js`, Repo-`target/`/`scripts/`).

Damit funktioniert das empfohlene Layout `builder/` + `dist/` ohne
Query-Parameter.

### Layout `builder/` + `dist/` (empfohlen)

```
website/
  builder/            index.html, app.mjs, build_worker.mjs, zip.mjs,
                      opfs.mjs, telemetry.mjs, versions.mjs, sw.js
  dist/               compiler.wasm, wasmrust.js
```

Liegen die Dateien woanders, beide URLs explizit setzen:

```
/builder/?compiler=/pfad/compiler.wasm&runner=/pfad/wasmrust.js
```

Alle URLs müssen **same-origin** sein (CSP `default-src 'self'`).

### Paket zusammenstellen (Copy & Paste)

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

Lokal prüfen:

```sh
python3 -m http.server 8000 --directory site
curl -sI http://localhost:8000/dist/compiler.wasm | grep -i content-type
# content-type: application/wasm
# Browser: http://localhost:8000/builder/
```

Python liefert `.wasm` je nach Version als `application/octet-stream`. Der
Builder lädt Bytes und funktioniert auch damit; `instantiateStreaming` und
andere Werkzeuge erwarten aber `application/wasm` — im Zweifel nginx nehmen.
HTTPS ist für OPFS und Service Worker Pflicht; `localhost` ist ausgenommen.

### nginx (MIME, CSP, HTTPS, Cache)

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

    # wasm + ES-Module korrekt ausliefern (mime.types bleibt aktiv)
    location ~* \.wasm$ {
        types { application/wasm wasm; }
        default_type application/wasm;
    }
    location ~* \.(?:js|mjs)$ {
        types { text/javascript js mjs; }
        default_type text/javascript;
    }

    # Gleiche Policy wie die Meta-CSP im Builder. add_header wird pro
    # Location vererbt/überschrieben — deshalb zentral auf Server-Ebene.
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

Aktivieren (die `ssl_certificate`-Pfade müssen vor `nginx -t` existieren):

```sh
# Nur beim ersten Mal, ohne laufendes nginx auf Port 80:
sudo certbot certonly --standalone -d wasm.example.org
sudo ln -sf /etc/nginx/sites-available/wasmrust /etc/nginx/sites-enabled/wasmrust
sudo nginx -t && sudo systemctl reload nginx
```

Alternative: den TLS-Block zunächst weglassen, nur Port 80 aktivieren und
`sudo certbot --nginx -d wasm.example.org` die TLS-Zeilen ergänzen lassen.
Danach die Header-/MIME-Locations aus dem Beispiel übernehmen.

Prüfen:

```sh
curl -sI https://wasm.example.org/builder/ | grep -i '^content-security-policy'
curl -sI https://wasm.example.org/dist/compiler.wasm | grep -iE '^(content-type|cache-control)'
# content-type: application/wasm
# cache-control: no-cache
```

Die Meta-CSP in `index.html` bleibt als zweite Schicht aktiv.
`frame-ancestors`, `X-Content-Type-Options` und `Permissions-Policy` lassen sich
nur per HTTP-Header setzen. `compiler.wasm`/`wasmrust.js` nach einem Update
atomar ersetzen und die Cache-Version in `sw.js` erhöhen.

### GitHub Pages

Pages liefert HTTPS und `.wasm` als `application/wasm`, erlaubt aber **keine
eigenen Response-Header**. Es gilt die Meta-CSP aus `index.html`;
`frame-ancestors`/`nosniff` fehlen dort systembedingt.

1. Inhalt von `site/` (siehe oben) in den Pages-Branch bzw. `/docs` legen:
   `builder/`, `dist/`, optional `.nojekyll`.
2. Pages auf Branch/Ordner stellen; URL:
   `https://<user>.github.io/<repo>/builder/`.
3. Prüfen:

   ```sh
   curl -sI https://<user>.github.io/<repo>/dist/compiler.wasm | grep -i content-type
   # content-type: application/wasm
   ```

4. Unterpfad-Layouts funktionieren mit den Default-Pfaden, solange `builder/`
   und `dist/` nebeneinander liegen (im Standard-Smoke als `builderSubpath`
   geprüft); sonst `?compiler=…&runner=…` setzen.

Minimaler Actions-Workflow (optional):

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
          # Variante A: Release-Artefakt nach dist/ entpacken.
          # Variante B: selbst bauen (Toolchain siehe docs/building.md):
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

`dist.sh` braucht ein frisches `target/wasmrustwasm/compiler.wasm`; im CI
vorher den Selfhost-/Gate-Build laufen lassen oder das Release-Paket nutzen
(Toolchain und Gates: [`building.md`](building.md)).

### Deployment-Check

Der Standard-Smoke prüft zusätzlich zwei Layouts ohne
`?compiler=`/`?runner=`:

- `builderDefaults` — Root-Layout `/builder/` + `/dist/`,
- `builderSubpath` — GitHub-Pages-Projekt-Site `/repo/builder/` + `/repo/dist/`
  (ohne `/dist` am Domain-Root).

Beide landen in `compat/browser-smoke.json`; der Builder muss jeweils
`dist/compiler.wasm` und `dist/wasmrust.js` laden.

```sh
node scripts/browser_smoke.mjs --require
# ... builder-web ok, defaults ok, subpath ok ...
```

## Service Worker / Offline

- Der SW wird von `examples/builder_web/sw.js` registriert; sein Scope ist das
  Builder-Verzeichnis. Er kontrolliert die Builder-Seite und cached **same-origin**
  Antworten, auch außerhalb des Scope-Pfads (z. B. `/dist/compiler.wasm`).
- Erster Besuch (online): Seite laden, einmal bauen → Compiler/Treiber liegen im
  Cache. Danach funktioniert ein Reload ohne Netz weiter.
- Externe/Cross-Origin-URLs werden nicht gecacht.
- Cache-Version in `sw.js` (`VERSION`, aktuell `v5`) bei Änderungen an den
  Builder-Dateien erhöhen; `telemetry.mjs`/`versions.mjs` sind im Precache.
  Alte Caches werden beim Aktivieren gelöscht.
- `?nosw=1` deaktiviert die Registrierung (nützlich für Debug/Cross-Tests).

## Budgets und Messwerte

| Größe | Wert (Chrome Headless) | Budget |
|---|---|---|
| `compiler.wasm` | ~18,6 MB (~2,4 MB gzip) | ≤ 16 MB gzip |
| Compile T0-Beispiel | ~0,5 s | < 5 s |
| App-Probe (`app_inventory.rs`) | ~0,7 s, 64 MiB Peak | – |
| Stress (20.000 Funktionen, 1,1 MB) | ~1,3–1,4 s, **~230 MiB Peak** | < 30 s, < 1 GiB |
| Mobile-Budget | Standard/Big 64 MiB, Stress ~230 MiB | **≤ 512 MiB** |

Der Peak für sehr große Quellen (Compiler-Quelltext) wird außerhalb des Browsers
über `scripts/arena_stage_probe.mjs` gemessen. Das Guest-Gesamtbudget ist 2 GiB;
die Reserve ist 2048 MiB − Guest-Peak. Der Smoke meldet `guest.mobileOk` für das
512-MiB-Budget.

## Browser-Unterstützung

- **Chrome/Chromium**: getestet (Headless-Smoke in `check_all`).
- **Firefox**: getestet über Playwright (`firefox 159`, `run(5)=11`, OPFS ok;
  Cross-Smoke mit `nosw=1`). Voraussetzung:
  `npm i playwright && npx playwright install firefox`.
- **Safari/WebKit**: mit Playwright **27.2** getestet. Builder/Worker und Module
  laden; der Autotest scheitert am ersten Build bei Funktionsaufrufen
  (Wasm-Stack/`FnCx::infer_call`). P0 führt daher einen dokumentierten Skip
  (`--allow-known-stack-limit`); der strikte Lauf
  `node scripts/browser_smoke_cross.mjs --browser webkit --require` bleibt rot,
  bis die Kern-Frame-Reduktion greift.
- Benötigt: WebAssembly, ES-Module, Web-Worker; für OPFS/SW einen sicheren Kontext.

## Sicherheit

- Strikte CSP: `default-src 'self'`, `script-src 'self' 'wasm-unsafe-eval'`,
  `worker-src 'self'`, `connect-src 'self'`.
- Kein Host-Zugriff außer den explizit geladenen same-origin-Dateien.
- Der Compiler läuft als importfreies Wasm im Worker; die Vorschau kann in einem
  Sandbox-iframe mit eigener CSP laufen.
- Keine Netzwerk-/Dateisystem-APIs im Compiler; `fs`-Aufrufe laufen über die
  VFS-ABI (Node-Treiber/OPFS), nicht über das Host-Dateisystem.
- Diagnose-Telemetrie ist **opt-in**, rein lokal und ohne PII (nur Whitelist-
  Zahlen/Phase, max. 50 Ereignisse). Projektversionen bleiben lokal
  (`localStorage`, max. 8, ca. 4 MB); Transfer nur per Export.
- Keine Capability-Grants ohne explizite Einbindung; der Builder bleibt
  serverlos und same-origin.

## Grenzen

- Nur die dokumentierte Rust-Teilmenge; Details in [`subset.md`](subset.md).
- Ein Thread; keine Threads/Netz/Zeit im Browser.
- Panics erzeugen einen Wasm-Trap ohne Meldung.
- Keine echten Trait-Objekt-vtables/Refcount-`Rc`/`Arc`-Semantik (Wert-Subset).
- Große Projekte brauchen entsprechend Compiler-Memory; der Peak wird angezeigt.

## Tests

```sh
node scripts/browser_smoke.mjs --require            # Standard-Gate (Chrome)
node scripts/browser_smoke.mjs --require --offline  # inkl. Offline-Reload
node scripts/browser_smoke.mjs --require --stress   # inkl. 20k-Funktionen-Stress
node scripts/browser_smoke_cross.mjs --browser firefox --require   # optional
node scripts/builder_storage_test.mjs                # H5/H6 ohne Browser
```

Der Standard-Smoke schreibt `compat/browser-smoke.json`; `--offline`/`--stress`
ergänzen die Felder `offline`/`stress`. Der Builder-Test nutzt
`/dist/compiler.wasm` und `/dist/wasmrust.js`. Zusätzlich prüfen
`builderDefaults` (Root-Layout `/builder/` + `/dist/`) und `builderSubpath`
(GitHub-Pages-Projekt-Site `/repo/builder/` + `/repo/dist/`) die
Dokumentations-Defaults ohne Query-Parameter.

## P0-Check (wöchentlich)

`scripts/p0_check.sh` führt die Builder-Speicher-Tests (`builder_storage_test.mjs`,
Ergebnis `compat/builder-storage.json`: Versionen max. 8, Pfad-Filter,
Telemetrie standardmäßig aus, PII-Filter, keine Netzwerk-APIs), Standard-,
Offline- und Stress-Smoke aus, dazu Firefox (Pflicht)
und WebKit (optional, mit dokumentiertem Stack-Skip), und schreibt
`compat/p0-report.json`. Der Report enthält die Einzelreports plus `summary`
(u. a. `mobileOk`/`mobilePeakBytes` für das 512-MiB-Budget, `webkitStatus`,
`builderDefaultsOk`, `builderSubpathOk`, `storageOk`, `offlineOk`,
`stressOk`). Nicht Teil von `check_all`:

```sh
./scripts/p0_check.sh
```

## Weiterlesen

- [`dist.md`](dist.md) — das fertige Paket
- [`usage.md`](usage.md) — JS-API und CLI
- [`testing.md`](testing.md) — alle Gates
- `examples/builder_web/README.md` — Builder-Details
