# wasmRUST

> **Status: Early Preview (Version 2.613).** Dies ist eine definierte
> Rust-Teilmenge (T0–T3), kein vollständiges Rust. T0/T1 sind produktiv
> nutzbar; T2/T3, C9/C10/C3/D4 und die native Signierung sind im Ausbau.
> Unabhängiges Projekt — nicht mit dem Rust-Projekt oder der Rust Foundation
> verbunden.

Ein eigenständiger Compiler für eine Rust-Teilmenge, der **direkt
WebAssembly** emittiert (kein LLVM, kein cargo/wasm-bindgen im
Produktionspfad) und sich **selbst kompiliert**: der im WASM laufende Compiler
reproduziert seinen eigenen Quelltext byte-identisch (Fixpoint `c2 == c3`).

Nimmt ein ZIP/Rust-Projekt entgegen und liefert ein Store-only-ZIP mit
`<name>.wasm`, `<name>.js` (Minimal-Glue), `<name>.d.ts` und `index.html`.
Zusätzlich gibt es einen **serverlosen Browser-Builder** (Projekt → Wasm direkt
in der Seite) und einen nativen C-Backend-Pfad.

**Version:** 2.613 · Snapshot/Wasm-Hash: `dist/BUILD-INFO.txt`

## Wöchentlicher Upload

Geplant ist, **möglichst jeden Freitag** einen aktualisierten Stand des
Projekts ins öffentliche Repository zu stellen — Best Effort und manuell
durch den Maintainer. Jeder Upload wird mit `snapshot-JJJJ-MM-TT` getaggt;
der jeweils letzte Freitagsstand ist der öffentliche Referenzstand.
Zwischenstände können ausfallen. Bis zum 1.0-Release sind die Uploads als
**Pre-Release** markiert. Der öffentliche Wochenplan steht in
[`NEXT-WEEK.md`](NEXT-WEEK.md).

**Stand v2.613 (04.12.2026, inkl. Unit-Ok, Kernel-P0-Fixes und
Helper-Runden 13/14):** **693** Compiler-Tests, rust100+Apps **454/454**
(405 + 49), Korpus **469/469**
(297/98/59/15), cf **124**, CLI-E2E **56/56**, 61 C-Differential-Beispiele,
Oracle **276** (212/0/32/32) mit Differential **36/36**, Fuzz
**335/360** (Seed 10) und Bench **20/20**, Security **480 Fälle / 471 PASS /
0 FINDING / 9 INFO** (strict grün),
Apps-Runner **50/50**, Prep **290 Expected** (112/160/17), T3-Vendor
**105 Fälle** (102/3). Fixpoint **19.125.539 B** (c2==c3), Selfhost `whole`
**19.122.094 B**; Guest **711/974 MiB** (Budget 2 GiB); Dist
**19.127.633 B** (SHA `4aa5c480…`). Toolchain: Managed
Zig **0.13.0**, Plattformmatrix **7/9 Shared+Link** (2 MSVC-Skip),
Release-Selftest **21/21**.

## Was v2.613 kann

- **Result-Payloads:** Result-Lokale mit skalaren, String- und benannten
  Payloads; `match res`, `if let Ok/Err` und `?`-Ketten mit
  `From`-Konvertierung (slot-kompatibel). **Unit-Ok (`Result<(), E>`) ist
  vollständig** — Annotation, Lokale, Zuweisung, `Ok(())`/`Err(())`,
  Match (Statement/Wert), `if let Ok(())`, Return und `?`.
- **App-Findings geschlossen:** `name(n).len()`, Enum-Init per `if`,
  Enum-Feld-Zuweisung aus einem Aufruf und `Vec<Struct>::sort_by`.
- **`std::time::Duration`:** from_*/as_*/subsec_*/checked_* und Arithmetik
  (Oracle 8/8); **`std::env`** wasm-statisch (`var`=Err, `var_os`=None,
  `args()`=0, `set_var`/`remove_var` trappen; Oracle 7/7);
  **Option-Adapter** `ok_or(..)?`, `and_then(fn)`, `filter`, `take`/`replace`;
  `v.push(<Aufruf>)`, `Vec<Struct>::swap`, `matches!(EnumLit, ..)` und
  `feld.push_str(..)`, `m.remove(k).is_none()/is_some()`,
  `s.get(a..b)`, `s.chars().collect()`, `v.drain(a..b).collect()`,
  `fold`/`zip` über `Vec<Struct>` und `SystemTime`/`UNIX_EPOCH`.
- **Gehärtete Namen:** `[glue] name` ist auf `[A-Za-z0-9_-]{1,128}`
  validiert (kein Pfad/Newline/Quote); damit sind Path-Traversal, ZIP-Slip
  und JS/HTML-Injection über den Namen geschlossen (F12).
- **Stabilität:** Oracle R13/R14 (**276** Fälle: 212/0/32/32), Security
  **480/471/0/9**; der String-Store-Fix schließt `v[i] = s` auf
  `Vec<String>` (OOB trappt).
- **Host-ABI-Prototyp (D4):** `hostabi/` bietet VFS/OPFS/Node, Path/Time/
  Env/IO, Capabilities und ABI v1 mit **141/141** Tests; `fs_roundtrip`
  läuft als E2E-Test über Memory-, Node-, Fake-OPFS- und Import-ABI-Pfad.
  Noch nicht im Compiler-/Glue-Pfad; die File-/Handle-ABI **v1**
  (`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
  Handles/128 MiB) ist hostseitig fertig, der Kern-Handle-Typ und
  `std::fs::File`/`OpenOptions` fehlen (Checkliste:
  `hostabi/INTEGRATION.md`).
- **Apps:** 50 Apps unter `examples/apps/` (JSON, INI, CSV, Ledger,
  Scheduler, Template, Diff, Matrix, …); der Apps-Runner steht inklusive
  der Regression `app_matrix_nested` (aus `apps/red/`) bei **50/50** grün.
- **Sprache/Std:** Traits/Generics/Display, Vec-/Map-Teilmenge, VFS,
  Formatierung, async-Ready-Futures; Details in `docs/subset.md` und
  `docs/std-api.md`.
- **Native:** C99-Emitter, Cross-Targets, statische Archive, Shared
  Libraries, Paketmanifest und Signier-Scaffold.
- **Release-Status:** Native Binaries sind derzeit **unsigniert** (keine
  Zertifikate/Apple-ID im Repo); Prüfsummen liegen bei. Öffentliche
  Uploads sind bis 1.0 **Pre-Releases**.

## Sofort nutzen (`dist/`)

`dist/` enthält den fertigen Compiler und den JS-Treiber:

```
dist/compiler.wasm     der Compiler
dist/wasmrust.js       ESM-Treiber (createRunner/loadRunner/compile/run)
dist/example.mjs       Node-Minimalbeispiel
dist/SHA256SUMS        Prüfsummen
```

```sh
node dist/example.mjs
# run(5) = 6
```

Oder im Browser:

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // lädt ./compiler.wasm
const wasm = runner.compile(quelle);        // Uint8Array
const wert = await runner.run(quelle, 'run', [5]);
```

## Browser-Builder (serverlos)

`examples/builder_web/` kompiliert ein Projekt komplett im Browser
(Web-Worker + `compiler.wasm`, kein Build-Server): Editor, Mehrdatei-Projekte,
Fortschritt/Abbruch, Vorschau `run(n)`, Download als `.wasm`/`loader.js`/ZIP,
Projekt-Import/-Export, OPFS-Persistenz und Offline-Service-Worker.

```sh
./scripts/dist.sh
python3 -m http.server 8000
# -> http://localhost:8000/examples/builder_web/
```

Details: `docs/browser.md`.

## Release/CI und Toolchains

- `.github/workflows/ci.yml` testet macOS ARM64, Linux x86_64 und Windows
  x86_64 mit gepinnten Toolchains; `release.yml` baut Release-Artefakte
  (Tag `v*` oder manuell, Publish opt-in).
- `node scripts/ci/selftest.mjs` prüft Workflows, Reproduzierbarkeit, SBOM,
  Signier-Dry-Run und Release-Verifikation.
- `toolchains/zig.json` + `wasmrustwasm toolchain install zig@0.13.0` machen
  Zig zu einem verwalteten Cross-Toolchain-Addon (Cache/Offline/SHA256).
- Details: `docs/ci.md`, `docs/release-handoff.md`, `docs/native.md`.

## Aus dem Quelltext bauen

```sh
# Rust 1.100 + wasm32-Target, Node 20+
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler

./target/debug/wasmrustwasm build app.zip -o out.zip
./target/debug/wasmrustwasm check app.zip --json
./target/debug/wasmrustwasm probe app.zip

# fertiges Paket
./scripts/dist.sh
```

Native Ausführung: `wasmrustwasm build-native app.zip -o dir --binary <export>`
(C99-Emitter + clang). Weitere Einstiegspunkte: `serve` (HTTP-Build-Server),
`daemon` (JSON-RPC), `ir-check`/`ir-emit`/`emit-c`.

## Unterstützte Projektform (T0/T1)

| Tier | Bedeutung | Status |
|---|---|---|
| T0 | keine externen Abhängigkeiten, keine Build-Skripte | voll unterstützt |
| T1 | nur Pfad-Abhängigkeiten/Workspace-Member | voll unterstützt |
| T2 | Standardbibliothek/System-APIs | Teilmenge (Std-Matrix) |
| T3 | Registry-/Vendor-Abhängigkeiten | nur mit `vendor/<name>`-Quellen |
| T4 | build.rs, Proc-Macros, native Deps | **klare Ablehnung** (`--allow-unsupported` erzwingt) |

- Einstieg ist `src/lib.rs`; bei bin-only-Projekten (`src/main.rs`) wird
  `main()` kompiliert und der Export `__main_entry` erzeugt.
- `probe` klassifiziert den Tier inkl. Workspace-Membern, Pfad-Dep-Rekursion,
  `[lib] proc-macro = true`, dev-/build-dependencies.
- `build`/`check` lehnen T4 und Registry-Deps ohne `vendor/<name>` ab.

## Dokumentation

Die ausführliche Doku liegt in `docs/`:

- [`docs/README.md`](docs/README.md) — Index und Lesereihenfolge
- [`docs/tutorial-t0.md`](docs/tutorial-t0.md) — Projekt → Wasm → ausführen
- [`docs/architecture.md`](docs/architecture.md) — Pipeline, Crates, IR, Selfhost
- [`docs/native.md`](docs/native.md) — C-Backend, Cross-Targets, Packaging, Signierung
- [`docs/usage.md`](docs/usage.md) — CLI, ZIP/Manifest, JS-API, Fehlercodes
- [`docs/subset.md`](docs/subset.md) — Rust-Teilmenge und Grenzen
- [`docs/std-api.md`](docs/std-api.md) — unterstützte Std-APIs
- [`docs/building.md`](docs/building.md) — Toolchain, Tests, `dist/`
- [`docs/testing.md`](docs/testing.md) — Testpyramide, rust100, Korpus, Fixpoint
- [`docs/development.md`](docs/development.md) — KI-Onboarding und Änderungswege
- [`docs/browser.md`](docs/browser.md) — Browser-Builder, OPFS, Offline
- [`docs/deployment.md`](docs/deployment.md) — statisches Deployment, Node, native Pakete
- [`docs/dist.md`](docs/dist.md) — das fertige Paket
- [`docs/releases.md`](docs/releases.md) — Release Notes und Migration
- [`docs/faq.md`](docs/faq.md) — FAQ
- [`docs/security.md`](docs/security.md) — Sicherheitsstatus und Meldeweg

## Tests

```sh
cargo +1.100.0 test -p compiler
./scripts/gate.sh --quick          # Build + gezielte Gates
./scripts/gate.sh --full           # komplette Matrix (check_all)
./scripts/p0_check.sh              # Browser-P0: Standard/Offline/Stress
```

Der Browser-Smoke läuft in Headless-Chrome (`scripts/browser_smoke.mjs`) und ist
in `check_all` eingebunden; optional Cross-Browser über
`scripts/browser_smoke_cross.mjs` (Playwright, Firefox getestet).
Rust-1.100-Orakel: `tests/rust100_compare.rs`; Korpus: `scripts/corpus.sh`.

## Repository

```
crates/        Compiler (Lexer/Parser/Typecheck/IR/Emitter), CLI, Backends, ZIP/Glue
examples/      rust100-Orakel, Apps, Browser-Builder, Browser-Smoke
scripts/       Gates, Build-Server, Runner, Selfhost-Treiber, P0, dist
compat/        Std-API-Matrix, Korpus-/Budget-/Browser-Reports
docs/          Öffentliche Doku (Architektur, Nutzung, Tests, Entwicklung)
dist/          Fertiges Paket (compiler.wasm + wasmrust.js + Hashes)
```

## Bekannte Grenzen

- **Rust-Teilmenge:** dokumentiert in `docs/subset.md`; kein Anspruch auf ganzes
  Rust/Ökosystem.
- **Adapterketten:** `ok_or`/`ok_or_else`/`map_err`/`and_then`/`filter`/`take`
  sind nur in den dokumentierten Einzel-/Testformen unterstützt, nicht als
  beliebige Kette.
- **Plattform (D6):** `std::path` ist implementiert (`Path`/`PathBuf`,
  `Path::new`, `file_name`/`extension`/`file_stem`/`parent`, `components`,
  `to_string_lossy`); `std::time::Duration`/`UNIX_EPOCH` und ein
  wasm-statisches `std::env` (`var`=Err, `args`=0) sind vorhanden;
  `SystemTime::now()`, Threads und Netz sind offen.
- **Async (D7):** `async fn`/Blöcke, `.await`, `block_on` und `join!` für
  Ready-Futures funktionieren; Async-Closures, async Struct-Return, `await`
  in sync-fn und echte Executor/`spawn` sind offen.
- **Vec-Index-Bounds:** Der R8-OOB-Befund ist für `v[i]`-Lesen
  (Skalar/String/Bytes) geschlossen: `v[i]` prüft `0 <= i < len` und trappt
  OOB (rustc-Parität; `vec_index_oob`, `vec_string_read_oob`,
  `vec_byte_read_oob` grün). Seit dem String-Store-Fix gilt das auch für
  `v[i] = s` auf `Vec<String>`. Seit dem Kernel-P0-Fix sind **23/23
  Bounds-Orakelfälle grün** (Store/Named/Byte/VecVec/LoadAt/StrSlice).
  Die `entry()`-Bindungsform schreibt zurück; offen bleiben Inline-
  `*m.entry(..) += 1` (Parser) und String-Entry-Bindungen.
- **String-Wachstum:** Stufe 1 ist umgesetzt: lokale String-Variablen und
  by-value `mut String`-Parameter wachsen amortisiert (40k/100k in
  42–84 ms/64 MiB). String-Felder, Vec-Elemente, `&mut`-Parameter und
  Rückgaben sind weiter O(n²); `feld.as_str()` auf lokalen String-Feldern
  ist offen.
- **Tupel-String / `Vec<char>`:** Tupel-Rückgaben mit `String` und
  `collect::<Vec<char>>()` sind offen.
- **Positionsangaben:** Parser liefert Zeile/Spalte (`P001`); Typecheck-/
  Emit-Fehler nennen Funktion und Kontext.
- **Std-Umfang:** definierte Matrix (`docs/std-api.md`); Threads, Netz,
  echte Trait-Objekt-vtables, Refcount-`Rc/Arc` und GATs sind offen.
- **Panic-Meldungen:** `panic!`/`assert!` erzeugen einen Wasm-Trap ohne Meldung.
- **Nativ:** C-Backend + System-C-Toolchain (clang); Cross-Shared/-Link
  braucht Zig (Managed 0.13.0), 2 MSVC-Ziele bleiben Skip.
- **Performance:** Maps/Sets sind Vec-basiert; für kleine/mittlere Projekte
  gedacht. String-Wachstum ist nur für lokale Variablen/by-value `mut String`
  amortisiert; Felder/Vec/`&mut`/Rückgaben können weiter O(n²) sein
  (5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 Zeichen ≈ 2,0 GiB, 100k OOM).

## Sicherheit

- Security-Suite: **480 Fälle / 471 PASS / 0 FINDING / 9 INFO**
  (`compat/security-report.json`, strict grün).
- Meldeweg, unterstützte Versionen und bekannte INFO-Fälle:
  [`docs/security.md`](docs/security.md) und [`SECURITY.md`](SECURITY.md).
- Native Binaries sind unsigniert; Prüfsummen in `dist/SHA256SUMS`.

## Mitmachen

Fehlerberichte, T0/T1-Beispiele und Docs-Korrekturen sind willkommen.
Bitte Sicherheitslücken **nicht** öffentlich posten (siehe
[`SECURITY.md`](SECURITY.md)). Neue Kernfeatures müssen in der
selfhostbaren Teilmenge bleiben (`docs/subset.md`).

## Lizenz

MIT — siehe `LICENSE`.
