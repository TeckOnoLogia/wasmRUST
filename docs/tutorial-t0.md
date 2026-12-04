# Tutorial — T0/T1: Projekt → Wasm → ausführen

Dieses Tutorial baut ein minimales Rust-Projekt (T0), kompiliert es mit
wasmRUST zu WebAssembly und führt es in Node und im Browser aus.

## Voraussetzungen

- **Nur nutzen:** `dist/compiler.wasm` + `dist/wasmrust.js` (kein Rust nötig).
- **Aus Quelltext bauen:** Rust/Cargo 1.100, `wasm32-unknown-unknown`, Node 20+.
- ZIP-Werkzeug (`zip`/`unzip`) für die Kommandozeile.

## 1. Minimales Projekt

```
demo/
├── Cargo.toml
└── src/lib.rs
```

`Cargo.toml`:

```toml
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
```

`src/lib.rs`:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    double(n) + 1
}
```

`run(5)` ergibt **11**.

## 2. Projekt-ZIP erzeugen

```sh
cd demo
zip -r ../demo.zip Cargo.toml src
cd ..
unzip -l demo.zip
```

Erwartet: `Cargo.toml` und `src/lib.rs` (Store oder Deflate ist beides erlaubt).

## 3. Prüfen und bauen

```sh
# Syntax/Typecheck
wasmrustwasm check demo.zip --json

# Tier/T4-Check
wasmrustwasm probe demo.zip

# Build
wasmrustwasm build demo.zip -o demo-out.zip
unzip -l demo-out.zip
```

Das Ausgabe-ZIP ist **Store-only** und enthält:

| Datei | Zweck |
|---|---|
| `demo.wasm` | kompiliertes Modul |
| `demo.js` | Minimal-Glue (`EXPORTS`, `load`) |
| `demo.d.ts` | TypeScript-Typen |
| `index.html` | kleine Demo |

## 4. In Node ausführen

```sh
mkdir -p demo-run && cd demo-run
unzip ../demo-out.zip
node --input-type=module -e "
import { readFileSync } from 'node:fs';
import { load } from './demo.js';
const ex = await load(readFileSync(new URL('./demo.wasm', import.meta.url)));
console.log('run(5) =', ex.run(5));
"
```

Erwartet: `run(5) = 11`.

`load(bytes)` nimmt die Wasm-Bytes direkt. Der parameterlose `load()`-Aufruf
nutzt `fetch` und ist für Browser/Worker gedacht; in Node funktioniert
`fetch(file://…)` nicht.

Alternativ ohne ZIP:

```js
import { readFileSync } from 'node:fs';
import { load } from './demo.js';
const ex = await load(readFileSync(new URL('./demo.wasm', import.meta.url)));
console.log(ex.run(5));
```

## 5. Im Browser ausführen

```sh
python3 -m http.server 8000
# http://localhost:8000/demo-run/
```

`index.html` lädt `demo.js`, instanziiert `demo.wasm` und ruft `run(5)` auf.
Für eigene Seiten den Loader importieren:

```html
<script type="module">
  import { load } from './demo.js';
  const ex = await load();
  console.log(ex.run(5));
</script>
```

## 6. Ohne ZIP: Browser-Builder

```sh
./scripts/dist.sh
python3 -m http.server 8000
# http://localhost:8000/examples/builder_web/
```

Im Builder:

1. `src/lib.rs` und ggf. weitere Dateien anlegen/importieren,
2. **Bauen**,
3. Vorschau `run(5)` → 11,
4. Download als `.wasm`/`loader.js`/ZIP.

## 7. Ohne Rust: `dist/` direkt nutzen

```sh
node dist/example.mjs       # run(5) = 6 (eigenes Mini-Beispiel)
```

Im eigenen JS:

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // lädt dist/compiler.wasm
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5])); // 6
```

## 8. T1: Pfad-Abhängigkeit

T1 erlaubt Workspace-Member und Pfad-Dependencies:

```
app/
├── Cargo.toml          # helper = { path = "helper" }
├── src/lib.rs
└── helper/
    ├── Cargo.toml
    └── src/lib.rs
```

```sh
wasmrustwasm probe app.zip      # tier: T1
wasmrustwasm build app.zip -o out.zip
```

Der Compiler löst die Pfad-Dep rekursiv auf und konkateniert die Quellen in
einen Namespace. Registry-Abhängigkeiten ohne `vendor/<name>` sind T3/T4 und
werden abgelehnt.

## 9. Fehler lesen

```sh
wasmrustwasm check demo.zip --json
```

Beispiel:

```json
{
  "ok": false,
  "diagnostics": [
    { "code": "T001", "phase": "typecheck", "message": "…", "line": 0, "col": 0 }
  ]
}
```

Codes: `P001` Parser, `T001` Typecheck, `G001` Codegen, `E001` Projekt/IO,
`B001` Build. Die Meldungen sind deutsch und nennen Funktion/Kontext.

## 10. Result-Payloads und `match res`

Seit v2.612 tragen Result-Lokale skalare, String- und benannte Payloads; ein
`match` auf der Lokalen und `if let Ok/Err` funktionieren:

```rust
fn parse(n: i32) -> Result<i32, String> {
    if n < 0 {
        Err(String::from("negativ"))
    } else {
        Ok(n * 2)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let res: Result<i32, String> = parse(n);
    match res {
        Ok(v) => v,
        Err(_) => -1,
    }
}
```

`run(5)` ergibt **10**, `run(-1)` ergibt **-1**. `?`-Ketten mit
`From`-Konvertierung funktionieren, wenn die Payload-Slots zusammenpassen.

**Unit-Ok** (`Result<(), E>`) ist vollständig. Noch offen sind verkettete
Adapter (`ok_or`/`ok_or_else`/`map_err`/`and_then`/`filter`/`take`); die
Einzelformen sind teilweise vorhanden. Weitere Grenzen:
[`subset.md`](subset.md).

## 11. Größere Beispiele: Apps

Die 50 Apps in `examples/apps/` (JSON/INI/CSV, Ledger, Scheduler,
Template, Diff, Matrix, …) laufen im rustc-Vergleich grün; der Apps-Runner
zählt inklusive der Regression `app_matrix_nested` aus `apps/red/`
**50/50**:

```sh
node apps/run_apps.mjs --filter json
wasmrustwasm run examples/apps/app_ledger.rs --arg 5
wasmrustwasm test examples/apps/app_ledger.rs
```

Die Apps zeigen die typischen Muster (Structs/Enums, `Vec`, `BTreeMap`,
Sortierung, Fehlerpfade, `Display`) und dienen als Vorlage für eigene
T0/T1-Programme.

## 12. Grenzen

- T0/T1 sind voll unterstützt; T2 ist eine Std-Teilmenge, T3 braucht Vendor,
  T4 (`build.rs`, Proc-Macros, native Deps) wird abgelehnt.
- Kein vollständiges Rust; siehe [`subset.md`](subset.md).
- Panics erzeugen einen Wasm-Trap ohne Meldung.
- `v[i]`-Lesen (Skalar/String/Bytes) und `v[i] = s` auf `Vec<String>`
  sind bounds-geprüft (23/23 Orakelfälle); historische Restgrenzen:
  `StoreIndex` skalar/Named/Byte, `LoadAt` Named,
  Doppelindex-Lesen/-Store und `StrSlice` (Ober-/Untergrenze).
- Die `entry()`-Bindungsform (`let mut c = m.entry(k).or_insert(0);
  *c += 1;`) bleibt ohne Map-Wirkung; Statement-Form und `and_modify`
  funktionieren.
- Die D4-Host-ABI ist ein Prototyp unter `hostabi/` (**141/141** Tests,
  `fs_roundtrip` als E2E-Case) und noch nicht im Compilerpfad;
  `std::path`/`std::time`/`std::env` bleiben im Kern offen. Die
  File-/Handle-ABI v1 (`file_*`) ist hostseitig fertig, der Kern-Handle-Typ
  fehlt.
- `String::push_str`/`push(char)` wachsen nicht amortisiert: 10k×1
  ≈ 500 MiB, 10k×4 Zeichen ≈ 2,0 GiB Guest, 100k OOM; große Texte in
  einem Zug bzw. mit `format!` bauen.
- `dist/` ist fertig; für eigene Compiler-Builds siehe [`building.md`](building.md).

## Weiterlesen

- [`usage.md`](usage.md) — CLI, Manifest, JS-API
- [`std-api.md`](std-api.md) — unterstützte Std-APIs
- [`deployment.md`](deployment.md) — statisches Deployment
- [`browser.md`](browser.md) — Browser-Builder im Detail
