# `dist/` — das fertige Paket

`dist/` enthält den gebauten Compiler und den JS-Treiber. Es ist das
Auslieferungsartefakt; Quelltext und Tests liegen im Repository.

## Inhalt

| Datei | Zweck |
|---|---|
| `compiler.wasm` | der Compiler (Rust-Teilmenge → WebAssembly) |
| `wasmrust.js` | ESM-Treiber (`createRunner`, `loadRunner`, `compile`, `run`) |
| `wasmrust.d.ts` | TypeScript-Typen für die JS-API |
| `example.mjs` | Node-Minimalbeispiel (`run(5) = 6`) |
| `package.json` | `"type": "module"` für Node-ESM |
| `README.md` | Kurzanleitung |
| `LICENSE` | MIT-Lizenz |
| `VERSION` | Version des Pakets |
| `SHA256SUMS` | Prüfsummen aller Dateien |
| `BUILD-INFO.txt` | Version, Snapshot, Wasm-Hash/-Größe, `source_newest` |

## Erzeugen

```sh
./scripts/dist.sh
```

Voraussetzung ist ein frisches `target/wasmrustwasm/compiler.wasm`. Das Skript
bricht ab, wenn eine Datei in `crates/compiler/src` neuer als das Wasm ist:

```sh
./scripts/check_all.sh          # baut compiler_project.wasm + kopiert nach compiler.wasm
# oder gezielt:
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
./scripts/dist.sh
```

`--no-wasm` erzeugt ein Paket ohne `compiler.wasm` (nur Treiber/Doku); der
Builder funktioniert dann nicht. `--out <dir>` ändert das Zielverzeichnis.

## Node

```sh
node dist/example.mjs
# run(5) = 6
```

Eigener Code:

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './dist/wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./dist/compiler.wasm', import.meta.url))
);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5])); // 6
```

## Browser

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // lädt ./compiler.wasm
const wasm = runner.compile(quelle);        // Uint8Array
const wert = await runner.run(quelle, 'run', [5]);
```

`loadRunner` nutzt `fetch` und funktioniert in Browser/Worker. In Node ohne
`fetch(file://)` die Bytes selbst lesen und `createRunner(bytes)` verwenden
(siehe Beispiel oben).

## Prüfsummen

```sh
cd dist
shasum -a 256 -c SHA256SUMS
```

`BUILD-INFO.txt` enthält zusätzlich:

```
version=...
snapshot=...
compiler_wasm_sha256=...
compiler_wasm_bytes=...
source_newest=...
generated=...
```

Damit lässt sich ein Paket eindeutig einem Quellstand zuordnen.

## Versionierung und Updates

- `VERSION` im Repository ist die Quelle; `dist/VERSION` wird kopiert.
- `dist/BUILD-INFO.txt` dokumentiert den Snapshot.
- Nach Änderungen am Compiler: neu bauen → `dist.sh` → `public_sync.sh --check`.
- Der Frische-Guard verhindert, dass neuer Quelltext mit altem Wasm veröffentlicht
  wird.
- `--no-wasm` ist für schlanke Snapshots gedacht; das Wasm kann dann als
  Release-Asset separat verteilt werden.

## Deployment

- **Browser:** `compiler.wasm` + `wasmrust.js` same-origin bereitstellen; der
  Builder lädt beide (siehe [`browser.md`](browser.md)).
- **Node:** `dist/wasmrust.js` importieren, Bytes von `compiler.wasm` lesen.
- **Paket:** `dist/` als Ganzes kopieren; `README.md`/`SHA256SUMS` mitliefern.
- **MIME:** `.wasm` als `application/wasm` ausliefern; `.js` als
  `text/javascript`; HTTPS für OPFS/Service Worker.

## API

Die vollständige JS-API (Optionen, Limits, Fehler) steht in
[`usage.md`](usage.md). Kurz:

- `createRunner(source, options?)` → `{ compile, instantiate, run, evalNumber,
  instance, exports }`
- `loadRunner(url?, options?)` → lädt `compiler.wasm` per `fetch`
- `RunnerError` für Ladefehler/fehlende Exporte/Limits

## Warum nicht direkt `target/`?

`target/` ist Build-Ausgabe und kann jederzeit überschrieben werden. `dist/` ist
kuratiert, mit Hashes, Version und Doku; nur dieses Verzeichnis wird
veröffentlicht.

## Public-Staging (Owner)

```sh
# im Repository-Root
./scripts/public_sync.sh --check   # baut Staging + Browser-Smoke
./scripts/public_sync.sh --push    # nur Freitag/Owner, Remote nötig
```

Checkliste vor dem Push:

1. `VERSION`/`compiler.wasm` konsistent (`dist.sh`-Guard).
2. `./scripts/gate.sh --full` grün.
3. `compat/p0-report.json` grün (Browser).
4. Docs-Linkcheck 0 broken; keine PII/internen MDs.
5. `dist/SHA256SUMS` verifiziert.
6. Kein Push außerhalb des Owner-/Freitagslaufs.
