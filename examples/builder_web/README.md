# wasmRUST Browser-Builder (serverlos)

Statischer Builder: lädt `dist/compiler.wasm` im Browser, kompiliert ein
Rust-Projekt (T0/T1-Teilmenge) **ohne Build-Server** und führt das Ergebnis
direkt aus. Kein Node, kein cargo, keine externen Ressourcen (CSP `self`).

## Vorbereiten

```sh
# im Repository-Root: fertiges Paket erzeugen (Wasm + JS-Treiber)
./scripts/dist.sh

# statischen Server starten
python3 -m http.server 8000
# Browser: http://localhost:8000/examples/builder_web/
```

Der Builder sucht `../../dist/…`, `../dist/…`, `./dist/…` und lokale/Repos-
Fallbacks (`./compiler.wasm`, `./wasmrust.js`, `../../target/wasmrustwasm/compiler.wasm`,
`../../scripts/rust_runner.mjs`). Beides lässt sich per URL überschreiben:

```
/examples/builder_web/?compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js
```

Alternativ kann `compiler.wasm` über „Datei wählen“ geladen werden.

## Statisch deployen

Der Builder braucht nur statische Dateien. Er sucht `compiler.wasm` und
`wasmrust.js` relativ zu `app.mjs` in `../../dist/`, `../dist/`, `./dist/`
und lokalen Fallbacks. Empfohlenes Layout:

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

- Alle URLs **same-origin** (CSP `default-src 'self'`); keine CDNs.
- `.wasm` als `application/wasm` ausliefern (MIME), `.mjs` als
  `text/javascript`.
- HTTPS für OPFS/Service Worker (`localhost` ist ausgenommen).
- Liegen `builder/` und `dist/` nicht nebeneinander:
  `?compiler=<URL>&runner=<URL>` setzen.

Vollständige Copy-&-Paste-Beispiele (nginx mit CSP/Cache/HTTPS, GitHub Pages,
Actions-Workflow, Prüf-`curl`) stehen in
[`docs/browser.md`](../../docs/browser.md#statisches-deployment).
Der Standard-Smoke prüft dieses Layout ohne Query-Parameter
(`builderDefaults` in `compat/browser-smoke.json`) sowie die
GitHub-Pages-Projekt-Site `/repo/builder/` + `/repo/dist/`
(`builderSubpath`).

## Funktionen

- Mehrdatei-Projekt (`src/lib.rs` wird zuerst konkateniert, `mod x;`-Zeilen entfallen).
- Bauen/Abbrechen mit Fortschrittsbalken und Fehlerpanel.
- Ergebnis: Compile-Dauer, Quell-/WASM-Größe, Compiler-Memory (initial → Peak;
  WebAssembly-Memory wächst nur, der Wert nach dem Build ist der High-Water-Mark).
- Vorschau: `run(n)` direkt im Browser ausführen.
- Download: `<name>.wasm`, generiertes `loader.js` und **alles als ZIP**
  (wasm + loader + README.txt).
- Projekt-Import (auch Drag-&-Drop)/-Export als Store-ZIP (Methode 0).
- Persistenz: **OPFS** (Origin Private File System) mit `localStorage`-Fallback;
  OPFS braucht einen sicheren Kontext (https oder localhost). Anzeige „Speicher: …“
  inkl. Verbrauch; **„Projekt zurücksetzen“** löscht den aktuellen Projektstand
  (OPFS + localStorage), die Versionsliste bleibt separat löschbar.
- **Lokale Versionen:** bis zu 8 Snapshots in `localStorage` (Name, Dateien,
  aktive Datei, Zeit); Speichern/Wiederherstellen/Löschen/Export als JSON.
  Keine Cloud, keine externen Dienste.
- **Opt-in-Diagnose:** standardmäßig aus; lokaler Ringpuffer (max. 50
  Ereignisse) mit Build-Dauer/-Größen/Speicher/Phase/Fehlerlänge, ohne
  Quelltext, URLs, Projektnamen oder Fehlertexte. Export/Löschen nur auf Klick.
- **Offline:** `sw.js` cached die Seite/Module und (nach dem ersten Build)
  `compiler.wasm`/`wasmrust.js`; network-first mit Cache-Fallback. Bei einer
  neuen SW-Version erscheint ein Update-Hinweis mit „Neu laden“. `?nosw=1`
  deaktiviert den Service Worker.

## Offline-Verhalten

- Erster Besuch (online): Seite laden, einmal bauen → Compiler/Treiber liegen im Cache.
- Danach: Seite neu laden **ohne Netz** funktioniert weiter (Build aus dem Cache).
- Voraussetzung: gleiche Origin; externe/Cross-Origin-URLs werden nicht gecacht.
- Cache-Version in `sw.js` (`VERSION`) bei Änderungen an den Builder-Dateien erhöhen.

## Grenzen

- Nur die dokumentierte Rust-Teilmenge (T0/T1); Details in `docs/subset.md`.
- Ein Thread; große Projekte brauchen entsprechend Compiler-Memory (Peak wird angezeigt).
  Messwerte (Chrome, Headless): App-Probe 2,3 KB → 64 MiB (Anfangs-Heap);
  Stress 20.000 Funktionen / 1,1 MB → ~230 MiB Peak, ~1,3 s Compile.
  **Mobile-Budget:** ≤ 512 MiB Peak; Standard/Big 64 MiB, Stress ~230 MiB
  (`guest.mobileOk` im Smoke). Der Compiler-Quelltext-Peak (~776–805 MiB) ist
  kein Mobile-Szenario.
- Versionen liegen lokal in `localStorage` (max. 8, ca. 4 MB Gesamtgrenze);
  Export ist der Transferweg. Keine Cloud.
- Diagnose-Telemetrie ist opt-in und lokal; keine PII, keine Netzwerkaufrufe.
- Getestet mit Chrome (Headless-Smoke in `scripts/browser_smoke.mjs`, in `check_all`),
  Firefox (Playwright) und WebKit (Playwright 27.2). WebKit startet den Builder,
  trappt aber mit dem aktuellen Compiler bei Funktionsaufrufen (Wasm-Stack/
  `FnCx::infer_call`); P0 führt dafür einen dokumentierten Skip
  (`--allow-known-stack-limit`). Strikter Test: `--browser webkit --require`.
  Details in `docs/browser.md`.

## Autotest (für CI)

```
/builder_web/?autotest=1&compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js
```

Setzt nach Build + `run(5)` `window.__BUILDER__ = { status: "done", run5, compileMs,
initialBytes, peakBytes, wasmBytes, exports, compiler, runner, extras }` (oder
`status: "error"`); `compiler`/`runner` nennen die tatsächlich geladenen URLs.
`extras` enthält u. a. `zipOk`, `zipAllOk`, `loaderOk`, `persistOk`, `resetOk`,
`errorOk`, `errorTextOk`, `recoverOk`, `telemetryOk`, `versionsOk`, `swOk`.

## P0-Check

`scripts/p0_check.sh` testet zuerst die Speicher-Module ohne Browser
(`scripts/builder_storage_test.mjs`: Versionen, PII-Filter, keine Netzwerk-APIs),
dann Standard, Offline und Stress, dazu Firefox (Pflicht) und WebKit (optional,
mit Skip-Report), und schreibt `compat/p0-report.json`. Der Report enthält eine
`summary` mit `mobileOk` (512-MiB-Budget), `webkitStatus`, `builderDefaultsOk`,
`builderSubpathOk` und `storageOk`. Ausführliche Doku: `docs/browser.md`.
