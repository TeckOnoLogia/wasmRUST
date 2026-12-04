# wasmRUST — Dokumentation

Diese Dokumentation beschreibt den Compiler, die Browser-/JS-Nutzung und die
Entwicklung. Sie ist so aufgebaut, dass Menschen **und KI-Agenten** sich schnell
einlesen können.

> **Status (v2.613):** Early Preview — definierte Rust-Teilmenge, kein
> vollständiges Rust. Öffentliche Snapshots sind **möglichst jeden Freitag**
> geplant (Best Effort, manuell, Pre-Release). Details:
> [`releases.md`](releases.md) und [`security.md`](security.md).

> **Wochenplan:** [`../NEXT-WEEK.md`](../NEXT-WEEK.md) — was in der
> kommenden Woche vermutlich bearbeitet wird (jeden Freitag aktualisiert).

## Lesereihenfolge

### Für Anwender

1. [`../README.md`](../README.md) — Überblick und Quickstart
2. [`tutorial-t0.md`](tutorial-t0.md) — Projekt → Wasm → ausführen
3. [`dist.md`](dist.md) — das fertige Paket in `dist/`
4. [`usage.md`](usage.md) — CLI, ZIP-Regeln, JS-API
5. [`browser.md`](browser.md) — serverloser Browser-Builder
6. [`std-api.md`](std-api.md) — unterstützte Std-APIs
7. [`subset.md`](subset.md) — unterstützte Rust-Teilmenge und Grenzen

### Für Entwickler und KI-Agenten

1. [`architecture.md`](architecture.md) — Pipeline, Crates, Datenmodell
2. [`development.md`](development.md) — wo ändert man was, Stilregeln, Debugging
3. [`testing.md`](testing.md) — Testpyramide, Orakel, Selfhost/Fixpoint, Gates
4. [`building.md`](building.md) — Toolchain, Bauen, `dist/` erzeugen
5. [`ci.md`](ci.md) — CI-Matrix, Repro, SBOM, Signier-Scaffold, Release
6. [`subset.md`](subset.md) — Sprachumfang und bewusste Ablehnungen

## Inhalt

| Datei | Zweck |
|---|---|
| [`tutorial-t0.md`](tutorial-t0.md) | T0/T1-Tutorial: Projekt-ZIP, CLI, Node, Browser, `dist/` |
| [`architecture.md`](architecture.md) | Aufbau: Lexer → Parser → Typecheck → IR → Emitter; Crates und Datenfluss |
| [`native.md`](native.md) | Nativer Pfad: C-Backend, Cross-Targets, Packaging, Signierung, Plattformmatrix, Host-ABI-Prototyp |
| [`building.md`](building.md) | Toolchain 1.100, Build, Tests, Gates, `dist/` |
| [`usage.md`](usage.md) | CLI, ZIP/Manifest, T0–T4, JS-API, Fehlercodes |
| [`subset.md`](subset.md) | Rust-Teilmenge, Std-API-Matrix, Grenzen, Ablehnungen |
| [`std-api.md`](std-api.md) | Unterstützte Std-APIs und offene Punkte |
| [`testing.md`](testing.md) | Unit/E2E, rust100, Korpus, Differential, Selfhost, Browser |
| [`development.md`](development.md) | KI-Onboarding, Änderungswege, Stil, Debug-Playbook |
| [`browser.md`](browser.md) | Browser-Builder, OPFS, Service Worker, Deployment |
| [`deployment.md`](deployment.md) | Statisches Deployment, Node, native Pakete, Sicherheit |
| [`dist.md`](dist.md) | Inhalt/Hashes von `dist/`, Node-/Browser-Nutzung |
| [`releases.md`](releases.md) | Release Notes, Migration, Verifikation, Release-Prozess |
| [`ci.md`](ci.md) | CI-Matrix, Reproduzierbarkeit, SBOM/Provenienz, Signierung, Release-Artefakte |
| [`release-handoff.md`](release-handoff.md) | Owner-Checkliste: Secrets, Zertifikate, Publish, Rotation |
| [`faq.md`](faq.md) | Häufige Fragen und Grenzen |
| [`security.md`](security.md) | Sicherheitsstatus, Meldeweg und bekannte INFO-Fälle |

## Schnellstart

```sh
# Werkzeuge: rustc/cargo 1.100, wasm32-Target, Node 20+, optional clang/Chrome
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler

# fertiges Paket (Wasm + JS-Treiber)
./scripts/dist.sh
node dist/example.mjs          # run(5) = 6

# Browser-Builder
python3 -m http.server 8000
# http://localhost:8000/examples/builder_web/
```

## Stand

Diese Doku ist ein **Snapshot v2.613** (04.12.2026, inkl.
Helper-Runden 13/14); der Hauptstand kann bereits neuer sein. Die
aktuelle Version steht in [`../VERSION`](../VERSION);
Hashes, Größen und den `source_newest`-Zeitstempel in `dist/BUILD-INFO.txt`.

| Kennzahl | Wert v2.613 |
|---|---|
| Compiler-Tests (Gate) | **693** (0 failed, 11 ignored) |
| rust100 + Apps | **454/454** (405 rust100 + 49 Apps) |
| Apps-Runner | **50/50** (49 Korpus-Apps + Regression `app_matrix_nested` aus `apps/red/`, grün) |
| Korpus | **469/469** (T0 297, T1 98, T2 59, T3 15) |
| Compile-Fail | **124** |
| Prep (C9/C10/C3/D4/P7) | **290 Expected** (112 grün / 160 rot / 17 abgelehnt) |
| T3-Vendor | **105 Fälle: 102 grün, 3 offen** (default-members, Glob, build=false) |
| CLI-E2E | **56/56** |
| C-vs-WASM-Differential | **61 Beispiele** |
| Oracle | **276** (212 grün / 0 rot / 32 abgelehnt / 32 Extension) |
| Oracle-Messung | Differential **36/36**, Fuzz **335/360** (Seed 10), Bench **20/20** |
| Security | **480 Fälle / 471 PASS / 0 FINDING / 9 INFO** (strict grün) |
| Fixpoint | **19.125.539 B / 42,14 s** (c2==c3); Selfhost `whole` **19.122.094 B**; Dist **19.127.633 B** |
| Guest-Speicher | **711/974 MiB** (Reserve ~1074 MiB, Budget 2 GiB) |
| Toolchain / Release | Managed Zig **0.13.0**, J4 **7/9** Shared+Link, Release-Selftest **21/21** |
| Host-ABI (D4) | Prototyp **141/141** Tests; File-/Handle-ABI **v1** (`file_*`), `fs_roundtrip` (Memory/Node/OPFS/ABI), Path/Time/Env/VFS; Kern-Handle-Typ offen |

**Bounds (R8-P0, R13/R14: 23/23 grün):** `v[i]`-Lesen ist für
Skalar, String-Paare und Bytes geschlossen: `0 <= i < len`, OOB trappt
(`vec_index_oob`, `vec_string_read_oob`, `vec_byte_read_oob` grün).
Seit dem String-Store-Fix prüft auch `v[i] = s` auf `Vec<String>` die
Grenzen und trappt bei OOB (`vec_string_store_oob` grün). Damit sind
**Bounds-Fälle 23/23 grün (11 Pfadklassen abgedeckt):** `StoreIndex`
skalar/Named/Byte, `LoadAt` Named (Lesen/Feld), Doppelindex-Lesen
(innen/außen), Doppelindex-Store und `StrSlice` mit Ober- und Untergrenze.
Die **`entry()`-Bindungsform** ist behoben (Write-back):
`let mut c = m.entry(k).or_insert(0); *c += 1;` schreibt jetzt in die Map
zurück (Entry-Referenz); `and_modify`, `or_default`, Zwei-Schlüssel- und
Struct-Feld-Maps sind grün. Offen: Inline-`*m.entry(..) += 1` und
String-Entry-Bindungen. **Unit-Ok (`Result<(), E>`) ist vollständig:**
Annotation, Lokale, Zuweisung, `Ok(())`/`Err(())`, `match` (Statement/Wert),
`if let Ok(())`, Return und `?` sind grün; der frühere stille
Match-Miscompile ist behoben. Details:
[`subset.md`](subset.md), [`std-api.md`](std-api.md).

**`push_str`/`push(char)`-Speicher (P0):** Stage 1 amortisiert String-Lokale
und by-value `mut String`-Parameter:
40k/100k → 42–46 ms, Guest 64 MiB; 500k/1M ≈ 44–47 ms. Fallback
(O(n²)) bleibt für Felder, `Vec<String>`, `&mut`-Param, Rückgaben und
Strings mit Kopie/Vergleich/Format im selben Rumpf.

Exakte Test-/API-Zahlen stehen in `compat/*.json` und im Gate-Log. Die
öffentliche Doku wird mit dem Quelltext gepflegt; interne Arbeitsnotizen
gehören nicht in dieses Repository.

## Wenn du eine KI bist

- Lies zuerst `architecture.md`, dann `development.md`, dann `testing.md`.
- Führe vor Änderungen `./scripts/gate.sh --quick` aus; nach größeren Änderungen
  `./scripts/gate.sh --full`.
- Der Compiler-Kern (`crates/compiler/src`) folgt einer eigenen Rust-Teilmenge
  (Selfhost). Neue Abhängigkeiten/Iterator-Adapter/HashMaps sind dort tabu —
  Details in `development.md` und `subset.md`.
- Nach Änderungen an `crates/compiler/src` muss `target/wasmrustwasm/compiler.wasm`
  neu gebaut werden (Selfhost-Test), sonst blockiert der Frische-Guard in
  `scripts/dist.sh` und `scripts/public_sync.sh`.
- Fehlermeldungen im Compiler sind deutsch; Tests und Doku dürfen deutsch sein.
- Keine personenbezogenen Pfade, keine internen Arbeitsnotizen veröffentlichen.
