# Benutzung

## CLI

```
wasmrustwasm — rust projekt (zip) -> wasm + js glue (zip)

wasmrustwasm build <in.zip> [-o out.zip] [--json]
               [--glue minimal|bindgen]
               [--target <triple>] [--dev] [--features a,b]
               [--name <crate>] [--allow-unsupported]
wasmrustwasm run <zip|ordner|datei.rs> [--main <export>] [--arg <wert>]...
               [--json] [--timeout-ms <n>] [--features a,b] [--dev]
               [--name <crate>] [--allow-unsupported]
wasmrustwasm test [ordner|zip|datei.rs] [--test <datei>] [--filter <substr>]
               [--json] [--timeout-ms <n>]
wasmrustwasm doctor [--json] [--require]
wasmrustwasm init <ordner> [--force] [--with-tests] [--json]
wasmrustwasm probe <in.zip|Cargo.toml>
wasmrustwasm check <in.zip|datei.rs> [--json] [--allow-unsupported]
wasmrustwasm ir-check <in.zip|datei.rs>
wasmrustwasm emit-c <in.zip> [-o out.c]
wasmrustwasm ir-emit <in.zip|datei.rs> [-o out.wasm]
wasmrustwasm build-native <in.zip> [-o out-dir] [--binary <export>]
               [--run <n>] [--app] [--cc clang] [--target <triple>] [--link] [--shared]
wasmrustwasm serve [--host <addr>] [--port <n>]
wasmrustwasm daemon
```

Status v2.613: `run` und `test` sind als Teilmenge **done** (Tooling
**11/11**, CLI-E2E **56/56**); `build-native` bleibt `partial`.

### build

```sh
wasmrustwasm build app.zip -o out.zip
wasmrustwasm build app.zip -o out.zip --dev --json
```

Das Ausgabe-ZIP ist immer **Store-only** und enthält standardmäßig:

- `<name>.wasm` — das Modul,
- `<name>.js` — Minimal-Glue (Load/Instantiate, `EXPORTS`),
- `<name>.d.ts` — TypeScript-Deklarationen,
- `index.html` — kleine Demo.

`--glue bindgen` nur verwenden, wenn wasm-bindgen im Spiel ist; der
wasmrustwasm-Standardpfad nutzt `minimal`.

### run

```sh
wasmrustwasm run demo --arg 5
wasmrustwasm run demo.zip --main run --arg 5 --json
wasmrustwasm run src/lib.rs --arg 5
```

Baut das Projekt über denselben Backend-Pfad wie `build` (ZIP, Ordner oder
einzelne `.rs`-Datei), instanziiert das Wasm in Node und ruft den Export auf
(Standard `run`). Ausgaben:

- menschlich: `run(5) = 6`
- `--json`: `ok`, `code`, `message`, `data.export`, `data.args`,
  `data.result`, `data.wasm_bytes`, `data.warnings`

`--arg` ist wiederholbar. Integer sind standardmäßig `i32`; Suffixe `i32`,
`i64`, `f32`, `f64` wählen den Typ (`5i64`, `2.5f32`), Floats ohne Suffix
sind `f64`. Die Argumentanzahl wird gegen die Wasm-Exportsignatur geprüft;
`i32` wird bei einem `i64`-Parameter zu `i64` erweitert. `i64`-Ergebnisse
werden im JSON als String ausgegeben. `--timeout-ms` beendet Node nach der
Frist (Default 10000). T4/Registry-Ablehnung und `--allow-unsupported`
verhalten sich wie bei `build`.

### test

```sh
wasmrustwasm test demo
wasmrustwasm test demo --filter smoke --json
wasmrustwasm test demo.zip --test tests/smoke.rs
```

Sucht `tests/*.rs` (Ordner/ZIP) oder nutzt `--test`. Jede Datei wird
kompiliert; exportierte Funktionen
`#[no_mangle] pub extern "C" fn test_*() -> i32` werden ohne Argumente
aufgerufen. `0` ist PASS, jeder andere Wert FAIL.
`--filter <substr>` filtert Testnamen, `--json` liefert `passed`, `failed`
und `tests` (Datei, Name, Status, Wert, Meldung). Exitcode 1 bei Fehlern.
`#[test]` ist **nicht** Teil der Teilmenge; die Meldung verweist auf das
`test_*`-Harness. Testdateien werden als eigenständige Quellen kompiliert
(kein Cargo-Testcrate/Import der Bibliothek).

### doctor

```sh
wasmrustwasm doctor
wasmrustwasm doctor --json --require
```

Prüft `rustc`/`cargo` (Toolchain 1.100.0), das Target
`wasm32-unknown-unknown`, `node`, `clang`, `ar`, `llvm-ar`, `zig`,
Schreibrechte und `dist/`. Tabelle oder JSON (`data.checks` mit
`name`/`required`/`ok`/`detail`). Ohne `--require` ist der Exitcode 0;
mit `--require` und fehlenden Pflichtteilen 1. Keine Netzwerkzugriffe.

### init

```sh
wasmrustwasm init demo
wasmrustwasm init demo --with-tests
wasmrustwasm init demo --force --json
```

`--with-tests` legt zusätzlich `tests/smoke.rs` an; ohne diese Datei meldet
`test demo` bewusst `keine tests/*.rs gefunden`.

Erzeugt `Cargo.toml`, `wasmrustwasm.toml`, `src/lib.rs` (`run(n) = n + 1`),
`README.md` und optional `tests/smoke.rs`. Nicht-leere Verzeichnisse werden
nur mit `--force` überschrieben. Danach:

```sh
wasmrustwasm run demo --arg 5   # 6
wasmrustwasm test demo
```

### check

```sh
wasmrustwasm check app.zip --json
wasmrustwasm check src/lib.rs
```

`check` liefert strukturierte Diagnosen (Phase, Meldung, Zeile/Spalte) und einen
Exitcode ungleich 0 bei Fehlern. `--json` ist für Tools/CI gedacht.

### probe

```sh
wasmrustwasm probe app.zip
wasmrustwasm probe Cargo.toml
```

Klassifiziert das Projekt in T0–T4, erkennt `build.rs`, Proc-Macros,
dev-/build-dependencies, Workspace-Member und Pfad-Dependency-Rekursion.

### ir-check / ir-emit / emit-c

```sh
wasmrustwasm ir-check app.zip
wasmrustwasm ir-emit src/lib.rs -o out.wasm
wasmrustwasm emit-c app.zip -o out.c
clang out.c -o app
```

`ir-check` lowerd alle Funktionen in die IR-Arenen und prüft die IDs.
`ir-emit` schreibt direkt ein Wasm-Modul. `emit-c` erzeugt C99 für die native
Teilmenge.

### build-native

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
wasmrustwasm build-native app.zip -o out --app
```

Erzeugt über den C-Emitter und clang `.c`, Objekt, Shared Library, statische
Bibliothek, optional Binary/`.app` und ein Paketmanifest
(`out/<name>.native.json`). `--link`/`--shared`/`--target` nutzen `zig cc`,
wenn vorhanden (Cross-Ziele); ohne `zig` bleiben Objekt/Archiv/Manifest und der
Schritt wird als Skip gemeldet. Reproduzierbarkeit: `node scripts/native_repro.mjs`.

Verwaltete Toolchains:

```sh
wasmrustwasm toolchain list --json
wasmrustwasm toolchain doctor --json
wasmrustwasm toolchain install zig@0.13.0
wasmrustwasm toolchain install zig@0.13.0 --offline
wasmrustwasm build-native app.zip -o out --target x86_64-unknown-linux-musl \
  --shared --link --toolchain zig
```

Cache, Offline, Pruefsummen und Plugin-Provider:
[`native.md`](native.md#toolchains-addon).
Status v2.613: Managed Zig 0.13.0, Matrix **7/9** Shared+Link
(MSVC ohne Windows-SDK Skip); `mingw`/`musl-gcc` sind PATH-only
System-Provider (`toolchains/system-providers.json`).

### serve / daemon

```sh
wasmrustwasm serve --host 127.0.0.1 --port 8080
wasmrustwasm daemon
```

`serve` ist ein eingebetteter HTTP-Build-Server (`/health`, `POST /build`,
optional `/build-native`, `/build-source`). `daemon` spricht zeilenbasiertes
JSON-RPC (`ping`, `check`, `build`, `native`).

### JSON-Schema (run/test/doctor/init)

Neue Befehle verwenden ein stabiles Umschlagformat:

```json
{ "ok": true, "code": "OK", "message": "", "data": { } }
```

Fehler: `ok=false`, `code` z. B. `E_RUN_ARGS`, `E_RUN_EXPORT`,
`E_RUN_TRAP`, `E_RUN_TIMEOUT`, `E_TEST_FAILED`, `E_TEST_EMPTY`,
`E_DOCTOR_REQUIRED`, `E_INIT_EXISTS`; `message` ist deutsch. `data` enthält
die befehlsspezifischen Felder (`export`/`args`/`result`, `passed`/`failed`/
`tests`, `checks`, `path`/`files`). Diagnosen aus dem Compiler bleiben
`P001`/`T001`/`G001`/`E001`.

## ZIP-Regeln

| Regel | Wert |
|---|---|
| Eingabe | Store **und** Deflate tolerant |
| Ausgabe | immer Store-only (Methode 0) |
| max. Dateien | 4096 |
| max. Dateigröße | 128 MiB |
| max. Gesamtgröße | 512 MiB |
| Pfade | kein `..`, keine absoluten Pfade |
| Cargo-Root | Root oder genau ein Top-Level-Ordner; tiefere Manifeste als Fallback |

Mehrere Top-Level-Kandidaten sind ein Fehler. Ein Projekt-ZIP enthält
`Cargo.toml` und `src/*.rs`; bei bin-only-Projekten (`src/main.rs`) wird
`main()` kompiliert und `__main_entry` exportiert.

## Manifest `wasmrustwasm.toml`

```toml
[glue]
mode = "minimal"      # minimal | bindgen
name = "demo"         # optional; sonst Cargo-/Target-Name

[build]
target = "wasm32-unknown-unknown"
release = true
backend = "wasmrustwasm"

[profile.dev]
debug-assertions = true

[profile.release]
debug-assertions = false
```

Weitere Einstellungen kommen aus `Cargo.toml` (Features, `[lib] name`,
`[[bin]] name`, Workspace-Member, Pfad-Dependencies).

`[glue] name` ist auf `[A-Za-z0-9_-]{1,128}` beschränkt; Pfadanteile,
Leerzeichen, Quoting/Newlines und Injection-Zeichen werden mit einem
deutschen Manifest-Fehler abgelehnt (F12). `--name` überschreibt den
Crate-Namen; der daraus abgeleitete Default-Glue-Name wird auf dieselbe
Zeichenklasse normalisiert. `build-native` verwendet denselben validierten
Namen für `.c`/`.o`/Bibliotheken/Manifest und schreibt ausschließlich unter
`out`.

## Tiers

| Tier | Bedeutung | Verhalten |
|---|---|---|
| T0 | keine externen Abhängigkeiten, keine Build-Skripte | voll unterstützt |
| T1 | nur Pfad-Abhängigkeiten/Workspace-Member | voll unterstützt |
| T2 | Standardbibliothek/System-APIs | Teilmenge (Std-Matrix) |
| T3 | Registry-/Vendor-Abhängigkeiten | nur mit `vendor/<name>`-Quellen |
| T4 | `build.rs`, Proc-Macros, native Deps | **klare Ablehnung**; `--allow-unsupported` erzwingt |

`probe` liefert die Einordnung; `build`/`check` lehnen T4 und Registry-Deps ohne
Vendor-Quellen ab.

### Cargo-Parität (T1/T3)

- Pfad-Dependencies dürfen `..` enthalten; `probe` und `build` normalisieren sie.
- Vendor-Quellen: `vendor/<name>` bzw. `<crate>/vendor/<name>`; zusätzlich wird
  `[source.vendored-sources] directory = "…"` aus `.cargo/config.toml` gelesen.
- `package = "real_pkg"`-Aliase und Bindestrich-Keys (`foo-bar` → `foo_bar::…`)
  werden aufgelöst; Key/Package-Mismatch wird abgelehnt.
- `[lib] path`, `[[bin]] path`, `[lib] name`, `[[bin]] name` und
  `[profile.*] debug-assertions` werden berücksichtigt.
- Target-spezifische Dependencies werden nach Zielplattform gefiltert; inaktive
  Deps zählen nicht als T4.
- Cross-Crate-Funktionen müssen **qualifiziert** aufgerufen werden
  (`dep::value()`); unqualifizierte Aufrufe sind ein Fehler
  (Cargo-Modul-Semantik).
- Features sind pro Crate isoliert; `pkg?/feat` auf einer nicht-optionalen
  Dependency wird wie bei Cargo abgelehnt.
- T4 umfasst zusätzlich `links` und `crate-type = ["staticlib"]`.

## JS-API (`dist/wasmrust.js`)

Der Treiber ist ein ES-Modul (durch `dist/package.json` auch in Node ESM).

```js
import { createRunner, loadRunner, RunnerError } from './wasmrust.js';
```

### `createRunner(source, options?)`

`source` ist `Uint8Array`, `ArrayBuffer` oder `WebAssembly.Module`.
Optionen:

| Option | Bedeutung |
|---|---|
| `imports` | Wasm-Imports (Standard: `{}`) |
| `maxSourceBytes` | Limit für Quelltext |
| `maxWasmBytes` | Limit für erzeugtes Wasm |
| `maxMemoryBytes` | Limit für den Guest-Speicher |

Rückgabe (Promise):

| Feld | Bedeutung |
|---|---|
| `compile(src)` | Quelltext → `Uint8Array` (Wasm) |
| `instantiate(bytes, imports?)` | Wasm instanziieren |
| `run(src, exportName?, args?, imports?)` | kompilieren, instanziieren, Funktion aufrufen |
| `evalNumber(body, n?)` | `run(n)`-Hilfe für `i32` |
| `instance` | letzte Instanz |
| `exports` | Exporte des Compilers |

### `loadRunner(url?, options?)`

Lädt `compiler.wasm` per `fetch` (Browser) und ruft `createRunner` auf.
Standard-URL ist `./compiler.wasm` relativ zum Modul.

### Node

```js
import { readFileSync } from 'node:fs';
import { createRunner } from './dist/wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./dist/compiler.wasm', import.meta.url))
);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log(await runner.run(src, 'run', [5])); // 6
```

### Browser

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // ./compiler.wasm
const wasm = runner.compile(quelle);
const wert = await runner.run(quelle, 'run', [5]);
```

Der Browser-Builder nutzt denselben Treiber im Web-Worker; siehe
[`browser.md`](browser.md).

## Host-ABI (D4, Prototyp)

`hostabi/` enthält den hostseitigen Prototyp für `fs`, `path`, `time`, `env`
und `io`, VFS/OPFS/Node-Adapter, Capabilities und ABI v1. Er ist noch nicht
in `build`/`run` verdrahtet; die D6-APIs `std::path`/`std::time`/`std::env`
bleiben im Kern offen.

```sh
node hostabi/run_hostabi.mjs    # 141/141 OK
node hostabi/demo_hostabi.mjs   # FS/Clock/Env/IO/ABI/File-Handle
```

ABI v1 nutzt `wasmrust.*`-Importe oder den HostEnv-Block im Speicher
(Zeiger 1016); Capabilities sind Default Deny. `fs_roundtrip` läuft als
E2E-Test über Memory-, Node-, Fake-OPFS- und Import-ABI-Pfad. Die
File-/Handle-ABI **v1** ist hostseitig fertig
(`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
Handles/128 MiB, Modus-Deny); im Kern fehlen Handle-Typ und
`std::fs::File`/`OpenOptions`. Memory-Modus-Handles sind ABI-2. Die
Integrationscheckliste (std-Pfade, Path/Duration/`io::Error`,
Result-Signaturen, Result-Match, `HostRuntime`/Capabilities,
Kern-Handle-Typ, Native-libc) steht in `hostabi/INTEGRATION.md`; Details:
`hostabi/REPORT.md`, `hostabi/ABI.md`.

## Fehlercodes

| Code | Phase |
|---|---|
| `P001` | Parser |
| `C001` | Compile/Projekt |
| `T001` | Typecheck |
| `G001` | Codegen/Emit |
| `E001` | Projekt/IO |
| `B001` | Build/Backend |

Die Meldungen sind deutsch; `--json` liefert `phase`, `message`, `line`, `col`
und `code`.

## Sicherheits-Suite

```sh
cargo +1.100.0 build -p wasmrustwasm
node security/run_security.mjs
node security/run_security.mjs --strict
```

Stand v2.613: **480 Fälle / 471 PASS / 0 FINDING / 9 INFO**, `--strict` grün.
Die Suite deckt ZIP/Pfad, Limits, Manifeste/Vendor, Parser, Build-Server, CLI
(`run`/`test`/`init`/`daemon`/`build-native`), Fuzz und den App-Korpus
(50 Apps) ab.
F12 (`[glue] name`) ist behoben. Details: [`testing.md`](testing.md#security-suite).

## Grenzen

Die unterstützte Sprache und Std-API sind in [`subset.md`](subset.md) und
[`std-api.md`](std-api.md) dokumentiert. Kurz: keine beliebigen Crates, kein
`build.rs`/Proc-Macros, kein vollständiges Rust/LLVM, keine Threads/Netz/Zeit,
keine echten Trait-Objekt-Vtables, kein Refcount-Drop. Panics erzeugen einen
Wasm-Trap ohne Meldung. Offen sind außerdem `std::path`/`std::time`/
`std::env` (D6; 34 Oracle-Fälle), Async-Randfälle (D7), verkettete
Option-/Result-Adapter, String-Feld-Methoden, Tupel-Rückgaben mit `String`,
`Vec<char>` per `collect`; `push_str`/`push(char)`
sind für String-Lokale und by-value `mut String`-Parameter amortisiert
(40k/100k → 42–46 ms, 64 MiB), der Fallback für Felder/Vec/`&mut`/Rückgaben
bleibt O(n²).
Beim Vec-Index sind **23/23 Orakelfälle grün** (Skalar-/Named-/Byte-/
VecVec-Store, `LoadAt`, Doppelindex, `StrSlice`); zusätzlich sind
`v[i].len()`/`is_empty()` und `Vec::with_capacity`-Überläufe abgesichert.
Die `entry()`-Bindungsform (`let mut c = entry(); *c += 1`) schreibt zurück;
offen bleiben Inline-`*m.entry(..) += 1` und String-Entry-Bindungen.
Die Host-ABI (`hostabi/`) ist Prototyp (141/141 Tests), nicht im
Compilerpfad; die File-/Handle-ABI v1 (`file_*`) ist hostseitig fertig,
der Kern-Handle-Typ fehlt.

## Weiterlesen

- [`tutorial-t0.md`](tutorial-t0.md) — Einstieg mit einem T0-Projekt
- [`std-api.md`](std-api.md) — unterstützte Std-APIs
- [`deployment.md`](deployment.md) — Browser/Node/native ausliefern
- [`native.md`](native.md) — C-Backend, Cross-Targets, Packaging
- [`releases.md`](releases.md) — Änderungen und Migration
